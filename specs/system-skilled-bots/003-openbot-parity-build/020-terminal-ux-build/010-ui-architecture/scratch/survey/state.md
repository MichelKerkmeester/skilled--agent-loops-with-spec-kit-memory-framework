# state.rs survey

Source: `.skilled/crates/bots-tui/src/state.rs`, 6400 lines. Production part is lines 1 to 3973, tests are lines 3974 to 6400.

Every line number below was read from the file in this session. Ranges were built by a brace-counting script over the file and ten random items were checked by hand against `sed -n`.

## Items

`Names in state.rs` lists the other top-level items of the production part that the item's body mentions, with doc comments and same-named field declarations excluded. `Callers in src/` gives every reference site outside `state.rs` as `file:line`. `Callers in tests/` gives the test files by name.

Reference counting caveat: a file that imports a name from `state` is scanned for that name as a whole word, so a same-named enum variant in that file also counts. `FooterLine::Help` in `tests/render_keys.rs` is the one such case found. A file that does not import the name is scanned only for the qualified `state::name` form.

| # | First | Last | Kind | Visibility | Item | Names in state.rs | Callers in src/ | Callers in tests/ |
|---|---|---|---|---|---|---|---|---|
| 1 | 11 | 18 | use | private | imports (`unicode_width`, `crate::keys`, `crate::model`, `crate::view::overlay::ListLayout`) | none | none | none |
| 2 | 24 | 25 | type | pub | `pub type EpochMs = i64;` | none | src/event.rs:17,42,63,65, src/model.rs:13,565,579, src/view/header.rs:17,39,48, src/view/panes.rs:26,460 | none |
| 3 | 27 | 30 | const | pub | `pub const GRANT_HOURS: u32 = 1;` | none | none | none |
| 4 | 32 | 35 | struct | pub | `pub struct ItemId(pub String);` | none | src/cli.rs:22,95,593,662,1043,1048,1059,1106,1173,1190,1203, src/data.rs:19,50,485, src/keys.rs:1899,1909,1922,1926,1928,1930,1933,1936,1938, src/model.rs:13,133, src/view/banner.rs:92,99,159, src/view/footer.rs:218,314, src/view/overlay.rs:421,432,446 | tests/answer_flow.rs, tests/answer_flow/no_write.rs, tests/answer_flow/prompt_list.rs, tests/answer_flow/refusal.rs, tests/answer_flow/support.rs, tests/answer_flow/writes.rs, tests/end_to_end.rs, tests/panes/clip.rs, tests/panes/inbox.rs, tests/panes/reorder.rs, tests/panes/sanitize.rs, tests/panes/wide.rs, tests/render_keys.rs |
| 5 | 37 | 40 | struct | pub | `pub struct BotId(pub String);` | none | src/app.rs:345,495, src/cli.rs:22,114,125,138,153,166,179,427,449,470,618,644,685,732,750,869,900,1253,1285,1299,1316,1342,1373,1416,1426,1439,1456,1475,1490, src/data.rs:19,34,41,61,66,81,546,594,619,645,767,774,794,830, src/keys.rs:1863,1866, src/model.rs:13,179,655,811, src/view/mod.rs:25,156,455,649,652, src/view/panes.rs:25,1068,1258,1290,1321,1480,1574,1728,1779 | tests/answer_flow.rs, tests/chat.rs, tests/chat/support.rs, tests/cli_client.rs, tests/panes.rs, tests/panes/chat.rs, tests/panes/filter.rs, tests/panes/reorder.rs, tests/panes/routines.rs, tests/render_keys.rs |
| 6 | 42 | 65 | enum | pub | `pub enum ActivityKey {` | none | src/view/panes.rs:25,689,707,746 | tests/panes/budget.rs, tests/panes/reorder.rs |
| 7 | 67 | 79 | enum | pub | `pub enum Tab {` | none | src/app.rs:345,381,494, src/keys.rs:11,23,31,39,47,135,143,151,159,1101,1612,1616,1707,1711,1715,1719,1841,1858,1903,1971,1982,1993, src/theme.rs:559, src/view/banner.rs:18,39, src/view/footer.rs:218,221,232,238,244,252,267,279,287,296,311, src/view/mod.rs:646, src/view/overlay.rs:421,465, src/view/panes.rs:26,510,511,512,513,514,515,516,541,864,1155, src/view/tabs.rs:2,13,17,18,19,20,21,28,41,73,75,76,77,78,85,94,104,106,113 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/panes.rs, tests/panes/activity.rs, tests/panes/budget.rs, tests/panes/chat.rs, tests/panes/clip.rs, tests/panes/filter.rs, tests/panes/first_run.rs, tests/panes/inbox.rs, tests/panes/markers.rs, tests/panes/reorder.rs, tests/panes/routines.rs, tests/panes/sanitize.rs, tests/panes/states.rs, tests/panes/support.rs, tests/panes/wide.rs, tests/render_keys.rs |
| 8 | 81 | 94 | enum | pub | `pub enum Surface {` | none | src/cli.rs:23,85,195,197,198,199,200,201,399,401,829,832,838,844,850,856,1029,1089,1097,1098,1099,1100,1117,1133,1143,1161,1232,1331, src/data.rs:19,32,244,247,276,467,475,480,495,509,520,552,562,588,610,672,685,706,720,737,742,829,840,863,874, src/keys.rs:1899,1915, src/theme.rs:580 | tests/answer_flow.rs, tests/answer_flow/support.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/cli_client.rs, tests/end_to_end.rs, tests/panes.rs, tests/panes/states.rs, tests/panes/support.rs, tests/render_keys.rs |
| 9 | 96 | 109 | enum | pub | `pub enum PaneState {` | none | src/view/panes.rs:26,558,559,560,561,562,563,564,565,873,874,875,876,877,878,879,880,1171,1172,1173,1174,1175,1176,1177,1178,1290,1297,1311,1780,1813,1921,1928 | tests/panes/states.rs |
| 10 | 111 | 124 | struct | pub | `pub struct Remote<T> {` | EpochMs | src/theme.rs:560,576, src/view/banner.rs:92,109,112,182,185, src/view/header.rs:150,173,196 | tests/cli_client.rs, tests/render_keys.rs |
| 11 | 126 | 133 | struct | pub | `pub struct Size {` | none | src/keys.rs:1815,1832,1857,1899,1902, src/theme.rs:558, src/view/banner.rs:92,108, src/view/footer.rs:218,223, src/view/mod.rs:25,217,531, src/view/overlay.rs:421,460 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/cli_client.rs, tests/panes.rs, tests/panes/first_run.rs, tests/panes/support.rs, tests/render_keys.rs |
| 12 | 135 | 144 | struct | pub | `pub struct PaneView<K> {` | none | none | none |
| 13 | 146 | 163 | struct | pub | `pub struct Overlay {` | ItemId, Phase | src/view/footer.rs:218,313, src/view/overlay.rs:2,19,70,85,174,195,210,280,466 | tests/answer_flow.rs, tests/panes.rs, tests/render_keys.rs |
| 14 | 165 | 175 | struct | pub | `pub struct OverlayView {` | none | none | none |
| 15 | 177 | 190 | enum | pub | `pub enum Phase {` | none | src/view/footer.rs:218,317, src/view/overlay.rs:5,19,72,73,74,75,76,88,220,242,271,328,385,394,457,458,495,546,572,586,590,601,603,606,630,636,643,677,697,720,733,755,769,783,824,844,845,846,847,866,904,930,950 | tests/answer_flow.rs, tests/answer_flow/lock.rs, tests/answer_flow/no_write.rs, tests/answer_flow/prompt_list.rs, tests/answer_flow/refusal.rs, tests/answer_flow/support.rs, tests/panes.rs, tests/render_keys.rs |
| 16 | 192 | 205 | struct | pub | `pub struct Palette {` | BotId, Verb | src/view/banner.rs:92,190, src/view/footer.rs:218,251, src/view/mod.rs:506,653,655 | tests/chat.rs, tests/panes.rs, tests/render_keys.rs |
| 17 | 207 | 212 | struct | pub | `pub struct Help {` | none | none | tests/render_keys.rs |
| 18 | 214 | 226 | struct | pub | `pub struct ChatSending {` | BotId, EpochMs | none | tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/render_keys.rs |
| 19 | 228 | 263 | struct | pub | `pub struct ChatView {` | BotId, ChatMode, ChatSending | none | none |
| 20 | 265 | 272 | impl | private | `impl ChatView {` | ChatSending | none | none |
| 21 | 266 | 271 | method | pub | `pub fn sending_to_chosen(&self) -> Option<&ChatSending> {` | ChatSending | none | none |
| 22 | 274 | 284 | enum | pub | `pub enum ChatMode {` | none | src/app.rs:345,496, src/view/panes.rs:25,520,1291,1586,1733,1786,1905,1917 | tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/panes.rs, tests/render_keys.rs |
| 23 | 286 | 294 | enum | pub | `pub enum PickerRow {` | BotId | src/view/panes.rs:26,1361,1363,1364 | none |
| 24 | 296 | 305 | struct | pub | `pub struct RowFilters {` | none | none | none |
| 25 | 307 | 314 | struct | pub | `pub struct ExitHint {` | none | none | none |
| 26 | 316 | 373 | struct | pub | `pub struct State {` | ActivityKey, AnsweredRow, BotId, ChatView, EpochMs, ExitHint, Help, ItemId, Overlay, OverlayView, Palette, PaneView, Remote, RowFilters, Size, StatusLine, Tab, Verb | src/app.rs:21,32,62,64, src/keys.rs:1814,1816,1831,1833,1856,1859,1899,1901,1904, src/theme.rs:557,583, src/view/banner.rs:18,26,53,74,106,107,114,119,157,181,189, src/view/footer.rs:19,34,57,76,99,112,130,143,164,186,202,221,222,225,250,282,291,306, src/view/header.rs:17,53,64,88,102,121,172,199, src/view/mod.rs:25,117,179,203,214,234,263,298,368,468,511,524,529,530,535,623, src/view/overlay.rs:19,85,164,174,195,209,301,320,458,459,475,480, src/view/panes.rs:26,261,460,498,503,527,537,590,626,729,742,802,815,820,828,837,843,856,899,940,981,1152,1183,1290,1372,1388,1421,1477,1555,1572,1625,1642,1726,1778,1890, src/view/tabs.rs:13,48,93,95 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/cli_client.rs, tests/panes.rs, tests/panes/budget.rs, tests/panes/clip.rs, tests/panes/filter.rs, tests/panes/first_run.rs, tests/panes/inbox.rs, tests/panes/support.rs, tests/panes/wide.rs, tests/render_keys.rs |
| 27 | 375 | 382 | struct | pub | `pub struct StatusLine {` | Source | src/app.rs:21,150, src/theme.rs:579, src/view/footer.rs:218,283,292,307, src/view/overlay.rs:421,678,702 | tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/render_keys.rs |
| 28 | 384 | 397 | enum | pub | `pub enum Source {` | Read, Surface, Verb | src/app.rs:21,151, src/theme.rs:580, src/view/footer.rs:19,132,218,284,293,308, src/view/overlay.rs:421,679,703 | tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/render_keys.rs |
| 29 | 399 | 408 | enum | pub | `pub enum Outcome {` | none | src/view/banner.rs:92,160, src/view/panes.rs:26,808,809,810 | none |
| 30 | 410 | 419 | struct | pub | `pub struct AnsweredRow {` | ItemId, Outcome | src/view/banner.rs:92,158 | none |
| 31 | 421 | 497 | enum | pub | `pub enum Msg {` | AnswerError, AnswerOk, BotId, ChatError, ChatOk, EpochMs, ItemId, Read, ReadError, Scope, Surface, Verb | src/app.rs:21,33,34,60,85,120,207,371,373,385,406,407,445,467,475,493,498,503,505, src/data.rs:19,96,111,195,235,253,261,275,299,307,321,325,355,402,406,416,424,453,463,494,503,508,519,541,561,572,606,641,667,680,701,717,733,763,773,790,825,835,859,869, src/event.rs:17,36,55,79,81,84,88,106,116,122,137,143,150,184,186,189,190,196,197,212,213,216,217,218,226, src/keys.rs:1818,1820,1835,1837,1847,1867,1871,1876,1883,1888,1899,1925,1927,1929,1932,1935,1937,2010, src/terminal.rs:304,452 | tests/answer_flow.rs, tests/answer_flow/no_write.rs, tests/answer_flow/quit.rs, tests/answer_flow/support.rs, tests/chat.rs, tests/chat/flow.rs, tests/end_to_end.rs, tests/panes/activity.rs, tests/panes/budget.rs, tests/panes/filter.rs, tests/panes/inbox.rs, tests/panes/reorder.rs, tests/panes/support.rs, tests/render_keys.rs |
| 32 | 499 | 506 | struct | pub | `pub struct Read {` | Payload | src/cli.rs:11,22,310,375,399,429,452,470, src/keys.rs:1116,1899,1917 | tests/answer_flow.rs, tests/answer_flow/support.rs, tests/chat.rs, tests/chat/support.rs, tests/end_to_end.rs, tests/panes/support.rs, tests/render_keys.rs |
| 33 | 508 | 523 | enum | pub | `pub enum Payload {` | none | src/cli.rs:22,312,829,836,842,848,854,869,881,891,900,910,1120,1149,1289,1482,1493, src/keys.rs:1899,1918 | tests/answer_flow.rs, tests/answer_flow/support.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/cli_client.rs, tests/end_to_end.rs, tests/panes.rs, tests/panes/activity.rs, tests/panes/budget.rs, tests/panes/chat.rs, tests/panes/clip.rs, tests/panes/filter.rs, tests/panes/first_run.rs, tests/panes/inbox.rs, tests/panes/markers.rs, tests/panes/reorder.rs, tests/panes/routines.rs, tests/panes/sanitize.rs, tests/panes/states.rs, tests/panes/support.rs, tests/panes/wide.rs, tests/render_keys.rs |
| 34 | 525 | 530 | struct | pub | `pub struct AnswerOk {` | none | src/cli.rs:22,503,562,597,620,646 | tests/panes/support.rs |
| 35 | 532 | 539 | struct | pub | `pub struct ReadError {` | FailKind | src/cli.rs:22,310,319,363,370,379,384,399,402,429,452,470, src/data.rs:19,247 | tests/chat/support.rs, tests/panes/support.rs, tests/render_keys.rs |
| 36 | 541 | 552 | struct | pub | `pub struct AnswerError {` | FailKind | src/cli.rs:22,503,509,533,542,566,597,620,646, src/data.rs:19,310 | none |
| 37 | 554 | 561 | struct | pub | `pub struct ChatOk {` | none | src/cli.rs:22,732,753,811,815, src/data.rs:439,776 | tests/chat/flow.rs |
| 38 | 563 | 570 | struct | pub | `pub struct ChatError {` | FailKind | src/cli.rs:22,732,753,759,779,804 | tests/chat.rs |
| 39 | 572 | 585 | enum | pub | `pub enum FailKind {` | none | src/cli.rs:22,320,364,371,380,385,403,510,534,543,567,760,780,805,1134,1163,1175,1192,1301,1318,1332,1393,1399, src/data.rs:19,248,311,439,688,877 | tests/answer_flow.rs, tests/chat.rs, tests/chat/support.rs, tests/cli_client.rs, tests/panes/support.rs, tests/render_keys.rs |
| 40 | 587 | 654 | enum | pub | `pub enum Effect {` | BotId, ItemId, Scope, Surface, Verb | src/app.rs:21,128,133,137,156,157,158,159,160,165, src/data.rs:19,131,133,142,147,151,152,161,162,164,166,167,368,370,375,466,474,479,484,544,551,609,617,644,671,705,736,741,766,793,828,862, src/keys.rs:1821,1824 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/render_keys.rs |
| 41 | 656 | 665 | enum | pub | `pub enum Scope {` | none | src/cli.rs:23,95,101,206,208,209,210,595,664,1043,1048,1059,1105,1173,1190,1204, src/data.rs:19,54,487 | tests/answer_flow.rs, tests/cli_client.rs, tests/panes/support.rs |
| 42 | 667 | 680 | enum | pub | `pub enum Verb {` | none | src/cli.rs:23,114,617,643,685, src/data.rs:19,57,59,147,230,281,282,295,300,308,319,342,544,545,573,592,593,617,618, src/view/mod.rs:25,156,455 | tests/cli_client.rs, tests/render_keys.rs |
| 43 | 682 | 693 | enum | pub | `pub enum Command {` | Verb | none | tests/render_keys.rs |
| 44 | 695 | 702 | struct | pub | `pub struct MenuEntry {` | Command | none | none |
| 45 | 704 | 708 | trait | pub | `pub trait RowCount {` | none | none | none |
| 46 | 710 | 727 | enum | pub | `pub enum ChatLine {` | none | src/view/panes.rs:25,1479,1486,1494,1495,1496,1497,1529,1530 | tests/chat/flow.rs |
| 47 | 729 | 735 | struct | private | `struct DraftRow {` | none | none | none |
| 48 | 741 | 749 | impl | private | `impl<K> Default for PaneView<K> {` | PaneView | none | none |
| 49 | 742 | 748 | method | private | `fn default() -> Self {` | PaneView | none | none |
| 50 | 751 | 755 | impl | private | `impl<T> RowCount for Vec<T> {` | none | none | none |
| 51 | 752 | 754 | method | private | `fn row_count(&self) -> usize {` | none | none | none |
| 52 | 757 | 761 | impl | private | `impl RowCount for StatusPayload {` | none | none | none |
| 53 | 758 | 760 | method | private | `fn row_count(&self) -> usize {` | none | none | none |
| 54 | 763 | 767 | impl | private | `impl RowCount for Transcript {` | none | none | none |
| 55 | 764 | 766 | method | private | `fn row_count(&self) -> usize {` | none | none | none |
| 56 | 769 | 785 | impl | private | `impl<T: RowCount> Remote<T> {` | PaneState, RowCount | src/theme.rs:560,576, src/view/banner.rs:92,109,112,182,185, src/view/header.rs:150,173,196 | tests/cli_client.rs, tests/render_keys.rs |
| 57 | 770 | 784 | method | pub | `pub fn pane_state(&self) -> PaneState {` | PaneState | none | none |
| 58 | 787 | 817 | impl | private | `impl Tab {` | Surface | src/app.rs:345,381,494, src/keys.rs:11,23,31,39,47,135,143,151,159,1101,1612,1616,1707,1711,1715,1719,1841,1858,1903,1971,1982,1993, src/theme.rs:559, src/view/banner.rs:18,39, src/view/footer.rs:218,221,232,238,244,252,267,279,287,296,311, src/view/mod.rs:646, src/view/overlay.rs:421,465, src/view/panes.rs:26,510,511,512,513,514,515,516,541,864,1155, src/view/tabs.rs:2,13,17,18,19,20,21,28,41,73,75,76,77,78,85,94,104,106,113 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/panes.rs, tests/panes/activity.rs, tests/panes/budget.rs, tests/panes/chat.rs, tests/panes/clip.rs, tests/panes/filter.rs, tests/panes/first_run.rs, tests/panes/inbox.rs, tests/panes/markers.rs, tests/panes/reorder.rs, tests/panes/routines.rs, tests/panes/sanitize.rs, tests/panes/states.rs, tests/panes/support.rs, tests/panes/wide.rs, tests/render_keys.rs |
| 59 | 788 | 796 | method | pub | `pub fn surface(self) -> Option<Surface> {` | Surface | none | none |
| 60 | 798 | 806 | method | pub | `pub fn next(self) -> Tab {` | Tab | none | none |
| 61 | 808 | 816 | method | pub | `pub fn prev(self) -> Tab {` | Tab | none | none |
| 62 | 819 | 830 | impl | private | `impl Verb {` | none | src/cli.rs:23,114,617,643,685, src/data.rs:19,57,59,147,230,281,282,295,300,308,319,342,544,545,573,592,593,617,618, src/view/mod.rs:25,156,455 | tests/cli_client.rs, tests/render_keys.rs |
| 63 | 820 | 829 | method | pub | `pub fn word(self) -> &'static str {` | none | none | none |
| 64 | 832 | 842 | impl | private | `impl Command {` | Verb | none | tests/render_keys.rs |
| 65 | 833 | 841 | method | pub | `pub fn name(self) -> &'static str {` | Verb | none | none |
| 66 | 844 | 870 | impl | private | `impl State {` | none | src/app.rs:21,32,62,64, src/keys.rs:1814,1816,1831,1833,1856,1859,1899,1901,1904, src/theme.rs:557,583, src/view/banner.rs:18,26,53,74,106,107,114,119,157,181,189, src/view/footer.rs:19,34,57,76,99,112,130,143,164,186,202,221,222,225,250,282,291,306, src/view/header.rs:17,53,64,88,102,121,172,199, src/view/mod.rs:25,117,179,203,214,234,263,298,368,468,511,524,529,530,535,623, src/view/overlay.rs:19,85,164,174,195,209,301,320,458,459,475,480, src/view/panes.rs:26,261,460,498,503,527,537,590,626,729,742,802,815,820,828,837,843,856,899,940,981,1152,1183,1290,1372,1388,1421,1477,1555,1572,1625,1642,1726,1778,1890, src/view/tabs.rs:13,48,93,95 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/chat/support.rs, tests/cli_client.rs, tests/panes.rs, tests/panes/budget.rs, tests/panes/clip.rs, tests/panes/filter.rs, tests/panes/first_run.rs, tests/panes/inbox.rs, tests/panes/support.rs, tests/panes/wide.rs, tests/render_keys.rs |
| 67 | 845 | 849 | method | pub | `pub fn identity_pending(&self) -> bool {` | none | none | none |
| 68 | 851 | 854 | method | pub | `pub fn too_small(&self) -> bool {` | none | none | none |
| 69 | 856 | 859 | method | pub | `pub fn body_rows(&self) -> usize {` | none | none | none |
| 70 | 861 | 864 | method | pub | `pub fn page_rows(&self) -> usize {` | none | none | none |
| 71 | 866 | 869 | method | pub | `pub fn wide(&self) -> bool {` | none | none | none |
| 72 | 872 | 934 | fn | pub | `pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {` | Effect, Msg, State, chat_first_choice, chat_on_paste, issue_chat_fetch, issue_fetch, on_answered, on_chat_sent, on_conversations_listed, on_fetched, on_key, on_resize, on_tick, on_verb_sent, overlay_on_paste | src/app.rs:122, src/keys.rs:1818,1820,1835,1837,1847,1867,1871,1876,1883,1888,1899,1925,1927,1929,1932,1935,1937,2010 | tests/answer_flow.rs, tests/chat.rs, tests/chat/flow.rs, tests/panes/activity.rs, tests/panes/budget.rs, tests/panes/filter.rs, tests/panes/inbox.rs, tests/panes/reorder.rs, tests/panes/support.rs, tests/render_keys.rs |
| 73 | 936 | 945 | fn | pub | `pub fn on_tick(state: &mut State, now: EpochMs) -> Vec<Effect> {` | Effect, EpochMs, State, refresh, tick_exit_hint | none | none |
| 74 | 947 | 957 | fn | private | `fn tick_exit_hint(state: &mut State) {` | State | none | none |
| 75 | 959 | 997 | fn | pub | `pub fn refresh(state: &mut State) -> Vec<Effect> {` | Effect, State, issue_chat_fetch, issue_fetch | src/app.rs:144 | none |
| 76 | 999 | 1003 | fn | pub | `pub fn on_resize(state: &mut State, cols: u16, rows: u16) {` | Size, State, clamp_scroll | none | none |
| 77 | 1005 | 1093 | fn | pub | `pub fn on_fetched(` | Read, ReadError, State, StatusLine, Surface, chat_lines, chat_max_scroll, chat_width, generation_of, keep_answered_rows, keep_own_rows, learn_identity, mark_read_failed, reconcile_overlay, reconcile_picker, reconcile_selection, seed_history, set_in_flight, store_read | src/keys.rs:1899,1913 | tests/chat/support.rs, tests/panes/support.rs, tests/render_keys.rs |
| 78 | 1095 | 1117 | fn | private | `fn seed_history(state: &mut State) {` | State | none | none |
| 79 | 1119 | 1122 | fn | pub | `pub fn grant_expiry(now: EpochMs) -> EpochMs {` | EpochMs, GRANT_HOURS | src/view/overlay.rs:97 | none |
| 80 | 1124 | 1168 | fn | pub | `pub fn on_answered(` | AnswerError, AnswerOk, AnsweredRow, ItemId, Scope, State, StatusLine, overlay_on_answered | none | tests/answer_flow.rs, tests/panes/support.rs |
| 81 | 1170 | 1174 | fn | pub | `pub fn send_verb(state: &mut State, verb: Verb, bot: BotId) -> Vec<Effect> {` | BotId, Effect, State, Verb | none | none |
| 82 | 1176 | 1212 | fn | pub | `pub fn on_verb_sent(` | AnswerError, AnswerOk, BotId, Effect, State, StatusLine, Verb, refresh | none | none |
| 83 | 1214 | 1226 | fn | pub | `pub fn on_key(state: &mut State, key: Key) -> Vec<Effect> {` | Effect, State, apply, cond, context_stack | src/view/overlay.rs:962 | none |
| 84 | 1228 | 1244 | fn | pub | `pub fn exit_hint_text(state: &State, width: usize) -> Option<String> {` | State | src/view/footer.rs:145 | tests/render_keys.rs |
| 85 | 1246 | 1249 | fn | pub | `pub fn context_stack(state: &State) -> Vec<Context> {` | State, stack_with | src/view/footer.rs:35 | tests/chat/flow.rs |
| 86 | 1251 | 1273 | fn | private | `fn stack_of(state: &State, palette_open: bool, help_open: bool) -> Vec<Context> {` | Help, Overlay, Palette, State | none | none |
| 87 | 1275 | 1278 | fn | private | `fn stack_with(state: &State, palette_open: bool) -> Vec<Context> {` | State, stack_of | none | none |
| 88 | 1280 | 1283 | fn | private | `fn help_stack(state: &State) -> Vec<Context> {` | State, stack_of | none | none |
| 89 | 1285 | 1288 | fn | pub | `pub fn cond(state: &State) -> Cond {` | State, cond_with | src/view/footer.rs:36, src/view/overlay.rs:611,631 | tests/chat/flow.rs |
| 90 | 1290 | 1315 | fn | private | `fn cond_with(state: &State, palette_open: bool) -> Cond {` | State | none | none |
| 91 | 1317 | 1345 | fn | pub | `pub fn menu_bot(state: &State) -> Option<BotId> {` | BotId, State, activity_key | none | none |
| 92 | 1347 | 1406 | fn | pub | `pub fn palette_listed(state: &State) -> Vec<MenuEntry> {` | MenuEntry, State, Verb, chat_bots, entry_at_word_start, entry_inside_word, menu_bot, palette_needle | src/keys.rs:1868, src/view/mod.rs:183,377 | tests/render_keys.rs |
| 93 | 1408 | 1427 | fn | pub | `pub fn palette_armed(state: &State) -> bool {` | State, entry_at_word_start, palette_listed, palette_needle | src/view/mod.rs:378 | tests/render_keys.rs |
| 94 | 1429 | 1432 | fn | pub | `pub fn palette_visible(state: &State) -> usize {` | State | src/keys.rs:1881 | none |
| 95 | 1434 | 1444 | fn | private | `fn palette_needle(state: &State) -> String {` | State | none | none |
| 96 | 1446 | 1453 | fn | private | `fn entry_at_word_start(entry: &MenuEntry, needle: &str) -> bool {` | MenuEntry | none | none |
| 97 | 1455 | 1460 | fn | private | `fn entry_inside_word(entry: &MenuEntry, needle: &str) -> bool {` | MenuEntry | none | none |
| 98 | 1462 | 1472 | fn | private | `fn arm_first_row(state: &mut State) {` | State, palette_listed | none | none |
| 99 | 1474 | 1492 | fn | private | `fn help_labels(stack: &[Context], facts: &[Cond]) -> Vec<&'static str> {` | Help, cond | none | none |
| 100 | 1494 | 1553 | fn | pub | `pub fn help_groups(state: &State) -> Vec<(String, Vec<&'static str>)> {` | Command, Overlay, Palette, State, cond_with, help_labels, help_stack | none | none |
| 101 | 1555 | 1564 | fn | pub | `pub fn help_title(state: &State) -> String {` | State | src/view/mod.rs:480 | none |
| 102 | 1566 | 1590 | fn | pub | `pub fn help_lines(state: &State) -> Vec<String> {` | State, help_groups | src/view/mod.rs:472 | none |
| 103 | 1592 | 1595 | fn | pub | `pub fn help_visible(state: &State) -> usize {` | State | src/view/mod.rs:473 | none |
| 104 | 1597 | 1683 | fn | pub | `pub fn apply(state: &mut State, action: Action) -> Vec<Effect> {` | Effect, ExitHint, State, on_drill_action, on_list_action | none | none |
| 105 | 1685 | 1694 | fn | private | `fn generation_of(state: &State, surface: Surface) -> u64 {` | State, Surface | none | none |
| 106 | 1696 | 1705 | fn | private | `fn set_in_flight(state: &mut State, surface: Surface, in_flight: bool) {` | State, Surface | none | none |
| 107 | 1707 | 1747 | fn | private | `fn store_read(state: &mut State, surface: Surface, payload: Payload) {` | Payload, State, Surface | none | none |
| 108 | 1749 | 1758 | fn | private | `fn mark_read_failed(state: &mut State, surface: Surface, line: String) {` | State, Surface | none | none |
| 109 | 1760 | 1772 | fn | private | `fn issue_fetch<T>(remote: &mut Remote<T>, surface: Surface, bot: Option<BotId>) -> Option<Effect> {` | BotId, Effect, Remote, Surface | none | none |
| 110 | 1774 | 1792 | fn | private | `fn issue_chat_fetch(state: &mut State) -> Option<Effect> {` | Effect, State, issue_fetch | none | none |
| 111 | 1794 | 1809 | fn | private | `fn keep_answered_rows(state: &mut State, generation: u64, previous: Vec<InboxItem>) {` | State | none | none |
| 112 | 1811 | 1814 | fn | private | `fn trim_slash(path: &str) -> &str {` | none | none | none |
| 113 | 1816 | 1829 | fn | pub | `pub fn own_identity(status: &StatusPayload, checkout: &str) -> Option<String> {` | trim_slash | none | none |
| 114 | 1831 | 1849 | fn | private | `fn learn_identity(state: &mut State) {` | ItemId, State, own_identity | none | none |
| 115 | 1851 | 1863 | fn | private | `fn keep_own_rows(state: &mut State) {` | State, own_identity | none | none |
| 116 | 1865 | 1878 | fn | pub | `pub fn chat_bots(state: &State) -> Vec<BotId> {` | BotId, State | src/view/panes.rs:23,1787,1971 | none |
| 117 | 1880 | 1905 | fn | pub | `pub fn picker_rows(state: &State) -> Vec<PickerRow> {` | PickerRow, State, chat_bots | src/view/panes.rs:25,1373,1394 | none |
| 118 | 1907 | 1915 | fn | pub | `pub fn picker_highlighted_row(state: &State) -> Option<PickerRow> {` | PickerRow, State | src/view/panes.rs:25,1377,1404 | none |
| 119 | 1917 | 1938 | fn | private | `fn chat_first_choice(state: &mut State) -> bool {` | State, chat_bots | none | none |
| 120 | 1940 | 1944 | fn | private | `fn picker_position(state: &State, rows: &[PickerRow]) -> Option<usize> {` | PickerRow, State, picker_highlighted_row | none | none |
| 121 | 1946 | 1962 | fn | private | `fn picker_select(state: &mut State, row: Option<&PickerRow>) {` | PickerRow, State | none | none |
| 122 | 1964 | 1980 | fn | private | `fn reconcile_picker(state: &mut State) {` | State, chat_bots | none | none |
| 123 | 1982 | 1993 | fn | private | `fn scroll_help(state: &mut State, up: bool, by: usize) {` | State, help_lines, help_visible | none | none |
| 124 | 1995 | 2176 | fn | pub | `pub fn on_shell_action(state: &mut State, action: Action) -> Vec<Effect> {` | Effect, State, Verb, apply, arm_first_row, chat_first_choice, choose_chat_bot, clamp_scroll, help_visible, menu_bot, palette_armed, palette_listed, palette_visible, reconcile_selection, refresh, scroll_help, send_verb | none | none |
| 125 | 2178 | 2252 | fn | pub | `pub fn on_list_action(state: &mut State, action: Action) -> Vec<Effect> {` | Effect, State, activity_keys, clamp_scroll, inbox_keys, routine_keys | none | none |
| 126 | 2254 | 2338 | fn | pub | `pub fn on_drill_action(state: &mut State, action: Action) -> Vec<Effect> {` | Effect, State, activity_key, clamp_scroll, reconcile_selection, refresh | none | none |
| 127 | 2340 | 2349 | fn | private | `fn clear_transcript(state: &mut State) {` | State | none | none |
| 128 | 2351 | 2364 | fn | private | `fn choose_chat_bot(state: &mut State, bot: BotId) -> Vec<Effect> {` | BotId, Effect, Read, State, clear_transcript, issue_chat_fetch | none | none |
| 129 | 2366 | 2635 | fn | pub | `pub fn on_chat_action(state: &mut State, action: Action) -> Vec<Effect> {` | ChatSending, Effect, State, StatusLine, chat_bots, chat_draft_width, chat_max_scroll, chat_window_rows, choose_chat_bot, clear_transcript, draft_byte, draft_caret, draft_index_at, issue_chat_fetch, line_end, line_start, list_conversations, picker_position, picker_rows, picker_select, removed_notice, wrap_draft | none | none |
| 130 | 2637 | 2645 | fn | pub | `pub fn tab_filter(state: &State, tab: Tab) -> &str {` | State, Tab | src/view/panes.rs:541,864,1155 | none |
| 131 | 2647 | 2668 | fn | pub | `pub fn filtered_view(state: &State) -> State {` | State | src/view/panes.rs:506 | none |
| 132 | 2670 | 2736 | fn | pub | `pub fn reconcile_selection(state: &mut State, surface: Surface) {` | State, Surface, activity_keys, clamp_scroll, inbox_keys, routine_keys | none | none |
| 133 | 2738 | 2788 | fn | pub | `pub fn clamp_scroll(state: &mut State) {` | State, activity_keys, activity_line, inbox_keys, inbox_line, routine_keys, routine_line | none | none |
| 134 | 2790 | 2805 | fn | pub | `pub fn activity_key(group: &ActivityGroup, row: &ActivityRow) -> ActivityKey {` | ActivityKey | src/view/panes.rs:23,697,710,750 | tests/render_keys.rs |
| 135 | 2807 | 2822 | fn | private | `fn activity_keys(state: &State) -> Vec<ActivityKey> {` | ActivityKey, State, activity_key, filtered_view | none | none |
| 136 | 2824 | 2833 | fn | private | `fn inbox_keys(state: &State) -> Vec<ItemId> {` | ItemId, State, filtered_view | none | none |
| 137 | 2835 | 2844 | fn | private | `fn routine_keys(state: &State) -> Vec<BotId> {` | BotId, State, filtered_view | none | none |
| 138 | 2846 | 2864 | fn | private | `fn activity_line(state: &State, index: usize) -> usize {` | State, filtered_view | none | none |
| 139 | 2866 | 2869 | fn | private | `fn inbox_line(index: usize) -> usize {` | none | none | none |
| 140 | 2871 | 2874 | fn | private | `fn routine_line(index: usize) -> usize {` | none | none | none |
| 141 | 2876 | 2889 | enum | pub | `pub enum ListRow {` | none | none | none |
| 142 | 2891 | 2919 | fn | pub | `pub fn list_rows(overlay: &Overlay) -> Vec<ListRow> {` | ListRow, Overlay | src/view/overlay.rs:223 | none |
| 143 | 2921 | 2942 | fn | pub | `pub fn row_label(overlay: &Overlay, row: ListRow, now: EpochMs) -> String {` | EpochMs, ListRow, Overlay, grant_expiry | src/view/overlay.rs:229 | none |
| 144 | 2944 | 3154 | fn | pub | `pub fn on_overlay_action(state: &mut State, action: Action) -> Vec<Effect> {` | Effect, GRANT_HOURS, Overlay, Scope, State, draft_byte, list_rows, move_range_toward_shown, move_toward_shown, open_grant_confirm, page_view, pick_row, range_shown, reveal_row, row_shown | none | none |
| 145 | 3156 | 3177 | fn | private | `fn pick_row(overlay: &mut Overlay, index: usize) -> Option<(String, Scope)> {` | Overlay, Scope, list_rows | none | none |
| 146 | 3179 | 3182 | fn | private | `fn max_top(layout: &ListLayout) -> usize {` | none | none | none |
| 147 | 3184 | 3192 | fn | private | `fn row_shown(layout: &ListLayout, index: usize, top: usize) -> bool {` | range_shown | none | none |
| 148 | 3194 | 3206 | fn | private | `fn range_shown(layout: &ListLayout, range: (usize, usize), top: usize) -> bool {` | max_top | none | none |
| 149 | 3208 | 3223 | fn | private | `fn reveal_row(state: &mut State, layout: &ListLayout, index: usize) {` | State, max_top | none | none |
| 150 | 3225 | 3249 | fn | private | `fn open_grant_confirm(state: &mut State, overlay: &Overlay, index: usize) {` | Overlay, State, max_top | none | none |
| 151 | 3251 | 3256 | fn | private | `fn move_toward_shown(state: &mut State, layout: &ListLayout, index: usize) {` | State, move_range_toward_shown | none | none |
| 152 | 3258 | 3274 | fn | private | `fn move_range_toward_shown(state: &mut State, layout: &ListLayout, range: (usize, usize)) {` | State, max_top | none | none |
| 153 | 3276 | 3294 | fn | private | `fn page_view(state: &mut State, layout: &ListLayout, down: bool) {` | State, max_top | none | none |
| 154 | 3296 | 3317 | fn | pub | `pub fn reconcile_overlay(state: &mut State) {` | State | none | none |
| 155 | 3319 | 3362 | fn | pub | `pub fn overlay_on_answered(` | AnswerError, AnswerOk, ItemId, State | none | none |
| 156 | 3364 | 3383 | fn | private | `fn overlay_on_paste(state: &mut State, text: &str) {` | State, draft_byte | none | none |
| 157 | 3385 | 3392 | fn | private | `fn removed_notice(count: usize) -> String {` | none | none | none |
| 158 | 3394 | 3402 | fn | pub | `pub fn is_notice(line: &StatusLine) -> bool {` | StatusLine | src/view/footer.rs:169 | none |
| 159 | 3404 | 3465 | fn | pub | `pub fn on_chat_sent(` | BotId, ChatError, ChatOk, Effect, State, StatusLine, is_notice, issue_chat_fetch | none | none |
| 160 | 3467 | 3477 | fn | pub | `pub fn list_conversations(state: &mut State) -> Vec<Effect> {` | Effect, State | none | none |
| 161 | 3479 | 3506 | fn | pub | `pub fn on_conversations_listed(` | BotId, Effect, Read, ReadError, State, StatusLine | none | none |
| 162 | 3508 | 3529 | fn | private | `fn chat_on_paste(state: &mut State, text: &str) {` | State, draft_byte | none | none |
| 163 | 3531 | 3538 | fn | pub | `pub fn chat_width(state: &State) -> usize {` | State | none | none |
| 164 | 3540 | 3549 | fn | pub | `pub fn chat_composer_framed(state: &State) -> bool {` | State | src/view/panes.rs:23,1899 | none |
| 165 | 3551 | 3557 | fn | pub | `pub fn chat_window_rows(state: &State) -> usize {` | State, chat_draft_drawn_rows, chat_window_rows_one_row | src/view/panes.rs:24,1901 | tests/chat/flow.rs |
| 166 | 3559 | 3563 | fn | private | `fn chat_window_rows_one_row(state: &State) -> usize {` | State, chat_composer_framed | none | none |
| 167 | 3565 | 3568 | fn | pub | `pub fn chat_draft_width(state: &State) -> usize {` | State, chat_width | src/view/panes.rs:24,1608,1628 | none |
| 168 | 3570 | 3573 | fn | pub | `pub fn chat_draft_rows(state: &State) -> Vec<String> {` | State, chat_draft_width, wrap_draft | src/view/panes.rs:23,1738 | none |
| 169 | 3575 | 3582 | fn | pub | `pub fn chat_draft_drawn_rows(state: &State) -> usize {` | State, chat_composer_framed, chat_draft_rows, chat_window_rows_one_row | src/view/panes.rs:23,1739,1902 | none |
| 170 | 3584 | 3623 | fn | pub | `pub fn wrap_draft(text: &str, width: usize) -> Vec<String> {` | none | src/view/panes.rs:25,1651,1663 | none |
| 171 | 3625 | 3631 | fn | private | `fn draft_byte(draft: &str, index: usize) -> usize {` | none | none | none |
| 172 | 3633 | 3642 | fn | private | `fn line_start(draft: &str, caret: usize) -> usize {` | none | none | none |
| 173 | 3644 | 3655 | fn | private | `fn line_end(draft: &str, caret: usize) -> usize {` | none | none | none |
| 174 | 3657 | 3672 | fn | pub | `pub fn draft_caret(text: &str, width: usize, caret: usize) -> (usize, usize) {` | draft_rows | src/view/panes.rs:24,1606,1626,1653,1665 | tests/chat/flow.rs |
| 175 | 3674 | 3693 | fn | pub | `pub fn draft_index_at(text: &str, width: usize, row: usize, column: usize) -> usize {` | draft_rows | none | none |
| 176 | 3695 | 3751 | fn | private | `fn draft_rows(text: &str, width: usize) -> Vec<DraftRow> {` | DraftRow | none | none |
| 177 | 3753 | 3764 | fn | pub | `pub fn chat_text_lines(text: &str, width: usize) -> Vec<String> {` | wrap | none | none |
| 178 | 3766 | 3794 | fn | pub | `pub fn wrap(text: &str, width: usize) -> Vec<String> {` | none | src/view/mod.rs:188,194,444,460, src/view/overlay.rs:19,215,217,221,230,245,260,267 | none |
| 179 | 3796 | 3807 | fn | pub | `pub fn elapsed_label(ms: i64) -> String {` | none | src/view/panes.rs:24,1308,1520 | tests/chat/flow.rs |
| 180 | 3809 | 3834 | fn | pub | `pub fn chat_lines(state: &State, width: usize) -> Vec<ChatLine> {` | ChatLine, State, chat_text_lines | none | tests/chat/flow.rs |
| 181 | 3836 | 3847 | fn | private | `fn chat_marker_rows(rows: usize) -> usize {` | none | none | none |
| 182 | 3849 | 3931 | fn | pub | `pub fn chat_window(state: &State, width: usize, rows: usize) -> Vec<ChatLine> {` | ChatLine, State, chat_lines, chat_marker_rows | src/view/panes.rs:24,1956 | tests/chat/flow.rs |
| 183 | 3933 | 3944 | fn | pub | `pub fn chat_max_scroll(state: &State) -> usize {` | State, chat_lines, chat_marker_rows, chat_width, chat_window_rows | none | none |
| 184 | 3946 | 3971 | fn | pub | `pub fn chat_unanswered(state: &State, index: usize) -> bool {` | State | src/view/panes.rs:24,1434,1838 | none |

Item rows: 184 (167 top-level items plus 16 impl methods plus 1 import row).

## Tests

| # | First | Last | Test | Module | Production items exercised |
|---|---|---|---|---|---|
| 1 | 4113 | 4129 | `esc_produces_no_answer_effect` | `tests` | Effect, Msg, Phase, State, apply, update |
| 2 | 4131 | 4219 | `selection_is_a_row_key_per_pane` | `tests` | ActivityKey, BotId, ItemId, PaneView, Payload, Read, Remote, State, Surface, on_fetched |
| 3 | 4221 | 4240 | `stale_generation_is_dropped` | `tests` | Remote, State, Surface, on_fetched |
| 4 | 4242 | 4272 | `answered_issues_no_fetch` | `tests` | AnswerOk, ItemId, Msg, Outcome, Scope, State, update |
| 5 | 4274 | 4328 | `outcome_word_survives_an_older_read` | `tests` | AnswerOk, Effect, ItemId, Remote, Scope, State, Surface, on_answered, on_fetched, refresh |
| 6 | 4330 | 4379 | `refresh_issues_at_most_three_fetches` | `tests` | Effect, Msg, State, Surface, Tab, update |
| 7 | 4381 | 4403 | `in_flight_surface_is_not_fetched_twice` | `tests` | Effect, Msg, State, Surface, Tab, on_fetched, update |
| 8 | 4405 | 4441 | `failed_fetch_keeps_rows` | `tests` | FailKind, PaneState, Read, ReadError, Remote, Source, State, StatusLine, Surface, on_fetched |
| 9 | 4443 | 4488 | `clean_read_clears_only_its_own_line` | `tests` | Payload, Read, Remote, Source, State, StatusLine, Surface, on_fetched |
| 10 | 4490 | 4505 | `quit_arms_return_their_codes` | `tests` | Effect, Msg, State, update |
| 11 | 4507 | 4514 | `paste_does_nothing` | `tests` | Msg, State, update |
| 12 | 4516 | 4580 | `foreign_identity_rows_reach_no_pane` | `tests` | ItemId, Payload, State, Surface, own_identity |
| 13 | 4582 | 4633 | `foreign_item_cannot_be_answered` | `tests` | ItemId, Msg, Payload, Phase, Size, State, Surface, Tab, update |
| 14 | 4635 | 4668 | `unknown_identity_keeps_every_row` | `tests` | Payload, State, Surface, own_identity |
| 15 | 4670 | 4675 | `ui_30_grant_expiry_is_one_hour_after_now` | `tests` | GRANT_HOURS, grant_expiry |
| 16 | 4691 | 4715 | `palette_opens_and_closes` | `on_shell_action` | Effect, Msg, Tab, update |
| 17 | 4717 | 4741 | `select_tab_switches_and_refreshes` | `on_shell_action` | Effect, Msg, Surface, Tab, refresh, update |
| 18 | 4743 | 4771 | `palette_run_takes_the_row_bound_where_it_opened` | `on_shell_action` | ItemId, Msg, Tab, update |
| 19 | 4773 | 4798 | `palette_selection_stays_in_view` | `on_shell_action` | BotId, Msg, Tab, palette_listed, palette_visible, update |
| 20 | 4892 | 4924 | `overlay_locks_after_first_press` | `on_overlay_action` | ItemId, Msg, Phase, Scope, update |
| 21 | 4926 | 5256 | `overlay_transition_table` | `on_overlay_action` | Effect, ItemId, Msg, Overlay, Phase, Scope, update |
| 22 | 5258 | 5332 | `close_while_sending_keeps_the_answer` | `on_overlay_action` | AnswerError, AnswerOk, FailKind, ItemId, Msg, Outcome, Phase, Scope, Source, StatusLine, update |
| 23 | 5334 | 5385 | `outcome_word_stays_until_the_next_poll` | `on_overlay_action` | AnswerOk, Effect, ItemId, Msg, Outcome, Scope, Surface, update |
| 24 | 5387 | 5493 | `overlay_moves_on_refresh_and_reply` | `on_overlay_action` | AnswerError, AnswerOk, FailKind, Phase, refresh, update |
| 25 | 5495 | 5518 | `paste_appends_only_while_typing` | `on_overlay_action` | ItemId, Msg, Phase, update |
| 26 | 5520 | 5564 | `open_item_picks_its_phase` | `on_overlay_action` | AnsweredRow, ItemId, Msg, Outcome, Phase, update |
| 27 | 5601 | 5672 | `ui_30_a_decision_item_with_a_grant_lists_the_grant_as_row_two` | `on_overlay_action` | ListRow, Phase, list_rows, row_label |
| 28 | 5674 | 5705 | `ui_30_picking_the_grant_row_opens_the_confirm_line_and_sends_nothing` | `on_overlay_action` | Effect, ItemId, Msg, Phase, Scope, cond, update |
| 29 | 5707 | 5729 | `ui_30_esc_on_the_confirm_line_goes_back_to_the_grant_row` | `on_overlay_action` | Effect, ItemId, Msg, Phase, Scope, update |
| 30 | 5731 | 5761 | `ui_30_enter_sends_only_while_the_confirm_line_is_shown` | `on_overlay_action` | Effect, ItemId, Msg, Scope, update |
| 31 | 5763 | 5776 | `ui_30_a_gone_item_closes_the_confirm_line` | `on_overlay_action` | Msg, Phase, cond, reconcile_overlay, update |
| 32 | 5820 | 5829 | `context_follows_the_chat_mode` | `on_chat_action` | ChatMode, context_stack |
| 33 | 5831 | 5861 | `enter_types_and_send_hands_off_the_trimmed_draft` | `on_chat_action` | BotId, ChatMode, ChatSending, Effect, Msg, update |
| 34 | 5863 | 5874 | `blank_draft_sends_nothing` | `on_chat_action` | Msg, update |
| 35 | 5876 | 5912 | `history_recalls_and_restores_the_draft` | `on_chat_action` | BotId, ChatOk, Msg, on_chat_sent, update |
| 36 | 5914 | 5951 | `refused_send_puts_the_draft_back` | `on_chat_action` | BotId, ChatError, Effect, FailKind, Msg, Source, StatusLine, on_chat_sent, update |
| 37 | 5953 | 5981 | `appended_send_reads_the_transcript_again` | `on_chat_action` | BotId, ChatOk, Effect, Source, StatusLine, Surface, on_chat_sent |
| 38 | 5983 | 6011 | `picker_moves_and_chooses` | `on_chat_action` | BotId, ChatMode, Effect, Msg, Surface, update |
| 39 | 6013 | 6043 | `first_visit_opens_the_picker_for_four_bots_and_chooses_a_lone_bot` | `on_chat_action` | BotId, ChatMode, Effect, Msg, Size, State, Surface, Tab, update |
| 40 | 6045 | 6059 | `paste_appends_while_typing_and_never_sends` | `on_chat_action` | Msg, update |
| 41 | 6061 | 6084 | `window_drops_whole_messages_and_marks_them` | `on_chat_action` | BotId, ChatLine, ChatSending, chat_width, chat_window, chat_window_rows |
| 42 | 6086 | 6103 | `scroll_clamps_to_the_lines_above_the_window` | `on_chat_action` | Msg, chat_max_scroll, update |
| 43 | 6110 | 6126 | `io_12_send_verb_queues_one_write_and_marks_it_pending` | `verb_tests` | BotId, Effect, State, Verb, send_verb |
| 44 | 6128 | 6157 | `io_12_landed_verb_clears_pending_and_reads_again` | `verb_tests` | AnswerOk, BotId, Effect, Msg, Source, State, StatusLine, Verb, update |
| 45 | 6159 | 6190 | `io_12_refused_verb_draws_its_line_and_reads_nothing` | `verb_tests` | AnswerError, BotId, FailKind, Msg, Source, State, StatusLine, Verb, update |
| 46 | 6212 | 6225 | `io_33_list_reads_the_chosen_bot_once_at_a_time` | `conversation_tests` | BotId, Effect, list_conversations |
| 47 | 6227 | 6255 | `io_33_a_landed_list_is_kept_for_its_bot` | `conversation_tests` | BotId, Msg, Payload, Read, list_conversations, update |
| 48 | 6257 | 6280 | `io_33_a_list_for_another_bot_is_dropped` | `conversation_tests` | BotId, Msg, Payload, Read, list_conversations, update |
| 49 | 6282 | 6308 | `io_33_a_refused_list_draws_its_line` | `conversation_tests` | BotId, FailKind, Read, ReadError, Source, StatusLine, Surface, list_conversations, on_conversations_listed, picker_rows |
| 50 | 6343 | 6371 | `io_33_a_named_conversation_reads_and_sends_by_name` | `named_conversation_tests` | BotId, ChatMode, Effect, Msg, refresh, update |
| 51 | 6373 | 6399 | `io_33_the_bots_own_conversation_reads_as_before` | `named_conversation_tests` | BotId, Effect, Msg, Surface, refresh, update |

Test rows: 51.

## Test helpers

| # | First | Last | Helper | Module | Used by tests | Used by helpers |
|---|---|---|---|---|---|---|
| 1 | 3983 | 3988 | `item` | `tests` | `selection_is_a_row_key_per_pane`, `stale_generation_is_dropped`, `outcome_word_survives_an_older_read`, `in_flight_surface_is_not_fetched_twice`, `failed_fetch_keeps_rows` | `overlay` |
| 2 | 3990 | 3995 | `inbox_read` | `tests` | `selection_is_a_row_key_per_pane`, `stale_generation_is_dropped`, `outcome_word_survives_an_older_read`, `in_flight_surface_is_not_fetched_twice`, `failed_fetch_keeps_rows` | none |
| 3 | 3997 | 4007 | `overlay` | `tests` | `esc_produces_no_answer_effect` | none |
| 4 | 4009 | 4016 | `activity_row` | `tests` | `selection_is_a_row_key_per_pane` | `activity_payload` |
| 5 | 4018 | 4049 | `status_payload` | `tests` | `foreign_identity_rows_reach_no_pane`, `foreign_item_cannot_be_answered`, `unknown_identity_keeps_every_row` | none |
| 6 | 4051 | 4065 | `inbox_payload` | `tests` | `foreign_identity_rows_reach_no_pane`, `foreign_item_cannot_be_answered`, `unknown_identity_keeps_every_row` | none |
| 7 | 4067 | 4084 | `activity_payload` | `tests` | `foreign_identity_rows_reach_no_pane`, `foreign_item_cannot_be_answered`, `unknown_identity_keeps_every_row` | none |
| 8 | 4086 | 4099 | `deliver` | `tests` | `foreign_identity_rows_reach_no_pane`, `foreign_item_cannot_be_answered`, `unknown_identity_keeps_every_row` | none |
| 9 | 4101 | 4104 | `phase_of` | `tests` | `foreign_item_cannot_be_answered` | none |
| 10 | 4106 | 4111 | `answers` | `tests` | `foreign_item_cannot_be_answered` | none |
| 11 | 4682 | 4689 | `state_on` | `on_shell_action` | `palette_opens_and_closes`, `select_tab_switches_and_refreshes`, `palette_run_takes_the_row_bound_where_it_opened`, `palette_selection_stays_in_view` | none |
| 12 | 4805 | 4812 | `state_on_inbox` | `on_overlay_action` | `overlay_locks_after_first_press`, `overlay_transition_table`, `close_while_sending_keeps_the_answer`, `outcome_word_stays_until_the_next_poll`, `paste_appends_only_while_typing`, `open_item_picks_its_phase` | `state_with` |
| 13 | 4814 | 4824 | `item` | `on_overlay_action` | `overlay_locks_after_first_press`, `overlay_transition_table`, `close_while_sending_keeps_the_answer`, `outcome_word_stays_until_the_next_poll`, `overlay_moves_on_refresh_and_reply`, `paste_appends_only_while_typing`, `open_item_picks_its_phase` | `state_with` |
| 14 | 4826 | 4845 | `state_with` | `on_overlay_action` | `overlay_transition_table`, `overlay_moves_on_refresh_and_reply`, `paste_appends_only_while_typing` | none |
| 15 | 4847 | 4857 | `fetched` | `on_overlay_action` | `outcome_word_stays_until_the_next_poll`, `overlay_moves_on_refresh_and_reply` | none |
| 16 | 4859 | 4867 | `answered` | `on_overlay_action` | `overlay_moves_on_refresh_and_reply` | none |
| 17 | 4869 | 4876 | `answer` | `on_overlay_action` | `overlay_locks_after_first_press`, `overlay_transition_table`, `outcome_word_stays_until_the_next_poll` | none |
| 18 | 4878 | 4881 | `phase_of` | `on_overlay_action` | `overlay_locks_after_first_press`, `overlay_transition_table`, `close_while_sending_keeps_the_answer`, `overlay_moves_on_refresh_and_reply`, `paste_appends_only_while_typing`, `open_item_picks_its_phase`, `ui_30_picking_the_grant_row_opens_the_confirm_line_and_sends_nothing`, `ui_30_esc_on_the_confirm_line_goes_back_to_the_grant_row`, `ui_30_a_gone_item_closes_the_confirm_line` | none |
| 19 | 4883 | 4890 | `buffer_of` | `on_overlay_action` | `overlay_transition_table`, `paste_appends_only_while_typing` | none |
| 20 | 5572 | 5585 | `grant_item` | `on_overlay_action` | none | `grant_state` |
| 21 | 5587 | 5599 | `grant_state` | `on_overlay_action` | `ui_30_a_decision_item_with_a_grant_lists_the_grant_as_row_two`, `ui_30_picking_the_grant_row_opens_the_confirm_line_and_sends_nothing`, `ui_30_esc_on_the_confirm_line_goes_back_to_the_grant_row`, `ui_30_enter_sends_only_while_the_confirm_line_is_shown`, `ui_30_a_gone_item_closes_the_confirm_line` | none |
| 22 | 5784 | 5797 | `status_with` | `on_chat_action` | `first_visit_opens_the_picker_for_four_bots_and_chooses_a_lone_bot` | `state_on_chat` |
| 23 | 5799 | 5809 | `state_on_chat` | `on_chat_action` | `context_follows_the_chat_mode`, `enter_types_and_send_hands_off_the_trimmed_draft`, `blank_draft_sends_nothing`, `history_recalls_and_restores_the_draft`, `refused_send_puts_the_draft_back`, `appended_send_reads_the_transcript_again`, `picker_moves_and_chooses`, `paste_appends_while_typing_and_never_sends`, `window_drops_whole_messages_and_marks_them`, `scroll_clamps_to_the_lines_above_the_window` | none |
| 24 | 5811 | 5818 | `message` | `on_chat_action` | `window_drops_whole_messages_and_marks_them`, `scroll_clamps_to_the_lines_above_the_window` | none |
| 25 | 6197 | 6202 | `state_with_hello` | `conversation_tests` | `io_33_list_reads_the_chosen_bot_once_at_a_time`, `io_33_a_landed_list_is_kept_for_its_bot`, `io_33_a_list_for_another_bot_is_dropped`, `io_33_a_refused_list_draws_its_line` | none |
| 26 | 6204 | 6210 | `summary` | `conversation_tests` | `io_33_a_landed_list_is_kept_for_its_bot`, `io_33_a_list_for_another_bot_is_dropped` | none |
| 27 | 6315 | 6325 | `state_on_chat` | `named_conversation_tests` | `io_33_a_named_conversation_reads_and_sends_by_name`, `io_33_the_bots_own_conversation_reads_as_before` | none |
| 28 | 6327 | 6341 | `chat_read` | `named_conversation_tests` | `io_33_a_named_conversation_reads_and_sends_by_name`, `io_33_the_bots_own_conversation_reads_as_before` | none |

Helper rows: 28.

## Coverage check

The Items ranges cover lines 18 to 3973 with no overlap. Every gap between two top-level rows is a single blank line, except two section comment blocks: lines 20 to 22 (`2. TYPES`) and lines 737 to 739 (`3. CORE LOGIC`). Line 18 is the last `use` statement and is covered by the imports row at lines 11 to 18. The last production item ends at line 3971, and lines 3972 to 3973 are a blank line and the `4. TESTS` section comment.

Method rows nest inside their impl block row, so they are excluded from the top-level coverage walk. The 16 method rows sit inside the 10 impl rows and add no gap of their own.

## Test modules

| Module | First | Last |
|---|---|---|
| `tests` | 3977 | 4676 |
| `on_shell_action` | 4678 | 4799 |
| `on_overlay_action` | 4801 | 5777 |
| `on_chat_action` | 5779 | 6104 |
| `verb_tests` | 6106 | 6191 |
| `conversation_tests` | 6193 | 6309 |
| `named_conversation_tests` | 6311 | 6400 |
