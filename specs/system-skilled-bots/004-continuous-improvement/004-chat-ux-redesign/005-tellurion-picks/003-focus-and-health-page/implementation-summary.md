---
title: "Implementation Summary: Phase 3: focus-and-health-page"
description: "The bots screen now keeps a run new while the operator is away from it and rings only when they are not looking, and Alt+S opens a health page that names what each bot and listener needs, the repair command included as text. The crate's tests no longer leave a folder in the temp directory on each run."
trigger_phrases:
  - "focus and health page implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/003-focus-and-health-page"
    last_updated_at: "2026-12-08T16:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Built focus reports, the health page and the temp folder guards, and closed the phase"
    next_safe_action: "None: the review gate approved the phase at 96/100 and its loose ends are closed"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/health.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/health_page.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/tests/common/fixture.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-focus-and-health-page"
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
| **Spec Folder** | 003-focus-and-health-page |
| **Completed** | 2026-12-08 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The screen now asks its terminal to report focus. A run that ends while you are in another window stays marked `new` until you come back, even when its bot is the one on screen, and `--bell` rings only when you are not looking at the screen. `Alt+S` opens a health page that says, bot by bot, what needs a look and how to repair it. The crate's tests now remove every temp folder they make.

### Phase 3: focus-and-health-page

**Focus.** The screen turns focus reports on beside mouse capture and off on every way out mouse capture takes: exit, a panic, `Ctrl+Z` and the external editor, the last two turning them back on when the screen returns. It holds the focus as `Unknown`, `Focused` or `Unfocused`. While `Unfocused`, the shown bot does not see a run that ends, so the run stays unseen until the focus comes back and is seen then if its bot is still shown. A notice or bell posts only while `Unfocused` or `Unknown`. An item that arrives while the screen is focused still counts as named, so it never posts late. A terminal that never reports focus, tmux with `focus-events off` among them, stays `Unknown` and behaves exactly as before.

**The health page.** `Alt+S` on the Activity, Inbox, Routines or Chat tab, or the menu's `Alt+S health` entry, opens a page docked under the pane, as the help panel is. Each bot whose state word is not `ok`, or that carries a detail, gets a block in the bots column's order: its name and state word, then the other state words, a missing or unreadable path, `moved from <previous> to <path>`, `needs reinstall:` with the reasons, `to fix it, run:` with the command on a row of its own to copy, `held by <item id>`, and `launchd job not loaded: <label>`. The screen never runs the command. Each listener that is down gets one line. A read with nothing to name reads `Nothing needs a look.`, and a read that has not landed or has failed says so. `Up`, `Down`, `PgUp`, `PgDn` and the wheel scroll the page, `Esc`, `Alt+S` and `Ctrl+C` close it, and the header flag is unchanged. Every payload string passes through `printable`. The eight status row fields the page reads are optional, so an older runtime's payload still parses.

**Temp folders.** `test_dir` now returns a `TestDir` guard that removes its folder on drop, and `Fixture` holds a guard field that does the same, so a test can still move `fx.program` out.

**Additions on "leave nothing open" (2026-12-08).** After the review gate approved the phase at 96/100, three loose ends were closed. `case_dir` in `tests/pty_smoke.rs` now returns a `CaseDir` drop guard shaped like `Scratch` in `tests/chat.rs`, so its eight callers and the `suspend`, `silent` and `launcher` cases, which now make their folder through it, remove that folder when the case panics too. The 114-column `//!` line in `src/layout/palette.rs` is wrapped at 100. A chat send's stderr file no longer outlives a screen that quits mid-send, which the next section explains. Two more followed a live run of BOT-190, whose first page drew `pb-ask · never-run` where it should have read calm: the page treated only `ok` as calm while the bots column also treats `held`, `never-run` and `completed` as calm. Both now read `calm_state_word` in `src/model.rs`, so a bot with one of those words and no detail gets no block and a fresh world reads `Nothing needs a look.`, while a bot with a detail, such as a held bot with its holder, keeps its block. BOT-190's turn 3 also quoted `bots: answer it with: bots answer <item id> <text>`, which is the `chat` verb's line; `bots run` prints `bots: pb-ask run <run id> is waiting on a decision: item <item id>. See bots inbox.` on stdout, and the leaf now quotes that.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs`, `src/lib.rs` | Modified | `Mode::FocusChange`, the `FOCUS` flag and `install_reporting`, which the production start calls with focus on |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs`, `src/state/messages.rs` | Modified | `FocusGained` and `FocusLost` become `Msg::Focus`; the catch-all arm that no event reaches now is gone |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs`, `src/update/mod.rs` | Modified | `Focus` and `State.focus`, `State.health`, and the reducer arm, the wheel, click and close routing for the page |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs`, `src/app.rs` | Modified | `note_seen` returns while unfocused, and `ring` returns while focused |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs` | Modified | The eight optional `StatusRow` fields and `LaunchdJob`, with the fixture and older-row parse tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/health.rs` | Created | `Health`, `HealthRow`, `CALM_LINE` and `health_rows` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/health_page.rs`, `src/components/mod.rs` | Created, Modified | The page's draw under its rule with a kept title and a scrolled window |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/health.rs`, `src/keys/mod.rs`, `src/keys/shell.rs`, `src/keys/tests.rs` | Created, Modified | `Context::Health`, `Action::OpenHealth`, `HEALTH_ROWS` and the two `Alt+S health` rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/palette.rs`, `src/state/context.rs`, `src/update/shell.rs`, `src/update/chat.rs`, `src/screens/*.rs` | Modified | The page's dock, its context, its open, scroll and close, and the guards that treat it as an open panel |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs`, `src/app.rs`, `tests/common/fixture.rs` | Modified | `TestDir` and the `Fixture` guard, and the three sites that dropped a guard early |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs`, `tests/end_to_end.rs`, `tests/render_keys.rs`, `tests/gallery.rs`, `tests/gallery/panels.rs` | Modified | The seen-mark, bell, page key and menu tests, and the page's two gallery states |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/*.txt` | Modified | Regenerated for the `Alt+S health` rows |
| The crate README and the `src/state`, `src/components`, `src/keys`, `src/layout`, `src/screens`, `src/update`, `src/cli`, `tests` and `tests/common` READMEs, `tests/gallery/README.md` | Modified | The new files, exports, contexts, counts and the guards |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` | Modified | `Alt+S`, the health page, the focus rule and the payload fields |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Created, Modified | BOT-190 and BOT-191 added; BOT-065, BOT-070 and BOT-103 corrected; the root page's counts, preconditions and indexes |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` | Modified | `CaseDir`, the guard `case_dir` returns, used by its callers and the `suspend`, `silent` and `launcher` cases |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs`, `src/cli/mod.rs` | Modified | The chat send's stderr file loses its name once both handles hold it, `read_whole` reads it, and `a_send_in_flight_leaves_no_stderr_file_for_a_quit_to_strand` fails while the name stands |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs`, `src/state/health.rs`, `src/components/sidebar.rs` | Modified | `calm_state_word`, the one calm set the page and the bots column read, and `health_the_calm_words_of_the_bots_column_leave_the_page_calm` |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/health-page.md`, `manual-testing-playbook.md` | Modified | BOT-190's real park line, its calm wording and a never-run triage step, in the leaf and its root entry |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The baseline ran green first: 16 `test result: ok` lines, library `640 passed`, and the `bots-tui-*` count in `$TMPDIR` went from 204,788 to 204,963, 175 folders per run. The focus work came first, then the model fields, the page's rows, its draw and keys, then the temp guards, then the docs and the playbook, each change with its tests beside it.

**The goldens.** The worktree holds other uncommitted work that had already changed the golden files, so `git diff` could not show this change alone. A copy of the crate in the session scratchpad, with the two `Alt+S` rows removed, regenerated the goldens, and the diff against the real files isolates this change: 484 lines, keys 130, lists 8, panels 166, tiers 180, chat 0. Each line was read. The key table gains the two `Alt+S` rows and renumbers the rows after them. Help panels gain `Alt+S health` and drop the last row of a fixed window. Menus count one more entry. A menu as tall as its content takes one more pane row, so one inbox row hides under it. Every style line moves one row with its text, in the same role. `write-frames.sh` changed neither mockup.

**The temp folders.** Two helpers made every leaked folder: `test_dir` in `src/cli/mod.rs` (`bots-tui-<pid>-<name>`) and `fixture` in `tests/common/fixture.rs` (`bots-tui-it-<pid>-<name>`). Both now hand back a drop guard. Three callers dropped it too early: `terminal.rs` took a `.join` of a temporary, a `cli/mod.rs` test built `repo:` from a temporary, and `typing_app` returned the app without its folder. The first two now bind the guard, and `typing_app` returns it to its seven callers. No test reads its folder after it ends, so none is kept. Each of four full runs read 205,553 `bots-tui-*` entries before and after, and `find -newer` on a marker touched before each run listed none. Other worktrees run this suite against the same `$TMPDIR`, which is why the marker check sits beside the count.

**The playbook.** BOT-065 counted twenty-one Chat tab menu entries and `1 of 21`. The menu now holds twenty-two, and a probe confirmed all twenty-two still fit at 100x30. BOT-070 and BOT-103 send a question from a second shell and expect a notice. With focus reports on, a notice now waits until the screen loses focus, so both gained a note and a triage step: keep the second shell in front. BOT-190 covers the health page, and BOT-191 covers focus in tmux with `focus-events on`, counting the focus requests and notices the pane wrote.

**The chat stderr file.** `chat_send_watched` in `src/cli/write.rs` sends the child's stderr to `$TMPDIR/bots-ui-chat-<pid>-<nanos>-<n>.err`. The file is the capture the send reads twice: while the child runs, for the progress line the working row shows, and after it exits, for the CLI's own line that becomes the notice or the failure. The send removed it after reading it, on every exit code and on a failed spawn, so a send that finished left nothing. A quit does not wait for a send, though, and the process then ends with the send's thread before that removal: `quit_does_not_wait_for_a_chat_send` took the count from 1,662 to 1,663 on the old code, which is the one file per suite run, and by the same path a real screen quit or killed during a send leaves one, read from the code rather than run against the binary. The 1,662 empty files that were already there date from 28 November to 8 December. The send now opens a second handle for reading and removes the name at once; the child writes through its handle and the screen reads from the start through its own, so the capture works as before and nothing is left to strand. On the fix the same test left the count at 1,663, and two full runs read 1,662 before and after each. The new unit test checks at each of the four steps of the `chat-steps` fixture that the path does not exist; on the old code it failed with the path standing at all four.

Deviation from the plan: AC-004 and T006 named `--lib app` for the bell test, but the test sits in `tests/end_to_end.rs` beside `ui_10`, the bell test that counts what the loop posts over the fake CLI, so both now name that command. The gallery required the new component to register its states, so `tests/gallery.rs` and `tests/gallery/panels.rs` gained two states, `blocks` and `calm`. The screen is a terminal UI, so there is no browser test; the frame tests, the goldens and the pseudo-terminal suite stand in for it. The review gate has not run; the orchestrator runs it. Next: 004-terminal-agnostic-launch.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `Unknown` behaves as `Focused` for seen marks and as `Unfocused` for notices | A terminal that never reports focus then keeps today's behaviour exactly, which the brief requires |
| A notice skipped while focused is still counted as named | Otherwise every item that landed while you watched would post the moment you looked away, long after you saw it |
| `Alt+S` binds in `main` and `inbox` only, not while typing | `Alt+S` is free there, and a chat draft keeps every key it has |
| A block appears for a bot whose state is not calm or that carries a detail | A held bot or a job launchd does not hold needs a look even while the state word reads `ok`; the calm words are the bots column's, from one shared definition, so the page and the column never disagree about a bot that has never run |
| The fix command sits on its own row, indented deeper | A row of its own copies whole with a selection, and the depth sets it apart from the prose |
| The shared `status.json` fixture is unchanged | Every frame and golden reads it, and it already carries the fields the page reads |
| Guards over end-of-test removal for the two helpers | A guard removes the folder on a panic too, and only the three callers that dropped it early had to change |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo test --release --locked --manifest-path C/Cargo.toml`, two runs on the final code | PASS: each printed 16 `test result: ok` lines of 16, 1,300 passed in all, library `654 passed`, and exited 0. After the three additions, two more runs each printed 16 `ok` lines of 16, 1,301 passed in all, library `655 passed`, and exited 0 |
| `bots-ui-chat-*` and `bots-tui-pty-*` counts around the two runs after the additions | PASS: 1,662 and 577 before and after each |
| Throwaway panicking `case_dir` case, run on the old and the new `case_dir`, then deleted | PASS: the old one left `bots-tui-pty-throwaway-panic-57658`, the guard left nothing |
| `$TMPDIR/bots-tui-*` count around each of the four full runs | PASS: 205,553 before and 205,553 after each, and 0 folders newer than the run's marker; the baseline run had added 175 |
| `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` | PASS: exit 0 |
| `cargo fmt --check` | PASS: exit 0 |
| `bash C/design/write-frames.sh` | PASS: exit 0, no `still failing:` line and no `copied` line |
| `BOTS_GOLDEN_WRITE=1` golden run, then the golden target | PASS: `8 passed`, and the 484 moved lines read as above |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS: `scenarios=167 categories=19 operator=161 ... violations=0 warnings=0`, exit 0 |
| The calm-set test, written first | PASS: on the old code `test result: FAILED. 0 passed; 1 failed`, the page drawing `never-run`, `completed` and `held` blocks; on the fix `--lib health` `test result: ok. 10 passed; 0 failed` |
| Gates after the calm set | PASS: the suite printed 16 `test result: ok` lines of 16, 1,302 passed and 1 ignored, library `656 passed`; clippy with `-D warnings` and `cargo fmt --check` exit 0; `write-frames.sh` exit 0 with no `still failing:` line; the playbook validator `PASS ... scenarios=170 categories=19 operator=164 ... violations=0 warnings=0` |
| `acceptance-criteria.md` | 17 criteria, 17 Met, none waived or superseded; tasks.md checklist P0 12/12, P1 13/13, P2 1/1, tasks T001 to T022 done |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Old folders stay until removed.** The guards stop new folders, and the 205,553 `bots-tui-*` entries that earlier runs here and in other worktrees left are still in `$TMPDIR`. The orchestrator handles their removal.
2. **Closed: every pty case now removes its folder on a panic too.** The 26 hand-rolled temp folders in `tests/pty_smoke.rs` (25 cases, with `tx_23` holding two) now come from `case_dir` under their old names, so the `CaseDir` guard removes each one whether the case passes or panics. `case_dir("")` keeps the first case's bare `bots-tui-pty-<pid>` name. `rg -n 'remove_dir_all' tests/pty_smoke.rs` now shows two hits, the fresh-start clearing inside `case_dir` and the guard's `Drop`. The `tx_23` piped folder and the quiet-minute folder are dropped early, as they were removed early before. A probe that made `ui_16` panic after writing a file into its folder left no `bots-tui-pty-title-<pid>` behind, and `pty_smoke` then passed 37 of 37 with the `bots-tui-pty-*` count in `$TMPDIR` at 577 before and after the run.
3. **Old chat stderr files stay until removed.** The send no longer strands a `bots-ui-chat-*.err` file, but the 1,662 empty ones earlier runs left in `$TMPDIR` are still there. One the baseline run of this fix made was removed.
4. **The page's fix and launchd rows have no manual scenario.** A throwaway world installs no launchd schedule, so BOT-190 shows a held bot. The fix, reinstall, moved-path and launchd rows are covered by `health_each_bot_with_something_to_say_gets_its_block` and the gallery's `blocks` state.
5. **Focus needs a terminal that reports it.** The rule cannot help where the terminal sends no focus events. tmux sends them only with `focus-events on`.
<!-- /ANCHOR:limitations -->
