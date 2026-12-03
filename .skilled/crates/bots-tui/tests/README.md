---
title: "bots-tui tests: the crate integration tests"
description: "The crate's integration test targets, the modules each one loads, the fake bots CLI they all run and the commands that run them."
trigger_phrases:
  - "bots-tui integration tests"
  - "bots-ui test targets and fake bots CLI"
version: 1.0.0.0
---

# bots-tui tests: the crate integration tests

---

## 1. OVERVIEW

`tests/` holds the crate's integration test targets. Each top-level `.rs` file is one cargo test target and a crate root, so it declares its own modules and cargo builds it as its own binary. `answer_flow.rs`, `chat.rs` and `panes.rs` load the modules in the subfolder of the same name through `#[path = "..."]` lines, and `gallery.rs` loads the five entry modules under `gallery/`. `gallery.rs` and `golden.rs` also load `chat/support.rs` and `panes/support.rs`, the support modules that build the chat and pane states their entries read. The targets that declare `mod common` are `answer_flow.rs`, `chat.rs`, `cli_client.rs`, `end_to_end.rs`, `gallery.rs`, `golden.rs` and `panes.rs`. `end_to_end.rs` also loads `panes/support.rs` through a `#[path]` line, for the fixed clock `support::now` and the expected frames `support::expected_frame` reads. `architecture.rs`, `pty_smoke.rs` and `render_keys.rs` stand alone.

The `answer_flow`, `chat`, `cli_client`, `end_to_end` and `pty_smoke` targets run the fake bots CLI at `fixtures/bots` instead of the real one. The `panes`, `render_keys`, `golden` and `gallery` targets draw from states the tests build, and `architecture` reads the crate's own sources, so none of them starts a CLI at all. `common::fixture::fixture` builds a temp folder per test, points the program at the fake CLI and passes that folder as `--repo`, so a test reads canned payloads and never a live state root. The frames a test compares against come from the crate's `design/` documents through `common::frames::load_frame`, and `golden` compares against the recorded blocks under `golden/` instead.

---

## 2. DIRECTORY TREE

```text
tests/
├── answer_flow.rs      # Target: the answer flow, proven from the fake CLI's argv log
├── architecture.rs     # Target: the module layout, read from the crate's own sources
├── chat.rs             # Target: the chat tab's frames and the flows behind them
├── cli_client.rs       # Target: the argv `read` and `answer` build, and a failed read's stderr
├── end_to_end.rs       # Target: the scripted loop, from the fake CLI to a drawn frame
├── gallery.rs          # Target: every component in every state, drawn from a fixture
├── golden.rs           # Target: every drawn cell, style run and cursor against a recorded block
├── panes.rs            # Target: the pane bodies, their states and the frames they match
├── pty_smoke.rs        # Target: the built binary answering one item on a real pseudo-terminal
├── render_keys.rs      # Target: every bound key drawn, and the shell bands at both sizes
├── answer_flow/        # The modules `answer_flow.rs` loads: lock, no_write, prompt_list, quit, refusal, support, typing, writes
├── chat/               # The modules `chat.rs` loads: flow, snapshot, support
├── common/             # `common/fixture.rs` builds a fake CLI, `common/frames.rs` loads a design frame and writes one back
├── fixtures/           # The fake bots CLI and the payloads it prints
├── gallery/            # The five entry modules `gallery.rs` loads: chat, frame, lists, panels, states
├── golden/             # The recorded blocks `golden.rs` compares: lists.txt, chat.txt, panels.txt
└── panes/              # The modules `panes.rs` loads: activity, budget, chat, clip, filter, first_run, inbox, markers, reorder, routines, sanitize, snapshot, states, support, wide, and `end_to_end.rs`, `gallery.rs` and `golden.rs` load its support module
```

---

## 3. TEST TARGETS

| Target | What it proves | Command |
|---|---|---|
| `answer_flow` | The answer flow, proven from the fake CLI's argv log, so no test needs a terminal. The modules cover the in-flight lock, the paths that must write nothing, the prompt's numbered list and its wrap, the quit path, refusals and expired items, the typed line's caret and the argv each answer writes. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test answer_flow` |
| `architecture` | The crate's own module layout. Every file under `src/` is cut at its first test-only module and stripped of comments, then two scanners run. The import scanner checks every `crate::` name against a table of the crate modules each folder may name, and the look scanner fails on a colour, a weight, a border, a glyph or a non-ASCII byte in a file under `components/` or `screens/`. Two more tests drive the same scanners on built source, so a scanner cannot go quiet. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test architecture` |
| `chat` | The chat tab's frames against the approved chat mockups, and the flows behind them: the send's exit routing, the footer lines each chat mode draws, the chat worker beside the reads and the quit with a send out. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test chat` |
| `cli_client` | The argv `read` and `answer` build for each surface, and that a non-zero exit carries its stderr line while the next read still lands. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test cli_client` |
| `end_to_end` | The scripted loop, from the fake CLI to a drawn frame, compared cell for cell with the design at 80x24 and 120x40. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test end_to_end` |
| `gallery` | Every component of the library in every state, drawn from a fixture and a fixed clock. `STATES` holds the 29 component files and their 122 states, `every_component_has_every_state` holds the table and the folder together, `every_state_draws` fails a blank state and a draw that leaves its area, `every_key_reaches_a_cell` proves every ink, role, glyph, stand-in and column width of the sheet moves a cell, and `gallery_shows_every_component` prints the library as ANSI and writes the same frames under the target tmpdir. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery` |
| `golden` | Every drawn cell, every run of styled cells and the cursor of a fixed list of frames, recorded in `golden/lists.txt`, `golden/chat.txt` and `golden/panels.txt` and compared cell for cell. The three tests are `golden_lists`, `golden_chat` and `golden_panels`, and `state_table_is_complete` holds each entry list and its recorded blocks together so a state cannot drop out unseen. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test golden` |
| `panes` | The pane bodies, their states and the frames they must match, plus the row budget, the display-width cut, the control characters that must never reach the buffer, the `filter <text>` command and the first-run check page. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test panes` |
| `pty_smoke` | The built binary on a real pseudo-terminal: it answers one inbox item and exits cleanly on `Ctrl+D`, keeps the terminal title, reads `Ctrl+J` as its own key and suspends to a job control shell on `Ctrl+Z`, its launcher parent included, while an orphaned screen keeps running, and a closed terminal with no signal quits with `129`. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --release --test pty_smoke` |
| `render_keys` | Every bound key drawn in the context it binds, and the shell bands at both sizes, the header's failed, stale and listener flags included, with the body rows left to the panes. | `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test render_keys` |

`pty_smoke` opens a pseudo-terminal with `posix_openpt`, sets it to 80x24 with `TIOCSWINSZ` and starts `CARGO_BIN_EXE_bots-ui` with the slave as its controlling terminal, or without that session for the hang-up case whose closed terminal sends no signal. It writes a shim at `<tree>/.skilled/bin/bots.cjs` that hands every call to the fake CLI, presses `]`, `Enter` and `y`, then checks the log holds one `answer --scope once` line before pressing `Ctrl+D` and checking exit code 0.

---

## 4. SHARED PIECES

`common/mod.rs` declares the `fixture` and `frames` modules under `#![allow(dead_code)]`, because each test binary uses only some of the helpers.

`chat/support.rs` and `panes/support.rs` build the states their own targets draw, and `gallery.rs` and `golden.rs` load both through `#[path]` lines. Each is written as a support module of its target and reaches `common` through `super`, so a target that loads one must also declare `mod common`, and the two new targets do.

| File | Responsibility |
|---|---|
| `common/fixture.rs` | `FIXTURE` names the fake CLI. `fixture(name, scenario)` makes a temp folder named after the process and the test, then returns a `Fixture` whose `program` runs `bash` with the fake CLI first, the log path and the scenario. `Fixture::logged()` returns the calls the fake CLI appended, and an empty list before the first call. |
| `common/frames.rs` | `load_frame(heading, size)` reads `../design/mockups.md` and `load_frame_in(doc, heading, size)` reads a named document. Both find the `### <heading>` section, then the `**<size>**` line, then the `text` fence and pad every line to the declared width so a drawn line compares without trimming. `write_rows(doc, heading, size, drawn, rows)` writes the named rows a test just drew back into the document, and it returns at once unless `BOTS_FRAMES_WRITE` reads `1`. A row outside the frame or outside what the caller drew stops the run rather than writing a wrong line, and the write goes through a temporary file and a rename under one lock, so two test threads never interleave inside a document. |

`fixtures/bots` is a bash script that stands in for the bots CLI. It appends each call to `--fixture-log` before it can fail or stall, prints the payload from `fixtures/payloads/` for `status`, `activity`, `inbox`, `routines` and `chat --list`, answers `answer` with `bots: answered` and answers each of the five operator verbs with `bots: <verb> done`. A `--fixture-scenario` name picks the behaviour: `ok`, `slow`, `run-slow`, `hold-answer`, `slow-hold-answer`, `fail-VERB`, `refuse-REASON`, `verb-refuse-REASON`, `empty`, `warn` and the `chat-*` names. A chat send appends to `chat-appended.jsonl` beside the log, and the transcript reads it back, so a test sees what it sent on the next call.

`fixtures/payloads/` holds the JSON the fake CLI prints. `panes/support.rs` builds each payload into the test binary with `include_str!`, and `chat/support.rs` reads each one at run time through `payload_path(name)` and `std::fs::read_to_string`. Both open a payload by its file name.

No test reads a live state root. `common::fixture::fixture` builds a temp folder per test and passes it as `--repo`, and the fake CLI prints canned payloads instead of reading an index. The only `.local/state` string in the folder is the `indexPath` field inside `fixtures/payloads/status.json`, which is data the screen draws, not a path a test opens.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test answer_flow
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --release --test pty_smoke
```

The first runs the unit tests and every target. The second is the per-target form, and it works for any target name in the table. The third builds the release binary and runs `pty_smoke`, which starts `bots-ui` in a pseudo-terminal, presses the keys that approve one inbox item and checks the fake CLI logged one `answer` line.

The `golden` files rewrite only when a run asks them to:

```bash
BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test golden
```

That run records the three files under `golden/` from what the entries draw, and a plain run then compares against them. A golden failure names the file, the line and the block it sits under, and ends with the hint to rewrite only when a drawn change is intended. The frame comparisons write the same way through `BOTS_FRAMES_WRITE=1`, which `panes`, `chat`, `answer_flow` and `end_to_end` pass to `common::frames::write_rows`, and [`../design/write-frames.sh`](../design/write-frames.sh) runs that pass, copies both design documents to the files CI diffs and then runs its targets again plainly.

The `gallery` target prints as well as checks. Run it with `-- --nocapture` to see all 29 components in the terminal:

```bash
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery -- --nocapture
```

The same run writes each component's frames as `.ans` and `.txt` under `CARGO_TARGET_TMPDIR/gallery`, so two runs can be compared.

Expected result: every target prints a `test result: ok` line and cargo exits 0.

One `panes` test is ignored by default. `two_thousand_rows_draw_under_16ms` in `panes/budget.rs` carries `#[ignore = "a timing check the operator runs locally, so a loaded runner cannot fail the gate"]`. Run it on its own:

```bash
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test panes -- --ignored two_thousand_rows_draw_under_16ms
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
