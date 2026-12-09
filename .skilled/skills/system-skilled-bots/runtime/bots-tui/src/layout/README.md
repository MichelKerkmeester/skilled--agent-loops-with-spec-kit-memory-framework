---
title: "bots-tui src/layout: where things go on the screen"
description: "The geometry of the bots-ui frame: the three bands, the body split beside the bots pane, a pane's rule, list, detail pane and dock, the answer panel's docked rows and the menu, help panel, health page and theme list docks."
trigger_phrases:
  - "bots-tui layout geometry"
  - "frame bands and pane geometry"
  - "answer panel rows and palette confirm fit"
version: 1.0.1.0
---

# bots-tui src/layout: where things go on the screen

---

## 1. OVERVIEW

`layout/` owns where things go on the screen. A function here takes a rectangle, a state or both and returns a rectangle, a line list, a count or a line range. Nothing in the folder draws a cell, so a component asks where its view is and then draws into it.

`frame.rs` splits the terminal into the three bands the shell uses and splits the body beside the bots pane. `pane.rs` splits a body into the title rows and the list window, gives a list body its detail pane or the four-line dock under it and hands out the blank rows between groups. `chat.rs` measures the chat pane: the display lines of the transcript with the turn marks, the facts lines and the working line among them, the rows the transcript's window, the draft and the composer take, the viewer's sizes and the scroll steps the chat keys move by. `overlay.rs` docks the answer panel to the bottom of the main pane, turns its content into lines, records the line range each list row takes, places the cursor mark and clamps the view to the content. `palette.rs` docks four panels to the bottom of the main pane, each under its own rule: the command menu, the help panel, the health page and the theme list. It gives the menu its entry window and decides whether its confirm line can be read whole, gives the help panel and the health page their rows and the rows each shows at once, sizes the theme list to its title and one row per theme, and returns the rows the pane above keeps while any of them is open. On the Chat tab, where those panels would leave the pane no row above its input, `panels_main` docks them above the input instead. It also maps a click to the menu entry or the theme row under it. `screens::draw_shell` draws the four into that one rectangle in this order, so the help panel lands over the menu and the health page and the theme list over both. The answer panel docks through `overlay.rs`, and the Chat tab's fields dock in `screens/mod.rs` through `overlay::dock`.

The folder holds no style. It names no colour, no weight, no border and no glyph. The sizes it measures with come from `style::metrics`, so the frame, the key logic and the layout read one set of numbers.

---

## 2. DIRECTORY TREE

```text
layout/
├── mod.rs      # declares the five modules
├── frame.rs    # the three bands, the body split and the body rectangle
├── pane.rs     # a pane's geometry by kind and the blank rows between groups
├── overlay.rs  # the answer panel's dock, lines, rows, mark and view
├── palette.rs  # the menu, the help panel, the health page and the theme list, their windows and the confirm line
├── chat.rs     # the transcript's lines, rows, windows and scroll steps, and the viewer's sizes
└── README.md
```

---

## 3. KEY FILES

| File | Key items |
|---|---|
| `mod.rs` | `chat`, `frame`, `overlay`, `palette`, `pane` |
| `frame.rs` | `TOO_SMALL`, `Bands`, `BodySplit`, `bands`, `split_body`, `body_rect` |
| `pane.rs` | `PaneKind`, `Geometry`, `geometry`, `rhythm` |
| `overlay.rs` | `Ink`, `Run`, `ContentLine`, `Content`, `ListLayout`, `rule_rows`, `dock`, `split`, `content`, `ask_shown`, `status_text`, `grant_confirm_text`, `answer_value`, `view_size`, `layout` |
| `palette.rs` | `Menu`, `HelpRow`, `Help`, `HealthPage`, `menu`, `help`, `health`, `health_page_rows`, `themes`, `panels_main`, `above_input`, `chat_input_drawn`, `menu_entry_at`, `theme_row_at`, `pane`, `help_rows`, `palette_window`, `window_start`, `confirm_text`, `confirm_view`, `palette_confirm_shown` |
| `chat.rs` | `TextLine`, `ChatLine`, `ChatScroll`, `viewer_lines`, `viewer_width`, `viewer_rows`, `viewer_max`, `chat_width`, `chat_composer_framed`, `chat_transcript_rows`, `chat_window_rows`, `chat_draft_width`, `chat_draft_rows`, `chat_draft_drawn_rows`, `chat_text_lines`, `chat_turn_lines`, `chat_lines`, `transcript_matches`, `chat_window`, `chat_max_scroll`, `chat_scroll` |

`mod.rs` declares the five modules and holds no code of its own.

### Frame bands

`bands(area)` returns a `Bands` with three rectangles:

| Band | Where it sits |
|---|---|
| `top` | The first row, the tab strip. |
| `body` | Every row between the strip and the status bar, `area.height - CHROME_ROWS` rows tall, and `CHROME_ROWS` is 2. |
| `footer` | The last row, the status bar. |

Every offset goes through saturating arithmetic, so a smaller frame yields empty rectangles and never an underflow. `body_rect(state)` builds a rectangle from the state's size, takes the body band from `bands` and splits it with `split_body`, so the reducer and the frame never disagree about where the pane sits or how wide a line in it is. `TOO_SMALL` is the one line the shell draws when the terminal is below the floor, and its `·` stays inside the sentence because the frame tests compare the drawn row against this text.

`split_body(body, column)` returns a `BodySplit` with the bots column's pane and the region the main panes draw into, rules included. `column` is the column's width, 0 for none. The body keeps `BODY_MARGIN` (1) page column at each side. With no column the main region is the body less those margins. Beside it the column's pane takes `column` columns, its rule included, and the main region starts `PANE_GAP` (1) blank column after it. `State::column_width` gives `SIDEBAR_WIDTH` (30) from `SIDEBAR_FROM` (132) columns up, `COMPACT_COLUMN_WIDTH` (6) from `COMPACT_COLUMN_FROM` (107) to 131, and 0 below, while a status read names a bot. The compact pane's text sits in `pane::compact_inset`, one column in from each side. Inside a region `pane::geometry` draws a rule around each pane from `RULED_FROM_ROWS` (3) rows and splits a list from its detail pane once the region is `DETAIL_FROM` (98) columns wide.

### Pane geometry

`geometry(area, kind)` returns a `Geometry` for one pane, and `kind` says what the body holds:

| `PaneKind` | The body |
|---|---|
| `List` | The rows body of a list tab. |
| `SidebarList` | The rows body of a list tab beside the bots pane. |
| `Chat` | The rows body of the chat tab. |
| `Page` | A body that holds no rows, such as the empty, loading, error, filter-miss and first-run pages. |
| `SidebarPage` | A body that holds no rows beside the bots pane. |

A page and a transcript stand in one pane and never split, so the text starts on the first row inside the pane's top rule and runs to the row above its bottom rule at every width. A list body from `DETAIL_FROM` (98) region columns up, which a 100-column terminal reaches, gives its right-hand half to a detail pane of its own: the list's pane keeps `(area.width - 1) / 2` columns and the detail's pane starts one page column past it, each with the page's first line, the bot and what it does now, lifted onto its rule as the title. A list body narrower than that with at least `DOCK_FROM_ROWS` (28) text rows inside its rules docks its detail inside its own pane instead: the bottom `DOCK_ROWS` (6) text rows take one rule row, `DOCK_LINES` (4) detail lines and a blank row, and the list gives those rows up.

Every pane's text stands two columns inside its rule, the side and one blank. `SidebarList` keeps the fixed `SIDEBAR_LIST` (48) text columns for the list inside its own rule, leaves one page column and gives the rest of the region to the detail pane. `List` from `DETAIL_FROM` splits the region into two halves one page column apart. `SidebarPage` keeps the region's whole width.

In every case `visible` is the number of list lines the pane shows, inside the pane's two rules and above any dock, and `width` is the column count list lines are cut to. `Geometry::docked_rows` is the rows a dock takes, which the list window gives up so the selected row never scrolls under the rule.

`rhythm(heights, rows)` hands out the blank rows between blocks: one entry per block, a blank row after every block but the last, which takes none. The entry count follows the blocks, and neither the heights nor the rows change an entry, so a group heading reads as the start of a section at any pane height.

### Answer panel rows

`dock(main, content_rows)` returns the rectangle the pane above keeps and the panel's own. The panel takes one rule row, the content rows and one blank row when the main pane has 20 rows to spend. It never takes more than the whole pane, and it stands one column in from each side of the pane. Under six rows the pane has no row to spare, so the panel draws no rule row and no blank row and its words keep every row. `split(main, state)` places the state's open panel, and with no panel open the pane keeps every row and the panel's rectangle is empty. `rule_rows(main)` is the one row the rule takes, or none below six rows.

`view_size(state, overlay)` returns the panel's width and the number of content lines its view shows at once. The width is `main.width - PANEL_MARGIN`. The room is every content line while they all fit the pane, and one row short of the pane while they do not, because the marker that counts the hidden lines takes a row of its own.

`status_text(state, overlay)` names the phase as one line: the notice that nothing is written before Enter while a confirm waits, `read the ask first` while the one key that approves without a confirm cannot see the last line of the question, typing, sending, the first line of a refusal or the notice that the item is gone. `grant_confirm_text(state, overlay)` returns the confirm sentence that names the kind, the bot and the grant expiry in the reader's own zone. It returns `None` unless the state asks for a confirm, the item offers no options, the phase is idle or refused and the item carries a grant. `ask_shown(state, overlay)` reports whether the view holds the last line of the question. It measures an idle panel without its status line and any other phase with the status line it draws, such as a refusal's.

`answer_value(buffer, caret, width)` returns the typed line and the caret's display column in that line. The line starts with `> `, and the value is made printable and measured against `width - 2` cells, the mark and its space aside. When the value fits, the whole value is drawn and the column counts from the value's first cell. When the caret sits at the end, the tail of the value is kept. Otherwise the text before the caret keeps its tail and the text after it keeps its head, so an edit in the middle of a long answer stays in view.

`layout(state, overlay)` returns a `ListLayout`:

| Field | What it holds |
|---|---|
| `lines` | Every content line, in draw order, the typed line last. |
| `rows` | The first line and one past the last line of each list row, in row order. |
| `mark` | The content line that carries the cursor mark, when a row is selected. |
| `room` | The content lines the view shows at once. |
| `confirm` | The first line and one past the last line of the grant confirm, while it is open. |

`layout` clamps the first shown line so the view never scrolls past the last full screen. The mark sits on the selected row's first line. When that line has scrolled above the view and the row's last line is still below it, the mark sits on the top line of the view, so a row taller than the view keeps its mark visible.

`content(state, overlay, width, capacity)` returns a `Content`: the same lines as runs that name an ink and never a style, the range the question takes, the range of every list row and of the confirm line and the room the view shows. The private `content_with` tries three shapes and keeps the first that fits the rows the panel has, dropping the head row first and then the blank rows around the question. Content that fits none of them pages through the view.

The private `build` writes the lines in this order:

1. The head row: `Permission needed` for an item that offers no reply and `Question` for one that does, with the bot, the age of the timestamp that matters and the state word where the state is not open beside it on the same row while both fit. An expired item dates itself by `expires_at`, and every other item by `at`.
2. The question, made printable and wrapped, with the same facts beside it once the head row has gone.
3. A blank row, then one line naming the replies a gone item offered, or the numbered reply rows.
4. A blank row, then the grant's confirm sentence while `grant_confirm_text` returns one, then the grant facts naming the kind and the rung, when the item carries a grant.
5. A blank row and the `Re-run: ...` line, when the item carries a rerun.
6. A blank row and the status line, when `status_text` returns one.
7. A blank row and the typed line, while the phase is typing or the buffer is not empty.

A list row wraps its label at the width left after the number column and the indent. Its first line is `  <n>. <text>` and a continuation line is indented to the same column. The row's range is recorded around its lines, so `rows` names exactly where each row starts and ends.

`update/overlay.rs` imports `ListLayout` and calls `layout` to page the list, to tell whether a picked row is in full view and to bring the confirm line into view. `components/overlay_panel.rs` reads `lines`, `mark` and `room` to draw the mark and the rows the view shows.

### The command menu and the help panel

`menu(state, main)` returns a `Menu` at one main pane: the panel's own rectangle, the first entry and the one past the last entry it draws and whether the confirm line stands under them. The menu is as tall as its own content, so it takes its head of four rows, the entries the pane can hold and the confirm line under one blank row, plus one row for the note while the filter matches nothing. It is never taller than the pane it docks to. The confirm line takes its rows before the entries do, because a line the operator cannot read whole must not send, and a line the pane cannot hold is left out rather than cut.

`help(state, main)` returns a `Help`: the panel's own rectangle, every row of the key list and the rows it shows at once. The panel is as tall as its key list, so a list the pane holds whole takes no row the pane above needs.

`health(state, main)` returns a `HealthPage` the same way: the page's own rectangle, every row under its title wrapped to the panel's width, a detail indented under its bot and the fix command deeper still, and the rows it shows at once under the kept title. `health_page_rows` is that wrap, so the scroll counts the rows the page draws.

`pane(state, main)` returns the rows of the main pane the pane above keeps while a panel is open. The answer panel is already taken off the rectangle the caller passes. The command menu, the help panel, the health page and the theme list dock to the bottom of what is left, and the help panel draws over the menu, so the one that starts higher decides where the pane's own rows end.

`help_rows(state, width)` lays the key list out with one section name before the keys it heads and one blank row between two sections. A row holds one key in a cell of `HELP_CELL` (24) columns with its description beside it, or the description on the rows under it where fewer than `HELP_DESCRIPTION_MIN` (16) columns are left beside the cell, so no word is cut.

`window_start(selected, scroll, visible)` returns the first entry the panel draws and moves it only as far as keeps the selection in view. A selection above the window becomes the start and a selection below it lands on the last visible row. A window that holds no row starts at 0. `palette_window(selected, scroll, visible, len)` returns that start and the entry after the last one drawn, clamped to `len`.

`confirm_text(verb, bot, name, labelled)` builds the send sentence `Send bots <verb> -- <bot>? Nothing is sent before Enter or y.` for a bot with no alias, and `Send bots <verb> to <alias> (<id>)? Nothing is sent before Enter or y.` when `name`, the screen's name for the bot, carries one, and prefixes `confirm  ` when the panel draws it. The names are made printable. `chat.rs`'s `rename_line(text, width)` draws the rename prompt's row at one width, keeping the end of the typed text and the caret in view and dropping the keys before the text would shrink under eight cells. `confirm_view(body)` is the body and the two rows under it.

`palette_confirm_shown(state)` reports whether the frame shows the confirm line whole, and the key handler asks it before a send, so a confirm line the operator cannot read whole never sends. `components/palette_panel.rs` reads `Menu.confirm` to decide whether to draw the line under its entries, and `components/palette_confirm.rs` builds the line itself.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Drawing | No file draws a cell, names a widget or takes a `Frame`. A component asks for a rectangle or a line list and draws into it. |
| Style | The only style name is `style::metrics`, for the sizes the frame, the key logic and the layout share. No file names a colour, a weight, a border or a glyph. |
| Imports | The crate modules this folder may name are `ids`, `model`, `state`, `text` and `style`, and the import table in `tests/architecture.rs` narrows `style` to `style::metrics`. From `ratatui` it takes only `layout::Rect`, and `overlay.rs` and `chat.rs` measure text with `unicode_width::UnicodeWidthStr`. |
| State | Every function reads a `&State` or a rectangle and returns a value. Nothing here changes the state. |
| Shared measurement | `update/overlay.rs` imports `layout::overlay::ListLayout` and calls `layout::overlay::layout`, and `update/shell.rs` calls `layout::palette::palette_confirm_shown`. In the other direction `overlay.rs` calls `state::list_rows`, `state::row_label`, `state::grant_expiry` and `state::bot_name_with_id`, and `palette.rs` calls `state::palette_listed`, `state::bot_name_with_id`, `state::theme_choices`, `state::help_groups` and `state::help_key_rows`. The reducer and the frame therefore page and draw from one measurement. |
| Ownership | The row labels and the entry list belong to `state/` and the wrapped lines to `text/`. The colours, the glyphs and the cells belong to `style/` and to the component that draws. |

`overlay.rs` reads the inbox payload through `model::parse_utc`, `InboxItem` and `ItemState`, and it calls `text::age::age_label` for the facts beside the question and `text::age::short_date` for the grant sentence. `text::head_within`, `text::printable` and `text::tail_within` measure the typed line.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes
```

The first command runs the `mod tests` blocks in `frame.rs`, `pane.rs`, `overlay.rs` and `palette.rs` with the rest of the crate's unit tests. The second runs the import table this folder must keep. The third builds states, reads the body band from `bands` and draws the pane bodies through the screens that call this folder. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../text/README.md`](../text/README.md) the string helpers this folder calls
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../design/README.md`](../../design/README.md) the frame fixtures the drawn frames must match
- [`../../tests/README.md`](../../tests/README.md) the integration tests
- [the module layout design](../../../../../../../specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md) the design document for the module layout
