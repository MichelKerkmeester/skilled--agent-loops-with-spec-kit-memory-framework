---
title: "bots-tui src/view: the frame drawing modules"
description: "The frame drawing modules of the bots-ui binary: the band split, the header, tab bar, panes, banner, status row, footer and the panels."
trigger_phrases:
  - "bots-tui view frame drawing"
  - "terminal frame bands and panes"
version: 1.0.0.0
---

# bots-tui src/view: the frame drawing modules

---

## 1. OVERVIEW

`view/` owns every cell the bots-ui binary paints. It reads a `State` and an `Options`, and it writes the frame into a ratatui `Frame`. It opens no file, starts no process and changes no state.

`mod.rs` is the entry the rest of the crate calls. `crate::screens::draw` takes the frame, the state and the options, splits the terminal area with `bands` and hands each band to the module that draws it. `app.rs` calls it once per loop pass through `try_draw`. `theme.rs` calls it from its own tests, and `keys.rs` calls `crate::components::footer_keys::labels` to prove every bound key reaches a footer line.

The folder is flat. Each module owns one region of the screen. A region module calls a sibling only for a label or a clip helper, never to draw. `panes.rs` calls `header::age_label`, `header::stale_label` and `banner::inbox_key`, and `overlay.rs` calls `panes::clip`, so a label and a cut are written once and used in both places.

---

## 2. FRAME LAYOUT

`bands` places the regions in a fixed order and gives the body the rows the other regions leave. The row numbers below are for a terminal of height `h`.

```text
row 0            header    the title on the left, the failed, stale or listener flag on the right
row 1            tabs      the tab labels, the active one bracketed
row 2            rule      one horizontal rule across the width
rows 3 .. h-5    body      the active tab's pane, then the overlay, then the command menu, then the help panel
row h-4          banner    the count of items waiting on an answer
row h-3          status    the first stderr line of the newest failure
rows h-2, h-1    footer    the key lines
```

`draw` paints in a different order than the regions stack, so a panel covers what sits under it. It clears the area, draws the header, the tabs, the rule, the status row and the footer, then the pane, then the banner, then the overlay, then the command menu, then the help panel. The pane draws before the command menu and the overlay draws after the pane, so an open panel always wins the body. The help panel draws last, so the keys it lists never sit under another panel.

Below `MIN_COLS` of 24 or `MIN_ROWS` of 8 the shell draws `TOO_SMALL` on a single row and nothing else. A state that has seen no resize draws nothing at all, because the frame before the loop knows its size stays empty.

---

## 3. FILES

| File | What it draws | Key functions and types |
|---|---|---|
| `mod.rs` | The band split, the rule, the command menu, the help panel and the draw order | `draw`, `bands`, `draw_palette`, `draw_help`, `palette_rect`, `palette_confirm_shown`, `window_start`, `Bands`, `MIN_COLS`, `MIN_ROWS`, `TOO_SMALL` |
| `header.rs` | The title row: the bot count, the age of the index and the failed, stale or listener warning on the right | `draw`, `title`, `flag`, `listener_flag`, `age_label`, `stale_label`, `bot_count` |
| `tabs.rs` | The tab bar: the labels in bar order, the active one bracketed and reversed | `draw`, `segments`, `tab_line`, `TABS` |
| `panes.rs` | The body: the Activity, Inbox, Routines and Chat pane bodies, the first-run check page, their detail column and the clip helpers | `draw`, `first_run`, `clip` |
| `banner.rs` | The row above the status row: the count of items waiting on an answer | `draw`, `text`, `open_count`, `inbox_key` |
| `footer.rs` | The status row and the key lines, built from the key table | `draw`, `draw_status`, `labels`, `key_line`, `status_text`, `SEPARATOR` |
| `overlay.rs` | The Approval panel: the item, its options, its grant, the typed line and the phase | `draw`, `content`, `layout`, `view_size`, `field`, `overlay_rect`, `status_text`, `answer_value`, `ListLayout`, `LABEL_WIDTH` |

`panes::draw` is the only draw function in the folder that returns a value. It answers the number of list lines it built, which the pane budget test reads to prove a long payload costs no more than a short one.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Reads | `&State` and `&Options` only. Every module takes the state by shared reference, so no draw can change what the next draw sees. |
| Writes | The ratatui `Frame`. Nothing here writes a file, a socket or a child process. |
| Side effects | None. No module in this folder spawns a process, opens a file, reads an environment variable or starts a thread. |
| Imports | `crate::state`, `crate::model`, `crate::keys`, `crate::theme` and `crate::Options`, plus `ratatui` and `unicode_width`. |
| Shared labels | `panes.rs` calls `header::age_label`, `header::stale_label` and `banner::inbox_key`, and `overlay.rs` calls `header::age_label` and `panes::clip`, so a label and a cut are written once and used in both places. |
| Sanitizing | Every runtime string passes through `theme::printable` before it reaches a cell, so a control character cannot move the cursor. |
| Clipping | `panes::clip` and `clip_spans` cut to a display width and mark the cut, so a wide cell is never split across two cells. |

The folder owns the drawing and nothing else. The key table, the palettes, the glyphs and the payload shapes live in `keys.rs`, `theme.rs` and `model.rs`, and the reducer that fills the state lives in `state.rs`. A change to what a key does belongs there, not here.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test panes
cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test render_keys
```

Expected result: every target prints a `test result: ok` line and cargo exits 0.

All three targets exercise the view. `--lib` runs the unit tests each view file carries in its own `mod tests`, which draw a frame through `TestBackend` and read the cells back. `--test panes` calls `view::bands`, `view::panes::draw` and `view::draw` to compare the drawn pane bodies against the frame fixtures. `--test render_keys` calls `view::draw` and reads `view::TOO_SMALL` to prove the shell draws every bound key and holds its bands at both sizes.

---

## 6. RELATED

- [`../README.md`](../README.md) the binary modules that call the view
- [`../../README.md`](../../README.md) the crate
- [`../../design/README.md`](../../design/README.md) the frame fixtures the drawn frames must match
