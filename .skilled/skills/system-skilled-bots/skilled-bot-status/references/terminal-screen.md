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
version: 1.0.58.0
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

One key table feeds the status bar's keys, one payload feeds each pane and the draw thread starts no process.

### Boundaries

- **In scope**: the `bots ui` screen as the crate in `.skilled/skills/system-skilled-bots/runtime/bots-tui` draws it today, its keys, its glyphs, its panes, its payloads, its threads and its size floor.
- **Out of scope**: what the verbs themselves do, which the status, run and create modes own, plus the frame fixtures under `design/` that the frame tests read.

### Key Sources

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` - the key table, the eleven contexts and the menu entries.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/` - the style sheet, its three colour tiers, its surface pairs, the glyph table and the ASCII stand-ins.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs` - the terminal guard, the start-up background query and the synchronized-output bracket.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/` - the sanitiser and the one age formatter.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/` - the three bands, the body split, the pane geometry and the docked panels.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/` - the shell's draw order and the four pane bodies.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/` - the top bar, the tab row, the pane rule, the bots sidebar, the status line, the footer keys, the composer, the turn and the docked panels.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/` - the reducer, the context stack, the pane states and the answer path.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/` - the two workers and the calls they run.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs` - the payload types and the timestamp parser.
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/` - the sample payloads the frame tests draw.

---

## 2. KEY BINDINGS

A key that is not in a table below is not bound, and a key that is in one is drawn in the frame that binds it. The label column is part of the binding rather than a caption added later.

### The Eleven Contexts

| Context | Where it is | What it binds |
|---------|-------------|---------------|
| `main` | The Activity, Routines and Chat tabs, no overlay, no palette and no help panel | Tabs, the command menu, help, refresh, redraw, suspend, quit and the Chat tab's scroll, type and picker keys |
| `inbox` | The Inbox tab, no overlay, no palette and no help panel | Tabs, list movement, open, the command menu, help, refresh, redraw, suspend and quit |
| `list` | Any pane with rows, inside `main` or `inbox` | Up, Down, `j`, `k`, PgUp, PgDn, Enter and `d`, where Enter opens on the Inbox tab and drills on Activity and Routines and `d` opens the selected row's detail where the body draws no detail column |
| `detail` | The selected row's detail, open over the whole body | `d`, `Esc`, `Ctrl+D`, `Ctrl+L` and `Ctrl+Z` |
| `overlay` | The decision or choice overlay, open | `Up`, `Down`, `t`, `y`, `n`, `1` to `9`, typing, Enter, Backspace, Esc, Left, Right, Home, End, PgUp, PgDn, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `palette` | The command menu, open | Typing to filter, Backspace, Up, Down, Enter, Esc, `y` on the confirm line, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `help` | The key help panel, open | Up, Down, PgUp, PgDn, `?`, Esc, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `themes` | The theme list, open under the pane | Up, Down, Enter, Esc, Ctrl+L, Ctrl+Z, Ctrl+D |
| `health` | The health page, open under the pane | Up, Down, PgUp, PgDn, Esc, `Alt+S`, Ctrl+C, Ctrl+L, Ctrl+Z, Ctrl+D |
| `chat` | The Chat tab, after `Enter` or `b` in `main` | Typing mode and picking mode, each with its own keys |
| `too-small` | Below 24 columns or 8 rows | Ctrl+D only |

The reducer resolves a key against a stack of contexts, and the stack is one of eleven shapes: `[too-small]`, `[overlay]`, `[palette]`, `[help]`, `[health]`, `[themes]`, `[detail]`, `[inbox, list]`, `[main, list]`, `[main]` on the Chat tab and `[chat]` in typing or picking mode. A context is exclusive, so while an overlay is open no `main` key is bound and `Alt+2` does nothing until it closes. That is what keeps one key from meaning two things.

A key with no binding does nothing. It never denies and never approves, so a mistyped key cannot answer an item. `Tab`, `Shift+Tab`, `Delete`, `q` and `Ctrl+Tab` are unbound, and the mouse is unbound under `--no-mouse`.

A bracketed paste is one message and never a key. In the overlay's typing mode it is appended to the typed line, with each carriage return or line feed written as one space, and in the chat pane's typing mode it is appended to the draft at the caret, keeping its line feeds. A paste of more than ten lines lands in the draft as one chip, `[pasted N lines]`, and the send replaces the chip with the whole paste. The chip is one unit: the caret steps over it, a delete whose range touches it takes it whole, with `Ctrl+W` and `Ctrl+K` keeping it for `Ctrl+Y`, and its paste is kept while the draft, the stash, the draft kept aside during history recall or the put-back text holds it. `Ctrl+U` keeps the whole paste as the history line. Everywhere else it does nothing, so a pasted `y` cannot approve and a pasted line feed cannot open the selected row.

### The Shell Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Alt+1` | main, inbox, chat typing | Select the Activity tab | `Alt+1..4 tabs` | 1, help in chat typing |
| `Alt+2` | main, inbox, chat typing | Select the Inbox tab | `Alt+1..4 tabs` | 1, help in chat typing |
| `Alt+3` | main, inbox, chat typing | Select the Routines tab | `Alt+1..4 tabs` | 1, help in chat typing |
| `Alt+4` | main, inbox, chat typing | Select the Chat tab | `Alt+1..4 tabs` | 1, help in chat typing |
| `[` | main, inbox | Select the previous tab, wrapping from the first to the last | `[ ] cycle` | help |
| `]` | main, inbox | Select the next tab, wrapping from the last to the first | `[ ] cycle` | help |
| `/` | main, inbox | Open the command menu | `/ commands` | 2 |
| `Ctrl+P` | main, inbox | Open the command menu | `Ctrl+P commands` | help |
| `?` | main, inbox | Open the key help panel | `? help` | 2 |
| `r` | main, inbox | Read the visible tab again at once | `r refresh` | help |
| `Ctrl+C` | main, inbox | Ask to quit, the first press drawing the exit hint | `Ctrl+C exit` | help |
| `Ctrl+L` | main, inbox | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | main, inbox | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | main, inbox | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |
| `Alt+T` | main | Open the theme list, which previews each theme as the cursor moves | `Alt+T theme` | help |
| `Alt+S` | main, inbox | Open the health page: what each bot and listener needs | `Alt+S health` | help |
| `Alt+H` | main, Chat tab | Turn the colouring of a reply's fenced code blocks off and back on | `Alt+H highlight` | help |
| `Alt+N` | main, inbox, chat typing and picking, overlay | Open the next item that waits on an answer on the Inbox tab, after the open prompt's item and wrapping, or the oldest one with no prompt open. A prompt it opened moves on to the next waiting item once its answer lands | `Alt+N next waiting` | help |
| `Alt+J` | main, inbox, chat typing and picking | Show the next bot in the bots column's order, wrapping: on Chat its conversation, on a list its first row | `Alt+J/K bots` | help |
| `Alt+K` | main, inbox, chat typing and picking | Show the previous bot in the bots column's order, wrapping | `Alt+J/K bots` | help |
| `a` | main, inbox, a failed run of a chat bot in reach | Open the Chat tab on that bot with the unsent line `Run <run id> failed: <reason>. What went wrong?` in the composer, in typing mode unless a refusal holds the composer; `Enter` sends it. A draft already there goes to the empty stash with a notice naming `Ctrl+S`, or stays with a notice when the stash holds one | `a ask` | 1 |

### The List Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | list | Move the selection up one row | `↑↓ select` | 1 |
| `Down` | list | Move the selection down one row | `↑↓ select` | 1 |
| `k` | list | Move the selection up one row | `↑↓ select` | 1 |
| `j` | list | Move the selection down one row | `↑↓ select` | 1 |
| `PgUp` | list | Move the selection up one page | `PgUp/PgDn page` | help |
| `PgDn` | list | Move the selection down one page | `PgUp/PgDn page` | help |
| `d` | list, no detail column beside the list, no detail open | Open the selected row's detail over the whole body | `d detail` | help |
| `d` | main, Chat tab | Open the conversation's fields in a panel docked under the transcript at every width | `d detail` | help |
| `Enter` | list, Inbox tab only | Open the selected item's overlay | `Enter open` | 1 |
| `Enter` | list, Activity tab, a needs-you row selected | Drill into the selected row, opening the oldest open item of its bot | `Enter answer` | 1 |
| `Enter` | list, Activity and Routines tabs | Drill into the selected row | `Enter open` | help |
| `Esc` | main, inbox, a drill pending | Return to the tab and row the drill left | `Esc back` | 1 |

The selection is the pane's row key and never a row index, so the 5-second poll can reorder rows without moving the selection under the operator's finger. When the selected key is no longer in the list the selection falls to the nearest surviving row.

`Enter` drills on Activity and Routines. On Activity it opens the oldest open inbox item of the bot a `needs_you` row names, and a row in any other state does nothing. On Routines it shows the routine's last run on Activity, and a routine with no last run does nothing.

After a drill, `Esc` in the main screen or the inbox returns to the tab and row the drill left. Until then the status bar shows `Esc back` and the tab bar shows a muted crumb after the tabs, for example `from Routines`, where the bar still fits it. On a narrow bar the crumb gives way, so the tab labels and the header's right-hand text stay. The one exception is the read age: a full row with a drill pending drops the read age to keep the crumb, while a warning flag or the `<n> waiting elsewhere` count keeps its place. The first `Esc` closes an open prompt, menu, help panel or detail and keeps the way back, and the next `Esc` returns. A tab key (`Alt+1..4`, `[` or `]`) or the menu's `bot` command drops the way back. With no drill pending `Esc` does nothing there.

### The Detail Keys

On Activity, Inbox and Routines, `d` opens the selected row's detail over the whole body when the body draws no detail column beside the list, which is below 100 columns with no bots sidebar. `d` or `Esc` closes it and returns to the list with the same row selected, and from 100 columns `d` does nothing, because the detail column is already drawn. The open detail is its own context, named `detail`, and only the keys below bind inside it. On the Chat tab `d` opens the conversation's fields in a panel docked under the transcript at every width, and the same keys close it.

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `d` | detail | Close the detail and return to the list with the same row selected | `d/Esc close` | 1 |
| `Esc` | detail | Close the detail and return to the list with the same row selected | `d/Esc close` | 1 |
| `Ctrl+D` | detail | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |
| `Ctrl+L` | detail | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | detail | Suspend the screen to the shell | `Ctrl+Z suspend` | help |

The detail's bar reads `d/Esc close` and then `Ctrl+D exit`, and help lists `d detail` on a narrow list.

### The Overlay Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | overlay, not typing, not gone, not sending | Move the cursor up one row | `↑↓ move` | 1 |
| `Down` | overlay, not typing, not gone, not sending | Move the cursor down one row | `↑↓ move` | 1 |
| `1` to `9` | overlay, not typing, not gone, not sending | Pick the row at that position and answer with it | `1-9 pick` | 1 |
| `t` | overlay, not typing, not gone, not sending | Enter text mode | `t type` | 1 |
| `n` | overlay, not typing, not gone, not sending | Answer `deny` with `--scope deny` | `n deny` | 1 |
| `y` | overlay, no options, not typing, not gone, not sending, no confirm line | Answer `approve` with `--scope once`, and only while the last line of the question is in view | `y approve once` | 1 |
| `Enter` | overlay, confirm line | Answer `approve` with `--scope always` for one hour, and only while the confirm line is in view | `Enter confirm` | 1 |
| `Esc` | overlay, confirm line | Close the confirm line and go back to the list, writing nothing, with the cursor left on the grant row | `Esc back` | 1 |
| any printable character | overlay, typing | Append it to the typed line | `type answer` | 1 |
| `Enter` | overlay, typing | Send the typed line with `--scope once`, unless it is blank after trimming | `Enter send` | 1 |
| `Backspace` | overlay, typing | Delete the last character of the typed line | `Bksp delete` | 1 |
| `Esc` | overlay, no confirm line | Close the overlay and write nothing | `Esc close` | 1 |
| `Left` | overlay, typing | Move the caret one character left | `←→ Home End move` | 2 |
| `Right` | overlay, typing | Move the caret one character right | `←→ Home End move` | 2 |
| `Home` | overlay, typing | Move the caret to the start of its line | `←→ Home End move` | 2 |
| `End` | overlay, typing | Move the caret to the end of its line | `←→ Home End move` | 2 |
| `Ctrl+A` | overlay, typing | Move the caret to the start of its line | `Ctrl+A/E line ends` | help |
| `Ctrl+E` | overlay, typing | Move the caret to the end of its line | `Ctrl+A/E line ends` | help |
| `Ctrl+W` | overlay, typing | Delete the word before the caret and keep it for `Ctrl+Y` | `Ctrl+W delete word` | help |
| `Ctrl+K` | overlay, typing | Delete from the caret to the end of its line and keep it for `Ctrl+Y` | `Ctrl+K delete to end` | help |
| `Ctrl+Y` | overlay, typing | Put back the text the last `Ctrl+K` or `Ctrl+W` removed | `Ctrl+Y put back` | help |
| `Alt+B` | overlay, typing | Move the caret one word back where the terminal sends Option as Meta | `Alt+B/F word` | help |
| `Alt+F` | overlay, typing | Move the caret one word forward where the terminal sends Option as Meta | `Alt+B/F word` | help |
| `Alt+D` | overlay, typing | Delete the word after the caret where the terminal sends Option as Meta | `Alt+D delete next word` | help |
| `Enter` | overlay, not typing, not gone, not sending | Pick the row under the cursor and nothing when no row is under it | `Enter pick` | 2 |
| `PgUp` | overlay | Move the view up its own height | `PgUp/PgDn page` | help |
| `PgDn` | overlay | Move the view down its own height | `PgUp/PgDn page` | help |
| `Ctrl+C` | overlay | Close the overlay and write nothing | `Ctrl+C close` | 2 |
| `Ctrl+L` | overlay | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | overlay | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | overlay | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

Both shapes draw one numbered list. A decision lists `Approve once`, `Deny` and `Type an answer…`, and a choice lists each option, `Deny` and `Type an answer…`. The cursor starts on no row, so `Enter` does nothing until `Up` or `Down` moves it. `y` binds on a decision only, so a decision offers `y approve once` and a choice does not. `t` and `n` bind on both shapes. In text mode every single-key shortcut is paused, so an answer may begin with `y` or `n` and still be the first letter of the answer.

### The Chat Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | main, Chat tab | Move the transcript window up one line, counted from the lines the window draws. Where the newest reply is taller than the window the first `Up` keeps the same lines in view and gives the last row to a `Jump to bottom` line, and each further `Up` brings one earlier line in | `↑↓ scroll` | 1 |
| `Down` | main, Chat tab | Move the transcript window down one line, coming to rest rather than onto the lines a reply taller than the window leaves under it | `↑↓ scroll` | 1 |
| `PgUp` | main, Chat tab | Move the transcript window up one window less one line, so the first line it drew is the last line it draws. A page up from the window at rest ends on the line that window opened on | `PgUp/PgDn page` | help |
| `PgDn` | main, Chat tab | Move the transcript window down one window less one line, keeping one line in view, and to rest rather than onto the lines a reply taller than the window leaves under it | `PgUp/PgDn page` | help |
| `Home` | main, Chat tab | Jump to the first message | `Home End jump` | help |
| `End` | main, Chat tab | Jump to the newest message and follow new ones again | `Home End jump` | help |
| `Ctrl+F` | main or chat typing, Chat tab | Open the transcript search line: typing highlights every match, `Backspace` deletes, `Enter` jumps to the newest match, then `n` and `N` step to the next older and newer one while the line reads `n N match`, and `Esc` closes it with the scroll put back. No match moves nothing and the line says so. The draft stays as it was | `Ctrl+F search` | help |
| `Ctrl+R` | chat, typing | Open the history search line over the lines sent before, newest first, setting the draft aside: typing narrows to the newest line holding the text and shows it in the draft, `Backspace` deletes, `Ctrl+R` again steps to the next older match, `Enter` keeps the match in the draft and sends nothing, `Esc` puts the draft back. No match leaves the draft as it was | `Ctrl+R search history` | help |
| `Ctrl+O` | main or chat typing, Chat tab | Open the transcript viewer: the whole transcript full screen, read-only, a turn taller than the pane included | `Ctrl+O transcript` | help |
| `Up`, `Down`, `PgUp`, `PgDn`, `Home`, `End` | the transcript viewer | Scroll by a line or a window, or jump to the first or the newest line | `↑↓ scroll`, `PgUp/PgDn page`, `Home End jump` | the viewer's line |
| `Esc`, `Ctrl+O` | the transcript viewer | Close the viewer; the Chat window and the draft are as they were | `Esc/Ctrl+O close` | the viewer's line |
| `Enter` | main, Chat tab | Enter typing mode, keeping the draft | `Enter type` | 1 |
| `b` | main, Chat tab | Open the bot picker | `b bot` | 2 |
| `t` | main, Chat tab, a bot chosen | Open the rename prompt for the conversation on screen above the composer: typing fills it, `Backspace` deletes, `Enter` runs `bots chat --rename <title>` (with `--conversation <name>` on a named conversation) and `Esc` closes it with nothing run. A refusal shows on the notice row | `t title` | 2 |
| `?` | chat, typing, the draft empty | Open help | `? every key` | 1 |
| any printable character | chat, typing | Append it to the draft at the caret | `type message` | help |
| `Enter` | chat, typing, no send in flight | Send the draft, unless it is blank after trimming | `Enter send` | 1 |
| `Enter` | chat, typing, a send in flight, no line queued | Hold the draft as one queued line to the same bot and conversation, drawn muted directly above the composer, and send it as typed when the send returns. With a line already queued `Enter` does nothing and the draft stays. A send that fails sends no queued line: both go back to the draft, the failed one first. No key edits a queued line, and a click on it focuses the composer | `Enter queue` | 1 |
| `@` | chat, typing, at a word start | Type `@` and open the list directly above the composer. Once a letter follows the `@` it first offers each listed bot's alias, then its id, as `@<name>` rows for the names that start with the typed text. Then come the start folder's files from one `git ls-files --cached --others --exclude-standard` inside a repository or a four-level walk outside one (each with a two-second limit, no files on a failure), dot paths left out, sorted, every path read and at most 200 matches shown, no file read | `@ file` | help |
| Printable keys, `Backspace` | the file list | Edit the text after `@` and narrow the list; a space, or a `Backspace` that removes the `@`, closes it | none | - |
| `Up`, `Down` | the file list | Move the highlight | `↑↓ move` | the list's key row |
| `Enter` | the file list | Put the highlighted `@<name>` row, or the highlighted relative path, in place of the `@` and its text, sending nothing. With no match the list shows `no files` and `Enter` closes it, keeping the text | `Enter insert` | the list's key row |
| `Esc` | the file list | Close the list and keep the typed `@` and its text | `Esc close` | the list's key row |
| `Ctrl+G` | chat, typing | Write the draft to an owner-only temporary file, step the screen aside as `Ctrl+Z` does, run `VISUAL` or else `EDITOR` on it, read the file back as the draft and remove it. With neither variable set, or an editor that does not start or exits non-zero, the status bar says so and the draft stays | `Ctrl+G editor` | help |
| `Up` | chat, typing | Move the caret up a draft row, and recall the previous sent line from the first row | `↑↓ history` | help |
| `Down` | chat, typing | Move the caret down a draft row, and step to the next sent line or the kept draft from the last row | `↑↓ history` | help |
| `Backspace` | chat, typing | Delete the character before the caret, or the whole paste chip when the caret is just after one | `Bksp delete` | help |
| `Esc` | chat, typing | Leave typing and keep the draft | `Esc leave` | 1 |
| `Ctrl+U` | chat, typing | Clear the draft, keeping a non-blank one as the newest history line | `Ctrl+U clear` | help |
| `Ctrl+J` | chat, typing | Add a line feed to the draft | `Ctrl+J new line` | 1 |
| `Shift+Enter` | chat, typing | Add a line feed where the terminal grants disambiguated keys. Elsewhere it arrives as `Enter` and sends | `Shift+Enter new line` | help |
| `Alt+Enter` | chat, typing | Add a line feed where the terminal sends Option as Meta | `Alt+Enter new line` | help |
| `\` then `Enter` | chat, typing, a backslash just before the caret | Replace the backslash with a line feed in every terminal | `\ Enter new line` | help |
| `Ctrl+S` | chat, typing | Set the draft aside, bring the set-aside draft back or swap the two. The top edge of the composer's frame reads `stash` while a draft is set aside | `Ctrl+S stash` | help |
| `Ctrl+A` | chat, typing | Move the caret to the start of its line | `Ctrl+A/E line ends` | help |
| `Ctrl+E` | chat, typing | Move the caret to the end of its line | `Ctrl+A/E line ends` | help |
| `Ctrl+W` | chat, typing | Delete the word before the caret and keep it for `Ctrl+Y` | `Ctrl+W delete word` | help |
| `Ctrl+K` | chat, typing | Delete from the caret to the end of its line and keep it for `Ctrl+Y` | `Ctrl+K delete to end` | help |
| `Ctrl+Y` | chat, typing | Put back the text the last `Ctrl+K` or `Ctrl+W` removed | `Ctrl+Y put back` | help |
| `Alt+B` | chat, typing | Move the caret one word back where the terminal sends Option as Meta | `Alt+B/F word` | help |
| `Alt+F` | chat, typing | Move the caret one word forward where the terminal sends Option as Meta | `Alt+B/F word` | help |
| `Alt+D` | chat, typing | Delete the word after the caret where the terminal sends Option as Meta | `Alt+D delete next word` | help |
| `Left` | chat, typing | Move the caret one character left | `←→ Home End move` | help |
| `Right` | chat, typing | Move the caret one character right | `←→ Home End move` | help |
| `Home` | chat, typing | Move the caret to the start of its line | `←→ Home End move` | help |
| `End` | chat, typing | Move the caret to the end of its line | `←→ Home End move` | help |
| `Ctrl+C` | chat, typing | Leave typing and keep the draft | `Ctrl+C leave` | help |
| `Up` | chat, picking | Move the picker up one row, through the bots and the conversations under the chosen bot | `↑↓ select` | 1 |
| `Down` | chat, picking | Move the picker down one row, through the bots and the conversations under the chosen bot | `↑↓ select` | 1 |
| `Enter` | chat, picking | Choose the bot on a bot row, or read the conversation the row names | `Enter choose` | 1 |
| `Esc` | chat, picking | Return to main and keep the bot chosen before | `Esc close` | 1 |
| `Ctrl+C` | chat, picking | Return to main and keep the bot chosen before | `Ctrl+C close` | 2, not drawn: `Esc close` holds its action |
| `Ctrl+L` | chat | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | chat | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | chat | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

The `Enter type` row carries no condition on a bot being chosen, so the status bar draws it on the Chat tab whether or not one is. The key itself does nothing until a bot is chosen, because entering typing mode is guarded on the chosen bot. The pane's own body says `No bot chosen. Press b to choose one.` in that state, so the body and the footer disagree until a bot is picked.

### The Palette Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | palette, no confirm line | Move the selection up one entry | `↑↓ select` | 1 |
| `Down` | palette, no confirm line | Move the selection down one entry | `↑↓ select` | 1 |
| any printable character | palette, no confirm line | Append it to the filter | `type to filter` | 1 |
| `Backspace` | palette, no confirm line | Delete the last filter character | `Bksp delete` | 1 |
| `Enter` | palette, no confirm line | Run the selected entry, and on a key entry run what that key does in the context the menu was opened from | `Enter select` | 1 |
| `Esc` | palette, no confirm line | Close the menu | `Esc close` | 1 |
| `Enter` | palette, confirm line | Send the command the confirm line names | `Enter confirm` | 1 |
| `Esc` | palette, confirm line | Go back to the list, sending nothing | `Esc back` | 1 |
| `y` | palette, confirm line | Send the command the confirm line names | `y run` | help |
| `Ctrl+C` | palette | Close the menu | `Ctrl+C close` | 2 |
| `Ctrl+L` | palette | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | palette | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | palette | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

While the filter is open every printable key is text, so `[`, `]` and `?` filter the list instead of cycling tabs or reopening the menu. After its commands the menu lists the keys of the context it was opened from, each named by its key label, and `Enter open` and `r refresh` are two of them. A label that names several keys (`Alt+1..4` tabs, `[ ]` cycle, the arrow keys and `PgUp/PgDn` page) is not listed, and neither are the keys that open the menu or the two exit keys, which quit only on a second press of the same key. No prompt key such as approve or deny is ever listed, and a verb still waits on the confirm line.

### The Help Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | help | Scroll the panel up one row | `↑↓ scroll` | 1 |
| `Down` | help | Scroll the panel down one row | `↑↓ scroll` | 1 |
| `PgUp` | help | Scroll the panel up one page | `PgUp/PgDn page` | help |
| `PgDn` | help | Scroll the panel down one page | `PgUp/PgDn page` | help |
| `?` | help | Close the panel | `Esc/? close` | 1 |
| `Esc` | help | Close the panel | `Esc/? close` | 1 |
| `Ctrl+C` | help | Close the panel | `Ctrl+C close` | 2, not drawn: `Esc/? close` holds its action |
| `Ctrl+L` | help | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | help | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | help | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

The panel draws no title and no box. Every key draws one row: the key label, then a longer description of what the key does. A long description wraps under its own column. It lists the labels bound where it was opened, opening on the group for that context, and names a group for each mode the tab can reach: `Typing a message` and `Choosing a bot` on the Chat tab, `Answering a prompt` on the Inbox tab and `Command menu` everywhere. A section name heads its keys in the panel's one bold, and a row whose line is `help` is listed there and never drawn on the status bar.

### The Health Keys

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Up` | health | Scroll the page up one row | `↑↓ scroll` | 1 |
| `Down` | health | Scroll the page down one row | `↑↓ scroll` | 1 |
| `PgUp` | health | Scroll the page up one page | `PgUp/PgDn page` | help |
| `PgDn` | health | Scroll the page down one page | `PgUp/PgDn page` | help |
| `Esc` | health | Close the page | `Esc/Alt+S close` | 1 |
| `Alt+S` | health | Close the page | `Esc/Alt+S close` | 1 |
| `Ctrl+C` | health | Close the page | `Ctrl+C close` | 2 |
| `Ctrl+L` | health | Repaint the whole screen, changing no state | `Ctrl+L redraw` | help |
| `Ctrl+Z` | health | Suspend the screen to the shell | `Ctrl+Z suspend` | help |
| `Ctrl+D` | health | Ask to quit, the first press drawing the exit hint | `Ctrl+D exit` | 2 |

`Alt+S` in `main` or `inbox`, or the menu's `Alt+S health` entry, opens the page. It reads the status the screen already holds, starts no read and writes nothing. It docks at the bottom of the main pane under one rule, as tall as its title `Health` and its rows, and a page the pane cannot hold keeps its title and scrolls its rows. It draws one block for each bot that carries a detail or whose state word is not calm, where calm is no word or one of `ok`, `held`, `never-run` and `completed`, in the bots column's order: a heading with the bot's name and state word, then, indented under it, the other state words in `flags`, a checkout path that is `missing` or `unreadable`, `moved from <previous path> to <path>`, `needs reinstall:` with the reasons, `to fix it, run:` with the `fix` command on a row of its own, indented deeper so it copies whole, `held by <item id>`, and `launchd job not loaded: <label>` for each job whose presence is `not-loaded`. The screen never runs the command. After the bots comes one line per listener that is down, `listener down: <channel> (<identity>)`. With nothing to name the page reads `Nothing needs a look.`; before the first status read lands it reads `No status read has landed yet.`, a failed first read names its failure, and a failed later read keeps the older rows under a line that says so. Every string the payload carries passes through the same printable filter as every other drawn string. The flag at the top bar's right end does not change.

### The Too-Small Screen

| Key | Context | Action | Footer label | Line |
|-----|---------|--------|--------------|------|
| `Ctrl+D` | too-small | Quit with code 0 | `Ctrl+D exit` | 2 |

The too-small screen draws no footer, so that label reaches the operator only through the one line the screen draws. `Ctrl+C` is unbound there.

### The Footer

The keys draw on the status bar's one row, from its left edge. They stand three blank columns apart, or two for the whole row where that wide gap would not leave room for every key it could draw, and a key draws in the accent and in bold with the words after it muted. A label is drawn only when the whole row still fits, so a narrow terminal loses labels rather than cutting one in half.

The row holds the key table's first-line keys and then its second-line keys, in the table's order, one label per action, so a second key for the same action never takes the room of a key that does more. A label is kept by priority rather than from the right: `Ctrl+D exit` first, then `? help` and the selected row's own action, then the other close and quit keys, then the rest. The selected row's own action, `Enter answer` on a needs-you Activity row and `Enter open` on the Inbox tab, leads the row, so the key that acts on the row is the first label. The kept labels draw in that order, so a narrow row reads in the same order as a wide one. `Ctrl+C exit` is listed in help only, so the row names one exit key.

| Tab and mode | The keys, in the order they draw |
|--------------|----------------------------------|
| Activity | `Enter answer` while a needs-you row is selected, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help`, `Ctrl+D exit` |
| Inbox | `Enter open`, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help`, `Ctrl+D exit` |
| Routines | `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help`, `Ctrl+D exit` |
| Chat, main | `Alt+1..4 tabs`, `↑↓ scroll`, `Enter type`, `/ commands`, `? help`, `b bot`, `t title`, `Ctrl+D exit` |
| Chat, typing | `Enter send`, `Ctrl+J new line`, `Esc leave`, `? every key`, `Ctrl+D exit`, where `? every key` draws only while the draft is empty and `Enter queue` takes the place of `Enter send` while a send is out and no line is queued, neither of them drawing once a line is queued |
| Chat, picking | `↑↓ select`, `Enter choose`, `Esc close`, `Ctrl+D exit` |
| Overlay, decision | `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `y approve once`, `Esc close`, `Enter pick`, `Ctrl+D exit` |
| Overlay, choice | `↑↓ move`, `1-9 pick`, `t type`, `n deny`, `Esc close`, `Enter pick`, `Ctrl+D exit` |
| Overlay, typing | `type answer`, `Enter send`, `Bksp delete`, `Esc close`, `←→ Home End move`, `Ctrl+D exit` |
| Overlay, confirm line | `Enter confirm`, `Esc back`, `Ctrl+C close`, `Ctrl+D exit` |
| Overlay, sending or gone | `Esc close`, `Ctrl+D exit` |
| Palette | `↑↓ select`, `type to filter`, `Bksp delete`, `Enter select`, `Esc close`, `Ctrl+D exit` |
| Palette, confirm line | `Enter confirm`, `Esc back`, `Ctrl+C close`, `Ctrl+D exit` |
| Detail | `d/Esc close`, `Ctrl+D exit` |
| Themes | `↑↓ preview`, `Enter keep`, `Esc restore`, `Ctrl+D exit` |
| Help panel | `↑↓ scroll`, `Esc/? close`, `Ctrl+D exit` |

While a drill is pending `Esc back` joins the row after the tab keys. `[ ] cycle`, `PgUp/PgDn page`, `Ctrl+P commands`, `Alt+T theme`, `Ctrl+F search`, `Ctrl+O transcript`, `Alt+N next waiting`, `Alt+J/K bots`, `d detail`, the readline keys, `Shift+Enter`, `Alt+Enter`, the backslash before `Enter` and `Ctrl+S` are listed in help only and never draw on the row.

At 80 columns the Chat tab draws `Alt+1..4 tabs`, `↑↓ scroll`, `Enter type`, `/ commands`, `? help`, `b bot` and `Ctrl+D exit`, and at the 24-column floor it draws `? help` and `Ctrl+D exit`, because `Ctrl+D exit` and `? help` are kept first and every other label joins only while the whole row still fits. `Enter open` and `Enter answer` take the priority of `? help`, so a narrow Inbox or Activity row keeps them and drops the tab keys first.

### The Menu Entries

The menu lists its commands, then one `answer` entry per waiting item, then the keys of the context it was opened from, which is `main`, `inbox` or `list`, and it lists only the entries that run where it was opened:

| Entry | Runs |
|-------|------|
| `run` | Send `bots run -- <bot>` after the confirm line |
| `stop` | Send `bots stop -- <bot>` after the confirm line, which ends the bot's run in flight |
| `pause` | Send `bots pause -- <bot>` after the confirm line |
| `resume` | Send `bots resume -- <bot>` after the confirm line |
| `enable` | Send `bots enable -- <bot>` after the confirm line |
| `disable` | Send `bots disable -- <bot>` after the confirm line |
| `print` | Write the shown conversation to the shell as plain text once the screen exits cleanly: each operator line after `> `, each reply as written, a blank line between turns. An empty conversation writes one line on stderr instead |
| `Enter open` | Open the selected item's prompt on the Inbox, and drill into the selected row on Activity and Routines |
| `bot` | Choose the bot and show it on the Chat tab |
| `filter` | Keep the opening list's rows whose bot id contains the text after the command word |
| `answer` | Land where `Alt+N` would for one waiting item: the Inbox tab, that item's row and its prompt, sending nothing |

The six verbs are listed when the opening tab names a bot: the selected row on Activity, Inbox or Routines, or the chosen bot on Chat. `Enter open` and `d detail` are listed on Activity, Inbox and Routines whether or not a row is selected, `d detail` only where no detail column is drawn, and on an empty list `Enter` on either runs nothing. `bot` when that bot is one of the Chat tab's, and `filter` on Activity, Inbox and Routines. The Chat tab lists the six verbs, then `print` as the seventh entry, then `bot`, and no `filter`, because it draws no list. Every tab then lists one `answer` entry per open inbox item, in the order `Alt+N` walks them, oldest first, each described as `<bot shown name>: <question>` made printable, and none when nothing waits. `print` is a menu command, not a key. It arms the write and draws a toast, and the text is taken at exit, so a reply that lands after it is printed too. The write comes after the terminal is restored, so it lands in the shell's scrollback, or on the pipe a redirected stdout names.

Every key entry is named by its key label and described by its help text, and `Enter` on one runs what that key does there, so `r refresh` reads the visible tab again and `Enter open` opens the selected item's prompt on the Inbox and drills into the selected row on Activity and Routines.

`Enter` runs a read command at once and draws a confirm line for the six verbs, so one stray `Enter` never acts on a bot, and a verb still waits on the confirm line. The confirm line reads `confirm  Send bots <verb> -- <bot>? Nothing is sent before Enter or y.` and the command is sent only while that line is drawn whole.

The panel docks to the bottom of the main pane, and its title line carries `<n> of <matches>` at the right, the position of the selection in the list and the count of entries, which reads `0 of 0` when the filter matches nothing. Typing narrows the list in three tiers, each in table order: the entries whose name or a detail word starts with the text, then the ones that hold it inside a word, then the ones whose name's words start with its letters in order, so `nw` finds `Alt+N next waiting` after every entry that holds `nw` in a run. A key entry matches on its label only. An `answer` entry starts a word only on its bot's shown name, never on a word of its question, so `ref` ranks and arms `r refresh` above an `answer` whose question reads `refresh the docs?`, which is still listed in the second tier. A filter that matches only inside a word or by first letters arms no row, so `Enter` runs nothing until an arrow picks one. The selected entry carries the focus mark and the bold weight. Every letter of an entry's name that the filter matched draws bold, the one run for a contiguous match and each first letter for a first-letters match, in mono and ASCII too.

### Themes and Rendered Replies

`--theme` takes `system`, `dark`, `light` or `mono` and defaults to `system`, and `bots ui --theme <name>` passes it to `bots-ui`. `dark` draws the system sheet as written, Claude Code's dark theme meant for a dark background, whatever page the terminal reports. `light` draws Claude's warm day palette: near-black ink for the accent, a warm mid grey for the quiet text and the working mark, deepened clay for the needs-you mark, a warm red for a failure and ochre for a stale reading. The operator's turn draws no band in any theme. `mono` draws no colour and no fill. `NO_COLOR`, `TERM=dumb`, a stdout that is not a terminal and `--mono` draw without colour and without a fill whatever `--theme` says, and the theme list then offers Mono alone. Every theme keeps each glyph and each label.

`Alt+T` in `main` opens the theme list under the pane. The status bar reads `↑↓ preview`, `Enter keep`, `Esc restore` and `Ctrl+D exit`. `Up` and `Down` preview the theme under the cursor on the whole screen, `Enter` keeps it and `Esc` puts back the theme the list opened on. Without Option as Meta `Alt+T` arrives as a plain character that `main` ignores, and the `--theme` flag is the fallback.

A reply in the Chat transcript draws its markdown as structure: a heading draws without its hashes, a list item opens on `◦` (`-` under `--ascii`), bold, italic and inline code take their own look, and a fenced block draws its lines in order with their indent and without its fences. A fenced block tagged rust, TypeScript or JavaScript, Python, shell, JSON or diff colours its keywords, strings, comments, numbers and diff lines. An untagged block or one tagged with another language draws in one colour. `Alt+H` in `main` on the Chat tab turns that colouring off and back on. The operator's own turn draws as it was typed.

### The Mouse

The screen captures the mouse by default, and `bots ui --no-mouse` passes `--no-mouse` to `bots-ui`, which leaves the mouse to the terminal. `--mouse` is still accepted and changes nothing. `TERM=dumb`, a piped stdout and an input that is not a terminal never turn capture on. While the mouse is captured: a wheel step scrolls the open help panel or health page one row, walks the command menu one entry (not while its confirm line is drawn), moves the prompt's cursor, moves a list's selection, walks the chat bot picker and scrolls the chat transcript one line, also while a message is typed. A click on a tab's digit or label selects that tab, the same as its `Alt` key, also while a message is typed, which keeps the draft, and a click on either line of a list row on Activity, Inbox or Routines selects that row, the same as the arrow keys. A click on a list's caption line, a group heading, a blank row between groups, the rows under the last row or the detail column beside the list selects nothing. A click keeps the window the list draws, so in a scrolled list the clicked row stays under the pointer and a second click on the same cell selects the same row. Help lists `wheel scroll`, `click select`, `drag select + copy`, `double-click word`, `triple-click line`, `Ctrl+Shift+C copy`, `Cmd-click open link` (`Ctrl-click open link` off macOS) and the native selection key in a `Mouse` group only while the mouse is captured. While the screen holds the mouse it also selects text itself, as Claude Code's fullscreen mode does: drag across the transcript or a panel to select, double-click a word, a file path or a link to select it and triple-click a line to select the line. The selection draws reversed and is copied when you let go, and `Ctrl+Shift+C` copies it again. A copy from the transcript reads as the messages were written: a wrapped line joins back into one, so a long link pastes whole, and the turns' marks and facts lines stay out. The copy goes to `pbcopy` on macOS and to `wl-copy`, `xclip` or `xsel` on Linux, and inside tmux to the tmux paste buffer as well, loaded with `-w` so tmux 3.2 and later pass it on to your terminal's clipboard while tmux's `set-clipboard` is `on` or `external`, the default. Over SSH (`SSH_CONNECTION` set) outside tmux it goes to your own terminal's clipboard through OSC 52. Inside tmux over SSH the tmux path alone carries it, since tmux drops an OSC 52 a program writes unless `set-clipboard` is `on`. A toast at the status bar's right end names where the copy went, says OSC 52 was sent, since a terminal never confirms it, or says why the copy failed. An arrow key, `Enter`, typing, a wheel step, a tab change, a resize or a read that changes the text under the selection clears it. `Cmd`-click on macOS, or `Ctrl`-click elsewhere, opens an `http` or `https` link in a reply in your browser, from either part of a link the transcript wraps, and a plain click on a link selects nothing. While the transcript is scrolled up a `Jump to bottom` line stands above the input, and a click on it or `End` jumps back to the newest message. To use the terminal's own selection instead, hold the key your terminal takes for it while you drag: `Fn` in macOS Terminal, `Option` in iTerm2 and `Shift` in VS Code, Cursor and most other terminals. Help names the one for the terminal `TERM_PROGRAM` reports as `Fn-drag native select`, `Option-drag native select` or `Shift-drag native select`. Under `--no-mouse` the screen never captures the mouse, so the terminal's own text selection and its copy-on-select keep working, and a wheel or click report that still arrives, from a terminal another program left in mouse mode, does nothing. Capture is turned off on every exit and on `Ctrl+Z`, and on again when the screen continues.

### Focus Reports

The screen asks its terminal to report focus where it turns mouse capture on, and turns the reports off on every way out the mouse capture takes: exit, a panic, `Ctrl+Z` and the external editor, the last two turning them back on when the screen returns. It holds the focus as unknown until a first report, then focused or unfocused. While the screen is unfocused the bot the main pane draws does not see a run that ends, so the run stays unseen until the focus comes back. A `--bell` notice or bell posts only while the screen is unfocused or its focus is unknown, and an item it did not post for is still counted as named, so it never posts late. A terminal that never reports focus leaves it unknown and the screen behaves as it did before the reports. tmux passes the reports only with `set -g focus-events on`.

---

## 3. GLYPHS AND COLOUR

A glyph is shorthand for a state and is never the only thing that says which state. The heading over a group of rows names the group in words and counts it, a routine's own lines name what its last run did, so a reader whose terminal renders a glyph as a box still reads the state.

### The Row Markers

| State | Unicode | `--ascii` | What names the state beside it |
|-------|---------|-----------|--------------------------------|
| `needs_you` | `●` | `!` | the group's heading and its count, with the open item's question under the row |
| `working` | `◑` | `*` | the heading and its count, with `now` in the time column |
| `scheduled` | `◌` | `o` | the heading and its count |
| `done` | `✓` | `+` | the heading and its count |
| `stopped` | `⊘` | `-` | the heading and its count |
| `failed` | `✗` | `x` | the heading and its count |
| `recurring` | `↻` | `r` | the heading and its count, with the schedule phrase at the row's right end |
| a state the table does not name | `?` | `?` | the raw value, on the bot page |

Two characters are easy to get wrong. `⊘` is U+2298 CIRCLED DIVISION SLASH and not a dash, and `·` is U+00B7 MIDDLE DOT and not a period. The ASCII column's `-` is the hyphen-minus, which is the point of the fallback.

The marker reads the row's own `state` and not its group's `id`, so a row whose `state` disagrees with the group it sits in draws the marker its `state` names. A row with an empty `state` draws `?`, and the bot page beside it names the state `missing`, so an incomplete payload is a visible row rather than a skipped one.

In the Activity and Inbox lists, the `●` of a `needs_you` row and the `✗` of a `failed` row draw on a one-cell chip. The chip costs no cell, because it sits where the glyph already stands, and the detail, the dock, the sidebar, the routines and the status bar draw the bare glyph. At 16 colours, under mono and under `--ascii` the glyph alone draws.

The inbox does not use the state markers. An item's `state` is `open`, `answered` or `expired`, and only an open item carries the `●` gutter mark. An expired or answered row draws a blank gutter and its question, dimmed under its own heading, so it cannot be read as a stopped run.

### The Other Glyphs

| Glyph | Unicode | `--ascii` | Where it draws |
|-------|---------|-----------|----------------|
| Focus mark | `❯` | `>` | The gutter of the selected row, the selected menu entry, the selected picker row and the composer |
| Rule | `─` | `-` | The rounded rule around every list pane, the top and bottom edges of the composer's frame and the rule over a docked panel. The Chat pane draws no rule of its own |
| Divider | `│` | a vertical bar | The two sides of a list pane's rounded rule and of the composer's frame |
| Corners | `╭` `╮` `╰` `╯` | `+` | The four corners of every list pane's rounded rule and of the composer's frame |
| Reply mark | `●` | `+` | The line that opens a bot's reply |
| Nested mark | `⎿` | `\` | A command hung under the check it closes on the first-run page |
| Separator | `·` | `-` | Between two parts of one line |
| Arrow | `→` | `>` | The facts under a turn and the `→ inbox` of an open ask, on the chat's ask row and on an Activity row's bot page and dock |
| Arrows | `↑` `↓` | `^` `v` | The transcript window's markers and the composer's counts |
| Clip ellipsis | `…` | `...` | The end of any line cut to its width |

`--ascii` draws every cell as ASCII. The per-site choices above pick the glyphs they know, and a last pass over the frame replaces whatever is left, so no path that draws can leave a byte at or above 0x80 on the screen. A box-drawing character with no stand-in of its own draws `+`, the `…` of `Type an answer…` draws `.`, the `↑n` and `↓n` counts draw `^n` and `vn`, the `↑↓ move` footer label draws `^v move` and `←→ Home End move` draws `<> Home End move`. A symbol with no fallback of its own draws `?`, so a payload's own character cannot reach the screen either.

### Colour Is Never the Meaning

The sheet names one colour per meaning and holds three values for it, and the tier is read once at start. `COLORTERM` naming `truecolor` or `24bit` takes the 24-bit values, a `TERM` that holds `256color` takes the indexed ones, and every other terminal takes the 16 words. One look is built from that tier and every component draws through it, so the frame holds the richest colour the terminal names and never a value it cannot show.

| Meaning | 16 colours | 256 colours | 24-bit | What carries it with no colour |
|---------|------------|-------------|--------|--------------------------------|
| Muted text, a row's age, a heading, a rule | the dim weight | 246 | #999999 | The dim weight |
| A run that waits on an answer | yellow, bold | 173 | #d77757 | The words `need you` and the `●` mark |
| A run in progress | light blue | 147 | #b1b9f9 | The word `working` and the `◑` mark |
| A run that failed | red | 204 | #ff6b80 | The word `failed` and the `✗` mark |
| A run that finished, a run that was stopped, a run on a schedule | the dim weight | 246 | #999999 | The heading's word and the mark |
| Ordinary text | the terminal's own foreground | the same | the same | The text itself |
| The operator's turn | the bar in light blue, the words in the terminal's own foreground | the bar in 147 | the bar in #b1b9f9 | The `▎` bar in front of each line, a vertical bar under `--ascii` |

`--mono` drops every colour and every background, and keeps the weights, so the bold and the dim still say what the colour said. The binary also draws mono when `NO_COLOR` is set to a value that is not empty, when `TERM` is `dumb` or when stdout is not a terminal, and the `ui` verb passes `--mono` when `NO_COLOR` is set. The environment can only add mono, so a `--mono` on argv survives an empty `NO_COLOR`. A mono frame is the same frame with the same glyphs and the same labels, which is the test of whether colour was carrying meaning: if the mono frame still reads, colour was decoration.

The active tab is a chip in its own ink and fill with a bold label, the selection is a bold `❯` and a bold name, and a warning is its own words. At 16 colours, where no fill draws, the active tab's chip draws in reverse and the selection keeps its bold `❯` and bold name, so a terminal that ignores the attribute still reads the active tab by its bold label.

Every runtime string passes through one sanitiser before it reaches a cell. Each control character and each bidirectional override becomes `?`, and ordinary Unicode is kept, so a payload cannot move the cursor or reorder a cell.

### The Surface Pairs

Three pairs draw: chrome, raised and selection. Each is a set of six inks, its fill and the five chosen to read on it. A fourth surface, ask, resolves through the chrome pair, so the ask and the selection band never share a fill.

A part draws with `Look::on(surface)`, which gives it that surface's inks, so a panel takes its text, its muted ink and its hue inks from the pair chosen against its own fill and never from the terminal's foreground. A role that carries its own pair, such as a chip, keeps it inside a surface.

The pairs draw only at 256 colours and at 24-bit. A 16-colour frame, a mono frame and an `--ascii` frame draw no fill and no chip, so each is today's frame: `NO_COLOR`, `TERM=dumb`, a stdout that is not a terminal and `--mono` reach the mono frame, and `--ascii` keeps today's colours and glyphs.

### The Background Query

At start the screen asks the terminal for its background colour with an OSC 11 query and waits up to 200 ms for the reply before it draws the first frame. It asks only when stdin and stdout are both a terminal, the look is not mono and the tier is 256 colours or truecolor, and it never asks under `--ascii`.

A reply of luminance 0.18 or above picks the light pairs, and a reply below it or silence picks the dark pairs. A reply that lands after the window is swallowed. Under the same conditions the screen turns on mode 2031, so a terminal that reports its colour scheme redraws the frame for a light or dark switch at once, and a terminal that never reports keeps the start-up choice. `BOTS_NO_BG_QUERY=1` skips the query and its wait, and with no `--theme` named the fixed dark pairs stand. `--theme dark` and `--theme light` name the polarity and skip the query too.

### Links in the Frame

An `http` or `https` link in a chat reply, a detail page or the detail column is wrapped in an OSC 8 pair only when `TERM_PROGRAM` is `Orca`, `iTerm.app`, `WezTerm` or `ghostty` and the frame is neither mono nor ASCII. Every other case draws the label as plain text, and no other scheme is ever wrapped, so a `file` or a `javascript` link stays text in every terminal.

---

## 4. PANES AND COMPONENTS

### The Bands

The frame splits into three bands. The body takes the rows the other two leave, so a 24-row terminal gives the body 22 rows and a 40-row terminal gives it 38. A terminal at the floor keeps six body rows, four of them text rows inside the pane's rule.

| Band | Rows | What it draws |
|------|------|---------------|
| Top, the tab strip | 1 | The brand, the four tabs and, at the right edge, the warning flag, the count waiting in other identities or the read age |
| Body, the panes | the height less 2 | The tab's screen, the bots sidebar beside it and any open panel docked under it |
| Footer, the status bar | 1 | The keys at its left, each key in the accent and its words muted, and at its right the exit hint, a toast, a failure, the flag the tab strip could not hold or a run that just finished, else nothing |

Nothing is drawn until the first resize arrives, so the frame before the loop knows its size stays empty.

### Synchronized Output

On a terminal each drawn frame sits in a DEC mode 2026 bracket, one begin sequence before it and one end sequence after it, so a wide redraw never shows a half-painted frame. A stdout that is not a terminal, such as a pipe or a test backend, sees neither sequence. A terminal that does not know the mode ignores both, so the frame is the same, and a draw that fails between the two still writes the end sequence.

### The Top Bar

The strip is one row. It tries four forms and keeps the first that fits: every tab as its digit and label with the brand first and the right-hand text at the edge, then that row without the right-hand text, then the active tab's label with every other tab a bare digit and the right-hand text back, then that row without the right-hand text. The brand and the labels give way last, so a middling row keeps every tab and the narrowest row keeps every digit. At 80 columns with the read age at its right edge the strip draws the full form, at 46 the compact form and at 24 the compact bare form.

The strip draws on the chrome pair across its full width. Each tab the frame is not showing stands on a quiet chip one step above the strip where the look draws a surface, and the active tab draws a solid chip of its own ink and fill, in reverse where the tier holds no fill, so the tab on screen is the one the eye lands on.

The full row reads ` bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat` on the left and the right-hand text one column in from the right edge, with one blank column at each edge. The digits and the tabs not shown stand muted, except that a collapsed Inbox or Activity digit draws bold while its count is above zero, the active tab's own words take the chip's ink and its bold weight, and the Inbox count `(N)` draws in the needs-you ink and bold beside its digit or its label while items are open.

The right-hand text is the warning when there is one, else `<n> waiting elsewhere`, else the read age, such as `read 4s ago`. `status failed` draws when the last status read failed, `stale <n>m` draws when the index is stale and `listener down: <channels>` draws while any configured listener is down, naming each down channel in alphabetical order. A failure outranks a stale age, and either flag outranks the counting of another identity because it says the numbers may be wrong. A strip with nothing to say at its right edge draws nothing there, so a screen that has read nothing yet says nothing.

The count waiting elsewhere adds up the open items the other identities the state root serves hold, so a wait in another repository reads from this screen.

The one stale-age formatter lives in `text/age.rs`. The strip's flag draws it, and a stale caption calls the same function, so a pane failure never puts a flag in the strip and the strip never carries a pane's age.

### The Tab Bar

Four segments read `1 Activity`, `2 Inbox`, `3 Routines` and `4 Chat` in the strip. No rule stands under the strip and no second row follows it: the strip is one row, the body's panes open on their own rounded rules below it, and the tab on screen is the one drawn as a chip rather than the one over a heavy stretch.

### The Five Pane States

Each surface is one value: the rows, when they were last read successfully, the last error and whether a read is in flight. Five states fall out of that shape and every data pane draws all five.

| State | What is true | What the pane draws |
|-------|--------------|---------------------|
| `loading` | No rows yet and no failure | `Loading <verb>…  bots <verb> --json`, the wait in the page's own weight and the command muted |
| `error` | No rows and a failure | The first stderr line, then the note saying the last read failed |
| `empty` | A successful read with no rows | The page's own name in bold and the sentence saying what would appear here |
| `rows` | At least one row | The list with its caption, its headings and its rows, the bot page beside it from 100 columns and the docked detail from 28 text rows inside the pane |
| `stale` | A failure and the rows from the last good read | The `rows` drawing with `stale <n>m` in the caption's place, in the page's own weight |

A page names itself on its own first line, so no title stands above the list, and every page starts at the body's top left corner. A failed read never blanks a pane that has rows, because a screen that empties itself on a transient failure tells the operator their bots vanished.

Where the detail column draws beside the list, from 100 columns, its whole rectangle stands on the raised pair from the body's first row to its last, so the list and the detail beside it read as two surfaces. The docked detail under its rule takes the same pair, from 28 text rows inside the pane. The open ask in the detail column draws its whole block on the chrome pair, one column in from each edge, while the dock and the open detail page draw the same lines without a fill.

### The Selection Band

A selected row draws on the selection pair edge to edge, from its first cell to the list's last, every line of the row and the gaps between its spans included, and the focus mark and the bold weight stay. The band draws in the lists, in the command menu, in the bot picker and on the sidebar's shown bot. A chip on the band keeps its own pair. The band follows the focus mark, so a list whose mark is hidden while a panel holds the keys draws no band, while the sidebar's shown bot keeps its band because no focus mark decides it and the column takes no key.

### The Activity Pane

The list opens on a caption of counts, each named only while it is above zero: `2 need you · 1 working · 1 failed`. A list whose counted states are all zero names its row count instead, so its first line never reads as an empty list, and a filter appends ` · filter <text>` to the caption. A stale list keeps its rows and dates them, drawing `stale <n>m` in the caption's place in the page's own weight.

Each group draws its `title` as a muted heading with the count of its rows, then one line per row: the focus mark, the state marker, the bot's name, its alias when the bot has one, and the age at the row's right end, with at least one blank between the name and the age. The time column reads `now` on a `working` row, the schedule phrase on a `recurring` row and the age of `at` everywhere else. A `needs_you` row draws the first open item's question under its name in the muted ink, indented four columns, and the question never carries the selection's weight.

Blank rows stand between the blocks as far as they fit, from the top, with one kept under the list. A list that does not fit with all of its blank rows draws none of them, because a row of content is worth more than the air between two blocks. The selection is a bold focus mark and a bold name, with no reverse video, and the pane scrolls as little as keeps the selected row whole, the top winning a tie.

The sample payload holds seven groups and ten rows. At 80 by 24 its caption reads `2 need you · 1 working · 1 failed`.

The detail beside the list is the selected row's bot page, in its own pane: the bot's initial, the bot id and what the bot does now on the pane's top rule, then the ask it waits on, then the facts of the row, then `Activity` and `Upcoming` sections each headed with the count of its rows. In the empty state it draws `No row selected.` and in the rows state with nothing selected it draws nothing.

### The Inbox Pane

The list opens on a caption of counts, each named only while it is above zero: `2 need you · 1 expired`. The groups follow in four fixed blocks, `Permission needed`, `Waiting for you`, `Expired` and `Closed`, and both open blocks share one block so no blank row stands between a permission and the questions that wait beside it. A decision that offers no replies goes under `Permission needed`, and one that offers replies goes under `Waiting for you` with every other kind, the same test that titles the answer panel `Question`. Each group draws its heading with the count of its items, then two lines per item: the focus mark, the `●` mark on an open item, the question and the age at the row's right end, then the bot's name, its alias when it has one, indented four columns under the question.

An item's time is the age of `at`, and an answered item draws its outcome word in the age's place, `approved`, `denied` or `answered`, until the next successful inbox read, so the operator sees the key took effect. An expired or answered row is dimmed and its gutter is blank.

When any item is expired the pane ends with a blank row and `Expired items stay listed and cannot be answered.` under the groups.

The detail beside the list is the selected item's bot page: the bot's initial and id with the words that name the wait on the first line, then the question with each option numbered under it, then the facts the item carries, then `Enter answers it.` while the item still takes an answer. The facts read `asked <age>` with its date, `expires in <n>` while the item is open and `expired <n> ago` after it, then a `kind` that says more than the first line does and the grant's kind with the phrase its rung names.

### The Routines Pane

The list opens on a caption of the routine count, `2 routines`, and a filter or a stale read takes its place the way it does on the other lists. Each routine takes three display lines, or four when it names a next fire: the focus mark, the state marker of its last run and the bot id with its start phrase at the right end, then what it does with ` · until "<until>"` appended when it has one, then `next <wait> · <date>` or `due <age>`, then its switch with ` · last run <outcome>` or ` · last <n> runs failed` while its failure streak is two or more and ` · <n> slot missed` while a slot was missed. The start reads the first start's `summary`, else its `expression`, else its `kind`, and a routine with no start draws no start phrase rather than a dash.

Blank rows stand between the routines as far as they fit, and no heading opens a group, because a routines payload holds none.

The detail beside the list is the selected routine's bot page: the bot's initial and id with the start phrase on the first line, then `what` as prose, then `last run <outcome> <age>` with its date, `last fire <date> <lateness>` and `until met <age>` with its date, each only while the payload carries it.

### The Bots Sidebar

From 132 columns, and only once a status read names a bot to draw, the body keeps a column of bots at its left edge: the column's own pane in columns 1 to 30, titled `Bots <n>`, one blank column after it and the pane from column 32. The column's rule runs down every row of the body, so the column and the pane read as two parts of one screen. From 107 columns to 131, once a status read names a bot to draw, the column draws in a compact form instead: a pane six columns wide in columns 1 to 6 whose rule carries no title, one line per bot with its tile and its state glyph and no name, then `+<n>` for the bots that do not fit, one blank column after it and the pane from column 8.

The column's rule carries `Bots <n>` as its title, and under it comes every bot in attention order: the bots with an item waiting on an answer first, then a bot whose last run failed and is unseen, then the bots with a working row in a fresh Activity read, then the rest, each group by its newest change first, the newest waiting item or else the last run's dispatch time, and the payload order last. A bot is unseen while its last run, read by the run id the status payload carries, ended after the run the screen last counted as seen for it: the first status read counts every bot's last run as seen, and the bot the main pane draws sees its last run at once, unless the terminal reports that the screen has lost the focus: a run that ends then stays unseen until the focus comes back, and is seen then if its bot is still drawn. An unseen bot ends its first line with `new` where no age stands, and the Activity tab counts the unseen bots as `Activity (<n>)`. A click on a bot's line shows that bot, as `Alt+J` and `Alt+K` do. A bot takes two lines and a blank: its initial on the tile, then its name, with the age of what the newest line says at the right end while that line speaks about now, then under it the state marker and the words of the line, opening in the name's column. The bot the main pane draws is the one that tile marks: its tile is the one filled tile and its lines stand on the selection band, and where the tier holds no fill a one-character label stands in brackets and a two-character label leans on the row's weight alone. That bot is the bot of the selected row or the bot whose conversation the chat shows, and every other tile is a quiet label. A column with less room per bot draws one line per bot, and one too short even for that drops the tile and ends on a last line reading `<n> more`.

The column takes no key. Every key that acts on a row acts on the pane beside it, and the sidebar only says which bot that is.

### The Chat Pane

The chat draws one column at every width and no detail column beside it. Its first line names the conversation as plain text, `<bot> · <n> messages`, or `<bot> · <title> · <n> messages` when the last list read gave the conversation a title, with ` · working` while a send is out and ` · stale <n>m` when the last read failed. In picking mode it reads `choose a bot`, and while the first read is loading or has failed it names the bot alone. The line stands on the pane's first row, where a ruled pane's top edge would be, in every pane three rows tall or more, the short bodies that keep the bare composer included, so it costs the transcript no row and the transcript starts on the row under it.

The body draws one of five things. A loading line reads `  Loading…  bots chat <bot> --transcript --json`. A failed read draws its first stderr line and `  No messages yet. The last read failed.` A read the runtime refused with its JSON object is said once, in words, on the status bar, such as `hello is not a bot in this repository.`, and the body draws the next step in its place, `Press b to choose another bot, or run /bots:create.`, or the note when the reason has no step. A reason with no sentence of its own reads as `<reason>: <detail>`. The raw line stays in the Chat fields panel (`d`) as its `error` field. An empty conversation draws its welcome block centred in the transcript's space, what the pane waits on and then the main keys, on the page with no fill and no border. A conversation with messages draws the transcript window and then the composer. With no bot chosen it draws `  No bots installed.` or `  No bot chosen. Press b to choose one.`

A turn is its text and one muted facts line under it, on the page with no band and no fill behind it, and a blank row stands between two turns. Every line of the operator's turn stands behind the accent bar `▎`, so a wrapped message reads as one block and the bar alone names the turn at every tier, with `|` under `--ascii`. A reply opens on `●`, or on the needs-you mark in its own ink for a text beginning `needs you: `, `✗` for one beginning `failed: `, `⊘` with `stopped by you` for a run the operator stopped and `?` for a role the build does not know, and its later lines hang two columns in under its text.

No block, fill or rule groups an exchange: the turns follow one another on the page, and a refused send draws the operator's words behind the bar with a line under them in the error role, `✗ <reason>` on the left and `back in the input · Enter sends it again` on the right.

A facts line gives who wrote the turn, where it went and how long ago, and it never names a clock time or a date: `  <by> → <bot> · <age>` for the operator, with ` · no reply yet` while nothing answers it and no send is out, `  <bot> · <age>` for a reply and `  <raw role> · <bot> · <age>` for a role the build does not know. A human facts line too wide for the pane drops its age before its names.

A window at rest that cannot hold every turn drops whole turns from the top and draws `  ↑ <n> lines above · PgUp` and a blank in their place, so no turn is drawn without its mark. The marker counts display lines, because one notch of the scroll moves the window by one line, and after ` · ` it names the newest operator line among the messages wholly above the window, muted and clipped to the row, so a scrolled reader sees which question the turns below answer. A message counts as above once its facts line stands above the first line the window draws.

A cut that leaves only lines of the first message above the window names no operator line, and the marker reads `  ↑ <n> lines above · PgUp`, shortened to `  ↑ <n> lines above` and then to `  ↑ <n>` when the width does not hold the longer form. A window whose only turn is taller than the window opens on two blank rows, because nothing stands above that turn's own start.

A scrolled window taller than three rows fills every row it has and is cut by line, so its first conversation row can be the middle of a message, and one wheel notch or one `Up` moves the text one line. A window at rest is still cut at the start of a turn. A scrolled window draws `  ↓ <n> newer messages · Jump to bottom · End` last, shortened to `  ↓ <n> newer · Jump to bottom` and then to `  ↓ Jump to bottom` when the width does not hold the full form, or `  ↓ Jump to bottom · End` when only the newest message's own lines are below. Under a turn too tall for the window the last row reads `  ↓ <n> more lines · Ctrl+O read all`. A stale transcript draws `  Messages from the last successful read stay on screen.`

While a send is out the transcript ends with a blank row and the working line, which reads `<marker> <bot> · working… <t>`, where the bot is the one the newest human message names and `<t>` is the elapsed time. The marker steps through the spinner frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` every 250 ms, or `| / - \` under `--ascii`, so the line moves while the bot works.

Beside the bots sidebar, from 28 text rows inside the pane, the open ask of the chat's bot stands on the row above the composer's frame: `● <bot> asks: <question> · <key> → inbox`, with the question in the row's own ink and the key muted.

The composer is an input editor at the foot of the pane, on the page, and it draws one of two shapes. From 9 text rows inside the pane (`COMPOSER_FRAMED_ROWS`) with a bot chosen and no picking mode, it stands inside a rounded frame in the accent, `╭─ <bot> ───╮` over its rows and `╰───╯` under them, while the read loads, after it failed and once it landed, with the status line under the frame. The top edge names the bot after its corner, with the bot's icon before the name under `--nerd-font`, and reads `stash` while a draft is set aside. Either edge counts the draft rows the frame does not draw at its far end, `↑ <n> more lines` on the top edge and `↓ <n> more lines` on the bottom one, and a count or the stash the width cannot hold is dropped before the name is cut. Each row reads `│ ` and the row and closes on `│` in the same column. The draft's first drawn row opens on the `❯` prompt in the typing weight, each row after it starts two columns in, and the draft grows to six rows (`COMPOSER_MAX_ROWS`) while the transcript window keeps three, with the caret's row kept in view. An empty composer says `Enter to type` at rest and `Message <bot>` while typing, and nothing while a send is out. The status line under the frame gives the checkout's branch, with its icon under `--nerd-font`, and the message count at its left, the keys the input takes where the width holds them, and `● <n> waiting on you` at its right end while something waits. A shorter body and a picking mode keep the bare composer, one row of `❯ <draft row>` with no frame, no bot name and no status line. A read the runtime refused in a way no typed line can fix, `bot-unknown` or `identity-unknown`, draws the composer held: the refusal stands in place of `Enter to type` and `Enter` does not start typing.

The picker draws one row per bot with the named conversations indented two columns under their bot. The highlighted row carries `❯` and the bold weight and no reverse video, and a body of three list rows or more ends the list with a blank row and `  The bot you pick is the default bot of its own conversation.`

### The Status Bar

The bar keeps one blank column at each end. Its keys stand from its left edge, and its right end draws one of five things, in this order: an exit hint, a toast, a failure, the flag the tab strip could not hold, or a run that just finished. With none of them the right end draws nothing at all, because the tab strip already says how old the reads are and the Inbox tab already counts what waits. It never draws a working count and never a notice for the items that wait.

An exit hint outranks the rest: the first `Ctrl+C` or `Ctrl+D` press draws `Second <key> quits`, or `Second <key> quits and drops the unsent draft to <bot>` while a chat draft is unsent, shortened to `<key> again drops draft` when the row is too narrow, and the hint clears two seconds after the tick before the press, so it stands one to two seconds whether the screen ticks each second or each quarter second while a send is out.

A toast answers what the operator just did and stands for three seconds: a copy names the clipboard that took it, says OSC 52 was sent where a terminal never confirms it, or says why the copy failed, a rename reads `Renamed to <title>`, `print` reads `The conversation prints on exit`, and `Alt+N` with nothing waiting reads `nothing waits on you`.

A failure draws its first line behind the `✗` mark in the error colour, with every control character replaced by `?`. Only the first line is kept, so a stack trace cannot push the keys off the bar. A send that removed hidden characters from the draft is a notice and not a failure, so it draws plain in the text colour: `Removed <n> hidden characters before sending.`, with `character` in the singular. A chat failure the Chat pane draws on its own notice row is said there alone.

The flag the tab strip could not hold draws alone, by the strip's own rule: a failed read or a listener that is down draws in the error colour and a stale age draws in the stale colour.

A run that was working in the last Activity read and is done or failed in the next one draws `✓ <bot> done` or `✗ <bot> failed` for five seconds on whichever tab is shown, because every tab reads Activity, and a chat send that ends with exit 0 or 1 draws the same line for its bot at once, then the right end goes back to nothing. A failed run draws its `✗` in the failed mark role and its words in the failed status role, the same pair the failure line uses. When several runs finish in one read, a failed run is named first whatever the read order, else the first run read, and the rest are counted, as `✓ <bot> done +1` or `✗ <bot> failed +1`.

### The Overlay

The panel docks to the bottom of the main pane on the raised pair, every cell of its rectangle under the bold rule filled, its blank rows included, with no box around it and one column in from each side. Its first line names what the item wants: `Permission needed` on an item with no options and `Question` on one with options, so a choice item is not read as a yes or no decision, with `<bot> · <age>` beside it, the age taken from `expiresAt` on an expired item and from `at` otherwise and the state word added while the item is not open. Its lines are that title, the question, the options, the grant when the item carries one and the answer line while typing, each block after one blank row.

A main pane under six rows draws no rule row and no blank row, so the words keep every row a short screen has, and a pane of twenty rows or more leaves one blank row under the content. The panel never takes more than the pane, and content that does not fit pages through its own view, whose marker row reads `↑<n>` or `↓<n>` and stands where the reading goes on.

The rows are numbered from 1 and every one is drawn, so a row past the ninth is reached with the cursor. Text wraps at word breaks to the panel width and nothing is cut, and the panel drops its title line before its words when the pane cannot hold both. A gone item lists the replies it offered on one quiet line without digits, so no key reads a reply in the list, or `none` when it offered none.

The last inner row is the status line. It reads `waiting for Enter · nothing is written yet` while a grant's confirm line is open, `read the ask first` while the view does not show the last line of the question, `typing · single-key shortcuts paused`, `sending…  keys locked`, the refusal's first stderr line or `This item is no longer open. Esc closes.` A sending overlay dims every cell inside the panel and leaves only the close key live. A refusal draws its line in the error colour and leaves the answer keys live with the typed line kept.

The `y` key approves a decision only while the last line of the question is in view, so an approval is never given to an ask the operator could not see. A digit or `Enter` on a row out of view moves the cursor there and sends nothing.

The overlay's five states are `idle`, `typing`, `sending`, `refused` and `gone`. An item that is no longer open opens straight into `gone`, and a refresh that closes the item under an open overlay moves it to `gone` too.

### The Palette Panel

The panel docks to the bottom of the main pane on the raised pair, every cell of its rectangle under the rule filled, with no box. It is as tall as its own content: a title line reading `Commands` on the left and the position of the selection on the right, a blank row, a `/<filter>` line, a blank row, the entries the pane can hold and the confirm line under them. The confirm line takes its rows before the entries do, because a line the operator cannot read whole must not send. An entry is its name padded to nine columns and the detail beside it, muted, with the selected one carrying the focus mark and the bold weight.

The title's right side reads `<n> of <matches>`, the position of the selection and the count of entries, which reads `0 of 0` when the filter matches nothing. A filter that matches nothing draws `Nothing matches <filter>.` under the blank row, so an empty panel never reads as a slow one. A menu whose entries do not fit pages through its own window, which moves only as far as keeps the selection in view.

The key help panel docks the same way on the raised pair, as tall as its own key list, and draws over the menu, so the keys it lists never sit under another panel.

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
| `builtAt` | string or null | The first-run page's index check, which reads `built` when the key is present and `not built yet` when it is not |
| `updatedAt` | string or null | The age in the stale flag |
| `stale` | boolean | Draws the stale flag when true |
| `rows` | array | The bots sidebar's column and the count in its title |
| `rows[].kind` | string | A row counts as a bot only when this is `bot` |
| `rows[].identity` | string | Read and not drawn |
| `rows[].botId` | string | The sidebar's name for the bot |
| `rows[].state` | string | The sidebar's second line, drawn when it says something the last run does not, and the health page's block heading for a state word other than `ok` |
| `rows[].path` | string or null | The path the health page names for a missing, unreadable or moved checkout |
| `rows[].flags` | array of strings or absent | The health page's `also` line, naming each state word other than the shown one and `ok`. Absent in an older payload, read as empty |
| `rows[].pathState` | string or null or absent | `missing` or `unreadable` puts the path line on the health page |
| `rows[].previousPath` | string or null or absent | The health page's `moved from <previous path> to <path>` line |
| `rows[].installed` | boolean or absent | Read and not drawn |
| `rows[].launchd` | array or absent | The health page's `launchd job not loaded: <label>` line for each job whose `presence` is `not-loaded`. A job's `runs` and `lastExitCode`, a number or the word `unknown`, are not read |
| `rows[].reinstall` | array of strings or absent | The health page's `needs reinstall:` line |
| `rows[].fix` | string or null or absent | The command the health page shows on a row of its own under `to fix it, run:`. The screen never runs it |
| `rows[].heldBy` | string or null or absent | The health page's `held by <item id>` line |
| `rows[].itemId` | string or null | Read and not drawn |
| `rows[].lastRun` | object or absent | The sidebar's run line: `Run failed <age>`, `Run ended <age>` or `No run yet` |
| `rows[].lastRun.dispatchedAt` | string or null | The age the run line names, `?` when it is absent or does not parse |
| `rows[].lastRun.exitClass` | string or null | Whether the run counts as failed: `author`, `environment`, `hub` and `budget` always do |
| `rows[].lastRun.exitReason` | string or null | Read with `exitClass` on the `operator` class, where `awaiting-decision` is a park and every other reason a failure |
| `listeners` | array | The top bar's listener flag, one entry per configured channel |
| `listeners[].channel` | string | A channel the flag names when its `state` is `down` |
| `listeners[].state` | string | A listener is flagged, and gets a line on the health page, only when this is `down` |
| `listeners[].identity` | string | Named on the health page's line for a listener that is down |
| `listeners[].since` | string or null | Read and not drawn |
| `checkout` | object or absent | The checkout the read was made from. Present, it decides which rows are this repository's: every row, run and needs-you item of another identity is dropped, and with no identity every one of them is |
| `checkout.identity` | string or null | The identity whose rows the panes and the sidebar draw. Absent `checkout` leaves the screen to learn it from the bot row whose `path` is the checkout, as older runtimes print no `checkout` |
| `checkout.bots` | array of strings | The bots the Chat picker offers, the only bots Chat reads a transcript for. Empty, Chat shows `No bots installed.` and issues no transcript read |
| `checkout.lastBot` | string or null | The defined bot this identity last chatted with, written by a chat send. The screen opens Chat on it, else on the only bot, else on the first |

Every other key in the payload is ignored, `indexPath`, `staleIdentities`, `duplicateRoots`, `notes` and each row's `labels` included. Every field the health page reads is optional, so a payload from an older runtime still parses and the page names only what it carries.

### `bots activity --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read |
| `groups` | array | The groups the list draws, in payload order |
| `groups[].id` | string | Read and not drawn |
| `groups[].title` | string | The group's heading, with the count of its rows |
| `groups[].rows` | array | The rows the group draws |
| `rows[].botId` | string | The name on the row and the first line of its bot page |
| `rows[].identity` | string | Read and not drawn |
| `rows[].state` | string | The row's marker and the state word on its bot page |
| `rows[].at` | string | The row's time column and the age on its bot page |
| `rows[].actor` | string or null | The `by <actor>` line on its bot page, absent when null |
| `rows[].runId` | string or null | Read and not drawn |
| `rows[].schedule` | string or null | The time column on a `recurring` row, the age of `at` when null |

A group with no rows is left out of the list. A group whose `id` the screen does not know is drawn in payload order under its own `title`.

### `bots inbox --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read |
| `items` | array | The caption's counts, the grouped rows and the bot page |
| `items[].id` | string | The selection key, the overlay's captured id and the answer's target |
| `items[].botId` | string | The second line of the row, the bot page's first line and the overlay's head |
| `items[].kind` | string or null | The words the bot page and the overlay open on, `decision` when null |
| `items[].question` | string | The row's own text, the bot page's ask and the overlay's question line |
| `items[].state` | string | The gutter mark, the group the item is filed under and the caption's counts |
| `items[].at` | string | The row's age, the `asked` fact on its bot page and the overlay's age |
| `items[].options` | array or null | The numbered options on its bot page and the choice overlay's rows. A null reads as empty |
| `items[].expiresAt` | string | The `expires` or `expired` fact on its bot page and the overlay's age on an expired item |
| `items[].grants` | object or absent | The bot page's grant line and the overlay's `grant` line, drawn only when present |
| `items[].grants.kind` | string | The grant line's kind |
| `items[].grants.rung` | string | The grant line's rung |

`createdAt` and `answer` are ignored. The screen never asks for `--all`, so an answered item never arrives in this payload and the answered row it draws comes from the answer's own result.

### `bots routines --json`

| Field | Type | What the screen does with it |
|-------|------|------------------------------|
| `version` | integer | Checked on read |
| `routines` | array | The caption's count and the rows |
| `routines[].botId` | string | The selection key, the row's name and the bot page's first line |
| `routines[].what` | string | The prose on its bot page and its dock |
| `routines[].starts` | array | The row's start phrase at its right end and the bot page's first line |
| `starts[].summary` | string or null | The start phrase, ahead of `expression` and `kind` |
| `starts[].expression` | string or null | The start phrase when `summary` is absent |
| `starts[].kind` | string | The start phrase when both are absent |
| `starts[].name` | string or null | Read and not drawn |
| `routines[].does` | string | The row's own line, and the same words on its bot page |
| `routines[].until` | string or null | The row's quoted `until` |
| `routines[].untilMetAt` | string or null | The `until met` fact on its bot page |
| `routines[].failureStreak` | integer | The `last <n> runs failed` words on the row's switch line |
| `routines[].nextFireAt` | string or null | The row's `next` or `due` line and the next line in its dock |
| `routines[].lastRun` | object or null | The row's `last run` words and the outcome and age on its bot page and dock |
| `routines[].lastFire` | object or null | The `last fire` fact on its bot page, with its lateness class |
| `routines[].missed` | object or null | The `<n> slot missed` words on the row's switch line |
| `routines[].switch` | string | The routine's switch, which heads its own line |

### The Version Rule

The binary's contract major is one constant, and `bots-ui --version` prints `bots-ui <crate version> contract 1`. The `ui` verb compares that number with its own copy before it hands over the terminal, so a screen built against another contract never starts.

Every payload carries `version`, an integer contract major. A payload whose `version` is above the one the screen reads is a failed read, and the status bar reads `bots-ui: <verb> --json speaks version <n>, the screen reads version 1`. The rows from the last good read stay on screen and the pane's first line carries `stale <n>m`, so a newer runtime is visible rather than silently misread.

A `version` at or below the one the screen reads is accepted. An absent `version` reads as `1`, which is what a `status` payload without the key gets.

Adding a key or adding a value to an enum is not a version change. The screen ignores every key it does not know, because its payload types never refuse an unknown field, and a missing optional key takes its default. Removing a key, renaming one, changing its type or making a non-null key nullable is a version change.

An enum value the screen does not know is kept as its raw text and drawn with the `?` marker. It is never a failed read, so a runtime that adds a state is visible on the screen the day it ships.

---

## 6. THE THREAD MODEL AND THE ANSWER PATH

### The Four Threads

| Thread | Runs | Owns | Never does |
|--------|------|------|------------|
| The draw thread | `app.rs`, `state/`, `update/`, `keys/`, `screens/`, `components/`, `layout/` and `style/` | The terminal and its guard, the state, the receiving end of the message channel and the sending end of the job channel | Start a process, open a file or block on anything but the message channel |
| The input thread | `event.rs` | The crossterm reader, the tick timer and the signal flag | Touch the state or draw |
| The read worker | `data.rs` and `cli/` | The job queue and the one running read, answer or verb child | Touch the state or draw |
| The chat worker | `data.rs` and `cli/` | Its own job queue and the one running chat send | Touch the state or draw |

There is one message channel. Its sender is cloned once to the input thread, once to the read worker and once to the chat worker, and every message the reducer sees arrives on it. The read worker's job channel carries `Effect::Fetch`, `Effect::FetchRefresh`, `Effect::FetchConversation`, `Effect::ListConversations`, `Effect::Answer` and `Effect::Verb` and nothing else. The chat worker's job channel carries `Effect::ChatSend` and `Effect::ChatSendTo` and nothing else.

The draw thread takes one message with a blocking receive, drains every message already waiting, reduces each and then draws once, so a burst of replies costs one draw.

### How Results Come Back

| Message | Carries | What the reducer does |
|---------|---------|-----------------------|
| `Fetched` | The surface, the generation and the payload or the composed failure | Stores the payload or the failure line, and reconciles the selection and the overlay |
| `Answered` | The item id, the text, the scope and the outcome | Clears the pending mark, puts the outcome word on the row and moves the overlay |
| `ChatSent` | The bot, the text and the outcome | Clears the send in flight, puts a refused draft back and reads the transcript again |
| `ConversationsListed` | The bot and the payload or the composed failure | Keeps the list when it still belongs to the chosen bot, and puts a failed read's line on the status bar |
| `ThreadLost` | The thread's name | Quits with code 1 |

A generation is per surface, and a reply whose generation is older than the newest fetch issued for that surface is dropped. A refresh never issues a fetch for a surface already in flight, so no reply is dropped in normal running and the check stays as a guard. An answer result carries no generation, so it is never dropped.

An answer jumps ahead of queued reads. Before each job the read worker moves every waiting job into a local queue and takes an answer first, so an answer waits at most one read.

### The Deadlines

A read has a 10-second deadline and is killed at it, with the line `bots-ui: <verb> timed out after 10s`. The child leads its own process group, so the kill reaches a grandchild that still holds the pipes open. A read the quit flag stops is not a timeout and keeps its own line, `bots-ui: <verb> stopped at quit`, so a quit is never reported as a slow verb.

An answer has a 30-second deadline and it is not a kill. The worker stops waiting, reports `bots-ui: answer timed out after 30s, it may have landed` and leaves the child running, because a kill could land between the item write and the print and turn a landed answer into a reported failure. The command travels separately. The panel draws `Re-run: <command>` wrapped to the panel width above the status line, and `PgDn` pages the view to it when the panel is too short. The status bar adds ` Re-run: <command>` only when the whole of it fits the bar, and the keys give way to it. The command is the one the overlay sent, so a second attempt does not have to be rebuilt by hand.

A chat send has no deadline of its own. The chat worker waits for the child however long the run takes, because the run's own bound ends it.

A read that exits 0 and writes stderr still returns its payload, with the first stderr line kept as a warning, so the lines a verb writes about an item it could not read reach the status bar.

### The Tick and the Poll

The input thread sends a `Tick` every 250 ms while a chat send is out, and each second otherwise, and the reducer's own cadence issues the reads every 5 seconds while something changes and every 10 seconds once a poll found nothing new. The first tick is due, so the first refresh fires as soon as the screen opens. A tab switch refreshes too. A key, a paste, a landed answer, a verb or a chat send, a failed read and a read whose rows changed all bring the 5-second poll back, and a key pulls the next poll to at most 5 seconds away. The tick is once a second rather than once every 5 seconds so the read age at the tab strip's right edge moves in whole seconds.

The first poll asks for the status payload alone, because a status read is the only one that names the screen's own identity and every other read would draw another checkout's rows until one lands. Every later refresh reads the inbox, Activity, the Routines surface on that tab and then the status payload, in one call. Activity is read on every tab because the finished-run line on the status bar comes from it. The chat surface is read only when a bot is chosen.

When the inbox and at least one other surface are due, the refresh issues one `inbox --json --with <tab>,status` call, so one child answers them all and a refresh costs one process rather than one per surface. The chat tab keeps its own `chat --transcript` child beside it, and a surface that is the only one due keeps its plain read.

### The Chat Read

The chat pane reads a fifth payload, `bots chat --transcript --json --repo <repo> -- <bot>`, on the read worker under the same 10-second deadline. Its three keys are `version`, `conversationId` and `messages`, and each message carries `id`, `botId`, `role`, `text`, `at`, `runId` and `by`. The read fails when `conversationId` is not the chosen bot, so a reply for the bot left behind is never drawn as the new bot's conversation.

The picker reads a sixth payload, `bots chat --list --json --repo <repo> -- <bot>`, on the read worker under the same deadline. Its four keys are `version`, `botId`, `alias` and `conversations`, and each conversation carries `conversationId`, `lastMessageAt`, `title` and `titleSource`, newest first. The read fails when `botId` is not the bot it asked for, so one bot's list is never drawn under another. The verb lists the conversations that hold one of the bot's messages, it is a read that stays open inside a bot run, and it refuses `--message`, `--transcript` and `--conversation`. Its usage line is `chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]`.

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

A refusal keeps the overlay open. A refusal named `item-unknown`, `item-expired` or `item-answered-differently` moves it to `gone`. Any other refusal moves it to `refused` with the first stderr line in the panel and on the status bar, and the answer keys are live again with the typed line kept, so a retry does not retype it.

### Quitting

`Ctrl+D` quits on a second press in every context but the too-small screen, and `Ctrl+C` does the same in `main` and `inbox`, the first press drawing the exit hint on the status bar. A closed input and a termination signal quit at once. The loop sets the shared flag the read worker watches, drops the job sender, draws nothing more and returns the code. The read worker kills a running read and drops every queued read, and it starts a queued answer detached without waiting for it, because the write completes after the screen exits. The chat worker's sender is dropped and its thread is not joined, so a send in flight keeps running and appends its reply to the conversation file.

The terminal title reads `bots`, or `! <n> waiting - bots` while items wait, and it is rewritten only when the count of open items changes. The guard saves the terminal's own title on entry and puts it back on exit.

The exit code is 0 for a normal quit, 1 for a lost thread or an unrecoverable terminal error, 2 for an argv the binary cannot parse, 101 for a panic on the draw thread and 128 plus the signal number for a signal.

---

## 7. THE SIZE FLOOR

The screen draws in a terminal of at least 24 columns and 8 rows. Below either bound the frame draws one line, `Too small · Ctrl+D exit`, and nothing else, and the too-small context binds `Ctrl+D` alone.

| Size | What draws |
|------|------------|
| 24 columns by 8 rows | The three bands, with a six-row body |
| 24 to 99 columns, 28 text rows inside the pane (30 body rows) or more | The list with four lines of the selected row docked under a rule |
| 24 to 99 columns, under 28 text rows inside the pane (under 30 body rows) | The list alone |
| 100 columns or wider | The list and the selected row's bot page beside it, each in its own pane and rule, one column apart |
| 107 to 131 columns, with a bot installed | The bots column in its compact form at the body's left edge, its own rule from column 1 to column 6 with no title, one line per bot with its tile and its state glyph, then `+<n>` for the bots that do not fit and the pane from column 8 |
| 132 columns or wider, with a bot installed | The bots sidebar at the body's left edge, its own rule from column 1 to column 30 and the pane from column 32 |
| Below 24 columns or below 8 rows | The one too-small line |

The body is the terminal's rows less the two chrome rows, so the floor keeps six rows to draw in. A phone at 46 by 36 keeps 34 body rows, docks the selected row's detail in the bottom six and holds the selected row's facts, an approval or the composer in the bottom sixteen its keyboard leaves visible. A landscape phone at 92 by 12 keeps ten body rows, so it docks nothing, draws the composer in one bare row and draws its keys without cutting a label. Both phone grids, 46 by 36 and 92 by 12, keep every fill.

The dock takes the pane's bottom six rows, one rule, four lines of detail and one blank, and the list keeps the rows above them. The list beside the sidebar keeps 48 columns however wide the terminal grows. The panels never take more rows than the main pane, and the overlay's view scrolls inside the panel rather than dropping a line.

---

## 8. RELATED RESOURCES

- [Bot Status and Inbox](./status-and-inbox.md) - The `bots status` and `bots inbox` verbs the tab strip's right edge and the inbox pane read.
- [Bots Run Mode](../../skilled-bot-execution/SKILL.md) - The run mode that answers an inbox item when the screen is not open.
- [Bots Status Mode](../SKILL.md) - The mode this reference belongs to, with its read-only boundary.
