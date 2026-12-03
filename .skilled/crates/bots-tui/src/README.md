---
title: "bots-tui src: the modules of the bots-ui binary"
description: "The modules of the bots-ui binary: the argument parser, the loop, the screen state, the key table, the payload shapes, the child process calls and the frame drawing."
trigger_phrases:
  - "bots-ui source modules"
  - "bots-tui src architecture"
version: 1.0.0.0
---

# bots-tui src: the modules of the bots-ui binary

---

## 1. OVERVIEW

`src/` holds every module of the `bots-ui` binary. `lib.rs` parses argv and opens the terminal, `app.rs` runs the loop that draws a frame and reduces the next message and `state.rs` owns the screen state and the reducer that turns a message into an effect. The folder reads the bots CLI's JSON verbs and writes one answer, so it opens no state file of its own.

The modules split along one axis: what a module is allowed to touch. `cli.rs` is the only module that starts a child process, `terminal.rs` is the only one that changes a terminal mode, `keys.rs` is the only one that defines a key row and `view/` is the only one that renders a widget. Every other module passes data between those edges.

---

## 2. ARCHITECTURE

```text
                     main.rs
                        |  argv
                        v
                     lib.rs  parse_args, run
                        |  Args, Options
                        v
   event.rs  ------->  app.rs  app::run  ------->  view/  draw
   TerminalEvents       |                             |
   Msg                  |  Msg                        v
                        v                        theme.rs  Theme
                     state.rs  update
                        |  Effect
                        v
                     data.rs  Worker, ChatWorker
                        |  Job
                        v
                     cli.rs  read, read_refresh, answer, chat_send
                        |  stdout
                        v
                     model.rs  payload types
```

The diagram follows the control path, not the imports. `state.rs` returns an `Effect`, and `app.rs` hands a fetch, a merged refresh, an answer or a chat send to the workers in `data.rs`, which run the bots CLI through `cli.rs`. `app.rs` also calls `view::draw` once per frame, and `state.rs` calls `keys::resolve` for every key press. `event.rs` sends its messages to `app.rs` and reads the pending signal through `terminal::take_signal`. On the import side `state.rs` is the shared base: `data.rs`, `cli.rs`, `model.rs` and `view/` import its types, and `state.rs` imports `keys.rs`, `model.rs`, `theme.rs` and `view/`. The reducer needs the prompt's list layout from `view/overlay.rs` (`ListLayout` and `layout`) to tell whether a picked row is in full view and to page the list, so `state.rs` and `view/` import each other.

---

## 3. DIRECTORY TREE

```text
src/
├── app.rs          # the loop that draws a frame and reads the next message
├── cli.rs          # runs the bots verbs as child processes
├── data.rs         # the read worker, the chat worker and the thread guard
├── event.rs        # crossterm events, the clock and the signal message
├── keys.rs         # the key table, its contexts and the footer labels
├── lib.rs          # the argument parser, the version line and the run entry
├── main.rs         # passes argv in and the exit code out
├── model.rs        # the payload shapes and the chat transcript
├── state.rs        # the screen state, the message set and the reducer
├── terminal.rs     # the terminal guard and the signal handler
├── theme.rs        # the two palettes and the glyph table
└── view/           # the frame drawing modules
```

---

## 4. KEY FILES

| File | Role | Key types and functions |
|---|---|---|
| `main.rs` | Passes argv in and the exit code out. | `main` |
| `lib.rs` | The argument parser, the version line and the run entry. | `CONTRACT`, `Args`, `Options`, `version_line`, `parse_args`, `run`, `main_with` |
| `app.rs` | The loop that draws a frame and reads the next message. | `App`, `App::new`, `App::sender`, `App::handle`, `App::settle`, `App::draw`, `run` |
| `state.rs` | The screen state, the message set and the reducer. | `State`, `Msg`, `Effect`, `Effect::FetchRefresh`, `Payload`, `Remote`, `PaneView`, `Tab`, `Surface`, `PaneState`, `Overlay`, `OverlayView`, `Palette`, `ChatView`, `ChatMode`, `FailKind`, `Scope`, `ListRow`, `update`, `on_key`, `apply`, `refresh`, `merge_refresh`, `on_fetched`, `on_answered`, `context_stack`, `cond`, `list_rows`, `row_label`, `wrap` |
| `keys.rs` | The key table, its contexts and the label each row draws. | `Context`, `Key`, `KeyMatch`, `When`, `FooterLine`, `Row`, `Action`, `Action::PickRow`, `Cond`, `SHELL_ROWS`, `LIST_ROWS`, `OVERLAY_ROWS`, `CHAT_ROWS`, `rows`, `resolve`, `row_holds`, `palette_filtered`, `palette_action` |
| `theme.rs` | The System and Mono palettes and the glyph table. | `Theme`, `Colors`, `SYSTEM`, `MONO`, `Glyph`, `GLYPHS`, `marker`, `state_color`, `printable` |
| `model.rs` | The payload shapes, the chat transcript and the conversation list. | `StatusPayload`, `StatusRow`, `ListenerRow`, `ActivityPayload`, `ActivityGroup`, `ActivityRow`, `InboxPayload`, `InboxItem`, `Grant`, `RoutinesPayload`, `Routine`, `Start`, `Transcript`, `ConversationList`, `ConversationSummary`, `Message`, `Role`, `RunState`, `ItemState`, `parse_utc` |
| `cli.rs` | Runs the bots verbs as child processes, the one refresh call `read_refresh`, the chat calls and the verb writes included. | `Program`, `Program::verb_argv`, `Program::chat_transcript_in_argv`, `Program::chat_list_argv`, `Program::chat_send_in_argv`, `verb`, `read`, `read_refresh`, `chat_transcript`, `chat_transcript_in`, `chat_list`, `answer`, `send_verb`, `send_verb_unbounded`, `answer_detached`, `send_verb_detached`, `chat_send`, `chat_send_in`, `parse_payload`, `parse_transcript`, `parse_transcript_as`, `parse_conversations`, `first_line`, `refusal_name` |
| `data.rs` | The worker thread that runs every read, the merged refresh and the two writes, and the chat worker that runs each send. | `Job`, `Job::FetchRefresh`, `Worker`, `ChatJob`, `ChatWorker`, `ThreadGuard` |
| `event.rs` | The terminal events and the clock. | `EventSource`, `Clock`, `SystemClock`, `TerminalEvents`, `ScriptedEvents`, `map_key`, `map_event`, `signal_message` |
| `terminal.rs` | The terminal guard, the signal handling and the suspend. | `Mode`, `Modes`, `CrosstermModes`, `Guard`, `suspend`, `install_signal_handler`, `take_signal` |

`view/` holds the frame drawing modules: `mod.rs` splits the frame into bands and draws the shell, the command menu and the help panel, `banner.rs` counts the items waiting on an answer, `header.rs` draws the title and its age, `tabs.rs` draws the tab bar, `panes.rs` draws the four pane bodies, `footer.rs` draws the key line and the status row and `overlay.rs` draws the decision and choice panel.

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Child processes | Only `cli.rs` builds a `Command` and spawns a child. `data.rs` asks it for a call and never starts one itself. |
| Terminal modes | Only `terminal.rs` turns raw mode, the alternate screen, bracketed paste and the hidden cursor on and off, and only it installs the signal handler. |
| Terminal events | Only `event.rs` polls and reads crossterm events and reads the terminal size. |
| Key table | Only `keys.rs` defines a `Row`. `state.rs` resolves a press through `keys::resolve`, and `view/footer.rs` and `view/banner.rs` read the same table for their labels. |
| Payload shapes | Only `model.rs` derives `Deserialize` for a payload struct. `state.rs` derives it on the `ItemId` and `BotId` newtypes those payloads carry. |
| Drawing | Only `view/` renders a widget. `app.rs` owns the `Terminal` and calls `view::draw` once per frame. |
| Threads | `app.rs` starts the input thread. `data.rs` starts the read worker and the chat worker. `cli.rs` starts a stderr reader thread per write child, so the call returns while the child still runs and the child's first stderr line is kept. |

The loop thread never starts a process and never blocks on one. A read, a write and a chat send each leave through a worker, and a reply comes back as a `Msg` on the same channel the input thread uses. A poll that owes the inbox and a surface beside it leaves as one `Job::FetchRefresh`, so one child answers them all, while the chat read keeps its own child beside it. The reducer waits 5 seconds before the next poll while something changes and 10 once a poll found nothing new.

---

## 6. VALIDATION

Run from the repository root.

```bash
cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml
cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --lib
```

The last command runs the unit tests inside `src/`. Expected result: the run prints a `test result: ok` line and cargo exits 0.

---

## 7. RELATED

- [`../README.md`](../README.md) the crate: build, run, keys and exit codes
- [`view/README.md`](view/README.md) the frame drawing modules
- [`../tests/README.md`](../tests/README.md) the integration tests
