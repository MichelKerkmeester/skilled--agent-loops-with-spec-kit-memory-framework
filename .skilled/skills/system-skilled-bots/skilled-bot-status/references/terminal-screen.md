---
title: "Bots Terminal Screen"
description: "How the bots ui screen binds its keys, draws its glyphs, fills its panes, reads its payloads, runs its threads and refuses a terminal below its size floor."
trigger_phrases:
  - "bots ui screen"
  - "terminal screen keys"
  - "bots ui glyphs"
  - "terminal screen panes"
  - "bots ui payloads"
importance_tier: normal
contextType: reference
version: 1.0.11.0
---

# Bots Terminal Screen

`bots ui` draws the bots runtime as one screen, one frame at a time. Open it when a key does nothing, a glyph reads wrong or a pane shows a state nobody named.

---

## 1. OVERVIEW

### Purpose

Describe the screen as it draws today, so a maintainer can change one part without breaking another and an operator can tell a dead key from a slow read.

### When to Use

- A key press does nothing and you need the context that binds it.
- A pane shows a state you cannot name.
- A payload changed and you need the fields the screen actually reads.
- A read hangs, a send outlives the screen or a quit behaves oddly.

### Core Principle

One key table feeds the footer, one payload feeds each pane and the draw thread starts no process.

### Boundaries

- **In scope**: the `bots ui` screen as the crate in `.skilled/crates/bots-tui` draws it today, its keys, its glyphs, its panes, its payloads, its threads and its size floor.
- **Out of scope**: what the verbs themselves do, which the status, run and create modes own, plus the frame fixtures under `design/` that the frame tests read.

### Key Sources

- `.skilled/crates/bots-tui/src/keys.rs` - the key table, the eight contexts and the menu entries.
- `.skilled/crates/bots-tui/src/style/` - the style sheet, the glyph table and the two palettes.
- `.skilled/crates/bots-tui/src/text/` - the sanitiser.
- `.skilled/crates/bots-tui/src/screens/` - the frame bands and the four pane bodies.
- `.skilled/crates/bots-tui/src/components/` - the header, the tab bar, the footer, the banner and the overlay panel.
- `.skilled/crates/bots-tui/src/state.rs` - the reducer, the context stack, the pane states and the answer path.
- `.skilled/crates/bots-tui/src/data.rs` and `.skilled/crates/bots-tui/src/cli.rs` - the two workers and the calls they run.
- `.skilled/crates/bots-tui/src/model.rs` - the payload types and the timestamp parser.
- `.skilled/crates/bots-tui/tests/fixtures/payloads/` - the sample payloads the frame tests draw.

---

## 2. KEY BINDINGS

A key that is not in a table below is not bound, and a key that is in one is drawn in the frame that binds it. The label column is part of the binding rather than a caption added later.

### The Eight Contexts

| Context | Where it is | What it binds |
|---------|-------------|---------------|
| `main` | The Activity, Routines and Chat tabs, no overlay, no palette and no help panel | Tabs, the command menu, help, refresh, redraw, suspend, quit and the Chat tab's scroll, type and picker keys |
| `inbox` | The Inbox tab, no overlay, no palette and no help panel | Tabs, list movement, open, the command menu, help, refresh, redraw, suspend and quit |
| `list` | Any pane with rows, inside `main` or `inbox` | Up, Down, `j`, `k`, PgUp, PgDn and Enter, which opens on the Inbox tab and drills on Activity and Routines |
| `overlay` | The decision or choice overlay, open | `Up`, `Down`, `t`, `y`, `n`, `1` to `9`, typing, Enter, Backspace, Esc, Left, Right, Home, End, PgUp, PgDn, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `palette` | The command menu, open | Typing to filter, Backspace, Up, Down, Enter, Esc, `y` on the confirm line, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `help` | The key help panel, open | Up, Down, PgUp, PgDn, `?`, Esc, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `chat` | The Chat tab, after `Enter` or `b` in `main` | Typing mode and picking mode, each with its own keys |
| `too-small` | Below 24 columns or 8 rows | Ctrl+D only |

The reducer resolves a key against a stack of contexts, and the stack is one of eight shapes: `[too-small]`, `[overlay]`, `[palette]`, `[help]`, `[inbox, list]`, `[main, list]`, `[main]` on the Chat tab and `[chat]` in typing or picking mode. A context is exclusive, so while an overlay is open no `main` key is bound and `Alt+2` does nothing until it closes. That is what keeps one key from meaning two things.

A key with no binding does nothing. It never denies and never approves, so a mistyped key cannot answer an item. `Tab`, `Shift+Tab`, `Delete`, `q`, `Ctrl+Tab` and the mouse are unbound.

A bracketed paste is one message and never a key. In the overlay's typing mode it is appended to the typed line, with each carriage return or line feed written as one space, and in the chat pane's typing mode it is appended to the draft at the caret, keeping its line feeds. Everywhere else it does nothing, so a pasted `y` cannot approve and a pasted line feed cannot open the selected row.

### The Shell Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Alt+1` | main, inbox | Select the Activity tab | `Alt+1..4 tabs` | 1 |
| `Alt+2` | main, inbox | Select the Inbox tab | `Alt+1..4 tabs` | 1 |
| `Alt+3` | main, inbox | Select the Routines tab | `Alt+1..4 tabs` | 1 |
| `Alt+4` | main, inbox | Select the Chat tab | `Alt+1..4 tabs` | 1 |
| `[` | main, inbox | Select the previous tab, wrapping from the first to the last | `[ ] cycle` | 1 |
| `]` | main, inbox | Select the next tab, wrapping from the last to the first | `[ ] cycle` | 1 |
| `/` | main, inbox | Open the command menu | `/ commands` | 2 |
| `Ctrl+P` | main, inbox | Open the command menu | `Ctrl+P commands` | help |
| `?` | main, inbox | Open the key help panel | `? help` | 2 |
| `r` | main, inbox | Read the visible tab again at once | `r refresh` | help |
| `Ctrl+C` | main, inbox | Ask to quit, the first press drawing the exit hint | `Ctrl+C exit` | 2 |
| `Ctrl+L` | main, inbox | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | main, inbox | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | main, inbox | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

### The List Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | list | Move the selection up one row | `↑↓ jk select` | 1 |
| `Down` | list | Move the selection down one row | `↑↓ jk select` | 1 |
| `k` | list | Move the selection up one row | `↑↓ jk select` | 1 |
| `j` | list | Move the selection down one row | `↑↓ jk select` | 1 |
| `PgUp` | list | Move the selection up one page | `PgUp/PgDn page` | 1 |
| `PgDn` | list | Move the selection down one page | `PgUp/PgDn page` | 1 |
| `Enter` | list, Inbox tab only | Open the selected item's overlay | `Enter open` | 1 |
| `Enter` | list, Activity and Routines tabs | Drill into the selected row | `Enter open` | help |

The selection is the pane's row key and never a row index, so the 5-second poll can reorder rows without moving the selection under the operator's finger. When the selected key is no longer in the list the selection falls to the nearest surviving row.

`Enter` drills on Activity and Routines. On Activity it opens the oldest open inbox item of the bot a `needs_you` row names, and a row in any other state does nothing. On Routines it shows the routine's last run on Activity, and a routine with no last run does nothing.

### The Overlay Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | overlay, not typing, not gone, not sending | Move the cursor up one row | `↑↓ move` | 1 |
| `Down` | overlay, not typing, not gone, not sending | Move the cursor down one row | `↑↓ move` | 1 |
| `1` to `9` | overlay, not typing, not gone, not sending | Pick the row at that position and answer with it | `1-9 pick` | 1 |
| `t` | overlay, not typing, not gone, not sending | Enter text mode | `t type` | 1 |
| `n` | overlay, not typing, not gone, not sending | Answer `deny` with `--scope deny` | `n deny` | 1 |
| `y` | overlay, no options, not typing, not gone, not sending | Answer `approve` with `--scope once` | `y approve once` | 1 |
| any printable character | overlay, typing | Append it to the typed line | `type answer` | 1 |
| `Enter` | overlay, typing | Send the typed line with `--scope once`, unless it is blank after trimming | `Enter send` | 1 |
| `Backspace` | overlay, typing | Delete the last character of the typed line | `Bksp delete` | 1 |
| `Esc` | overlay | Close the overlay and write nothing | `Esc close` | 1 |
| `Left` | overlay, typing | Move the caret one character left | `←→ Home End move` | 2 |
| `Right` | overlay, typing | Move the caret one character right | `←→ Home End move` | 2 |
| `Home` | overlay, typing | Move the caret to the start of its line | `←→ Home End move` | 2 |
| `End` | overlay, typing | Move the caret to the end of its line | `←→ Home End move` | 2 |
| `Enter` | overlay, not typing, not gone, not sending | Pick the row under the cursor and nothing when no row is under it | `Enter pick` | 2 |
| `PgUp` | overlay | Move the view up its own height | `PgUp/PgDn page` | 2 |
| `PgDn` | overlay | Move the view down its own height | `PgUp/PgDn page` | 2 |
| `Ctrl+C` | overlay | Close the overlay and write nothing | `Ctrl+C close` | 2 |
| `Ctrl+L` | overlay | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | overlay | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | overlay | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

Both shapes draw one numbered list. A decision lists `Approve once`, `Deny` and `Type an answer…`, and a choice lists each option, `Deny` and `Type an answer…`. The cursor starts on no row, so `Enter` does nothing until `Up` or `Down` moves it. `y` binds on a decision only, so a decision offers `y approve once` and a choice does not. `t` and `n` bind on both shapes. In text mode every single-key shortcut is paused, so an answer may begin with `y` or `n` and still be the first letter of the answer.

### The Chat Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | main, Chat tab | Move the transcript window up one line | `↑↓ scroll` | 1 |
| `Down` | main, Chat tab | Move the transcript window down one line | `↑↓ scroll` | 1 |
| `PgUp` | main, Chat tab | Move the transcript window up one window | `PgUp/PgDn page` | 1 |
| `PgDn` | main, Chat tab | Move the transcript window down one window | `PgUp/PgDn page` | 1 |
| `Enter` | main, Chat tab | Enter typing mode, keeping the draft | `Enter type` | 1 |
| `b` | main, Chat tab | Open the bot picker | `b bot` | 2 |
| any printable character | chat, typing | Append it to the draft at the caret | `type message` | 1 |
| `Enter` | chat, typing, no send in flight | Send the draft, unless it is blank after trimming | `Enter send` | 1 |
| `Up` | chat, typing | Move the caret up a draft row, and recall the previous sent line from the first row | `↑↓ history` | 1 |
| `Down` | chat, typing | Move the caret down a draft row, and step to the next sent line or the kept draft from the last row | `↑↓ history` | 1 |
| `Backspace` | chat, typing | Delete the character before the caret | `Bksp delete` | 1 |
| `Esc` | chat, typing | Leave typing and keep the draft | `Esc leave` | 1 |
| `Ctrl+U` | chat, typing | Clear the draft, keeping a non-blank one as the newest history line | `Ctrl+U clear` | 1 |
| `Ctrl+J` | chat, typing | Add a line feed to the draft | `Ctrl+J new line` | 2 |
| `Left` | chat, typing | Move the caret one character left | `←→ Home End move` | 2 |
| `Right` | chat, typing | Move the caret one character right | `←→ Home End move` | 2 |
| `Home` | chat, typing | Move the caret to the start of its line | `←→ Home End move` | 2 |
| `End` | chat, typing | Move the caret to the end of its line | `←→ Home End move` | 2 |
| `Ctrl+C` | chat, typing | Leave typing and keep the draft | `Ctrl+C leave` | 2 |
| `Up` | chat, picking | Move the picker up one row, through the bots and the conversations under the chosen bot | `↑↓ select` | 1 |
| `Down` | chat, picking | Move the picker down one row, through the bots and the conversations under the chosen bot | `↑↓ select` | 1 |
| `Enter` | chat, picking | Choose the bot on a bot row, or read the conversation the row names | `Enter choose` | 1 |
| `Esc` | chat, picking | Return to main and keep the bot chosen before | `Esc close` | 1 |
| `Ctrl+C` | chat, picking | Return to main and keep the bot chosen before | `Ctrl+C close` | 2 |
| `Ctrl+L` | chat | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | chat | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | chat | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

The `Enter type` row carries no condition on a bot being chosen, so the footer draws it on the Chat tab whether or not one is. The key itself does nothing until a bot is chosen, because entering typing mode is guarded on the chosen bot. The pane's own body says `No bot chosen. Press b to choose one.` in that state, so the body and the footer disagree until a bot is picked.

### The Palette Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | palette, no confirm line | Move the selection up one entry | `↑↓ select` | 1 |
| `Down` | palette, no confirm line | Move the selection down one entry | `↑↓ select` | 1 |
| any printable character | palette, no confirm line | Append it to the filter | `type to filter` | 1 |
| `Backspace` | palette, no confirm line | Delete the last filter character | `Bksp delete` | 1 |
| `Enter` | palette, no confirm line | Run the selected entry | `Enter select` | 1 |
| `Esc` | palette, no confirm line | Close the menu | `Esc close` | 1 |
| `Enter` | palette, confirm line | Send the command the confirm line names | `Enter confirm` | 1 |
| `Esc` | palette, confirm line | Go back to the list, sending nothing | `Esc back` | 1 |
| `y` | palette, confirm line | Send the command the confirm line names | `y run` | help |
| `Ctrl+C` | palette | Close the menu | `Ctrl+C close` | 2 |
| `Ctrl+L` | palette | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | palette | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | palette | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

While the filter is open every printable key is text, so `[`, `]` and `?` filter the list instead of cycling tabs or reopening the menu.

### The Help Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | help | Scroll the panel up one row | `↑↓ scroll` | 1 |
| `Down` | help | Scroll the panel down one row | `↑↓ scroll` | 1 |
| `PgUp` | help | Scroll the panel up its own height | `PgUp/PgDn page` | 1 |
| `PgDn` | help | Scroll the panel down its own height | `PgUp/PgDn page` | 1 |
| `?` | help | Close the panel | `Esc/? close` | 1 |
| `Esc` | help | Close the panel | `Esc/? close` | 1 |
| `Ctrl+C` | help | Close the panel | `Ctrl+C close` | 2 |
| `Ctrl+L` | help | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | help | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | help | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

The panel is titled `Keys · <tab> tab` and lists the labels bound where it was opened, one group for that context and a group for each chat mode the tab draws. A row whose line is `help` is listed there and never drawn on a footer line.

### The Too-Small Screen

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Ctrl+D` | too-small | Quit with code 0 | `Ctrl+D exit` | 2 |

The too-small screen draws no footer, so that label reaches the operator only through the one line the screen draws. `Ctrl+C` is unbound there.

### The Footer

The footer is two lines of whole labels separated by ` · `. A label is drawn only when it fits the width, so a narrow terminal loses labels rather than cutting one in half. Labels are kept by priority rather than from the right: `Ctrl+D exit` first, then `? help`, then the other close and quit keys, then the rest. Each label joins the line only when the whole line still fits, so `Ctrl+D exit` survives a footer too narrow for the menu key and a label that does not fit is skipped rather than ending the line. The kept labels draw in the line's own order, so a narrow footer reads in the same order as a wide one.

| Tab and mode | Line 1 | Line 2 |
|--------------|--------|--------|
| Activity | `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page` | `/ commands · ? help · Ctrl+C exit · Ctrl+D exit` |
| Inbox | `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open` | `/ commands · ? help · Ctrl+C exit · Ctrl+D exit` |
| Routines | `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page` | `/ commands · ? help · Ctrl+C exit · Ctrl+D exit` |
| Chat, main | `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type` | `/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit` |
| Chat, typing | `type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear` | `Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit` |
| Chat, typing, a send in flight | `type message · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear` | `Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit` |
| Chat, picking | `↑↓ select · Enter choose · Esc close` | `Ctrl+C close · Ctrl+D exit` |
| Overlay, decision | `↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close` | `Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| Overlay, choice | `↑↓ move · 1-9 pick · t type · n deny · Esc close` | `Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| Overlay, typing | `type answer · Enter send · Bksp delete · Esc close` | `←→ Home End move · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| Overlay, sending or gone | `Esc close` | `PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| Palette | `↑↓ select · type to filter · Bksp delete · Enter select · Esc close` | `Ctrl+C close · Ctrl+D exit` |

The Chat tab's line 1 is 67 columns and its line 2 is 55. Below 67 columns a label that does not fit is skipped and a later, shorter one can still join, so at 50 columns line 1 reads `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · Enter type` and at 45 it reads `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll`. The same width rule drops `Enter open` from the Inbox line 1 below 71 columns.

### The Menu Entries

The menu lists commands rather than key labels, and it lists only the commands that run where it was opened:

| Entry | Runs |
|-------|------|
| `run` | Send `bots run -- <bot>` after the confirm line |
| `pause` | Send `bots pause -- <bot>` after the confirm line |
| `resume` | Send `bots resume -- <bot>` after the confirm line |
| `enable` | Send `bots enable -- <bot>` after the confirm line |
| `disable` | Send `bots disable -- <bot>` after the confirm line |
| `open` | Open the selected inbox item's prompt |
| `bot` | Choose the bot and show it on the Chat tab |
| `filter` | Keep the opening list's rows whose bot id contains the text after the command word |

The five verbs are listed when the opening tab names a bot: the selected row on Activity, Inbox or Routines, or the chosen bot on Chat. `open` is listed on the Inbox tab when an item is selected, `bot` when that bot is one of the Chat tab's, and `filter` on Activity, Inbox and Routines. The Chat tab lists the five verbs and `bot`, and no `filter`, because it draws no list.

`Enter` runs a read command at once and draws a confirm line for the five verbs, so one stray `Enter` never acts on a bot. The confirm line reads `confirm  Send bots <verb> -- <bot>? Nothing is sent before Enter or y.` and the command is sent only while that line is drawn whole.

The panel is capped at 100 columns and fills the body's height. Its top border carries `<n> of <matches>` on the right while a row is armed, `<matches> matches` while none is, and `0 matches` when the filter matches nothing. Typing narrows the list, and the commands whose name or a detail word starts with the text rank above the ones that hold it inside a word. A filter that matches only inside a word arms no row, so `Enter` runs nothing until an arrow picks one. The selected entry carries the focus mark beside reverse video.

---

## 3. GLYPHS AND COLOUR

A glyph is shorthand for a state and is never the only thing that says which state. Every row that carries a glyph also carries the state's own word, so a reader whose terminal renders the glyph as a box still reads the state.

### The Row Markers

| State | Unicode | `--ascii` | What the row also draws |
|-------|---------|-----------|-------------------------|
| `needs_you` | `!` | `!` | the word `needs_you` |
| `working` | `·` | `*` | the word `working` and `now` in the time column |
| `scheduled` | `○` | `o` | the word `scheduled` |
| `done` | `✓` | `+` | the word `done` |
| `stopped` | `–` | `-` | the word `stopped` |
| `failed` | `✗` | `x` | the word `failed` |
| `recurring` | `↻` | `r` | the word `recurring` and the schedule phrase in the time column |
| a state the table does not name | `?` | `?` | the raw value |

Two characters are easy to get wrong. `–` is U+2013 EN DASH and not a hyphen, and `·` is U+00B7 MIDDLE DOT and not a period. The ASCII column's `-` is the hyphen-minus, which is the point of the fallback.

The marker reads the row's own `state` and not its group's `id`, so a row whose `state` disagrees with the group it sits in draws the marker its `state` names. A row with an empty `state` draws `?` and the word `missing`, so an incomplete payload is a visible row rather than a skipped one.

The inbox does not use these markers. An item's `state` is `open`, `answered` or `expired`, and only an open item carries the `!` gutter mark. An expired or answered row draws a blank gutter and its state word, dimmed, so it cannot be read as `stopped`.

### The Other Glyphs

| Glyph | Unicode | `--ascii` | Where it draws |
|-------|---------|-----------|----------------|
| Focus mark | `›` | `>` | The gutter of the selected row, the selected palette entry and the selected picker row |
| Rule | `─` | `-` | The full-width line under the tab bar |
| Detail rule | `│` | `|` | The column between the list and the detail column at 120 columns or wider |
| Clip ellipsis | `…` | `...` | The end of any line cut to its width |

`--ascii` draws every cell as ASCII. The per-site choices above pick the glyphs they know, and a last pass over the frame replaces whatever is left, so no path that draws can leave a byte at or above 0x80 on the screen. The footer separator draws ` - `, the palette and overlay borders draw `+`, `-` and `|`, the overlay's cursor mark draws `>`, the `…` of `Type an answer…` draws `.`, the `↑n` and `↓n` border counts draw `^n` and `vn`, the `↑↓ move` footer label draws `^v move` and `←→ Home End move` draws `<> Home End move`. A symbol with no fallback of its own draws `?`, so a payload's own character cannot reach the screen either.

### Colour Is Never the Meaning

The System palette is the default and Mono is the one `--mono` selects. The binary also draws mono when `NO_COLOR` is set to a value that is not empty or when `TERM` is `dumb`, and the `ui` verb passes `--mono` when `NO_COLOR` is set. The environment can only add mono, so a `--mono` on argv survives an empty `NO_COLOR`. In Mono all thirteen colours reset, so a Mono frame is the same frame with the same glyphs and the same labels. That is the test of whether colour was carrying meaning: if the Mono frame still reads, colour was decoration.

| Element | System | Mono | What carries the meaning |
|---------|--------|------|--------------------------|
| A row's state | The marker's colour | Reset | The marker and the state word |
| The focused row | Reverse video | Reverse video | The `›` mark in the gutter |
| The active tab | Reverse video | Reverse video | The `[ ]` around the tab name |
| The stale flag | Yellow | Reset | The words `stale 2m` |
| The listener flag | Red | Reset | The words `listener down: telegram` |
| A refusal | Red | Reset | The stderr line in the status row |

Focus is the `›` mark plus reverse video and never reverse video alone, because a terminal that ignores the reverse attribute would otherwise show no focus at all.

Every runtime string passes through one sanitiser before it reaches a cell. Each control character and each bidirectional override becomes `?`, and ordinary Unicode is kept, so a payload cannot move the cursor or reorder a cell.

---

## 4. PANES AND COMPONENTS

### The Bands

The frame splits into seven bands. The body takes the rows the other six leave, so a 24-row terminal gives the body 17 rows and a 40-row terminal gives it 33.

| Band | Rows | What it draws |
|------|------|---------------|
| Header | 1 | The bot count and the index age on the left, the failed, stale or listener flag on the right |
| Tab bar | 1 | Four segments, the active one bracketed and reversed |
| Rule | 1 | A full-width line in the theme's rule glyph, dim |
| Body | the rest | The active tab's pane, then the banner, then the overlay, then the palette, then the help panel |
| Banner | 1 | The count of items waiting on an answer |
| Status row | 1 | The exit hint, or the first line of the last failure or warning |
| Footer | 2 | The two key lines |

Nothing is drawn until the first resize arrives, so the frame before the loop knows its size stays empty.

### The Header

The left side reads `bots · <n> bots · index <age>`, with `1 bot` in the singular. The count is the number of `rows` whose `kind` is `bot`, never the length of `rows`, which also holds needs-you rows. The age comes from `updatedAt`, else `builtAt`, and reads `never` when both are absent and `?` when the timestamp does not parse.

The right side draws one flag or nothing. `status failed` draws in the error colour when the last status read failed, and the last good count and age stay on the left. Otherwise `stale <n>m` draws in the stale colour when `stale` is true and `updatedAt` parses, and the bare word `stale` draws when it is true and `updatedAt` is absent or does not parse.

The listener flag comes third. When the read succeeded and the index is not stale, `listener down: <channels>` draws in the error colour if any configured channel's listener is down, naming each down channel in alphabetical order. With every listener up the right side draws nothing. A stale index keeps its stale label ahead of the listener flag.

The one age formatter for a stale flag lives in `header.rs`. The header draws it on the right, and a stale pane title calls the same function, so a pane failure never puts a flag in the header and the header never carries a pane's age.

### The Tab Bar

Four segments read `1 Activity`, `2 Inbox`, `3 Routines` and `4 Chat`. The active one is wrapped in `[ ]` and reversed, so the bar still reads with colour and reverse video both off.

### The Five Pane States

Each surface is one value: the rows, when they were last read successfully, the last error and whether a read is in flight. Five states fall out of that shape and every data pane draws all five.

| State | What is true | What the pane draws |
|-------|--------------|---------------------|
| `loading` | No rows yet and no failure | The title and one line naming the verb being read |
| `error` | No rows and a failure | The title and the first stderr line in the body |
| `empty` | A successful read with no rows | The title and the lines saying what would appear here |
| `rows` | At least one row | The rows, the selection and the detail column at 120 columns or wider |
| `stale` | A failure and the rows from the last good read | The `rows` drawing with `stale <n>m` in the title in place of its counts |

A failed read never blanks a pane that has rows, because a screen that empties itself on a transient failure tells the operator their bots vanished.

### The Activity Pane

The title reads `Activity · <n> groups · <n> rows`, counting only the groups that hold a row. Each group draws its `title` as a heading line, then one line per row: the focus mark, the state marker, the bot id padded to 17 columns, the state word padded to 12 and the time column. The time column reads `now` on a `working` row, the schedule phrase on a `recurring` row and the age of `at` everywhere else.

The sample payload holds seven groups and ten rows: two in `needs_you`, one in `working`, two in `scheduled`, one in `done`, one in `stopped`, one in `failed` and two in `recurring`. The pane title for that payload reads `Activity · 7 groups · 10 rows`.

The detail column draws `bot`, `identity`, `state`, `at`, `actor` and `runId`, with `-` where a value is absent. In the empty state it draws `No row selected.` and in the rows state with nothing selected it draws nothing.

### The Inbox Pane

The title reads `Inbox · <n> open · <n> expired`. A row draws the focus mark, the `!` gutter mark on an open item, the bot id padded to 17 columns, the state word padded to 9, the time padded to 9 and the question. An open row's time is the age of `at` and an expired row's is the age of `expiresAt`, so an expired row says how long ago it closed. An expired or answered row is dimmed and its gutter is blank.

When any item is expired the pane draws a blank line and `Expired items stay listed and cannot be answered.` under the list. An answered row draws its outcome word, `approved`, `denied` or `answered`, until the next successful inbox read, and it is not counted as open, so the banner count drops at once.

The detail column draws `id`, `botId`, `kind`, `state`, `at`, `expiresAt` and `options`, with `none` for an empty option list and `decision` for an absent `kind`. A `grant` line draws under the options when the item carries one, and a closing hint says what `Enter` does.

### The Routines Pane

The title reads `Routines · <n> routines`. Each routine takes four display lines: the focus mark and the bot id, then `starts  <start> · does <does>` with ` · until "<until>"` appended when the routine has one, then `state   <switch> · streak <n> · next <instant> · last <outcome>`, then a blank line. The start reads the first start's `summary`, else its `expression`, else its `kind`. The `next` part reads the instant `nextFireAt` names and `-` when it is null, and the `last` part reads the outcome of `lastRun` and `-` when there is none.

The detail column draws `botId`, `what`, `starts`, `does`, `until`, `untilMetAt`, `streak`, `nextFire`, `lastRun`, `lastFire`, `missed` and `switch`. `nextFire` reads its instant or `-`, `lastRun` reads its run id and outcome or `-`, `lastFire` reads its scheduled instant and lateness class or `-`, and `missed` reads its count or `-`.

### The Chat Pane

The title reads `Chat · <bot> · <n> messages`, with ` · sending… <t>` while a send is out, where `<t>` is the elapsed time, and ` · stale <n>m` when the last read failed. It reads `Chat · choose a bot` in picking mode, `Chat` with no bot chosen and `Chat · <bot>` while the first read is loading or has failed.

The body draws one of five things. A loading line reads `  Loading…  bots chat <bot> --transcript --json`. A failed read draws its first stderr line and `  No messages yet. The last read failed.` An empty conversation draws `  No messages yet.` and one line saying how to send one. A conversation with messages draws the transcript window and then the composer. With no bot chosen it draws `  No bots installed.` or `  No bot chosen. Press b to choose one.`

A human message draws `  <by> → <botId> · <HH:MM>`, with ` · no reply yet` appended when no bot message follows it and no send is out. A bot message draws its marker and `<botId> · <HH:MM>`, where the marker is `!` for a text starting `needs you: `, `✗` for one starting `failed: ` and `✓` otherwise. A role the build does not know draws `? <raw role> · <botId> · <HH:MM>`. A window that sits above the bottom draws `  ↑ <n> earlier messages · PgUp` first, and a scrolled-up window draws `  ↓ <n> newer messages · PgDn` last, shortened to `  ↓ <n> newer · PgDn` and then to `  ↓ <n>` when the width does not hold the full form. A stale transcript draws `  Messages from the last successful read stay on screen.`

While a send is out the transcript ends with a blank row and the working line, which reads `<marker> <bot> · working… <t>`, where the bot is the one the newest human message names and `<t>` is the elapsed time.

The composer draws one of two shapes. In a body of six rows or more with a bot chosen and a read that has landed, it sits between two rules: the top one reads `── <bot> ───` and ends ` ↑<n> ─` when the draft holds more rows than it draws, and the bottom one is a plain full-width line. The draft row starts `> `, an empty draft while typing shows the dim hint `Enter sends`, and the draft wraps to at most five rows. A smaller body, a picking mode and a loading or failed read keep the bare composer, which reads `[<bot>] > (Enter to type)` in main mode and `[<bot>] > <draft>` in typing mode. A draft that fits one row keeps its tail so the newest typed character stays on screen, and a draft of more rows draws the caret's row with `+<n>` at the right counting the rows it does not draw.

The picker draws one bot per row, each followed by the named conversations of the bot whose list read landed, indented two columns under it. The selected row carries `›` and reverse video, and a body of three list rows or more ends the list with a blank line and `  The bot you pick is the default bot of its own conversation.`

The detail column draws `conversation` and `default bot`, then `messages`, then one of three tails. While a send is out it draws `sending` and `file`. When the newest message is human it draws `unanswered` and `file`. Otherwise it draws `last reply` with `run`, `item` and `answer in  Inbox, Alt+2` when the reply parked, `reason` when it failed, `redacted` when it holds a redacted token and `file` when it holds none of those.

### The Banner

The banner draws `! <n> pending approval · Alt+2 → inbox`, with `approvals` in the plural. It draws only when the inbox read has landed, the count of open unanswered items is above zero and no palette and no overlay is open. The tab key it names is read from the key table rather than typed twice.

### The Status Row

The status row draws one of four things. An exit hint outranks the rest: the first `Ctrl+C` or `Ctrl+D` press draws `Second <key> quits`, or `Second <key> quits and drops the unsent draft to <bot>` while a chat draft is unsent, shortened to `<key> again drops draft` when the row is too narrow, and the hint clears after two ticks. At rest it reads `<n> working · read <age> ago`, counting the `working` rows of the last good Activity read, and it draws nothing until that read lands. A failure or warning draws its first line in the error colour, with every control character replaced by `?`. A send that removed hidden characters from the draft draws `Removed <n> hidden characters before sending.` in the text colour, with `character` in the singular, because that line is a notice and not a failure. Only the first line is kept, so a stack trace cannot push the footer off the screen.

### The Overlay

The panel is titled ` Approval ` on an item with no options and ` Question ` on one with options, so a choice item is not read as a yes or no decision. It is capped at 100 columns and 17 rows and centred in the body, and it clears the body outside itself so no pane row shows under it. Its lines are the head, the question, the options, the grant when the item carries one and the answer line while typing. The head reads `<bot> · <state> · <age>`, where the age is taken from `expiresAt` on an expired item and from `at` otherwise. The rows are numbered from 1 and every one is drawn, so a row past the ninth is reached with the cursor. Text wraps at word breaks to the panel width and nothing is cut. `PgUp` and `PgDn` move the view by its own height, and the borders count the hidden lines as `↑n` and `↓n`. A gone item draws its options on one `options` line, or `options  none` when it has none.

The last inner row is the status line, and it reads one of five things: `ready`, `typing · single-key shortcuts paused`, `sending…  keys locked`, the refusal's first stderr line or `This item is no longer open. Esc closes.` A sending overlay dims every cell inside the panel and leaves only the close key live. A refusal draws its line in the error colour and leaves the answer keys live with the typed line kept.

The overlay's five states are `idle`, `typing`, `sending`, `refused` and `gone`. An item that is no longer open opens straight into `gone`, and a refresh that closes the item under an open overlay moves it to `gone` too.

### The Palette Panel

The panel is titled ` Commands `, capped at 100 columns and filling the body's height. Its top border carries `<n> of <matches>` on the right while a row is armed, `<matches> matches` while none is, and `0 matches` when the filter matches nothing. It draws a `/<filter>` line, a blank line and then the entries that fit, each as its name padded to nine columns and the line beside it, with the selected one carrying the focus mark and reverse video. A filter that matches nothing draws `Nothing matches <filter>.` under the blank line, so an empty panel never reads as a slow one. A command that acts on a bot draws its confirm line under the entries, and a line the panel cannot hold whole takes the whole view instead.

### The Too-Small Screen

Below the floor the frame draws one line and nothing else. Section 7 covers it.

---

## 5. THE FOUR PAYLOADS

The screen reads four surface payloads, one per data pane, and it reads them only through `bots <verb> --json`. It opens no file under the state root and it never rebuilds an index.

Each payload's envelope key, `rows`, `groups`, `items` or `routines`, is required. A payload without it is a parse error and a failed read, never an empty list, so a verb that stops printing its rows is visible rather than drawn as a quiet day. Every other key is optional and takes its default.

### `bots status --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read. An absent key reads as `1` |
| `builtAt` | string or null | The header's index age, only when `updatedAt` is absent |
| `updatedAt` | string or null | The header's index age and the age in the stale flag |
| `stale` | boolean | Draws the stale flag when true |
| `rows` | array | The header's bot count and the needs-you rows the banner reads |
| `rows[].kind` | string | A row counts as a bot only when this is `bot` |
| `rows[].identity` | string | Read and not drawn |
| `rows[].botId` | string | Read and not drawn |
| `rows[].state` | string | Read and not drawn |
| `rows[].path` | string or null | Read and not drawn |
| `rows[].itemId` | string or null | Read and not drawn |
| `listeners` | array | The header's listener flag, one entry per configured channel |
| `listeners[].channel` | string | A channel the flag names when its `state` is `down` |
| `listeners[].state` | string | A listener is flagged only when this is `down` |
| `listeners[].identity` | string | Read and not drawn |
| `listeners[].since` | string or null | Read and not drawn |

Every other key in the payload is ignored, `indexPath`, `staleIdentities`, `duplicateRoots`, `notes`, the launchd block and the last-run block included.

### `bots activity --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read |
| `groups` | array | The pane title's group count, in payload order |
| `groups[].id` | string | Read and not drawn |
| `groups[].title` | string | The group's heading line |
| `groups[].rows` | array | The pane title's row count and the rows themselves |
| `rows[].botId` | string | The row's first column padded to 17 and the detail's `bot` |
| `rows[].identity` | string | The detail's `identity` |
| `rows[].state` | string | The row's marker, its state word and the detail's `state` |
| `rows[].at` | string | The row's time column and the detail's `at` |
| `rows[].actor` | string or null | The detail's `actor`, `-` when null |
| `rows[].runId` | string or null | The detail's `runId`, `-` when null |
| `rows[].schedule` | string or null | The time column on a `recurring` row, the age of `at` when null |

A group with no rows is left out of the title's count and out of the list. A group whose `id` the screen does not know is drawn in payload order under its own `title`.

### `bots inbox --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read |
| `items` | array | The pane title's counts, the rows and the banner |
| `items[].id` | string | The selection key, the overlay's captured id and the answer's target |
| `items[].botId` | string | The row's first column, the detail's `botId` and the overlay's head |
| `items[].kind` | string or null | The detail's `kind`, `decision` when null |
| `items[].question` | string | The row's last column and the overlay's question line |
| `items[].state` | string | The gutter mark, the state word and the title's counts |
| `items[].at` | string | The time column on an open row, the detail's `at` and the overlay's age |
| `items[].options` | array or null | The detail's `options` and the choice overlay's numbered rows. A null reads as empty |
| `items[].expiresAt` | string | The time column on an expired row and the detail's `expiresAt` |
| `items[].grants` | object or absent | The overlay's `grant` line and the detail's `grant` line, drawn only when present |
| `items[].grants.kind` | string | The grant line's kind |
| `items[].grants.rung` | string | The grant line's rung |

`createdAt` and `answer` are ignored. The screen never asks for `--all`, so an answered item never arrives in this payload and the answered row it draws comes from the answer's own result.

### `bots routines --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read |
| `routines` | array | The pane title's count and the rows |
| `routines[].botId` | string | The selection key, the row's first line and the detail's `botId` |
| `routines[].what` | string | The detail's `what` |
| `routines[].starts` | array | The row's start phrase and the detail's `starts` |
| `starts[].summary` | string or null | The start phrase, ahead of `expression` and `kind` |
| `starts[].expression` | string or null | The start phrase when `summary` is absent |
| `starts[].kind` | string | The start phrase when both are absent |
| `starts[].name` | string or null | Read and not drawn |
| `routines[].does` | string | The row's `does` and the detail's `does` |
| `routines[].until` | string or null | The row's quoted `until` and the detail's `until`, `-` when null |
| `routines[].untilMetAt` | string or null | The detail's `untilMetAt`, `-` when null |
| `routines[].failureStreak` | integer | The row's `streak` and the detail's `streak` |
| `routines[].nextFireAt` | string or null | The row's `next` part and the detail's `nextFire`, `-` when null |
| `routines[].lastRun` | object or null | The row's `last` part, its `outcome`, and the detail's `lastRun`, `-` when null |
| `routines[].lastFire` | object or null | The detail's `lastFire`, `-` when null |
| `routines[].missed` | object or null | The detail's `missed`, `-` when null |
| `routines[].switch` | string | The row's `state` and the detail's `switch` |

### The Version Rule

The binary's contract major is one constant, and `bots-ui --version` prints `bots-ui <crate version> contract 1`. The `ui` verb compares that number with its own copy before it hands over the terminal, so a screen built against another contract never starts.

Every payload carries `version`, an integer contract major. A payload whose `version` is above the one the screen reads is a failed read, and the status row line reads `bots-ui: <verb> --json speaks version <n>, the screen reads version 1`. The rows from the last good read stay on screen and the pane title carries `stale <n>m`, so a newer runtime is visible rather than silently misread.

A `version` at or below the one the screen reads is accepted. An absent `version` reads as `1`, which is what a `status` payload without the key gets.

Adding a key or adding a value to an enum is not a version change. The screen ignores every key it does not know, because its payload types never refuse an unknown field, and a missing optional key takes its default. Removing a key, renaming one, changing its type or making a non-null key nullable is a version change.

An enum value the screen does not know is kept as its raw text and drawn with the `?` marker. It is never a failed read, so a runtime that adds a state is visible on the screen the day it ships.

---

## 6. THE THREAD MODEL AND THE ANSWER PATH

### The Four Threads

| Thread | Runs | Owns | Never does |
|--------|------|------|------------|
| The draw thread | `app.rs`, `state.rs`, `keys.rs`, `screens/`, `components/`, `layout/` and `style/` | The terminal and its guard, the state, the receiving end of the message channel and the sending end of the job channel | Start a process, open a file or block on anything but the message channel |
| The input thread | `event.rs` | The crossterm reader, the tick timer and the signal flag | Touch the state or draw |
| The read worker | `data.rs` and `cli.rs` | The job queue and the one running read, answer or verb child | Touch the state or draw |
| The chat worker | `data.rs` and `cli.rs` | Its own job queue and the one running chat send | Touch the state or draw |

There is one message channel. Its sender is cloned once to the input thread, once to the read worker and once to the chat worker, and every message the reducer sees arrives on it. The read worker's job channel carries `Effect::Fetch`, `Effect::FetchConversation`, `Effect::ListConversations`, `Effect::Answer` and `Effect::Verb` and nothing else. The chat worker's job channel carries `Effect::ChatSend` and `Effect::ChatSendTo` and nothing else.

The draw thread takes one message with a blocking receive, drains every message already waiting, reduces each and then draws once, so a burst of replies costs one draw.

### How Results Come Back

| Message | Carries | What the reducer does |
|---------|---------|-----------------------|
| `Fetched` | The surface, the generation and the payload or the composed failure | Stores the payload or the failure line, and reconciles the selection and the overlay |
| `Answered` | The item id, the text, the scope and the outcome | Clears the pending mark, puts the outcome word on the row and moves the overlay |
| `ChatSent` | The bot, the text and the outcome | Clears the send in flight, puts a refused draft back and reads the transcript again |
| `ConversationsListed` | The bot and the payload or the composed failure | Keeps the list when it still belongs to the chosen bot, and puts a failed read's line in the status row |
| `ThreadLost` | The thread's name | Quits with code 1 |

A generation is per surface, and a reply whose generation is older than the newest fetch issued for that surface is dropped. A refresh never issues a fetch for a surface already in flight, so no reply is dropped in normal running and the check stays as a guard. An answer result carries no generation, so it is never dropped.

An answer jumps ahead of queued reads. Before each job the read worker moves every waiting job into a local queue and takes an answer first, so an answer waits at most one read.

### The Deadlines

A read has a 10-second deadline and is killed at it, with the line `bots-ui: <verb> timed out after 10s`. The child leads its own process group, so the kill reaches a grandchild that still holds the pipes open. A read the quit flag stops is not a timeout and keeps its own line, `bots-ui: <verb> stopped at quit`, so a quit is never reported as a slow verb.

An answer has a 30-second deadline and it is not a kill. The worker stops waiting, reports `bots-ui: answer timed out after 30s, it may have landed` and leaves the child running, because a kill could land between the item write and the print and turn a landed answer into a reported failure. The command travels separately. The panel draws `Re-run: <command>` wrapped to the panel width above the status line, and `PgDn` pages the view to it when the panel is too short. The status row appends ` Re-run: <command>` only when the whole line fits the row. The command is the one the overlay sent, so a second attempt does not have to be rebuilt by hand.

A chat send has no deadline of its own. The chat worker waits for the child however long the run takes, because the run's own bound ends it.

A read that exits 0 and writes stderr still returns its payload, with the first stderr line kept as a warning, so the lines a verb writes about an item it could not read reach the status row.

### The Tick and the Poll

The input thread sends a `Tick` each second, and the reducer's own cadence issues the reads every 5 seconds while something changes and every 10 seconds once a poll found nothing new. The first tick is due, so the first refresh fires as soon as the screen opens. A tab switch refreshes too. A key, a paste, a landed answer, a verb or a chat send, a failed read and a read whose rows changed all bring the 5-second poll back, and a key pulls the next poll to at most 5 seconds away. The tick is once a second rather than once every 5 seconds so the header's index age moves in whole seconds.

The first poll asks for the status payload alone, because a status read is the only one that names the screen's own identity and every other read would draw another checkout's rows until one lands. Every later refresh reads the inbox, the active tab's surface and then the status payload. The chat surface is read only when a bot is chosen.

When the inbox and at least one other surface are due, the refresh issues one `inbox --json --with <tab>,status` call, so one child answers them all and a refresh costs one process rather than one per surface. The chat tab keeps its own `chat --transcript` child beside it, and a surface that is the only one due keeps its plain read.

### The Chat Read

The chat pane reads a fifth payload, `bots chat --transcript --json --repo <repo> -- <bot>`, on the read worker under the same 10-second deadline. Its three keys are `version`, `conversationId` and `messages`, and each message carries `id`, `botId`, `role`, `text`, `at`, `runId` and `by`. The read fails when `conversationId` is not the chosen bot, so a reply for the bot left behind is never drawn as the new bot's conversation.

The picker reads a sixth payload, `bots chat --list --json --repo <repo> -- <bot>`, on the read worker under the same deadline. Its three keys are `version`, `botId` and `conversations`, and each conversation carries `conversationId` and `lastMessageAt`, newest first. The read fails when `botId` is not the bot it asked for, so one bot's list is never drawn under another. The verb lists the conversations that hold one of the bot's messages, it is a read that stays open inside a bot run, and it refuses `--message`, `--transcript` and `--conversation`. Its usage line is `chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]`.

The first read of a bot's conversation fills the typing history from its own human messages, one entry per distinct line, so `Up` recalls what was said before the screen opened. A later read of the same bot leaves the history alone, so the lines sent since stay in it.

### The Answer Path

`Enter` on the Inbox tab opens the overlay and captures the item id, the options and the item as it stood. Every answer from that overlay carries the captured id, so a refresh that reorders rows cannot retarget the answer.

| Key | Text sent | Scope |
|-----|-----------|-------|
| `y` | `approve` | `--scope once` |
| `n` | `deny` | `--scope deny` |
| `1` to `9` | The row at that position, which is `approve` on `Approve once` and `deny` on `Deny` | `--scope once`, or `--scope deny` on `Deny` |
| `Enter` on a list row | The row under the cursor, as its digit sends it | `--scope once`, or `--scope deny` on `Deny` |
| `Enter` in typing | The typed line | `--scope once` |

The call is `<program> answer --scope <once|deny> --repo <repo> -- <item-id> <text>`. The child runs with stdin null and in its own process group, and the argv never carries `--as`.

The overlay moves to `sending` and the item id goes on the pending list, so every answer key is a no-op until the reply lands. A landed answer closes the overlay and puts the outcome word on the row: `denied` for a deny, `approved` for an approve and `answered` for a typed line or a picked option. A successful answer issues no read of its own, because the inbox read filters answered items out and an immediate read would drop the row before the word could be read. The row keeps its word until the next successful inbox read, which is the next 5-second poll.

A refusal keeps the overlay open. A refusal named `item-unknown`, `item-expired` or `item-answered-differently` moves it to `gone`. Any other refusal moves it to `refused` with the first stderr line in the panel and in the status row, and the answer keys are live again with the typed line kept, so a retry does not retype it.

### Quitting

`Ctrl+D` quits on a second press in every context but the too-small screen, and `Ctrl+C` does the same in `main` and `inbox`, the first press drawing the exit hint in the status row. A closed input and a termination signal quit at once. The loop sets the shared flag the read worker watches, drops the job sender, draws nothing more and returns the code. The read worker kills a running read and drops every queued read, and it starts a queued answer detached without waiting for it, because the write completes after the screen exits. The chat worker's sender is dropped and its thread is not joined, so a send in flight keeps running and appends its reply to the conversation file.

The terminal title reads `bots`, or `! <n> waiting - bots` while items wait, and it is rewritten only when the count of open items changes. The guard saves the terminal's own title on entry and puts it back on exit.

The exit code is 0 for a normal quit, 1 for a lost thread or an unrecoverable terminal error, 2 for an argv the binary cannot parse, 101 for a panic on the draw thread and 128 plus the signal number for a signal.

---

## 7. THE SIZE FLOOR

The screen draws in a terminal of at least 24 columns and 8 rows. Below either bound the frame draws one line, `Too small · Ctrl+D exit`, and nothing else, and the too-small context binds `Ctrl+D` alone.

| Size | What draws |
|------|------------|
| 24 columns by 8 rows | The seven bands, with a one-row body |
| 119 columns | The list only, with no detail column |
| 120 columns or wider | The list and a 47-column detail column beside a `│` rule |
| Below 24 columns or below 8 rows | The one too-small line |

The detail column takes 48 columns from the body, one for the rule and 47 for the text, so a body narrower than 120 columns draws the list across its whole width. The overlay and the palette panels clip to the body when it is shorter than they are, and the overlay's view scrolls inside the panel rather than dropping a line.

---

## 8. RELATED RESOURCES

- [Bot Status and Inbox](./status-and-inbox.md) - The `bots status` and `bots inbox` verbs the header, the inbox pane and the banner read.
- [Bots Run Mode](../../skilled-bot-execution/SKILL.md) - The run mode that answers an inbox item when the screen is not open.
- [Bots Status Mode](../SKILL.md) - The mode this reference belongs to, with its read-only boundary.
