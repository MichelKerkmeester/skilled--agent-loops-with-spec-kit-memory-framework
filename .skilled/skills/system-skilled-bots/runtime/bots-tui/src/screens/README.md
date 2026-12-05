---
title: "bots-tui src/screens: what stands where and the order the frame draws in"
description: "The screen layer of the bots-ui terminal: the band split, the draw order, the final ASCII pass, the body that picks the active tab's pane and the four pane screens."
trigger_phrases:
  - "bots-tui screens"
  - "terminal frame draw order"
  - "pane screen"
version: 1.0.0.0
---

# bots-tui src/screens: what stands where and the order the frame draws in

---

## 1. OVERVIEW

`screens/` decides what stands where on the frame and in which order the frame is drawn. It reads a `State` and the `Options`, splits the terminal area into five bands, splits the body beside the bots sidebar, draws each band and hands the main pane to the pane of the active tab. Nothing here holds state, opens a file or starts a process.

`mod.rs` holds the band split, the bots sidebar, the draw order and the ASCII pass. `body.rs` picks the pane of the active tab. `activity.rs`, `inbox.rs`, `routines.rs` and `chat.rs` each build one pane from the parts in `components/`, and each returns the lines it built rather than drawing them.

---

## 2. ARCHITECTURE

The five bands are fixed. The body takes the rows the other four leave, so a frame of height `h` places the bands like this.

```text
band      rows            what draws there
top       row 0           the brand, the four tabs and the bot count or the warning flag
rule      row 1           the rule, heavy under the tab the frame is showing
body      rows 2 .. h-3   the bots sidebar and the pane of the active tab
status    row h-3         the exit hint, the newest failure, the unplaced flag or the working text
footer    rows h-2, h-1   the two key lines
```

The body is `h - 5` rows tall, so the floor of 24 columns by 8 rows still leaves it three rows.

`draw_shell` fixes the order, and that order is not the band order. A later draw covers an earlier one, so the order is the rule that keeps a panel readable.

```text
 1  the top bar
 2  rule
 3  status row
 4  footer key lines
 5  the bots sidebar and its divider
 6  the body's pane
 7  the answer panel, when one is open
 8  the command menu, when one is open
 9  the help panel, when one is open
```

The pane draws before the command menu, so an open menu covers the body. The answer panel draws after the pane, so it covers the body too. The help panel draws last, so the keys it lists never sit under another panel. All three panels draw into the main pane, so a column of bots stays whole and a panel never opens across the divider.

`draw` runs a fixed sequence before any band draws. It clears the whole area, which leaves a band that draws nothing as a blank row. It returns while `state.size` is still `Size::default()`, so the frame before the loop learns its size stays empty. It builds a `Theme` from the `Options`. It draws the one `TOO_SMALL` line and nothing else below `MIN_COLS` of 24 or `MIN_ROWS` of 8. Otherwise it calls `draw_shell`.

`ascii_pass` is the last step, and it runs only when the theme asks for ASCII. It walks every cell of the area and gives each non-ASCII symbol the stand-in `style::ascii::ascii_symbol` holds. A symbol that covered more than one cell leaves a space in each cell to its right, so the row keeps its width. One pass is enough because every stand-in is itself ASCII.

`body.rs` takes the main pane, which is the body less the sidebar and its divider, and returns the number of list lines the pane built. It reads `filtered_view`, so the three list panes draw the lists the tab filter leaves, and a hidden row never draws beside a selection that walked past it. It reads `first_run`, so the three list panes draw the first-run page while the repository holds no bot. It hands the body and the optional composer to `pane_frame::paint`. The caret is allowed only in `ChatMode::Typing` with no answer panel and no command menu open, so a panel never hides a cursor behind itself.

---

## 3. DIRECTORY TREE

```text
src/screens/
├── mod.rs       # the band split, the sidebar, the draw order, the size floor and the ASCII pass
├── body.rs      # picks the pane of the active tab and paints it in the main pane
├── activity.rs  # the activity pane: a caption of counts, the grouped rows and the detail text
├── inbox.rs     # the inbox pane: a caption of counts, the open and expired items and the detail text
├── routines.rs  # the routines pane: a caption of counts, four lines per routine and the detail text
├── chat.rs      # the chat pane: picker, transcript window and composer
└── README.md
```

---

## 4. KEY FILES

| File | Item | What it owns |
|---|---|---|
| `mod.rs` | `draw` | Clears the area, waits for the first size, builds the theme, draws the size floor or the shell and runs the ASCII pass last. |
| `mod.rs` | `draw_shell` | Draws the five shell bands, the bots sidebar and its divider, the body and the three panels in the order above. |
| `mod.rs` | `ascii_pass` | Gives every non-ASCII cell its stand-in and blanks the cells a wide symbol covered. |
| `body.rs` | `draw` | Picks the pane of the active tab, allows the caret and calls `pane_frame::paint` in the main pane, and returns the list line count. |
| `activity.rs` | `activity_pane` | Builds the caption of counts from the groups the tab leaves and picks the loading, error, empty, filter miss, stale or rows body. `activity_body` builds only the lines inside the window, so a payload of thousands of rows costs what a screenful costs. |
| `inbox.rs` | `inbox_pane` | Builds the caption of counts from the open, expired and closed counts and picks the body for the pane state. `EXPIRED_NOTE` is drawn under the items once one of them has expired, and the window counts its two lines. |
| `routines.rs` | `routines_pane` | Builds the caption of counts from the routine count and picks the body for the pane state. Each routine takes `ROUTINE_LINES` display lines, so the selected line is the routine index times four. |
| `chat.rs` | `chat_pane` | Builds the picker rows or the transcript window and the composer, and returns them as a `Body` and an optional `Composer`. |
| `chat.rs` | `chat_line`, `STALE_NOTE` | Turns one `ChatLine` into a line through the scroll marker, the turn, the working line or the stale note. |

A pane screen builds a `Body` and never draws it. `pane_frame::Body` carries the title, the list lines, the detail lines and the `PaneKind` that says how much room the list keeps, and `pane_frame::Composer` carries the draft rows, the caret and the two rules around them.

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Reads | `&State` and `&Options` at the root, a `&State` and a `&Look` in a pane screen, and a `&State` and a `&Theme` in `body.rs`. Every read is shared, so no draw can change what the next draw sees. |
| Writes | The ratatui `Frame` at the root and in `body.rs`, and the lines a pane screen returns. No screen writes a file, a socket or a child process. |
| Sibling calls | A `crate::screens` path appears only in `mod.rs` and `body.rs`. A pane screen calls the parts in `components/` and never another pane screen. |
| Draw calls | Only `mod.rs` calls the shell parts and the three panels, and only `body.rs` calls `pane_frame::paint`. A pane screen returns lines. |
| Imports | The architecture test's row for `screens` allows `model`, `keys`, `state`, `layout`, `text`, `style`, `components`, `screens` and the crate root. The root item it names is `Options`. |
| Look | The look comes from `Theme`, which the root builds from the `Options`. A pane screen receives the resolved `&Look` and never builds one. |
| Text | A runtime string passes `text::printable` before it joins a line. A pane screen that draws a message cuts it with `text::clip` or the shared `clip_spans`. |
| Glyphs | A screen names a sheet glyph and never a stand-in. The ASCII pass is the one place a non-ASCII byte is replaced. |

A change to what a key does belongs in the key table, and a change to what a payload means belongs in the reducer. This folder answers one question only: where a line stands, and in which order it is painted.

---

## 6. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test render_keys
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
```

Expected result: each target prints a `test result: ok` line and cargo exits 0. The pane target holds one ignored timing check, which the operator runs locally.

All three targets exercise this folder. `--test panes` draws the pane bodies and whole frames at both sizes and compares them against the frames the design fixes, and it reads the line count `body::draw` returns to prove a large payload stays inside the body height. `--test render_keys` draws the whole shell at both sizes, proves every bound key reaches a footer line and reads the size floor line. `--lib` runs the unit tests inside `mod.rs`, which draw one frame and read its rows back.

---

## 7. RELATED

- [`../README.md`](../README.md) the binary modules that call the screens
- [`../components/README.md`](../components/README.md) the parts a pane is built from
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../design/README.md`](../../design/README.md) the frame fixtures the pane tests read
