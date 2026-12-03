---
title: "bots-tui src/layout: where things go on the screen"
description: "The geometry of the bots-ui frame: the seven bands, a pane's list window and detail column, the answer panel's measured rows and the palette's rectangle and confirm fit."
trigger_phrases:
  - "bots-tui layout geometry"
  - "frame bands and pane geometry"
  - "answer panel rows and palette confirm fit"
version: 1.0.0.0
---

# bots-tui src/layout: where things go on the screen

---

## 1. OVERVIEW

`layout/` owns where things go on the screen. A function here takes a rectangle, a state or both and returns a rectangle, a line list, a count or a line range. Nothing in the folder draws a cell, so a component asks where its view is and then draws into it.

`frame.rs` splits the terminal into the seven bands the shell uses. `pane.rs` splits a pane body into the title rows and the list window, and on a wide body it adds a rule column and a detail rectangle. `overlay.rs` turns the answer panel's content into lines, records the line range each list row takes, places the cursor mark and clamps the view to the content. `palette.rs` places the command menu, gives the entry window and decides whether the confirm line can be read whole.

The folder holds no style. It names no colour, no weight, no border and no glyph. The sizes it measures with come from `style::metrics`, so the frame, the key logic and the layout read one set of numbers.

---

## 2. DIRECTORY TREE

```text
layout/
├── mod.rs      # declares the four modules
├── frame.rs    # the seven bands and the body rectangle
├── pane.rs     # a pane's list window, rule column and detail rectangle
├── overlay.rs  # the answer panel's lines, rows, mark and view
├── palette.rs  # the palette's rectangle, window and confirm fit
└── README.md
```

---

## 3. KEY FILES

| File | Key items |
|---|---|
| `mod.rs` | `frame`, `overlay`, `palette`, `pane` |
| `frame.rs` | `TOO_SMALL`, `Bands`, `bands`, `body_rect` |
| `pane.rs` | `Geometry`, `geometry` |
| `overlay.rs` | `ListLayout`, `field`, `overlay_rect`, `status_text`, `grant_confirm_text`, `answer_value`, `view_size`, `layout`, `content` |
| `palette.rs` | `ConfirmFit`, `palette_rect`, `palette_inner`, `palette_window`, `window_start`, `confirm_text`, `confirm_view`, `confirm_fit`, `palette_confirm_shown` |

`mod.rs` declares the four modules and holds no code of its own.

### Frame bands

`bands(area)` returns a `Bands` with seven rectangles:

| Band | Where it sits |
|---|---|
| `header` | The first row. |
| `tabs` | The second row. |
| `rule` | The third row. |
| `body` | From the fourth row to the row before the banner, `area.height - CHROME_ROWS` rows tall, and `CHROME_ROWS` is 7. |
| `banner` | One row, four rows above the bottom. |
| `status` | One row, three rows above the bottom. |
| `footer` | The last two rows or every remaining row on a shorter terminal. |

Every offset goes through saturating arithmetic, so a smaller frame yields empty rectangles and never an underflow. `body_rect(state)` builds a rectangle from the state's size and returns the body band from `bands`, so the reducer and the frame never disagree about where the body sits. `TOO_SMALL` is the one line the shell draws when the terminal is below the floor, and its `·` stays inside the sentence because the frame tests compare the drawn row against this text.

### Pane geometry

`geometry(area)` returns a `Geometry` for one pane. From `WIDE` (120 columns) up, the list takes `area.width - DETAIL_BAND` columns, where `DETAIL_BAND` is 48 columns for the detail and the rule in front of it. A single rule column sits in the next cell and the detail takes the rest of the width at the body's full height. Below `WIDE`, the list takes the whole width and `rule` and `detail` are `None`.

In both cases the list starts two rows below the top, under the title and its blank row, and runs to the bottom of the body. `visible` is the number of list lines the pane shows (`area.height - 2`) and `width` is the column count list lines are cut to.

### Answer panel rows

`overlay_rect(body)` returns the panel rectangle. Its width is `body.width - PANEL_MARGIN` capped at `PANEL_MAX_COLS` (100), its height is `body.height` capped at `PROMPT_MAX_ROWS` (17), and it is centred in the body both ways.

`view_size(state)` returns the panel's inner width and the number of content lines it shows at once. The width is `rect.width - 4` for the two border columns and one padding column each side. The height is `rect.height - 3` for the two border rows and the status row.

`field(key, value)` pads the key to `PROMPT_LABEL` (9 columns) and appends the value. `status_text(overlay)` names the phase (ready, typing, sending, the first line of a refusal or the notice that the item is gone) as a `status` field. `grant_confirm_text(state, overlay)` returns the confirm sentence that names the kind, the bot and the grant expiry. It returns `None` unless the state asks for a confirm, the item offers no options, the phase is idle or refused and the item carries a grant.

`answer_value(buffer, caret, width)` returns the typed line and the caret's display column in that line. The line starts with `> `, and the value is made printable and measured against `width - (PROMPT_LABEL + 2)` cells. When the value fits, the whole value is drawn and the column counts from the value's first cell. When the caret sits at the end, the tail of the value is kept. Otherwise the text before the caret keeps its tail and the text after it keeps its head, so an edit in the middle of a long answer stays in view.

`layout(state, overlay)` returns a `ListLayout`:

| Field | What it holds |
|---|---|
| `lines` | Every content line above the status row, in draw order. |
| `rows` | The first line and one past the last line of each list row, in row order. |
| `mark` | The content line that carries the cursor mark, when a row is selected. |
| `room` | The content lines the view shows at once. |
| `confirm` | The first line and one past the last line of the grant confirm, while it is open. |

`layout` clamps the first shown line so the view never scrolls past the last full screen. The mark sits on the selected row's first line. When that line has scrolled above the view and the row's last line is still below it, the mark sits on the top line of the view, so a row taller than the view keeps its mark visible.

`content(state, overlay, width)` returns the same lines and the selected row's start line without applying the scroll.

The private `content_rows` builds the lines in this order:

1. The head line: the bot id, the state word and the age of the timestamp that matters. An expired item uses `expires_at`, and every other item uses `at`.
2. A blank row and the question, made printable and wrapped.
3. A blank row, then one options line for a gone item or the numbered list rows.
4. A blank row and the `grant` field, when the item carries a grant. The field names the kind and the rung.
5. A blank row and the `Re-run: ...` line, when the item carries a rerun.
6. A blank row and the `confirm` field, when `grant_confirm_text` returns a sentence.
7. A blank row and the `answer` field, while the phase is typing or the buffer is not empty.

A list row wraps its label at the width left after the number column and the indent. Its first line is `  <n>. <text>` and a continuation line is indented to the same column. The row's range is recorded around its lines, so `rows` names exactly where each row starts and ends.

`state.rs` imports `ListLayout` and calls `layout` to page the list, to tell whether a picked row is in full view and to bring the confirm line into view. `components/overlay_panel.rs` reads `lines`, `mark` and `room` to draw the mark and the rows the view shows.

### Palette rectangle and confirm fit

`palette_rect(body)` takes the body's full height, gives up `PANEL_MARGIN` columns, caps the width at `PANEL_MAX_COLS` and centres the panel across the body.

`palette_inner(rect)` removes the border and the one-column padding with saturating arithmetic, so it never underflows. The module's test compares it with `Block::bordered().padding(Padding::horizontal(PANEL_PADDING)).inner(rect)` at every size from 0 by 0 to 120 by 40.

`window_start(selected, scroll, visible)` returns the first entry the panel draws and moves it only as far as keeps the selection in view. A selection above the window becomes the start and a selection below it lands on the last visible row. A window that holds no row starts at 0. `palette_window(selected, scroll, visible, len)` returns that start and the entry after the last one drawn, clamped to `len`.

`confirm_text(verb, bot, labelled)` builds the send sentence `Send bots <verb> -- <bot>? Nothing is sent before Enter or y.` and prefixes `confirm  ` when the panel draws it. The bot id is made printable. `confirm_view(body)` is the body and the two rows under it.

`confirm_fit(state, body)` returns `None` when no palette is open or no confirm is set. `Panel` means the inner height holds two rows for the filter line and its blank row, one row per drawn entry, one blank row and the wrapped confirm's own rows. `Compact` means the unlabelled line fits the compact view. `Hidden` means no view shows the line whole.

`palette_confirm_shown(state)` reports `Panel` or `Compact`, and the key handler asks it before a send, so a confirm line the operator cannot read whole never sends. `components/palette_panel.rs` reads `confirm_fit` to choose between the panel and the compact line.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Drawing | No file draws a cell, names a widget or takes a `Frame`. A component asks for a rectangle or a line list and draws into it. |
| Style | The only style name is `style::metrics`, for the sizes the frame, the key logic and the layout share. No file names a colour, a weight, a border or a glyph. |
| Imports | The crate modules this folder may name are `model`, `state`, `text` and `style`, and the import table in `tests/architecture.rs` narrows `style` to `style::metrics`. From `ratatui` it takes only `layout::Rect`, and `overlay.rs` measures text with `unicode_width::UnicodeWidthStr`. |
| State | Every function reads a `&State` or a rectangle and returns a value. Nothing here changes the state. |
| Shared measurement | `state.rs` imports `layout::overlay::ListLayout` and calls `layout::overlay::layout` and `layout::palette::palette_confirm_shown`. In the other direction `overlay.rs` calls `state::wrap`, `state::list_rows`, `state::row_label` and `state::grant_expiry`, and `palette.rs` calls `state::palette_listed`. The reducer and the frame therefore page and draw from one measurement. |
| Ownership | The row labels, the wrapped lines and the entry list belong to the reducer in `state.rs`. The colours, the glyphs and the cells belong to `style/` and to the component that draws. |

`overlay.rs` reads the inbox payload through `model::parse_utc`, `InboxItem` and `ItemState`, and it calls `model::until_label` for the grant sentence and `text::age::age_label` for the head line. `text::head_within`, `text::printable` and `text::tail_within` measure the typed line.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test panes
```

The first command runs the `mod tests` blocks in `frame.rs` and `palette.rs` with the rest of the crate's unit tests. The second runs the import table this folder must keep. The third builds states, reads the body band from `bands` and draws the pane bodies through the screens that call this folder. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../text/README.md`](../text/README.md) the string helpers this folder calls
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../design/README.md`](../../design/README.md) the frame fixtures the drawn frames must match
- [`../../tests/README.md`](../../tests/README.md) the integration tests
- [the module layout design](../../../../../specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md) the design document for the module layout
