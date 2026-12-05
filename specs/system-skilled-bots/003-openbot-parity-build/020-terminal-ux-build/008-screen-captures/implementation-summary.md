---
title: "Implementation Summary"
description: "Records both sets of phase 20.8 with their harness and inventory: a before set of 87 emulated and 7 window shots, then an after set of 103 emulated shots published to the skill folder."
trigger_phrases:
  - "screen captures implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures"
    last_updated_at: "2026-12-05T15:00:00Z"
    last_updated_by: "020-008-close"
    recent_action: "Closed the child after the z2 review passed and Q137 accepted ADR-002"
    next_safe_action: "None, the child is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-008-summary"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 008-screen-captures |
| **Status** | Complete (2026-12-05) |
| **Completed** | 2026-12-05 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The before set is taken. `inventory.md` holds the `## Before set` table of 87 `B` rows, every one reachable, each with its scenario, steps, size and source line. The harness under `scratch/capture/` (`capture.sh`, `render.py`, `sheet.py`, `window.sh`, `shots-before.tsv` and two harness payloads) took 87 emulated shots and 7 real-window shots at 140x40 into `captures/before/`, with its `index.md` and `contact-sheet.html`.

The after set is taken too. `inventory.md` holds the `## After set` table of 103 `A` rows at the `After base:` sha, which holds 020.007 and every later crate unit through the crate move, every row reachable. The harness took 103 emulated shots into `captures/after/`, drawn in SF Mono Medium 15 by the visual redesign's renderer, with no window shot (ADR-002, accepted under epic Q137). The same run's pictures replaced the 103 desktop captures under `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/`, and a phone run of the visual redesign's harness at the same head replaced the 16 captures under `mobile/`, with the folder's `index.md` and `contact-sheet.html` naming the new head.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$F` for `$N/008-screen-captures`, `$CR` for `.skilled/skills/system-skilled-bots/runtime/bots-tui`, `$H` for `$F/scratch/capture`, `$CB` for `$F/captures/before`, `$CA` for `$F/captures/after` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 8: screen-captures

The operator wants a picture of every screen and UI part of the `bots-ui` terminal app, and none exists. The purpose is a re-runnable capture harness, an inventory of every screen and UI state derived from the crate source, a before set taken now and an after set taken once 020.007 has merged, each set with an index and a contact sheet (D1). The before set is taken at the `Base:` sha, before any 020 crate change, and the after set is taken once 020.007 has merged into `system-skilled-bots`, so the child closes only after the after set (D1). Both methods run (Q072): the emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG, and the real-window set uses the `screencapture` fallback (Q073), where one Terminal.app window opened by `osascript` (`do script`) attaches to the same tmux session and is shot with `screencapture -l <window id> -o -x`, then closed by the id it recorded, with keys always going through `tmux send-keys` so no Accessibility permission is needed and no computer use runs (D3). The data comes from the crate's fake bots CLI `$CR/tests/fixtures/bots` and its payloads, reached through a harness shim the harness writes at `<tmp>/tree/.skilled/bin/bots.cjs`, because the screen runs `node <skilled tree>/.skilled/bin/bots.cjs` (`src/cli.rs:71`), and a state that still needs a product change is listed in the inventory as unreachable with its reason, never skipped silently (D6).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/capture/capture.sh` | Created | The driver: `--set before` or `--set after`, with `--only <nn>` for one shot, builds the temp world and the shim, reads the set's shot list, runs each shot in its own tmux session on the private socket, writes the `.ans` and `.txt`, calls `render.py` and `window.sh`, then prints its temp root at the end (D4, D6, D8, D10) |
| `scratch/capture/shots-before.tsv` | Created | The before shot list, tab separated: `nn`, `state`, `cols`, `rows`, `scenario`, `env`, `window` and `keys`, written from the inventory's `yes` rows (D6, D7, D8) |
| `scratch/capture/shots-after.tsv` | Created | The after shot list, the same columns, taken from the visual redesign's desktop list that keeps the published captures current, one row per `yes` row of the after table (D6, D7, D8) |
| `scratch/capture/payloads/` | Created | The harness-owned payloads `status-stale.json` and `status-listener-down.json`, written from `status.json` with only the stale and listener fields changed, which the shim prints for a `file:<name>` value, and for the after set `chat-markdown.json` and `status-one-bot.json`, copied from the visual redesign's harness with the fixture paths of `status-one-bot.json` moved to `/home/ada/...` as in the before payloads, so the host-safety greps hold (D6) |
| `scratch/capture/capture.sh` | Modified | For the after set: draws with the visual redesign's SF Mono renderer, takes the binary from `BC_BIN` when set, accepts a three-digit `--only` and fails a surface's part of the merged inbox refresh in the shim, as the visual redesign's harness does |
| `scratch/capture/sheet.py` | Modified | Sorts a three-digit shot after a two-digit one and names a mouse report's escape byte and a zero-width space in a table cell |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` | Modified | The after set's 103 desktop pictures and the same head's 16 phone pictures replace the published captures, and `index.md` and `contact-sheet.html` name the new head (T014, ADR-001) |
| `scratch/capture/render.py` | Created | The `.ans` to PNG renderer with `--self-test`, drawing bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs in Menlo (D5) |
| `scratch/capture/selftest/sample.ans` | Created | One real `capture-pane -e` sample that `--self-test` renders beside its synthetic sample, so the self-test reads a frame the harness itself captured (D5) |
| `scratch/capture/window.sh` | Created | One real-window shot: opens one Terminal.app window attached to the tmux session, shoots it with `screencapture -l`, then closes only the window whose id it recorded (D3, D9) |
| `scratch/capture/sheet.py` | Created | `--set before` or `--set after` writes the set's `index.md` and `contact-sheet.html` (D8, D9) |
| `inventory.md` | Created | The inventory: a `## Before set` table of `B` rows and, in Phase 3, a `## After set` table of `A` rows, each with its scenario and keys, its size, its source line and `yes` or an unreachable reason (D1, D6, D7, D8) |
| `captures/before/` | Created | The before set's PNG, ANS and TXT shots under `emulated/` and `window/`, with its `index.md` and `contact-sheet.html` (D8, D9) |
| `captures/after/` | Created | The after set's PNG, ANS and TXT shots under `emulated/` and `window/`, with its `index.md` and `contact-sheet.html` (D8, D9) |
| `evidence/review.md` | Created | The review rows, each ending `\| fable \| medium \| pass \|` or `\| fail \|` (D11) |

### Gates

T000 confirms the `Base:` line and the absence of `fn tx_` at that sha, and T007 and T012 run each other check and record its result here.

| Gate | Check | Result |
|------|-------|--------|
| Base sha | `git rev-parse HEAD` written as the `Base:` line | Written at plan time, the crate unchanged from `ba0d80ba49b` |
| No 020 row at Base | `rg -c 'fn tx_' $CR/tests` prints nothing at that sha | Passed: `git grep -c 'fn tx_'` at the `Base:` sha prints nothing |
| Screen Recording permission | The outcome of the first `window.sh` shot, recorded once and never retried in a loop (D9) | Granted: 7 window shots at 140x40, `window: ok` on every final run, no retry loop |
| After base | The head that holds 020.007, written as `After base: <sha>` at T012, and `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0 | Passed 2026-12-05: `After base:` is the integration head `2a9388c5ad0`, and `git merge-base --is-ancestor 2c389fca444 2a9388c5ad0` exits 0, where `2c389fca444` is the merge that closed 020.007 |
| After-set window shots | The seven window shots of D9 | Waived: the run passed `--no-window`, because an unattended run never drives the operator's Terminal windows. The operator accepted ADR-002 on 2026-12-05 (epic Q137) |

Base: 7c60db54594a9f49e948e52d4949bdf54e4cdddc
After base: 2a9388c5ad0f7fac43cebe9bb1411d8e4cc9d806
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The before set was delivered by Vibe and cli-pi workers, one change per brief, with every shot checked by the orchestrator. The after set was taken by one Opus 5.5 unit orchestrator with no worker brief, because it reused the visual redesign's shot list and its harness changes, and the inventory rows were written by a script from that list and a checked source map.

### Waves to Come

| Wave | Workers | Tasks | Verify |
|------|---------|-------|--------|
| W1 | 4 | T001 to T004, four workers in parallel on disjoint files: `$F/inventory.md`, `$H/render.py`, `$H/capture.sh` and `$H/sheet.py` | REQ-001, REQ-002, REQ-003 and REQ-006 |
| W2 | 2 | T005 and T006, two workers in parallel: `$H/shots-before.tsv` and `$H/window.sh` | REQ-004 and REQ-005 |
| W3 | 1 | T007, build the release binary and run `bash $H/capture.sh --set before` twice | REQ-002, REQ-004 and REQ-005 |
| W4 | 1 | T008, `/usr/bin/python3 $PWD/$H/sheet.py --set before` | REQ-006 |
| W5 | 1 | Z1, one Fable 5.2 medium review of the before set into `$F/evidence/review.md` | REQ-010 |
| W6 | 1 | Z2, one fix commit per finding, each with a narrow Fable 5.2 medium re-review row | REQ-010 |
| W7 | 1 | Z3, close the before set: mark AC-001 to AC-007 `Met` with evidence and stop at `HANDOFF BEFORE-SET` | REQ-001 to REQ-007 |
| W8 | 1 | T010, the `## After set` table at the 020.007 merge head | REQ-008 |
| W9 | 1 | T011, `$H/shots-after.tsv` from the after table's `yes` rows | REQ-008 |
| W10 | 1 | T012, rebuild the release binary at the merge head and run `bash $H/capture.sh --set after` | REQ-008 and REQ-009 |
| W11 | 1 | T013, `/usr/bin/python3 $PWD/$H/sheet.py --set after` | REQ-009 |
| W12 | 1 | Z4, one narrow Fable 5.2 medium re-review of the after set | REQ-010 |
| W13 | 1 | Z5, close: every acceptance row `Met`, strict validation, the 020 map row for 008 set to `Done` | REQ-011 |

### Deviations

The plan unit recorded these deviations from the phase's default shape, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The harness is spec-folder tooling under `$H` and writes no product file, so the child holds no crate file order and no shared file | D2 |
| 2 | The real-window set uses the `screencapture` fallback and not computer use, because computer-use tools are not connected | Q073, D3 |
| 3 | The child stays open until the after set, which waits for 020.007 merged into `system-skilled-bots` | Q071, D1 |
| 4 | The data comes from the crate's fake bots CLI through a harness shim, not from a real runtime, and a state that needs a product change is listed as unreachable | D6 |
| 5 | Vibe returned provider 502 errors on five briefs (g1, g3, g4, c2-render, p1-payloads), which moved to cli-pi under the executor order without spending a retry | Worker outcomes log |
| 6 | Live runs found three harness bugs, each fixed before any set was kept: the step splitter matched only a list ending in " ; ", the two `tell` blocks in `window.sh` lacked `end tell`, and `window of` a `do script` tab reference is refused, so the window is now opened from a launcher file and found by its unique title (see row 12) | First and second live runs |
| 7 | Six shot rows changed after the first live run: 54 and 55 wait for the filtered row before Enter, because an Enter sent in the same burst as typed text is dropped, 65 waits for the loaded screen, 78 takes the truncation the screen draws, and 80 and 86 wait for the picker text the 24-column and `--ascii` screens draw | First live run |
| 8 | The two harness payloads also replace the fixture paths `/Users/ada/...` with `/home/ada/...` and drop the real state root's path from `indexPath`, which the screen never reads, so the host-safety greps hold | CHK-013, REQ-002 |
| 9 | Three check lines in `tasks.md` were corrected: CHK-004 counts thirteen decisions, and CHK-005 and CHK-054 no longer match their own check line (CHK-054 was also not a valid regex). The inventory intro names the chat composer for CHK-020 | CHK-004, CHK-005, CHK-020, CHK-054 |
| 10 | The first window run left one Terminal window open, because its id was never recorded, and the orchestrator closed it by the id the run printed | Run log |
| 11 | A probe of the window lookup left one Terminal window object (id 24296) behind with no process in it. It was invisible until a later run brought Terminal forward, and the orchestrator then closed it by its id and confirmed it gone. The harness never quits Terminal and never closes a window it did not open | Probe and the second review fix run |
| 12 | The first Fable review of the before set (revise, 1 P1, 6 P2) was fixed in one pass: first-run and no-bots read every list empty, the three Loading rows wait for the loaded header, tight-routines expects `[3 Routines]`, the renderer draws box lines across the whole cell and a lighter blue for colour 4, and `window.sh` writes a launcher file titled with the shot's socket, finds the window by that title and clears `window.id` only once Terminal reports the window closed. The claim made then, that nothing was typed into a shell and no history line was written, was wrong (row 13) | `evidence/review.md` |
| 13 | The window shots wrote the operator's shell history, so the earlier report of no history line was wrong. The `open -a Terminal <launcher>.command` form made Terminal type `<launcher> ; exit;` into a login shell, which saved the line when it exited: 15 lines in `~/.zsh_history`, which the operator removed (backup `~/.zsh_history.bak-bots-cap`). Terminal's per-session files under `~/.zsh_sessions/` hold 163 more `bots-cap` lines in 58 files, still there for the operator because the harness never edits a history file: the earlier typed `exec <tmux attach>` form wrote one line per shot into 43 `.historynew` files, and the launcher form copied 120 lines into 15 `.history` files. `zsh -ic setopt` shows no `incappendhistory`, `sharehistory` or `histignorespace`. A probe in a temp `HOME` on a private tmux socket, with Terminal's own zsh startup files, showed that `<launcher> ; exit;` and `exec <launcher>` each write their line and `unset HISTFILE; exec <launcher>` writes none. `window.sh` now starts the launcher with `do script "unset HISTFILE; exec <launcher>"`. The seven window shots were retaken on 2026-12-02 in that form: `grep -c 'bots-cap' ~/.zsh_history` read 0 before and 0 after, and the `bots-cap` line count over `~/.zsh_sessions/*` read 163 before and 163 after. Each window shot still leaves one empty per-session file in `~/.zsh_sessions/` that holds no command | Probe and the retake run |
| 14 | The second Fable review of the before set (pass, 2 P2) was fixed in one pass: the history fix of row 13, and the `no-automation` outcome now reads `window: no Automation permission, and one Terminal window titled <socket> may be left open`, because a refused Automation event also blocks the close by title. The outcome check in `spec.md`, `plan.md` and `acceptance-criteria.md` no longer anchors the end of that line | `evidence/review.md` |
| 15 | The after set was taken in a detached scratch worktree at `2a9388c5ad0` (`git worktree add --detach`, no branch, removed afterwards) with the harness copied in, from a release binary built there with its own `CARGO_TARGET_DIR` and named by `BC_BIN`. The pictures were copied back into this folder | AC-008 |
| 16 | The after set is drawn by the visual redesign's SF Mono renderer and not by `render.py`, so it pairs with the published captures it replaces. `render.py` and its self-test stay as the before set's renderer | `capture.sh` |
| 17 | The after shot list is the visual redesign's desktop list that kept the published captures current, not a list written fresh from the inventory, because criterion 6 needs the after set's names to equal the published names. The after table was then written from that list, with each source line checked to sit outside a test module | `inventory.md`, goal criterion 6 |
| 18 | Shots 100 to 104 have three-digit numbers, so the row checks of AC-008, AC-009 and goal criterion 2 count `[0-9]{2,3}`, and `sheet.py` sorts by length first | AC-008, AC-009 |
| 19 | The REQ-004 check that `git grep -c 'fn tx_'` prints nothing cannot hold at the after head, which carries the 020 rows by design. At `2a9388c5ad0` it counts 178 rows, recorded as proof that the head holds the build | AC-008 |
| 20 | The first full run failed two shots: shot 01 drew Chat because its first `Alt+1` came before the screen took keys, and shot 103 listed the repository root because the run started there. Both passed on a rerun from the harness folder, and a second full run from that folder exited 0 | Run logs |
| 21 | The after-set review runs on Opus 5.5 medium after this handoff, since the operator's Q127 ended Fable reviews. AC-010 and goal criterion 5 accept an `opus \| medium` row | Q127 |
| 22 | The z2 review passed with two P2 record findings: a stale sentence in the published index and T014 silent on the retaken phone pictures. Both were fixed in `60a1f81231e` and the z2 r2 re-check passed. The operator accepted ADR-002 under epic Q137, so the after-set window half reads `Waived` | `evidence/review.md`, Q137 |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| D | Decision | Why |
|---|----------|-----|
| D1 | Scope: every screen and UI state of `bots-ui`, captured as PNG in two sets. The before set is taken now at the `Base:` sha, before any 020 crate change (Q071). The after set is taken once 020.007 has merged into `system-skilled-bots`. The child closes only after the after set. | A record taken only after the build loses the before state, and the after set cannot exist before 020.007 merges. |
| D2 | Writes no file under `.skilled/`. The harness is spec-folder tooling under `$H`, not product code. 008 holds no crate file order and no shared file, because it only reads the crate and runs its release binary. | The child only reads the crate and runs its release binary, so it needs no crate file order and no shared file. |
| D3 | Both methods (Q072). The emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG. The real-window set uses the `screencapture` fallback (Q073). `window.sh` opens one Terminal.app window with `osascript` (`do script`), every `osascript` call wrapped `with timeout of 10 seconds`, attached to the shot's tmux session. Before it shoots, it sets that window's `number of columns` and `number of rows` to the shot's size with `osascript` and checks that `tmux -L <socket> display -p -t <session> '#{client_width}x#{client_height}'` prints `<cols>x<rows>`, polled for up to 5 seconds. A mismatch fails that window shot, and its index cell records the client size seen. Then it shoots with `screencapture -l <window id> -o -x`, detaches and closes only the window whose id it recorded. Keys always go through `tmux send-keys`. No computer use. | Computer-use tools are not connected (Q073), `tmux send-keys` needs no Accessibility permission, and the client-size check proves the window really is the shot's size. |
| D4 | Emulation: tmux 3.8 on a private socket `tmux -L bots-cap-<pid>-<random>` with `-f /dev/null`, `status off`, `default-terminal xterm-256color`, `window-size manual` and `resize-window -x <cols> -y <rows>` per shot, one uniquely named session per shot. Each shot saves `tmux capture-pane -e -p` into `<shot>.ans` and plain `capture-pane -p` into `<shot>.txt`, then reads the caret with `tmux -L <socket> display -p -t <pane> '#{cursor_x} #{cursor_y} #{cursor_flag}'` and appends it to the `.txt` as its last line, `cursor <x> <y> <flag>`. | A private socket and one session per shot keep each frame isolated, and the cursor line lets the renderer draw the caret. |
| D5 | Rendering: `render.py` runs as `/usr/bin/python3 <absolute path of render.py>`, never with `-I` and with the real `HOME`, because PIL 11.3.0 is installed only in the user site `~/Library/Python/3.9`, which `-I` and a temp `HOME` both hide, and `/opt/homebrew/bin/python3` has no PIL. Its inputs are this harness's own captures, not downloaded files. It handles SGR 0, 1, 2 (dim), 7 (reverse), 22, 27, 30 to 37, 39, 40 to 47, 49, 90 to 97, 100 to 107, `38;5;n`, `48;5;n`, `38;2;r;g;b` and `48;2;r;g;b`, and advances each cell by its display width, two cells for an East Asian wide character. It draws in Menlo (`/System/Library/Fonts/Menlo.ttc`), which holds every glyph the crate draws at the base sha: `─ │ ┌ ┐ └ · … ↑ ↓ → ← › ❯ ✓ ✗ ○ ↻ –`. For a glyph Menlo lacks, such as the braille spinner frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` that 020.002 adds, it falls back to `/System/Library/Fonts/Apple Symbols.ttf`, and a glyph neither font holds is a hard error. A fallback glyph wider or taller than its cell, such as an Apple Symbols braille frame drawn 14 px wide against a 12 px Menlo cell, is scaled down to fit inside its cell and centred there, so it never spills into the next cell. The self-test holds one braille frame and checks that the cell after it keeps the background colour. It draws the caret cell reversed when the `.txt` line `cursor <x> <y> <flag>` has flag `1`. `--self-test` renders a synthetic sample holding each SGR kind, the glyph set and a caret, plus one real `capture-pane -e` sample kept at `$H/selftest/sample.ans`, checks one pixel per colour kind and the caret cell, and prints `self-test ok`. `sheet.py` runs the same way, `/usr/bin/python3 <absolute path of sheet.py>`. | PIL 11.3.0 lives only in the user site that an isolated interpreter and a temp `HOME` both hide, and the self-test proves one pixel of each colour kind and the caret cell. |
| D6 | Data comes only from a harness shim at `<tmp>/tree/.skilled/bin/bots.cjs`, the screen's one program path (`src/cli.rs:71`), modelled on `write_shim` in `tests/pty_smoke.rs:162`. `bots-ui` is pointed only at the shim, through `--skilled-tree <tmp>/tree --repo <tmp>/repo`, and the shim never runs the real `.skilled/bin/bots.cjs`. There is no fallback world and no real runtime. On every call the shim reads `<tmp>/scenario`, a per-verb map of lines `<verb>=<value>`, with the keys `status`, `activity`, `inbox`, `routines`, `chat-transcript`, `chat-list`, `chat-message`, `answer` (the answer call) and `verb` (the operator verbs the screen sends: `run`, `pause`, `resume`, `enable` and `disable`). A verb not named means `ok`. A value is `ok`, `empty`, `fail` or `slow` (the fake CLI's `ok`, `empty`, `fail-<verb>` or `slow` scenario for that one call), another fake CLI scenario name such as `chat-park`, `chat-fail`, `chat-sleep` or `refuse-not-approved`, or `file:<name>`, which makes the shim print that payload: a file of `$CR/tests/fixtures/payloads/` such as `inbox.grant.json`, `chat-redacted.json` or `chat-unanswered.json`, or a harness-owned payload under `$H/payloads/` such as `status-stale.json` and `status-listener-down.json`, written in Phase 2 from `status.json` with only the stale and listener fields changed. The `answer` key takes `hold-answer`, `refuse-<reason>` or `hang`, and the `verb` key takes `verb-refuse-<reason>` or `hang`. `hang` is the shim's own value: the shim never answers and exits on its own after 60 seconds, which outlasts the screen's 30-second answer timeout (`src/cli.rs:80`, `src/cli.rs:533-545`) and the 45-second wait cap. The screen kills the hung shim when that timeout fires (`src/cli.rs:267`, `:287`), and no harness step kills it. The harness builds one temp root per run with `mktemp -d /tmp/bc.XXXXXX` and uses it for every shot, so the paths the screen prints stay short. Every forwarded call runs `bash $CR/tests/fixtures/bots --fixture-log <tmp>/log --fixture-scenario <scenario> <args>`, so sent chat lines persist through the fake CLI's `chat-appended.jsonl`. An Empty list tab uses `status=ok` with that list verb set to `empty`, so the status read still names bots and the first-run page (`src/view/panes.rs:498`, `:510`) does not draw. The first-run page uses `status=empty`. The `bots-ui` command inside tmux, and only it, carries `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID HOME=<tmp>/home XDG_STATE_HOME=<tmp>/xdg SKILLED_BOTS_STATE_ROOT=<tmp>/state TMPDIR=<tmp>/tmp PATH=<tmp>/fakebin:<node dir>:/usr/bin:/bin`. `<tmp>/fakebin/security` prints a keychain not-found line and exits 44, as 017's fake does. `capture.sh` never exports `HOME`, `XDG_STATE_HOME`, `SKILLED_BOTS_STATE_ROOT` or `TMPDIR`. A state the shim cannot serve is listed in the inventory as unreachable with its reason. | The shim is the screen's one program path, so no real runtime is reached, and an unreachable state is named rather than skipped. |
| D7 | Sizes: every shot is 140 columns by 40 rows unless its row names another size. Narrow is 100 by 30, under the `WIDE` breakpoint of 120 (`src/view/panes.rs:36`). Wide is 140 by 40, with the `DETAIL_BAND` 48 detail column (`src/view/panes.rs:39`). The floor is 23 by 8, one under `MIN_COLS` 24 (`src/view/mod.rs:34`), which draws `Too small · Ctrl+D exit`. The tight layouts are 24 by 8, one row per tab (Activity, Inbox, Routines and Chat), showing the shortened tab bar (`src/view/mod.rs:298`), the dropped header title (`src/view/mod.rs:263`) and the bare composer (`src/view/panes.rs:1640`). Mono has two routes, `NO_COLOR=1` and `TERM=dumb` (`src/lib.rs:101`), one row each. ASCII is `--ascii` (`src/lib.rs:134`, `src/view/mod.rs:343`), one row per tab with rows plus one overlay row. | The sizes cross the `WIDE` breakpoint, the `DETAIL_BAND` column, the `MIN_COLS` floor and both mono routes, so each layout branch is drawn. |
| D8 | Settle and names. Every shot names its expected text, a fixed string that must appear in the plain frame. After the shot's last step the harness polls `capture-pane -p` every 200 ms until the expected text shows, and only then until two reads in a row match, each wait at most 10 seconds. A shot whose expected text never shows, or that never gives two equal reads, is `failed` in the index, and `capture.sh` finishes the other shots and then exits non-zero. A shot whose steps hold `nosettle`, an animated state such as a spinner, is saved as soon as its expected text shows. The index Settle cell reads `settled`, `nosettle` or `failed`. Inventory rows are `B01` upward and `A01` upward, and a shot is `<nn>-<state>` with `.png`, `.ans` and `.txt` side by side in `<set>/emulated/` and the window shot at `<set>/window/<nn>-<state>.png`. | An expected text plus two equal reads prove the frame settled, and one naming rule keeps a shot findable from its inventory row. |
| D9 | Window set: the main screens only, seven shots per set (Activity, Inbox, Routines and Chat with rows, the answer flow, the first-run page and one overlay). Two permission failures are handled the same way, with no retry loop: `screencapture` failing for lack of Screen Recording permission (a non-zero exit, no file or a shot whose pixels inside the frame are all one colour) is recorded as `window: no Screen Recording permission`, and an `osascript` call that exits non-zero, returns `-1743` or times out is recorded as `window: no Automation permission`. Either one skips the remaining window shots of the set, the emulated set still finishes and the outcome is reported. A window failure never changes the exit code of `capture.sh`. The window acceptance rows count only shots taken: they read `Met` when the seven PNGs exist with their client size recorded, or `Waived` against a decision row when the operator waives them after a recorded failure. | Seven main screens show the real font rendering, and either missing permission is recorded once instead of retried. |
| D10 | Host safety: no `launchctl`, `brew`, keychain or network call (the only `security` on the `bots-ui` PATH is the fake), and no write to `~/Library/LaunchAgents` or to the real state root `~/.local/state/system-skilled-bots`. tmux runs only on the private socket. An `EXIT` trap in `capture.sh` runs `tmux -L <socket> kill-server` for its own socket only and closes only the window id it recorded. The harness kills no process by pid, by name or by pattern. The harness never deletes its temp root: it prints the path and the orchestrator removes it with `clean-path.sh`. `capture.sh` refuses to run when `git status --porcelain -- .skilled/crates/bots-tui` prints anything, and writes the head sha (`git rev-parse HEAD`) and the `bots-ui --version` line into the set's `index.md` as `Head: <40-char sha>` and `bots-ui: <version line>`. A `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` is not a suite and needs no lock. | A temp root, a private socket and a kill by recorded id keep the run off the operator's real state and off other units. |
| D11 | Executors and review: Vibe `deepseek-flash` workers at thinking max, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set, each row in `$F/evidence/review.md` ending `\| fable \| medium \| pass \|` or `\| fail \|`. No Opus stand-in (PD-22): a Fable usage limit stops the review and is reported. | One change per brief keeps a review small, and Fable only is the operator's standing order (PD-22). |
| D12 | After-set mechanism: once 020.007 has merged, the coordinator cuts a fresh sk-git worktree from the integration head, and the after set runs there with this same harness. This unit's worktree never merges anything. | A fresh worktree at the integration head is the only place the merged 020.007 code exists, and this unit's worktree stays clean of merges. |
| D13 | Shot steps. The `steps` field of a shot list holds steps separated by ` ; `. `key <tmux key name>` sends one key with `tmux send-keys`. `type <text>` sends literal text with `tmux send-keys -l`. `scenario <verb>=<value> [<verb>=<value> ...]` rewrites `<tmp>/scenario` in the middle of the shot. `wait <expected text> [<seconds>]` polls until that text shows, else the shot fails. An optional last token that is a whole number from 1 to 45 is the limit in seconds, and the default is 10. `nosettle` marks an animated state (D8). Stale is a good read, then a scenario switch to failure, then a wait for the stale marker: start `-`, `wait <a row text>`, `scenario <verb>=fail`, `key r` (`r refresh`, `src/keys.rs:93`) and `wait stale`. | The Stale and Refused states and every shot that needs a wait change the scenario in the middle of a shot, which one fixed scenario cannot express. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| REQ-001 `$F/inventory.md` holds the `## Before set` table with a row for each of the 87 required slugs, each naming its scenario and steps, its size, its `src/<file>.rs:<line>` and `yes` or an unreachable reason | Passed 2026-12-02: 87 rows, no source or shot-cell gap, none unreachable |
| REQ-002 `bash $H/capture.sh --set before` exits 0 on two runs in a row with the same `ls $CB/emulated` name list, and the D6 and D10 host-safety greps print nothing | Passed 2026-12-02: runs 9 and 10 exit 0 0 with 261 identical names, every host-safety grep empty |
| REQ-003 `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0 | Passed 2026-12-02: `self-test ok` |
| REQ-004 `ls $CB/emulated/*.png \| rg -c .` equals the `yes` rows of the before table, each PNG has its `.ans` and a `.txt` ending in a `cursor` line, and no index row reads `failed` | Passed 2026-12-02: 87 PNGs for 87 `yes` rows, none failed |
| REQ-005 `ls $CB/window/*.png \| rg -c .` prints `7` with each client size recorded, or AC-005 reads `Waived` after one recorded permission failure (D9) | Passed 2026-12-02: 7 window PNGs, every client size recorded, retaken with the `unset HISTFILE` launcher while `bots-cap` lines in `~/.zsh_history` read 0 before and 0 after |
| REQ-006 `$CB/index.md` starts with the `Head:`, `bots-ui:` and `window:` lines and holds one row per shot, and `$CB/contact-sheet.html` shows every PNG by relative path with no script and no external URL | Passed 2026-12-02: one `Head:` and one `bots-ui:` line, 87 rows, 94 images for 94 files, no bad path |
| REQ-007 `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -c '^\.skilled/'` prints nothing | Passed 2026-12-05: every `.skilled/` path of the trailer's commits sits under `assets/screenshots/terminal-screen/`, the closing change included, whose `.skilled/` paths are the 117 retaken pictures whose bytes changed (two of the 119 came out identical), `index.md` and `contact-sheet.html` |
| REQ-008 `After base:` names the head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, and the REQ-004 checks pass with `$CA`, `A` rows and `After base:` in place of `$CB`, `B` rows and `Base:` | Passed 2026-12-05: `After base:` is `2a9388c5ad0`, the ancestor check exits 0, 103 PNGs for 103 `yes` rows, each with its `.ans` and `cursor` line, none failed. The `fn tx_` count is 178, as deviation 19 explains |
| REQ-009 The REQ-005 and REQ-006 checks with `$CA` in place of `$CB` and AC-009 in place of AC-005 | Sheet half passed 2026-12-05 (one `Head:` and one `bots-ui:` line, 103 rows, 103 images for 103 files, no bad path). Window half Waived: no window shot was taken, under ADR-002 as the operator accepted it (epic Q137) |
| REQ-010 `rg -c '\| (fable\|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Passed 2026-12-05: the first command prints `3` (the before-set pass of round 2 and the after-set z2 r1 and z2 r2 passes on Opus 5.5 medium under Q127) and the second prints nothing |
| REQ-011 `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Passed 2026-12-05: strict validation prints `RESULT: PASSED` and no row reads `Unmet`. AC-009 reads `Waived` against ADR-002 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The window set needs Screen Recording and Automation permission.** A missing Screen Recording permission is recorded once in the set's `index.md` as `window: no Screen Recording permission`, and an `osascript` call that exits non-zero, returns `-1743` or times out is recorded as `window: no Automation permission, and one Terminal window titled <socket> may be left open`, because the refusal also blocks the close by title. Neither is retried in a loop, and the window row stays `Unmet` until the operator grants the permission or waives the row by a decision row (D9).
2. **A state that needs a product change is unreachable.** It is listed in the inventory as `unreachable: <reason>` and never skipped silently (D6).
3. **An emulated PNG is a redraw, not a photograph.** It redraws the terminal's cells in Menlo, so it shows the cells and colours but not a real terminal's font rendering, which the window set shows (D3, D5).
<!-- /ANCHOR:limitations -->

---
