---
title: "bots-tui src/screens: what stands where and the order the frame draws in"
description: "The screen layer of the bots-ui terminal: the band split, the draw order, the last two passes over the frame, the body that picks the active tab's pane and the four pane screens."
trigger_phrases:
  - "bots-tui screens"
  - "terminal frame draw order"
  - "pane screen"
version: 1.0.2.0
---

# bots-tui src/screens: what stands where and the order the frame draws in

---

## 1. OVERVIEW

`screens/` decides what stands where on the frame and in which order the frame is drawn. It reads a `State` and the `Options`, splits the terminal area into three bands, splits the body beside the bots pane, draws each band and hands the main pane to the pane of the active tab. Nothing here holds state, opens a file or starts a process.

`mod.rs` holds the band split, the bots pane, the draw order and the ASCII pass. `body.rs` picks the pane of the active tab. `activity.rs`, `inbox.rs`, `routines.rs` and `chat.rs` each build one pane from the parts in `components/`, and each returns the lines it built rather than drawing them.

---

## 2. ARCHITECTURE

The three bands are fixed. The body takes the rows the other two leave, so a frame of height `h` places the bands like this.

```text
band      rows            what draws there
top       row 0           the tab strip: the brand, the four tabs with the active one on a chip, and the read age or a flag
body      rows 1 .. h-2   the bots column behind one rule at its right edge, and the pane of the active tab: in a rounded rule on a list tab, open on the page on the Chat tab
footer    row h-1         the status bar: the keys at the left, and a toast, the exit hint, a failure or a finished run at the right
```

The body is `h - 2` rows tall. A pane of three rows or more keeps its first and last rows for its rule, or for its caption and a blank row where it stands open. A shorter pane, such as one a docked panel leaves, draws no rule and no caption and keeps every row for its text. So the floor of 24 columns by 8 rows still leaves four text rows.

`draw_shell` fixes the order, and that order is not the band order. A later draw covers an earlier one, so the order is the rule that keeps a panel readable.

```text
 1  the tab strip
 2  the status bar, its right end measured first so the keys take the room it leaves
 3  the bots pane
 4  the body's pane
 5  the answer panel, when one is open
 6  the command menu, when one is open
 7  the help panel, when one is open
 8  the health page, when one is open
 9  the theme list, when one is open
10  the Chat tab's fields panel, when one is open
11  the transcript viewer, when one is open
```

The pane draws before the command menu, so an open menu covers the body. The answer panel draws after the pane, so it covers the body too. The help panel draws over the command menu, so the keys it lists never sit under the menu. The help panel, the health page and the theme list open only from a tab's own keys, `?`, `Alt+S` and `Alt+T`, and none of the three binds the key that opens another, so at most one of them is open at a time and their order among themselves never covers one with another. The fields panel draws after them, and the transcript viewer draws last of all. The answer panel, the command menu, the help panel, the health page, the theme list and the fields panel all draw into the main pane, so a column of bots stays whole and a panel never opens across the gap between the panes. The viewer alone covers the whole body, the bots column included, and its keys take the status bar, because no other key acts while it is open.

`draw` runs a fixed sequence before any band draws. It clears the whole area, which leaves a band that draws nothing as a blank row. It returns while `state.size` is still `Size::default()`, so the frame before the loop learns its size stays empty. It builds a `Theme` from the `Options`. It draws the too-small line alone below `MIN_COLS` of 24 or `MIN_ROWS` of 8, naming the size the terminal has and the floor it needs. Otherwise it calls `draw_shell`.

`ascii_pass` runs only when the theme asks for ASCII. It walks every cell of the area and gives each non-ASCII symbol the stand-in `style::ascii::ascii_symbol` holds. A symbol that covered more than one cell leaves a space in each cell to its right, so the row keeps its width. One pass is enough because every stand-in is itself ASCII.

`skip_covered_columns` is the last step of every frame. It marks the blank column a wide glyph covers as one the frame's diff leaves alone, because a terminal has already carried its cursor past both of the glyph's columns by the time such a blank arrives: written as a cell of its own, the blank and the cell after it land one column to the right and take the character the row holds there. The mark changes no symbol, so no row redraws in full.

`body.rs` takes the main pane, which is the body less the bots pane and the blank column after it, and returns the number of list lines the pane built. It reads `filtered_view`, so the three list panes draw the lists the tab filter leaves, and a hidden row never draws beside a selection that walked past it. It reads `first_run`, so the three list panes draw the first-run page while the repository holds no bot. It hands the body and the optional composer to `pane_frame::paint_open` on the Chat tab and to `pane_frame::paint` on the three list tabs. The caret is allowed only in `ChatMode::Typing` with no answer panel and no command menu open, so a panel never hides a cursor behind itself.

---

## 3. DIRECTORY TREE

```text
src/screens/
├── mod.rs       # the band split, the bots pane, the draw order, the size floor and the last two passes
├── body.rs      # picks the pane of the active tab and paints it in the main pane
├── activity.rs  # the activity pane: a title of counts, the grouped rows and the detail text
├── inbox.rs     # the inbox pane: a title of counts, the open and expired items and the detail text
├── routines.rs  # the routines pane: a title of counts, four lines per routine and the detail text
├── chat.rs      # the chat pane: picker, transcript window and composer
└── README.md
```

---

## 4. KEY FILES

| File | Item | What it owns |
|---|---|---|
| `mod.rs` | `draw` | Clears the area, waits for the first size, builds the theme, draws the size floor or the shell, runs the ASCII pass and marks the covered columns last. |
| `mod.rs` | `draw_shell` | Draws the three shell bands, the bots pane, the body, the six panels and the transcript viewer in the order above. |
| `mod.rs` | `ascii_pass` | Gives every non-ASCII cell its stand-in and blanks the cells a wide symbol covered. |
| `mod.rs` | `skip_covered_columns` | Marks the blank column a wide glyph covers as one the frame's diff skips, so an incremental write cannot shift the rest of the row. |
| `body.rs` | `draw` | Picks the pane of the active tab, allows the caret, calls `pane_frame::paint_open` for the Chat tab or `pane_frame::paint` for a list tab in the main pane, and returns the list line count. |
| `activity.rs` | `activity_pane` | Builds the title of counts from the groups the tab leaves and picks the loading, error, empty, filter miss, stale or rows body. `activity_body` builds only the lines inside the window, so a payload of thousands of rows costs what a screenful costs. |
| `inbox.rs` | `inbox_pane` | Builds the title of counts from the open, expired and closed counts and picks the body for the pane state. `EXPIRED_NOTE` is drawn under the items once one of them has expired, and the window counts its two lines. |
| `routines.rs` | `routines_pane` | Builds the title of counts from the routine count and picks the body for the pane state. Each routine takes `ROUTINE_LINES` display lines, so the selected line is the routine index times four. |
| `chat.rs` | `chat_pane` | Builds the picker rows or the transcript window and the composer, and returns them as a `Body` and an optional `Composer`. |
| `chat.rs` | `chat_line`, `STALE_NOTE` | Turns one `ChatLine` into a line through the scroll marker, the turn, the working line or the stale note. |

A pane screen builds a `Body` and never draws it. `pane_frame::Body` carries the title, the list lines, the detail lines and the `PaneKind` that says how much room the list keeps, and `pane_frame::Composer` carries the draft rows and the caret. In a tall body it also carries the frame's top edge titled with the bot's shown name, its alias when it has one and its id otherwise, its bottom edge and the status line under it.

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Reads | `&State` and `&Options` at the root, a `&State` and a `&Look` in a pane screen, and a `&State` and a `&Theme` in `body.rs`. Every read is shared, so no draw can change what the next draw sees. |
| Writes | The ratatui `Frame` at the root and in `body.rs`, and the lines a pane screen returns. No screen writes a file, a socket or a child process. |
| Sibling calls | A `crate::screens` path appears only in `mod.rs` and `body.rs`. A pane screen calls the parts in `components/` and never another pane screen. |
| Draw calls | Only `mod.rs` calls the shell parts, the six panels and the transcript viewer, and only `body.rs` calls `pane_frame::paint` and `pane_frame::paint_open`. A pane screen returns lines. |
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
