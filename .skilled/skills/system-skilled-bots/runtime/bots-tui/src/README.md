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

`src/` holds every module of the `bots-ui` binary. `lib.rs` parses argv and opens the terminal, `app.rs` runs the loop that draws a frame and reduces the next message, `state/` owns the screen state and `update/` the reducer that turns a message into an effect. The folder reads the bots CLI's JSON verbs and writes one answer, so it opens no state file of its own.

The modules split along one axis: what a module is allowed to touch. `cli/` is the only module that runs the bots CLI, `terminal.rs` is the only one that changes a terminal mode, `keys/` is the only one that defines a key row and only `components/` and `screens/` draw a cell. Every other module passes data between those edges.

Five folders hold the screen's own layers. `text/` holds the pure string functions, `style/` decides every colour, glyph and size, `layout/` measures the rectangles and rows, `components/` builds one visual part per file and `screens/` puts the parts where they stand. Four more hold the pieces under them: `state/` the screen state, `update/` the reducer, `keys/` the key table and `cli/` the child process calls.

---

## 2. ARCHITECTURE

```text
                     main.rs
                        |  argv
                        v
                     lib.rs  parse_args, run
                        |  Args, Options
                        v
   event.rs  ------->  app.rs  app::run  ------->  screens/  draw
   TerminalEvents       |                             |
   Msg                  |  Msg                        v
                        v                        style/  Theme, Look
                     state/  update/
                        |  Effect
                        v
                     data.rs  Worker, ChatWorker
                        |  Job
                        v
                     cli/    read, read_refresh, answer, chat_send
                        |  stdout
                        v
                     model.rs  payload types
```

The diagram follows the control path, not the imports. `update/` returns an `Effect`, and `app.rs` hands a fetch, a merged refresh, an answer or a chat send to the workers in `data.rs`, which run the bots CLI through `cli/`. `app.rs` also calls `screens::draw` once per frame, and `update/` calls `keys::resolve` for every key press. `event.rs` sends its messages to `app.rs` and reads the pending signal through `terminal::take_signal`. On the import side `state/` is the shared base: `data.rs`, `cli/`, `layout/`, `update/`, `components/` and `screens/` import its types, and `state/` imports `ids.rs`, `keys/`, `model.rs`, `text/`, `style/` and `clipboard.rs`. `model.rs` takes its ids from `ids.rs` instead, `layout/` takes `state/` and `text/`, and no cycle joins `state/` and `layout/`, so the reducer reads the prompt's list layout from `layout::overlay` and wraps through `text::wrap`.

---

## 3. DIRECTORY TREE

```text
src/
├── app.rs          # the loop that draws a frame and reads the next message
├── cli/            # runs the bots verbs and the helper tools as child processes
├── clipboard.rs    # where a copy goes: the clipboard tool, the tmux buffer or OSC 52
├── data.rs         # the read worker, the chat worker and the thread guard
├── event.rs        # the key loop's events, the clock and the signal message
├── external_editor.rs # the operator's editor for a long draft, run on a temp file
├── input/          # the pseudo-terminal interposer in front of crossterm's own reader
├── ids.rs          # the names every module shares: the ids, the clock, the tabs and the surfaces
├── keys/           # the key table, its contexts and the footer labels
├── lib.rs          # the argument parser, the version line and the run entry
├── main.rs         # passes argv in and the exit code out
├── model.rs        # the payload shapes and the chat transcript
├── notify_osc.rs   # the desktop notification, posted as an OSC 9 escape
├── paste_burst.rs  # tells a pasted burst of keys from typing
├── selection.rs    # the in-app text selection and the text it holds
├── state/          # the screen state, its messages and the questions the screen asks of it
├── update/         # the reducer: how a message becomes an effect
├── terminal.rs     # the terminal guard and the signal handler
├── text/           # the pure string functions
├── style/          # the style sheet, its resolver, the theme and the sizes
├── layout/         # the bands, the rectangles and the measured rows
├── components/     # the visual parts of the screen, one part per file
└── screens/        # what stands where and the order the frame draws in
```

---

## 4. KEY FILES

| File | Role | Key types and functions |
|---|---|---|
| `main.rs` | Passes argv in and the exit code out. | `main` |
| `lib.rs` | The argument parser, the version line, the environment reads and the run entry. | `CONTRACT`, `Args`, `Options`, `env_mono`, `env_tier`, `version_line`, `parse_args`, `local_offset`, `run`, `main_with`, `main_with_env` |
| `app.rs` | The loop that draws a frame and reads the next message. | `App`, `App::new`, `App::sender`, `App::handle`, `App::settle`, `App::draw`, `title_text`, `run` |
| `ids.rs` | The names every module shares: the ids, the epoch clock, the tabs and the surfaces. | `EpochMs`, `ItemId`, `BotId`, `Tab`, `Surface` |
| `state/` | The screen state, its messages, its view types and the questions the screen asks of it, a bot's alias and a conversation's title among them. | `State`, `Msg`, `Effect`, `Effect::FetchRefresh`, `Effect::RenameConversation`, `Payload`, `Remote`, `PaneView`, `PaneState`, `Overlay`, `OverlayView`, `Palette`, `ChatView`, `ChatMode`, `RenamePrompt`, `FailKind`, `Scope`, `ListRow`, `context_stack`, `cond`, `list_rows`, `row_label`, `bot_name`, `bot_name_with_id`, `conversation_title`, `shown_title` |
| `update/` | How the state changes: the reducer's entry points, one file per area, and the merged refresh it plans as one `Effect::FetchRefresh`. | `update`, `on_key`, `apply`, `refresh`, `merge_refresh`, `on_fetched`, `on_answered` |
| `keys/` | The key table, its contexts and the label each row draws. | `Context`, `Key`, `KeyMatch`, `When`, `FooterLine`, `Row`, `Action`, `Action::PickRow`, `Cond`, `SHELL_ROWS`, `LIST_ROWS`, `OVERLAY_ROWS`, `CHAT_ROWS`, `THEME_ROWS`, `rows`, `resolve`, `row_holds`, `palette_filtered`, `palette_action` |
| `model.rs` | The payload shapes, the chat transcript and the conversation list. | `StatusPayload`, `StatusRow`, `StatusLastRun`, `ListenerRow`, `ActivityPayload`, `ActivityGroup`, `ActivityRow`, `InboxPayload`, `InboxItem`, `Grant`, `RoutinesPayload`, `Routine`, `LastRun`, `LastFire`, `Missed`, `Start`, `Transcript`, `ConversationList`, `ConversationSummary`, `Message`, `Role`, `RunState`, `ItemState`, `until_label`, `parse_utc` |
| `cli/` | Runs the bots verbs as child processes, the one refresh call `read_refresh`, the chat calls and the verb writes included. | `Program`, `Program::production`, `Program::read_argv`, `Program::answer_argv`, `Program::verb_argv`, `Program::chat_transcript_argv`, `Program::chat_transcript_in_argv`, `Program::chat_list_argv`, `Program::chat_rename_argv`, `Program::chat_send_argv`, `Program::chat_send_in_argv`, `verb`, `read`, `read_refresh`, `chat_transcript`, `chat_transcript_in`, `chat_list`, `answer`, `rename`, `send_verb`, `send_verb_unbounded`, `answer_detached`, `send_verb_detached`, `chat_send`, `chat_send_in`, `parse_payload`, `parse_transcript`, `parse_transcript_as`, `parse_conversations`, `first_line`, `refusal_name`, `run_helper` |
| `clipboard.rs` | Where a copy goes, chosen from the environment: `pbcopy` on macOS, `wl-copy`, `xclip` or `xsel` on Linux, the tmux paste buffer inside tmux, and OSC 52 over SSH, plus the toast each copy leaves. | `Clipboard`, `Clipboard::plan`, `Clipboard::from_env`, `Clipboard::run_tools`, `Tool`, `Copied`, `osc52`, `toast_text` |
| `selection.rs` | The in-app text selection: the cells a drag, a double-click or a triple-click covers in the body, and the text they hold in the drawn frame. | `Selection`, `Selection::covers`, `Selection::text`, `frame`, `word_at`, `line_at`, `url_at` |
| `data.rs` | The worker thread that runs every read, the merged refresh and the writes, the rename among them, and the chat worker that runs each send. | `Job`, `Job::FetchRefresh`, `Job::Rename`, `Worker`, `ChatJob`, `ChatWorker`, `ThreadGuard` |
| `input/` | The pseudo-terminal interposer: the real terminal on a saved descriptor, a slave on descriptor 0 for crossterm's own reader, and a copy thread whose filter takes the mode-2031 colour-scheme reports out and passes every other byte unchanged. It pauses around the editor and a stop and restores descriptor 0 on every way out. | `install`, `start`, `pause`, `uninstall`, `terminal_stdin`, `Filter` |
| `event.rs` | The terminal events and the clock. | `EventSource`, `Clock`, `SystemClock`, `TerminalEvents`, `ScriptedEvents`, `map_key`, `map_event`, `signal_message` |
| `external_editor.rs` | Opens the operator's `$VISUAL` or `$EDITOR` on a temp file seeded with the draft and reads the edited text back, then sweeps stale draft files. | `EditorError`, `resolve_editor_command`, `run_editor`, `sweep_stale_drafts` |
| `notify_osc.rs` | The desktop notification, posted as an OSC 9 escape on a terminal that supports one and wrapped for tmux. | `NotificationCapabilities`, `OscBackend` |
| `paste_burst.rs` | Tells a burst of pasted keys from typing on a terminal without bracketed paste, so a pasted newline does not send. | `PasteBurst`, `CharDecision`, `RetroGrab`, `FlushResult`, `retro_start_index` |
| `terminal.rs` | The terminal guard, the signal handling and the suspend. | `Mode`, `Modes`, `CrosstermModes`, `Guard`, `suspend`, `install_signal_handler`, `take_signal`, `input_is_terminal`, `hung_up` |
| `text/` | The pure string functions: the sanitizers, the title cleaner, the cut, the pad, the count and the age forms. | `printable`, `strip_hidden`, `title_line`, `clip`, `pad`, `count`, `tail`, `head_within`, `tail_within`, `age::span`, `age::age_label`, `age::stale_label`, `age::instant`, `age::age`, `age::clock`, `age::short_date`, `age::when` |
| `style/` | The style sheet, its types and resolver, the theme, the sizes and the ASCII table. | `SHEET`, `Sheet`, `Inks`, `Roles`, `Glyphs`, `Spacing`, `Borders`, `Colour`, `Ink`, `Role`, `Glyph`, `Look`, `Tier`, `BorderKind`, `idx`, `hex`, `tiers`, `role`, `on_top`, `glyph`, `Theme`, `Colors`, `MIN_COLS`, `MIN_ROWS`, `CHROME_ROWS`, `BODY_MARGIN`, `SIDEBAR_FROM`, `SIDEBAR_WIDTH`, `DETAIL_FROM`, `WIDE`, `DETAIL_WIDTH`, `DOCK_ROWS`, `PROMPT_MAX_ROWS`, `ascii_symbol` |
| `layout/` | The three bands and the body split, a pane's geometry by kind, the blank rows between groups and the dock and windows every panel takes. | `Bands`, `BodySplit`, `bands`, `split_body`, `body_rect`, `PaneKind`, `Geometry`, `geometry`, `rhythm`, `Ink`, `Run`, `ContentLine`, `Content`, `ListLayout`, `rule_rows`, `dock`, `split`, `content`, `ask_shown`, `status_text`, `grant_confirm_text`, `answer_value`, `view_size`, `layout`, `Menu`, `HelpRow`, `Help`, `menu`, `help`, `pane`, `help_rows`, `palette_window`, `window_start`, `confirm_text`, `confirm_view`, `palette_confirm_shown` |
| `components/` | The 36 visual parts of the screen, one part per file. | `clip_spans` and one draw or line builder per part, such as `header::draw_top_bar`, `sidebar::sidebar_lines`, `tab_bar::row` and `overlay_panel::draw` |
| `screens/` | The band split, the draw order, the ASCII pass, the covered-column mark and the four pane screens. | `draw`, `draw_shell`, `ascii_pass`, `skip_covered_columns`, `body::draw`, `activity::activity_pane`, `inbox::inbox_pane`, `routines::routines_pane`, `chat::chat_pane` |

`style/` holds the sheet the frame draws with. `sheet.rs` holds one line per ink, role, glyph, border and column width, `look.rs` holds the types behind those lines and the resolver, `mod.rs` holds the theme, `metrics.rs` holds the sizes the key logic reads beside the frame and `ascii.rs` maps a drawn symbol to its ASCII stand-in. [`style/README.md`](style/README.md) is the guide to changing a look.

`components/` holds the parts, from the top bar to the docked panels. `screens/` holds the frame: `mod.rs` splits the bands, draws the bots sidebar and fixes the draw order, `body.rs` picks the active tab's pane and the four pane files build the Activity, Inbox, Routines and Chat bodies.

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Child processes | `cli/` builds the `Command` for every bots verb and helper tool. Two other spawns stand apart: `external_editor.rs` runs the operator's own editor on a draft, and `data.rs` runs `git ls-files` for the `@` file list, with a time limit. |
| Terminal modes | Only `terminal.rs` turns raw mode, the alternate screen, bracketed paste and the hidden cursor on and off, and only it installs the signal handler. |
| Terminal events | Only `input/` reads the terminal's input bytes and the size after a resize, and only `event.rs` runs the key loop over what it reads. |
| Key table | Only `keys/` defines a `Row`. `update/` resolves a press through `keys::resolve`, `state/palette.rs` asks the same call which action a menu entry runs, and `components/footer_keys.rs` reads the table for its labels. |
| Payload shapes | Only `model.rs` derives `Deserialize` for a payload struct. `ids.rs` derives it on the `ItemId` and `BotId` newtypes those payloads carry. |
| Drawing | Only `screens/` decides what draws and in what order. `app.rs` owns the `Terminal` and calls `screens::draw` once per frame, and a component draws only into the area a screen hands it. |
| Style | Only `style/` names a colour, a weight, a border or a glyph. A file that draws takes a `Look`, which resolves a role and a glyph from the sheet, so no colour or glyph is spelled at the drawing site. |
| Measurement | Only `layout/` measures. A component asks for a rectangle or a line list and draws into it. |
| Import direction | `components/` never names `screens/`, and a screen names the parts it draws. `text/` names `ids` and `model` only, and `layout/` takes only `style::metrics` from `style/`. `tests/architecture.rs` holds these rows in its import table and fails on a new edge. |
| Threads | `app.rs` starts the input thread. `data.rs` starts the read worker and the chat worker. `cli/` starts a stderr reader thread per write child, so the call returns while the child still runs and the child's first stderr line is kept. |

The loop thread never starts a process and never blocks on one. A read, a write and a chat send each leave through a worker, and a reply comes back as a `Msg` on the same channel the input thread uses. A poll that owes the inbox and a surface beside it leaves as one `Job::FetchRefresh`, so one child answers them all, while the chat read keeps its own child beside it. The reducer waits 5 seconds before the next poll while something changes and 10 once a poll found nothing new.

`tests/architecture.rs` holds both rules. It reads every file under `src/`, cuts each one at its first test-only module and drops the comments, then scans the code. The import scanner compares every `crate::` name against a table of the crate modules each folder may name, and the look scanner fails on a colour, a weight, a border, a glyph or a non-ASCII byte in a file under `components/` or `screens/`. Both debt lists are empty today, so a new edge or a drawn literal fails the target.

---

## 6. VALIDATION

Run from the repository root.

```bash
cargo fmt --check --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
```

The last command runs the unit tests inside `src/`. Expected result: the run prints a `test result: ok` line and cargo exits 0.

---

## 7. RELATED

- [`../README.md`](../README.md) the crate: build, run, keys and exit codes
- [`style/README.md`](style/README.md) the style sheet and the steps to change a look
- [`text/README.md`](text/README.md) the pure string functions
- [`layout/README.md`](layout/README.md) the bands, rectangles and measured rows
- [`components/README.md`](components/README.md) the visual parts of the screen
- [`screens/README.md`](screens/README.md) what stands where and the draw order
- [`../tests/README.md`](../tests/README.md) the integration tests
