---
title: "Feature Specification: Phase 8: screen-captures"
description: "Plans the capture of every screen and UI state of the `bots-ui` terminal app as PNG in two sets, a before set taken now and an after set taken once 020.007 has merged, each with an inventory, an index and a contact sheet."
trigger_phrases:
  - "screen captures"
  - "phase 8 screen captures"
  - "bots-ui screenshots"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 8: screen-captures

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 8 of 8 |
| **Predecessor** | `007-composer-extras` |
| **Successor** | None |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and both sets are committed with their index and contact sheet. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the 020 terminal UX build, the last of its eight children.

**Scope Boundary**: Every screen and UI state of `bots-ui`, captured as PNG in two sets. The before set is taken now at the `Base:` sha, before any 020 crate change (Q071). The after set is taken once 020.007 has merged into `system-skilled-bots`. The child closes only after the after set (D1). It writes no file under `.skilled/`, because the harness is spec-folder tooling under `$H` and not product code, and it holds no crate file order and no shared file, because it only reads the crate and runs its release binary (D2).

**Dependencies**:
- Before set: no wait (operator, Q071: "Now"). It runs on the integration head as it stands and does not wait for 019.003, for 001's approval or for any crate child.
- After set: 020.007 merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order.
- 008 writes no crate file, so it holds no crate file order (PD-1) and no shared file.

**Deliverables**:
- The capture harness under `scratch/capture`: `capture.sh`, `render.py`, `window.sh`, `sheet.py`, `shots-before.tsv` and `shots-after.tsv`.
- `inventory.md`, the inventory of every screen and UI state derived from the crate source.
- The before set at `captures/before` with its `index.md` and `contact-sheet.html`.
- The after set at `captures/after` with its `index.md` and `contact-sheet.html`.
- `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator asked on 2026-12-02: "Also we need to make screenshots of every single screen and ui ux part of the custom terminal app we made, do this through computer use or emulation". The operator wants a picture of every screen and UI part of the `bots-ui` terminal app. None exists. The 020 build will change the key map, add a help overlay, markdown replies and history search, so a record taken only after the build loses the before state.

### Purpose
A re-runnable capture harness, an inventory of every screen and UI state derived from the crate source, a before set taken now and an after set taken once 020.007 has merged, each set with an index and a contact sheet.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `ba0d80ba49b`, from the repository root.

```text
$ find specs/system-skilled-bots/003-openbot-parity-build -name '*.png' | rg -c .
(exit 1)
$ rg -c 'fn tx_' .skilled/crates/bots-tui/tests
(exit 1)
$ rg -n 'pub const MIN_COLS|pub const MIN_ROWS|^const WIDE|^const DETAIL_BAND' .skilled/crates/bots-tui/src/view
.skilled/crates/bots-tui/src/view/mod.rs:34:pub const MIN_COLS: u16 = 24;
.skilled/crates/bots-tui/src/view/mod.rs:37:pub const MIN_ROWS: u16 = 8;
.skilled/crates/bots-tui/src/view/panes.rs:36:const WIDE: u16 = 120;
.skilled/crates/bots-tui/src/view/panes.rs:39:const DETAIL_BAND: u16 = 48;
```

No picture of the screen exists in the packet, and no 020 row is built yet, so a before set taken now shows the screen as the 020 build finds it. The crate's `design/mockups.md` frames are hand-drawn text and its tests assert text, never pixels.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Build the capture harness under `scratch/capture`: `capture.sh`, `render.py`, `window.sh`, `sheet.py`, `shots-before.tsv` and `shots-after.tsv`.
- Write `inventory.md`, the inventory of every screen and UI state derived from the crate source.
- Take the before set at `captures/before`, with its `index.md` and `contact-sheet.html`.
- Take the after set at `captures/after`, with its `index.md` and `contact-sheet.html`.
- Record the review rows in `evidence/review.md`.

### Decisions

| D | Decision |
|---|---|
| D1 | Scope: every screen and UI state of `bots-ui`, captured as PNG in two sets. The before set is taken now at the `Base:` sha, before any 020 crate change (Q071). The after set is taken once 020.007 has merged into `system-skilled-bots`. The child closes only after the after set. |
| D2 | Writes no file under `.skilled/`. The harness is spec-folder tooling under `$H`, not product code. 008 holds no crate file order and no shared file, because it only reads the crate and runs its release binary. |
| D3 | Both methods (Q072). The emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG. The real-window set uses the `screencapture` fallback (Q073): one Terminal.app window opened by `osascript` (`do script`) attaches to the same tmux session and is shot with `screencapture -l <window id> -o -x`, then closed by the id it recorded. Keys always go through `tmux send-keys`, so no Accessibility permission is needed. No computer use. |
| D4 | Emulation: tmux 3.8 on a private socket `tmux -L bots-cap-<pid>-<random>` with `-f /dev/null`, `status off`, `default-terminal xterm-256color`, `window-size manual` and `resize-window -x <cols> -y <rows>` per shot, one uniquely named session per shot. Each shot is saved with `tmux capture-pane -e -p` into `<shot>.ans` and plain `capture-pane -p` into `<shot>.txt`. |
| D5 | Rendering: `$H/render.py` turns an `.ans` into a PNG with PIL 11.3.0 and the system Menlo font `/System/Library/Fonts/Menlo.ttc`. It handles SGR bold, reverse, 16-colour, 256-colour and truecolor foreground and background, and the box-drawing glyphs. `python3 -I $H/render.py --self-test` prints `self-test ok`. |
| D6 | Data: the crate's fake bots CLI `$CR/tests/fixtures/bots` and its payloads, reached through a harness shim the harness writes at `<tmp>/tree/.skilled/bin/bots.cjs`, because the screen runs `node <skilled tree>/.skilled/bin/bots.cjs` (`src/cli.rs:71`). The shim reads the scenario name from `<tmp>/scenario` on every call, so the harness switches Rows (`ok`), Loading (`slow`), Error (`fail-<verb>`) and Empty and the first-run page (`empty`) between key presses. `bots-ui` runs with `--repo <tmp>/repo --skilled-tree <tmp>/tree`, and `HOME`, `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT` point inside the same `mktemp -d` root. A state the fake CLI cannot reach may use a copy of 017's `world.sh` (`mkworld` and `pbots` only, never `sbots`, which uses the real home for launchd). A state that still needs a product change is listed in the inventory as unreachable with its reason, never skipped silently. |
| D7 | Sizes: every shot is 140 columns by 40 rows unless its inventory row names another size. The narrow row is 100 by 30, under the `WIDE` breakpoint of 120 columns (`src/view/panes.rs:36`), so no detail column draws. The wide row is 140 by 40, with the detail column of `DETAIL_BAND` 48 (`src/view/panes.rs:39`). The floor row is 23 by 8, one column under `MIN_COLS` 24 (`src/view/mod.rs:34`), which draws `Too small · Ctrl+D exit`. The `NO_COLOR` row runs with `NO_COLOR=1`. |
| D8 | Settle and names. After each key the harness polls `capture-pane -p` every 200 ms until two reads in a row match, at most 10 seconds. A shot that never settles keeps its last frame and its index row reads `unsettled`. Before-set inventory rows are `B01` upward and after-set rows `A01` upward. A shot is `<nn>-<state>` with `nn` the row's two digits and `state` the row's kebab-case name, with `.png`, `.ans` and `.txt` side by side in `<set>/emulated/` and the window shot at `<set>/window/<nn>-<state>.png`. |
| D9 | Window set: the main screens only, seven shots per set: Activity, Inbox, Routines and Chat with rows, the answer flow, the first-run page and one overlay. If `screencapture` fails for lack of Screen Recording permission (a non-zero exit, no file, or a shot whose pixels inside the frame are all one colour), the harness does not retry in a loop. It writes `window: no Screen Recording permission` into the set's `index.md`, finishes the emulated set and reports. The window acceptance row then stays `Unmet` until the operator grants the permission or waives the row by a decision row. |
| D10 | Host safety: no `launchctl`, `brew`, keychain or network call, and no write to `~/Library/LaunchAgents` or to the real state root `~/.local/state/system-skilled-bots`. tmux runs only on the private socket, and the harness kills only that server (`tmux -L <name> kill-server`) and only pids it started, never by name or by pattern. The Terminal.app script closes only the window whose id it recorded. The harness never deletes its temp root: it prints the path, and the orchestrator removes it with `clean-path.sh`. A `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` is not a suite and needs no lock. |
| D11 | Executors and review: Vibe `deepseek-flash` workers at thinking max, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set, each row in `$F/evidence/review.md` ending `\| fable \| medium \| pass \|` or `\| fail \|`. No Opus stand-in (PD-22): a Fable usage limit stops the review and is reported. |

### Out of Scope
- Any file under `.skilled/` - D2 bars it, because the harness is spec-folder tooling and not product code.
- Any TX row or `fn tx_` test - 008 owns no TX row and adds no crate test.
- Any crate or fixture change - 008 only reads the crate and runs its release binary.
- Computer use (Q073) - the real-window part uses the `screencapture` fallback, because computer-use tools are not connected.
- Any change to the real state root - D10 bars a write to `~/.local/state/system-skilled-bots`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/capture/capture.sh` | Create | The driver. `bash $H/capture.sh --set before` or `--set after`, with `--only <nn>` for one shot. Builds the temp world and the shim, reads the set's shot list, runs each shot in its own tmux session on the private socket, writes the `.ans` and `.txt`, calls `render.py`, calls `window.sh` for each row marked for the window set, and prints its temp root at the end. |
| `scratch/capture/shots-before.tsv` and `scratch/capture/shots-after.tsv` | Create | The shot lists, tab separated: `nn`, `state`, `cols`, `rows`, `scenario`, `env` (`-` or `NO_COLOR=1`), `window` (`yes` or `no`) and `keys` (space-separated `tmux send-keys` key names). Written from the inventory's `yes` rows. |
| `scratch/capture/render.py` | Create | The `.ans` to PNG renderer with `--self-test` (D5). |
| `scratch/capture/window.sh` | Create | One real-window shot: `bash $H/window.sh <socket> <session> <out.png> <cols> <rows>` opens one Terminal.app window attached to that tmux session, shoots it, detaches and closes only that window (D3, D9). |
| `scratch/capture/sheet.py` | Create | `python3 -I $H/sheet.py --set before` or `--set after` writes the set's `index.md` and `contact-sheet.html`. |
| `inventory.md` | Create | The inventory. A `## Before set` table of `B` rows and, in Phase 3, a `## After set` table of `A` rows re-derived from the source at the 020.007 merge head. Columns: `\| Row \| State \| Reached by \| Size \| Source \| Shot \|`. `Reached by` names the scenario and the key sequence, `Source` names the drawing line as `src/<file>.rs:<line>`, and `Shot` reads `yes` or `unreachable: <reason>`. |
| `captures/before/index.md` | Create | One row per shot: `\| Shot \| State \| Keys \| Size \| Emulated \| Window \|`, plus the `window:` outcome line. |
| `captures/before/contact-sheet.html` | Create | One self-contained HTML page with inline CSS, no script and no external URL, showing every PNG of the set with its caption, each image by relative path (`emulated/<nn>-<state>.png` or `window/<nn>-<state>.png`). |
| `captures/after/index.md` | Create | One row per shot: `\| Shot \| State \| Keys \| Size \| Emulated \| Window \|`, plus the `window:` outcome line. |
| `captures/after/contact-sheet.html` | Create | One self-contained HTML page with inline CSS, no script and no external URL, showing every PNG of the set with its caption, each image by relative path (`emulated/<nn>-<state>.png` or `window/<nn>-<state>.png`). |
| `captures/before/` | Create | The before set's PNG, ANS and TXT shots, under `emulated/` and `window/` (D8). |
| `captures/after/` | Create | The after set's PNG, ANS and TXT shots, under `emulated/` and `window/` (D8). |
| `evidence/review.md` | Create | The review rows (D11). |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build; F=$N/008-screen-captures
CR=.skilled/crates/bots-tui; H=$F/scratch/capture; CB=$F/captures/before; CA=$F/captures/after
```

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance check |
|----|-------------|------------------|
| REQ-001 | `$F/inventory.md` holds the `## Before set` table, derived from the crate source at the `Base:` sha, covering every state the list above names, each row with its scenario and keys, its size, its source line and `yes` or an unreachable reason. | `for s in Activity Inbox Routines Chat Loading Error Stale Empty Rows header tabs banner footer overlay answer first-run composer narrow wide floor NO_COLOR; do rg -qi -- "$s" $F/inventory.md \|\| echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c '\| (yes\|unreachable: [^\|]+) \|$'` prints nothing |
| REQ-002 | The harness re-runs end to end and keeps every host-safety rule of D10. | `bash $H/capture.sh --set before` exits 0 twice in a row, `rg -n 'launchctl\|brew \|security \|curl \|wget \|pkill\|killall\|LaunchAgents\|\.local/state/system-skilled-bots' $H` prints nothing, `rg -c 'tmux -L' $H/capture.sh` prints at least `1` and `git status --short -- .skilled` prints nothing after the run |
| REQ-003 | The renderer draws bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼` in Menlo, and its self-test checks one pixel of each colour kind. | `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0 |
| REQ-004 | The emulated before set holds one PNG per `yes` row of the before table, each with its `.ans` and `.txt`, taken at a `Base:` sha where no 020 row is built. | `ls $CB/emulated/*.png \| rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && test -s $b.txt \|\| echo "missing $b"; done` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing |
| REQ-005 | The real-window before set holds the seven main-screen shots of D9 in `$CB/window/`, or the permission failure is recorded and the row stays `Unmet` (D9). | `ls $CB/window/*.png \| rg -c .` prints `7` |
| REQ-006 | `$CB/index.md` holds one row per shot and `$CB/contact-sheet.html` shows every PNG of the set by relative path, with no script and no external URL. | `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated\|window)/[^"]+\.png"' $CB/contact-sheet.html \| rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png \| rg -c .`, and `rg -c 'src="(/\|https?:)\|<script' $CB/contact-sheet.html` prints nothing |
| REQ-007 | No commit of this child writes a file under `.skilled/` (D2). | `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -c '^\.skilled/'` prints nothing |
| REQ-008 | Once 020.007 has merged, `$F/inventory.md` holds the `## After set` table of `A` rows re-derived from the source at that head, including every state the 020 build adds, and the emulated after set holds one PNG per `yes` row with its `.ans` and `.txt`. | `After base:` under `### Gates` in `implementation-summary.md` names the head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, `ls $CA/emulated/*.png \| rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, and the `.ans` and `.txt` loop of REQ-004 on `$CA` prints nothing |
| REQ-009 | The after set has its seven real-window shots, its `index.md` and its `contact-sheet.html`, held to the REQ-005 and REQ-006 checks. | The REQ-005 and REQ-006 checks with `$CA` in place of `$CB` |
| REQ-010 | One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set record a pass and no open fail (D11). | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | Strict validation passes and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `inventory.md` holds the `## Before set` table, derived from the crate source at the `Base:` sha, covering every state the list names, each row with its scenario and keys, its size, its source line and `yes` or an unreachable reason.
- **SC-002**: The harness re-runs end to end and keeps every host-safety rule of D10.
- **SC-003**: The renderer draws bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs in Menlo, and its self-test prints `self-test ok`.
- **SC-004**: The emulated before set holds one PNG per `yes` row of the before table, each with its `.ans` and `.txt`, taken at a `Base:` sha where no 020 row is built.
- **SC-005**: The real-window before set holds the seven main-screen shots of D9 in `captures/before/window/`, or the permission failure is recorded and the row stays `Unmet`.
- **SC-006**: `captures/before/index.md` holds one row per shot and `captures/before/contact-sheet.html` shows every PNG of the set by relative path, with no script and no external URL.
- **SC-007**: No commit of this child writes a file under `.skilled/`.
- **SC-008**: Once 020.007 has merged, `inventory.md` holds the `## After set` table of `A` rows re-derived from the source at that head, and the emulated after set holds one PNG per `yes` row with its `.ans` and `.txt`.
- **SC-009**: The after set has its seven real-window shots, its `index.md` and its `contact-sheet.html`, held to the SC-005 and SC-006 checks.
- **SC-010**: One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set record a pass and no open fail.
- **SC-011**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | Screen Recording permission is missing for `screencapture` | High | D9: no retry loop, the outcome is recorded, the emulated set still finishes and the coordinator asks the operator |
| Risk | A spinner or timer never lets two reads match | Med | D8: a 10-second cap, the last frame is kept and the index row reads `unsettled` |
| Risk | A state needs a product change to reach | Med | D6: it is listed as unreachable with its reason, never skipped silently |
| Risk | A capture run touches the real state root or another unit's `bots-ui` | High | D10: temp roots, a private tmux socket, kill only own server and pids, never by name or pattern |
| Dependency | 020.007 merged | The after set cannot run | The before set closes first at `HANDOFF BEFORE-SET`, and the after-set rows stay `Unmet` until then |
| Dependency | Fable 5.2 medium | No review | D11: a usage limit stops the review and is reported |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: One shot settles within 10 seconds, because the harness polls `capture-pane -p` every 200 ms until two reads in a row match and stops at the cap (D8).

### Security
- **NFR-S01**: No network call and no credential, because D10 bars a network call and no file carries a token.

### Reliability
- **NFR-R01**: The harness re-runs end to end and kills only its own tmux server, on the private socket and by the name it started (D10).

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- /ANCHOR:edge-cases -->

- Unsettled frame: a shot that never settles keeps its last frame and its index row reads `unsettled` (D8).
- Missing Screen Recording permission: `screencapture` fails with a non-zero exit, no file, or a shot whose pixels inside the frame are all one colour, so the harness writes `window: no Screen Recording permission` into the set's `index.md`, finishes the emulated set and reports, and the window row stays `Unmet` (D9).
- A state that needs a product change: it is listed in the inventory as unreachable with its reason, never skipped silently (D6).

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- /ANCHOR:complexity -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | The harness files under `scratch/capture`, the inventory and two capture sets with their index and contact sheet, with no crate file and no shared file (D2) |
| Risk | 6/25 | A real-window shot needs Screen Recording permission, a frame may never settle and a state may need a product change, each with a recorded outcome (D6, D8, D9) |
| Research | 4/20 | The crate source names every state and its drawing line, and the sheet holds the sizes and the fake CLI (D6, D7) |
| **Total** | **18/70** | **Level 2** |

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- /ANCHOR:questions -->

- None block the plan.
- Q070 to Q074 in `../../decision-record.md` hold the operator's answers.

---
