---
title: "Implementation Plan: Phase 8: screen-captures"
description: "Plans a re-runnable capture harness, an inventory of every screen and UI state of `bots-ui` derived from the crate source, a before set taken now and an after set taken once 020.007 has merged, each set with an index and a contact sheet."
trigger_phrases:
  - "screen captures plan"
  - "phase 8 screen captures plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 8: screen-captures

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Bash, Python 3 with PIL 11.3.0, tmux 3.8, osascript and screencapture |
| **Framework** | None. The harness is spec-folder tooling under `scratch/capture/` |
| **Storage** | One short temp root per run from `mktemp -d /tmp/bc.XXXXXX` for the shim and the state roots, plus the PNG, ANS and TXT shots under `captures/` |
| **Testing** | `render.py --self-test`, the count checks of the acceptance rows and `validate.sh --strict` |

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$F` for `$N/008-screen-captures`, `$CR` for `.skilled/skills/system-skilled-bots/runtime/bots-tui`, `$H` for `$F/scratch/capture`, `$CB` for `$F/captures/before`, `$CA` for `$F/captures/after` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Overview
The operator wants a picture of every screen and UI part of the `bots-ui` terminal app, and none exists. The 020 build will change the key map, add a help overlay, markdown replies and history search, so a record taken only after the build loses the before state. This child builds a re-runnable capture harness under `$H`, an inventory of every screen and UI state derived from the crate source, a before set taken now at the `Base:` sha and an after set taken once 020.007 has merged, each set with an index and a contact sheet (D1). It writes no file under `.skilled/`, because the harness is spec-folder tooling and not product code (D2). Both methods run (D3): the emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG, and the real-window set opens one Terminal.app window by `osascript` and shoots it with `screencapture -l <window id> -o -x`, with keys always through `tmux send-keys` so no Accessibility permission is needed. The data comes only from a harness shim at `<tmp>/tree/.skilled/bin/bots.cjs`, the screen's one program path, which reads a per-verb scenario map from `<tmp>/scenario` on every call and forwards each call to the crate's fake bots CLI with `--fixture-log <tmp>/log` (D6). The map also has an `answer` key and a `verb` key, and the shim's own `hang` value never answers and exits on its own after 60 seconds, so the screen's 30-second answer timeout fires first (D6). The `bots-ui` command inside tmux, and only it, carries the temp `HOME`, `XDG_STATE_HOME`, `SKILLED_BOTS_STATE_ROOT` and `TMPDIR` and a fake `security` first on `PATH` (D6). Each shot waits for its expected text before two equal reads (D8), the caret line is read with `tmux display` (D4), `window.sh` sizes the window and checks the client size (D3), an `EXIT` trap kills only the private server (D10), and `render.py` and `sheet.py` run as `/usr/bin/python3 <absolute path>` (D5). A `wait` step may carry its own limit of 1 to 45 seconds, default 10 (D13). A fallback glyph wider than its cell is scaled down and centred in it (D5).
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] `Base: 7c60db54594a9f49e948e52d4949bdf54e4cdddc` is written in `implementation-summary.md`
- [ ] `git grep -c 'fn tx_' 7c60db54594a9f49e948e52d4949bdf54e4cdddc -- $CR/tests` prints nothing, so the before set shows the screen as the 020 build finds it
- [ ] tmux 3.8, PIL 11.3.0 and the system Menlo font `/System/Library/Fonts/Menlo.ttc` are present

### Definition of Done
- [ ] REQ-001: `$F/inventory.md` holds the `## Before set` table with every named state, its scenario map and steps, its size, its source line and `yes` or an unreachable reason
- [ ] REQ-002: `bash $H/capture.sh --set before` exits 0 twice in a row and `git status --short -- .skilled` prints nothing after the run
- [ ] REQ-003: `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0
- [ ] REQ-004: the emulated before set holds one PNG per `yes` row of the before table, each with its `.ans` and a `.txt` ending in a `cursor` line
- [ ] REQ-005: `ls $CB/window/*.png | rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9)
- [ ] REQ-006: `$CB/index.md` holds one row per shot and `$CB/contact-sheet.html` shows every PNG by relative path with no script and no external URL
- [ ] REQ-007: no commit of this child writes a file under `.skilled/` outside the skill folder's capture set (D2)
- [ ] REQ-008: the `## After set` table is re-derived at the 020.007 merge head and the emulated after set holds one PNG per `yes` row with its `.ans` and `.txt`
- [ ] REQ-009: the after set has its seven window shots, its `index.md` and its `contact-sheet.html`, held to the REQ-005 and REQ-006 checks
- [ ] REQ-010: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and no row reads `fail`
- [ ] REQ-011: `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
A shot list drives one private tmux session per shot, and a renderer and a sheet writer turn the frames into PNGs, an index and a contact sheet.

### Key Components
- **`$H/capture.sh`**: The driver. `bash $H/capture.sh --set before` or `--set after`, with `--only <nn>` for one shot. Builds the temp root and the shim, reads the set's shot list, runs each shot in its own tmux session on the private socket, writes the `.ans` and `.txt`, calls `render.py`, calls `window.sh` for each row marked for the window set, and prints its temp root at the end. An `EXIT` trap kills only its own private tmux server and closes only its own window (D10)
- **`$H/shots-before.tsv` and `$H/shots-after.tsv`**: The shot lists, tab separated, no header line, ten fields per row: `nn`, `state`, `cols`, `rows`, `scenario` (space separated `verb=value` pairs, or `-` for all `ok`), `env` (`-`, `NO_COLOR=1` or `TERM=dumb`), `args` (`-`, `--ascii` or `--mono`), `window` (`yes` or `no`), `expect` (the expected text of D8) and `steps`. Written from the inventory's `yes` rows Its `steps` field follows D13 of `spec.md`.
- **`$H/render.py`**: The `.ans` to PNG renderer with `--self-test`, run as `/usr/bin/python3 $PWD/$H/render.py` (D5)
- **`$H/window.sh`**: One real-window shot. `bash $H/window.sh <socket> <session> <out.png> <cols> <rows>` opens one Terminal.app window attached to that tmux session, sets its `number of columns` and `number of rows`, checks that `tmux -L <socket> display -p -t <session> '#{client_width}x#{client_height}'` prints `<cols>x<rows>`, shoots it, detaches and closes only that window (D3, D9)
- **`$H/sheet.py`**: `/usr/bin/python3 $PWD/$H/sheet.py --set before` or `--set after` writes the set's `index.md` and `contact-sheet.html` (D5)
- **`scratch/capture/payloads/`**: The harness-owned payloads `status-stale.json` and `status-listener-down.json`, written from `status.json` with only the stale and listener fields changed (D6)
- **`scratch/capture/selftest/sample.ans`**: One real `capture-pane -e` sample that `render.py --self-test` renders beside its synthetic sample (D5)
- **`$F/inventory.md`**: The inventory. A `## Before set` table of `B` rows and, in Phase 3, a `## After set` table of `A` rows re-derived from the source at the 020.007 merge head. Columns: `| Row | State | Reached by | Size | Source | Shot |`. `Reached by` names the scenario map and the steps, `Source` names the drawing line as `src/<file>.rs:<line>`, and `Shot` reads `yes` or `unreachable: <reason>`
- **`<set>/index.md`**: Starts with the lines `Head: <sha>`, `bots-ui: <version line>` and `window: <outcome>`, then one row per shot: `| Shot | State | Args | Env | Steps | Size | Settle | Emulated | Window |`. A Window cell that names a PNG also records the client size, as `window/<nn>-<state>.png (<cols>x<rows>)`
- **`<set>/contact-sheet.html`**: One self-contained HTML page with inline CSS, no script and no external URL, showing every PNG of the set with its caption, each image by relative path (`emulated/<nn>-<state>.png` or `window/<nn>-<state>.png`)

### Data Flow
`capture.sh` builds the temp root and the shim, starts `bots-ui` in a private tmux session, sends the steps of the shot's row, waits for the shot's expected text and then for two equal reads, then saves the frame as `<shot>.ans` and `<shot>.txt` with the caret line read by `tmux -L <socket> display -p -t <pane> '#{cursor_x} #{cursor_y} #{cursor_flag}'` and appended as the last line of the `.txt` (D4, D8). `render.py` turns the `.ans` into `<shot>.png` as `/usr/bin/python3 <absolute path of render.py>` (D5). `window.sh` sizes one real Terminal window, checks the client size and shoots the main screens (D3). `sheet.py` writes the set's `index.md` and `contact-sheet.html` as `/usr/bin/python3 <absolute path of sheet.py>` (D5). An `EXIT` trap in `capture.sh` kills only its own private server (D10).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child adds a capture harness and two sets of shots, so every file it creates is named here beside the product tree it only reads.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$H/capture.sh` | The driver that builds the temp root and the shim, runs each shot in its own tmux session and calls `render.py` and `window.sh`, with an `EXIT` trap that kills only its own private server | create | REQ-002, `bash $H/capture.sh --set before` exits 0 on two runs in a row and both runs leave the same `ls $CB/emulated` name list |
| `$H/shots-before.tsv` | The before shot list, written from the inventory's `yes` rows | create | REQ-004, its row count equals the `yes` rows of the before table |
| `$H/shots-after.tsv` | The after shot list, written from the after table's `yes` rows | create | REQ-008, its row count equals the `yes` rows of the after table |
| `$H/render.py` | The `.ans` to PNG renderer with `--self-test` | create | REQ-003, `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` |
| `$H/window.sh` | One real-window shot through `osascript` and `screencapture`, sized to the shot and checked against the tmux client size | create | REQ-005, `ls $CB/window/*.png \| rg -c .` prints `7` and every window row records its client size |
| `$H/sheet.py` | Writes the set's `index.md` and `contact-sheet.html` | create | REQ-006, the index row count equals the emulated PNG count |
| `scratch/capture/payloads/` | The harness-owned payloads `status-stale.json` and `status-listener-down.json` | create | REQ-001 and REQ-004, the stale and listener rows reach their state through `file:<name>` (D6) |
| `scratch/capture/selftest/sample.ans` | One real `capture-pane -e` sample for the renderer self-test | create | REQ-003, `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` |
| `$F/inventory.md` | The before and after tables of every screen and UI state | create | REQ-001 and REQ-008, the state loop prints nothing |
| `$CB/emulated/` | The before set's PNG, ANS and TXT shots | create | REQ-004, one PNG per `yes` row with its `.ans` and `.txt` |
| `$CB/window/` | The before set's seven real-window shots | create | REQ-005, `ls $CB/window/*.png \| rg -c .` prints `7` |
| `$CB/index.md` | The `Head:`, `bots-ui:` and `window:` lines plus one row per before shot | create | REQ-006, `rg -c '^Head: [0-9a-f]{40}$' $CB/index.md` prints `1` and `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count |
| `$CB/contact-sheet.html` | The before set's self-contained page | create | REQ-006, the image count equals the PNG count and no script or external URL |
| `$CA/emulated/` | The after set's PNG, ANS and TXT shots | create | REQ-008, one PNG per `yes` row with its `.ans` and `.txt` |
| `$CA/window/` | The after set's seven real-window shots | create | REQ-009, the REQ-005 check with `$CA` |
| `$CA/index.md` | The `Head:`, `bots-ui:` and `window:` lines plus one row per after shot | create | REQ-009, the REQ-006 check with `$CA` |
| `$CA/contact-sheet.html` | The after set's self-contained page | create | REQ-009, the REQ-006 check with `$CA` |
| `$F/evidence/review.md` | The Fable review rows | create | REQ-010, `rg -c '\| fable \| medium \| pass \|$'` prints at least `2` and no row reads `fail` |
| `.skilled/` | The product tree | none, read only (D2) | REQ-007, the commit check prints nothing |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` | The skill folder's capture set, desktop grids in `desktop/` and phone grids in `mobile/` | replace the PNGs in `desktop/`, the real-window ones with a `window-` filename prefix, `index.md` and `contact-sheet.html` with the after set in the closing change (D2, operator amendment, ADR-001) | T014, the PNG lists match |

Required inventories:
- Same-class producers: the drawing modules under `$CR/src/components/`, `$CR/src/screens/` and `$CR/src/layout/` and `$CR/src/app.rs`, which the inventory reads for its `Source` column, so `rg -n 'pub const MIN_COLS|pub const MIN_ROWS|pub const WIDE|pub const DETAIL_BAND' $CR/src/style/metrics.rs` names the size constants the size rows cite.
- Consumers of changed symbols: none. Nothing reads the captures except the set's `index.md` and `contact-sheet.html`, and no crate file changes.
- Matrix axes: the set, before or after, the size, 140x40, 100x30, 23x8 or the 24x8 tight layouts, the args, `-`, `--ascii` or `--mono`, the env, `-`, `NO_COLOR=1` or `TERM=dumb` and the method, emulated or window. The required rows are one per `yes` row of each set's table.
- Algorithm invariant: one PNG per `yes` row, and a frame is saved only after its expected text shows and two reads match, or as soon as the text shows for a nosettle shot (D8).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state. T000 is Setup: it confirms the `Base:` line holds `7c60db54594a9f49e948e52d4949bdf54e4cdddc` and that `git grep -c 'fn tx_' 7c60db54594a9f49e948e52d4949bdf54e4cdddc -- $CR/tests` prints nothing. The before set is W1 to W7 and the after set is W8 to W13.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 to T004, four workers in parallel on disjoint files: `$F/inventory.md`, `$H/render.py`, `$H/capture.sh` and `$H/sheet.py` | REQ-001, REQ-002, REQ-003 and REQ-006 |
| W2 | 2 | T005 and T006, two workers in parallel: `$H/shots-before.tsv` and `$H/window.sh` | REQ-004 and REQ-005 |
| W3 | 1 | T007, build the release binary and run `bash $H/capture.sh --set before` twice, comparing the two `ls $CB/emulated` name lists and not the bytes | REQ-002, REQ-004 and REQ-005 |
| W4 | 1 | T008, `/usr/bin/python3 $PWD/$H/sheet.py --set before` | REQ-006 |
| W5 | 1 | Z1, one Fable 5.2 medium review of the before set into `$F/evidence/review.md` | REQ-010 |
| W6 | 1 | Z2, one fix commit per finding, each with a narrow Fable 5.2 medium re-review row | REQ-010 |
| W7 | 1 | Z3, close the before set: mark AC-001 to AC-007 `Met` with evidence and stop at `HANDOFF BEFORE-SET` | REQ-001 to REQ-007 |
| W8 | 1 | T010, the `## After set` table at the 020.007 merge head | REQ-008 |
| W9 | 1 | T011, `$H/shots-after.tsv` from the after table's `yes` rows | REQ-008 |
| W10 | 1 | T012, rebuild the release binary at the merge head and run `bash $H/capture.sh --set after` | REQ-008 and REQ-009 |
| W11 | 1 | T013, `/usr/bin/python3 $PWD/$H/sheet.py --set after` | REQ-009 |
| W12 | 1 | Z4, one narrow Fable 5.2 medium re-review of the after set | REQ-010 |
| W13 | 1 | T014, the after set copied to the skill folder, then Z5, close: every acceptance row `Met`, strict validation, the 020 map row for 008 set to `Done` | REQ-007 and REQ-011 |

The after-set shot list is written fresh against the crate at the 020.007 merge head, because 63 of the 87 before rows send keys or wait on labels of the current key map and footer. `capture.sh`, `render.py`, `window.sh` and `sheet.py` run unchanged on that head.

W1 runs four workers on disjoint files, so no two of them touch one file. The after set opens only once 020.007 has merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$F/inventory.md` | None. The check reads the files | `for s in activity-loading activity-error activity-stale activity-empty activity-rows inbox-loading inbox-error inbox-stale inbox-empty inbox-rows routines-loading routines-error routines-stale routines-empty routines-rows chat-loading chat-error chat-stale chat-empty chat-rows chat-no-bots chat-no-bot chat-picker-bots chat-picker-conversations chat-typing chat-sending chat-working chat-unanswered chat-parked chat-failed chat-redacted chat-earlier-newer first-run header header-status-failed header-stale header-listener-down tabs-bar banner status-working status-failure-line status-rerun status-notice status-exit-hint footer-main footer-inbox footer-list footer-overlay footer-palette footer-too-small footer-chat footer-help overlay-approval overlay-question overlay-typing overlay-sending overlay-refused overlay-gone overlay-grant-row overlay-grant-confirm inbox-approved inbox-denied inbox-answered inbox-expired-note palette palette-filter palette-confirm-panel palette-confirm-compact help-panel row-filter row-filter-miss detail-wide no-row-selected narrow wide floor-too-small tight-activity tight-inbox tight-routines tight-chat no-color term-dumb ascii-activity ascii-inbox ascii-routines ascii-chat ascii-overlay; do rg -q "^\| B[0-9]{2} \| $s \|" $F/inventory.md \|\| echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c '\| (yes\|unreachable: [^|]+) \|$'` prints nothing |
| REQ-002 | `$H/capture.sh` | None. The check reads the files | `bash $H/capture.sh --set before` exits 0 on two runs in a row and both runs leave the same `ls $CB/emulated` name list. `rg -n 'launchctl\|brew \|curl \|wget \|pkill\|killall\|LaunchAgents\|\.local/state/system-skilled-bots\|world[.]sh' $H` prints nothing, `rg -n '^\s*export (HOME\|XDG_STATE_HOME\|SKILLED_BOTS_STATE_ROOT\|TMPDIR)\b' $H` prints nothing, `rg -c 'tmux -L' $H/capture.sh` and `rg -c '^trap ' $H/capture.sh` each print at least `1`, and `git status --short -- .skilled` prints nothing after the run |
| REQ-003 | `$H/render.py` | `render.py --self-test` | `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0 |
| REQ-004 | `$CB/emulated/` | None. The check reads the files | `ls $CB/emulated/*.png \| rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && tail -1 $b.txt \| rg -q '^cursor [0-9]+ [0-9]+ [01]$' \|\| echo "missing $b"; done` prints nothing, `rg -c '\| failed \|' $CB/index.md` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing |
| REQ-005 | `$CB/window/` | None. The check reads the files | `ls $CB/window/*.png \| rg -c .` prints `7` and `rg '^\| [0-9]{2} \|' $CB/index.md \| rg 'window/' \| rg -v -c '\([0-9]+x[0-9]+\)'` prints nothing, or AC-005 reads `Waived` with a decision row in its Waiver cell and `rg -c '^window: no (Screen Recording\|Automation) permission' $CB/index.md` prints `1` |
| REQ-006 | `$CB/index.md` and `$CB/contact-sheet.html` | None. The check reads the files | `rg -c '^Head: [0-9a-f]{40}$' $CB/index.md` and `rg -c '^bots-ui: ' $CB/index.md` each print `1`, `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated\|window)/[^"]+\.png"' $CB/contact-sheet.html \| rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png 2>/dev/null \| rg -c .`, and `rg -c 'src="(/\|https?:)\|<script' $CB/contact-sheet.html` prints nothing |
| REQ-007 | The child's commits | None. The check reads the files | `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -v '^\.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/' \| rg -c '^\.skilled/'` prints nothing |
| REQ-008 | `$F/inventory.md` and `$CA/emulated/` | None. The check reads the files | `After base:` under `### Gates` names that head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, and the REQ-004 checks with `$CA` for `$CB`, `A` for `B` and `After base:` for `Base:` |
| REQ-009 | `$CA/window/`, `$CA/index.md` and `$CA/contact-sheet.html` | None. The check reads the files | The REQ-005 and REQ-006 checks with `$CA` for `$CB` (and AC-009 for AC-005) |
| REQ-010 | `$F/evidence/review.md` | None. The check reads the files | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | `$F/acceptance-criteria.md` | None. The check reads the files | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 020.007 merged | Internal | Red until it merges | The after set cannot run, so W8 to W13 wait and the after-set rows stay `Unmet` |
| tmux 3.8 | Internal | Green | No private session per shot, so no emulated shot is taken |
| PIL 11.3.0 and Menlo | Internal | Green | `render.py` cannot draw a PNG, so no emulated shot exists |
| Screen Recording permission for Terminal.app or the shell | External | Unknown until T007 runs | The window set cannot run, so REQ-005 and REQ-009 stay `Unmet` (D9) |
| Automation permission for osascript | External | Unknown until T007 runs | The window set cannot run, D9 |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review, so REQ-010 cannot pass. A usage limit stops the review and is reported (D11) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a failed check, or a capture that touched state outside its temp root.
- **Procedure**: revert this child's commits in reverse order, newest first. Nothing outside this folder changes, so the revert is clean.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Before set, W1 to W7 ──► HANDOFF BEFORE-SET ──► 020.007 merged ──► After set, W8 to W13
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup, T000 | Nothing | W1, which needs the `Base:` sha |
| Before set, W1 to W7 | Nothing. It runs on the integration head as it stands and waits for no crate child (Q071) | The after set, which re-derives its table from the 020.007 merge head |
| After set, W8 to W13 | 020.007 merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order | The close of 008 and the 020 map row for 008 |

008 writes no crate file, so it holds no crate file order (PD-1) and no shared file.
<!-- /ANCHOR:phase-deps -->

---
