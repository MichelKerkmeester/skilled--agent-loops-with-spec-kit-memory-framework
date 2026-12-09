---
title: "bots-tui src/components: the visual parts of the screen"
description: "The component library of the bots-ui terminal: one visual part per file, plain functions that read a Look and return the lines of one part or draw one band of the frame."
trigger_phrases:
  - "bots-tui component library"
  - "terminal visual parts"
  - "component gallery"
version: 1.0.1.0
---

# bots-tui src/components: the visual parts of the screen

---

## 1. OVERVIEW

`components/` holds every visible part of the bots-ui screen. Each file owns one part, and each part is a plain function that takes a `Look` and either returns the lines it built or draws them into a ratatui `Frame`. The folder reads the state it is handed. It opens no file, starts no process and never reads the clock.

The parts fall into four kinds. A row part builds one line of a list from one payload row. A body part builds the title, list and detail lines of one pane state, wrapped in `pane_frame::Body`. A shell part draws one band of the frame, such as the tab strip or the status bar. A panel part docks to the bottom of the main pane under one bold rule, such as the command menu, the help panel or the answer panel. The bots pane is the one shell part that returns the lines its column is drawn from instead of drawing them.

On a terminal whose look draws surfaces, the parts also give the frame its depth. A part that draws on a plane names it through `Look::on`, one of the raised, selection or ask surfaces, so the roles it asks for resolve against that plane's pair, a pair of six colours: the fill and the five inks chosen against it. The sheet still names a chrome surface and the ask draws through its pair, but no part paints the chrome fill. The tab strip and the status bar draw on the page, and the active tab's chip is their only fill. The surfaces draw only at 256 colours and truecolor, so a 16-colour, mono or `--ascii` frame keeps the page and every part draws as it did. No part names a fill value of its own.

`mod.rs` declares the 36 part files and holds `clip_spans`, the styled cut that the row parts share.

---

## 2. ARCHITECTURE

```text
                   style::sheet::SHEET
                            │
                    style::look::Look
                            │
    state::State ───────────┤
    model::*     ───────────┤
                            ▼
                    one part function
                            │
        ┌───────────────────┴────────────────────┐
        ▼                                        ▼
  Line, Vec<Line>, Body, Composer           a draw call
  a pane screen passes it to paint          over one band or panel
        │                                        │
        ▼                                        ▼
  pane_frame::paint  ────────────────────▶  ratatui Frame
```

A part that returns lines leaves the placement to its caller. `pane_frame::paint` draws the pane title, the list, the detail column or the dock under it and the composer, then sets the terminal cursor on the composer's caret. A part that draws a band is handed one band and a panel part is handed the main pane, so the band split and the sidebar split stay in `screens/` and `layout/`.

The fills are painted by the part that owns the rectangle, not by the lines it returns. `pane_frame::paint` draws each pane's rule with its title, paints the selection band across the list, fills an open ask as one block inside the detail pane's rule, and writes the OSC 8 pair into the cells of a web link. `panel::raise` paints a docked panel's rows on the raised fill. A fill reaches the blanks between a part's runs because a `Paragraph` styles only the cells that hold a glyph.

The look is the only source of a colour, a weight, a border or a glyph. `Look::role` returns the `Style` of a role, `Look::glyph` returns the character a glyph line names, `Look::spacing` returns the column widths and `Look::panel_box` returns the bordered box a frame may draw a panel's rows inside. `Look::on` scopes the look to one surface, so the roles a part asks for resolve against that surface's pair, `Look::surface_style` paints a whole rectangle with its fill, `Look::links` says whether the frame may carry an OSC 8 pair and `Look::banded` says whether the band behind an operator turn draws at this look.

A link is written into the buffer after its paragraph has drawn, because a span drops the escape bytes a cell would need. `text::web_links` names the `http` and `https` runs in one drawn row. `pane_frame::paint` wraps each cell of a run in its own whole OSC 8 pair, so any subset of cells the diff redraws opens and closes on the right target, the pair costs no column and no cell's text changes. The screen draws through `pane_frame::LinkRuns`, a backend wrapper that sends each run of same-target cells in one draw as one open, the bare characters and one close, so a full redraw pays a link's target once per row, not once per cell. The pair is written only for a terminal that named itself in `TERM_PROGRAM` as `Orca`, `iTerm.app`, `WezTerm` or `ghostty`, and only while the frame is neither mono nor `--ascii`. A label in any other scheme draws as plain text.

---

## 3. DIRECTORY TREE

The folder is flat. Every Rust file below holds one part, and `mod.rs` is the root that declares them.

```text
src/components/
├── mod.rs              # the library root and clip_spans, the styled cut the row parts share
├── activity_row.rs     # one activity row: the focus mark, the state marker and three columns
├── chat_status.rs      # the status line under the chat input: the branch, the message count, the keys from 90 columns and what waits on you
├── composer.rs         # the chat composer: draft rows, caret, the rounded frame that names the bot and counts the rows it hides, and the bare row a short body draws
├── detail_block.rs     # the detail text of the selected row, beside a wide list or in the dock a narrow one holds
├── empty_state.rs      # the empty pane lines, the filter miss note and the notes a pane reuses
├── error_body.rs       # the body a pane draws when its first read failed
├── first_run.rs        # the body the three list panes draw while no bot is installed
├── footer_keys.rs      # the status bar: the keys at its left, read from the key table, and the bar end at its right
├── group_heading.rs    # the heading line over a group of activity rows
├── header.rs           # the tab strip: the brand, the four tabs and the read age or a flag at its right edge, on the page with the active tab on its grey chip
├── highlight.rs        # the role each kind of code draws in, and a one-line block helper the gallery draws with
├── health_page.rs      # the health page: the rule it docks under, its title and a block per bot that needs a look, paged
├── help_panel.rs       # the help panel: the bold rule it docks under and the sections of keys it pages
├── inbox_row.rs        # one inbox row: the focus mark, the needs-you gutter and four columns
├── loading.rs          # the body a pane draws before its first read lands
├── markdown.rs         # one rendered line of a reply, each run in the role its meaning names
├── overlay_panel.rs    # the answer panel: the rule it docks under, its scrolling view and the cursor mark
├── palette_confirm.rs  # the confirm rows a menu draws under its entries and the lone line a frame shows without one
├── palette_panel.rs    # the command menu: its rule, title line, filter line, rows and confirm text
├── pane_frame.rs       # one pane's rule and title, list, detail pane, composer, the fills, the OSC 8 cells and the paint call
├── pane_title.rs       # the title a pane carries on its rule: the counts, the filter, the stale age and the chat's bot and message count
├── panel.rs            # the bold rule every docked panel draws, the raised rows under it and the bordered box a frame may still use
├── picker_row.rs       # the chat picker's bot and conversation rows and the note under them
├── routine_row.rs      # one routine's four display lines, the first carrying the focus mark
├── rule.rs             # the thin rounded rule around a pane with its title on the top edge
├── scroll_marker.rs    # the markers naming the messages or the earlier lines a scrolled transcript hides
├── selection_mark.rs   # the selection role patched over the cells a selection covers
├── sidebar.rs          # the bots pane: its count, the tile, the name, the state mark and the newest line of each bot
├── status_line.rs      # the status bar's right end: the exit hint, a toast, the failure, the unplaced flag or a run that just finished
├── status_mark.rs      # the marker glyph one run state draws and the style it draws in
├── tab_bar.rs          # the tab row: its four forms and the columns the active tab's cut-out and underline cover
├── theme_list.rs       # the theme list: its rule, its title and one row per theme, the cursor marked
├── too_small.rs        # the one line drawn below the size floor
├── turn.rs             # one transcript turn: its mark, its text and the muted facts under it, the lines the chat pane raises as one exchange
├── welcome.rs          # the Chat block centred while a conversation holds no turn: its forms and its key lines
├── working_line.rs     # the line a chat turn draws while the bot behind it works
└── README.md
```

---

## 4. KEY FILES

| File | Item | What it owns |
|---|---|---|
| `mod.rs` | `clip_spans` | Cuts styled spans to a display width, keeps each span's style and marks the cut with the sheet ellipsis, so a wide cell is never split. |
| `pane_frame.rs` | `Pane`, `Body`, `Composer` | The three shapes a pane screen passes on. `Pane` names the pane and the verb its loading line shows, `Body` carries the title, the list lines, the detail lines and the `PaneKind` that says where the detail goes, and `Composer` carries the draft rows, the caret, the frame's two edges and the status line under them. |
| `pane_frame.rs` | `paint` | Draws one pane, in the detail column beside a wide list or in the dock under a narrow one, and returns the number of list lines it built, which `screens::body::draw` returns to the pane budget test, so a long payload costs no more than a short one. It draws the pane's rule with its title, lifts a detail page's first line onto the detail pane's rule, paints the selection band, fills an open ask inside the detail pane's rule and writes the OSC 8 link cells. |
| `pane_frame.rs` | `band`, `sheet_rows` | Paints a row that stands on the selection fill across the rectangle's whole width, before its paragraph draws. The fill reaches the row's first and last cell and covers the blanks between spans, and a look that draws no surface paints nothing. |
| `pane_frame.rs` | `link_cells` | Writes one OSC 8 pair into the cells of each `http` or `https` run in a chat reply, a detail page, the detail column or the dock. A look without links writes nothing, so every cell keeps its text, its ink and its fill. |
| `pane_frame.rs` | `LinkRuns` | The backend wrapper the screen draws through. It sends each run of neighbouring same-target link cells in one draw as one open, the bare characters and one close, so a link's bytes grow with its length once per row. |
| `panel.rs` | `raise` | Paints a docked panel's rows, blank rows included, on the raised surface under its rule and returns the rectangle and the look those rows draw with. |
| `header.rs` | `draw_top_bar` | Draws the tab strip on the page with the active tab on its grey chip, the strip's only fill, and the read age or a flag at its right end. A look that draws no surface keeps the row as it was and names the active tab by its weight. |
| `status_mark.rs` | `state_color`, `marker` | A state draws as its glyph in its own colour, never on a chip, at every tier. |
| `welcome.rs` | `welcome_rows` | The welcome block's rows, centred on the open page of the chat pane. |
| `turn.rs` | `text_line`, `meta_line` | The lines of one turn and its facts. The chat pane draws every turn as plain text on the page, a blank row between two exchanges. |
| `composer.rs` | `chat_composer_block` | The composer's rows and caret and, in a tall body, the rounded frame around them, its top edge naming the bot, and the status line under it. The frame grows to six rows and counts the draft rows it hides on its edges. `pane_frame::paint_open` draws it at the foot of the chat pane, on the page. |
| `chat_status.rs` | `status_line` | The line under the chat input: the checkout's branch, the message count, the keys the input takes from 90 columns up and, at the far end, what waits on you. |
| `panel.rs` | `rule_line`, `block` | `rule_line` is the bold rule a docked panel draws across its top row, the one mark that sets it off from the pane above. `block` is the bordered box a frame may still draw a panel's rows inside, and a nonzero `above` or `below` adds a right-aligned count of the rows it hides. |
| `sidebar.rs` | `sidebar_lines`, `sidebar_lines_with_tiles` | The column of bots, two lines per bot in a tall column and one line each in a short one, each name followed by its state mark, the bot the main pane draws on the selection band. |
| `markdown.rs` | `md_spans` | The spans of one rendered reply line: the sheet's list mark in place of the typed marker and each block run in its kind's role while highlighting is on. |
| `highlight.rs` | `token_style`, `code_spans` | `token_style` is the one place a kind of code meets its role, and a rendered reply's block runs reach it through `md_spans`. `code_spans` tokenizes one standalone line by its tag. No screen calls it: the gallery and this file's tests draw with it. |
| `theme_list.rs` | `theme_lines`, `draw_themes` | The theme list's rows and its draw, a window around the cursor on a short body. |
| `health_page.rs` | `row_line`, `draw_health` | The health page's rows in their roles and its draw: a bot's heading in the panel's bold, a listener that is down in the failure role, the calm line in the hint role, and a window of rows under the kept title. |
| `status_mark.rs` | `marker`, `state_color` | The one place a `RunState` becomes a character and the one place it becomes a style, so a state reads the same in every list. |
| `pane_title.rs` | `stale_title`, `filtered_title`, `chat_title` | The titles a pane carries on its rule, with the tab filter, the age of the last good read and the chat conversation's own state. |
| `empty_state.rs` | `ACTIVITY_EMPTY_TITLE`, `ACTIVITY_EMPTY_SENTENCE`, `INBOX_EMPTY_TITLE`, `INBOX_EMPTY_SENTENCE`, `ROUTINES_EMPTY_TITLE`, `ROUTINES_EMPTY_SENTENCE`, `ERROR_NOTE`, `NO_ROW_SELECTED` | The fixed words a pane or the detail column draws when it holds nothing, so one state reads the same in every pane. |
| `first_run.rs` | `first_run_body` | The page the three list panes draw while the repository holds no bot, naming the setup command and the one gap the reader can close. |
| `footer_keys.rs` | `labels`, `bar_line`, `draw` | The labels the status bar draws, in table order and by priority, so a narrow bar keeps the keys that matter and drops whole labels only, and the bar end's words at its right. |

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Inputs | Every part takes a `&Look`, and beside it the payload row, the state, the area or the width it draws from. The one exception is `palette_confirm::draw_confirm_line`, which takes the `Style` the palette already resolved so the panel and its confirm line draw as one. |
| Outputs | A part returns a `Line`, a `Vec<Line>`, a `Body` or a `Composer`, or it draws into the `Frame` it was handed. Nothing here writes a file, a socket or a child process. |
| Look | A colour, a weight, a border and a glyph come from `style::sheet::SHEET` through `Look`. No file here spells one. |
| Surfaces | A part names a plane, never a fill. It draws through `Look::on(surface)` so the roles it asks for resolve against that plane's pair, or paints a whole rectangle with `Look::surface_style`. No part paints the chrome fill, and the ask draws through the chrome pair. The surfaces draw only at 256 colours and truecolor, so a 16-colour, mono or `--ascii` frame keeps the page and every part draws as it did. |
| Chips | A needs-you or failed glyph takes its one-cell chip where the look keeps a background, which is 256 colours and truecolor. At 16 colours, under mono and under `--ascii` the bare glyph draws. |
| No look literal | `tests/architecture.rs` scans every drawing file for a colour, a modifier, a foreground or background call, a border, a padding, a glyph escape and any literal above ASCII. A hit fails the run and names the file and the word. `header.rs` and `footer_keys.rs` build one fixed 16-colour look through `Look::new` so a title and a key line can read a separator with no frame behind them. That is a sheet read and not a literal. |
| No screen call | A part never calls a pane screen. A pane screen calls the parts and `pane_frame::paint`. |
| Imports | The architecture test's row for `components` allows `model`, `keys`, `state`, `layout`, `text`, `style` and `components`, which is the folder itself. A `crate::screens` reference or a crate root item fails, and so does a grouped `use crate::{...}` line or a `super::` in `mod.rs`. |
| Text | Every runtime string passes `text::printable` before it reaches a cell, so a control character cannot move the cursor. |
| Clipping | `text::clip` cuts a plain string and `clip_spans` cuts styled spans. Both walk display cells, so a wide character is never split across two cells and later spans are dropped rather than drawn past the width. |
| Glyphs | A part names a sheet glyph and never a stand-in. The ASCII pass in `screens::draw` replaces a non-ASCII cell at the end of an ASCII frame, so one pass covers every band. |
| Links | `pane_frame` writes the only OSC 8 pair in the folder, and only for an `http` or `https` run in a chat reply, a detail page, the detail column or the dock. The pair needs `TERM_PROGRAM` to be `Orca`, `iTerm.app`, `WezTerm` or `ghostty`, and the frame to be neither mono nor `--ascii`. Any other scheme and any other terminal leave the label as plain text. |

---

## 6. VALIDATION

Run from the repository root. The first command is the gallery.

```bash
cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture
```

Expected result: the run prints each component name, each state name and the drawn rows as ANSI, writes the same frames under the crate's target tmpdir as `<component>.ans` and `<component>.txt`, and ends with `test result: ok. 5 passed`.

The gallery holds four checks:

- `every_component_has_every_state` compares the `STATES` table with the files on disk, so a file without a row, a row without a file, a wrong count and a state drawn twice all fail. The table names 161 states across the 36 component files.
- `every_state_draws` draws each entry into a test terminal a margin larger than its area, so a blank state and a draw that lands outside its area both fail.
- `every_key_reaches_a_cell` moves one line of the style sheet at a time and fails when no drawn state changes, so a key that no part reads is named.
- `gallery_shows_every_component` prints and writes the frames.

The architecture test holds the two rules above.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
```

Expected result: `test result: ok. 6 passed` for the architecture target and a `test result: ok` line for the unit tests each part carries in its own `mod tests`.

---

## 7. RELATED

- [`../README.md`](../README.md) the binary modules that call the library
- [`../screens/README.md`](../screens/README.md) the panes built from these parts
- [`../../design/README.md`](../../design/README.md) the frame fixtures the pane tests read
- [component reference](../../../../assets/screenshots/components/index.md) each part with its inputs, its gallery states and the roles it reads
