---
title: "Tasks: Phase 8: screen-captures"
description: "Eighteen tasks that build the capture harness and the before set, review it on Fable 5.2 medium, then take the after set once 020.007 has merged and close."
trigger_phrases:
  - "screen captures tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 8: screen-captures

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every task in this file is unticked. Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build; F=$N/008-screen-captures
CR=.skilled/crates/bots-tui; H=$F/scratch/capture; CB=$F/captures/before; CA=$F/captures/after
```

`$H` is the capture harness, `$CB` and `$CA` are the two shot sets and `$CR` is the crate this child reads and never edits (D2). A `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` is not a suite and needs no suite lock (D10).
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T000 Write `Base: <sha>` (`git rev-parse HEAD`) into `$F/implementation-summary.md` and confirm `rg -c 'fn tx_' $CR/tests` prints nothing (exit 1) at that sha. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha and `rg -c 'fn tx_' $CR/tests` prints nothing (exit 1)
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### Before set (no wait, Q071)

The before set runs on the integration head as it stands. It waits for no crate child, for 019.003 or for 001's approval, because the operator chose "Now, and again after 020" (Q071). W1 runs four workers on disjoint files, so no two of them touch one file.

- [ ] T001 [W1] [P] Write `$F/inventory.md` with the `## Before set` table of `B` rows, derived from the crate source at the `Base:` sha, covering the four tabs (Activity, Inbox, Routines, Chat), the five pane states (Loading, Error, Stale, Empty, Rows), the header, the tabs bar, the banner, the footer, every overlay and dialog, the answer flow and each of its typing steps, the first-run page, the chat composer, the narrow and wide widths, the floor and `NO_COLOR`, each row naming its scenario and keys, its size, its source line as `src/<file>.rs:<line>` and `yes` or `unreachable: <reason>` (D1, D6, D7, D8) (`$F/inventory.md`). Verify: `for s in Activity Inbox Routines Chat Loading Error Stale Empty Rows header tabs banner footer overlay answer first-run composer narrow wide floor NO_COLOR; do rg -qi -- "$s" $F/inventory.md || echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md | rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md | rg -v -c '\| (yes|unreachable: [^|]+) \|$'` prints nothing (REQ-001)
- [ ] T002 [W1] [P] Write `$H/render.py`, the `.ans` to PNG renderer that draws bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼` with PIL 11.3.0 and the system Menlo font `/System/Library/Fonts/Menlo.ttc`, and whose `--self-test` checks one pixel of each colour kind (D5) (`$H/render.py`). Verify: `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0 (REQ-003)
- [ ] T003 [W1] [P] Write `$H/capture.sh`, the driver that takes `--set before` or `--set after` and `--only <nn>`, builds the temp world and the shim at `<tmp>/tree/.skilled/bin/bots.cjs`, reads the set's shot list, runs each shot in its own uniquely named tmux session on the private socket `tmux -L bots-cap-<pid>-<random>` with `-f /dev/null`, `status off`, `default-terminal xterm-256color`, `window-size manual` and `resize-window -x <cols> -y <rows>`, saves `capture-pane -e -p` into `<shot>.ans` and `capture-pane -p` into `<shot>.txt`, polls every 200 ms until two reads match at most 10 seconds, calls `render.py`, calls `window.sh` for each row marked for the window set, prints its temp root at the end and keeps every host-safety rule (D4, D6, D7, D8, D10) (`$H/capture.sh`). Verify: `bash $H/capture.sh --set before` exits 0 twice in a row, `rg -n 'launchctl|brew |security |curl |wget |pkill|killall|LaunchAgents|\.local/state/system-skilled-bots' $H` prints nothing, `rg -c 'tmux -L' $H/capture.sh` prints at least `1` and `git status --short -- .skilled` prints nothing after the run (REQ-002)
- [ ] T004 [W1] [P] Write `$H/sheet.py`, which takes `--set before` or `--set after` and writes the set's `index.md` with one row per shot `| Shot | State | Keys | Size | Emulated | Window |` plus the `window:` outcome line, and `contact-sheet.html`, one self-contained page with inline CSS, no script and no external URL, showing every PNG of the set by relative path (D8, D9) (`$H/sheet.py`). Verify: `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated|window)/[^"]+\.png"' $CB/contact-sheet.html | rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png | rg -c .`, and `rg -c 'src="(/|https?:)|<script' $CB/contact-sheet.html` prints nothing (REQ-006)
- [ ] T005 [W2] [P] Write `$H/shots-before.tsv` from the inventory's `yes` rows, tab separated with the columns `nn`, `state`, `cols`, `rows`, `scenario`, `env` (`-` or `NO_COLOR=1`), `window` (`yes` or `no`) and `keys` (space-separated `tmux send-keys` key names) (D6, D7, D8) (`$H/shots-before.tsv`). Verify: `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && test -s $b.txt || echo "missing $b"; done` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing (REQ-004)
- [ ] T006 [W2] [P] Write `$H/window.sh`, one real-window shot: `bash $H/window.sh <socket> <session> <out.png> <cols> <rows>` opens one Terminal.app window by `osascript` (`do script`) attached to that tmux session, shoots it with `screencapture -l <window id> -o -x`, then closes only the window whose id it recorded, and records a missing Screen Recording permission once instead of retrying in a loop (D3, D9) (`$H/window.sh`). Verify: `ls $CB/window/*.png | rg -c .` prints `7` (REQ-005)
- [ ] T007 [W3] Build the release binary with `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml`, which is not a suite and needs no suite lock, then run `bash $H/capture.sh --set before` twice in a row and confirm the second run reproduces the first, recording a missing Screen Recording permission once and never retrying it in a loop (D9, D10) (`$H/capture.sh`, `$CB`). Verify: `bash $H/capture.sh --set before` exits 0 twice in a row (REQ-002), `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md` (REQ-004) and `ls $CB/window/*.png | rg -c .` prints `7` (REQ-005)
- [ ] T008 [W4] Run `python3 -I $H/sheet.py --set before` to write `$CB/index.md` and `$CB/contact-sheet.html` from the shots the run took, with the `window:` outcome line the window step recorded (D8, D9) (`$CB/index.md`, `$CB/contact-sheet.html`). Verify: `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated|window)/[^"]+\.png"' $CB/contact-sheet.html | rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png | rg -c .`, and `rg -c 'src="(/|https?:)|<script' $CB/contact-sheet.html` prints nothing (REQ-006)

### After set (waits for 020.007 merged)

The after set opens only once 020.007 has merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order. Until then AC-008 to AC-011 stay `Unmet`, and the before set has already closed at `HANDOFF BEFORE-SET`.

- [ ] T010 [W8] [P] Add the `## After set` table of `A` rows to `$F/inventory.md`, re-derived from the crate source at the 020.007 merge head and including every state the 020 build adds, each row naming its scenario and keys, its size, its source line as `src/<file>.rs:<line>` and `yes` or `unreachable: <reason>` (D1, D6, D7, D8) (`$F/inventory.md`). Verify: `After base:` under `### Gates` in `implementation-summary.md` names the head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, and the `.ans` and `.txt` loop of REQ-004 on `$CA` prints nothing (REQ-008)
- [ ] T011 [W9] Write `$H/shots-after.tsv` from the after table's `yes` rows, tab separated with the columns `nn`, `state`, `cols`, `rows`, `scenario`, `env` (`-` or `NO_COLOR=1`), `window` (`yes` or `no`) and `keys` (space-separated `tmux send-keys` key names) (D6, D7, D8) (`$H/shots-after.tsv`). Verify: `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md` and the `.ans` and `.txt` loop of REQ-004 on `$CA` prints nothing (REQ-008)
- [ ] T012 [W10] Rebuild the release binary at the merge head with `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml`, which is not a suite and needs no suite lock, then run `bash $H/capture.sh --set after`, recording a missing Screen Recording permission once and never retrying it in a loop (D9, D10) (`$H/capture.sh`, `$CA`). Verify: `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md` (REQ-008) and `ls $CA/window/*.png | rg -c .` prints `7` (REQ-009)
- [ ] T013 [W11] Run `python3 -I $H/sheet.py --set after` to write `$CA/index.md` and `$CA/contact-sheet.html` from the after shots, with the `window:` outcome line the window step recorded (D8, D9) (`$CA/index.md`, `$CA/contact-sheet.html`). Verify: `ls $CA/window/*.png | rg -c .` prints `7`, `rg -c '^\| [0-9]{2} \|' $CA/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated|window)/[^"]+\.png"' $CA/contact-sheet.html | rg -c .` equals `ls $CA/emulated/*.png $CA/window/*.png | rg -c .`, and `rg -c 'src="(/|https?:)|<script' $CA/contact-sheet.html` prints nothing (REQ-009)
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] Z1 [W5] (Fable 5.2 medium, one pass) Review the before set against REQ-001 to REQ-007 and every D-row of this child, and write `$F/evidence/review.md` with rows `| Commit | Finding | Model | Effort | Verdict |`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D11). Verify: `ls $F/evidence/review.md` exits 0 and `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` (REQ-010)
- [ ] Z2 [W6] (Vibe, one worker per finding) One fix commit per finding, each with a narrow Fable 5.2 medium re-review row added to `$F/evidence/review.md` (D11). Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010)
- [ ] Z3 [W7] (Orchestrator) Close the before set: mark AC-001 to AC-007 `Met` with evidence in `$F/acceptance-criteria.md`, write `implementation-summary.md` and stop at `HANDOFF BEFORE-SET`, leaving AC-008 to AC-011 `Unmet` until 020.007 has merged (D1). Verify: `rg -c '^\| AC-00[1-7] \|.*\| Met \|' $F/acceptance-criteria.md` prints `7` and `rg -c '^\| AC-0(08|09|10|11) \|.*\| Unmet \|' $F/acceptance-criteria.md` prints `4` (REQ-011)
- [ ] Z4 [W12] (Fable 5.2 medium, one narrow pass) Re-review the after set against REQ-008 and REQ-009 and add its rows to `$F/evidence/review.md`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D11). Verify: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010)
- [ ] Z5 [W13] (Orchestrator) Close: mark every acceptance row `Met` with evidence, run strict validation, write `implementation-summary.md` and set the 020 map row for 008 to `Done` in `../spec.md` (REQ-011). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-011)
<!-- /ANCHOR:phase-3 -->

---

## Waves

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

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, then on `cli-devin`, and a unit that fails all three is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Reviews are Fable 5.2 medium with no Opus stand-in (D11).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [ ] Every task above is ticked
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] Every acceptance row reads `Met`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, and `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`.
- [ ] `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' | while read c; do git show --name-only --format= $c; done | rg -c '^\.skilled/'` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the eleven decisions, the eleven REQ rows and the files.
- **Plan**: `plan.md` holds the architecture, the harness files, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the eleven acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build and its phase map, whose row 8 for `008-screen-captures/` Z5 sets to `Done`.
- **Decision record**: `../../decision-record.md` holds Q070 to Q074, the operator answers this child follows.
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A P0 item blocks closure. A P1 item needs a recorded reason before it may defer. A P2 item may defer with its reason written in `implementation-summary.md`.

Some checks below pass before the build by design. A doc guard reads this folder's own `spec.md`, `plan.md`, `tasks.md` or `acceptance-criteria.md` and checks that the plan docs agree. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

The before set closes at `HANDOFF BEFORE-SET` with AC-008 to AC-011 still `Unmet`, so every check that reads the after set fails by design until 020.007 has merged.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [ ] CHK-002 [P0] No 020 row is built at that sha: `rg -c 'fn tx_' $CR/tests` prints nothing (exit 1).
- [ ] CHK-003 [P0] The packet holds no picture of the screen yet: `find $P -name '*.png' | rg -c .` prints nothing (exit 1).
- [ ] CHK-004 [P1] The eleven decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `11`.
- [ ] CHK-005 [P1] The before set waits for nothing: `rg -c 'no wait, Q071' $F/tasks.md` prints `1`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] Every harness script parses: `for f in $H/capture.sh $H/window.sh; do bash -n $f || echo "bad $f"; done` prints nothing.
- [ ] CHK-011 [P0] The renderer and the sheet builder parse: `python3 -I -c 'import ast, pathlib, sys; [ast.parse(pathlib.Path(p).read_text()) for p in sys.argv[1:]]' $H/render.py $H/sheet.py` exits 0.
- [ ] CHK-012 [P0] The renderer's self-test passes: `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0.
- [ ] CHK-013 [P1] The harness names no absolute path outside the system font: `rg -n '/Users/|/private/var' $H` prints nothing.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] REQ-001: the before table covers every state: `for s in Activity Inbox Routines Chat Loading Error Stale Empty Rows header tabs banner footer overlay answer first-run composer narrow wide floor NO_COLOR; do rg -qi -- "$s" $F/inventory.md || echo "missing $s"; done` prints nothing.
- [ ] CHK-021 [P0] REQ-002: the harness re-runs end to end: `bash $H/capture.sh --set before` exits 0 twice in a row.
- [ ] CHK-022 [P0] REQ-003: `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0.
- [ ] CHK-023 [P0] REQ-004: `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`.
- [ ] CHK-024 [P0] REQ-005: `ls $CB/window/*.png | rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9).
- [ ] CHK-025 [P0] REQ-006: `rg -c 'src="(/|https?:)|<script' $CB/contact-sheet.html` prints nothing.
- [ ] CHK-026 [P0] REQ-008: `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`.
- [ ] CHK-027 [P0] REQ-009: `ls $CA/window/*.png | rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9).
- [ ] CHK-028 [P0] REQ-010: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] CHK-029 [P0] REQ-011: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this child fixes no finding of a review phase. Its own review findings close in Z2.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No harness file makes a network call: `rg -n 'curl |wget |https?://' $H` prints nothing (D10).
- [ ] CHK-031 [P0] No harness file reads the keychain: `rg -n 'security |keychain|Keychain' $H` prints nothing (D10).
- [ ] CHK-032 [P0] No harness file calls `launchctl` or writes a launch agent: `rg -n 'launchctl|LaunchAgents' $H` prints nothing (D10).
- [ ] CHK-033 [P0] tmux runs only on the private socket: `rg -c 'tmux -L' $H/capture.sh` prints at least `1`, and `rg -n 'tmux (new-session|send-keys|capture-pane|kill-server)' $H` prints nothing (D10).
- [ ] CHK-034 [P0] The harness kills only its own server and pids, never by name or pattern: `rg -n 'pkill|killall|pgrep' $H` prints nothing (D10).
- [ ] CHK-035 [P1] No harness file writes the real state root: `rg -n '\.local/state/system-skilled-bots' $H` prints nothing (D10).
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P0] `spec.md`, `plan.md` and `tasks.md` name the same eleven REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `11`.
- [ ] CHK-041 [P0] The inventory names every state the sheet lists: the REQ-001 check prints nothing.
- [ ] CHK-042 [P1] Each set's `index.md` carries the `window:` outcome line: `rg -c '^window: ' $CB/index.md $CA/index.md` prints `2`.
- [ ] CHK-043 [P1] The 020 map row for 008 reads `Done` at Z5: `rg -c '^\| 8 \| 008-screen-captures/ \|.*\| Done \|' $N/spec.md` prints `1`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P0] The harness sits under `scratch/capture/`: `ls $H/capture.sh $H/render.py $H/sheet.py $H/window.sh $H/shots-before.tsv $H/shots-after.tsv` exits 0.
- [ ] CHK-051 [P0] The shots sit under `captures/before/` and `captures/after/`: `ls -d $CB/emulated $CB/window $CA/emulated $CA/window` exits 0.
- [ ] CHK-052 [P0] Nothing of this child sits under `.skilled/`: `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' | while read c; do git show --name-only --format= $c; done | rg -c '^\.skilled/'` prints nothing (D2).
- [ ] CHK-053 [P1] The harness never deletes its temp root: `rg -n 'rm -rf' $H` prints nothing (D10).
- [ ] CHK-054 [P1] `scratch/` holds the harness and working notes only, and no doc links into it: `rg -c '](scratch/' $F/spec.md $F/plan.md $F/tasks.md` prints nothing.
- [ ] CHK-055 [P2] Every shot name follows `<nn>-<state>` with the row's two digits and its kebab-case name: `for p in $CB/emulated/*.png; do b=$(basename "$p" .png); rg -q "^\| ${b%%-*} \|" $CB/index.md || echo "bad $b"; done` prints nothing (D8).
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 26 | 0/26 |
| P1 Items | 8 | 0/8 |
| P2 Items | 1 | 0/1 |

**Verification Date**: Not yet run
<!-- /ANCHOR:summary -->

---
