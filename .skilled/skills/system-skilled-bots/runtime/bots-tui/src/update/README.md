---
title: "bots-tui src/update: the reducer that changes the screen state"
description: "Every change to the bots-ui screen state: the message entry, the key and action routing, the reads and their generations, the chat flows, the list moves, the answer panel and the shell actions."
trigger_phrases:
  - "bots-tui reducer"
  - "message to effect"
  - "key action routing and reads"
version: 1.0.1.0
---

# bots-tui src/update: the reducer that changes the screen state

---

## 1. OVERVIEW

`update/` owns every change to the screen state. `update(state, msg)` is the one entry the loop calls, `on_key` turns a press into the action the key table binds, `apply` routes an action to the file that owns it and `refresh` issues the reads a poll owes. The functions that ask the loop to act return `Effect` values, so no file starts a child process, reads a file or draws a cell.

The files split by area, so a contributor edits the file named for the flow being changed. `mod.rs` holds the entry points, the mouse and selection routes, `apply` and the readline edit. `answers.rs` holds the answer and verb replies, `chat.rs` the chat pane, `lists.rs` the list moves and drills, `overlay.rs` the answer panel and `reads.rs` the reads and the identity filter. `shell.rs` holds the tabs, palette and help. `test_support.rs` holds the fixtures the tests share, and `attention_tests.rs` holds the tests that take the operator to what needs them.

The folder names the drawing modules only to ask where a cell was drawn. The footer, the tab bar, the chat pickers and the three list screens answer a pointer hit, and no drawing module calls back into this folder, so the direction stays one way. The crate modules this folder may name are `ids`, `model`, `keys`, `state`, `layout`, `text`, `style`, `clipboard`, `selection`, `components` and `screens`, as the import table in `tests/architecture.rs` has it. The same table allows only `ratatui::layout` from `ratatui`. `select_region` builds the body `Rect`, `press_cell` tests a cell against it and `plain_look` builds the style look the row hit tests and the scroll clamp measure with.

---

## 2. DIRECTORY TREE

```text
update/
├── mod.rs             # the entry points, the mouse routes, apply and the readline edit
├── answers.rs         # the answer and verb replies
├── chat.rs            # the chat actions, sends, searches, file list and editor reply
├── lists.rs           # the list moves, drill and back, selection and scroll
├── overlay.rs         # the answer panel's keys, paging and reply
├── reads.rs           # refresh, fetch replies, generations and identity
├── shell.rs           # the tabs, the palette, the help panel, the health page and quit
├── test_support.rs    # fixtures the reducer tests share, under cfg(test)
├── attention_tests.rs # the keys and clicks that take the operator to what needs them, under cfg(test)
└── README.md
```

---

## 3. KEY FILES

| File | Key items |
|---|---|
| `mod.rs` | `update`, `mark_touched`, `on_tick`, `tick_exit_hint`, `on_resize`, `on_key`, `on_wheel`, `on_click`, `select_region`, `press_cell`, `open_at`, `select_rows`, `copy_selection`, `on_drag`, `on_multi_click`, `click_panel`, `click_chat`, `click_row`, `apply`, `plain_look`, `readline_edit`, `palette_on_paste` |
| `answers.rs` | `on_answered`, `send_verb`, `on_verb_sent` |
| `chat.rs` | `scroll_lines`, `scroll_page`, `off_rest_lines`, `close_chat_lines`, `history_search_key`, `transcript_search_key`, `transcript_search_jump`, `viewer_key`, `early_draft`, `chat_first_choice`, `start_bot`, `picker_position`, `picker_select`, `reconcile_picker`, `clear_transcript`, `choose_chat_bot`, `draft_failed_run`, `on_chat_action`, `removed_notice`, `on_chat_sent`, `draft_for_send`, `take_sent_draft`, `start_chat_send`, `restore_failed_text`, `file_list_key`, `EDITOR_UNSET`, `on_editor_done`, `restore_queued_text`, `add_send_note`, `list_conversations`, `on_conversations_listed`, `list_owed_conversations`, `open_rename`, `rename_key`, `on_renamed`, `keep_chips_whole`, `chat_on_paste` |
| `lists.rs` | `on_list_action`, `on_drill_action`, `reconcile_selection`, `clamp_scroll`, `open_waiting` |
| `overlay.rs` | `on_overlay_action`, `pick_row`, `max_top`, `row_shown`, `range_shown`, `reveal_row`, `open_grant_confirm`, `move_toward_shown`, `move_range_toward_shown`, `page_view`, `reconcile_overlay`, `overlay_on_answered`, `overlay_on_paste` |
| `reads.rs` | `refresh`, `merge_refresh`, `on_fetched`, `RowsSnapshot`, `rows_snapshot`, `rows_changed`, `seed_history`, `generation_of`, `set_in_flight`, `store_read`, `mark_read_failed`, `issue_fetch`, `issue_chat_fetch`, `keep_answered_rows`, `trim_slash`, `own_identity`, `scoped`, `learn_identity`, `keep_own_rows` |
| `shell.rs` | `arm_first_row`, `scroll_help`, `on_shell_action` |
| `test_support.rs` | `item`, `inbox_read`, `unchanged`, `overlay`, `activity_row`, `status_payload`, `inbox_payload`, `activity_payload`, `deliver`, `phase_of`, `answers` |
| `attention_tests.rs` | `alt_n_opens_the_next_waiting_item_from_anywhere`, `a_landed_answer_moves_on_only_after_the_next_key`, `the_bots_column_sorts_by_attention`, `a_click_or_alt_j_k_selects_a_bot`, `alt_j_on_a_list_passes_a_bot_with_no_row`, `an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown`, `the_footer_leads_with_the_selected_rows_action`, `the_finish_line_draws_on_the_chat_tab`, `a_finished_send_holds_its_window_once`, `a_finished_send_is_named_once_when_the_read_lands_late`, `a_send_leaves_another_run_of_its_bot_to_finish_on_its_own`, `alt_j_keeps_its_order_across_a_status_read`, `alt_j_walks_past_an_unseen_bot_without_skipping`, `alt_n_keeps_a_half_typed_answer`, `the_menu_lists_each_waiting_item_oldest_first`, `a_menu_answer_lands_where_alt_n_would`, `a_failed_row_becomes_an_unsent_chat_draft`, `the_shown_bots_failed_run_becomes_a_draft_from_another_tab`, `the_failure_draft_sets_a_typed_draft_aside` |

`mod.rs` declares the six shipped modules and imports the helpers its entry points call. `test_support.rs` and `attention_tests.rs` sit behind `#[cfg(test)]`, so the import table reads them as test code and never as shipped modules.

### The entry points

`update` matches one `Msg` and returns the effects it asks for. A key press clears the selection on a move, a confirmation or a typed character, then gives the key to an open file list, transcript search, history search or viewer before anything else, then lets a start-up draft take a character, then resolves the action through `on_key`. A tab change clears the selection again. A wheel step scrolls the viewer, the open panel or the active pane, a click runs a footer key or selects a tab or row, a release copies the drag's selection and a paste reaches the open search, the prompt, the menu or the chat draft in that order. A resize stores the size and re-clamps the scroll, a tick sets the clock and refreshes when the poll is due and a landed fetch is stored before the first status read chooses a chat bot.

`mark_touched` ends the quiet wait on a key, a paste or a landed write and pulls the next poll in to five seconds. `on_tick` clears an expired exit hint, sets `state.now` and calls `refresh` at `next_poll_at`. `tick_exit_hint` keeps the hint for `EXIT_HINT_MS` from the tick before the press.

`on_key` resolves the press against `context_stack` and `cond`. A modified `Enter` that binds nowhere else runs as `Enter`, so a chat draft's newline key is the only difference. Any key but an exit key clears the hint first, because only a second exit press may quit. `apply` routes one action: the shell actions, the close chain, the list moves, the overlay's answer keys, the chat's own actions, the read and drill keys, the detail keys and the theme list.

The mouse lives here too. `on_click` runs a footer key hint, selects a tab or a list row, opens a prompt row, or focuses and positions the chat composer. `open_at` opens an `http` or `https` link under a modified click. `copy_selection` returns no effect for an empty selection or one that is only blanks.

`readline_edit` applies one word move, word delete, delete to end or put back to a text and its caret, and keeps what the word delete before the caret and the delete to end removed in `killed`. The chat draft and the prompt's typed line share it, so both follow one editing rule.

### The reads

`refresh` issues a read for every surface that is due and not already in flight. While `identity_pending` holds it reads the status surface alone, because no other read can be filtered to this checkout yet. Otherwise it reads the inbox, Activity on every tab because the shared status row reports it, the Routines surface on that tab and the status surface, and `merge_refresh` turns those into one `FetchRefresh` when the inbox and at least one other surface are due. A chat read names one bot, so it keeps its own effect. The call sets `next_poll_at` five seconds on, or ten after a quiet poll, and marks the screen quiet.

`on_fetched` drops a reply whose generation is not the surface's newest, clears the in-flight flag, remembers the selected text and stores the reply. A read that moves other text under the selection clears it, so a later release copies nothing stale.

`on_read` keeps the transcript window where it was when a chat read lands above it. It stores the payload, seeds the chat history from the conversation's own human lines, sets or clears the read's status line, keeps the answered marks and their rows, learns the own identity from a status read, drops every foreign row and counts the open items once the inbox rows are final. A read that finds new rows ends the quiet wait. A failed read keeps the surface's rows, stores the composed line and draws its words on the status row. The selection reconciles after every read that holds a list, the overlay after an inbox read and a status read reconciles both lists and the picker too.

Generations keep a slow reply from landing on a newer state. `issue_fetch` increments a surface's generation and marks it in flight unless a fetch is already out, and `issue_chat_fetch` reads a named conversation through `FetchConversation` or the bot's own through `Fetch`. `own_identity` matches a status bot row's path to the `--repo` checkout, and `trim_slash` makes two spellings of one path compare equal. `learn_identity` reads the own identity and the foreign needs-you items, and `keep_own_rows` drops every status row, activity row and inbox item that belongs to another identity.

### The chat actions

`on_chat_action` keeps every chip of a draft whole around the action it runs. The crate-visible `chat_action` then works by mode. At rest the arrows move the transcript window one line and the page keys one window, and both count from the line the window at rest really ends on: a page keeps one line of the text in view, and neither key nor the wheel comes to rest on the lines a turn too tall for the window left under it, which the whole-transcript viewer owns. A transcript search jump is the one scroll that rests there, because the reader named that line. `Enter` focuses the composer and the picker key lists the conversations and opens the picker. While typing, the keys insert and delete at the caret, move by word or by line, stash and recall the draft, step through the sent lines, open the file list, hand the draft to the editor, send it or queue it behind a send. In the picker the arrows move the highlight, `Enter` chooses the highlighted bot or conversation and `Esc` keeps the bot already chosen.

A send cleans the draft before it leaves. `draft_for_send` strips the hidden characters, expands each chip to its whole paste and returns the trimmed text with the count it removed, and a removal draws the notice `removed_notice` writes. `take_sent_draft` empties the draft and keeps the line as the newest history entry once. `start_chat_send` records the send in flight and returns `ChatSendTo` for a named conversation or `ChatSend` for the bot's own. A line queued behind a send waits for that send to return, and only one line waits at a time.

`on_chat_sent` ends the send and reads the transcript again when a message was appended to the bot on screen. A code of 0, 5 or 6 needs no note, because the line is saved, and a warning becomes the status line: a code of 5 or 6 names it `Source::ChatWaiting`, since that line waits rather than fails, and any other code names it `Source::ChatSend`. A send that lands with no warning clears either of those lines, so a waiting notice goes when the next send lands clean, while a removal notice stays for its own send's count. Any other code puts the queued line and the sent text back in front of the draft. A held line and a sent line each return only to their own bot and conversation, because the send's reply names the conversation it was written in. `restore_failed_text` prepends the text and closes the file list, because its `@` no longer stands where it opened. `restore_queued_text` puts a held line back only on its own bot and conversation, and otherwise leaves a note naming the bot it was not sent to. The notice for removed hidden characters outlives its own send's reply, so its count stays readable.

The searches and the viewer take their keys before the table. `history_search_key` edits a reverse history query and previews the match, `transcript_search_key` edits a transcript query then steps through its matches and `viewer_key` scrolls the full-screen transcript. `file_list_key` narrows the file list, closes it on a space and replaces the `@` and its text with the highlighted path only while that `@` still stands before the caret. `on_editor_done` puts the edited file back as the draft, drops the one line feed an editor adds and clears the paste chips it expanded. `chat_on_paste` inserts a paste at the caret, reads a carriage return pair as one line feed and turns a paste over ten lines into one chip naming its line count.

The conversation list is read once at a time. `list_conversations` issues the read, and `on_conversations_listed` keeps a list only when it belongs to the bot still chosen. `list_owed_conversations` runs when a transcript read lands and reads the list when it was never read for the chosen bot, or when it lacks a conversation that now has messages, so the pane's title names the conversation after the screen opens, after a pick and after a new conversation's first send, while an empty conversation asks for nothing on every poll. That read is quiet: a failure of it draws no line, and it is asked once per bot, conversation and message count, so a list that keeps failing is not read on every poll.

`t` opens the rename prompt through `open_rename`, on the Chat tab at rest with a bot chosen. `rename_key` takes the keys while it is open: characters fill it, `Backspace` takes the last one, `Enter` returns `Effect::RenameConversation` with the title as typed and `Esc` or `Ctrl+C` closes it, while the exit, redraw and suspend keys pass to the table. `on_renamed` toasts a landed rename and reads the list again, and puts a refusal's line on the status line as `Source::Rename`, which the Chat tab draws on its notice row.

### The list actions

`on_list_action` moves the active list's selection by one row or one page over the keys the filtered view holds, keeps the anchor with the selection and re-clamps the scroll. `on_drill_action` refreshes when the refresh key runs. It drills from a needs-you activity row to the oldest open item of that bot, or from a routine to the activity row its last run moved to. A drill clears the filter that could hide the row it names, records the origin tab and row, selects the target and opens the item where the drill asks for it. `DrillBack` restores the origin tab and row, reconciles the selection and reads again.

`reconcile_selection` keeps a selection that survived a read, falls to the nearest row when it did not and clears it when the list is empty. A detail page with no selected row closes for good, so a later selection on that tab or another one never reopens it. `clamp_scroll` asks each list screen for the first row its window draws, so the stored scroll is the line a later click or key reads.

### The answer panel

`on_overlay_action` opens the selected inbox item and picks its phase from what the read already says. A pending answer makes it `Sending`, an item that is no longer open or already marked makes it `Gone` and every other item opens `Idle` with its options captured.

While the prompt is answerable and its confirm line is closed, `y` approves once and `n` denies. The `y` key sends only while the view holds the last line of the question, because an approval given to a question the operator could not see is not an approval. A digit picks that numbered row: a row out of view moves the cursor there and sends nothing, and the grant row opens its confirm line instead of answering. `Enter` on the grant confirm line sends the standing grant only while that whole line is in view, and pages toward it otherwise. `Esc` on the confirm line goes back to the grant row. The arrows move the cursor, the page keys page the view, the typing keys edit the answer at its caret and a non-blank line sends once.

`pick_row` is one row's answer: approve once, a chosen option, deny or the typed line it opens. The grant row sends nothing here, because its confirm line is the caller's to open. `row_shown` and `range_shown` decide whether the whole row or line range is in the view, and `reveal_row` moves the view the least it takes to show it. `open_grant_confirm` brings the row and its confirm line into view. `page_view` pages by one screen and drops a cursor the page left behind.

`reconcile_overlay` moves an idle, typing or refused panel to `Gone` when its item leaves the list, and it keeps the item as it stood because the gone panel draws it. `overlay_on_answered` takes the reply only for the captured item and only while the panel sends. A landed answer closes the panel. A refusal keeps its rerun command, goes gone for an item that is unknown, expired or answered differently and otherwise draws the refusal or goes gone when the item has left the list. `overlay_on_paste` inserts a paste at the typed line's caret and reads each line break as one space.

### The shell and the writes

`on_shell_action` owns the tabs, the palette, the help panel and the health page, which opens on `OpenHealth` without a read and shares the help panel's scroll keys and close. A tab change ends a pending drill, closes the Chat tab's own lines and asks the chat pane for its first bot before it refreshes. The help panel and the health page scroll by a row or a page and stop at their last page. A focus report sets the state's focus and returns no effect, and the `note_seen` the reducer runs after every message reads it. The palette arms its first row on the first arrow, resets that arming when its filter changes and runs the entry the filter holds. A verb entry waits on its confirm line, a key entry runs the action it names, the bot entry opens the chosen bot on the Chat tab, the filter entry narrows the active list and the print entry writes the conversation on exit. A confirm line sends only when the frame shows it whole. `Close` clears the palette and the help panel first, then the prompt and then the chat pane.

`answers.rs` takes the two writes. `on_answered` removes the pending answer, draws a warning or clears its own line, records the outcome word the answered row draws and hands the reply to the open panel. `send_verb` marks one operator verb pending and returns its effect. `on_verb_sent` removes that pending entry, draws a refusal or reads again on a landed verb.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Drawing | No file draws a cell. The entry points change the state and some return effects, and the frame draws the result. |
| Imports | The crate modules this folder may name are `ids`, `model`, `keys`, `state`, `layout`, `text`, `style`, `clipboard`, `selection`, `components` and `screens`, and `tests/architecture.rs` holds that row. From `ratatui` it takes only `layout::Rect` and `layout::Position`. |
| Direction | This folder reads `state`, `layout`, `components` and `screens`, and none of them calls it. The drawing modules answer a pointer hit and never drive a change. |
| Child processes | No file builds a `Command` or spawns a child. Every read and write leaves as an `Effect`, and a worker in `data.rs` hands it to `cli/`, which runs the child. |
| State ownership | `state/` holds the fields and the read-only questions. This folder changes them and owns every transition between them. |
| Time | The folder reads `state.now` and never the machine's clock. `on_tick` is the one place a new time enters. |
| Look | `plain_look` builds the look the row hit tests and the scroll clamp measure with, and it names the style sheet rather than a colour or a glyph. |
| Test code | `test_support.rs` and `attention_tests.rs` are declared under `#[cfg(test)]`, so the import table and the shipped build never read their fixtures or their tests. |

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test answer_flow
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test chat
```

The first command runs the `mod tests` blocks in `mod.rs`, `answers.rs`, `chat.rs`, `lists.rs`, `overlay.rs`, `reads.rs` and `shell.rs`, and the tests in `attention_tests.rs`, with the rest of the crate's unit tests. The second runs the import table this folder must keep. The third drives the answer panel through the fake CLI. The fourth drives the chat flows and the frames they draw. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../state/README.md`](../state/README.md) the screen state this folder changes
- [`../keys/README.md`](../keys/README.md) the key table a press resolves against
- [`../layout/README.md`](../layout/README.md) the geometry the scroll clamp measures with
- [`../cli/README.md`](../cli/README.md) the child processes the effects reach
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../tests/README.md`](../../tests/README.md) the integration tests
