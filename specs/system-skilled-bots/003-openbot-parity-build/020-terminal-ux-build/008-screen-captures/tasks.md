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
CR=.skilled/skills/system-skilled-bots/runtime/bots-tui; H=$F/scratch/capture; CB=$F/captures/before; CA=$F/captures/after
PY=/usr/bin/python3
```

`$H` is the capture harness, `$CB` and `$CA` are the two shot sets and `$CR` is the crate this child reads and never edits (D2). `$PY` is `/usr/bin/python3`, the interpreter `render.py` and `sheet.py` run under, because PIL 11.3.0 lives only in the user site `~/Library/Python/3.9` (D5). A `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` is not a suite and needs no suite lock (D10).
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm the `Base:` line in `$F/implementation-summary.md` holds `7c60db54594a9f49e948e52d4949bdf54e4cdddc` and that `git grep -c 'fn tx_' 7c60db54594a9f49e948e52d4949bdf54e4cdddc -- $CR/tests` prints nothing, because the line is written at plan time and the crate is unchanged from `ba0d80ba49b` at that sha (`$F/implementation-summary.md`). Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints `7c60db54594a9f49e948e52d4949bdf54e4cdddc` and `git grep -c 'fn tx_' 7c60db54594a9f49e948e52d4949bdf54e4cdddc -- $CR/tests` prints nothing
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### Before set (no wait, Q071)

The before set runs on the integration head as it stands. It waits for no crate child, for 019.003 or for 001's approval, because the operator chose "Now, and again after 020" (Q071). W1 runs four workers on disjoint files, so no two of them touch one file.

- [x] T001 [W1] [P] Write `$F/inventory.md` with the `## Before set` table of `B` rows, derived from the crate source at the `Base:` sha, with one row for every one of the 87 required slugs and any more the source draws, each row naming its scenario map and steps, its size, the `src/<file>.rs:<line>` that draws it and `yes` or `unreachable: <reason>` (D1, D6, D7, D8) (`$F/inventory.md`). Its `overlay-sending`, `overlay-refused` and `status-rerun` rows are `yes`, reached by the Specified shot rows of `spec.md`. Verify: `for s in activity-loading activity-error activity-stale activity-empty activity-rows inbox-loading inbox-error inbox-stale inbox-empty inbox-rows routines-loading routines-error routines-stale routines-empty routines-rows chat-loading chat-error chat-stale chat-empty chat-rows chat-no-bots chat-no-bot chat-picker-bots chat-picker-conversations chat-typing chat-sending chat-working chat-unanswered chat-parked chat-failed chat-redacted chat-earlier-newer first-run header header-status-failed header-stale header-listener-down tabs-bar banner status-working status-failure-line status-rerun status-notice status-exit-hint footer-main footer-inbox footer-list footer-overlay footer-palette footer-too-small footer-chat footer-help overlay-approval overlay-question overlay-typing overlay-sending overlay-refused overlay-gone overlay-grant-row overlay-grant-confirm inbox-approved inbox-denied inbox-answered inbox-expired-note palette palette-filter palette-confirm-panel palette-confirm-compact help-panel row-filter row-filter-miss detail-wide no-row-selected narrow wide floor-too-small tight-activity tight-inbox tight-routines tight-chat no-color term-dumb ascii-activity ascii-inbox ascii-routines ascii-chat ascii-overlay; do rg -q "^\| B[0-9]{2} \| $s \|" $F/inventory.md || echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md | rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md | rg -v -c '\| (yes|unreachable: [^|]+) \|$'` prints nothing (REQ-001)
- [x] T002 [W1] [P] Write `$H/render.py`, the `.ans` to PNG renderer that runs as `/usr/bin/python3 <absolute path of render.py>`, never with `-I` and with the real `HOME`, because PIL 11.3.0 is installed only in the user site `~/Library/Python/3.9`, which `-I` and a temp `HOME` both hide, and `/opt/homebrew/bin/python3` has no PIL. It handles SGR 0, 1, 2 (dim), 7 (reverse), 22, 27, 30 to 37, 39, 40 to 47, 49, 90 to 97, 100 to 107, `38;5;n`, `48;5;n`, `38;2;r;g;b` and `48;2;r;g;b`, and advances each cell by its display width, two cells for an East Asian wide character. It draws in Menlo (`/System/Library/Fonts/Menlo.ttc`), which holds every glyph the crate draws at the base sha: `─ │ ┌ ┐ └ · … ↑ ↓ → ← › ❯ ✓ ✗ ○ ↻ –`. For a glyph Menlo lacks, such as the braille spinner frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` that 020.002 adds, it falls back to `/System/Library/Fonts/Apple Symbols.ttf`, and a glyph neither font holds is a hard error. A fallback glyph wider or taller than its cell, such as an Apple Symbols braille frame drawn 14 px wide against a 12 px Menlo cell, is scaled down to fit inside its cell and centred there, so it never spills into the next cell. The self-test holds one braille frame and checks that the cell after it keeps the background colour. It draws the caret cell reversed when the `.txt` line `cursor <x> <y> <flag>` has flag `1`. `--self-test` renders a synthetic sample holding each SGR kind, the glyph set and a caret, plus one real `capture-pane -e` sample kept at `$H/selftest/sample.ans`, checks one pixel per colour kind and the caret cell, and prints `self-test ok` (D5) (`$H/render.py`). Verify: `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0 (REQ-003)
- [x] T003 [W1] [P] Write `$H/capture.sh`, the driver that takes `--set before` or `--set after` and `--only <nn>`, builds the temp root and the shim at `<tmp>/tree/.skilled/bin/bots.cjs`, reads the set's shot list, runs each shot in its own uniquely named tmux session on the private socket `tmux -L bots-cap-<pid>-<random>` with `-f /dev/null`, `status off`, `default-terminal xterm-256color`, `window-size manual` and `resize-window -x <cols> -y <rows>`, saves `capture-pane -e -p` into `<shot>.ans` and `capture-pane -p` into `<shot>.txt`, reads the caret with `tmux -L <socket> display -p -t <pane> '#{cursor_x} #{cursor_y} #{cursor_flag}'` and appends it to the `.txt` as its last line `cursor <x> <y> <flag>`, polls `capture-pane -p` every 200 ms until the shot's expected text shows and only then until two reads in a row match, each wait at most 10 seconds, marks a shot `failed` when either wait runs out and exits non-zero after the other shots, saves a `nosettle` shot as soon as its expected text shows, calls `render.py`, calls `window.sh` for each row marked for the window set, prints its temp root at the end and keeps every host-safety rule (D4, D6, D7, D8, D10) (`$H/capture.sh`). Verify (local): `bash -n $H/capture.sh` exits 0, `rg -n 'launchctl|brew |curl |wget |pkill|killall|LaunchAgents|\.local/state/system-skilled-bots' $H` prints nothing, `rg -n '^\s*export (HOME|XDG_STATE_HOME|SKILLED_BOTS_STATE_ROOT|TMPDIR)\b' $H` prints nothing, and `rg -c 'tmux -L' $H/capture.sh` and `rg -c '^trap ' $H/capture.sh` each print at least `1` (REQ-002)
- [x] T004 [W1] [P] Write `$H/sheet.py`, which takes `--set before` or `--set after` and writes the set's `index.md`, starting with the lines `Head: <sha>`, `bots-ui: <version line>` and `window: <outcome>` and then one row per shot `| Shot | State | Args | Env | Steps | Size | Settle | Emulated | Window |`, where a Window cell that names a PNG also records the client size as `window/<nn>-<state>.png (<cols>x<rows>)`, and `contact-sheet.html`, one self-contained page with inline CSS, no script and no external URL, showing every PNG of the set by relative path (D5, D8, D9) (`$H/sheet.py`). Verify (local): `/usr/bin/python3 $PWD/$H/sheet.py --self-test` prints `self-test ok`, and the self-test builds a two-shot sample folder under `mktemp -d` and checks its index and contact sheet (REQ-006)
- [x] T005 [W2] [P] Write `$H/shots-before.tsv` from the inventory's `yes` rows, tab separated with no header line and ten fields per row: `nn`, `state`, `cols`, `rows`, `scenario` (space separated `verb=value` pairs, or `-` for all `ok`), `env` (`-`, `NO_COLOR=1` or `TERM=dumb`), `args` (`-`, `--ascii` or `--mono`), `window` (`yes` or `no`), `expect` (the expected text of D8) and `steps`, with `steps` per D13 of `spec.md`. Also write the harness-owned payloads `$H/payloads/status-stale.json` and `$H/payloads/status-listener-down.json` from `status.json` with only the stale and listener fields changed (D6, D7, D8) (`$H/shots-before.tsv`, `$H/payloads/`). It copies the three Specified shot rows of `spec.md` word for word, and a `wait` step may end in a limit of 1 to 45 seconds (D13). Verify (local): `awk -F'\t' 'NF!=10' $H/shots-before.tsv | rg -c .` prints nothing and `rg -c . $H/shots-before.tsv` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md` (REQ-004)
- [x] T006 [W2] [P] Write `$H/window.sh`, one real-window shot: `bash $H/window.sh <socket> <session> <out.png> <cols> <rows>` opens one Terminal.app window by `osascript` (`do script`), every `osascript` call wrapped `with timeout of 10 seconds`, attached to that tmux session, sets that window's `number of columns` and `number of rows` to the shot's size, checks that `tmux -L <socket> display -p -t <session> '#{client_width}x#{client_height}'` prints `<cols>x<rows>` polled for up to 5 seconds, fails that window shot on a mismatch and records the client size seen, shoots it with `screencapture -l <window id> -o -x`, then detaches and closes only the window whose id it recorded, and records a missing Screen Recording or Automation permission once instead of retrying in a loop (D3, D9) (`$H/window.sh`). Verify (local): `bash -n $H/window.sh` exits 0, and `rg -c 'with timeout of 10 seconds' $H/window.sh` and `rg -c 'client_width' $H/window.sh` each print at least `1` (REQ-005)
- [x] T007 [W3] Build the release binary with `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml`, which is not a suite and needs no suite lock, then run `bash $H/capture.sh --set before` twice in a row and compare the two `ls $CB/emulated` name lists, not the bytes, because wall-clock text such as `read 3s ago` differs (D8, D10) (`$H/capture.sh`, `$CB`). Verify: `bash $H/capture.sh --set before` exits 0 on two runs in a row and both runs leave the same `ls $CB/emulated` name list (REQ-002), `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && tail -1 $b.txt | rg -q '^cursor [0-9]+ [0-9]+ [01]$' || echo "missing $b"; done` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing (REQ-004), and `ls $CB/window/*.png | rg -c .` prints `7` (REQ-005)
- [x] T008 [W4] Run `/usr/bin/python3 $PWD/$H/sheet.py --set before` to write `$CB/index.md` and `$CB/contact-sheet.html` from the shots the run took, with the `Head:`, `bots-ui:` and `window:` lines the run recorded (D5, D8, D9) (`$CB/index.md`, `$CB/contact-sheet.html`). Verify: `rg -c '^Head: [0-9a-f]{40}$' $CB/index.md` and `rg -c '^bots-ui: ' $CB/index.md` each print `1`, `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -c '\| failed \|' $CB/index.md` prints nothing (REQ-004), `rg '^\| [0-9]{2} \|' $CB/index.md | rg 'window/' | rg -v -c '\([0-9]+x[0-9]+\)'` prints nothing (REQ-005), `rg -o '<img src="(emulated|window)/[^"]+\.png"' $CB/contact-sheet.html | rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png 2>/dev/null | rg -c .`, and `rg -c 'src="(/|https?:)|<script' $CB/contact-sheet.html` prints nothing (REQ-006)

### After set (waits for 020.007 merged)

The after set opens only once 020.007 has merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order. Until then AC-008 to AC-011 stay `Unmet`, and the before set has already closed at `HANDOFF BEFORE-SET`.

- [x] T010 [W8] [P] In the fresh worktree of D12, add the `## After set` table of `A` rows to `$F/inventory.md`, re-derived from the crate source at the 020.007 merge head and including every required slug that still draws and every state the 020 build adds, each row naming its scenario map and steps, its size, the `src/<file>.rs:<line>` that draws it and `yes` or `unreachable: <reason>` (D1, D6, D7, D8, D12) (`$F/inventory.md`). Verify: `After base:` under `### Gates` in `implementation-summary.md` names that head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, `rg '^\| A[0-9]{2} \|' $F/inventory.md | rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| A[0-9]{2} \|' $F/inventory.md | rg -v -c '\| (yes|unreachable: [^|]+) \|$'` prints nothing (REQ-008)
- [x] T011 [W9] In the fresh worktree of D12, write `$H/shots-after.tsv` from the after table's `yes` rows, tab separated with no header line and the same ten fields as the before list (D6, D7, D8, D12) (`$H/shots-after.tsv`). Verify: `awk -F'\t' 'NF!=10' $H/shots-after.tsv | rg -c .` prints nothing and `rg -c . $H/shots-after.tsv` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md` (REQ-008) The after-set shot list is written fresh against the crate at the 020.007 merge head, because 63 of the 87 before rows send keys or wait on labels of the current key map and footer. `capture.sh`, `render.py`, `window.sh` and `sheet.py` run unchanged on that head.
- [x] T012 [W10] In the fresh worktree of D12, rebuild the release binary there with `cargo build --locked --release --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`, which is not a suite and needs no suite lock, then run `bash $H/capture.sh --set after`, recording a missing Screen Recording or Automation permission once and never retrying it in a loop (D9, D10, D12) (`$H/capture.sh`, `$CA`). Verify: `bash $H/capture.sh --set after` exits 0, `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CA/emulated/*.png; do b=${p%.png}; test -s $b.ans && tail -1 $b.txt | rg -q '^cursor [0-9]+ [0-9]+ [01]$' || echo "missing $b"; done` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^After base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing (REQ-008), and `ls $CA/window/*.png | rg -c .` prints `7` (REQ-009) Done 2026-12-05: the emulated after set exited 0 with 103 shots. The window half is Waived: the seven window shots were skipped under ADR-002, which the operator accepted (epic Q137).
- [x] T013 [W11] In the fresh worktree of D12, run `/usr/bin/python3 $PWD/$H/sheet.py --set after` to write `$CA/index.md` and `$CA/contact-sheet.html` from the after shots, with the `Head:`, `bots-ui:` and `window:` lines the run recorded (D5, D8, D9, D12) (`$CA/index.md`, `$CA/contact-sheet.html`). Verify: `rg -c '^Head: [0-9a-f]{40}$' $CA/index.md` and `rg -c '^bots-ui: ' $CA/index.md` each print `1`, `rg -c '^\| [0-9]{2} \|' $CA/index.md` equals the emulated PNG count, `rg -c '\| failed \|' $CA/index.md` prints nothing (REQ-008), `rg '^\| [0-9]{2} \|' $CA/index.md | rg 'window/' | rg -v -c '\([0-9]+x[0-9]+\)'` prints nothing (REQ-009), `rg -o '<img src="(emulated|window)/[^"]+\.png"' $CA/contact-sheet.html | rg -c .` equals `ls $CA/emulated/*.png $CA/window/*.png 2>/dev/null | rg -c .`, and `rg -c 'src="(/|https?:)|<script' $CA/contact-sheet.html` prints nothing (REQ-009)
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W5] (Fable 5.2 medium, one pass) Review the before set against REQ-001 to REQ-007 and every D-row of this child, and write `$F/evidence/review.md` with rows `| Commit | Finding | Model | Effort | Verdict |`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D11). Verify: `ls $F/evidence/review.md` exits 0 and `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` (REQ-010) Done 2026-12-02: before-set round 1 revise, round 2 pass at `40bcf40eb75`.
- [x] Z2 [W6] (Vibe, one worker per finding) One fix commit per finding, each with a narrow Fable 5.2 medium re-review row added to `$F/evidence/review.md` (D11). Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010) Done: round 1 fixed in `40bcf40eb75` and round 2 in the commit after it.
- [x] Z3 [W7] (Orchestrator) Close the before set: mark AC-001 to AC-007 `Met` with evidence in `$F/acceptance-criteria.md`, write `implementation-summary.md` and stop at `HANDOFF BEFORE-SET`, leaving AC-008 to AC-011 `Unmet` until 020.007 has merged (D1). Verify: `rg -c '^\| AC-00[1-7] \|.*\| Met \|' $F/acceptance-criteria.md` prints `7` and `rg -c '^\| AC-0(08|09|10|11) \|.*\| Unmet \|' $F/acceptance-criteria.md` prints `4` (REQ-011)
- [x] Z4 [W12] (Fable 5.2 medium, one narrow pass) Re-review the after set against REQ-008 and REQ-009 and add its rows to `$F/evidence/review.md`, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported (D11). Verify: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-010) Done 2026-12-05 on Opus 5.5 medium under Q127: z2 r1 pass with 2 P2 fixed in `60a1f81231e`, z2 r2 pass.
- [x] T014 [W13] (Operator amendment of 2026-12-03) In the change that closes this child, copy `$CA/emulated/*.png` to `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/` and each `$CA/window/*.png` to `terminal-screen/desktop/` with a `window-` filename prefix (epic Q107), replacing the set there, and `$CA/index.md` and `$CA/contact-sheet.html` to `terminal-screen/`, with every image path under `desktop/`, the `Folders:` line kept and `Head:`, `bots-ui:` and `font:` lines in its `index.md` (D2, ADR-001). Leave `terminal-screen/mobile/` as it is. Done with one deviation: the closing change `0a5a26de44c` also retook the 16 `mobile/` pictures with a phone run at the same head, so the folder's one `Head:` line holds for both folders (epic Q137 names the 16 phone shots). Verify: `diff <(ls $CA/emulated | rg '\.png$') <(ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop | rg '\.png$' | rg -v '^window-')` prints nothing and `rg -c '^(Head|bots-ui|font): ' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `3` (REQ-007)
- [x] Z5 [W13] (Orchestrator) Close: mark every acceptance row `Met` with evidence, run strict validation, write `implementation-summary.md` and set the 020 map row for 008 to `Done` in `../spec.md` (REQ-011). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-011) Done 2026-12-05: AC-009 is Waived against ADR-002 and every other row is Met. The map row reads `Complete`, the word the map uses.
<!-- /ANCHOR:phase-3 -->

---

## Waves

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

W1 runs four workers on disjoint files, so no two of them touch one file. The after set opens only once 020.007 has merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order.

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, then on `cli-devin`, and a unit that fails all three is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Reviews are Fable 5.2 medium with no Opus stand-in (D11).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in `goal.md` decide done. In helper form they are:

- [x] Every task above is ticked
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] Every acceptance row reads `Met`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Held 2026-12-05 with AC-009 Waived against ADR-002 (Q137), which the closeable rule allows.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [x] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Held 2026-12-05 under the Q127 amendment of AC-010: `(fable|opus) | medium | pass` counts 3 and no row ends in `fail`.
- [x] `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, and `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`. Held 2026-12-05 with three-digit rows counted as `[0-9]{2,3}`: 87 for 87 and 103 for 103.
- [x] `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' | while read c; do git show --name-only --format= $c; done | rg -c '^\.skilled/'` prints nothing. Held 2026-12-05 under the amended REQ-007: with `terminal-screen/` paths filtered out the walk prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the thirteen decisions, the eleven REQ rows and the files.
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

- [x] CHK-001 [P0] T000 wrote a sha: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-002 [P0] No 020 row is built at that sha: `rg -c 'fn tx_' $CR/tests` prints nothing (exit 1).
- [x] CHK-003 [P0] The packet holds no picture of the screen yet: `find $P -name '*.png' | rg -c .` prints nothing (exit 1).
- [x] CHK-004 [P1] The thirteen decisions are read before the first edit: `rg -c '^\| D[0-9]+ \|' $F/spec.md` prints `13`.
- [x] CHK-005 [P1] The before set waits for nothing: `rg -c '^### Before set \(no wait, Q071\)$' $F/tasks.md` prints `1`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Every harness script parses: `for f in $H/capture.sh $H/window.sh; do bash -n $f || echo "bad $f"; done` prints nothing.
- [x] CHK-011 [P0] The renderer and the sheet builder parse: `/usr/bin/python3 -c 'import ast, pathlib, sys; [ast.parse(pathlib.Path(p).read_text()) for p in sys.argv[1:]]' $PWD/$H/render.py $PWD/$H/sheet.py` exits 0.
- [x] CHK-012 [P0] The renderer's self-test passes: `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0.
- [x] CHK-013 [P1] The harness names no absolute path outside the system font: `rg -n '/Users/|/private/var' $H` prints nothing.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] REQ-001: the before table covers every state: `for s in Activity Inbox Routines Chat Loading Error Stale Empty Rows header tabs banner footer overlay answer first-run composer narrow wide floor NO_COLOR; do rg -qi -- "$s" $F/inventory.md || echo "missing $s"; done` prints nothing.
- [x] CHK-021 [P0] REQ-002: the harness re-runs end to end: `bash $H/capture.sh --set before` exits 0 twice in a row.
- [x] CHK-022 [P0] REQ-003: `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0.
- [x] CHK-023 [P0] REQ-004: `ls $CB/emulated/*.png | rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`.
- [x] CHK-024 [P0] REQ-005: `ls $CB/window/*.png | rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9).
- [x] CHK-025 [P0] REQ-006: `rg -c 'src="(/|https?:)|<script' $CB/contact-sheet.html` prints nothing.
- [x] CHK-026 [P0] REQ-008: `ls $CA/emulated/*.png | rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`. Held 2026-12-05 with `A[0-9]{2,3}`: 103 for 103.
- [x] CHK-027 [P0] REQ-009: `ls $CA/window/*.png | rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9). Window half Waived: no window shot, ADR-002 accepted under epic Q137.
- [x] CHK-028 [P0] REQ-010: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Held 2026-12-05 under Q127: `(fable|opus) | medium | pass` counts 3 and no row ends in `fail`.
- [x] CHK-029 [P0] REQ-011: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Held 2026-12-05 at the close.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this child fixes no finding of a review phase. Its own review findings close in Z2.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No harness file makes a network call: `rg -n 'curl |wget |https?://' $H` prints nothing (D10).
- [x] CHK-031 [P0] No harness file calls the real `security` binary: `rg -n '/usr/bin/security' $H` prints nothing (D10).
- [x] CHK-032 [P0] No harness file calls `launchctl` or writes a launch agent: `rg -n 'launchctl|LaunchAgents' $H` prints nothing (D10).
- [x] CHK-033 [P0] tmux runs only on the private socket: `rg -c 'tmux -L' $H/capture.sh` prints at least `1`, and `rg -n 'tmux (new-session|send-keys|capture-pane|kill-server)' $H` prints nothing (D10).
- [x] CHK-034 [P0] The harness kills only its own tmux server and no process by pid, name or pattern: `rg -n 'pkill|killall|pgrep' $H` prints nothing and `rg -n '\bkill\b' $H | rg -v 'kill-server' | rg -c .` prints nothing (D10).
- [x] CHK-035 [P1] No harness file writes the real state root: `rg -n '\.local/state/system-skilled-bots' $H` prints nothing (D10).
- [x] CHK-036 [P0] The `EXIT` trap kills only the private tmux server: `rg -c '^trap ' $H/capture.sh` prints at least `1`, and `rg -n 'kill-server' $H/capture.sh | rg -v -c 'tmux -L'` prints nothing (D10).
- [x] CHK-037 [P0] The env is set on the `bots-ui` command alone and never exported: `rg -n '^\s*export (HOME|XDG_STATE_HOME|SKILLED_BOTS_STATE_ROOT|TMPDIR)\b' $H` prints nothing, and `rg -c 'env -u AI_SESSION_CHILD' $H/capture.sh` prints at least `1` (D6).
- [x] CHK-038 [P0] The fake `security` is first on the `bots-ui` PATH: `rg -c 'PATH=[^ ]*fakebin:' $H/capture.sh` prints at least `1` and `rg -c 'fakebin/security' $H/capture.sh` prints at least `1` (D6).
- [x] CHK-039 [P0] Every `osascript` call carries `with timeout of 10 seconds`: `rg -c 'with timeout of 10 seconds' $H/window.sh` prints at least `1` and equals `rg -c 'osascript' $H/window.sh` (D3, D9).
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P0] `spec.md`, `plan.md` and `tasks.md` name the same eleven REQ ids: `rg -c '^\| REQ-0[0-9][0-9] \|' $F/spec.md` prints `11`.
- [x] CHK-041 [P0] The inventory names every state the sheet lists: the REQ-001 check prints nothing.
- [x] CHK-042 [P1] Each set's `index.md` carries the `window:` outcome line: `rg -c '^window: ' $CB/index.md $CA/index.md` prints `2`. Held 2026-12-05: each file counts 1.
- [x] CHK-043 [P1] The 020 map row for 008 reads `Done` at Z5: `rg -c '^\| 8 \| 008-screen-captures/ \|.*\| Done \|' $N/spec.md` prints `1`. Held 2026-12-05 with the map's word `Complete`, which every closed child of the map uses.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P0] The harness sits under `scratch/capture/`: `ls $H/capture.sh $H/render.py $H/sheet.py $H/window.sh $H/shots-before.tsv $H/shots-after.tsv` exits 0.
- [x] CHK-051 [P0] The shots sit under `captures/before/` and `captures/after/`: `ls -d $CB/emulated $CB/window $CA/emulated $CA/window` exits 0. Held 2026-12-05 in this worktree. `$CA/window` holds no shot (ADR-002), so git keeps no copy of it and a fresh checkout lacks that folder.
- [x] CHK-052 [P0] Nothing of this child sits under `.skilled/`: `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' | while read c; do git show --name-only --format= $c; done | rg -c '^\.skilled/'` prints nothing (D2).
- [x] CHK-053 [P1] The harness never deletes its temp root: `rg -n 'rm -rf' $H` prints nothing (D10).
- [x] CHK-054 [P1] `scratch/` holds the harness and working notes only, and no doc links into it: `rg -F '](scratch/' $F/spec.md $F/plan.md $F/tasks.md | rg -v -c 'CHK-054'` prints nothing.
- [x] CHK-055 [P2] Every shot name follows `<nn>-<state>` with the row's two digits and its kebab-case name: `for p in $CB/emulated/*.png; do b=$(basename "$p" .png); rg -q "^\| ${b%%-*} \|" $CB/index.md || echo "bad $b"; done` prints nothing (D8).
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 30 | 0/30 |
| P1 Items | 8 | 0/8 |
| P2 Items | 1 | 0/1 |

**Verification Date**: Not yet run
<!-- /ANCHOR:summary -->

---
