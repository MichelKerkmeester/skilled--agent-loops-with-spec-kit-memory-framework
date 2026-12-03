---
title: "bots-tui src/components: the visual parts of the screen"
description: "The component library of the bots-ui terminal: one visual part per file, plain functions that read a Look and return the lines of one part or draw one band of the frame."
trigger_phrases:
  - "bots-tui component library"
  - "terminal visual parts"
  - "component gallery"
version: 1.0.0.0
---

# bots-tui src/components: the visual parts of the screen

---

## 1. OVERVIEW

`components/` holds every visible part of the bots-ui screen. Each file owns one part, and each part is a plain function that takes a `Look` and either returns the lines it built or draws them into a ratatui `Frame`. The folder reads the state it is handed. It opens no file, starts no process and never reads the clock.

The parts fall into four kinds. A row part builds one line of a list from one payload row. A body part builds the title, list and detail lines of one pane state, wrapped in `pane_frame::Body`. A shell part draws one band of the frame, such as the header row or the tab bar. A panel part draws a bordered box over the body, such as the command menu or the answer panel.

`mod.rs` declares the 29 part files and holds `clip_spans`, the styled cut that the row parts share.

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

A part that returns lines leaves the placement to its caller. `pane_frame::paint` draws the pane title, the list, the divider, the detail column and the composer, and it sets the terminal cursor on the composer's caret. A shell part or a panel part is handed one `Rect` and draws inside it, so the band split stays in `screens/` and `layout/`.

The look is the only source of a colour, a weight, a border or a glyph. `Look::role` returns the `Style` of a role, `Look::glyph` returns the character a glyph line names, `Look::spacing` returns the column widths and `Look::panel_box` returns the bordered box a panel starts from.

---

## 3. DIRECTORY TREE

The folder is flat. Every Rust file below holds one part, and `mod.rs` is the root that declares them.

```text
src/components/
├── mod.rs              # the library root and clip_spans, the styled cut the row parts share
├── activity_row.rs     # one activity row: the focus mark, the state marker and three columns
├── banner.rs           # the row above the status row, counting the items waiting on an answer
├── composer.rs         # the chat draft box: prompt, wrapped rows, caret and the two rules
├── detail_block.rs     # the detail column of the selected activity row, item, routine or turn
├── empty_state.rs      # the empty pane lines, the filter miss note and the notes a pane reuses
├── error_body.rs       # the body a pane draws when its first read failed
├── first_run.rs        # the body the three list panes draw while no bot is installed
├── footer_keys.rs      # the two key lines under the body, read from the key table
├── group_heading.rs    # the heading line over a group of activity rows
├── header.rs           # the title row, the index age and the failed, stale or listener flag
├── help_panel.rs       # the help panel, its border naming the tab and the hidden row counts
├── inbox_row.rs        # one inbox row: the focus mark, the needs-you gutter and four columns
├── loading.rs          # the body a pane draws before its first read lands
├── overlay_panel.rs    # the answer panel: frame, scrolling view, cursor mark and status row
├── palette_confirm.rs  # the confirm line a short panel cannot hold whole
├── palette_panel.rs    # the command menu: filter line, rows, border position and confirm text
├── pane_frame.rs       # one pane's title, list, detail column, composer and paint call
├── pane_title.rs       # the stale title, the filtered title and the chat title
├── panel.rs            # the bordered box every panel shares, with its hidden row counts
├── picker_row.rs       # the chat picker's bot and conversation rows and the note under them
├── routine_row.rs      # one routine's four display lines, the first carrying the focus mark
├── rule.rs             # the rule under the tab bar
├── scroll_marker.rs    # the markers naming the messages a scrolled transcript hides
├── status_line.rs      # the status row: the exit hint, the newest failure or the working count
├── status_mark.rs      # the marker glyph one run state draws and the style it draws in
├── tab_bar.rs          # the tab bar, the active tab bracketed and the bar shortened from the left
├── too_small.rs        # the one line drawn below the size floor
├── turn.rs             # one transcript turn: its label line and its text line
├── working_line.rs     # the line a chat turn draws while the bot behind it works
└── README.md
```

---

## 4. KEY FILES

| File | Item | What it owns |
|---|---|---|
| `mod.rs` | `clip_spans` | Cuts styled spans to a display width, keeps each span's style and marks the cut with the sheet ellipsis, so a wide cell is never split. |
| `pane_frame.rs` | `Pane`, `Body`, `Composer` | The three shapes a pane screen passes on. `Pane` names the pane and the verb its loading line shows, `Body` carries the title, list and detail lines, `Composer` carries the draft rows, the caret and the two rules. |
| `pane_frame.rs` | `paint` | Draws one pane and returns the number of list lines it built, which `screens::body::draw` returns to the pane budget test, so a long payload costs no more than a short one. |
| `panel.rs` | `block` | The bordered box a panel draws its rows inside. A nonzero `above` or `below` adds a right-aligned count of the rows the panel hides. |
| `status_mark.rs` | `marker`, `state_color` | The one place a `RunState` becomes a character and the one place it becomes a style, so a state reads the same in every list. |
| `pane_title.rs` | `stale_title`, `filtered_title`, `chat_title` | The titles a pane draws, with the tab filter, the age of the last good read and the chat conversation's own state. |
| `empty_state.rs` | `ROUTINE_EMPTY_LINES`, `ACTIVITY_EMPTY_LINES`, `INBOX_EMPTY_LINES`, `ERROR_NOTE`, `NO_ROW_SELECTED` | The fixed lines a pane or the detail column draws when it holds nothing, so one state reads the same in every pane. |
| `first_run.rs` | `title`, `first_run_body` | The page the three list panes draw while the repository holds no bot, naming the setup command and the one gap the reader can close. |
| `footer_keys.rs` | `labels`, `key_line` | The labels a footer line draws, in table order and by priority, so a narrow row keeps the keys that matter and drops whole labels only. |

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Inputs | Every part takes a `&Look`, and beside it the payload row, the state, the area or the width it draws from. The one exception is `palette_confirm::draw_confirm_line`, which takes the `Style` the palette already resolved so the panel and its confirm line draw as one. |
| Outputs | A part returns a `Line`, a `Vec<Line>`, a `Body` or a `Composer`, or it draws into the `Frame` it was handed. Nothing here writes a file, a socket or a child process. |
| Look | A colour, a weight, a border and a glyph come from `style::sheet::SHEET` through `Look`. No file here spells one. |
| No look literal | `tests/architecture.rs` scans every drawing file for a colour, a modifier, a foreground or background call, a border, a padding, a glyph escape and any literal above ASCII. A hit fails the run and names the file and the word. `header.rs` and `footer_keys.rs` build one fixed 16-colour look through `Look::new` so a title and a key line can read a separator with no frame behind them. That is a sheet read and not a literal. |
| No screen call | A part never calls a pane screen. A pane screen calls the parts and `pane_frame::paint`. |
| Imports | The architecture test's row for `components` allows `model`, `keys`, `state`, `layout`, `text`, `style` and `components`, which is the folder itself. A `crate::screens` reference or a crate root item fails, and so does a grouped `use crate::{...}` line or a `super::` in `mod.rs`. |
| Text | Every runtime string passes `text::printable` before it reaches a cell, so a control character cannot move the cursor. |
| Clipping | `text::clip` cuts a plain string and `clip_spans` cuts styled spans. Both walk display cells, so a wide character is never split across two cells and later spans are dropped rather than drawn past the width. |
| Glyphs | A part names a sheet glyph and never a stand-in. The ASCII pass in `screens::draw` replaces a non-ASCII cell at the end of an ASCII frame, so one pass covers every band. |

---

## 6. VALIDATION

Run from the repository root. The first command is the gallery.

```bash
cargo test -q --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery -- --nocapture
```

Expected result: the run prints each component name, each state name and the drawn rows as ANSI, writes the same frames under the crate's target tmpdir as `<component>.ans` and `<component>.txt`, and ends with `test result: ok. 4 passed`.

The gallery holds four checks:

- `every_component_has_every_state` compares the `STATES` table with the files on disk, so a file without a row, a row without a file, a wrong count and a state drawn twice all fail. The table names 122 states across the 29 files.
- `every_state_draws` draws each entry into a test terminal a margin larger than its area, so a blank state and a draw that lands outside its area both fail.
- `every_key_reaches_a_cell` moves one line of the style sheet at a time and fails when no drawn state changes, so a key that no part reads is named.
- `gallery_shows_every_component` prints and writes the frames.

The architecture test holds the two rules above.

```bash
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --lib
```

Expected result: `test result: ok. 4 passed` for the architecture target and a `test result: ok` line for the unit tests each part carries in its own `mod tests`.

---

## 7. RELATED

- [`../README.md`](../README.md) the binary modules that call the library
- [`../screens/README.md`](../screens/README.md) the panes built from these parts
- [`../../design/README.md`](../../design/README.md) the frame fixtures the pane tests read
- [component reference](../../../../skills/system-skilled-bots/assets/screenshots/components/index.md) each part with its inputs, its gallery states and the roles it reads
