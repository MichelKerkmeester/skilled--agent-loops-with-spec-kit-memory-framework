---
title: "Implementation Summary"
description: "The terminal screen now reads as titled panes between a tab strip and a status bar of keys, keeps what needs you on one screen by folding the quiet Activity groups, keeps a bots column from 107 columns, lists every defined bot, marks fresh results, holds motion still on request, draws a reply's tables, quotes, checklists and rules as structure, and follows a light or dark switch through a pseudo-terminal in front of crossterm's own reader."
trigger_phrases:
  - "terminal visual recommendations implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/007-terminal-visual-recommendations"
    last_updated_at: "2026-12-06T09:30:00Z"
    last_updated_by: "closeout-007-crate"
    recent_action: "Fixed review r3 N1 and closed the child"
    next_safe_action: "None: the child is Complete; the coordinator merges it"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-terminal-visual-recommendations"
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
| **Spec Folder** | 007-terminal-visual-recommendations |
| **Completed** | 2026-12-06 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The screen now has three bands: the tab strip, the body and a status bar that names only keys. Every pane stands in a thin rounded rule with its title on the top edge, so each count sits on the pane it counts. On a small terminal the quiet Activity groups fold to one line each, so what needs you and what failed stay on one screen.

### Phase 7: terminal-visual-recommendations

Step 1 drew direction B and the six polish changes, and retired the status row and the needs-you banner. Step 2 folded Scheduled, Done, Stopped and Recurring when the list is taller than its pane, opening a group while its heading or a row of it is selected. From 107 to 131 columns a compact bots column six cells wide shows each bot's tile and state glyph beside the list and its detail pane. The column lists every bot the checkout defines, and a bot that never ran stands last with `○` and `No run yet`. Step 3 drew a failed or stopped row's reason on a second line when the activity read carries one, made a fresh done run bold until its bot is shown, added `--no-motion` and `BOTS_NO_MOTION=1`, and drew a reply's quotes, task items, tables and rules as structure. Two defects the scenario runs found were fixed red first: a 30-row terminal docked the detail, and `Alt+J` stalled on a bot a list had no row for.

Step 4 carried the operator's rulings. A compact tile names its bot by the shortest leading part no other listed bot shares: one letter where it is its own, the first letters of the first two words (`PA`, `PB`), or a first letter and digit (`A1`, `A2`) where two cells cannot tell bots apart. A reply taller than the transcript ends on `↓ <n> more lines · Ctrl+O read all`. Under the system theme a terminal that answered the start-up query is asked again every three seconds, and the key loop turns each answer into a background message while keys, pastes and mouse events pass whole. The model reads child 005's `progress` and `waitingElsewhere`: a working row draws `last <event> <age> ago · <size>`, the tab strip reads `<n> waiting elsewhere`, and the command menu offers `stop`.

### Q164 design: a pseudo-terminal interposer in front of crossterm's own reader

The operator's ruling Q164 puts the mode-2031 filter physically in front of crossterm. crossterm 0.29's event reader runs unmodified, and the crate keeps no byte parser of its own.

- **Where the filter sits.** `src/input/` opens a pseudo-terminal pair at start, keeps the real terminal on a saved descriptor (close-on-exec) and moves the pseudo-terminal's slave onto descriptor 0 with `dup2`. crossterm 0.29 on unix reads descriptor 0 when it is a terminal (`tty_fd` in `terminal/sys/file_descriptor.rs`) and builds its event source lazily on the first `poll` or `read`, keeping that descriptor and its kqueue or epoll registration. So the swap happens before the key loop's first `crossterm::event::poll` and the slave stays on descriptor 0 for the life of the screen. A copy thread reads the real terminal, takes out `CSI ? 997 ; 1 n` (dark) and `CSI ? 997 ; 2 n` (light), and writes every other byte, unchanged and in order, to the master. crossterm's own reader then parses keys, pastes, mouse reports and the kitty keys exactly as it always does.
- **When it is installed.** Whenever stdin is a terminal, so even a report the screen never asked for costs no key. Reports reach the key loop only while the screen follows the theme, under the conditions that turn mode 2031 on: both ends terminals, the system theme, a tier above 16 colours, no mono or ASCII, and `BOTS_NO_BG_QUERY` unset. A screen that cannot put the interposer in does not turn the reports on. The first build put it in only while following; the BOT-129 stub run showed a report sent to a screen that does not follow then wedges crossterm, which the Q163 reader had tolerated (`evidence/red/interposer-slow-split-and-unasked.txt`).
- **The order at start.** The interposer installs first, so crossterm's raw mode lands on the slave. The guard then turns the modes on, raw mode included, the start-up OSC 11 query reads its answer from the saved real descriptor, and only then does the copy thread start, so the query's answer never reaches the master.
- **Raw mode on both ends.** The slave is made raw at install and stays raw, so crossterm's own `enable_raw_mode` and `disable_raw_mode` on descriptor 0 save and restore a raw slave and no echo ever runs on it. The guard's `Mode::Raw` also sets the real terminal raw (`cfmakeraw`) and on the way out puts back the real terminal's settings the interposer saved at install, because crossterm's restore now lands on the slave.
- **Partial reports.** The filter holds bytes only while they are a strict prefix of a report. A lone escape byte is held at most 15 ms (`ESC_HOLD`), then passed on as the Esc key: a key never writes its escape and its rest apart, so only a bare `Esc` waits, by less than a frame. A longer prefix such as `ESC [ ? 9 9` waits for its rest with no limit, because it is an unfinished control sequence that crossterm's own parser would hold until its final byte too, so the wait costs no key crossterm would have delivered. The first build let such a prefix go after 50 ms, and the BOT-129 stub run showed a report split for 100 ms then wedged crossterm. Inside a bracketed paste nothing is held or taken, so a pasted report stays pasted text.
- **A released Esc goes alone.** A lone escape that ended its read and is let go, by its hold running out, by a pause or by a byte that does not continue it, ends at a cut. The copy thread writes the bytes up to the cut, then waits until the slave has nothing left to read, at most 10 ms (`ESC_SETTLE`), before it writes the rest. crossterm's reader then reads the escape on its own and reports Esc, and the next sequence arrives in a later read. Without the cut, Esc and a mouse report 5 ms later went in one write, and crossterm took `ESC ESC` as Esc and typed the report's tail (review r2 F1). An escape a read continues as a sequence, such as a carried `ESC` then `[A`, keeps no cut, so a sequence a line splits stays whole.
- **Resize.** The process keeps the real terminal as its controlling terminal, so `SIGWINCH` still reaches it and crossterm's own signal source sends `Resize`, with the size its `window_size` reads from `/dev/tty`, the real terminal. The key loop copies the real size onto the pseudo-terminal (`TIOCSWINSZ`) at install and on each resize, so the two never disagree.
- **The editor and child processes.** `Ctrl+G` pauses the copy thread before the guard leaves its modes and resumes it after they are back, with a handshake so no byte is read off the real terminal while the editor owns it. The editor gets a duplicate of the saved real descriptor as its stdin, and keeps stdout and stderr, which never moved. Every other child the screen starts already takes a null or piped stdin, and the master, the saved descriptor and the control pipe are close-on-exec, so no child holds a pseudo-terminal end. Ctrl+Z pauses and resumes the copy thread the same way around the stop.
- **A pause.** A pause lets only a held lone escape go. A report prefix of three bytes or more is dropped: it is no key, its tail goes to the program that holds the terminal next, and passed on with the first key after the resume it would leave crossterm waiting for a final byte and losing every key in between (review r3 N1). A two-byte `ESC [` stays held, as crossterm's own parser would hold it. The resume byte follows every pause byte written, even when the thread's answer came after the 1 s limit; a resume to a running thread changes nothing.
- **A hung-up terminal.** The copy thread stops reading on end of file or an error, records it and keeps the master open, so crossterm's reader never spins on a closed slave. The hang-up watch asks the saved real descriptor and that record instead of descriptor 0.
- **Closing the slave never waits.** Closing a pseudo-terminal slave on macOS waits until its output queue drains to the master. The copy thread reads and drops whatever the slave writes, and the restore flushes both of the slave's queues before it replaces descriptor 0, so the close cannot hang. Two screens of the first Q164 build, orphaned when their workers' tmux servers were killed, are stuck in the kernel at exactly that close.
- **Restore on every way out.** `leave_all` turns mode 2031 off and the real terminal's raw mode off on a quit, an error return, a drop, the panic hook, the suspend and the editor. The interposer's own restore stops the copy thread, moves the real terminal back onto descriptor 0 and closes the pseudo-terminal. It runs when `run` returns and from the panic hook after `leave_all`, and it runs at most once. While a stop or the editor holds the terminal, the panic hook leaves both alone: crossterm's reader is registered on the slave, and a swap under it would leave the screen with no keys once the terminal came back. Raw mode waits a bounded time for the interposer's state, so a panic cannot deadlock on it.
- **What a report does.** Unchanged from Q163: the copy thread hands it to a sink the key loop registers, which sends `Msg::ColorScheme { dark }`. Under a system launch theme the state keeps the reported side; a theme named at start or picked from `Alt+T` ignores reports. A terminal that never sends reports keeps the start-up OSC 11 choice.
- **What stays crossterm's.** An unknown `CSI ?` sequence ending in `n` other than the two reports still reaches crossterm's reader, which holds it as it always has. The filter takes only the two reports.
- **No new dependency.** The pseudo-terminal, `dup2`, `poll` and the termios calls go through `libc`, already a direct dependency.

**History.** Q158 built the follow as an OSC 11 re-probe every 3 s, because crossterm 0.29 loses every key after a `CSI ?...n` report until a `u` or `c` arrives (`evidence/red/crossterm-scheme-report-wedge.txt`). Q163 replaced it with mode-2031 reports read by the crate's own reader, which handed every other byte to a lifted MIT copy of crossterm's parser in `src/input/parse.rs` (`289062c9654`). Q164 replaced that reader: the lifted copy would need a hand re-sync on every crossterm upgrade, and the operator chose the interposer, which keeps crossterm's reader untouched. The reader, the lifted parser and its 30 tests, the resize self-pipe and the `THIRD_PARTY_NOTICES.md` row are removed.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/bots-tui/src/components/{rule,pane_frame,status_line}.rs` | Modified | The titled rule, panes on the page and the status bar |
| `runtime/bots-tui/src/components/banner.rs` | Deleted | The needs-you banner the bar replaced |
| `runtime/bots-tui/src/components/{sidebar,activity_row,routine_row,group_heading,markdown}.rs` | Modified | The compact column, the idle mark, the reason line, the weight, the fold heading and the markdown spans |
| `runtime/bots-tui/src/state/{mod,rows,attention}.rs` | Modified | The column width, the fold, the rank of a never-run bot and the walk |
| `runtime/bots-tui/src/layout/{frame,pane}.rs`, `src/style/{look,sheet,metrics}.rs` | Modified | The bands, the split by column width, the insets, the new role, glyphs and widths |
| `runtime/bots-tui/src/update/{mod,lists,reads}.rs`, `src/{app,lib,main,model}.rs` | Modified | Clicks, the walk, the defined bots, no motion and the optional fields |
| `runtime/bots-tui/src/text/markdown.rs` | Modified | Quotes, task items, tables and rules |
| `runtime/bots-tui/tests/`, `design/`, `tests/golden/` | Created and modified | `tests/panes/fold.rs`, `tests/panes/column.rs`, pins, goldens, design frames and new gallery states |
| `USER-GUIDE.md`, `ARCHITECTURE.md`, `feature-catalog/terminal-screen/terminal-screen.md`, crate READMEs | Modified | The changed behaviour |
| `runtime/bots-tui/src/{event,terminal}.rs`, `src/components/{header,scroll_marker}.rs`, `src/layout/chat.rs`, `src/state/{messages,palette}.rs`, `src/screens/mod.rs` | Modified | The live background probe, the waiting count, the more-below marker, the stop verb and the live ground |
| `manual-testing-playbook/` | Created and modified | BOT-120 to BOT-130, the index, and BOT-066, BOT-076, BOT-121 and BOT-123 wording the runs corrected; BOT-129 rewritten for Q163 |
| `runtime/bots-tui/src/input/{mod,parse}.rs`, `THIRD_PARTY_NOTICES.md` | Created and modified | Q163: the crate's own terminal reader and crossterm's parser, lifted under MIT with its notice row; both replaced under Q164 |
| `runtime/bots-tui/src/input/{mod,filter}.rs` | Rewritten and created | Q164: the pseudo-terminal interposer, its copy thread, pause and restore, and the report filter |
| `runtime/bots-tui/src/input/parse.rs`, the `THIRD_PARTY_NOTICES.md` row "Terminal input parser" | Deleted | Q164: nothing lifted from crossterm remains |
| `runtime/bots-tui/src/{event,terminal,lib,external_editor}.rs`, `THIRD_PARTY_NOTICES.md` editor row | Modified | Q164: the key loop on `crossterm::event`, raw mode on the real terminal, the pause around the editor and a stop, the hang-up watch on the real terminal, the editor's real stdin; r1 F1: upper-case hex in a late answer |
| `runtime/bots-tui/tests/{pty_smoke,interposer,architecture}.rs`, `tests/README.md` | Modified and created | Q164: eight interposer pty cases, the restore target and the guard that no copy of crossterm's parser remains |
| `runtime/bots-tui/src/{event,terminal,lib,app}.rs`, `src/{state,update,screens}/mod.rs`, `src/state/messages.rs` | Modified | Q163: the key loop on the new reader, mode 2031 in the guard, `Msg::ColorScheme`, and the re-probe removed |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Three steps, each one commit with its real frames under `evidence/screens/<step>/`: step 1 at `75b3b13a07b`, `b16676a1ced` and `462051ae830`, step 2 at `775d76dc1a2`, step 3 at `6045d0e01d4`, step 4 at `b524a2edafb` with its screens at `551a56adb71`. Each behaviour was pinned by a failing test first (`evidence/red-runs.md`, 29 red outputs). The goldens and design frames were rewritten and read back. Each new or changed scenario ran on the release binary through an external DeepSeek pi worker, once on the stub and once on a `cli-pi` bot on llmgateway `glm-5.3-flash` (`evidence/scenario-runs.md`). The whole suite ran through `suite-lock.sh`. The Q163 change followed the same order: the design, five red outputs (`evidence/red/scheme-report-*.txt`, `scheme-reports-guard.txt`, `waiting-count-overflow.txt`), the build at `f7e222f807d`, the screens in `evidence/screens/q163/` and two external BOT-129 runs. The Q164 change too: the design above first, then the red outputs (`evidence/red/interposer-pty.txt`, `interposer-architecture.txt`, `interposer-restore.txt`, `osc11-upper-case-late-answer.txt`), the build, and external runs of BOT-129 and BOT-130 on both executors.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The list folds only when it is taller than its pane | The fable item reads "when the rows outgrow the body", and a list that fits loses nothing by drawing open |
| A folded heading takes the selection like a row | One key opens a group and leaving it folds it again, so no new key is needed |
| The compact column is six cells, its rule included, with no title | At 107 columns the main region keeps 98, the width the detail pane needs |
| A defined bot with no status row is added after the own-identity filter | The status read's `checkout.bots` already names every defined bot, so no runtime change was needed |
| The reason fields are optional and read ahead of the runtime | A row from today's runtime keeps its one line, and the runtime half goes to child 005 |
| A fresh result takes a weight, not a colour | The sheet's tests hold that Mono keeps every weight |
| A table wider than the reply keeps its rows as typed | Cutting a cell hides text the reader cannot scroll to |
| On a list the walk passes a bot with no row | Without it `Alt+J` stalled on a never-run bot and never wrapped |
| A tile holds two cells at most, a first letter and digit past that | The compact column has four inner cells and the state glyph keeps the last |
| The theme follow reads mode-2031 reports through the crate's own reader (Q163), which replaced the OSC 11 re-probe | crossterm 0.29 loses every key after a `CSI ?...n` report until a `u` or `c` arrives (`evidence/red/crossterm-scheme-report-wedge.txt`), and the operator chose an own parser over the re-probe's lag of up to three seconds |
| The reader hands every byte it does not own to crossterm's own parser, lifted, rather than a hand-written one (Q163, replaced) | A key, a paste, a mouse report and the kitty keys parse exactly as before, and the lift is MIT with a notice row, so the dependency set is unchanged |
| A pseudo-terminal interposer stands in front of crossterm's own, unmodified reader (Q164) | The operator chose it over the Q163 reader, so a crossterm upgrade needs no hand re-sync of a lifted parser |
| The interposer goes in whenever stdin is a terminal, and reports reach the key loop only while the screen follows | A report the screen never asked for would otherwise wedge crossterm's reader, which the BOT-129 stub run showed; a screen that cannot put the interposer in does not turn the reports on |
| The slave is raw for its whole life and the real terminal's raw mode is set beside crossterm's | crossterm's own raw mode lands on descriptor 0, the slave, so its restore would leave the real terminal raw; the real terminal's settings saved at install are put back by the guard's `Mode::Raw` |
| The copy thread starts after the start-up OSC 11 query | The query reads its answer off the real terminal, so that answer never reaches crossterm through the master |
| The copy thread drains the master and the restore flushes the slave before closing it | Two first-build screens hung unkillably in the slave's close, which waits for an output queue nobody read; `bytes_written_to_stdin_do_not_hold_the_restore` covers it, with no red run because a red leaves another unkillable process |
| A pause is a handshake on a control pipe, and the master is non-blocking | The editor gets every byte only if no read is in flight when it starts, and a full master never blocks the thread from answering a pause |
| A report keeps the start-up page only where it lies on the reported side | A report names a side, not a colour, so the other side draws its fixed pairs rather than a colour the terminal never named |
| A released lone escape is written alone and the rest waits up to 10 ms for crossterm to read it (review r2 F1) | The reviewer's first fix: it keeps the 15 ms hold that protects a report cut after its escape, and the bound keeps a busy screen from stalling input; dropping the hold instead would be the operator's trade-off |
| The filter holds a lone escape up to 15 ms and a longer report prefix with no limit | A key never writes its escape and its rest apart, so only a bare Esc waits; a longer prefix is an unfinished sequence crossterm would hold anyway, so a report cut there completes however late its rest arrives |
### Review r1 findings

| Finding | Where it pointed | Outcome |
|---------|------------------|---------|
| F1 upper-case hex in a probe answer typed every three seconds | `src/event.rs:501` `plain_char` via `armed_shape` at `src/event.rs:434`, against `src/terminal.rs:538` `hex_value` | Resolved by removal for the live probe. The leftover in the start-up late-answer rule is fixed under Q164: crossterm reports an upper-case letter with Shift, so `plain_char` now takes Shift with an upper-case letter as that letter; `dl_02_a_late_reply_in_upper_case_hex_is_not_typed` failed first (`evidence/red/osc11-upper-case-late-answer.txt`) and passes |
| F2 a late or missing answer has no guard or backoff | `src/app.rs:643` `probe_ground`, `src/event.rs:321` `arm_for_probe`, `SWALLOW_LIMIT` at `src/event.rs:37` | Resolved by removal: `probe_ground` and `arm_for_probe` are gone, and a report needs no answer window |
| F3 a probe answer can land in the external editor | `src/app.rs:643` writing the probe on a tick, `pause_input` in `src/event.rs` | Resolved by removal: nothing is asked on a tick. `run_outside` turns mode 2031 off before the editor starts, so no report reaches it either (`scheme_reports_are_off_on_every_way_out_and_back_on_after`) |
| F4 the probe cadence runs on the wall clock | `src/app.rs:644-647` comparing `state.now` with `next_probe` | Resolved by removal: `next_probe` and `GROUND_PROBE_MS` are gone |
| F5 thin tests around the probe | `evidence/red/theme-follow.txt` was a compile failure | Fixed: the Q163 reds are behavioural, the pty test included, and they cover split, interleaved and unknown sequences, paste, Alt and Esc keys and the mode off on every way out |
| F6 `waiting_elsewhere` sums untrusted counts unchecked | `src/components/header.rs:177` `.sum()` | Fixed: `fold(0, u64::saturating_add)`, with `waiting_counts_past_the_largest_stop_there` red first |

### Review r2 findings

| Finding | Where it pointed | Outcome |
|---------|------------------|---------|
| F1 (P1) Esc and the next sequence in one write, typed by crossterm | `src/input/filter.rs` hold and break, `src/input/mod.rs` single write | Fixed: the filter records a cut after a released lone escape and the copy thread writes up to it, then holds the rest until the slave is read, at most 10 ms. `an_esc_then_a_sequence_reaches_crossterm_as_two_events` (pty, real install and copy thread, unmodified crossterm) failed first with 22 events, the mouse report, arrow and paste typed as keys (`evidence/red/r2-esc-then-sequence.txt`), and passes with six; `a_released_lone_escape_ends_at_a_cut` pins the filter side |
| F2 a late pause answer leaves the thread paused | `src/input/mod.rs` `pause` and `Paused::drop` | Fixed: the resume follows every pause byte written. `a_late_pause_answer_is_still_followed_by_a_resume` failed first (`evidence/red/r2-late-pause-answer.txt`) and passes |
| F3 a panic while the editor has the terminal swaps descriptor 0 | `src/terminal.rs` panic hook, `src/input/mod.rs` `uninstall` and `set_real_raw` | Fixed: `restore_active` reports whether the screen held the terminal and the hook uninstalls only then; `set_real_raw` waits a bounded time. `a_panic_while_the_terminal_is_lent_leaves_the_interposer_in` failed first (`evidence/red/r2-panic-while-lent.txt`) and passes |
| F4 a pause passes a held report prefix to crossterm | `src/input/mod.rs` pause branch | Fixed in two rounds: r2 kept the prefix held across the pause (red, `evidence/red/r2-pause-prefix-and-copy-cases.txt`), and review r3 N1 showed the first key after the resume then released it; the prefix is now dropped at the pause |
| F5 teardown proven only together, no large paste, a typo | `tests/interposer.rs`, `tests/architecture.rs` | Fixed: `the_copy_thread_drains_what_the_slave_writes` and `emptying_the_queues_leaves_a_close_nothing_to_wait_for` each fail with only their own guard removed (`evidence/red/r2-teardown-each-alone.txt`); `a_paste_bigger_than_the_input_queue_passes_whole` pushes a paste over 64 KB with escapes through the copy thread byte for byte; the test is now `keys_go_through_crossterms_own_reader` |
| F6 `ce6d4b4efe8` carries child 011's message | history | Nothing to do: the coordinator keeps both commits |

### Review r3 findings

Review r3 passed with 0 P0, 0 P1 and 1 P2.

| Finding | Where it pointed | Outcome |
|---------|------------------|---------|
| N1 (P2) a prefix held across a pause wedges crossterm when the first key after the resume breaks it | `src/input/filter.rs` pause release and break | Fixed: the filter's `ready_for_pause` drops a held prefix of three bytes or more and still passes a lone escape. `a_pause_drops_a_held_report_prefix` (prefix, pause, resume, then `zab` must reach the slave as `zab`) and `a_pause_lets_only_a_lone_escape_go` failed first, the slave reading `ESC [ ? 9 9 z a b` (`evidence/red/r3-pause-drops-prefix.txt`), and pass |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo test --locked` through `suite-lock.sh` | PASS, 1169 passed, 0 failed, 1 ignored at the close with the review r3 fix (`evidence/close-final-suite.txt`), the same count as before it because the two pause cases were rewritten, not added. Before that, 1169 passed, 0 failed, 1 ignored with the review r2 fixes (`evidence/r2-final-suite.txt`), against 1160 at `e3ac1552ef9`: the library 574 to 582 and `interposer` 4 to 5. Before that, 1160 passed, 0 failed, 1 ignored with the Q164 code (`evidence/q164-final-suite.txt`), against 1173 measured at `0fbc151861a` before it (`evidence/q164-baseline-suite.txt`): the library 600 to 574 (30 lifted parser tests, 7 reader tests and the scheme pump test removed; 6 filter, 4 interposer and 2 late-answer tests added), architecture 5 to 6, the new `interposer` target 4 and pty_smoke 28 to 36. Before that, 1173 passed with the Q163 code (`f7e222f807d`), against 1134 measured at `9ac5da06957` before it: the library 562 to 600 (30 lifted parser tests, 7 reader tests, the guard and header tests and one scheme pump test, less two probe tests), panes 141 to 142, pty_smoke 27 to 28 and end_to_end 23 to 22. Earlier: 1134 at `b524a2edafb`, 1122 at `6045d0e01d4`, baseline 1123 at `a727f995f8c` |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` | PASS, both exit 0 with no warning |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS, `scenarios=137`, `violations=0 warnings=0` |
| Scenario runs | `evidence/scenario-runs.md`: every scenario BOT-120 to BOT-130 has a latest stub and external row reading PASS, or SKIP with a named blocker; after Q164, BOT-129 and BOT-130 passed on both executors with every signal run, after the first Q164 runs found two crate defects (fixed red first) and two scenario wording defects (corrected); on the review r2 build, BOT-129 passed again on both executors (review r2 table) |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The runtime fields come from child 005.** Child 005 is merged into this tree, so the runtime emits `progress` and `waitingElsewhere` and has `bots stop`; where a payload lacks a field, the screen draws nothing for it. The screen reads each field under the runtime's own name.
2. **`bots ui --no-motion` came with child 005.** The runtime CLI's allowlist now names `--no-motion` (`.skilled/bin/bots.cjs`), beside `BOTS_NO_MOTION=1`.
3. **A report names a side, not a colour.** After a switch to the side the start did not measure, the frame draws that side's fixed pairs, not the terminal's exact page. A terminal that never sends a mode-2031 report keeps the start-up choice.
4. **A lone Esc waits up to 15 ms, and what follows a released one up to 10 ms more.** A report a slow link cuts right after its escape for longer than 15 ms is passed on and typed. A longer cut prefix waits for its rest, as crossterm would. If crossterm has not read a released Esc within 10 ms, because the screen is busy, the next bytes go anyway and can still merge with it.
5. **Step 4 commit subject.** `b524a2edafb`'s subject is 82 characters, two over the brief's 80; it was not amended because amending is barred.
6. **Unknown `CSI ? ... n` sequences still reach crossterm.** The filter takes only the two mode-2031 reports, so any other such sequence is held by crossterm's reader as it always has been.
7. **The published screenshot set is child 009's.** Operator ruling Q165: the set under `assets/screenshots` is re-captured in child 009, not here. This child's frames live only under `evidence/screens/`.
<!-- /ANCHOR:limitations -->

---
