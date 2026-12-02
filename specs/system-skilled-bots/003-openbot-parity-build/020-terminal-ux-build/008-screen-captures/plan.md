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
| **Storage** | Temp roots from `mktemp -d` for the world, and the PNG, ANS and TXT shots under `captures/` |
| **Testing** | `render.py --self-test`, the count checks of the acceptance rows and `validate.sh --strict` |

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$F` for `$N/008-screen-captures`, `$CR` for `.skilled/crates/bots-tui`, `$H` for `$F/scratch/capture`, `$CB` for `$F/captures/before`, `$CA` for `$F/captures/after` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Overview
The operator wants a picture of every screen and UI part of the `bots-ui` terminal app, and none exists. The 020 build will change the key map, add a help overlay, markdown replies and history search, so a record taken only after the build loses the before state. This child builds a re-runnable capture harness under `$H`, an inventory of every screen and UI state derived from the crate source, a before set taken now at the `Base:` sha and an after set taken once 020.007 has merged, each set with an index and a contact sheet (D1). It writes no file under `.skilled/`, because the harness is spec-folder tooling and not product code (D2). Both methods run (D3): the emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG, and the real-window set opens one Terminal.app window by `osascript` and shoots it with `screencapture -l <window id> -o -x`, with keys always through `tmux send-keys` so no Accessibility permission is needed. The data comes from the crate's fake bots CLI `$CR/tests/fixtures/bots` through a harness shim at `<tmp>/tree/.skilled/bin/bots.cjs`, which reads the scenario name from `<tmp>/scenario` on every call, and every run keeps `HOME`, `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT` inside one `mktemp -d` root (D6).
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] `Base: <sha>` is written in `implementation-summary.md` from `git rev-parse HEAD`
- [ ] `rg -c 'fn tx_' $CR/tests` prints nothing at that sha, so the before set shows the screen as the 020 build finds it
- [ ] tmux 3.8, PIL 11.3.0 and the system Menlo font `/System/Library/Fonts/Menlo.ttc` are present

### Definition of Done
- [ ] REQ-001: `$F/inventory.md` holds the `## Before set` table with every named state, its scenario and keys, its size, its source line and `yes` or an unreachable reason
- [ ] REQ-002: `bash $H/capture.sh --set before` exits 0 twice in a row and `git status --short -- .skilled` prints nothing after the run
- [ ] REQ-003: `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0
- [ ] REQ-004: the emulated before set holds one PNG per `yes` row of the before table, each with its `.ans` and `.txt`
- [ ] REQ-005: `ls $CB/window/*.png | rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9)
- [ ] REQ-006: `$CB/index.md` holds one row per shot and `$CB/contact-sheet.html` shows every PNG by relative path with no script and no external URL
- [ ] REQ-007: no commit of this child writes a file under `.skilled/` (D2)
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
- **`$H/capture.sh`**: The driver. `bash $H/capture.sh --set before` or `--set after`, with `--only <nn>` for one shot. Builds the temp world and the shim, reads the set's shot list, runs each shot in its own tmux session on the private socket, writes the `.ans` and `.txt`, calls `render.py`, calls `window.sh` for each row marked for the window set, and prints its temp root at the end
- **`$H/shots-before.tsv` and `$H/shots-after.tsv`**: The shot lists, tab separated: `nn`, `state`, `cols`, `rows`, `scenario`, `env` (`-` or `NO_COLOR=1`), `window` (`yes` or `no`) and `keys` (space-separated `tmux send-keys` key names). Written from the inventory's `yes` rows
- **`$H/render.py`**: The `.ans` to PNG renderer with `--self-test` (D5)
- **`$H/window.sh`**: One real-window shot. `bash $H/window.sh <socket> <session> <out.png> <cols> <rows>` opens one Terminal.app window attached to that tmux session, shoots it, detaches and closes only that window (D3, D9)
- **`$H/sheet.py`**: `python3 -I $H/sheet.py --set before` or `--set after` writes the set's `index.md` and `contact-sheet.html`
- **`$F/inventory.md`**: The inventory. A `## Before set` table of `B` rows and, in Phase 3, a `## After set` table of `A` rows re-derived from the source at the 020.007 merge head. Columns: `| Row | State | Reached by | Size | Source | Shot |`. `Reached by` names the scenario and the key sequence, `Source` names the drawing line as `src/<file>.rs:<line>`, and `Shot` reads `yes` or `unreachable: <reason>`
- **`<set>/index.md`**: One row per shot: `| Shot | State | Keys | Size | Emulated | Window |`, plus the `window:` outcome line
- **`<set>/contact-sheet.html`**: One self-contained HTML page with inline CSS, no script and no external URL, showing every PNG of the set with its caption, each image by relative path (`emulated/<nn>-<state>.png` or `window/<nn>-<state>.png`)

### Data Flow
`capture.sh` builds the temp world and the shim, starts `bots-ui` in a private tmux session, sends the keys of the shot's row, waits for the frame to settle, then saves the frame as `<shot>.ans` and `<shot>.txt`. `render.py` turns the `.ans` into `<shot>.png`. `window.sh` shoots the main screens in a real Terminal window. `sheet.py` writes the set's `index.md` and `contact-sheet.html`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child adds a capture harness and two sets of shots, so every file it creates is named here beside the product tree it only reads.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$H/capture.sh` | The driver that builds the temp world and the shim, runs each shot in its own tmux session and calls `render.py` and `window.sh` | create | REQ-002, `bash $H/capture.sh --set before` exits 0 twice in a row |
| `$H/shots-before.tsv` | The before shot list, written from the inventory's `yes` rows | create | REQ-004, its row count equals the `yes` rows of the before table |
| `$H/shots-after.tsv` | The after shot list, written from the after table's `yes` rows | create | REQ-008, its row count equals the `yes` rows of the after table |
| `$H/render.py` | The `.ans` to PNG renderer with `--self-test` | create | REQ-003, `python3 -I $H/render.py --self-test` prints `self-test ok` |
| `$H/window.sh` | One real-window shot through `osascript` and `screencapture` | create | REQ-005, `ls $CB/window/*.png \| rg -c .` prints `7` |
| `$H/sheet.py` | Writes the set's `index.md` and `contact-sheet.html` | create | REQ-006, the index row count equals the emulated PNG count |
| `$F/inventory.md` | The before and after tables of every screen and UI state | create | REQ-001 and REQ-008, the state loop prints nothing |
| `$CB/emulated/` | The before set's PNG, ANS and TXT shots | create | REQ-004, one PNG per `yes` row with its `.ans` and `.txt` |
| `$CB/window/` | The before set's seven real-window shots | create | REQ-005, `ls $CB/window/*.png \| rg -c .` prints `7` |
| `$CB/index.md` | One row per before shot plus the `window:` outcome line | create | REQ-006, `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count |
| `$CB/contact-sheet.html` | The before set's self-contained page | create | REQ-006, the image count equals the PNG count and no script or external URL |
| `$CA/emulated/` | The after set's PNG, ANS and TXT shots | create | REQ-008, one PNG per `yes` row with its `.ans` and `.txt` |
| `$CA/window/` | The after set's seven real-window shots | create | REQ-009, the REQ-005 check with `$CA` |
| `$CA/index.md` | One row per after shot plus the `window:` outcome line | create | REQ-009, the REQ-006 check with `$CA` |
| `$CA/contact-sheet.html` | The after set's self-contained page | create | REQ-009, the REQ-006 check with `$CA` |
| `$F/evidence/review.md` | The Fable review rows | create | REQ-010, `rg -c '\| fable \| medium \| pass \|$'` prints at least `2` and no row reads `fail` |
| `.skilled/` | The product tree | none, read only (D2) | REQ-007, the commit check prints nothing |

Required inventories:
- Same-class producers: the four drawing modules under `$CR/src/view/*.rs` and `$CR/src/app.rs`, which the inventory reads for its `Source` column, so `rg -n 'pub const MIN_COLS|pub const MIN_ROWS|^const WIDE|^const DETAIL_BAND' $CR/src/view` names the size constants the size rows cite.
- Consumers of changed symbols: none. Nothing reads the captures except the set's `index.md` and `contact-sheet.html`, and no crate file changes.
- Matrix axes: the set, before or after, the size, 140x40, 100x30 or 23x8, the colour, default or `NO_COLOR=1`, and the method, emulated or window. The required rows are one per `yes` row of each set's table.
- Algorithm invariant: one PNG per `yes` row, and a frame is saved only after two equal `capture-pane -p` reads or the 10-second cap, which leaves the row `unsettled` (D8).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state. T000 is Setup: it writes `Base: <sha>` into `implementation-summary.md` and confirms `rg -c 'fn tx_' $CR/tests` prints nothing at that sha. The before set is W1 to W7 and the after set is W8 to W13.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 to T004, four workers in parallel on disjoint files: `$F/inventory.md`, `$H/render.py`, `$H/capture.sh` and `$H/sheet.py` | REQ-001, REQ-002, REQ-003 and REQ-006 |
| W2 | 2 | T005 and T006, two workers in parallel: `$H/shots-before.tsv` and `$H/window.sh` | REQ-004 and REQ-005 |
| W3 | 1 | T007, build the release binary and run `bash $H/capture.sh --set before` twice | REQ-002, REQ-004 and REQ-005 |
| W4 | 1 | T008, `python3 -I $H/sheet.py --set before` | REQ-006 |
| W5 | 1 | Z1, one Fable 5.2 medium review of the before set into `$F/evidence/review.md` | REQ-010 |
| W6 | 1 | Z2, one fix commit per finding, each with a narrow Fable 5.2 medium re-review row | REQ-010 |
| W7 | 1 | Z3, close the before set: mark AC-001 to AC-007 `Met` with evidence and stop at `HANDOFF BEFORE-SET` | REQ-001 to REQ-007 |
| W8 | 1 | T010, the `## After set` table at the 020.007 merge head | REQ-008 |
| W9 | 1 | T011, `$H/shots-after.tsv` from the after table's `yes` rows | REQ-008 |
| W10 | 1 | T012, rebuild the release binary at the merge head and run `bash $H/capture.sh --set after` | REQ-008 and REQ-009 |
| W11 | 1 | T013, `python3 -I $H/sheet.py --set after` | REQ-009 |
| W12 | 1 | Z4, one narrow Fable 5.2 medium re-review of the after set | REQ-010 |
| W13 | 1 | Z5, close: every acceptance row `Met`, strict validation, the 020 map row for 008 set to `Done` | REQ-011 |

W1 runs four workers on disjoint files, so no two of them touch one file. The after set opens only once 020.007 has merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$F/inventory.md` | None. The check reads the files | `for s in Activity Inbox Routines Chat Loading Error Stale Empty Rows header tabs banner footer overlay answer first-run composer narrow wide floor NO_COLOR; do rg -qi -- "$s" $F/inventory.md \|\| echo "missing $s"; done` prints nothing, and every `B` row names a `src/<file>.rs:<line>` and ends `yes` or `unreachable: <reason>` |
| REQ-002 | `$H/capture.sh` | None. The check reads the files | `bash $H/capture.sh --set before` exits 0 twice in a row, `rg -n 'launchctl\|brew \|security \|curl \|wget \|pkill\|killall\|LaunchAgents\|\.local/state/system-skilled-bots' $H` prints nothing and `git status --short -- .skilled` prints nothing after the run |
| REQ-003 | `$H/render.py` | `render.py --self-test` | `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0 |
| REQ-004 | `$CB/emulated/` | None. The check reads the files | `ls $CB/emulated/*.png \| rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, the `.ans` and `.txt` loop prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing |
| REQ-005 | `$CB/window/` | None. The check reads the files | `ls $CB/window/*.png \| rg -c .` prints `7` |
| REQ-006 | `$CB/index.md` and `$CB/contact-sheet.html` | None. The check reads the files | `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, the image count equals the PNG count and `rg -c 'src="(/\|https?:)\|<script' $CB/contact-sheet.html` prints nothing |
| REQ-007 | The child's commits | None. The check reads the files | `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -c '^\.skilled/'` prints nothing |
| REQ-008 | `$F/inventory.md` and `$CA/emulated/` | None. The check reads the files | `After base:` under `### Gates` names the head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, `ls $CA/emulated/*.png \| rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md` and the `.ans` and `.txt` loop on `$CA` prints nothing |
| REQ-009 | `$CA/window/`, `$CA/index.md` and `$CA/contact-sheet.html` | None. The check reads the files | The REQ-005 and REQ-006 checks with `$CA` in place of `$CB` |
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
