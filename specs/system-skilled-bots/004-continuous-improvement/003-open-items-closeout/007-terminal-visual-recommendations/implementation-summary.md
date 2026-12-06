---
title: "Implementation Summary"
description: "The terminal screen now reads as titled panes between a tab strip and a status bar of keys, keeps what needs you on one screen by folding the quiet Activity groups, keeps a bots column from 107 columns, lists every defined bot, marks fresh results, holds motion still on request and draws a reply's tables, quotes, checklists and rules as structure."
trigger_phrases:
  - "terminal visual recommendations implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/007-terminal-visual-recommendations"
    last_updated_at: "2026-12-06T06:20:00Z"
    last_updated_by: "closeout-007-crate"
    recent_action: "Replaced the OSC 11 re-probe with mode-2031 reports through the crate's own parser (Q163)"
    next_safe_action: "Coordinator runs the r2 review of the Q163 change"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-terminal-visual-recommendations"
      parent_session_id: null
    completion_pct: 90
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

### Q163 design: mode-2031 reports through the crate's own input parser

The operator's ruling Q163 replaces the OSC 11 re-probe with mode-2031 colour-scheme reports read by the crate's own parser, so a light or dark switch shows at once.

- **Where the parser sits.** `src/input/` reads the terminal's input itself, from the same descriptor crossterm picks (stdin when it is a terminal, `/dev/tty` otherwise), with `poll` and `read`. Its own matcher takes `CSI ? 997 ; 1 n` (dark) and `CSI ? 997 ; 2 n` (light). Every other byte goes, unchanged, to crossterm 0.29's own parser, lifted into `src/input/parse.rs` under MIT with a `THIRD_PARTY_NOTICES.md` row. One change is made to it: a `CSI ?` sequence ends at its final byte, so an unknown one is dropped there and the bytes after it parse as typed. The lift needs no new dependency. crossterm's event reader is never started, and crossterm still sets raw mode, writes the modes and reads the size.
- **Why not a filter physically ahead of crossterm's reader.** crossterm 0.29 reads descriptor 0 itself and exposes no byte-level entry to its parser. A filter ahead of that reader would need a pseudo-terminal swapped onto descriptor 0. That swap drops crossterm's kqueue registration and hands every child process, the editor and the `bots` CLI calls included, the pseudo-terminal's slave. Reading the bytes once and handing them to crossterm's own parsing code gives the same result: an unowned byte is parsed exactly as crossterm would parse it.
- **Resize.** crossterm's reader sent the resize. The new reader catches `SIGWINCH` through a self-pipe it polls beside the terminal and sends the same `Resize` event.
- **Enable and disable.** The guard gains `Mode::ColorSchemeReports`. It writes `CSI ? 2031 h` after the other modes at start when the screen follows the terminal, and `CSI ? 2031 l` in `leave_all`. `leave_all` runs on every exit path: `Guard::restore` on a quit, an error return or a drop, the panic hook, the suspend before `SIGTSTP` and `run_outside` around the external editor. `enter_all` turns the mode on again after a suspend and after the editor.
- **When the screen follows.** Under the start-up query's own conditions: both ends terminals, the system theme, a tier above 16 colours, no mono or ASCII, and `BOTS_NO_BG_QUERY` unset.
- **What a report does.** It becomes `Msg::ColorScheme { dark }`. Under a system launch theme the state keeps the reported side. The draw keeps the start-up page when it lies on that side, and otherwise draws that side's fixed pairs. A theme named at start or picked from `Alt+T` ignores reports.
- **A terminal that never sends reports.** It keeps the start-up OSC 11 choice. Nothing else is written to it, and no key waits on a report.
- **Removed.** The re-probe and its timer are gone: `BG_PROBE`, `probe_sent`, `PROBE_OUT`, `arm_for_probe`, `answered_page`, `Msg::Background`, `live_page`, `next_probe`, `GROUND_PROBE_MS` and `follow_ground`. The start-up late-answer rule goes back to its form before step 4, so a whole late answer is dropped.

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
| `runtime/bots-tui/src/input/{mod,parse}.rs`, `THIRD_PARTY_NOTICES.md` | Created and modified | Q163: the crate's own terminal reader and crossterm's parser, lifted under MIT with its notice row |
| `runtime/bots-tui/src/{event,terminal,lib,app}.rs`, `src/{state,update,screens}/mod.rs`, `src/state/messages.rs` | Modified | Q163: the key loop on the new reader, mode 2031 in the guard, `Msg::ColorScheme`, and the re-probe removed |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Three steps, each one commit with its real frames under `evidence/screens/<step>/`: step 1 at `75b3b13a07b`, `b16676a1ced` and `462051ae830`, step 2 at `775d76dc1a2`, step 3 at `6045d0e01d4`, step 4 at `b524a2edafb` with its screens at `551a56adb71`. Each behaviour was pinned by a failing test first (`evidence/red-runs.md`, 29 red outputs). The goldens and design frames were rewritten and read back. Each new or changed scenario ran on the release binary through an external DeepSeek pi worker, once on the stub and once on a `cli-pi` bot on llmgateway `glm-5.3-flash` (`evidence/scenario-runs.md`). The whole suite ran through `suite-lock.sh`. The Q163 change followed the same order: the design above, five red outputs (`evidence/red/scheme-report-*.txt`, `scheme-reports-guard.txt`, `waiting-count-overflow.txt`), the build at `f7e222f807d`, the screens in `evidence/screens/q163/` and two external BOT-129 runs.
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
| The reader hands every byte it does not own to crossterm's own parser, lifted, rather than a hand-written one | A key, a paste, a mouse report and the kitty keys parse exactly as before, and the lift is MIT with a notice row, so the dependency set is unchanged |
| A report keeps the start-up page only where it lies on the reported side | A report names a side, not a colour, so the other side draws its fixed pairs rather than a colour the terminal never named |
| The reader waits up to 15 ms for more bytes after a read that ends on a lone escape byte | A slow link can cut a report right after its escape, which crossterm's parser reads as the Esc key and the rest as typed text. A key never writes its escape and its rest apart, so only a bare Esc waits, by less than a frame |
### Review r1 findings

| Finding | Where it pointed | Outcome |
|---------|------------------|---------|
| F1 upper-case hex in a probe answer typed every three seconds | `src/event.rs:501` `plain_char` via `armed_shape` at `src/event.rs:434`, against `src/terminal.rs:538` `hex_value` | Resolved by removal: no live probe is written, so no answer arrives every three seconds. The start-up late-answer rule, unchanged since before step 4, still matches lower-case hex only, so a terminal that answers upper-case and misses the 200 ms window would have that one answer typed once |
| F2 a late or missing answer has no guard or backoff | `src/app.rs:643` `probe_ground`, `src/event.rs:321` `arm_for_probe`, `SWALLOW_LIMIT` at `src/event.rs:37` | Resolved by removal: `probe_ground` and `arm_for_probe` are gone, and a report needs no answer window |
| F3 a probe answer can land in the external editor | `src/app.rs:643` writing the probe on a tick, `pause_input` in `src/event.rs` | Resolved by removal: nothing is asked on a tick. `run_outside` turns mode 2031 off before the editor starts, so no report reaches it either (`scheme_reports_are_off_on_every_way_out_and_back_on_after`) |
| F4 the probe cadence runs on the wall clock | `src/app.rs:644-647` comparing `state.now` with `next_probe` | Resolved by removal: `next_probe` and `GROUND_PROBE_MS` are gone |
| F5 thin tests around the probe | `evidence/red/theme-follow.txt` was a compile failure | Fixed: the Q163 reds are behavioural, the pty test included, and they cover split, interleaved and unknown sequences, paste, Alt and Esc keys and the mode off on every way out |
| F6 `waiting_elsewhere` sums untrusted counts unchecked | `src/components/header.rs:177` `.sum()` | Fixed: `fold(0, u64::saturating_add)`, with `waiting_counts_past_the_largest_stop_there` red first |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo test --locked` through `suite-lock.sh` | PASS, 1173 passed, 0 failed, 1 ignored with the Q163 code (`f7e222f807d`), against 1134 measured at `9ac5da06957` before it: the library 562 to 600 (30 lifted parser tests, 7 reader tests, the guard and header tests and one scheme pump test, less two probe tests), panes 141 to 142, pty_smoke 27 to 28 and end_to_end 23 to 22. Earlier: 1134 at `b524a2edafb`, 1122 at `6045d0e01d4`, baseline 1123 at `a727f995f8c` |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` | PASS, both exit 0 with no warning |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS, `scenarios=109`, `violations=0 warnings=0` |
| Scenario runs | `evidence/scenario-runs.md`: every scenario BOT-120 to BOT-130 has a latest stub and external row reading PASS, or SKIP with a named blocker; BOT-129 passed on both executors after its Q163 rewrite; BOT-130's three runtime-field signals SKIP until child 005 lands |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The runtime fields wait on child 005.** This tree's runtime emits no `reason`, `detail`, `progress` or `waitingElsewhere` and has no `bots stop`, so those draw nothing and `stop` returns the CLI's refusal until 005 merges. The screen reads each field under the runtime's own name.
2. **`bots ui` does not forward `--no-motion`.** `BOTS_NO_MOTION=1` passes through; the flag needs the runtime CLI's allowlist, handed to child 005.
3. **A report names a side, not a colour.** After a switch to the side the start did not measure, the frame draws that side's fixed pairs, not the terminal's exact page. A terminal that never sends a mode-2031 report keeps the start-up choice.
4. **A late start-up answer in upper case.** The start-up late-answer rule matches lower-case hex only, as it did before step 4, so such an answer that misses the 200 ms window is typed once.
5. **Step 4 commit subject.** `b524a2edafb`'s subject is 82 characters, two over the brief's 80; it was not amended because amending is barred.
<!-- /ANCHOR:limitations -->

---
