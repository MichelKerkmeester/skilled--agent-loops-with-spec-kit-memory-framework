---
title: "Design: Terminal screen key map after Claude Code parity"
description: "The complete key map of the terminal screen once the 32 UI rows of the Claude Code parity research are built: every key, its context, its action with the label it draws, and the source that puts it there."
trigger_phrases:
  - "key map after parity"
  - "bots ui parity keys"
  - "claude code parity key map"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# Terminal screen key map after Claude Code parity

This is the whole key map the screen has once the parity rows are built. It is not a delta. A key that is not in the table of section 3 is not bound.

It replaces the key-map delta of phase 018 child 009, which was approved by the operator on 2026-11-29 (Q040); `design/key-map.md` supersedes it, and keeps every key it approved. Children 001, 003, 009 and 013 of phase 018 read their keys here, and the frames those keys act in are in `design/interaction-spec.md`. Until the last line of this file reads `| **Approved** | Met |`, the screen's keys are the ones of today's two approved files and nothing in this table is built.

Every key here is pressed by the operator. No key starts, queues, schedules or answers a run of one bot on behalf of another, and no key reopens the build goal's D1 to D6.

### Changes from today's key map

Four rules of today's two approved files change. The approval of section 7 covers each one by name, and section 4 lists the keys.

- **A digit answers a decision item.** Today's rule 3.1 says that with no options `1` is unbound and does nothing. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:84] After parity `1` to `9` pick the row at that position in both shapes, so `1` on a decision item sends approve once. This reverses that rule.
- **`n` is no longer the only key that denies.** Today's rule 3.3 says only `n` denies. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:96] After parity `Deny` is a row of the list, so `Enter` on that row and the digit of that row deny too. On a choice item with two options that digit is `3`, which does nothing today. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1714] This reverses that rule. An unbound key still does nothing, and `Esc` and `Ctrl+C` still never answer.
- **Leaving takes two presses.** Rule 3.3 also says `Ctrl+C` quits in `main` and `inbox`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:94] After parity the first press draws a hint and the second quits. The same holds for `Ctrl+D` outside the too-small screen.
- **A bound key is drawn in its footer or listed in help.** Today a bound key is drawn in the frame that binds it, and every bound key is in the footer from 67 columns. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:15] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:17] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:72] After parity `Ctrl+P`, `Ctrl+L` and `Ctrl+Z` are listed in help only, as are `r`, `Enter` on Activity and Routines and `y` on a menu confirm line. The widest footer line is 79 columns and a narrower line keeps its labels by the priority rule of UI-24.

The first two follow from the numbered list the operator set on 2026-11-29. A digit and `Enter` send only for a row that is shown, by the rule under the table of section 3.

009's delta is a third approved file. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/design/key-map-delta.md:56] This map keeps every key it approved: `r` and `Enter` on Activity and Routines and `y` on a menu confirm line are rows of section 3, and its read commands open item and go to bot are the menu commands `open` and `bot` of `design/interaction-spec.md` section 3. Each meaning below follows Claude Code parity and is listed for the operator.

- **`/`** filtered the visible list. It now opens the command menu, and the filter is the menu command `filter <text>`. This changes an operator-approved key (Q040); operator to confirm.
- **`?`** opened a help view of the current context's keys. The help panel also lists the contexts entered from there and scrolls. This changes an operator-approved key (Q040); operator to confirm.
- **`j` and `k`** keep their action, and their label `j/k select` becomes `↑↓ jk select`. This changes an operator-approved key (Q040); operator to confirm.
- **A menu confirm line** ran on `y` and closed on any other key. `y` and a second `Enter` now send it, `Esc` goes back to the list and other keys do nothing. This changes an operator-approved key (Q040); operator to confirm.
- **`r refresh` and `Enter open` on Activity and Routines** were drawn labels. They are listed in help only, so the footer lines of section 5 and the frames stay as drawn. This changes an operator-approved key (Q040); operator to confirm.

---

## 1. HOW TO READ THE SOURCE COLUMN

| Source | Means |
|--------|-------|
| `KM:<n>` | Kept. Line `<n>` of today's key map, `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md` |
| `KD:<n>` | Kept. Line `<n>` of today's chat delta, `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md` |
| `KQ:§<n>` | Kept. Section `<n>` of 009's approved delta, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/design/key-map-delta.md` (Q040) |
| `UI-nn` | New. The row of `research/research.md` that adds the key, with its rule in `design/interaction-spec.md` section 7 |
| `UI-nn, was KM:<n>` or `UI-nn, was KQ:§<n>` | Changed. The key is bound today at that line, or by that section of 009's approved delta, and the UI row changes what it does |
| `KM:<n>, label UI-nn`, `KQ:§<n>, label UI-nn`, `KQ:§<n>, clause UI-nn` or `KM:<n>, arming UI-nn` | Kept, with the label or one clause changed by the UI row |

The Action column ends with the label the key draws and where. `line 1` and `line 2` are the two footer lines. `help only` means the key has a label, draws it in no footer and is listed in the help panel. Today every bound key is drawn in the frame that binds it. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:15] After parity every bound key is drawn in its footer or listed in help, and the help panel lists them all.

---

## 2. THE EIGHT CONTEXTS

Today's seven contexts stay, and `help` is the eighth. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:564] A context is exclusive: while a panel is open no `main` key is bound. [SOURCE: .skilled/crates/bots-tui/src/state.rs:848] The prompt's shortcut rows are bound only while the item is open and no answer is out. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:302]

| Context | Where it is | Modes |
|---------|-------------|-------|
| `main` | The Activity, Routines and Chat tabs, no panel open, no message being typed | None. Six rows bind on the Chat tab only |
| `inbox` | The Inbox tab, no panel open | None |
| `list` | The rows of the Activity, Inbox and Routines panes, inside `main` or `inbox` | None |
| `chat` | The Chat tab after `Enter` or `b` | Typing and picking |
| `overlay` | The approval or question prompt, open | List, typing and confirming. The list keys are live only while the item is open and no answer is out, which is the condition today's shortcut rows carry |
| `palette` | The command menu, open | List and confirming |
| `help` | The help panel, open | None |
| `too-small` | Below 24 columns or 8 rows | None |

The context the crate calls `palette` is drawn as the command menu. The name stays so that a kept row still matches its line in today's map.

A bracketed paste is not a key and has no row, as today. [SOURCE: .skilled/crates/bots-tui/src/state.rs:626] In a chat draft it now keeps its line feeds, under UI-19. In the prompt's typed line each line break is still one space, and everywhere else a paste does nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1820]

---

## 3. THE KEY TABLE

| Key | Context | Action | Source |
|-----|---------|--------|--------|
| `Alt+1` | `main`, `inbox` | Select the Activity tab. Label `Alt+1..4 tabs`, line 1 | KM:44 |
| `Alt+2` | `main`, `inbox` | Select the Inbox tab. Label `Alt+1..4 tabs`, line 1 | KM:45 |
| `Alt+3` | `main`, `inbox` | Select the Routines tab. Label `Alt+1..4 tabs`, line 1 | KM:46 |
| `Alt+4` | `main`, `inbox` | Select the Chat tab. Label `Alt+1..4 tabs`, line 1 | KM:47 |
| `[` | `main`, `inbox` | Select the previous tab, wrapping from the first to the last. Label `[ ] cycle`, line 1 | KM:48 |
| `]` | `main`, `inbox` | Select the next tab, wrapping from the last to the first. Label `[ ] cycle`, line 1 | KM:49 |
| `/` | `main`, `inbox` | Open the command menu. Label `/ commands`, line 2 | UI-07, was KQ:§1 |
| `Ctrl+P` | `main`, `inbox` | Open the command menu. Label `Ctrl+P commands`, help only | UI-07, was KM:68 |
| `?` | `main`, `inbox` | Open the help panel. Label `? help`, line 2 | UI-02, was KM:69 |
| `r` | `main`, `inbox` | Refresh the visible tab now. Label `r refresh`, help only | KQ:§1, label UI-02 |
| `Ctrl+C` | `main`, `inbox` | Draw the exit hint. A second press while the hint is drawn quits, writing nothing. Label `Ctrl+C exit`, line 2 | UI-09, was KM:70 |
| `Ctrl+D` | Every context except `too-small` | Draw the exit hint. A second press while the hint is drawn quits. Label `Ctrl+D exit`, line 2 | UI-09, was KM:72 and KD:55 |
| `Ctrl+D` | `too-small` | Quit at once. Label `Ctrl+D exit`, in the too-small message | KM:72 |
| `Ctrl+L` | Every context except `too-small` | Clear the terminal and redraw the frame, changing no state. Label `Ctrl+L redraw`, help only | UI-27 |
| `Ctrl+Z` | Every context except `too-small`, on Unix. Unbound elsewhere | Suspend to the shell, then redraw with a fresh read on return. Label `Ctrl+Z suspend`, help only | UI-32 |
| `Up` | `list` | Move the selection up one row. Label `↑↓ jk select`, line 1 | KM:50, label UI-26 |
| `Down` | `list` | Move the selection down one row. Label `↑↓ jk select`, line 1 | KM:51, label UI-26 |
| `k` | `list` | Move the selection up one row. Label `↑↓ jk select`, line 1 | KQ:§1, label UI-26 |
| `j` | `list` | Move the selection down one row. Label `↑↓ jk select`, line 1 | KQ:§1, label UI-26 |
| `PgUp` | `list` | Move the selection up one page. Label `PgUp/PgDn page`, line 1 | KM:52 |
| `PgDn` | `list` | Move the selection down one page. Label `PgUp/PgDn page`, line 1 | KM:53 |
| `Enter` | `list`, in `inbox` | Open the selected item's prompt. Label `Enter open`, line 1 | KM:54 |
| `Enter` | `list`, on Activity and Routines | Drill into the selected row. Label `Enter open`, help only | KQ:§1, label UI-02 |
| `Up` | `main`, Chat tab | Move the transcript window up one line. Label `↑↓ scroll`, line 1 | KD:37 |
| `Down` | `main`, Chat tab | Move the transcript window down one line. Label `↑↓ scroll`, line 1 | KD:38 |
| `PgUp` | `main`, Chat tab | Move the transcript window up one window. Label `PgUp/PgDn page`, line 1 | KD:39 |
| `PgDn` | `main`, Chat tab | Move the transcript window down one window. Label `PgUp/PgDn page`, line 1 | KD:40 |
| `Enter` | `main`, Chat tab, a bot chosen | Enter `chat` in typing mode, the draft kept from the last time. Label `Enter type`, line 1 | KD:41 |
| `b` | `main`, Chat tab | Enter `chat` in picking mode. Label `b bot`, line 2 | KD:42 |
| `a` to `z`, `A` to `Z`, `0` to `9`, space and punctuation | `chat`, typing | Insert it at the caret of the draft. Label `type message`, line 1 | UI-20, was KD:43 |
| `Enter` | `chat`, typing, no send in flight | Send the draft. A draft blank after trimming sends nothing. Label `Enter send`, line 1 | KD:44 |
| `Ctrl+J` | `chat`, typing | Insert a line feed at the caret. Label `Ctrl+J new line`, line 2 | UI-19 |
| `Up` | `chat`, typing | Move the caret up one draft row. On the first row, put the previous sent line in the draft. Label `↑↓ history`, line 1 | UI-18, was KD:45 |
| `Down` | `chat`, typing | Move the caret down one draft row. On the last row, put the next sent line in the draft, or the saved draft after the newest. Label `↑↓ history`, line 1 | UI-18, was KD:46 |
| `Left` | `chat`, typing | Move the caret one character left. Label `←→ Home End move`, line 2 | UI-20 |
| `Right` | `chat`, typing | Move the caret one character right. Label `←→ Home End move`, line 2 | UI-20 |
| `Home` | `chat`, typing | Move the caret to the start of its line. Label `←→ Home End move`, line 2 | UI-20 |
| `End` | `chat`, typing | Move the caret to the end of its line. Label `←→ Home End move`, line 2 | UI-20 |
| `Backspace` | `chat`, typing | Delete the character before the caret. Label `Bksp delete`, line 1 | UI-20, was KD:47 |
| `Ctrl+U` | `chat`, typing | Clear the draft and keep it as the newest history line. Label `Ctrl+U clear`, line 1 | UI-15 |
| `Esc` | `chat`, typing | Leave `chat` for `main` and keep the draft. Label `Esc leave`, line 1 | KD:48 |
| `Ctrl+C` | `chat`, typing | Leave `chat` for `main` and keep the draft, writing nothing. Label `Ctrl+C leave`, line 2 | KD:49 |
| `Up` | `chat`, picking | Move the bot selection up one row. Label `↑↓ select`, line 1 | KD:50 |
| `Down` | `chat`, picking | Move the bot selection down one row. Label `↑↓ select`, line 1 | KD:51 |
| `Enter` | `chat`, picking | Choose the selected bot, read its conversation and return to `main`. Label `Enter choose`, line 1 | KD:52 |
| `Esc` | `chat`, picking | Return to `main` and keep the bot chosen before. Label `Esc close`, line 1 | KD:53 |
| `Ctrl+C` | `chat`, picking | Return to `main` and keep the bot chosen before. Label `Ctrl+C close`, line 2 | KD:54 |
| `Up` | `overlay`, list | Move the cursor up one row. From no row, go to the last row. Label `↑↓ move`, line 1 | UI-05 |
| `Down` | `overlay`, list | Move the cursor down one row. From no row, go to the first row. Label `↑↓ move`, line 1 | UI-05 |
| `Enter` | `overlay`, list | Pick the row under the cursor, while that row is shown. On a row that is not shown, bring it into view and send nothing. With the cursor on no row, do nothing. Label `Enter pick`, line 2 | UI-05 |
| `1` to `9` | `overlay`, list | Pick the row at that position, in both shapes, while that row is shown. On a row that is not shown, put the cursor on it, bring it into view and send nothing. Label `1-9 pick`, line 1 | UI-05, was KM:64 |
| `y` | `overlay`, list, no options | Pick `Approve once`: answer `approve` with `--scope once`. Label `y approve once`, line 1 | KM:63 |
| `n` | `overlay`, list | Pick `Deny`: answer `deny` with `--scope deny`. Label `n deny`, line 1 | KM:62 |
| `t` | `overlay`, list | Pick `Type an answer…`: enter text mode, in both shapes. Label `t type`, line 1 | UI-03, was KM:61 |
| `PgUp` | `overlay`, every mode | Move the view up by its own height. The cursor goes to no row when its row leaves the view. Label `PgUp/PgDn page`, line 2 | UI-04 |
| `PgDn` | `overlay`, every mode | Move the view down by its own height. The cursor goes to no row when its row leaves the view. Label `PgUp/PgDn page`, line 2 | UI-04 |
| `Esc` | `overlay`, list and typing | Close the prompt and write nothing. Label `Esc close`, line 1 | KM:60 |
| `Ctrl+C` | `overlay`, every mode | Close the prompt, writing nothing. Label `Ctrl+C close`, line 2 | KM:71 |
| `a` to `z`, `A` to `Z`, `0` to `9`, space and punctuation | `overlay`, typing | Insert it at the caret of the answer. Label `type answer`, line 1 | UI-20, was KM:65 |
| `Enter` | `overlay`, typing | Send the typed answer. A line blank after trimming sends nothing. Label `Enter send`, line 1 | KM:59 |
| `Backspace` | `overlay`, typing | Delete the character before the caret. Label `Bksp delete`, line 1 | UI-20, was KM:66 |
| `Left` | `overlay`, typing | Move the caret one character left. Label `←→ Home End move`, line 2 | UI-20 |
| `Right` | `overlay`, typing | Move the caret one character right. Label `←→ Home End move`, line 2 | UI-20 |
| `Home` | `overlay`, typing | Move the caret to the start of the line. Label `←→ Home End move`, line 2 | UI-20 |
| `End` | `overlay`, typing | Move the caret to the end of the line. Label `←→ Home End move`, line 2 | UI-20 |
| `Enter` | `overlay`, confirming | Send the standing approval the confirm line names, while that line is shown. Otherwise bring it into view and send nothing. Label `Enter confirm`, line 1 | UI-30 |
| `Esc` | `overlay`, confirming | Go back to the list and write nothing. Label `Esc back`, line 1 | UI-30 |
| `Up` | `palette`, list | Move the armed row up one command. With no row armed, arm the first. Label `↑↓ select`, line 1 | KM:55, arming UI-17 |
| `Down` | `palette`, list | Move the armed row down one command. With no row armed, arm the first. Label `↑↓ select`, line 1 | KM:56, arming UI-17 |
| `a` to `z`, `A` to `Z`, `0` to `9`, space and punctuation | `palette`, list | Add it to the filter line. Label `type to filter`, line 1 | KM:57 |
| `Backspace` | `palette`, list | Delete the last character of the filter line. Label `Bksp delete`, line 1 | KM:67 |
| `Enter` | `palette`, list, a row armed | Run the armed command. A write verb draws its confirm line and sends nothing, and `filter`, `open` and `bot` apply at once. Label `Enter select`, line 1 | UI-07, was KM:58 |
| `Esc` | `palette`, list | Close the menu and send nothing. Label `Esc close`, line 1 | KM:60 |
| `Ctrl+C` | `palette`, every mode | Close the menu, sending nothing. Label `Ctrl+C close`, line 2 | KM:71 |
| `Enter` | `palette`, confirming | Send the command the confirm line names, while that line is shown. Otherwise bring it into view and send nothing. Label `Enter confirm`, line 1 | UI-07 |
| `Esc` | `palette`, confirming | Go back to the list and send nothing. Label `Esc back`, line 1 | UI-07 |
| `y` | `palette`, confirming | Send the command the confirm line names, as `Enter` does, while that line is shown. Otherwise bring it into view and send nothing. Label `y run`, help only | KQ:§2, clause UI-07 |
| `?` | `help` | Close the help panel. Label `Esc/? close`, line 1 | UI-02 |
| `Esc` | `help` | Close the help panel. Label `Esc/? close`, line 1 | UI-02 |
| `Ctrl+C` | `help` | Close the help panel. Label `Ctrl+C close`, line 2 | UI-02 |
| `Up` | `help` | Scroll the panel up one row. Label `↑↓ scroll`, line 1 | UI-02 |
| `Down` | `help` | Scroll the panel down one row. Label `↑↓ scroll`, line 1 | UI-02 |
| `PgUp` | `help` | Scroll the panel up by its own height. Label `PgUp/PgDn page`, line 1 | UI-02 |
| `PgDn` | `help` | Scroll the panel down by its own height. Label `PgUp/PgDn page`, line 1 | UI-02 |

No key carries two meanings inside one context and mode. `Enter` opens in the inbox list, drills into a row on Activity and Routines, starts typing on the Chat tab, sends a typed line, chooses a bot, picks a prompt row, runs a menu command and confirms a confirm line, and each of those is a context or a mode of its own. `Esc` and `Ctrl+C` close, leave or go back one step and never answer. `Ctrl+D` means the same in every context but the too-small screen, where the hint has no row to draw on.

A row or a confirm line is shown when all of it is in view. One that is taller than the view is shown when its last line is on the last line of the view. `Enter`, a digit or `y` on a menu confirm line sends nothing for text that is not shown, and `design/interaction-spec.md` section 1 gives the rule in full. Opening a confirm line brings all of it into view.

Inside a typed message, a typed answer and the menu's filter line every printable key is text. That holds for `/`, `?`, `[`, `]`, `b`, `j`, `k`, `r`, `y`, `n`, `t` and the digits, as it does today for the keys that exist today. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:84]

---

## 4. WHAT CHANGES AGAINST TODAY'S MAP

Today's two files bind 48 rows: 29 in the screen's key map and 19 in the chat delta. This table binds 84. Three of today's rows are written here as two rows each, one per context, and the chat delta's `Ctrl+D` row is folded into the shared one, so 50 rows of this table come from today's 48. Of the 84, 33 are kept as they are, 9 are kept with one clause or a label changed, 14 change what a bound key does and 28 are new. Six rows come from 009's approved delta (Q040). `y` on a menu confirm line is kept with one clause added. `r`, `Enter` on Activity and Routines, `j` and `k` are kept with their label changed. `/` changes what it does.

| Change | Keys | Row |
|--------|------|-----|
| New | `?`, `Esc`, `Ctrl+C`, `Up`, `Down`, `PgUp`, `PgDn` in the new context `help` | UI-02 |
| Changed | `?` in `main` and `inbox` opens help, where today it opens the palette | UI-02 |
| Changed | `t` in `overlay` is bound on a choice item too | UI-03 |
| New | `PgUp`, `PgDn` in `overlay`. The cursor leaves a row that leaves the view | UI-04 |
| New | `Up`, `Down`, `Enter` in `overlay`, list. `Enter` on the `Deny` row denies, which replaces the rule that only `n` denies (KM:96) | UI-05 |
| Changed | `1` to `9` in `overlay` pick a row in both shapes, where today they are unbound on a decision item. A digit now sends approve once or deny on its row, which replaces rule 3.1 (KM:84) and rule 3.3 (KM:96) of today's map | UI-05 |
| Changed | `/` in `main` and `inbox`, from 009's approved delta, opens the command menu where the delta opened a filter line | Q040, UI-07 |
| Changed | `Ctrl+P` in `main` and `inbox` opens the command menu of operator verbs, and its label leaves the footer | UI-07 |
| Changed | `Enter` in `palette` runs a command, and a write verb waits on a confirm line | UI-07 |
| New | `Enter`, `Esc` in `palette`, confirming | UI-07 |
| Changed | `Ctrl+C` in `main` and `inbox` and `Ctrl+D` in every context except `too-small` take two presses | UI-09 |
| New | `Ctrl+U` in `chat`, typing | UI-15 |
| Clause | `Up`, `Down` in `palette` arm the first row when none is armed | UI-17 |
| Changed | `Up`, `Down` in `chat`, typing move the caret between draft rows before they recall history | UI-18 |
| New | `Ctrl+J` in `chat`, typing | UI-19 |
| New | `Left`, `Right`, `Home`, `End` in `chat`, typing and in `overlay`, typing | UI-20 |
| Changed | Printable keys and `Backspace` in `chat`, typing and in `overlay`, typing act at the caret | UI-20 |
| Label | `j`, `k` in `list` draw `↑↓ jk select`, from 009's approved delta | Q040, UI-26 |
| Label | `Up`, `Down` in `list` draw `↑↓ jk select` | UI-26 |
| New | `Ctrl+L` in every context except `too-small` | UI-27 |
| New | `Enter`, `Esc` in `overlay`, confirming | UI-30 |
| New | `Ctrl+Z` in every context except `too-small`, on Unix only | UI-32 |
| Label | `r` in `main` and `inbox`, from 009's approved delta, is listed in help only | Q040, UI-02 |
| Label | `Enter` in `list` on Activity and Routines, from 009's approved delta, is listed in help only | Q040, UI-02 |
| Clause | `y` in `palette`, confirming, from 009's approved delta, sends only while the confirm line is shown | Q040, UI-07 |
| Rule | `Enter`, a digit or `y` on a menu confirm line sends only for a row or a confirm line that is shown. Otherwise the press brings it into view | UI-04, UI-05, UI-07, UI-30 |
| Rule | A bound key is drawn in its footer or listed in help. That replaces the rule that a bound key is drawn in the frame that binds it (KM:15, KD:17) and the 67-column floor of KD:72 | UI-02, UI-07, UI-24, UI-27, UI-32 |

Two labels of today's map leave the footers. `Ctrl+P/? commands` splits into `/ commands`, `? help` and the help-only `Ctrl+P commands`. `↑↓ select` on a list becomes `↑↓ jk select`.

The research marks UI-18 as a row that leaves the key map unchanged. `Up` and `Down` keep their keys there, but their action gains a condition, so this file lists both as changed.

---

## 5. THE FOOTER LINES

The footer is still generated from the key table. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:33] These are the lines at 80 columns. Below that a line keeps its labels by the priority rule of UI-24.

| Context and mode | Footer line 1 | Footer line 2 |
|------------------|---------------|---------------|
| `main`, Activity and Routines | `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page` | `/ commands · ? help · Ctrl+C exit · Ctrl+D exit` |
| `inbox` | `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open` | `/ commands · ? help · Ctrl+C exit · Ctrl+D exit` |
| `main`, Chat tab | `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type` | `/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit` |
| `chat`, typing | `type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear` | `Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit` |
| `chat`, typing, a send in flight | `type message · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear` | `Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit` |
| `chat`, picking | `↑↓ select · Enter choose · Esc close` | `Ctrl+C close · Ctrl+D exit` |
| `overlay`, list, a decision item | `↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close` | `Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| `overlay`, list, a choice item | `↑↓ move · 1-9 pick · t type · n deny · Esc close` | `Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| `overlay`, typing | `type answer · Enter send · Bksp delete · Esc close` | `←→ Home End move · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| `overlay`, confirming | `Enter confirm · Esc back` | `PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| `overlay`, an answer out or the item gone | `Esc close` | `PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` |
| `palette`, list | `↑↓ select · type to filter · Bksp delete · Enter select · Esc close` | `Ctrl+C close · Ctrl+D exit` |
| `palette`, confirming | `Enter confirm · Esc back` | `Ctrl+C close · Ctrl+D exit` |
| `help` | `↑↓ scroll · PgUp/PgDn page · Esc/? close` | `Ctrl+C close · Ctrl+D exit` |
| `too-small` | `Too small · Ctrl+D exit`, the one message | None |

The widest line is 79 columns, line 1 of a typed message. The prompt keeps deny before approve in its footer, as today. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:152]

---

## 6. KEYS WE DO NOT BIND

| Key | Why not |
|-----|---------|
| `/` as a row filter | 009's approved delta binds it (Q040). Under UI-07 `/` opens the menu and the row filter is the menu command `filter <text>` |
| A letter for the standing grant | Today's map leaves `a` unbound because no rule store exists. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:119] The grant of child 013 is a list row with a confirm line, set by the operator on 2026-11-29, so it still has no letter |
| `Esc` in `main` and `inbox` | It does nothing there today and still does nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:843] |
| `Tab`, `Shift+Tab` | Unbound today, and the research rules out `Tab` to accept a menu row. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:116] [SOURCE: research/research.md:185] |
| `Shift+Enter`, `Ctrl+Enter` | Unbound today. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:106] `Shift+Enter` depends on the terminal, so `Ctrl+J` is the one new-line key, under UI-19. [SOURCE: research/research.md:179] |
| `PgUp`, `PgDn` while typing a message | As today: `Esc` then `PgUp` reaches the same scroll. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:107] |
| A key that cancels a send | As today: the run is a bot run with its own lease and record. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:108] |
| `Ctrl+R`, a double `Esc`, `Ctrl+D` as delete | The research ruled each one out: a history search, a draft clear on `Esc` and a delete on the exit key. [SOURCE: research/research.md:190] [SOURCE: research/research.md:191] [SOURCE: research/research.md:194] |
| `q`, `Delete`, `Ctrl+Tab`, the mouse | Unbound today for the reasons today's map gives. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:117-121] |

---

## 7. THE APPROVAL RECORD

The key map is the operator's to approve, and the approval names the key set it covers, so a key added later is a new approval. The list at the top of this file and section 4 are the summary to approve against.

| Field | Value |
|-------|-------|
| **Approved by** | The operator, on 2026-11-30, through AskUserQuestion: "Confirm as is (Recommended)". This confirms the AUTO-DECISION the top orchestrator took overnight under the standing order of 2026-11-29 |
| **Approved on** | 2026-11-30 |
| **Key set approved** | The 84 rows of section 3 across the eight contexts of section 2, with the rule changes listed at the top of this file. Three rows and the delta keys whose meaning changes rest on the operator's approval of 009's delta on 2026-11-29 (Q040) |
| **Approved** | Met |
