# Iteration 1: RQ1 — the app's full component inventory

## Focus

RQ1: read every file of `.skilled/crates/bots-tui/src` plus its READMEs, design documents and tests folder, and enumerate every visual part the app draws today with its draw site, inputs, states and every style decision located by file and line. Also count where a style or layout number is decided outside `theme.rs`, and record which modules import which. This is the base every later option ranking rests on, so it runs first.

## Actions Taken

1. `wc -l` over `src/*.rs` and `src/view/*.rs` to size the surface, plus `find` for the crate tree and `cat Cargo.toml` for the fixed dependency set.
2. `grep -n` for every `pub fn`/`fn` in `src/view/*.rs` to get the draw-function map with line numbers.
3. `grep -c` per file for `Style::`, `Color::`, `Modifier::`, `Block::`, `BorderType`, `Padding`, `Span::`, `Line::`, `Paragraph` to count style constructs per module.
4. `grep -n` for `Style::|Modifier::|Block::|Padding|BorderType|.borders(` across `src/view/*.rs` to locate each style decision.
5. `grep -n` for `^use crate::|^use super::|^pub use |^mod |^pub mod ` in all 18 source files to build the import graph.
6. `grep -n` for `^const |^pub const ` across view, state, keys, terminal and lib to find the named layout constants.
7. `sed -n` reads of `src/view/mod.rs:60-140`, `:214-350`, `:350-505`, `src/view/panes.rs:283-430`, `:503-530`, `:741-800` for the band split, the shell draw order, the palette, the help panel, the pane geometry and the activity row.
8. `grep -n` over `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/inventory.md` to reuse child 008's already-derived 87-row screen inventory.
9. `grep -n` for headings in `src/README.md`, `src/view/README.md`, `design/README.md` and a `sed` read of `src/README.md:22-70` for the documented architecture and import direction.

## Findings

1. The frame is split into exactly seven bands by one function, `bands(area)` at `src/view/mod.rs:81`, which returns `header` (row 0), `tabs` (row 1), `rule` (row 2), `body` (rows 3..h-4), `banner` (row h-4), `status` (row h-3) and `footer` (rows h-2..h). The band heights are literal integers `1`, `1`, `1`, `h.saturating_sub(7)`, `1`, `1`, `h.min(2)` at `src/view/mod.rs:84-110`, so the whole vertical layout is seven hard-coded numbers in one function. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81]

2. The draw order is fixed in `draw_shell` at `src/view/mod.rs:234`: header, tabs, rule, status, footer, panes, banner, overlay, palette, help. The comment at `src/view/mod.rs:245` states the pane draws before the palette so an open palette covers the body, and `src/view/mod.rs:249` states the overlay draws after the pane so it covers the body. Z-order is therefore positional in one function, not a property of any component. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:234]

3. `theme.rs` holds only 26 colour constants (13 in `SYSTEM` at `src/theme.rs:21` and 13 in `MONO` at `src/theme.rs:38`), 8 glyph pairs in `GLYPHS` at `src/theme.rs:55`, and three symbol accessors: `marker` at `src/theme.rs:176`, `focus_mark` at `src/theme.rs:181`, `rule` at `src/theme.rs:190`. It holds no border, padding, width, alignment, weight or truncation decision at all. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]

4. 46 style or layout decision sites sit outside `theme.rs`, spread over seven files: `src/view/panes.rs` 20, `src/view/mod.rs` 12, `src/view/overlay.rs` 4, `src/view/tabs.rs` 4, `src/view/header.rs` 3, `src/view/footer.rs` 2, `src/view/banner.rs` 1. Every one of them is a `Style::default().fg(...)`, a `Modifier::REVERSED`/`DIM`, a `Block::bordered()`, a `Padding::horizontal(1)` or an `Alignment::Right`. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:751]

5. The named layout constants that do exist are scattered across four modules rather than one: `MIN_COLS = 24` and `MIN_ROWS = 8` at `src/view/mod.rs:34` and `:37`, `TOO_SMALL` at `src/view/mod.rs:40`, `LABEL_WIDTH = 9` at `src/view/overlay.rs:28`, `MARK = "❯ "` at `src/view/overlay.rs:31`, `WIDE = 120` at `src/view/panes.rs:36`, `DETAIL_BAND = 48` at `src/view/panes.rs:39`, `DETAIL_WIDTH = 47` at `src/view/panes.rs:42`, `ROUTINE_LINES = 4` at `src/view/panes.rs:48`, `SEPARATOR = " · "` at `src/view/footer.rs:27`, `SHELL_SPLIT = 10` at `src/keys.rs:950`, `GRANT_HOURS = 1` at `src/state.rs:30`, `CONTRACT = 1` at `src/lib.rs:43`. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]

6. The component inventory, with the draw site of each part, is: header row (`header::draw`, `src/view/header.rs:121`); header flag (`src/view/mod.rs:288`); tab bar (`tabs::draw`, `src/view/tabs.rs:48`); the horizontal rule (`src/view/mod.rs:239`); the too-small line (`src/view/mod.rs:223`); the pane title (`src/view/panes.rs:365`); the pane list body (`src/view/panes.rs:369`); the wide-mode column rule (`src/view/panes.rs:371`); the detail column (`src/view/panes.rs:381`); the composer frame, lines and caret (`src/view/panes.rs:384-425`); the activity row (`activity_row_line`, `src/view/panes.rs:741`); the activity detail block (`activity_detail`, `src/view/panes.rs:781`); the inbox row (`inbox_row_line`, `src/view/panes.rs:940`); the inbox detail block (`inbox_detail`, `src/view/panes.rs:981`); the routine row (`routine_line`, `src/view/panes.rs:1064`); the routines detail block (`routines_detail`, `src/view/panes.rs:1096`); the chat picker row (`chat_picker_row`, `src/view/panes.rs:1321`); the chat picker conversation row (`src/view/panes.rs:1339`); the chat turn (`chat_line`, `src/view/panes.rs:1476`); the chat label (`chat_label`, `src/view/panes.rs:1421`); the newer-marker (`newer_marker`, `src/view/panes.rs:1538`); the chat hint (`chat_hint`, `src/view/panes.rs:1555`); the chat composer (`chat_composer`, `src/view/panes.rs:1571`); the bare composer (`chat_bare_composer`, `src/view/panes.rs:1641`); the chat rule (`chat_rule`, `src/view/panes.rs:1688`); the composer block (`chat_composer_block`, `src/view/panes.rs:1725`); the chat detail (`chat_detail`, `src/view/panes.rs:1777`); the empty-state body (`activity_empty_body` `src/view/panes.rs:570`, `inbox_empty_body` `:885`, `routines_empty_body` `:1223`); the first-run body (`src/view/panes.rs:590`); the loading body (`src/view/panes.rs:428`); the error body (`src/view/panes.rs:441`); the filter-miss body (`src/view/panes.rs:481`); the banner (`banner::draw`, `src/view/banner.rs:74`); the status row (`footer::draw_status`, `src/view/footer.rs:202`); the key-line footer (`footer::draw`, `src/view/footer.rs:186`); the overlay panel (`overlay::draw`, `src/view/overlay.rs:320`); the overlay mark line (`mark_line`, `src/view/overlay.rs:293`); the overlay head (`head`, `src/view/overlay.rs:301`); the overlay status line (`src/view/overlay.rs:392`); the command menu panel (`draw_palette`, `src/view/mod.rs:368`); the palette confirm line (`draw_confirm_line`, `src/view/mod.rs:455`); the help panel (`draw_help`, `src/view/mod.rs:468`). [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:741]

7. Every one of those parts is drawn from a `Body`/`Line`/`Span` value built by a plain function that takes `&State` and `&Theme` and returns owned text. There is no component type, no trait, no builder and no registry: the only shared vocabulary is `ratatui::text::{Line, Span}` and `ratatui::widgets::{Paragraph, Block, Clear}`. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:324]

8. The selection style is duplicated rather than shared. `Modifier::REVERSED` is applied at `src/view/mod.rs:321` (tab bar), `src/view/mod.rs:428` (palette row), `src/view/tabs.rs:57` (tab bar again, the non-shortened path), `src/view/panes.rs:755-756` (activity row), `src/view/panes.rs:950` (inbox row), `src/view/panes.rs:958` (inbox gutter), `src/view/panes.rs:1077` (routine row), `src/view/panes.rs:1328` and `:1351` (chat picker rows). Nine sites decide "selected looks like this" independently. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:755]

9. The focus mark is decided in `theme.rs` (`focus_mark()` at `src/theme.rs:181`) but the *width* it occupies is decided at each call site: `format!("{} ", theme.focus_mark())` at `src/view/panes.rs:759` and `"  ".to_string()` as its two-column fallback at `src/view/panes.rs:761`, and `"{} {:<9}{}"` at `src/view/mod.rs:424` with `"  {:<9}{}"` at `src/view/mod.rs:434`. The mark and its blank twin are therefore two literals per site. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:759]

10. Column widths are literal numbers inside format strings, not named constants: `pad(&printable(&row.bot_id), 17)` and `pad(&state_word(row), 12)` at `src/view/panes.rs:765-766`, `{:<9}` twice at `src/view/mod.rs:424` and `:434`, and `LABEL_WIDTH = 9` at `src/view/overlay.rs:28` which is the same 9 decided a second time. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:765]

11. Truncation is one shared helper, `clip` at `src/view/panes.rs:172` and `clip_spans` at `src/view/panes.rs:200`, plus `tail` at `src/view/panes.rs:1275`, `head_within` at `src/view/overlay.rs:131` and `tail_within` at `src/view/overlay.rs:146`. The ellipsis glyph is chosen per call site from `theme.ascii` (`"..."` vs `"…"`) at `src/view/panes.rs:429`, `:1300`, `:1540` and `src/view/mod.rs:365`, so the truncation marker is not in the glyph table. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:172]

12. The module import graph has two cycles. `state.rs` imports `crate::keys::{self, Action, Cond, Context, ExitKey, FooterLine, Key}` at `src/state.rs:13` while `keys.rs` imports `crate::state::Tab` at `src/keys.rs:11`. `state.rs` also imports `crate::view::overlay::ListLayout` at `src/state.rs:18`, so state depends on view. [SOURCE: .skilled/crates/bots-tui/src/state.rs:18]

13. The view modules import each other: `src/view/panes.rs:29` imports `crate::view::{banner, header, window_start}` and `src/view/overlay.rs:21` imports `crate::view::{header, panes}`. `src/view/mod.rs:7-12` declares the six submodules. `src/README.md:44` documents this as deliberate: "The reducer needs the prompt's list layout from `view/overlay.rs` (`ListLayout` and `layout`) to tell whether a picked row is in full view and to page the list, so `state.rs` and `view/` import each other." [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:21]

14. Child 008 already derived an 87-row screen inventory (`B01`-`B87`) that names every UI state, how it is reached, its size, and the source line that draws it, and every row is marked shot `yes` except one `unreachable`. That table is a ready-made fixture list for a component gallery, so a gallery does not need a new state enumeration. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/inventory.md:20]

15. The crate's dependency set is fixed at six entries: `ratatui 0.30`, `crossterm 0.29`, `serde 1` with `derive`, `serde_json 1`, `unicode-width 0.2`, `libc 0.2`. `serde_json` is already a dependency, so a style file in JSON needs no new parser. [SOURCE: .skilled/crates/bots-tui/Cargo.toml:16]

16. The tests folder holds eight integration test files (`answer_flow.rs`, `chat.rs`, `cli_client.rs`, `end_to_end.rs`, `panes.rs`, `pty_smoke.rs`, `render_keys.rs`) plus `tests/README.md`, and `design/` holds `mockups.md`, `chat-mockups.md` and `README.md` describing the frame fixtures the tests read. [SOURCE: .skilled/crates/bots-tui/tests/README.md:1]

## Ruled Out

- Reading whole source files with `cat` to build the inventory: the files are up to 6400 lines and the output was truncated twice, so the inventory was built from `grep -n` line maps plus targeted `sed` ranges instead. This worked and is the approach later iterations should reuse.
- Treating `theme.rs` as the style home: it holds colours and glyphs only, so a "move the style numbers into theme.rs" framing would have missed 46 decision sites in seven other files.

## Dead Ends

- Looking for an existing component abstraction to extend: there is none. No trait, no `Component` type, no registry, no builder. Any component library is new construction, not a refactor of an existing seam.
- Looking for a single layout-constant module: the 13 named constants are spread over five modules, so there is no one place to extend.

## Edge Cases

- Ambiguous input: RQ1 asks for "every style decision ... with the file and line of each decision". A `Style::default().fg(colors.text)` that resolves through `theme.colors()` is both a call site and a theme decision. Selected interpretation: the call site is recorded as the decision site and the palette entry it reads is named separately, so neither is double-counted.
- Contradictory evidence: none. `src/README.md:44` and the import lines agree that `state.rs` and `view/` import each other.
- Missing dependencies: none. Every file named in RQ1 exists.
- Partial success: none. All 18 source files, three READMEs, three design documents and the tests listing were read or line-mapped.

## Sources Consulted

- `.skilled/crates/bots-tui/Cargo.toml:16`
- `.skilled/crates/bots-tui/src/theme.rs:21`, `:38`, `:55`, `:176`, `:181`, `:190`
- `.skilled/crates/bots-tui/src/view/mod.rs:34`, `:37`, `:40`, `:81`, `:84-110`, `:234`, `:239`, `:245`, `:249`, `:288`, `:321`, `:368`, `:424`, `:428`, `:434`, `:455`, `:468`
- `.skilled/crates/bots-tui/src/view/header.rs:121`
- `.skilled/crates/bots-tui/src/view/tabs.rs:48`, `:57`
- `.skilled/crates/bots-tui/src/view/banner.rs:74`
- `.skilled/crates/bots-tui/src/view/footer.rs:27`, `:186`, `:202`
- `.skilled/crates/bots-tui/src/view/panes.rs:29`, `:36`, `:39`, `:42`, `:48`, `:172`, `:200`, `:283`, `:324`, `:365`, `:369`, `:371`, `:381`, `:384-425`, `:428`, `:441`, `:481`, `:503`, `:570`, `:590`, `:741`, `:755`, `:759`, `:765`, `:781`, `:885`, `:940`, `:981`, `:1064`, `:1096`, `:1223`, `:1275`, `:1321`, `:1339`, `:1421`, `:1476`, `:1538`, `:1555`, `:1571`, `:1641`, `:1688`, `:1725`, `:1777`
- `.skilled/crates/bots-tui/src/view/overlay.rs:21`, `:28`, `:31`, `:131`, `:146`, `:293`, `:301`, `:320`, `:392`
- `.skilled/crates/bots-tui/src/state.rs:13`, `:18`, `:30`
- `.skilled/crates/bots-tui/src/keys.rs:11`, `:950`
- `.skilled/crates/bots-tui/src/lib.rs:43`
- `.skilled/crates/bots-tui/src/README.md:22-70`
- `.skilled/crates/bots-tui/src/view/README.md:24`
- `.skilled/crates/bots-tui/design/README.md:26`
- `.skilled/crates/bots-tui/tests/README.md:1`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/inventory.md:20`

## Assessment

- New information ratio: 1.0
- Questions addressed: RQ1 (component inventory, style-decision count outside theme.rs, module imports)
- Questions answered: RQ1

## Reflection

- What worked and why: `grep -n` line maps plus targeted `sed` ranges produced a complete inventory from an 18,706-line crate in nine calls. The line map is the durable artifact; the file bodies are not needed once the map exists.
- What did not work and why: `cat` on `theme.rs` and on the whole `src` tree overflowed the output budget twice and lost the middle of the file. The root cause is that the tool truncates at 16,000 characters, so any read must be pre-sliced.
- What I would do differently: start from child 008's `inventory.md` first, because it already carries 87 rows with source lines, and use the source greps only to fill the style-decision column it does not have.

## Recommended Next Focus

RQ2: how the context repos and the named outside projects organise styling, named components, component galleries and folder layout. Read `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui` and `specs/system-skilled-bots/context/orca-main` first, because they are the two ratatui-adjacent references on disk, then the remaining context repos, then the outside projects by URL.
