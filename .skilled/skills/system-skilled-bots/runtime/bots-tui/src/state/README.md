---
title: "bots-tui src/state: the screen state and the questions the screen asks of it"
description: "The screen state and the read-only questions the reducer and the frame ask of it: the remote payloads, the pane views, the chat view, the panels, the filters, the status line and the selection."
trigger_phrases:
  - "bots-tui screen state"
  - "remote payload and pane view"
  - "state questions for the reducer and the frame"
version: 1.0.1.0
---

# bots-tui src/state: the screen state and the questions the screen asks of it

---

## 1. OVERVIEW

`state/` owns the screen state and every question the rest of the binary asks of it. `mod.rs` holds `State` with the fields the loop hands in and the view draws: the tick clock and the reader's zone, the terminal size, the active tab, one remote payload per surface, one pane view per list, the chat view, the open overlay, the palette, the help panel, the filters, the status line and the selection. The other files group the types and the read-only questions by area, so a caller reaches `state::chat_bots` or `state::list_rows` without knowing which file holds it.

Nothing in the folder draws a cell, starts a child process or changes a terminal mode. A function here takes the state or a payload and returns a value, a key or a line list. `update/` changes the state, `layout/` measures with it and `components/` and `screens/` draw it. The one exception is `history_preview`, which writes the match a reverse search shows into the draft and is crate-visible only.

The folder holds no look. It names the chosen theme but no colour, weight, border or glyph, and the sizes it compares with come from `style::metrics`. The crate modules this folder may name are `ids`, `model`, `keys`, `text`, `style` and `clipboard`, as the import table in `tests/architecture.rs` has it. `style` is read for `look::ThemeName` and for `metrics`. `clipboard` is read for the `Copied` message. The same table allows this folder only `ratatui::layout`, for the `Rect` a selection keeps, and the folder measures text with `unicode_width`. `chat.rs` reads a refusal with `serde_json`.

---

## 2. DIRECTORY TREE

```text
state/
├── mod.rs      # the state, the remote payload and the pane view
├── attention.rs # the waiting items, the attention order of the bots and the unseen runs
├── chat.rs     # the chat view, picker rows, searches, held asks and notices
├── context.rs  # the key context stack, the conditions a row reads and the exit hint
├── health.rs   # the health page's scroll and the rows it draws from the status read
├── help.rs     # the help panel's groups, title and rows
├── identity.rs # a bot's alias, a conversation's title and the rename prompt
├── messages.rs # the messages, the effects and the replies
├── overlay.rs  # the answer panel's data, rows and grant expiry
├── palette.rs  # the command menu, its entries and the theme list
├── rows.rs     # the list filters, activity keys and the filtered view
├── status.rs   # the status line, outcome marks, toasts and counts
└── README.md
```

---

## 3. KEY FILES

| File | Key items |
|---|---|
| `mod.rs` | `PaneState`, `Remote`, `Size`, `PaneView`, `DrillOrigin`, `RowFilters`, `State`, `Focus`, `Selection`, `RowCount`, `utc`, `start_state`, `PaneView::default`, `Remote::pane_state`, `State::identity_pending`, `State::too_small`, `State::body_rows`, `State::page_rows`, `State::detail_column`, `State::wide`, `State::sidebar` |
| `attention.rs` | `waiting_items`, `next_needs_you`, `bot_working`, `working_row`, `quiet_for`, `QUIET_MS`, `run_failed`, `unseen`, `unseen_count`, `shown_bot`, `baseline_seen`, `note_seen`, `bots_by_attention`, `step_bot`, `step_order`, `failed_runs`, `failed_draft` |
| `chat.rs` | `ChatSending`, `ChatQueued`, `FileList`, `ChatView`, `ChatMode`, `PickerRow`, `HistorySearch`, `TranscriptSearch`, `HELD_REASONS`, `FILE_LIST_MAX`, `NoticeKey`, `print_text`, `chat_bots`, `picker_rows`, `picker_highlighted_row`, `history_matches`, `chat_queued_line`, `file_list_filter`, `file_list_matches`, `file_list_passes`, `refusal_of`, `refusal_words`, `chat_held`, `chat_held_step_words`, `notice_key_label`, `chat_unanswered`, `ChatView::sending_to_chosen` |
| `context.rs` | `ExitHint`, `EXIT_HINT_MS`, `exit_hint_text`, `context_stack`, `cond`, `chat_fields_open` |
| `health.rs` | `Health`, `HealthRow`, `CALM_LINE`, `health_rows` |
| `help.rs` | `Help`, `help_groups`, `help_title`, `help_lines`, `help_key_rows` |
| `identity.rs` | `RenamePrompt`, `trusted_aliases`, `rebuild_aliases`, `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title`, `shown_title` |
| `messages.rs` | `Msg`, `Read`, `Payload`, `AnswerOk`, `ReadError`, `AnswerError`, `ChatOk`, `ChatError`, `FailKind`, `Effect`, `Scope`, `Verb`, `Verb::word` |
| `overlay.rs` | `GRANT_HOURS`, `Overlay`, `OverlayView`, `Phase`, `grant_expiry`, `ListRow`, `list_rows`, `row_label` |
| `palette.rs` | `Palette`, `ThemeList`, `Command`, `MenuEntry`, `theme_choices`, `Command::name`, `menu_bot`, `palette_listed`, `palette_armed`, `initials_at` |
| `rows.rs` | `ActivityKey`, `tab_filter`, `filtered_view`, `activity_key` |
| `status.rs` | `FINISHED_MS`, `Finished`, `Announced`, `Toast`, `TOAST_MS`, `StatusLine`, `Source`, `Outcome`, `AnsweredRow`, `is_notice`, `read_failure_text`, `open_count`, `bot_count`, `working_count`, `finished_run`, `spinner_moving`, `first_run` |

`mod.rs` declares the eleven modules and re-exports what the rest of the crate names. `status` is a public module, so the reducer names `state::status::Toast`, and the other ten are private and reached through their re-exports. The helpers another folder calls stay `pub(crate)`: `utc`, `history_preview`, `detail_open`, `selected_row`, `palette_keys`, `activity_keys`, `inbox_keys` and `routine_keys`. The helpers only this folder calls are `pub(super)`, among them `stack_of`, `stack_with`, `help_stack`, `cond_with`, `help_labels`, `palette_needle`, `entry_at_word_start` and `entry_inside_word`, and `mod.rs` re-exports `stack_of`, `help_stack` and `cond_with` privately.

### The state, the remote payload and the pane view

`State` separates what came back from what is on screen. A `Remote<T>` holds the payload of the last good read, the tick time it landed, the composed line of the last failure, whether a fetch is out and the generation of the newest fetch. `Remote::pane_state` derives `Loading`, `Error`, `Stale`, `Empty` or `Rows` from those fields, so a pane never stores the state it draws. `RowCount` gives a payload the row count that tells `Empty` from `Rows`, and it is implemented for `Vec<T>`, `StatusPayload` and `Transcript`.

A `PaneView<K>` holds a selected row key, its index and the first visible display line. `Size` holds the terminal's columns and rows, and `Selection` holds the cell a drag began on, the cell it reached and the body it stays inside. `RowFilters` holds one filter per list tab, and `DrillOrigin` holds the tab a drill left and the row selected there, so `Esc` can go back.

`State::default` reads no clock, holds no payload and reads UTC, so a test starts from a known screen. `start_state(checkout)` opens on the Chat tab and sets `start_on_chat`, so the first status read chooses a bot and focuses the composer. The questions on `State` read the size and the payload: `identity_pending` reports a named checkout with no status read yet, `too_small` compares the size with `MIN_COLS` and `MIN_ROWS`, `body_rows` takes `CHROME_ROWS` off the terminal, `page_rows` keeps at least one row, `detail_column` asks for the sidebar or `DETAIL_FROM` columns, `wide` compares with `WIDE` and `sidebar` asks for `SIDEBAR_FROM` columns and a bot row.

### The chat view

`ChatView` keeps the chat pane across tab switches: the chosen bot and conversation, the mode, the draft and its caret, the saved draft, the killed text, the stash, the paste chips, the sent history, the transcript scroll, the send in flight, the queued line, the picker highlight, the listed conversations, whether a listing is out and whether highlighting is off. `ChatMode` is `Main`, `Typing` or `Picking`, and `PickerRow` is a bot's own row or one named conversation under its bot.

The questions read that view. `chat_bots` lists the bots the checkout defines, or every bot row of the status read, sorted and without repeats. `picker_rows` puts each listed bot's named conversations under its row. `history_matches` walks the sent lines newest first, `file_list_filter` reads the text between the `@` and the caret and `file_list_matches` narrows the listing to `FILE_LIST_MAX` rows. `print_text` renders the transcript as plain text when the menu's print command ran, with every control character masked except a tab.

A refusal is read once. `refusal_of` pulls the reason and detail out of the JSON object the runtime prints and `refusal_words` turns them into one sentence with a next step when the reason has one. `chat_held` reports the refusals no typed line can fix and `notice_key_label` names the resend or retry key in the mode the chat is in. `chat_unanswered` reports a human message with no bot reply after it, and the newest human message does not count while its send is out.

### The key questions and the exit hint

`context_stack` returns the contexts the key table resolves against, front first. `stack_of` orders them: the too-small screen alone, then the overlay, the palette, the help panel, the health page, the theme list, the detail page and finally the active tab's contexts. The Inbox tab adds `Inbox` and `List`. Activity and Routines add `Main` and `List`. Chat adds `Main` at rest or `Chat` while typing or picking.

`cond` returns the `Cond` facts a row reads. It covers the tab, the prompt's phase and the chat draft, and it gates the chat facts on no overlay and no palette holding the keys. `detail_open` counts the Chat fields panel as the open detail, `selected_row` reads the active list's selection and `chat_fields_open` asks for the Chat tab's docked fields.

`exit_hint_text` draws the hint at a row width. A queued line is named first because the quit abandons it, then an unsent draft or stash and the short form stands when the long one does not fit the width.

### The panels, the rows and the status line

`Health` keeps the health page's scroll. `health_rows` builds the page from the status read: a heading and its detail rows for each bot whose state word is not `ok` or that carries a detail, in `bots_by_attention` order, the fix command as a row of its own, then a line per listener that is down, or `CALM_LINE` when neither applies. A read that has not landed, a failed first read and an older read behind a failed one each draw a line that says so. Every payload string passes through `printable` there, once.

`Focus` is `Unknown` until the terminal reports focus, then `Focused` or `Unfocused`. `note_seen` marks the shown bot's run seen only while the focus is not `Unfocused`, so a run that lands while the screen is unfocused stays unseen until the focus comes back.

`Overlay` captures the item id, its options and the item as it stood on open, and `Phase` is `Idle`, `Typing`, `Sending`, `Refused` or `Gone`. `OverlayView` keeps the cursor, the first shown line, the grant confirm flag and the killed text. `list_rows` builds the numbered rows a prompt draws: the approve, grant, deny and type rows of a decision, or one choice row per option, deny and type. The grant row appears only on a decision item that carries a grant of another kind, and never while the prompt types. `row_label` names the bot as it is given, `<alias> (<id>)` from the panel, and writes the end of a standing grant in the reader's zone, and `grant_expiry` is `GRANT_HOURS` past the tick time.

`Palette` keeps the filter, the selected entry, the scroll, the confirm the menu waits on and whether a move armed the first row. `palette_listed` builds the entries where the menu opened, ranks word-start matches above matches inside a word and leaves out the keys that open the menu or exit. `palette_armed` reports whether `Enter` runs a row. `theme_choices` offers all four themes, or Mono alone while colour is off. `Help` holds the panel's scroll, `help_groups` builds the groups its opening context and its modes draw, `help_title` names the tab and `help_lines` wraps each key with its description.

`rows.rs` owns the filters and the selection keys. `filtered_view` clones the state with every list payload narrowed to rows whose bot id contains that tab's filter, and `activity_key` builds a run key or a slot key so the selection follows a run as it moves between groups.

`identity.rs` owns the names the screen draws. `trusted_aliases` reads each bot's alias from its status row, else the checkout's alias map, and keeps only an alias of 1 to 32 lowercase letters, digits and dashes that is no listed bot's id and that no other listed bot carries, so other runtime text never draws as a name and a drawn name always leads to its bot. `rebuild_aliases` stores that map on `State::aliases` after every read once the status rows are final, and `bot_alias` is one lookup in it. `bot_name` is the alias or the id, `bot_name_with_id` is `<alias> (<id>)` or the id, `conversation_title` reads a conversation's title from the last list read of its bot through `text::title_line`, and `shown_title` is the title of the conversation the Chat tab shows. `RenamePrompt` is the open rename prompt: the bot, the named conversation or none, and the title typed so far. `chat.rs` offers each bot's alias and id as `@<name>` rows ahead of the files once a letter follows the at-sign.

`status.rs` owns what the status bar and the tab strip count. `Source` names the call a line came from and `StatusLine` holds it, and `is_notice` reads that source to tell a line that reports no failure: `ChatWaiting` marks a send whose line waits behind a busy bot, so the words the CLI writes there never decide it, and `ChatSend` marks a removal notice by its own fixed wording. `Toast` ages out after `TOAST_MS` and `Finished` after `FINISHED_MS`. `Announced` holds the run a chat send named, so a later Activity read does not name that run again. `AnsweredRow` marks an answered item with its outcome and the inbox generation. `finished_run` compares two activity reads by bot and run id and reports a run that went from working to done or failed, with a failure leading. `open_count`, `bot_count` and `working_count` count the rows the tab strip and the pane titles show, while the status bar counts only the runs that just finished, `spinner_moving` is true while a chat send is out and `first_run` is a status read that names no bot.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Drawing | No file draws a cell, names a widget or takes a `Frame`. A function returns a value, a key or a line list. |
| Style | The folder names no colour, weight, border or glyph. `style::look` gives it the theme name and `style::metrics` the sizes it compares with. |
| Imports | The crate modules this folder may name are `ids`, `model`, `keys`, `text`, `style` and `clipboard`, and `tests/architecture.rs` holds that row. `style` supplies `look::ThemeName` and `metrics`. From `ratatui` it takes only `layout::Rect`. |
| Direction | `update/`, `layout/`, `components/` and `screens/` read this folder, and it reads none of them. The state is the base both the reducer and the frame share. |
| Mutation | Every function reads the state and returns a value, except `history_preview`, which writes the previewed history line into the draft. |
| Payloads | `messages.rs` holds the wire payload variants and the reply types. Parsing a payload belongs to `cli/`, and storing one belongs to `update/`. |
| Ownership | The fields and the derived states belong here. The transitions belong to `update/`, and the colours, glyphs and cells belong to `style/`, `components/` and `screens/`. |

`update/` imports the types this folder defines and calls its helpers to read a list, a label or a context stack. `layout/` reads this folder's rows, labels and panel lists and measures them into rectangles, so the reducer and the frame page and draw from one measurement.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test answer_flow
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes
```

The first command runs the `mod tests` block in `overlay.rs` with the rest of the crate's unit tests. The second runs the import table this folder must keep. The third drives the answer panel and the inbox it answers through the fake CLI. The fourth builds states and draws the pane bodies that read them. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../update/README.md`](../update/README.md) the reducer that changes this state
- [`../keys/README.md`](../keys/README.md) the key table the context stack resolves against
- [`../layout/README.md`](../layout/README.md) the geometry the frame measures from this state
- [`../text/README.md`](../text/README.md) the string helpers this folder calls
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../tests/README.md`](../../tests/README.md) the integration tests
