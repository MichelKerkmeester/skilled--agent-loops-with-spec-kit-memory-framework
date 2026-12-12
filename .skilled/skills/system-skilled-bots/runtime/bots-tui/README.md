---
title: "bots-ui: the terminal screen for skilled bots"
description: "Build, run and drive the bots-ui binary that draws the bots CLI's JSON reads and answers a needs-you item."
trigger_phrases:
  - "bots-ui terminal screen"
  - "bots ui build and run"
  - "terminal screen keys and glyphs"
version: 1.2.2.0
---

# bots-ui: the terminal screen for skilled bots

---

## 1. OVERVIEW

`.skilled/skills/system-skilled-bots/runtime/bots-tui/` builds `bots-ui`, a Rust binary that draws the bots CLI's JSON reads and answers a needs-you item. It reads `status`, `activity`, `inbox` and `routines`, each called as `<verb> --json --repo <checkout>`, and it answers an item with `answer`. The Chat tab reads a conversation with `bots chat <bot> --transcript --json` and sends a line with `bots chat <bot> --message -`, which reads the line from stdin so it never sits in a process table.

When the inbox and at least one other surface are due in one poll, the screen answers them with one child: `bots inbox --json --with <names> --repo <checkout>` prints one document that carries each named verb's own code, stdout and stderr, with the inbox part first and the names as given. A surface that is the only one due keeps its plain `<verb> --json` call, and the chat tab keeps its own `chat --transcript` child beside it. A child that fails, or a document that does not parse, marks every surface it asked for, while a failed part marks only its own.

The screen polls every 5 seconds while something changes and every 10 once a poll found nothing new. A key, a paste, a landed answer, verb or chat send, a failed read or a read whose rows changed brings the 5-second poll back, and a key pulls the next poll to at most 5 seconds away.

Current state:

- The binary opens no state file. It reads `NO_COLOR`, `TERM`, `COLORTERM` and `TERM_PROGRAM` and whether stdout is a terminal to pick the palette, the colour tier, the key that selects text past a captured mouse and whether a frame may wrap a link, and only under `--bell` it reads `TERM_PROGRAM`, `TMUX`, `TERM` and `KITTY_WINDOW_ID` to decide how a notice for a new waiting item is posted. `BOTS_NO_BG_QUERY=1` skips the start-up background query and `BOTS_NO_MOTION` stills the moving marks. A copy reads `SSH_CONNECTION`, `TMUX` and `WAYLAND_DISPLAY` to pick its clipboard route, and `Ctrl+G` reads `VISUAL`, then `EDITOR`, to pick the editor. Every other choice comes from argv.
- The `ui` verb finds the built binary, checks that it reads the same payload contract and passes `--repo`, `--skilled-tree` and the display flags.
- Licence `MIT AND Apache-2.0`: the crate is MIT, with three Apache-2.0 files, `src/notify_osc.rs`, `src/paste_burst.rs` and `src/external_editor.rs`, named in the licence section.

---

## 2. WHAT BELONGS HERE

The crate folder holds the binary's own files, and nothing the bots runtime or the bots CLI owns.

| Belongs here | Does not belong here |
|---|---|
| The crate manifest and lock file, `Cargo.toml` and `Cargo.lock`, and this README. | The `target/` build output, which git ignores. |
| The binary's Rust source under `src/`. | The bots runtime TypeScript, which lives under `../lib/`. |
| Integration tests and their fixtures under `tests/`. | The bots CLI, which lives at `../../../../bin/bots.cjs`. |
| `design/` holds the frame fixtures the tests read, `mockups.md` and `chat-mockups.md`, the `write-frames.sh` script and a `README.md`. | A design change made only here. The `design/` files are copies, and the bots CI workflow diffs them against their source, so the source changes first and the copy in the same change. |
| Nothing else. | Run-time state. The binary reads the bots CLI's JSON output and opens no state file of its own. |

---

## 3. STRUCTURE

The crate folder holds three folders, and `tests/` holds seven more.

```text
bots-tui/
+-- design/                  # the frame fixtures the tests read, mockups.md and chat-mockups.md, write-frames.sh and a README.md
+-- src/                     # the binary's modules, listed in KEY FILES below
|   +-- state/               # the screen state, its messages and the questions the screen asks of it
|   +-- update/              # the reducer: how a message becomes an effect
|   +-- keys/                # the key table, its contexts and the footer labels
|   +-- cli/                 # runs the bots verbs and the helper tools as child processes
|   +-- ids.rs               # the names every module shares: the ids, the clock, the tabs and the surfaces
|   +-- text/                # the pure string functions
|   +-- style/               # the style sheet, its resolver, the theme and the sizes
|   +-- layout/              # the bands, the rectangles and the measured rows
|   +-- components/          # the visual parts of the screen, one part per file
|   `-- screens/             # what stands where and the order the frame draws in
`-- tests/                   # one integration test target per top-level .rs file: answer_flow, architecture, chat, cli_client, conversations, end_to_end, gallery, golden, interposer, notices, panes, pty_smoke and render_keys
    +-- answer_flow/         # the modules of the target with the same name, loaded by that target's .rs file
    +-- chat/                # the modules of the target with the same name, loaded by that target's .rs file
    +-- gallery/             # the five entry modules the gallery target loads: chat, frame, lists, panels and states
    +-- golden/              # the five whole-cell golden files: chat.txt, keys.txt, lists.txt, panels.txt and tiers.txt
    +-- panes/               # the modules of the target with the same name, loaded by that target's .rs file
    +-- common/              # helpers the targets share through mod common
    `-- fixtures/            # the bots file, a fake bots CLI the answer_flow, chat, cli_client, end_to_end and pty_smoke targets run instead of the real one
        `-- payloads/        # sample JSON payloads. CI diffs status, activity, inbox and routines against the payload contract samples, and the chat and grant samples feed the chat and answer tests
```

A colour, a weight, a border or a glyph is decided once in `src/style/sheet.rs`, and a file that draws takes it from the sheet. [`src/style/README.md`](src/style/README.md) is the styling guide: the five parts of the sheet, the resolver and the steps to change a look.

Each code folder carries its own README:

- [`src/README.md`](src/README.md): the binary's modules
- [`src/text/README.md`](src/text/README.md): the pure string functions
- [`src/style/README.md`](src/style/README.md): the style sheet and its resolver
- [`src/layout/README.md`](src/layout/README.md): the bands, the rectangles and the measured rows
- [`src/components/README.md`](src/components/README.md): the visual parts of the screen
- [`src/screens/README.md`](src/screens/README.md): what stands where and the draw order
- [`tests/README.md`](tests/README.md): the integration test targets
- [`tests/answer_flow/README.md`](tests/answer_flow/README.md): the answer flow test modules
- [`tests/chat/README.md`](tests/chat/README.md): the chat tab test modules
- [`tests/panes/README.md`](tests/panes/README.md): the pane test modules
- [`tests/common/README.md`](tests/common/README.md): the shared test helpers
- [`tests/fixtures/README.md`](tests/fixtures/README.md): the fake bots CLI
- [`tests/fixtures/payloads/README.md`](tests/fixtures/payloads/README.md): the sample JSON payloads

---

## 4. BUILD

Run from the repository root:

```bash
cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
```

The binary lands at `.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui`.

---

## 5. RUN

The usual way is the bots verb, from inside a checkout:

```bash
node .skilled/bin/bots.cjs ui
```

The verb refuses with `ui-unavailable` when the crate folder is missing and `ui-not-built` when the binary is missing. At a terminal and outside a bot run, a missing binary first offers `cargo build --release --locked`, and only a typed `yes` runs it. It passes `--mono` when `NO_COLOR` is set, `--ascii` when you run `node .skilled/bin/bots.cjs ui --ascii` and `--bell` when you run `bots ui --bell`.

The verb draws the screen in the terminal it was run in, whatever that terminal is, and passes `--nerd-font` only when you run `bots ui --nerd-font`. `bots ui --terminal ghostty`, `wezterm`, `kitty` or `terminal` opens a new window of that terminal instead, on macOS at a desktop terminal, in JetBrainsMono Nerd Font with `--nerd-font` passed. Over SSH, inside tmux or screen, without a TTY and off macOS a named terminal runs in place too.

The binary also runs directly:

```bash
.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui --repo <checkout> --skilled-tree <skilled tree> [--mono] [--ascii] [--nerd-font] [--bell] [--bell-failed]
```

`bots-ui --version` prints `bots-ui <version> contract <n>`.

While it runs, the screen sets the terminal title to `bots`, or `! <n> waiting - bots` when items wait, and puts the old title back on exit.

---

## 6. FLAGS

| Flag | What it does |
|---|---|
| `--repo <path>` | The checkout the screen reads. Required unless `--version` is given. |
| `--skilled-tree <path>` | The skilled tree the screen runs `bots` from. Required unless `--version` is given. |
| `--mono` | Draws with the Mono palette and no colour. The binary also draws mono when `NO_COLOR` is set to a value that is not empty or `TERM` is `dumb`. It draws mono as well when stdout is not a terminal, so a piped or redirected screen writes no colour. |
| `--ascii` | Draws every cell from the ASCII set. |
| `--nerd-font` | Draws the Nerd Font icons: the bot's icon before its name on the composer's frame and in the welcome block, and the branch icon on the chat status line. The font is never detected, so without the flag these icons draw nothing. An `--ascii` frame draws its plain stand-ins whatever the flag. Off by default. |
| `--bell` | When a read lists a waiting item no earlier notice named, posts one desktop notification naming its bot and the first words of its question, `bots: <bot> asks: <question>`, with `(+<n> more)` when one read brings several. An item rings once however many reads list it, and an item answered and another raised between two reads still rings for the new one. iTerm2, WezTerm and Ghostty get OSC 9 and Kitty, found by `TERM=xterm-kitty` or `KITTY_WINDOW_ID`, gets OSC 99. Inside tmux the OSC 9 form is wrapped for tmux and followed by the plain bell, since tmux drops the wrap unless `allow-passthrough` is on, and any other terminal gets the plain bell. A stdout that is not a terminal only ever gets the bell. A notice or bell posts only while the terminal reports the screen unfocused, or while it has reported no focus at all, and an item that arrives while the screen is focused counts as named and never posts later. Inside tmux the focus reports need `set -g focus-events on`. Off by default. |
| `--bell-failed` | Turns `--bell` on and also posts `bots: <bot> run failed` once for each run that fails while the screen is open, sharing one notice with the failure notice the same run files. The runs that had failed before the first status read post nothing. Off by default. |
| `--no-mouse` | Leaves the mouse to the terminal. The screen captures it by default, so the wheel scrolls and a click acts, except under `TERM=dumb`, a piped stdout or an input that is not a terminal. `--mouse` is still accepted and changes nothing. While it holds the mouse the screen selects text itself: a drag, a double-click (word, path or link) or a triple-click (line) selects, the release copies through `pbcopy`, `wl-copy`, `xclip` or `xsel`, the tmux buffer inside tmux (loaded with `-w`, so tmux 3.2 and later pass it to the terminal's clipboard) and OSC 52 over SSH outside tmux, a transcript copy joining wrapped lines back as the message reads, `Ctrl+Shift+C` copies again and `Cmd`-click (`Ctrl`-click off macOS) opens an `http` or `https` link. The terminal's own selection still works past the capture: `Fn`-drag in macOS Terminal, `Option`-drag in iTerm2, `Shift`-drag elsewhere. `--no-mouse` gives the terminal back its copy-on-select. |
| `--no-motion` | Holds the working mark still: the spinner draws the working glyph `◑` (`*` under ASCII) and the loop stays on its one-second tick while a chat send is out, so a slow link or a screen reader gets no redraw per step. `BOTS_NO_MOTION=1` does the same, and `bots ui` passes the variable through; `bots ui` forwards the flag. |
| `--theme <system\|dark\|light\|mono>` | Opens the screen in one of four themes, `system` by default. `system` follows the page the terminal reported, `dark` draws the sheet as written for a dark page, `light` draws Claude's warm day palette for a light page, and `mono` draws no colour. `NO_COLOR`, `TERM=dumb`, a stdout that is not a terminal and `--mono` still draw without colour whatever the theme. Any other value is refused. `--theme dark` and `--theme light` also override the start-up background query. |
| `--version` | Prints `bots-ui <version> contract <n>` and exits. |

---

## 7. KEYS

| Where | Key | Action |
|---|---|---|
| Main screen and inbox | `Alt+1` to `Alt+4` | Pick the Activity, Inbox, Routines or Chat tab |
| Chat typing | `Alt+1` to `Alt+4` | Pick a tab and keep the draft. A plain digit is text |
| Main screen and inbox | `[` and `]` | Cycle tabs, the fallback where Alt does not reach the terminal, such as macOS Terminal |
| Main screen, inbox and Chat | `Alt+N` | Open the next question that waits on you on the Inbox tab, oldest first, keeping a half-typed answer and clearing an Inbox row filter. On macOS the terminal must send Option as Meta |
| Main screen, inbox and Chat | `Alt+J` and `Alt+K` | Show the next or the previous bot in the bots column's order, wrapping. On macOS the terminal must send Option as Meta |
| Answer prompt | `Alt+N` | Move to the next waiting item; a prompt it opened moves on by itself once its answer lands |
| Main screen and inbox | `Ctrl+P` or `/` | Open the command menu |
| Main screen and inbox | `?` | Open the key help panel |
| Main screen and inbox | `r` | Read the visible tab again at once |
| Main screen and inbox | `a` | Open the Chat tab on the bot of a failed run with `Run <run id> failed: <reason>. What went wrong?` in the composer, sending nothing until `Enter`. Bound only while a failed run of a chat bot is in reach: the selected failed Activity row, or on another tab the shown bot's last run. A draft already in the composer is set aside as `Ctrl+S` sets one aside, or kept with a notice when one is set aside already |
| Main screen and inbox | `Ctrl+C` and `Ctrl+D` | Exit on a second press, the first draws an exit hint |
| Main screen and inbox | `Ctrl+L` | Repaint the whole screen |
| Main screen and inbox | `Ctrl+Z` | Suspend the screen to the shell, and stay and say so where the shell holds no job control |
| Main screen and inbox | `Alt+S` | Open the health page under the pane: a block per bot that needs a look, with its state word, a missing or moved path, its reinstall reasons, the repair command to copy and never run, its holder and the launchd jobs not loaded, a line per listener that is down, or `Nothing needs a look.` |
| Main screen | `Alt+T` | Open the theme list. `Up` and `Down` preview the theme under the cursor on the whole screen, `Enter` keeps it and `Esc` puts back the theme the list opened on. Without Option as Meta the `--theme` flag is the fallback |
| Chat tab | `Alt+H` | Turn the colouring of a reply's fenced code blocks off and back on |
| Main screen and inbox | `Esc` | Return to the tab and row a drill left, after `Enter` on a Routines row or a needs-you Activity row, while footer line 1 reads `Esc back`. The first `Esc` closes an open prompt, menu, help panel or detail and keeps the way back, and the next one returns. A tab key or the menu's bot command drops the way back, and with no drill pending `Esc` does nothing |
| Chat tab | `Up` and `Down` | Scroll the transcript one line. Up from the window at rest opens the window at the line that window ends on, and Down takes it back to rest rather than to the lines a turn too tall for the window left under it |
| Chat tab | `PgUp` and `PgDn` | Scroll the transcript one window keeping one line in view, so the first line the window drew is the last line it draws. The page up from rest ends on the line the window at rest opened on |
| Chat tab | `Home` and `End` | Jump to the first message or to the newest, which follows new messages again |
| Chat tab, also typing | `Ctrl+F` | Search the transcript; `Enter` jumps to the newest match, `n` and `N` step older and newer, `Esc` closes it with the scroll put back |
| Chat, typing | `Ctrl+R` | Search the history newest first; `Ctrl+R` again steps older, `Enter` keeps the match in the draft, `Esc` puts the draft back |
| Chat tab, also typing | `Ctrl+O` | Open the transcript viewer, full screen and read-only; the arrows, `PgUp`, `PgDn`, `Home` and `End` scroll it and `Esc` or `Ctrl+O` closes it |
| Chat tab | `Enter` | Start typing a message to the chosen bot |
| Chat tab | `b` | Open the bot picker |
| Chat tab | `t` | Open the rename prompt for the conversation on screen, in the row above the composer as `title: <typed>_ · Enter rename · Esc cancel`. Typed characters fill it and `Backspace` takes the last one. `Enter` runs `bots chat --rename <title> [--conversation <name>] --repo <checkout> -- <bot>` and `Esc` or `Ctrl+C` closes it with nothing run. The prompt sends what was typed, so the CLI's refusal, `title-too-long`, `title-secret`, `conversation-missing` or the usage line of an empty title, shows on the notice row. A rename that lands toasts `Renamed to <title>` and reads the conversation list again |
| Chat, typing | Any printable character | Add it to the message |
| Chat, typing | `@` at a word start | Type `@` and open the list. Once a letter is typed after the `@`, it first offers each bot's alias and then its id, as `@<name>`, for every name that starts with the typed text, and `Enter` on one puts `@<name>` in the draft. Then come the files of the folder `bots ui` started in, from `git ls-files` inside a repository or a four-level walk outside one, either given up as `no files` after two seconds, dot paths left out, sorted, every path read and at most 200 matches shown, with no file read. Typing narrows it, `Up` and `Down` move the highlight, `Enter` puts the highlighted relative path in place of the `@` and its text and sends nothing, `Esc`, a space or a `Backspace` past the `@` closes it and keeps the text. With no match it says `no files` |
| Chat, typing | `Enter` | Send the message. While a send is out it holds the message as one queued line, drawn muted right above the composer and sent as typed when the send returns; with a line already queued it does nothing. A send that fails sends no queued line: both go back to the draft |
| Chat, typing | `Left` and `Right` | Move the caret one character |
| Chat, typing | `Home` and `End` | Move the caret to the start or the end of its line |
| Chat, typing | `Up` and `Down` | Move the caret between draft rows, and recall a sent line from the first or the last row |
| Chat, typing | `Ctrl+J` | Add a line feed |
| Chat, typing | `Shift+Enter` | Add a line feed where the terminal grants disambiguated keys. Elsewhere it arrives as `Enter` and sends |
| Chat, typing | `Alt+Enter` | Add a line feed where the terminal sends Option as Meta |
| Chat, typing | `\` then `Enter` | Replace the backslash just before the caret with a line feed, in every terminal |
| Chat, typing | `Ctrl+A` and `Ctrl+E` | Move the caret to the start or the end of its line |
| Chat, typing | `Ctrl+W` | Delete the word before the caret and keep it for `Ctrl+Y` |
| Chat, typing | `Ctrl+K` | Delete from the caret to the end of its line and keep it for `Ctrl+Y` |
| Chat, typing | `Ctrl+Y` | Put back the text the last `Ctrl+K` or `Ctrl+W` removed |
| Chat, typing | `Alt+B` and `Alt+F` | Move the caret one word back or forward where the terminal sends Option as Meta |
| Chat, typing | `Alt+D` | Delete the word after the caret where the terminal sends Option as Meta |
| Chat, typing | `Ctrl+U` | Clear the draft and keep it as the newest history line |
| Chat, typing | `Ctrl+G` | Open the draft in `VISUAL`, else `EDITOR`, on an owner-only temporary file; the screen steps aside until the editor exits, then the file is the draft and is removed. With neither set, or an editor that fails, the status row says so and the draft stays |
| Chat, typing | `Ctrl+S` | Set the draft aside, bring it back or swap it with the draft. The top edge of the composer's frame reads `stash` while a draft is set aside |
| Chat, typing | `Backspace` | Delete the character before the caret, or the whole paste chip when the caret is just after one |
| Chat, typing | `Esc` or `Ctrl+C` | Leave typing and keep the draft |
| Chat, typing | `Ctrl+D` | Exit |
| Chat, bot picker | `Up` and `Down` | Select the bot above or below, and the conversations listed under the chosen bot |
| Chat, bot picker | `Enter` | Choose the bot and read its conversation, or read the conversation under the cursor by name |
| Chat, bot picker | `Esc` or `Ctrl+C` | Close the picker and keep the bot chosen before |
| Chat, bot picker | `Ctrl+D` | Exit |
| A list | `Up` and `Down` | Select the row above or below |
| A list | `j` and `k` | Select the row below or above |
| A list | `PgUp` and `PgDn` | Page up or down |
| A list | `Enter` | Open the selected item on the inbox tab, the bot's open prompt from a needs-you Activity row and a routine's last run on Activity from Routines |
| A list | `d` | Open the selected row's detail over the whole body on the Activity, Inbox and Routines tabs, where the body draws no detail column beside the list, below 100 columns and with no bots sidebar. From 100 columns it does nothing, because the column is already drawn |
| Chat, no message typed | `d` | Open the conversation's fields in a panel docked under the transcript at every width. `d` or `Esc` closes it, and while a message is typed `d` is a letter of the message |
| Detail | `d` or `Esc` | Close the detail and return to the list with the same row selected. The footer reads `d/Esc close` on line 1 and `Ctrl+D exit` on line 2 |
| Command menu | `Up` and `Down` | Select the entry above or below |
| Command menu | Any printable character | Filter the entries, those whose name or a detail word starts with the text first, then those that hold it inside a word, then those whose name's words start with its letters in order, so `nw` finds `Alt+N next waiting`. A key entry matches on its label alone and an `answer` entry starts a word only on its bot's name. Every matched letter of the name draws bold |
| Command menu | `Enter` on `answer` | Land where `Alt+N` would for that waiting item, on the Inbox tab with its row selected and its prompt open, sending nothing. The menu lists one `answer` per waiting item, oldest first, after its commands and before its keys |
| Command menu | `Backspace` | Delete the last filter character |
| Command menu | `Enter` | Run a read command at once, and draw a confirm line for `run`, `stop`, `pause`, `resume`, `enable` and `disable` |
| Command menu, Chat tab | `Enter` on `print` | Write the shown conversation to the shell as plain text once the screen exits cleanly, after the terminal is restored; `print` is a menu command, not a key |
| Command menu | `Enter` or `y`, on the confirm line | Send the confirmed verb, only while its line is shown whole |
| Command menu | `Esc`, on the confirm line | Go back to the list, sending nothing |
| Command menu | `Esc` | Close the menu |
| Command menu | `Ctrl+C` | Close the menu |
| Command menu | `Ctrl+D` | Exit |
| Help panel | `Up` and `Down` | Scroll one row |
| Help panel | `PgUp` and `PgDn` | Page by the panel's own height |
| Help panel | `?` or `Esc` | Close the panel |
| Help panel | `Ctrl+C` | Close the panel |
| Health page | `Up` and `Down` | Scroll one row |
| Health page | `PgUp` and `PgDn` | Page by the page's own height |
| Health page | `Esc`, `Alt+S` or `Ctrl+C` | Close the page |
| Answer overlay | `Up` and `Down` | Move the cursor one row |
| Answer overlay | `y` | Approve once |
| Answer overlay | `n` | Deny |
| Answer overlay | `1` to `9` | Pick the row at that position |
| Answer overlay | `Enter` | Pick the row under the cursor |
| Answer overlay | `t` | Start a typed answer |
| Answer overlay | `PgUp` and `PgDn` | Page the view by its own height |
| Answer overlay | Any printable character, while typing | Add it to the typed answer |
| Answer overlay | `Enter`, while typing | Send the typed answer |
| Answer overlay | `Left` and `Right`, while typing | Move the caret in the typed answer |
| Answer overlay | `Home` and `End`, while typing | Move the caret to the start or the end of its line |
| Answer overlay | `Backspace`, while typing | Delete the character before the caret |
| Answer overlay | `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F` and `Alt+D`, while typing | Edit the typed answer as the chat keys edit a message |
| Answer overlay | `Esc` | Close the overlay |
| Answer overlay | `Ctrl+C` | Close the overlay |
| Answer overlay | `Ctrl+D` | Exit |
| Too-small screen | `Ctrl+D` | Exit |

`[`, `]`, `?`, `/`, `j`, `k`, `r` and the tab keys are text while you type, so press `Esc` first to change tabs. A paste into the message keeps its line feeds and never sends it, while a paste into a typed answer joins its lines with spaces. A paste of more than ten lines draws in the message as one chip, `[pasted N lines]`, and the send puts the whole paste back in its place. The chip is one unit: the caret steps over it, a delete that touches it takes it whole, and it keeps its paste while the message, the set-aside draft or the put-back text holds it. A terminal that does not mark a paste sends it as a fast run of keys, and a run whose keys arrive within 8 ms of each other lands as one paste too, so a key in it never acts as a shortcut and its returns stay line feeds. Only a typed line, a menu or a prompt holds keys that way; on a list, keys that arrive together each act.

---

## 8. THE CHAT TAB

The screen opens on this tab with the composer focused. The first status read picks the bot: the one the payload's `checkout.lastBot` names while the checkout still defines it, else the only bot, else the first in the picker's order.

| Call | Argv | When | Deadline |
|---|---|---|---|
| Read | `bots chat --transcript --json --repo <checkout> -- <bot>` | On opening the tab, on choosing a bot, on every refresh poll and after each send | 10 seconds |
| List | `bots chat --list --json --repo <checkout> -- <bot>` | On opening the bot picker, when a transcript read of a bot lands before its list was read or while the list lacks a conversation that now has messages, and after a rename lands | 10 seconds |
| Rename | `bots chat --rename <title> [--conversation <name>] --repo <checkout> -- <bot>`, the title one argument | `Enter` in the rename prompt | 30 seconds |
| Send | `bots chat --message - --repo <checkout> -- <bot>`, with the line on stdin | `Enter` while typing | None, the bot run's own bound ends it |

With a named conversation chosen, the read and the send add `--conversation <name>`.

A bot reads by its alias wherever the screen names it: the bots column, its compact tiles, the Activity, Inbox and Routines rows, a reply's facts line, the working line, the welcome block, the Chat ask row, the composer and its rule, the pane's title, the Chat fields' `last reply`, the status bar's finished-run line and the desktop notices. The alias comes from the status read's `alias` on the bot's row, else its `checkout.aliases` map, and only an alias of 1 to 32 lowercase letters, digits and dashes is drawn, so any other text reads as the id. An alias that is a listed bot's id, or that two listed bots carry, is never drawn and never offered, so the bot reads by its id, as the CLI resolves an id first. The id stays in reach where a bot is picked or examined: the picker's bot row, the detail heads and the answer panel's head read `<alias> (<id>)`, and the Chat fields name `default bot <alias> (<id>)`. Every write confirmation names both: the grant row and the grant question read `from <alias> (<id>)`, and the command menu's confirm line reads `Send bots <verb> to <alias> (<id>)?`, while a bot with no alias keeps `Send bots <verb> -- <id>?`. A compact tile is the shortest leading part of the shown name no other shown name shares, so `pb-alpha` and `pb-beta` with the aliases `ada` and `abe` read `AD` and `AB`.

A conversation reads by its title. The pane's title reads `<bot> · <title> · <n> messages`, the picker lists a named conversation as `<title> (<name>)`, and the Chat fields add a `title` line. The picker cuts a long title before its ` (<name>)`, so the name `--conversation` takes stays whole. The title comes from the list read's `title`, which the screen cleans again before it draws: control characters become one space, format characters such as bidi marks and zero-width spaces leave, the joiners emoji are built with stay, at most 320 characters are kept and the cut at the pane's width counts display cells, so a wide character is never split. A conversation with no title, or a list from a runtime that sends none, draws as before.

The send runs on a chat worker thread of its own, in its own process group with stdout closed, so the other tabs keep reading while a run lasts minutes. A send that exits 0, 1 or 5 appended a reply, so the pane reads the transcript again. A send that exits 6 saved the line and queued it behind a bot busy with another run, so the line stays out of the draft, the pane reads the transcript again, and the notice row draws the CLI's own sentence with no failed mark and no key beside it. The exit code is what marks that row, not the sentence, so a reworded line still draws as a wait, and the next send that lands clean takes the line off the row. A send that exits 1, 2 or 4 puts its line back in the draft behind `Enter sends it again`, and the first line the bots CLI wrote itself shows in the notice row. Exit 1 appended the line and its failed reply before it failed, while exit 2 and a refusal at 4 appended nothing. A run drains an executor whose own stderr the CLI echoes on the same stream, so the notice row and the status bar's failure line never carry a line the executor wrote. A send that leaves nothing but executor chatter draws no line there. Quitting never waits for a send: the run goes on and its reply lands in the conversation file.

The command menu's six verbs call `bots <verb> --repo <checkout> -- <bot>`. The five flag verbs, `stop`, `pause`, `resume`, `enable` and `disable`, run on the read worker under a 30-second bound. `run` takes a thread of its own and waits with no deadline, because a bot run lasts as long as its own bound.

---

## 9. GLYPHS

| State | Glyph | Fallback |
|---|---|---|
| `working` | `◑` | `*` |
| `done` | `✓` | `+` |
| `failed` | `✗` | `x` |
| `needs_you` | `●` | `!` |
| `stopped` | `⊘` | `-` |
| `scheduled` | `◌` | `o` |
| `recurring` | `↻` | `r` |
| `unknown` | `?` | `?` |

These eight rows are the state glyphs of `SHEET.glyphs` in [`src/style/sheet.rs`](src/style/sheet.rs), each with its `--ascii` stand-in beside it. The sheet holds twenty-three more entries, the marks the shell itself draws, and the table below names the main ones:

| Glyph | Fallback | Where it draws |
|---|---|---|
| `❯` | `>` | A selected row's focus mark, a picked bot's mark, the answer panel's cursor mark and the composer prompt |
| `▎` | a vertical bar | The accent bar in front of each line of the operator's turn |
| `●` | `+` | A reply's mark |
| `─` | `-` | A pane's top and bottom rule, the rule above a docked detail, a panel's top rule and the edges of the composer's frame |
| `│` | a vertical bar | The sides of a pane's rule and of the composer's frame, and the thin rule beside the bots column |
| `╭` `╮` `╰` `╯` | `+` | The rounded corners of a pane's rule and of the composer's frame |
| `·` | `-` | The separator between two facts, two footer labels or two parts of a sentence |
| `⎿` | a backslash | The next step on the page a repository with no bot draws |
| `→` | `>` | The key that reaches the inbox |
| `↑` and `↓` | `^` and `v` | A scroll hint and the count of the rows a panel or a composer hides |
| `…` | `...` | The end of a line cut to its width |
| the bot and branch icons | none | The bot's icon before its name and the branch icon on the chat status line, drawn only under `--nerd-font` |

The working line in Chat moves while a send is out. Its mark steps through `SHEET.spinner` every 250 ms, and the screen ticks at that rate only while a send is out:

| Frames | Fallback frames | Where it draws |
|---|---|---|
| `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` | `\| / - \` | The mark of the chat working line |

---

## 10. EXIT CODES

| Code | When |
|---|---|
| `0` | A second `Ctrl+C` or `Ctrl+D`, or a closed input |
| `1` | A lost thread or a terminal error |
| `2` | A usage error: an unknown option, or a missing value for `--repo` or `--skilled-tree` |
| `101` | A panic |
| `128` plus N | Signal N: `129` SIGHUP, `130` SIGINT, `143` SIGTERM |

A terminal that closes without a signal quits with `129`, because the screen watches its own input for the hang-up instead of waiting for a signal.

The `ui` verb returns 4 when the crate folder is missing, the binary is missing or the binary speaks another payload contract, and 1 when the binary does not start. Otherwise it returns the binary's own code, with a signal turned into 128 plus N.

---

## 11. KEY FILES

| File | Responsibility |
|---|---|
| `src/lib.rs` | The argument parser, the version line and the run entry |
| `src/main.rs` | Passes argv in and the exit code out |
| `src/app.rs` | The loop that draws a frame and reads the next message |
| `src/ids.rs` | The names every module shares: the ids, the epoch clock, the tabs and the surfaces |
| `src/state/` | The screen state, its messages and the questions the screen asks of it |
| `src/update/` | The reducer: the key dispatch, the merged refresh it plans as one `Effect::FetchRefresh` and one file per area |
| `src/keys/` | The key table, its contexts and the label each row draws |
| `src/model.rs` | The four payload shapes, the chat transcript and the conversation list |
| `src/cli/` | Runs the bots verbs as child processes, the one refresh call `read_refresh`, the chat calls and the verb writes included |
| `src/data.rs` | The worker thread that runs every read, the merged refresh as `Job::FetchRefresh`, the answer and the four flag verbs, the thread each menu `run` takes and the chat worker that runs each send |
| `src/event.rs` | The terminal events and the clock |
| `src/terminal.rs` | The terminal guard, the signal handling, the focus reports turned on beside mouse capture and off on every way out, the start-up OSC 11 background query, the mode-2031 colour-scheme reports, the synchronized-output bracket around each frame and the suspend |
| `src/input/` | The pseudo-terminal interposer in front of crossterm's own reader: the saved real terminal, the copy thread, the filter that takes the mode-2031 colour-scheme reports out, the pause around the editor and a stop, and the restore |
| `src/notify_osc.rs` | The OSC 9 desktop notification and the check of which terminals show it, an adapted port under Apache-2.0 |
| `src/paste_burst.rs` | The paste-burst detector that takes a fast run of keys as one paste, an adapted port under Apache-2.0 |
| `src/external_editor.rs` | The `Ctrl+G` editor run on an owner-only draft file and the start sweep of drafts a crashed screen left, an adapted port under Apache-2.0 |
| `src/text/` | The pure string functions: the sanitizers, the cut, the pad, the count and the age forms |
| `src/style/` | The styling: `sheet.rs` holds the inks, roles, glyphs, border, column widths and the two sets of three surface pairs, `look.rs` the types, the resolver and `Look::on`, which scopes a part to one surface, `mod.rs` the theme, `metrics.rs` the sizes and `ascii.rs` the fallback table |
| `src/layout/` | The three bands, a pane's geometry, the answer panel's rows and the palette's fit |
| `src/components/` | The 36 visual parts of the screen, one part per file |
| `src/screens/` | The band split, the draw order, the ASCII pass and the four pane screens |

---

## 12. VALIDATION

Run from the repository root:

```bash
cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check
cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --release --test pty_smoke
```

The last command runs the release binary in a pseudo-terminal and approves one item. The `answer_flow`, `chat`, `cli_client`, `end_to_end` and `pty_smoke` targets run the fake bots CLI at `tests/fixtures/bots` instead of the real one. The `panes`, `render_keys`, `golden` and `gallery` targets draw from states the tests build, and `architecture` reads the crate's own sources, so none of them starts a CLI at all.

The frame comparisons write only when a run asks them to. `BOTS_FRAMES_WRITE=1` turns the `panes`, `chat`, `answer_flow` and `end_to_end` comparisons into writes of `design/mockups.md` and `design/chat-mockups.md`, and `BOTS_GOLDEN_WRITE=1` rewrites the files under `tests/golden/`. [`design/write-frames.sh`](design/write-frames.sh) runs the first pass, copies each design document to the file CI diffs and then runs its test targets again plainly, so a test that spells a glyph in its own assertion is named rather than silently rewritten. Neither variable is set in CI, and the script never runs there.

---

## 13. DESIGN DOCUMENTS

- [`design/mockups.md`](design/mockups.md) holds one frame per screen state at 80x24 and 120x40, and the too-small screen at 30x7.
- [`design/chat-mockups.md`](design/chat-mockups.md) holds the Chat tab's thirteen states at 80x24 and 120x40, copied from the approved chat design.
- [`../../skilled-bot-status/references/terminal-screen.md`](../../skilled-bot-status/references/terminal-screen.md) describes the key bindings, glyphs, panes, payloads, thread model and size floor.

---

## 14. DESIGN REFERENCE AND LICENCE

openhuman's terminal client (licensed GPL-3.0) was read as a design reference for the screen's shape, the terminal guard, the minimum-size screen, the footer key line, the banner and the two palettes, and no code or text was copied from it. The crate is MIT.

`src/notify_osc.rs` is an adapted port of `codex-rs/tui/src/notifications/osc.rs` from OpenAI Codex at commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, under the Apache License, Version 2.0. The file keeps the Apache-2.0 header, the Codex NOTICE lines and the Ratatui attribution lines, and says how it was changed. [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md) names the source path and the commit and holds the licence text. `Cargo.toml` names both licences in its `license` field, `MIT AND Apache-2.0`; the field changed for that file alone, and the dependencies and `Cargo.lock` did not.

`src/paste_burst.rs` is an adapted port of `codex-rs/tui/src/bottom_pane/paste_burst.rs` from OpenAI Codex at the same commit, `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, under the Apache License, Version 2.0. It keeps the Apache-2.0 header, the Codex NOTICE lines and the Ratatui attribution lines, and says how it was changed. [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md) names its source path and the commit. It imports only `std`, so it added no dependency, and the `license` field already named Apache-2.0.

`src/external_editor.rs` is an adapted port of `codex-rs/tui/src/external_editor.rs` from OpenAI Codex at the same commit, `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, under the Apache License, Version 2.0. It keeps the Apache-2.0 header, the Codex NOTICE lines and the Ratatui attribution lines, and says how it was changed. [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md) names its source path and the commit. The source's `tokio`, `tempfile`, `thiserror`, `color_eyre` and `codex_protocol` uses were replaced with `std` and `libc`, so it added no dependency.

---

## 15. THE SCREEN

The shell splits the frame into three bands: the tab strip on the first row, the body and the status bar on the last row. The body keeps one page column at each side and draws every list pane inside a thin rounded rule with the pane's title on its top edge, one blank column between two panes. The chat pane draws no rule and names itself on its first row, and the bots column stands open behind one thin rule at its right edge. A list pane of three rows or more draws its rule, so the 24x8 floor still draws a ruled pane with four text rows, and a shorter pane draws its text alone.

The tab strip opens with ` bots` and the four tabs `1 Activity` to `4 Chat` on the page. The active tab stands on a solid grey chip (`#505050`), the strip's only fill, and the Inbox tab carries its open count as `(N)` while an item waits, beside its digit too when the strip has collapsed the label. The age of the screen's read, as `read 4s ago`, or a warning flag when a read failed, a read went stale or a listener is down, stands at the strip's right end. A strip too narrow for the full row drops its right-hand text first. A narrower strip keeps the active tab's label, collapses every other tab to its digit and drops the brand, and the warning it cannot hold goes to the status bar. A mono frame keeps no chip and names the active tab by its bold label.

Each list pane names itself on its rule and the chat pane on its first row. The Activity title carries the counts, as `Activity · 2 need you · 1 working · 1 failed`, the Inbox title counts what waits and what expired, the Routines title counts the routines, the chat pane names the bot and its message count, and a detail pane names the bot and what it does now, as `hello · 1 needs you`, then opens on the item's own text.

The status bar holds the keys on the page, each key in the accent and bold and each label quiet, and its right end says one thing per frame, in this order: the exit hint, a toast, the first line of a failure with its re-run command while it fits, the warning the tab strip could not hold, then a run that just finished. A run that was working in one Activity read and is done or failed in the next draws `✓ hello done` or `✗ hello failed` for five seconds, with a failed run's mark and words in the same roles the failure line uses, and when several runs finish in one read a failed run is named first whatever the read order, else the first run read, and the rest are counted, as `✓ hello done +1` or `✗ digest failed +1`. A failure holds the line for its five seconds: a later read in which runs only finished well adds them to its count, and only a newer failure replaces it. Otherwise the right end is blank, because the tab strip names the read's age, the Inbox tab counts what waits and the Activity title counts what works.

The dark palette is Claude Code's dark theme: its inactive grey for quiet text, its suggestion blue-violet for focus and work, Claude orange for what waits on you and its error pink for a failure. It is decided once in the sheet and the tier is read once at start:

| Part | 16 colours | 256 | truecolor | Weight |
|---|---|---|---|---|
| Muted: the tab labels, the rules and a row's age | default | 246 | #999999 | dim at 16 colours |
| Accent: focus, the composer's frame and a key | light blue | 147 | #b1b9f9 | bold on a key |
| Needs you | yellow | 173 | #d77757 | bold at 16 colours |
| Working | light blue | 147 | #b1b9f9 | none |
| Failed | red | 204 | #ff6b80 | none |
| Done and the quiet states | default | 246 | #999999 | dim at 16 colours |

A `COLORTERM` of `truecolor` or `24bit` takes the RGB values, a `TERM` that holds `256color` the indexed ones, and every other terminal takes the 16 words. Mono comes from `--mono`, from a `NO_COLOR` set to a value that is not empty or from `TERM=dumb`, or from a stdout that is not a terminal: every colour and background is dropped and every weight is kept, so the glyph, the weight and the word still carry the meaning.

The sheet names four surfaces. Each one is a fill with the inks chosen against it, held as a surface pair, and the ask takes the chrome pair. The sheet holds both sets, one for a dark page and one for a light one, and the look takes the set its page calls for. The active tab's chip is no surface: it is a grey fill with the ink the sheet chose for it.

| Surface | Where it draws |
|---|---|
| Chrome | No part paints this fill. The tab strip and the status bar draw on the page, and the ask draws through this pair. |
| Raised | An open docked panel. |
| Selection | The selected row's band, and the shown bot's lines in the bots pane. |
| Ask | An open ask in the detail pane. |

The fills draw at 256 colours and at truecolor only. A 16-colour terminal draws the page alone, and mono or `--ascii` drops every fill, so a part keeps the style it had. A drawing part names the plane, not a colour: it draws with `Look::on(surface)` and takes its inks from that surface pair, so a fill and its inks move together.

The lists, the detail pane and its dock stand on the page inside their rules. The chat transcript and the welcome block stand open on the page with no rule, and the composer stands inside its own rounded frame with a status line under it. The operator's line stands behind the accent bar `▎` with its sender and age under it, and a reply opens on `●`. The selected row's band is painted edge to edge across its list, so the row reads as one band from its first cell to its last, and a wrapped row bands on both its lines. A state glyph draws in its state's colour with no chip behind it. An open ask fills the detail pane inside its rule from the padding column on one side to the padding column on the other, so it reads as the one filled block of the pane.

The page is measured at start. The screen writes an OSC 11 query before it draws, then reads the terminal's answer for up to 200 ms, and the first frame follows. A reply of luminance 0.18 or above picks the light pairs, and a reply below that or silence picks the dark pairs. An answer that arrives after the window is swallowed, so the screen never takes it for keys. Under the same conditions the screen turns on mode 2031, so the terminal reports `CSI ? 997 ; 1 n` when it switches to dark and `CSI ? 997 ; 2 n` when it switches to light, and the frame redraws for the reported side at once. The start-up page stays where it lies on that side, and the side's fixed pairs stand in where it does not. crossterm 0.29's event reader cannot carry such a report: it holds a `CSI ?` sequence ending in `n` until a later `u` or `c` arrives, and every key typed in between is lost. So a pseudo-terminal interposer stands in front of crossterm's reader (`src/input/`): at start the real terminal moves to a saved descriptor and the pseudo-terminal's slave takes descriptor 0 before crossterm's first read, and a copy thread reads the real terminal, takes the two reports out and writes every other byte, unchanged, to the master. crossterm's own reader, unmodified, parses keys, pastes and mouse reports from there, and its own `SIGWINCH` source sends each resize, which the key loop copies onto the pseudo-terminal. A lone escape is held at most 15 ms, and when it goes on it goes in a write of its own: the bytes after it wait, at most 10 ms, until crossterm has read it, so an Esc followed at once by a mouse report, an arrow key or a paste reaches crossterm as Esc and that event, never as Esc and typed keys. A longer report prefix waits for its rest with no limit, as crossterm's own parser waits for an unfinished sequence, and a pause drops it, because its tail goes to the program that has the terminal next; nothing inside a bracketed paste is held or taken. The external editor gets the real terminal as its stdin while the copy thread is paused, and every other child takes a null or piped stdin. The guard turns the reports and the real terminal's raw mode off on exit, on a panic, across `Ctrl+Z` and around the external editor, and the interposer puts the real terminal back on descriptor 0 when the screen ends or panics. A panic while the editor or a stop has the terminal leaves descriptor 0 alone, and the interposer comes out when the screen ends. The interposer goes in whenever stdin is a terminal, so even a report the screen never asked for costs no key; reports reach the frame only while the screen follows the theme. A terminal that never reports keeps the start-up choice. `BOTS_NO_BG_QUERY=1` skips the query and the follow, and `--theme dark` or `--theme light` overrides both.

Each frame sits in a DEC mode 2026 bracket on a terminal, so the terminal swaps a whole frame rather than half of one.

A web link in a chat reply, a detail page or the detail column is wrapped in an OSC 8 pair only where the terminal reads one. `TERM_PROGRAM` has to be `Orca`, `iTerm.app`, `WezTerm` or `ghostty`, and the frame has to be neither mono nor ASCII. Only `http` and `https` links are wrapped, and a link of any other scheme stays plain text.

The bots pane draws from 132 columns while a bot is installed. It takes the frame's columns 1 to 30, the thin rule at its right edge included, with no box around it and the title `Bots N` on its first row, and the main pane starts one blank column after it. It holds two lines per bot while the column has the rows for them, each bot's tile and name, its alias when it has one, with its state mark after the name, and the bot the main pane draws stands on the selection band. It lists every bot the checkout defines, from the status read's `checkout.bots`, and a bot that has never run stands last with the idle mark `○` (`.` under ASCII) and `No run yet`. From 107 to 131 columns the column draws in a compact form six columns wide, its rule included and with no title: one line per bot, its tile and its state glyph, so the main region keeps 98 columns or more and the detail pane still stands beside the list. A click on a line, full or compact, shows that bot.

A phone keeps the selected row on screen. From 28 body rows and a pane narrower than 100 columns a list docks four lines of the selected row's detail under a rule at the bottom of the pane:

| Frame | What it draws |
|---|---|
| 46x36 portrait | A pane of 32 text rows with those four lines docked under their rule. The bottom 16 rows, all a phone shows with its keyboard open, hold that detail, an open approval or the composer |
| 92x12 landscape | A pane of eight text rows, below the 28 a dock needs, so no detail docks, and below the nine the composer's frame needs, so the chat composer is one bare row |

Both phone grids keep every fill, the 46x36 portrait with its docked detail and the 92x12 landscape with its one-row composer.
