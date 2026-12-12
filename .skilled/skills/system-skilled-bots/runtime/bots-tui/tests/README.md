---
title: "bots-tui tests: the crate integration tests"
description: "The crate's integration test targets, the modules each one loads, the fake bots CLI they all run and the commands that run them."
trigger_phrases:
  - "bots-tui integration tests"
  - "bots-ui test targets and fake bots CLI"
version: 1.0.2.0
---

# bots-tui tests: the crate integration tests

---

## 1. OVERVIEW

`tests/` holds the crate's integration test targets. Each top-level `.rs` file is one cargo test target and a crate root, so it declares its own modules and cargo builds it as its own binary. `answer_flow.rs`, `chat.rs` and `panes.rs` load the modules in the subfolder of the same name through `#[path = "..."]` lines, and `gallery.rs` loads the five entry modules under `gallery/`. `gallery.rs` and `golden.rs` also load `chat/support.rs` and `panes/support.rs`, and `conversations.rs` loads `chat/support.rs`, the support modules that build the chat and pane states their entries read. The targets that declare `mod common` are `answer_flow.rs`, `chat.rs`, `cli_client.rs`, `conversations.rs`, `end_to_end.rs`, `gallery.rs`, `golden.rs` and `panes.rs`. `end_to_end.rs` also loads `panes/support.rs` through a `#[path]` line, for the fixed clock `support::now` and the expected frames `support::expected_frame` reads. `architecture.rs`, `interposer.rs`, `notices.rs`, `pty_smoke.rs` and `render_keys.rs` stand alone.

The `answer_flow`, `chat`, `cli_client`, `end_to_end` and `pty_smoke` targets run the fake bots CLI at `fixtures/bots` instead of the real one. The `panes`, `render_keys`, `golden`, `gallery` and `conversations` targets draw from states the tests build, and `architecture` and `notices` read the crate's own sources, so none of them starts a CLI at all. `common::fixture::fixture` builds a temp folder per test, points the program at the fake CLI and passes that folder as `--repo`, so a test reads canned payloads and never a live state root. The frames a test compares against come from the crate's `design/` documents through `common::frames::load_frame`, and `golden` compares against the recorded blocks under `golden/` instead.

---

## 2. DIRECTORY TREE

```text
tests/
├── answer_flow.rs      # Target: the answer flow, proven from the fake CLI's argv log
├── architecture.rs     # Target: the module layout, read from the crate's own sources
├── chat.rs             # Target: the chat tab's frames and the flows behind them
├── cli_client.rs       # Target: the argv `read` and `answer` build, and a failed read's stderr
├── conversations.rs    # Target: the six seeded conversations landed on the chat tab and drawn
├── end_to_end.rs       # Target: the scripted loop, from the fake CLI to a drawn frame
├── gallery.rs          # Target: every component in every state, drawn from a fixture
├── golden.rs           # Target: every drawn cell, style run and cursor against a recorded block
├── interposer.rs       # Target: the input interposer's restore, and Esc then a sequence through crossterm
├── notices.rs          # Target: the files lifted from Codex quote its NOTICE line byte for byte
├── panes.rs            # Target: the pane bodies, their states and the frames they match
├── pty_smoke.rs        # Target: the built binary answering one item on a real pseudo-terminal
├── render_keys.rs      # Target: every bound key drawn, and the shell bands at both sizes
├── answer_flow/        # The modules `answer_flow.rs` loads: lock, no_write, prompt_list, quit, refusal, support, typing, writes
├── chat/               # The modules `chat.rs` loads: flow, identity, snapshot, support
├── common/             # `common/fixture.rs` builds a fake CLI, `common/frames.rs` loads a design frame and writes one back
├── fixtures/           # The fake bots CLI and the payloads it prints
├── gallery/            # The five entry modules `gallery.rs` loads: chat, frame, lists, panels, states
├── golden/             # The recorded blocks `golden.rs` compares: lists.txt, chat.txt, panels.txt, tiers.txt, keys.txt
└── panes/              # The 30 modules `panes.rs` loads: activity, budget, chat, clip, column, dl_04 to dl_12, dl_15 to dl_17, filter, first_run, fold, ground, inbox, markers, reorder, routines, sanitize, snapshot, states, support, wide, and `end_to_end.rs`, `gallery.rs` and `golden.rs` load its support module
```

---

## 3. TEST TARGETS

| Target | What it proves | Command |
|---|---|---|
| `answer_flow` | The answer flow, proven from the fake CLI's argv log, so no test needs a terminal. The modules cover the in-flight lock, the paths that must write nothing, the prompt's numbered list and its wrap, the quit path, refusals and expired items, the typed line's caret and the argv each answer writes. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test answer_flow` |
| `architecture` | The crate's own module layout. Every file under `src/` is cut at its first test-only module and stripped of comments, then two scanners run. The import scanner checks every `crate::` name against a table of the crate modules each folder may name, and the look scanner fails on a colour, a weight, a border, a glyph or a non-ASCII byte in a file under `components/` or `screens/`. Two more tests drive the same scanners on built source, so a scanner cannot go quiet. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture` |
| `chat` | The chat tab's frames against the approved chat mockups, and the flows behind them: the send's exit routing, the footer lines each chat mode draws, the chat worker beside the reads and the quit with a send out. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test chat` |
| `cli_client` | The argv `read` and `answer` build for each surface, and that a non-zero exit carries its stderr line while the next read still lands. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test cli_client` |
| `conversations` | The six seeded conversations under `fixtures/conversations/`, each landed on the chat tab and drawn: the caption's message count, the turns that must survive whole, the markers a renderer strips, the tail the desktop size follows, wide and combining text, the failed, parked and redacted turns and the placeholder an empty reply draws. Links draw their text and then their target, and block quotes, tables, rules and task items draw as structure with none of the characters that typed them. One test writes two frames of the wide transcript through the terminal's own diff and replays the bytes into a grid of cells, so a keycap row keeps the character after it on the incremental write a scroll sends too. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test conversations` |
| `end_to_end` | The scripted loop, from the fake CLI to a drawn frame, compared cell for cell with the design at 80x24 and 120x40. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test end_to_end` |
| `gallery` | Every component of the library in every state, drawn from a fixture and a fixed clock. `STATES` holds the 36 component files and their 161 states, `every_component_has_every_state` holds the table and the folder together, `every_state_draws` fails a blank state and a draw that leaves its area, `every_key_reaches_a_cell` proves every ink, role, glyph, stand-in and column width of the sheet moves a cell, and `gallery_shows_every_component` prints the library as ANSI and writes the same frames under the target tmpdir. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery` |
| `golden` | Every drawn cell, every run of styled cells and the cursor of a fixed list of frames, recorded in `golden/lists.txt`, `golden/chat.txt`, `golden/panels.txt`, `golden/tiers.txt` and `golden/keys.txt` and compared cell for cell. The tests are `golden_lists`, `golden_chat`, `golden_panels`, `golden_tiers` and `golden_key_table`, and `state_table_is_complete` holds each entry list and its recorded blocks together so a state cannot drop out unseen. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden` |
| `interposer` | The input interposer's restore, run as a child of the test binary on a real pseudo-terminal: with the interposer and the guard in, a panic and a clean return each turn mode 2031 off after it was turned on and leave the real terminal back on descriptor 0 with raw mode off, and the panic prints only after the restore; bytes left on the slave never hold the restore; and an Esc followed within 5 ms by a mouse report, an arrow key or a paste reaches crossterm's own unmodified reader as Esc and that one event. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test interposer` |
| `notices` | The files lifted from OpenAI Codex quote the source project's NOTICE copyright line byte for byte, no-break spaces included, so a hand-typed copy that loses them fails. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test notices` |
| `panes` | The pane bodies, their states and the frames they must match, plus the row budget, the display-width cut, the control characters that must never reach the buffer, the `filter <text>` command and the first-run check page. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes` |
| `pty_smoke` | The built binary on a real pseudo-terminal: it answers one inbox item and exits cleanly on `Ctrl+D`, keeps the terminal title, reads `Ctrl+J` as its own key, redraws for a mode-2031 colour-scheme report with no key lost, puts the interposer's pseudo-terminal on stdin, holds a report cut after its escape, passes a paste and a resize, hands the real terminal to the editor and suspends to a job control shell on `Ctrl+Z`, its launcher parent included, while an orphaned screen keeps running, and a closed terminal with no signal quits with `129`. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --release --test pty_smoke` |
| `render_keys` | Every bound key drawn in the context it binds, and the shell bands at both sizes, the top bar's failed, stale and listener flags included, with the body rows left to the panes. | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test render_keys` |

`pty_smoke` opens a pseudo-terminal with `posix_openpt`, sets it to 80x24 with `TIOCSWINSZ` and starts `CARGO_BIN_EXE_bots-ui` with the slave as its controlling terminal, or without that session for the hang-up case whose closed terminal sends no signal. It writes a shim at `<tree>/.skilled/bin/bots.cjs` that hands every call to the fake CLI, presses `]`, `Enter` and `y`, then checks the log holds one `answer --scope once` line before pressing `Ctrl+D` and checking exit code 0.

The redesign tests that each target root holds, the send-outcome tests the library holds and the one test that replays a frame's bytes, one line each:

| Target | Test | What it proves |
|---|---|---|
| `panes` | `vr_02_bands_give_the_body_every_row_the_chrome_leaves` | The body takes every row the chrome leaves at 80x24, 140x40, a 46x36 phone and the 24x8 floor, where it keeps six body rows, four of them text rows. |
| `panes` | `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` | The active tab reads from its bold label and the heavy run in the rule under it, and a mono frame drops every colour of that bar and that rule while the label keeps its weight. |
| `panes` | `vr_04_the_activity_title_holds_the_counts_the_bar_drops` | The Activity pane's title carries the needs-you and working counts, and the status bar repeats neither on any tab. |
| `panes` | `vr_04_the_strip_gives_the_age_of_an_old_activity_read` | The tab strip's right end names the read's age, past the freshness window too, and the status bar names no age. |
| `panes` | `vr_06_selected_row_reads_by_its_mark_not_reverse_video` | One body row carries the focus mark and the bold name with no reverse video, while the caption and the headings stay muted and every age ends on the list's last column. |
| `panes` | `vr_07_detail_is_text_with_no_border` | The page beside the list is plain text, with no edge glyph and no field label, run id or path. |
| `panes` | `vr_07_detail_sits_beside_the_list_from_100_columns` | The page starts three blank columns past the list from 100 columns, and a 99-column body draws the list alone. |
| `panes` | `vr_07_times_read_as_an_age_and_a_local_date` | Every time on a page reads as an age and the local date, an expired ask says how long ago it stopped taking an answer and an ask with no expiry draws no wait. |
| `panes` | `vr_08_empty_panes_start_where_the_first_row_would` | An empty, loading or failed page draws a bold title on the body's first row one column in and no page line is centred, a filter that keeps no row draws the same title, and a body too narrow for the sidebar names its bots under the sentence. |
| `panes` | `vr_08_first_run_names_the_next_command` | The first-run page names the one gap the reader can close and keeps the setup command even when the body is too short to preview the tabs. |
| `panes` | `vr_10_panels_dock_to_the_bottom_and_fit_their_content` | The approval, the question, the command menu and the help dock under one bold rule at the pane's bottom with no box, as tall as their content, with the list behind them kept. |
| `panes` | `vr_10_ascii_draws_a_stand_in_for_every_new_glyph` | Every glyph the redesign adds draws its ASCII stand-in under `--ascii`, and no cell of a swept frame holds a byte at or above 0x80. |
| `chat` | `vr_09_operator_turn_is_plain_text_on_the_page` | The operator's turn draws as plain text on the page, with no band behind it at any tier. |
| `chat` | `vr_09_reply_metadata_is_one_muted_line_after_the_text` | A reply's facts line holds the bot, the separator and an age in the muted ink, with no clock time and no month. |
| `chat` | `vr_09_composer_mark_turns_bold_while_typing` | The composer's mark takes the typing weight while a draft is written and the resting weight when it is not, and both rules keep one weight. |
| `chat` | `vr_09_composer_is_one_bare_row_under_nine_body_rows` | A body of eight text rows gives the composer one bare row, and a body of nine gives it the two rules as well. |
| `chat` | `vr_09_folded_ask_draws_from_28_body_rows` | The folded ask stands above the composer's top rule beside the sidebar from 28 body rows, and a narrower body hands the same sentence to the status row. |
| `chat` | `vr_09_transcript_starts_at_the_top_on_a_desktop` | A desktop transcript that fits reads from the top, two rows under the caption, while a narrow or short body keeps its newest turn above the composer and a filled desktop window keeps that same bottom edge. |
| `chat` | `vr_09_a_desktop_window_that_cannot_hold_the_conversation_ends_on_its_last_row` | A desktop window that cannot hold the whole conversation ends on the newest turn's facts line, with its empty rows above its lines, and a scrolled window spends that last row on the jump marker. |
| `chat` | `tx_06_a_send_that_waits_for_a_busy_bot_is_not_put_back` | A send that exits 6 saved its line behind a busy bot, so the draft stays empty, the line queued behind it goes out, the transcript is read again, and the notice row holds the CLI's sentence with no failed mark and no resend key in either composer mode, marked by the exit code alone though the sentence never says it waits. |
| `chat` | `tx_06_a_send_that_lands_clean_clears_the_waiting_notice` | The next send that lands with no warning takes the waiting notice off the row, so no line about a held message outlives the send that ran. |
| `chat` | `tx_26_every_wheel_notch_moves_the_transcript_one_line` | One notch of the wheel moves a scrolled transcript by exactly one line: the window fills every row it has, the lines it draws are the ones above the scroll position shifted down a row, and the count of messages above it falls only as a message leaves, down to the first message's first line. |
| `chat` | `tx_26_a_scrolled_window_never_counts_zero_earlier_messages` | A scrolled window never counts zero earlier messages: at the top of the conversation its first row is a blank and the first message's first line is on screen, and a cut that leaves only lines of the first message above the window draws `↑ Earlier lines · PgUp` with no count. No notch of the wheel draws the words `0 earlier`. |
| `chat` | `tx_26_a_window_at_rest_with_one_tall_turn_never_counts_zero_earlier` | A window at rest whose only turn is taller than the window draws that turn from its start, so nothing is above it and its first row is a blank rather than a count of zero. |
| `chat` | `tx_26_page_up_and_down_leave_no_line_undrawn` | A page up or down leaves no line of the conversation undrawn: each page ends on the first line the window drew before the key, so the walk from rest to the top of the transcript and back draws every display line at least once and no line is a page away from the one drawn. |
| `chat` | `tx_26_the_first_up_on_a_tall_reply_stays_on_the_lines_in_view` | One Up on a reply taller than the window opens the scrolled window on the line the window at rest opened on rather than on the lines its marker said were hidden, draws nothing under that window's last line, and one Down draws the window at rest again. |
| `chat` | `tx_26_a_search_hit_under_a_tall_reply_is_drawn` | A search jump stands on a line the window draws, even among the lines a reply taller than the window leaves under the window at rest: `Enter` jumps to the newest match of `line 38` and that line is drawn, a second hit higher up the reply is drawn too, and Down from a searched line goes back to rest while Up opens the scrolled window over the lines in view. |
| `answer_flow` | `vr_10_approve_waits_until_the_ask_is_shown` | The `y` key approves only while the last line of the question is in view, and the status row reads `read the ask first` until then. |
| `answer_flow` | `vr_10_a_refused_panel_never_approves_an_ask_out_of_view` | After a refusal, across phone and desktop widths, short heights and every page step, `y` approves only while the drawn view holds the last line of the question. |
| `render_keys` | `vr_05_footer_keeps_every_label_in_one_muted_weight` | Both footer lines draw in the one muted weight, so no label reads lighter or heavier than its neighbour. |
| `pty_smoke` | `vr_16_phone_rail_bytes_reach_every_action` | Every byte the phone app's key rail sends reaches its action on a real pseudo-terminal at the phone's 46x36 size, one press at a time. |
| `lib` | `tx_06_a_waiting_send_lands_with_the_cli_sentence` | An exit 6 lands as a saved send whose notice is the CLI's own first stderr line rather than a composed exit line. |
| `conversations` | `a_keycap_row_keeps_every_character_after_a_scroll` | Two frames of the wide transcript go through the terminal's own diff and the crossterm backend, and the bytes are replayed into a grid that moves a cursor and advances it by each glyph's width: the row a keycap sits on keeps every character after it, on the incremental write a PgUp sends as well as on the first frame. |

The six redesign checks that live in `panes/wide.rs` are listed in [`panes/README.md`](panes/README.md).

---

## 4. SHARED PIECES

`common/mod.rs` declares the `fixture` and `frames` modules under `#![allow(dead_code)]`, because each test binary uses only some of the helpers.

`chat/support.rs` and `panes/support.rs` build the states their own targets draw, and `gallery.rs` and `golden.rs` load both through `#[path]` lines. Each is written as a support module of its target and reaches `common` through `super`, so a target that loads one must also declare `mod common`, and the two new targets do.

| File | Responsibility |
|---|---|
| `common/fixture.rs` | `FIXTURE` names the fake CLI. `fixture(name, scenario)` makes a temp folder named after the process and the test, removed when the fixture drops, then returns a `Fixture` whose `program` runs `bash` with the fake CLI first, the log path and the scenario. `Fixture::logged()` returns the calls the fake CLI appended, and an empty list before the first call. |
| `common/frames.rs` | `load_frame(heading, size)` reads `../design/mockups.md` and `load_frame_in(doc, heading, size)` reads a named document. Both find the `### <heading>` section, then the `**<size>**` line, then the `text` fence and pad every line to the declared width so a drawn line compares without trimming. `write_rows(doc, heading, size, drawn, rows)` writes the named rows a test just drew back into the document, and it returns at once unless `BOTS_FRAMES_WRITE` reads `1`. A row outside the frame or outside what the caller drew stops the run rather than writing a wrong line, and the write goes through a temporary file and a rename under one lock, so two test threads never interleave inside a document. |

`fixtures/bots` is a bash script that stands in for the bots CLI. It appends each call to `--fixture-log` before it can fail or stall, prints the payload from `fixtures/payloads/` for `status`, `activity`, `inbox`, `routines` and `chat --list`, answers `answer` with `bots: answered` and answers each of the five operator verbs with `bots: <verb> done`. A `--fixture-scenario` name picks the behaviour: `ok`, `slow`, `run-slow`, `hold-answer`, `slow-hold-answer`, `fail-VERB`, `refuse-REASON`, `verb-refuse-REASON`, `empty`, `warn` and the `chat-*` names. A chat send appends to `chat-appended.jsonl` beside the log, and the transcript reads it back, so a test sees what it sent on the next call.

`fixtures/payloads/` holds the JSON the fake CLI prints. `panes/support.rs` builds each payload into the test binary with `include_str!`, and `chat/support.rs` reads each one at run time through `payload_path(name)` and `std::fs::read_to_string`. Both open a payload by its file name.

No test reads a live state root. `common::fixture::fixture` builds a temp folder per test and passes it as `--repo`, and the fake CLI prints canned payloads instead of reading an index. The only `.local/state` string in the folder is the `indexPath` field inside `fixtures/payloads/status.json`, which is data the screen draws, not a path a test opens.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test answer_flow
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --release --test pty_smoke
```

The first runs the unit tests and every target. The second is the per-target form, and it works for any target name in the table. The third builds the release binary and runs `pty_smoke`, which starts `bots-ui` in a pseudo-terminal, presses the keys that approve one inbox item and checks the fake CLI logged one `answer` line.

The `golden` files rewrite only when a run asks them to:

```bash
BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden
```

That run records the five files under `golden/` from what the entries draw, and a plain run then compares against them. A golden failure names the file, the line and the block it sits under, and ends with the hint to rewrite only when a drawn change is intended. The frame comparisons write the same way through `BOTS_FRAMES_WRITE=1`, which `panes`, `chat`, `answer_flow` and `end_to_end` pass to `common::frames::write_rows`, and [`../design/write-frames.sh`](../design/write-frames.sh) runs that pass, copies both design documents to the files CI diffs and then runs its targets again plainly.

The `gallery` target prints as well as checks. Run it with `-- --nocapture` to see all 36 components in the terminal:

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture
```

The same run writes each component's frames as `.ans` and `.txt` under `CARGO_TARGET_TMPDIR/gallery`, so two runs can be compared.

Expected result: every target prints a `test result: ok` line and cargo exits 0.

One `panes` test is ignored by default. `two_thousand_rows_draw_under_16ms` in `panes/budget.rs` carries `#[ignore = "a timing check the operator runs locally, so a loaded runner cannot fail the gate"]`. Run it on its own:

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes -- --ignored two_thousand_rows_draw_under_16ms
```

---

## 6. RELATED

- [`../README.md`](../README.md) the crate, its build, its keys and its exit codes
- [`../src/README.md`](../src/README.md) the binary modules under test
- [`answer_flow/README.md`](answer_flow/README.md) the modules behind the answer flow target
- [`chat/README.md`](chat/README.md) the modules behind the chat target
- [`common/README.md`](common/README.md) the fixture builder and the frame loader
- [`fixtures/README.md`](fixtures/README.md) the fake bots CLI and the payloads it prints
- [`panes/README.md`](panes/README.md) the modules behind the panes target
