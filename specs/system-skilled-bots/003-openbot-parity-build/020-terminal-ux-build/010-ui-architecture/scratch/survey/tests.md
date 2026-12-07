# bots-tui test surface survey

Read-only survey of `/Users/michelkerkmeester/worktrees/public/643-openbot-020-010-ui-architecture/.skilled/crates/bots-tui`.
Every line number below was read in this session with `rg -n`, `sed -n` or `read_file`.
A fact I did not read is written UNKNOWN.

Scope: 36 `.rs` files under `tests/` and the `#[cfg(test)]` block of 17 files under `src/`.
Totals: 414 `#[test]` functions, 226 in `tests/` and 188 in `src/`.

---

## 1. Test files and src test modules

### 1a. `tests/` (36 files, 226 tests)

`super::` in an integration test file resolves to that file's own crate root, so a `super::support::*` row reaches a sibling module of the same test binary, not a private item of the library.

| File:line (module root) | Crate paths imported or called | Reached through `super::` | `#[test]` |
|---|---|---|---|
| `tests/answer_flow.rs:8` | `bots_tui::cli::{answer, chat_transcript, read, Program}` (33), `bots_tui::keys::Key` (34), `bots_tui::model::Grant` (35), `bots_tui::model::{ActivityGroup, ActivityRow, InboxItem, ItemState, StatusPayload, StatusRow}` (36), `bots_tui::state::{on_answered, update, BotId, Effect, FailKind, ItemId, Msg, Overlay, Payload, Phase, Read, Scope, Size, State, Surface, Tab}` (37), `bots_tui::view` (41), `bots_tui::Options` (42), `bots_tui::app::App` (70) | none (uses `support::{...}` at 44 and `common::fixture::Fixture` at 89) | 8 |
| `tests/answer_flow/lock.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::state::Phase` (9) | `super::support::*` (7) | 3 |
| `tests/answer_flow/no_write.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::model::ItemState` (9), `bots_tui::state::{ItemId, Msg, Phase}` (10) | `super::support::*` (7) | 7 |
| `tests/answer_flow/prompt_list.rs:9` | `bots_tui::app::App` (10), `bots_tui::keys::Key` (11), `bots_tui::model::InboxItem` (12), `bots_tui::state::{ItemId, Phase}` (13) | `super::support::*` (9) | 7 |
| `tests/answer_flow/quit.rs:9` | `bots_tui::keys::Key` (11), `bots_tui::state::Msg` (12) | `super::common::fixture::Fixture` (9), `super::support::*` (10) | 2 |
| `tests/answer_flow/refusal.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::model::ItemState` (9), `bots_tui::state::{ItemId, Phase}` (10) | `super::support::*` (7) | 5 |
| `tests/answer_flow/support.rs:15` | `bots_tui::app::App` (17), `bots_tui::keys::Key` (18), `bots_tui::model::{InboxItem, ItemState}` (19), `bots_tui::state::{ItemId, Msg, Payload, Phase, Read, Surface}` (20), `bots_tui::view` (21), `bots_tui::Options` (22) | `super::common::fixture::{fixture, Fixture}` (15), `super::common::frames` (16) | 1 |
| `tests/answer_flow/typing.rs:7` | `bots_tui::app::App` (8), `bots_tui::keys::Key` (9), `bots_tui::view` (10), `bots_tui::Options` (11) | `super::support::*` (7) | 2 |
| `tests/answer_flow/writes.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::state::ItemId` (9) | `super::support::*` (7) | 6 |
| `tests/chat.rs:8` | `bots_tui::keys::Key` (16), `bots_tui::model::{ConversationSummary, StatusPayload, StatusRow}` (17), `bots_tui::state::{update, BotId, ChatError, ChatMode, ChatSending, Effect, FailKind, Msg, Palette, Payload, Read, Size, Source, State, StatusLine, Surface, Tab}` (18), `bots_tui::theme::Theme` (22), `bots_tui::view` (23), `bots_tui::Options` (24) | none (uses `support::{draw_frame, land, land_chat, now}` at 29) | 12 |
| `tests/chat/flow.rs:14` | `bots_tui::app::App` (16), `bots_tui::cli::{chat_send, chat_transcript}` (17), `bots_tui::keys::{self, FooterLine, Key}` (18), `bots_tui::model::{Message, Role, Transcript}` (19), `bots_tui::state::{...}` (20), `bots_tui::view::footer` (24), `bots_tui::Options` (25), `bots_tui::view::draw` (589, 816), `bots_tui::state::chat_window_rows` (904, 1192, 1246), `bots_tui::state::chat_lines` (1305), `bots_tui::state::chat_window` (1310), `bots_tui::state::ChatLine` (1319, 1328) | `super::common::fixture::{fixture, Fixture}` (14), `super::support::*` (15) | 38 |
| `tests/chat/snapshot.rs:7` | none | `super::support::*` (7) | 3 |
| `tests/chat/support.rs:13` | `bots_tui::model::{parse_utc, InboxItem, InboxPayload, StatusPayload, Transcript}` (13), `bots_tui::state::{on_fetched, BotId, ChatMode, ChatSending, FailKind, Payload, Read, ReadError, Size, Source, State, StatusLine, Surface, Tab}` (14), `bots_tui::view` (18), `bots_tui::Options` (19) | `super::common::frames::load_frame_in` (259) | 0 |
| `tests/cli_client.rs:7` | `bots_tui::cli::{answer, chat_list, chat_send_in, chat_transcript_in, read, send_verb, send_verb_unbounded}` (18), `bots_tui::model::{StatusPayload, StatusRow}` (21), `bots_tui::state::{BotId, FailKind, Payload, Remote, Scope, Size, State, Surface, Verb}` (22), `bots_tui::view` (23), `bots_tui::Options` (24), `bots_tui::env_mono` (281, 282, 283, 284, 288), `bots_tui::parse_args` (290, 296, 302) | none (uses `common::fixture::{fixture, Fixture}` at 25 and `common::frames::load_frame` at 26) | 17 |
| `tests/common/fixture.rs:11` | `bots_tui::cli::Program` (11) | none | 0 |
| `tests/common/frames.rs:8` | none | none | 0 |
| `tests/common/mod.rs:11` | none | none | 0 |
| `tests/end_to_end.rs:6` | `bots_tui::app::App` (17), `bots_tui::keys::Key` (18), `bots_tui::model::{InboxItem, ItemState}` (19), `bots_tui::state::{ItemId, Msg, Payload, Read, Surface}` (20), `bots_tui::Options` (21) | none (uses `support::expected_frame` at 53 and 102) | 5 |
| `tests/panes.rs:8` | `bots_tui::model::{LastRun, Routine, Start}` (46), `bots_tui::state::{BotId, ChatMode, Overlay, Palette, Payload, Phase, Size, State, Surface, Tab}` (47), `bots_tui::view::header` (50), `bots_tui::Options` (51) | none (uses `support::*` at 54) | 7 |
| `tests/panes/activity.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::model::ActivityGroup` (9), `bots_tui::state::{update, Msg, Payload, Tab}` (10), `bots_tui::Options` (11) | `super::support::*` (7) | 3 |
| `tests/panes/budget.rs:12` | `bots_tui::keys::Key` (13), `bots_tui::model::{ActivityGroup, ActivityRow, RunState}` (14), `bots_tui::state::{update, ActivityKey, Msg, Payload, State, Tab}` (15), `bots_tui::view` (16), `bots_tui::Options` (17) | `super::support::*` (12) | 2 |
| `tests/panes/chat.rs:7` | `bots_tui::state::{BotId, Payload, Tab}` (8), `bots_tui::Options` (9) | `super::support::*` (7) | 1 |
| `tests/panes/clip.rs:12` | `bots_tui::model::{InboxItem, ItemState}` (13), `bots_tui::state::{ItemId, Payload, State, Tab}` (14), `bots_tui::theme::Theme` (15), `bots_tui::view` (16), `bots_tui::Options` (17) | `super::support::*` (12) | 1 |
| `tests/panes/filter.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::model::{ActivityGroup, ActivityRow, Routine}` (9), `bots_tui::state::{update, BotId, Msg, Payload, State, Tab}` (10), `bots_tui::Options` (11) | `super::support::*` (7) | 4 |
| `tests/panes/first_run.rs:7` | `bots_tui::model::StatusPayload` (8), `bots_tui::state::{Payload, Size, State, Tab}` (9), `bots_tui::Options` (10) | `super::support::*` (7) | 6 |
| `tests/panes/inbox.rs:12` | `bots_tui::keys::Key` (13), `bots_tui::model::{InboxItem, ItemState}` (14), `bots_tui::state::{update, ItemId, Msg, Payload, State, Tab}` (15), `bots_tui::theme::Theme` (16), `bots_tui::view` (17), `bots_tui::Options` (18) | `super::support::*` (12) | 4 |
| `tests/panes/markers.rs:7` | `bots_tui::model::{ActivityGroup, ActivityRow, RunState}` (8), `bots_tui::state::{Payload, Tab}` (9), `bots_tui::Options` (10) | `super::support::*` (7) | 2 |
| `tests/panes/reorder.rs:7` | `bots_tui::keys::Key` (8), `bots_tui::model::{ActivityGroup, InboxItem, Routine, RunState}` (9), `bots_tui::state::{update, ActivityKey, BotId, ItemId, Msg, Payload, Tab}` (10), `bots_tui::Options` (11) | `super::support::*` (7) | 1 |
| `tests/panes/routines.rs:7` | `bots_tui::model::{Routine, Start}` (8), `bots_tui::state::{BotId, Payload, Tab}` (9), `bots_tui::Options` (10) | `super::support::*` (7) | 2 |
| `tests/panes/sanitize.rs:7` | `bots_tui::model::{ActivityGroup, ActivityRow, InboxItem, ItemState, RunState}` (8), `bots_tui::state::{ItemId, Payload, Tab}` (9), `bots_tui::Options` (10) | `super::support::*` (7) | 1 |
| `tests/panes/snapshot.rs:7` | `bots_tui::Options` (8) | `super::support::*` (7) | 3 |
| `tests/panes/states.rs:7` | `bots_tui::state::{PaneState, Payload, Surface, Tab}` (8), `bots_tui::Options` (9) | `super::support::*` (7) | 3 |
| `tests/panes/support.rs:14` | `bots_tui::keys::Key` (15), `bots_tui::model::{parse_utc, ActivityGroup, ActivityPayload, InboxItem, InboxPayload, Routine, RoutinesPayload, RunState, StatusPayload, Transcript}` (16), `bots_tui::state::{on_answered, on_fetched, update, AnswerOk, FailKind, Msg, Payload, Read, ReadError, Scope, Size, State, Surface, Tab}` (20), `bots_tui::theme::Theme` (24), `bots_tui::view` (25), `bots_tui::Options` (26) | `super::common::frames` (14) | 0 |
| `tests/panes/wide.rs:7` | `bots_tui::model::{Grant, InboxItem, ItemState}` (8), `bots_tui::state::{ItemId, Payload, State, Tab}` (9), `bots_tui::Options` (10) | `super::support::*` (7) | 1 |
| `tests/pty_smoke.rs:22` | no `bots_tui` path. `env!("CARGO_BIN_EXE_bots-ui")` (484, 700, 862, 885, 912, 1057, 1110), `env!("CARGO_MANIFEST_DIR")` (31, 35) | none | 11 |
| `tests/render_keys.rs:11` | `bots_tui::keys::{self, Action, Cond, Context, FooterLine, Key, KeyMatch, Row, When}` (11), `bots_tui::model::{parse_utc, ActivityGroup, ActivityRow, InboxItem, ItemState, LastRun, ListenerRow, Routine, RunState, StatusPayload, StatusRow}` (12), `bots_tui::state::{on_fetched, update, BotId, ChatMode, ChatSending, Command, Effect, FailKind, Help, ItemId, Msg, Overlay, Palette, Payload, Phase, Read, ReadError, Remote, Size, Source, State, StatusLine, Surface, Tab, Verb}` (16), `bots_tui::theme::Theme` (21), `bots_tui::view` (22), `bots_tui::Options` (23), `bots_tui::view::footer::key_line` (486, 489), `bots_tui::state::palette_listed` (764, 887, 902, 925, 928, 1145, 1188, 1549, 1615), `bots_tui::state::activity_key` (1342, 1375, 1419, 1469, 1496, 1524), `bots_tui::state::palette_armed` (1559, 1594, 1621, 1637), `bots_tui::state::exit_hint_text` (1739) | none | 58 |

### 1b. `src/` (17 files, 23 test modules, 188 tests)

Every module below opens with `use super::*;`, so it can name any private item of its parent module. The column records the private items it actually calls.

| File:line (module) | Crate paths imported or called | Private items reached via `super::` | `#[test]` |
|---|---|---|---|
| `src/app.rs:340` `mod tests` | `crate::cli::{test_dir, test_program}` (342), `crate::event::ScriptedEvents` (343), `crate::keys::Key` (344), `crate::state::{BotId, ChatMode, Tab}` (345), `crate::terminal::TEST_LOCK` (365, 452) | none | 6 |
| `src/cli.rs:1013` `mod tests` | `super::*` (1014) | `command` (250), `without_progress` (715) | 27 |
| `src/data.rs:436` `mod tests` | `crate::cli::{test_dir, test_program}` (438), `crate::state::{ChatOk, FailKind}` (439) | `first_write` (227) | 12 |
| `src/event.rs:205` `mod tests` | `super::*` (206) | none | 4 |
| `src/keys.rs:1383` `mod tests` | `super::*` (1384) | `SHELL_SPLIT` (950) | 25 |
| `src/lib.rs:244` `mod args` | `super::*` (245) | none | 6 |
| `src/model.rs:653` `mod tests` | `crate::state::BotId` (655) | `days_from_civil` (534), `civil_from_days` (545) | 11 |
| `src/state.rs:3978` `mod tests` | `crate::model::ActivityRow` (3980), `crate::model::StatusRow` (3981) | none | 15 |
| `src/state.rs:4679` `mod on_shell_action` | `super::*` (4680) | none | 4 |
| `src/state.rs:4802` `mod on_overlay_action` | `super::*` (4803) | none | 12 |
| `src/state.rs:5780` `mod on_chat_action` | `super::*` (5781) | none | 11 |
| `src/state.rs:6107` `mod verb_tests` | `super::*` (6108) | none | 3 |
| `src/state.rs:6194` `mod conversation_tests` | `super::*` (6195) | none | 4 |
| `src/state.rs:6312` `mod named_conversation_tests` | `super::*` (6313) | none | 2 |
| `src/terminal.rs:302` `mod tests` | `crate::state::Msg` (304) | `ACTIVE` (22) | 5 |
| `src/theme.rs:325` `mod tests` | `super::*` (326) | none | 9 |
| `src/view/banner.rs:89` `mod tests` | `crate::model::InboxItem` (91), `crate::state::{AnsweredRow, ItemId, Outcome, Palette, Remote, Size}` (92) | none | 2 |
| `src/view/footer.rs:215` `mod tests` | `crate::model::InboxItem` (217), `crate::state::{ItemId, Overlay, Palette, Phase, Size, Source, StatusLine, Tab}` (218) | none | 4 |
| `src/view/header.rs:147` `mod tests` | `crate::model::{StatusPayload, StatusRow}` (149), `crate::state::Remote` (150) | none | 2 |
| `src/view/mod.rs:504` `mod tests` | `crate::state::Palette` (506) | none | 8 |
| `src/view/overlay.rs:417` `mod tests` | `crate::keys::{self, FooterLine, Key}` (419), `crate::model::Grant` (420), `crate::state::{ItemId, Size, Source, StatusLine, Tab}` (421), `crate::Options` (422) | none | 13 |
| `src/view/panes.rs:1994` `mod tests` | `super::*` (1995) | none | 1 |
| `src/view/tabs.rs:67` `mod tests` | `super::*` (68) | none | 2 |

Two `pub(crate)` helpers exist only for the tests and are reached from `src/` modules, not from `tests/`: `src/cli.rs:983` `test_dir`, `src/cli.rs:996` `test_program`, `src/terminal.rs:299` `TEST_LOCK`.

---

## 2. Drawn states

Counting rule used for the totals: one **distinct drawn state** is one distinct state value a test constructs and draws, counted once however many sizes or `Options` it is drawn under. One **drawn combination** is one distinct (state, size, `Options`) triple.

Result: 104 distinct drawn states, drawn at 221 combinations.

### 2a. State builders

`now` is the field `State::now`, the instant every age, stale and elapsed label is measured against.

| Builder | File:line | Builds | `now` fixed? |
|---|---|---|---|
| `NOW` / `now()` | `tests/panes/support.rs:29`, `tests/panes/support.rs:32` | The fixture instant `2026-11-25T21:14:04.000Z`, parsed through `parse_utc` | Yes, a constant literal |
| `base(cols, rows, tab)` | `tests/panes/support.rs:110` | A sized state on one tab with the status fixture landed | Yes, `now: now()` at 113 |
| `land(state, payload)` | `tests/panes/support.rs:122` | Lands one payload through `on_fetched` | Inherits the state's `now` |
| `fail(state, surface)` | `tests/panes/support.rs:137` | Fails one surface with the locked-index line | Inherits the state's `now` |
| `land_stale(state, payload)` | `tests/panes/support.rs:158` | Lands a payload 150s in the past then fails the surface | Yes, `now() - 150_000` at 160 then `now()` at 162 |
| `press(state, key)` | `tests/panes/support.rs:187` | Reduces one key through `update` | Inherits the state's `now` |
| `frame_state(heading, cols, rows)` | `tests/panes/support.rs:192` | The 17 pane frame states in table 2b | Yes, through `base` |
| `draw_body(state, cols, rows, opts)` | `tests/panes/support.rs:305` | Draws `view::panes::draw` into a `TestBackend` and returns every row's symbols plus the count | n/a |
| `draw_frame(state, cols, rows, opts)` | `tests/panes/support.rs:323` | Draws `view::draw` into a `TestBackend` and returns every row's symbols | n/a |
| `expected_frame(heading, size)` | `tests/panes/support.rs:444` | The mockup frame with the 11 `CORRECTIONS` (352) applied | n/a |
| `assert_rows` / `assert_body` | `tests/panes/support.rs:473`, `tests/panes/support.rs:486` | Whole-row string equality over a row range, at 80x24 and 120x40 | n/a |
| `NOW` / `now()` | `tests/chat/support.rs:22`, `tests/chat/support.rs:25` | The same fixture instant for the chat group | Yes, a constant literal |
| `base(cols, rows)` | `tests/chat/support.rs:118` | A chat-tab state with the status and inbox fixtures landed and `hello` chosen | Yes, `now: now()` at 121 |
| `land` / `fail_chat` / `land_chat` | `tests/chat/support.rs:86`, `tests/chat/support.rs:100`, `tests/chat/support.rs:136` | Land or fail one chat surface | Inherits the state's `now` |
| `frame_state(heading, cols, rows)` | `tests/chat/support.rs:158` | The 13 chat frame states in table 2c | Yes, through `base`, except the stale arm which sets `now() - 150_000` at 222 then `now()` at 224 |
| `draw_frame(state, cols, rows)` | `tests/chat/support.rs:236` | Draws `view::draw` with `Options::default()` | n/a |
| `expected(heading, size)` | `tests/chat/support.rs:258` | Loads `chat-mockups.md` through `load_frame_in` | n/a |
| `NOW_MS` | `tests/answer_flow/support.rs:25` | `1_795_641_244_000`, the instant the answer flow ticks with | Yes, a constant literal |
| `flow(name, scenario, body)` | `tests/answer_flow/support.rs:47` | Builds an `App` at 80x24 and sends `Msg::Tick { now: NOW_MS }` at 52 | Yes, `NOW_MS` |
| `draw(app)` | `tests/answer_flow/support.rs:176` | Draws `app.state` at 80x24 with `Options::default()` | n/a |
| `assert_frame(heading, drawn, skip)` | `tests/answer_flow/support.rs:188` | Whole-row equality against `mockups.md` at 80x24, skipping named rows | n/a |
| `at(text)` | `tests/render_keys.rs:26` | Parses a literal instant through `parse_utc` | Yes, a literal per call |
| `shell(cols, rows)` | `tests/render_keys.rs:51` | A sized state with 4 bot rows and a status read 12s old | Yes, `at("2026-11-25T21:14:04.000Z")` at 52 |
| `draw` / `drawn_buffer` | `tests/render_keys.rs:71`, `tests/render_keys.rs:87` | Row text with trailing blanks trimmed, or the raw buffer for colour reads | n/a |
| `routines_state` / `long_id_routines_state` / `with_bot_row` / `inbox_with_item` | `tests/render_keys.rs:102`, `117`, `129`, `139` | Shell variants for the palette, the confirm line and the inbox menu | Yes, through `shell` |
| `state_on_chat` / `two_bot_state` | `tests/chat.rs:47`, `tests/chat.rs:372` | Chat-tab states with a status listing and no bot chosen | Yes, `now: now()` at 50 and 375 |
| `draw_cells` / `draw_cursor` | `tests/chat.rs:63`, `tests/chat.rs:263` | Row text plus every cell's `fg`, or the cursor cell and its visibility | n/a |
| `chat_state(cols, rows)` | `tests/chat/flow.rs:29` | A chat state with the transcript fixture landed | Yes, through `base` |
| `typing_state(text)` | `tests/chat/flow.rs:546` | A chat state in typing mode with the text typed through `update` | Yes, through `chat_state` |
| `draw_with(state, cols, rows, opts)` | `tests/chat/flow.rs:812` | Draws `bots_tui::view::draw` under a chosen `Options` | n/a |
| `ten_messages` / `transcript_of` | `tests/chat/flow.rs:952`, `tests/chat/flow.rs:980` | A ten-message transcript, or one built from role and text pairs | Yes, `at: NOW.to_string()` at 963 and 992 |
| `sent(name, scenario)` | `tests/chat/flow.rs:77` | Runs a real fixture send and reduces its outcome into a state | Yes, `started_at: now()` at 86 |
| `cursor_cell(state)` | `tests/chat/flow.rs:586` | The cursor position after drawing at 80x24 | n/a |
| `landed_state()` | `tests/cli_client.rs:241` | A sized state with one bot row and a status read at `now` | Yes, `let now = 1_795_641_244_000` at 242 |
| `assert_no_colour(opts)` | `tests/cli_client.rs:263` | Draws at 80x24 and asserts every cell's `fg` and `bg` are `Color::Reset` | n/a |
| `buffer_rows` | `tests/end_to_end.rs:24` | Row text from a live `App`'s terminal | n/a |
| `start_screen(dir)` | `tests/pty_smoke.rs:474` | Runs the built binary in a PTY set to 80x24 by `set_size` (130) | No, the real clock runs. The screen's own tick supplies `now` |
| `banner_row(state)` | `src/view/banner.rs:119` | Draws at 80x24 and returns row 20 trimmed | Yes, `last_ok_at: Some(0)` at 111 |
| `draw` (tabs) | `src/view/tabs.rs:92` | Draws the tab bar at 80x1 under `Theme::default()` | n/a |
| `rows_with` / `rows` / `sized` | `src/view/mod.rs:511`, `524`, `529` | A sized state drawn at a chosen width and height | Yes, `State::default()` leaves `now` at 0 |
| `rows_with` / `state_with` | `src/view/overlay.rs:480`, `src/view/overlay.rs:458` | An overlay state at a chosen size and `Phase` | Yes, `const NOW` at 427 |
| `every_state()` | `src/theme.rs:329` | The eight `RunState` values | n/a |
| `test_terminal()` | `src/app.rs:349` | An 80x24 `TestBackend` terminal | n/a |

### 2b. Pane frame states (17 states, 34 combinations)

All 17 are built by `frame_state` at `tests/panes/support.rs:192`, drawn at 80x24 and 120x40, under `Options::default()`, and compared as whole row strings, so symbols only.

| State | Builder arm | Drawn at | `Options` | Comparison |
|---|---|---|---|---|
| `Shell, Activity tab, rows` | `tests/panes/support.rs:194` | 80x24, 120x40 | default | symbols only |
| `Shell, Inbox tab, open and expired items` | `tests/panes/support.rs:200` | 80x24, 120x40 | default | symbols only |
| `Shell, Routines tab, rows` | `tests/panes/support.rs:205` | 80x24, 120x40 | default | symbols only |
| `Activity, loading` | `tests/panes/support.rs:211` | 80x24, 120x40 | default | symbols only |
| `Activity, empty` | `tests/panes/support.rs:216` | 80x24, 120x40 | default | symbols only |
| `Activity, stale with the rows kept` | `tests/panes/support.rs:222` | 80x24, 120x40 | default | symbols only |
| `Activity, error with no rows` | `tests/panes/support.rs:228` | 80x24, 120x40 | default | symbols only |
| `Inbox, loading` | `tests/panes/support.rs:234` | 80x24, 120x40 | default | symbols only |
| `Inbox, empty, banner hidden` | `tests/panes/support.rs:235` | 80x24, 120x40 | default | symbols only |
| `Inbox, stale with the rows kept` | `tests/panes/support.rs:240` | 80x24, 120x40 | default | symbols only |
| `Inbox, error with no rows` | `tests/panes/support.rs:245` | 80x24, 120x40 | default | symbols only |
| `Routines, loading` | `tests/panes/support.rs:250` | 80x24, 120x40 | default | symbols only |
| `Routines, empty` | `tests/panes/support.rs:255` | 80x24, 120x40 | default | symbols only |
| `Routines, stale with the rows kept` | `tests/panes/support.rs:261` | 80x24, 120x40 | default | symbols only |
| `Routines, error with no rows` | `tests/panes/support.rs:267` | 80x24, 120x40 | default | symbols only |
| `Inbox, answered row` | `tests/panes/support.rs:273` | 80x24, 120x40 | default | symbols only |
| `Palette and help, filtered` | `tests/panes/support.rs:290` | 80x24, 120x40 | default | symbols only |

The 16 headings of `PANE_FRAMES` (`tests/panes/support.rs:167`) are the ones `tests/panes/snapshot.rs:43` expands into 32 whole-frame tests. `Palette and help, filtered` is drawn by the same table but is not in `PANE_FRAMES`, so `corrections_name_only_real_frames` (`tests/panes/snapshot.rs:64`) does not cover it.

### 2c. Chat frame states (13 states, 26 combinations)

All 13 are built by `frame_state` at `tests/chat/support.rs:158`, drawn at 80x24 and 120x40, under `Options::default()`, and compared as whole row strings.

| State | Builder arm | Drawn at | `Options` | Comparison |
|---|---|---|---|---|
| `Chat, loading` | `tests/chat/support.rs:160` | 80x24, 120x40 | default | symbols only |
| `Chat, empty` | `tests/chat/support.rs:161` | 80x24, 120x40 | default | symbols only |
| `Chat, loaded` | `tests/chat/support.rs:166` | 80x24, 120x40 | default | symbols only |
| `Chat, composing` | `tests/chat/support.rs:171` | 80x24, 120x40 | default | symbols only |
| `Chat, sending` | `tests/chat/support.rs:178` | 80x24, 120x40 | default | symbols only |
| `Chat, reply arrived` | `tests/chat/support.rs:191` | 80x24, 120x40 | default | symbols only |
| `Chat, parked with its item id` | `tests/chat/support.rs:196` | 80x24, 120x40 | default | symbols only |
| `Chat, failed with its reason` | `tests/chat/support.rs:201` | 80x24, 120x40 | default | symbols only |
| `Chat, redacted reply` | `tests/chat/support.rs:210` | 80x24, 120x40 | default | symbols only |
| `Chat, unanswered message` | `tests/chat/support.rs:215` | 80x24, 120x40 | default | symbols only |
| `Chat, stale with the rows kept` | `tests/chat/support.rs:220` | 80x24, 120x40 | default | symbols only |
| `Chat, load error with no rows` | `tests/chat/support.rs:228` | 80x24, 120x40 | default | symbols only |
| `Chat, bot picker` | `tests/chat/support.rs:233` | 80x24, 120x40 | default | symbols only |

### 2d. States built inline in a test (97 rows, 144 distinct states)

| State | Built at | Drawn at | `Options` | Comparison |
|---|---|---|---|---|
| Activity fixture with an empty group inserted | `tests/panes/activity.rs:19` | 120x40 | default | symbols only |
| `frame_state` plus one `Down` | `tests/panes/activity.rs:84` | 120x40 | default | symbols only |
| `one_group()` 2,000 rows | `tests/panes/budget.rs:96` | 120x40 | default | symbols plus the returned count |
| `many_groups()` 200 groups | `tests/panes/budget.rs:110` | 120x40 | default | symbols plus the returned count |
| `one_group()` timed | `tests/panes/budget.rs:150` | 120x40 | default | timing only, `#[ignore]` |
| Chat body with the transcript fixture | `tests/panes/chat.rs:11` | 80x24, 120x40 | default | symbols plus the returned count |
| `inbox_state(question(37))` | `tests/panes/clip.rs:100` | 80x24 | default | symbols only |
| `inbox_state(question(36))` | `tests/panes/clip.rs:113` | 80x24 | default | symbols only |
| `inbox_state(question(37))` | `tests/panes/clip.rs:124` | 80x24 | ascii | symbols only |
| Activity filtered to `pb-` | `tests/panes/filter.rs:57` | 80x24 | default | symbols only |
| Activity filter cleared | `tests/panes/filter.rs:74` | 80x24 | default | symbols only |
| Activity filtered to `zzz` | `tests/panes/filter.rs:88` | 80x24 | default | symbols only |
| `first_run_state` on Activity, Inbox, Routines | `tests/panes/first_run.rs:18` | 80x24 | default | symbols only |
| Repository with a bot | `tests/panes/first_run.rs:48` | 80x24 | default | symbols only |
| Index line with `built_at` | `tests/panes/first_run.rs:66` | 80x24 | default | symbols only |
| No status read landed | `tests/panes/first_run.rs:88` | 80x24 | default | symbols only |
| `first_run_state` on Activity | `tests/panes/first_run.rs:103` | 80x24 | ascii | symbols only |
| Expired inbox row | `tests/panes/inbox.rs:70` | 120x40 | default | symbols plus `Modifier::DIM` |
| Answered inbox row | `tests/panes/inbox.rs:94` | 120x40 | default | symbols plus `Modifier::DIM` |
| Unknown-state inbox row | `tests/panes/inbox.rs:107` | 120x40 | default | symbols plus `Modifier::DIM` |
| Eight marker groups | `tests/panes/markers.rs:38` | 80x40 | ascii | symbols only |
| Four marker groups | `tests/panes/markers.rs:66` | 80x24 | default | symbols only |
| Reordered activity payload | `tests/panes/reorder.rs:66` | 80x24 | default | symbols only |
| `first_routine()` | `tests/panes/routines.rs:53` | 80x24 | default | symbols only |
| `expression_routine()` | `tests/panes/routines.rs:70` | 80x24 | default | symbols only |
| `startless_routine()` | `tests/panes/routines.rs:81` | 80x24 | default | symbols only |
| `Routines, empty` | `tests/panes/routines.rs:93` | 80x24 | default | symbols only |
| `evil_activity()` | `tests/panes/sanitize.rs:70` | 120x40 | default | symbols only |
| `evil_inbox()` | `tests/panes/sanitize.rs:88` | 120x40 | default | symbols only |
| Three loading headings | `tests/panes/states.rs:53` | 80x24 | default and ascii | symbols only |
| Activity and Inbox stale | `tests/panes/states.rs:74` | 80x24 | default | symbols only |
| `frame_state` at 120x40 and 80x24 | `tests/panes/wide.rs:63` | 120x40, 80x24 | default | symbols only |
| Inbox item with a grant | `tests/panes/wide.rs:80` | 120x40 | default | symbols only |
| Inbox item without a grant | `tests/panes/wide.rs:104` | 120x40 | default | symbols only |
| `Activity, loading` at 120x40 | `tests/panes/wide.rs:122` | 120x40 | default | symbols only |
| `ascii_cases()` six states | `tests/panes.rs:57` | 80x24, 24x8 | ascii | symbols only |
| Too-small frame | `tests/panes.rs:137` | 23x8 | ascii | symbols only |
| Five sizes on four tabs | `tests/panes.rs:167` | 24x8, 30x10, 40x12, 60x16, 80x24 | default | symbols only |
| Failed status at five sizes | `tests/panes.rs:184` | 24x8, 30x10, 40x12, 60x16, 80x24 | default | symbols only |
| Composer at five sizes | `tests/panes.rs:211` | 24x8, 30x10, 40x12, 60x16, 80x24 | default | symbols only |
| `composer_state` | `tests/panes.rs:229` | 80x24, 24x8, 80x12, 80x13 | default and ascii | symbols only |
| One-row body | `tests/panes.rs:324` | 24x8, 80x8 | default | symbols only |
| Routines tab with next fire | `tests/panes.rs:367` | 120x40, 80x24 | default | symbols only |
| Event-start routine | `tests/panes.rs:391` | 80x24, 120x40 | default | symbols only |
| `shell` per key row | `tests/render_keys.rs:194` | 80x24, 30x7 | default | symbols only |
| `shell` on Chat | `tests/render_keys.rs:292` | 80x24 | default | symbols only |
| `shell` on Chat at 120x40 | `tests/render_keys.rs:305` | 120x40 | default | symbols only |
| `shell` on three tabs | `tests/render_keys.rs:318` | 80x24 | default | symbols only |
| Help on Chat | `tests/render_keys.rs:343` | 80x24 | default | symbols only |
| Help on Activity | `tests/render_keys.rs:379` | 80x24 | default | symbols only |
| Help on Inbox at 80x12 | `tests/render_keys.rs:399` | 80x12 | default | symbols only |
| Four chat footer modes | `tests/render_keys.rs:423` | 80x24 | default | symbols only |
| Narrow footer | `tests/render_keys.rs:478` | 80x24 | default | symbols only |
| Chat tab active | `tests/render_keys.rs:503` | 80x24 | default | symbols only |
| Too small | `tests/render_keys.rs:515` | 23x8, 24x7, 1..40 x 1..10 | default | symbols only |
| Header bot count | `tests/render_keys.rs:548` | 80x24 | default | symbols only |
| Header stale age | `tests/render_keys.rs:557` | 80x24 | default | symbols only |
| Header listener flags | `tests/render_keys.rs:573` | 80x24 | default | symbols plus `fg` at (79,0) |
| Header on error | `tests/render_keys.rs:640` | 80x24 | default | symbols only |
| Status row first line | `tests/render_keys.rs:673` | 80x24 | default | symbols only |
| Status row blank | `tests/render_keys.rs:685` | 80x24 | default | symbols only |
| Status row control characters | `tests/render_keys.rs:692` | 80x24 | default | symbols only |
| Status row working count | `tests/render_keys.rs:707` | 80x24 | default | symbols plus `fg` at (0,21) |
| Palette on Routines | `tests/render_keys.rs:920` | 80x24 | default | symbols only |
| Palette blanks the body | `tests/render_keys.rs:1255` | 80x24 | default | symbols only |
| `state_on_chat` | `tests/chat.rs:47` | 80x24 | default | symbols only |
| `draw_cells` | `tests/chat.rs:63` | 80x24 | default | symbols plus every cell's `fg` |
| Twelve-bot picker | `tests/chat.rs:160` | 80x16, 24x8 | default | symbols only |
| Typing with `zq7` | `tests/chat.rs:186` | 80x24 | default | symbols plus the cursor cell |
| `draw_cursor` | `tests/chat.rs:263` | 80x24 | default | symbols plus cursor position and visibility |
| `two_bot_state` | `tests/chat.rs:372` | 80x24 | default | symbols only |
| Conversation picker | `tests/chat.rs:330` | 80x24 | default | symbols only |
| Empty conversation list | `tests/chat.rs:365` | 80x24 | default | symbols only |
| Bot row picked | `tests/chat.rs:390` | 80x24 | default | symbols only |
| `chat_state` | `tests/chat/flow.rs:29` | 80x24, 80x15, 80x16, 80x17 | default | symbols only |
| `typing_state` | `tests/chat/flow.rs:546` | 80x24 | default | symbols plus the cursor cell |
| `draw_with` | `tests/chat/flow.rs:812` | 80x24 | ascii | symbols only |
| `ten_messages` | `tests/chat/flow.rs:952` | 80x24 | default | symbols only |
| `transcript_of` | `tests/chat/flow.rs:980` | 80x24 | default | symbols only |
| `sent` | `tests/chat/flow.rs:77` | 80x24 | default | symbols only |
| Timed-out answer | `tests/answer_flow.rs:99` | 80x24, 60x14 | default | symbols plus the cursor row |
| First poll | `tests/answer_flow.rs:320` | 80x24 | default | symbols only |
| `draw(app)` overlay states | `tests/answer_flow/support.rs:176` | 80x24 | default | symbols only |
| Typed answer cursor | `tests/answer_flow/typing.rs:35` | 80x24 | default | cursor column only |
| Scripted loop frame one | `tests/end_to_end.rs:33` | 80x24, 120x40 | default | symbols only |
| Scripted answer frame 27 | `tests/end_to_end.rs:65` | 80x24, 120x40 | default | symbols only |
| Bell on a rising open count | `tests/end_to_end.rs:174` | 80x24 | default | bytes written, not cells |
| Title before any read | `tests/end_to_end.rs:208` | 80x24 | default | title bytes, not cells |
| Ctrl+L repaint | `tests/end_to_end.rs:255` | 80x24 | default | symbols only |
| `landed_state()` | `tests/cli_client.rs:241` | 80x24 | mono | `fg` and `bg` are `Color::Reset` |
| Real binary in a PTY | `tests/pty_smoke.rs:474` | 80x24 | real terminal | symbols from the screen bytes |
| `banner_row` | `src/view/banner.rs:119` | 80x24 | default | symbols only |
| Tab bar | `src/view/tabs.rs:92` | 80x1 | `Theme::default()` | symbols plus `Modifier::REVERSED` |
| `rows_with` bands and panels | `src/view/mod.rs:511` | 80x24, 120x40, 23x8, 24x7, 30x7, 5x3, 1x1, 1..30 x 1..10 | default and ascii | symbols only |
| `rows_with` overlay | `src/view/overlay.rs:480` | 80x24, 120x40, 80x12 | default | symbols plus the cursor cell |
| Mono and System frames | `src/theme.rs:540` | 80x24 | mono and system | symbols plus every cell's `fg` and `bg` |
| Empty frame | `src/app.rs:423` | 80x24 | default | symbols only |

---

## 3. Time, timer, random, path and environment reaching a drawn cell

| Source | File:line | How it reaches a cell | Can a test fix it? | How it is fixed today |
|---|---|---|---|---|
| `SystemClock::now()` reading `SystemTime::now()` | `src/event.rs:63` | Becomes `Msg::Tick { now }`, then `State::now`, then every age, stale and elapsed label | Yes | No drawing test reads it. Each sends a literal: `tests/answer_flow/support.rs:52` `Msg::Tick { now: NOW_MS }`, `tests/end_to_end.rs:43` `Msg::Tick { now: support::now() }`, `src/app.rs:373` `Msg::Tick { now: 1_795_641_244_000 }`, or sets `state.now` directly |
| `State::now` into `header::age_label` | `src/view/header.rs:39`, drawn at `src/view/header.rs:79`, `src/view/footer.rs:121`, `src/view/overlay.rs:308`, `src/view/panes.rs:263` | The `12s ago` and `2m ago` text | Yes | `state.now` is a literal in every drawing test, for example `tests/panes/support.rs:113` |
| `State::now` into `header::stale_label` | `src/view/header.rs:48`, drawn at `src/view/header.rs:96`, `src/view/panes.rs:465`, `src/view/panes.rs:1313` | The `stale 2m` text | Yes | `tests/panes/support.rs:160` sets `now() - 150_000` then restores `now()` at 162 |
| `State::now` into `elapsed_label` | `src/state.rs:3800`, drawn at `src/view/panes.rs:1308` and `src/view/panes.rs:1520` | The `working... 3s` line and the chat title | Yes | `tests/chat/flow.rs:846` ticks `started + step * 1_000` |
| `ChatSending.started_at` | `src/view/panes.rs:1509` | The seconds the working line counts | Yes | `tests/chat/support.rs:187` `now() - 3_000`, `tests/chat/flow.rs:86` `now()`, `tests/chat.rs:363` `support::now()` |
| `State::now` into `until_label` | `src/model.rs`, drawn at `src/view/overlay.rs:97` | The grant confirm line's `until 22:14 UTC` | Yes | `src/view/overlay.rs:427` `const NOW` and `state_with` at 458 |
| `State::now` into `row_label` | `src/state.rs:2922`, drawn at `src/view/overlay.rs:229` | The option rows' age text | Yes | Same `const NOW` at `src/view/overlay.rs:427` |
| `Instant::now()` for deadlines and elapsed measurement | `src/cli.rs:259`, `1160`, `1440`, `1461`, `1463`, `src/app.rs:209`, `504`, `509`, `510`, `src/data.rs:624`, `670`, `704`, `750`, `800`, `806`, `815` | Reaches no cell. It only decides when a read or write is killed | Not needed | Tests measure it, for example `tests/panes/budget.rs:160`, `tests/cli_client.rs:207`, `tests/chat/flow.rs:47` |
| `SystemTime::now()` in `chat_stderr_path` | `src/cli.rs:698` | A temp file name, never a cell | Not needed | `src/cli.rs:1453` scans the temp dir by prefix and waits for it to empty |
| `std::env::temp_dir()` | `src/cli.rs:703`, `src/cli.rs:984`, `tests/common/fixture.rs:31` | A fixture folder path, never a cell | Not needed | The path is per process and per test name |
| `std::process::id()` | `src/cli.rs:705`, `src/cli.rs:984`, `tests/common/fixture.rs:31`, `src/cli.rs:1458` | A path component, never a cell | Not needed | Same |
| `NO_COLOR` | `src/main.rs:9` into `Args::with_env_mono` at `src/lib.rs:91` | `Options::mono`, then `Theme::colors()`, then every cell's `fg` and `bg` | Yes | `tests/cli_client.rs:281` calls `bots_tui::env_mono(Some(OsStr::new("1")), None)` and `tests/cli_client.rs:290` passes it through `with_env_mono`. The process environment is never read |
| `TERM` | `src/main.rs:10` into the same path | Same | Yes | `tests/cli_client.rs:283` `dumb` and `tests/cli_client.rs:284` `xterm-256color` |
| `--mono` and `--ascii` argv | `src/lib.rs:129` region into `Args::options` at `src/lib.rs:81` | `Options`, then `Theme`, then the glyph set and the colours | Yes | `Options` literals at `tests/panes/states.rs:47`, `tests/panes/markers.rs:56`, `tests/panes/clip.rs:126`, `tests/panes.rs:125`, `tests/panes.rs:263`, `tests/panes/first_run.rs:105`, `tests/chat/flow.rs:867` |
| `--repo` path | `src/lib.rs:129` into `Program::repo`, then `State::checkout` at `src/app.rs:63` | `own_identity` at `src/state.rs:1817` and `keep_own_rows` at `src/state.rs:1852` decide which rows are drawn | Yes | `src/state.rs:4520` sets `checkout: Some("/r/hello")`. The integration tests pass a temp folder that matches no fixture row's `path`, so no row is dropped |
| `--skilled-tree` path | `src/lib.rs:131` into `Program::leading` | argv only, never a cell | Not needed | `tests/common/fixture.rs:40` builds the leading argv from `FIXTURE` |
| `CARGO_MANIFEST_DIR` | `tests/common/fixture.rs:14`, `tests/common/frames.rs:11`, `tests/chat/support.rs:39`, `tests/pty_smoke.rs:31`, `tests/pty_smoke.rs:35`, `src/cli.rs:1000`, `src/cli.rs:1006`, `src/model.rs:766`, `785`, `794`, `806` | Reaches a cell only through the design document the frame loader reads at `tests/common/frames.rs:11` | Fixed at build time | A compile-time constant, so it cannot vary between runs |
| `CARGO_BIN_EXE_bots-ui` | `tests/pty_smoke.rs:484`, `700`, `862`, `885`, `912`, `1057`, `1110` | The binary path whose frame the PTY test reads | Fixed at build time | A compile-time constant |
| `PATH`, `HOME`, `TERM`, `PS1` on the child shell | `tests/pty_smoke.rs:547`, `548`, `549`, `550` | `TERM=xterm-256color` decides the colour tier the real binary draws with | Yes | Set explicitly at `tests/pty_smoke.rs:549` |
| `std::env::args()` | `src/main.rs:8` | argv, then `Options` and the two paths | Yes | `tests/pty_smoke.rs:485` and `486` pass `--repo` and `--skilled-tree` |
| Random value | none | No drawn cell depends on one | n/a | `rg 'rand\|random'` over `src` and `tests` returns only two doc-comment words at `src/cli.rs:285` and `src/cli.rs:286` |
| Signal flag and `libc::raise` | `src/terminal.rs:22` `ACTIVE`, `src/terminal.rs:299` `TEST_LOCK` | `Msg::Terminate`, then the exit code, not a cell | Yes | Serialised by `TEST_LOCK` at `src/app.rs:365` and `src/app.rs:452` |
| Tick interval `Instant` | `src/event.rs:97`, `src/event.rs:129` | Produces `Msg::Tick` carrying the clock's `now` | Yes | `ScriptedEvents` at `src/event.rs` replaces the source in every loop test |

---

## Verification

`rg -c '#\[test\]' tests src` totals 414, matching the last count.

| Group | Files | Modules | `#[test]` |
|---|---|---|---|
| `tests/` | 36 | 36 | 226 |
| `src/` | 17 | 23 | 188 |
| Total | 53 | 59 | 414 |

Difference from 414: none. The count is exact, so there is nothing to explain away.

Two things a bare `rg -c` total hides, both checked:

- `src/state.rs` holds seven test modules, not one. `mod tests` at 3978 carries 15 tests and the six nested modules at 4679, 4802, 5780, 6107, 6194 and 6312 carry 4, 12, 11, 3, 4 and 2. A per-file count of 51 is correct but a per-module count is not 51.
- `src/lib.rs` names its module `mod args` at 244, not `mod tests`. A search for `mod tests` misses its 6 tests.

One `#[test]` is `#[ignore]`d: `tests/panes/budget.rs:150` `two_thousand_rows_draw_under_16ms`, so a default `cargo test` runs 413.

Distinct drawn states: 144, recorded as 127 table rows. The 17 pane frame states in 2b and the 13 chat frame states in 2c are one row each and are compared whole-cell against a design document. The other 97 rows in 2d are built inline in a test, and six of those rows group several states each: `tests/panes/first_run.rs:18` covers 3, `tests/panes/states.rs:53` covers 3, `tests/panes.rs:57` covers 6, `tests/panes.rs:167` covers 4, `tests/render_keys.rs:318` covers 3 and `tests/render_keys.rs:423` covers 4. Expanding those six rows adds 17, so 127 rows become 144 distinct states. The table does not deduplicate a state value reached by two different builders, so 144 is an exact count of distinct (builder, state) pairs and an upper bound on distinct state values.
