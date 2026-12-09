---
title: "bots-tui src/keys: the key table of the bots-ui screen"
description: "Every row the screen binds, the context it binds in and the conditions that gate it, the order a press resolves in, the labels the status bar and the help panel read and the mouse labels the help panel lists."
trigger_phrases:
  - "bots-tui key table"
  - "key rows, contexts and conditions"
  - "command menu entries and key labels"
version: 1.0.1.0
---

# bots-tui src/keys: the key table of the bots-ui screen

---

## 1. OVERVIEW

`keys/` owns the key table. Every binding the screen accepts is a row here, with the context it binds in, the conditions that gate it, the action it yields and the label the frame draws. A press arrives as a `Key` and `resolve` walks the context stack, so the first row whose context, key and conditions match gives the `Action` the reducer runs. No function in the folder changes the state and none draws a cell.

The six row files split by owner, so a contributor edits the file named for the pane or the panel the key belongs to. `shell.rs` holds the tab, palette, help, health, redraw, theme, suspend and quit keys, `lists.rs` holds the data panes and the detail, `overlay.rs` holds the prompt, `chat.rs` holds the chat pane, `theme.rs` holds the theme list and `health.rs` holds the health page. `mod.rs` holds the types, the conditions, the resolution and the palette's view of the table.

The folder holds no look and no size. It names no colour, glyph or width, so a label and a description are the only text it owns. The status bar, the detail lines that name the inbox key through `inbox_key` and the panel the help key opens read those labels from this table, so one row is written once and shown wherever it is named.

The crate modules this folder may name are `ids` and `keys` itself, as the import table in `tests/architecture.rs` has it. `ids` is there for the tab a `SelectTab` action carries. The same table allows this module no `ratatui` path at all.

---

## 2. DIRECTORY TREE

```text
keys/
├── mod.rs      # the types, the conditions, the resolution and the palette view
├── chat.rs     # the chat pane's scroll, type and picker keys
├── health.rs   # the health page's scroll, page and close keys
├── lists.rs    # the data panes, the row detail and its keys
├── overlay.rs  # the prompt's list, typing, paging and confirm keys
├── shell.rs    # the main, inbox, palette, help and too-small keys
├── tests.rs    # the table's tests
├── theme.rs    # the theme list's preview, keep and restore keys
└── README.md
```

---

## 3. KEY FILES

| File | Key items |
|---|---|
| `mod.rs` | `Context`, `Key`, `KeyMatch`, `When`, `FooterLine`, `Row`, `ExitKey`, `Action`, `Cond`, `SelectKey`, `MOUSE_LABELS`, `OPEN_LINK_LABEL`, `MOUSE_HELP`, `rows`, `inbox_key`, `resolve`, `resolve_in`, `row_holds`, `label_priority`, `palette_entries`, `palette_entries_in`, `palette_filtered`, `palette_filtered_in`, `palette_action`, `palette_action_in`, `description_of`, `description_in` |
| `shell.rs` | `SHELL_ROWS`, `SHELL_SPLIT` |
| `lists.rs` | `LIST_ROWS` |
| `overlay.rs` | `OVERLAY_ROWS` |
| `chat.rs` | `CHAT_ROWS` |
| `health.rs` | `HEALTH_ROWS` |
| `theme.rs` | `THEME_ROWS` |
| `tests.rs` | The test body of the `mod tests` that `mod.rs` declares under `#[cfg(test)]` |

`mod.rs` declares the six row modules and re-exports their tables, so the rest of the crate names `keys::SHELL_ROWS` and its siblings without a module path.

### One row

| Field | What it holds |
|---|---|
| `context` | The one context the row binds in. |
| `key` | What the press must be. |
| `when` | Every condition that must hold, and nothing for a row that always binds. |
| `action` | What the reducer runs. |
| `label` | The text the frame draws for the key. |
| `description` | The sentence the help panel draws beside the label. |
| `line` | The footer line the label lands on. |

`KeyMatch` is what a row matches: `Exact(key)` for one key, `Digit` for the digits 1 to 9 where 0 never counts and `Printable` for any character that is not a control character. `Key` is the press after the event source maps it, and it carries `Char`, `Alt(char)`, `Ctrl(char)`, the named keys, `ShiftEnter`, `AltEnter` and `CopySelection` beside one `Other` for a key the screen does not bind.

`When` names one condition a row needs beyond its context, and `Cond` holds the facts those conditions read. The facts group by what they describe: the tab and its panes (`inbox_tab`, `chat_tab`, `picking`, `drill_pending`, `detail_column`), the prompt's phase (`has_options`, `typing`, `gone`, `sending`, `confirming`) and the chat draft (`after_backslash`, `empty_draft`, `held`, `queued`, `word_start`). `Cond::default` is the closed and idle screen, which is what a caller uses when it needs the rows that bind there.

`Action` is what a key does, and the variants read in groups: the tabs and the panes, a list move, a page, a drill, a detail, a panel that opens or closes, the theme list, the prompt's answer, the typed line's caret and its deletes, the chat's send, stash, history and picker and the way out. `Action::Pick`, `PaletteType` and `TypeChar` carry a payload slot the pressed character fills, and `Action::Exit` carries the exit key so the first press draws the hint and the second one quits.

`FooterLine` is where a label lands: `One` and `Two` are the footer's two lines, and `Help` is listed in the help panel and drawn on no footer line. `ExitKey` is the two keys that leave the screen, `CtrlC` and `CtrlD`, and `ExitKey::name` is how the exit hint writes one.

### Resolution

`inbox_key()` returns the label of the key bound to the Inbox tab in the main context, such as `Alt+2`, so a line that sends the reader to the inbox never types the key itself.

`resolve(&stack, &key, &cond)` returns the `Action` of the first row that matches, or `None`. It walks the context stack from its first entry, and inside one context it walks the table in the order `rows()` yields. A context nearer the front of the stack therefore wins over one further back, and a row nearer the front of the table wins inside one context. `resolve_in` takes the rows a caller hands it, so a test proves the walk on its own table.

`rows()` yields the tables in this order: `SHELL_ROWS` up to `SHELL_SPLIT`, then `CHAT_ROWS`, then the rest of `SHELL_ROWS`, then `LIST_ROWS`, `OVERLAY_ROWS`, `THEME_ROWS` and `HEALTH_ROWS`. `SHELL_SPLIT` is 11 and marks the main context rows that come first, its tab and palette keys, so the chat rows sit after them and before the main context's quit keys.

`action_for` fills the pressed character into the action a row carries. A `Digit` match on a `Pick(_)` row becomes the digit pressed, and a `Printable` match on a `PaletteType(_)` or a `TypeChar(_)` row becomes the character pressed. Any other match returns the row's action unchanged, so a row written without a payload slot keeps the value it holds.

`row_holds(&row, &cond)` reports whether every condition on one row holds, without looking at a key. The footer and the help panel call it so they list only the rows that can fire in the state the screen is in.

### The palette's view

`palette_entries` returns the rows the command menu lists: one row per distinct label, taken from the rows bound in the main context, on the inbox or in a list, in table order. `palette_entries_in` takes the rows a caller hands it. `palette_filtered` and `palette_filtered_in` narrow that list to the labels whose lowercased text contains the lowercased filter, and they keep the table order so typing a filter never reorders the menu.

`palette_action` returns the action of the first row with a label that is bound where the menu was opened, because one label can cover several rows. `palette_action_in` takes the rows to search. A label bound nowhere in that stack returns `None`.

`description_of` returns the description of the first row with a label anywhere in the table. `description_in` returns the description of the first row with that label that is bound in one stack and one set of facts, and falls back to the first row with the label anywhere. The stack-aware form exists because one label can name two keys that do different things where each binds, as `d detail` does in a list and on the Chat tab.

`label_priority` orders the labels of one footer line. The exit key comes first and the help key next. The ways out, such as a back, a close, a quit and an exit, come before everything else.

### The mouse labels

`SelectKey` names the key a terminal needs to select text while the screen captures the mouse: `Fn` on macOS Terminal, `Option` on iTerm2 and `Shift` on most other terminals, with `Shift` as the default. `lib.rs::select_key` picks the variant from the terminal program, the state carries it and `SelectKey::label` returns the label the help panel lists for it.

`MOUSE_LABELS` holds the six labels of the mouse group in the order the help panel shows them, and `MOUSE_HELP` holds the description of each, the three native selection labels included. `OPEN_LINK_LABEL` is `Cmd-click open link` on macOS and `Ctrl-click open link` everywhere else. These labels hold no key row, so the two description functions read their descriptions from `MOUSE_HELP`.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Drawing | No file names a ratatui path, a colour, a weight, a border or a width. `RATATUI_TABLE` in `tests/architecture.rs` allows this module none, so nothing here can draw. |
| Imports | The crate modules this folder may name are `ids` and itself. `mod.rs`, `shell.rs` and `chat.rs` take `ids::Tab`, and the row files take their types from `super`. |
| State | Every row is a `&'static Row` and every function reads a stack, a key and a `Cond`. Nothing here changes the state, starts a process or writes a file. |
| One label, one entry | The status bar, the detail lines that point to the inbox, the help panel and the menu all find a row by its label, so a label is the table's public name. Two rows that share a label share one footer place, one menu entry and one description. |
| Row order | The order inside a table is the precedence inside one context, so a row is written beside the rows of its own file and the order of the tables carries the rest. |
| Test code | `tests.rs` is declared under `#[cfg(test)]`, so `tests/architecture.rs` reads it as test code and never as a source of rows. |

`state/context.rs` builds both halves of a press: `context_stack` returns the contexts the screen stands in and `cond` returns the facts a row reads. `update/mod.rs` calls `resolve` with those two. `components/footer_keys.rs` reads `rows`, `row_holds` and `label_priority`, and `components/detail_block.rs` reads `inbox_key` to name the Inbox key. `state/help.rs` reads `rows`, `row_holds`, `description_in` and the mouse labels. `state/palette.rs` reads `rows`, `row_holds`, `resolve` and `description_in` to describe the keys its menu offers.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test render_keys
```

The first command runs the `tests.rs` module with the rest of the crate's unit tests. The second runs the import table this folder must keep. The third proves every bound key draws in the context it binds. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../style/README.md`](../style/README.md) the style sheet and the sizes the footer draws with
- [`../components/README.md`](../components/README.md) the parts that draw the labels this table holds
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../tests/README.md`](../../tests/README.md) the integration tests
- [the module layout design](../../../../../../../specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md) the design document for the module layout
