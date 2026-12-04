# bots-ui: UI/UX as built today

Read-only inventory of the `bots-ui` terminal app. Crate root is `.skilled/crates/bots-tui`, so `src/app.rs:70` means `.skilled/crates/bots-tui/src/app.rs` line 70. Every line number below was read in this session from the working tree. Where a thing the brief asked for was not found, the row says UNKNOWN rather than a guess.

Sources read for this file:

| Source | Extent |
|---|---|
| `src/keys.rs` | 2992 lines, key table at 19 to 1461, tests from 2082 |
| `src/state.rs` | 8601 lines, production part 1 to 5674, tests from 5679 |
| `src/app.rs`, `src/lib.rs`, `src/event.rs`, `src/terminal.rs` | 1503, 568, 557, 622 lines |
| `src/selection.rs`, `src/clipboard.rs`, `src/notify_osc.rs` | 244, 262, 366 lines |
| `src/components/` | 32 parts, one per file |
| `src/screens/`, `src/layout/`, `src/style/`, `src/text/` | 5, 5, 5, 5 modules |
| `README.md` | 15 sections |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` | 287 lines |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | section 6, lines 1055 to 1405 |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | 764 lines |
| `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` | operator decisions Q116 to Q129 |
| `020-terminal-ux-build/006-*`, `007-*`, `011-*` | each `spec.md` |

One correction against the brief: the decision record holds Q116 to Q129. There is no Q130 row in `decision-record.md` (UNKNOWN whether one was intended).

---

## 1. SCREENS AND TABS

The frame is drawn by `screens::draw`, which splits the terminal into five bands, then paints the panes, then the overlay, the panels, the theme list and the Chat fields over them.

| Screen or part | What it draws | Bound by | Source |
|---|---|---|---|
| Frame shell, five bands | Top bar, rule row, body, status row, two footer rows. Body is the terminal's rows less `CHROME_ROWS` (5) | Every tab | `src/screens/mod.rs:50`, `src/layout/frame.rs:72`, `src/style/metrics.rs:19` |
| Top bar | ` bots` brand, four tabs, bot count and a warning flag at the right edge; four forms, richest that fits | Every tab | `src/components/header.rs:213`, `src/components/tab_bar.rs:22`, `src/components/tab_bar.rs:53` |
| Tab bar, four tabs | `1 Activity`, `2 Inbox`, `3 Routines`, `4 Chat`; active label bold, Inbox carries `(N)` while items wait | `Alt+1..4`, `[`, `]`, mouse click | `src/components/tab_bar.rs:22`, `src/components/tab_bar.rs:178` |
| Activity tab | Rows grouped one heading per group, with state marker, bot id, state word, time column | `Alt+1` | `src/screens/activity.rs:140` |
| Inbox tab | One row per open item: bot, state, age, question | `Alt+2` | `src/screens/inbox.rs:220` |
| Routines tab | Four display lines per routine | `Alt+3` | `src/screens/routines.rs:44`, `src/style/metrics.rs:75` |
| Chat tab | Caption, transcript or welcome block, folded ask, notice row, composer | `Alt+4` | `src/screens/chat.rs:394` |
| Bots sidebar | Bot count, then a tile, a name and newest line per bot, `▌` on the bot the pane draws | No key acts on it. From 132 columns | `src/screens/mod.rs:190`, `src/components/sidebar.rs:298`, `src/layout/frame.rs:104` |
| Detail column | Selected row's facts beside the list, `DETAIL_WIDTH` 47 columns | Drawn from 100 columns, or beside the sidebar | `src/state.rs:1133`, `src/components/detail_block.rs:6` |
| Docked detail (phone form) | Four lines of the selected row under a rule at the pane's bottom | Drawn from 28 body rows while the pane is under 100 columns | `src/style/metrics.rs:49`, `src/style/metrics.rs:53`, `src/README.md` section 15 |
| Detail over the body | Selected row's detail over the whole body, own context `detail` | `d` in a list with no detail column; `d` or `Esc` closes | `src/keys.rs:677`, `src/keys.rs:686`, `src/state.rs:2638` |
| Chat fields panel | Conversation, newest reply and what it holds, docked under the transcript at every width | `d` on the Chat tab with no text typed; `d` or `Esc` closes | `src/state.rs:2643`, `src/screens/mod.rs:146` |
| Answer overlay (prompt) | Question, numbered choices, typed line, status row; docks under one rule at the bottom of the main pane | `Enter` on an Inbox row | `src/components/overlay_panel.rs:5`, `src/layout/overlay.rs:178`, `src/layout/overlay.rs:616` |
| Command menu | Bold rule, `Commands` title, position at the border, filter line, entries, confirm line | `/` or `Ctrl+P`; `Esc`, `Ctrl+C` close | `src/components/palette_panel.rs:5`, `src/state.rs:2145`, `src/components/palette_confirm.rs:5` |
| Help panel | `Keys · <tab> tab`, section headings, key rows, paged | `?`; `?`, `Esc`, `Ctrl+C` close | `src/components/help_panel.rs:28`, `src/state.rs:2338`, `src/state.rs:2410` |
| Theme list | `Theme` title then `system`, `dark`, `light`, `mono`, cursor marked `❯` | `Alt+T`; `Enter` keeps, `Esc` restores | `src/components/theme_list.rs:28`, `src/state.rs:252` |
| Bot picker | Bot rows and the named conversations under the chosen bot, plus a note | `b`; `Enter` chooses, `Esc` closes | `src/state.rs:350`, `src/components/picker_row.rs:5`, `src/state.rs:337` |
| Welcome block, five forms | Centred block, no fill and no border: `NoBots`, `NoBotChosen`, `Loading`, `Refused`, `Ready`; folds to `? help` | Draws while the transcript holds no turn | `src/components/welcome.rs:31`, `src/components/welcome.rs:75` |
| First run check page | `Your AI teammate`, the checks, the setup command, the tab preview | Activity, Inbox, Routines once a status read landed and no bot exists | `src/components/first_run.rs:119`, `src/components/first_run.rs:30`, `src/state.rs:5673` |
| Loading page | `Loading <verb>…` then `bots <verb> --json` on the list's first row | A pane before its first read lands | `src/components/loading.rs:29` |
| Error page | `No rows yet. The last read failed.` then the failure's first line | A pane whose first read failed | `src/components/error_body.rs:28`, `src/components/empty_state.rs:50` |
| Status row | One thing per frame: exit hint, then first failure line, then the flag the bar could not hold, then a finished run, else the working count or read age; needs-you notice at its right | Every tab | `src/components/status_line.rs:103`, `src/components/banner.rs:51` |
| Footer, two lines | Whole key labels separated by ` · `, kept by priority | Every tab but the too-small frame | `src/components/footer_keys.rs:104` |
| Too-small frame | One line, `Too small · Ctrl+D exit`, and nothing else | Terminal under 24 columns or 8 rows | `src/screens/mod.rs:73`, `src/layout/frame.rs:25`, `src/state.rs:1117` |
| Phone grid | UNKNOWN as a screen. No module draws a grid or a key rail; the phone is handled by the size breakpoints and the dock in section 6 | Not found | `rg` over `src/` for `grid` returned no row |

Screen dispatch is one match, so a tab draws one pane: `src/screens/body.rs:30`.

---

## 2. STATES

Five pane states are derived, never stored: `Loading`, `Error`, `Stale`, `Empty`, `Rows` (`src/state.rs:111`, `src/state.rs:1036`).

| State | Where it draws | What it says | Source |
|---|---|---|---|
| Loading | Any pane before its first read | `Loading activity…` plus `bots activity --json` on the list's first row | `src/components/loading.rs:29` |
| Loading, Chat | Chat pane, welcome block | `<bot> · N bots ready`, then `Loading the conversation.`, plus the send line | `src/components/welcome.rs:31`, `src/components/welcome.rs:219` |
| Empty, Activity | Activity pane | `No items yet` and one sentence | `src/components/empty_state.rs:31` |
| Empty, Inbox | Inbox pane | `Nothing needs you` | `src/components/empty_state.rs:37` |
| Empty, Routines | Routines pane | `No routine yet` | `src/components/empty_state.rs:43` |
| Empty, Chat | Chat pane | `  No messages yet.`; `  No bots installed.`; `  No bot chosen. Press b to choose one.` | `src/components/empty_state.rs:65`, `:59`, `:62` |
| Empty, no bot at all | Activity, Inbox, Routines | The first run check page, title `Your AI teammate` | `src/components/first_run.rs:31`, `src/state.rs:5673` |
| Failed first read | Any pane | `No rows yet. The last read failed.` then the failure's first line | `src/components/error_body.rs:28` |
| Failed later read (stale) | Any pane that holds rows | Rows stay; pane title reads `<Pane> · stale <age>` | `src/state.rs:111`, `src/components/pane_title.rs:5`, `src/README.md` section 15 |
| Chat read failure | Notice row above the composer's top rule | The failure's mark and text, plus `r retry`, or `Esc r retry` while typing | `src/state.rs:4974`, `src/state.rs:4989` |
| Chat read failure on a short body | Status row instead of a notice row | Same text, whole screen | `src/state.rs:4974`, `src/components/status_line.rs:103` |
| Sending (a send is out) | Working line where the reply will land | spinner, `<bot> is working… <elapsed>`; composer draws no hint while a send is out | `src/components/working_line.rs:29`, `src/components/composer.rs:30` |
| Sending, spinner | Working line mark | Steps `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` every 250 ms | `src/event.rs:33`, `src/README.md` section 9 |
| Held composer | Composer, in place of the draft | The refusal, `bot-unknown` or `identity-unknown`; `Enter` is unbound while held | `src/state.rs:4843`, `src/state.rs:4850`, `src/state.rs:4892`, `src/keys.rs:1099` |
| Held composer, next step | A line under the notice once the transcript holds turns | The refusal's second sentence, for example `Press b to choose another bot, or run /bots:create.` | `src/state.rs:4870`, `src/state.rs:4953` |
| Failed reply (send appended nothing) | Notice row: the text returns to the draft and the first stderr line shows | `ChatSend` status line, notice row offers `Enter send again` (`Enter type` at rest) | `src/state.rs:790`, `src/state.rs:799`, `src/state.rs:4624`, `src/state.rs:4989` |
| Notice-only send line | Notice row, no key offered | `Removed N … before sending.` | `src/state.rs:4576`, `src/state.rs:4974` |
| Answer refused | Answer overlay stays open, status line shows the first stderr line, answer keys live again | `Phase::Refused(line)` | `src/state.rs:195`, `src/layout/overlay.rs:516` |
| Answer gone | Answer overlay, every answer key disabled | `This item is no longer open. Esc closes.` | `src/layout/overlay.rs:517` |
| Answer sending | Answer overlay dims, only close keys live | `sending…  keys locked` | `src/layout/overlay.rs:515` |
| Answer typing | Answer overlay | `typing · single-key shortcuts paused` | `src/layout/overlay.rs:514` |
| Answer not yet read | Answer overlay | `read the ask first` while the ask is not shown | `src/layout/overlay.rs:509` |
| Parked run | Not a run state; a last run whose exit class is `operator` and reason `awaiting-decision`, so it never reads as failed | The bot's facts name the open item instead | `src/components/sidebar.rs:115`, `src/components/sidebar.rs:123`, `src/components/routine_row.rs:68`, `src/model.rs:360` |
| Redacted reply | Chat fields panel, one line | `redacted <name>` read from `[redacted: ...]` in the reply | `src/components/detail_block.rs:763`, `src/components/detail_block.rs:881` |
| Needs-you notice | Status row's right side, absent on Inbox, behind a panel and beside the sidebar | `● 2 need you · Alt+2 → inbox`, shortened a whole part at a time | `src/components/banner.rs:51`, `src/README.md` section 15 |
| Just-finished run | Status row, five seconds | `✓ hello done`, `✗ hello failed`, `+1` for the rest; a failure holds the line | `src/state.rs:39`, `src/components/status_line.rs:56`, `src/README.md` section 15 |
| Exit hint | Status row, first press of an exit key, two seconds | `Second Ctrl+C quits`; with an unsent draft, `Second Ctrl+C quits and drops the unsent draft to <bot>` or the short `Ctrl+C again drops draft` | `src/state.rs:44`, `src/state.rs:2010` |
| Toast (copy or open failed) | Status row | `Copied N characters with pbcopy`, `Copy failed: …`, `Open failed: …` | `src/clipboard.rs:159`, `src/app.rs:129` |

---

## 3. KEYS BY CONTEXT

The table is `Row` records in `src/keys.rs`, 154 rows across ten contexts (`src/keys.rs:1551`, `src/keys.rs:1676`). A key resolves against a context stack, and a context is exclusive (`src/state.rs:2029`, `src/state.rs:2034`). "Line" is the footer line the label lands on: `1`, `2`, or `help` for the help panel only (`src/keys.rs:1665`). The `keys.rs` column is the line the `Row` starts on.

Key mapping from the terminal: `ESC` then a character is `Alt+char`, `Ctrl` is folded to lowercase, `Ctrl+Shift+C` is `CopySelection`, `Shift+Enter` and `Alt+Enter` are their own keys (`src/event.rs:224`), and a key release is dropped (`src/event.rs:226`).

### 3.1 Main, 25 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Alt+1` | none | `SelectTab(Activity)` | `Alt+1..4 tabs` | 1 | 87 |
| `Alt+2` | none | `SelectTab(Inbox)` | `Alt+1..4 tabs` | 1 | 96 |
| `Alt+3` | none | `SelectTab(Routines)` | `Alt+1..4 tabs` | 1 | 105 |
| `Alt+4` | none | `SelectTab(Chat)` | `Alt+1..4 tabs` | 1 | 114 |
| `[` | none | `PrevTab` | `[ ] cycle` | 1 | 123 |
| `]` | none | `NextTab` | `[ ] cycle` | 1 | 132 |
| `Esc` | a drill is pending | `DrillBack` | `Esc back` | 1 | 141 |
| `/` | none | `OpenPalette` | `/ commands` | 2 | 150 |
| `Ctrl+P` | none | `OpenPalette` | `Ctrl+P commands` | help | 159 |
| `?` | none | `OpenHelp` | `? help` | 2 | 168 |
| `r` | none | `Refresh` | `r refresh` | help | 177 |
| `Ctrl+C` | none | `Exit(CtrlC)` | `Ctrl+C exit` | 2 | 186 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 195 |
| `Alt+T` | none | `OpenThemes` | `Alt+T theme` | help | 204 |
| `Alt+H` | on the Chat tab | `ToggleHighlight` | `Alt+H highlight` | help | 213 |
| `d` | on the Chat tab | `OpenDetail` (Chat fields) | `d detail` | help | 222 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 231 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 240 |
| `Up` | on the Chat tab | `MoveUp` (transcript) | `↑↓ scroll` | 1 | 1054 |
| `Down` | on the Chat tab | `MoveDown` (transcript) | `↑↓ scroll` | 1 | 1063 |
| `PgUp` | on the Chat tab | `PageUp` | `PgUp/PgDn page` | 1 | 1072 |
| `PgDn` | on the Chat tab | `PageDown` | `PgUp/PgDn page` | 1 | 1081 |
| `End` | on the Chat tab | `JumpToBottom` | `End bottom` | help | 1090 |
| `Enter` | on the Chat tab, composer not held | `EnterText` | `Enter type` | 1 | 1099 |
| `b` | on the Chat tab | `ChatPick` | `b bot` | 2 | 1108 |

### 3.2 Inbox, 15 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Alt+1` | none | `SelectTab(Activity)` | `Alt+1..4 tabs` | 1 | 249 |
| `Alt+2` | none | `SelectTab(Inbox)` | `Alt+1..4 tabs` | 1 | 258 |
| `Alt+3` | none | `SelectTab(Routines)` | `Alt+1..4 tabs` | 1 | 267 |
| `Alt+4` | none | `SelectTab(Chat)` | `Alt+1..4 tabs` | 1 | 276 |
| `[` | none | `PrevTab` | `[ ] cycle` | 1 | 285 |
| `]` | none | `NextTab` | `[ ] cycle` | 1 | 294 |
| `Esc` | a drill is pending | `DrillBack` | `Esc back` | 1 | 303 |
| `/` | none | `OpenPalette` | `/ commands` | 2 | 312 |
| `Ctrl+P` | none | `OpenPalette` | `Ctrl+P commands` | help | 321 |
| `?` | none | `OpenHelp` | `? help` | 2 | 330 |
| `r` | none | `Refresh` | `r refresh` | help | 339 |
| `Ctrl+C` | none | `Exit(CtrlC)` | `Ctrl+C exit` | 2 | 348 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 357 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 366 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 375 |

### 3.3 List, 9 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Up` | none | `MoveUp` | `↑↓ jk select` | 1 | 605 |
| `Down` | none | `MoveDown` | `↑↓ jk select` | 1 | 614 |
| `k` | none | `MoveUp` | `↑↓ jk select` | 1 | 623 |
| `j` | none | `MoveDown` | `↑↓ jk select` | 1 | 632 |
| `PgUp` | none | `PageUp` | `PgUp/PgDn page` | 1 | 641 |
| `PgDn` | none | `PageDown` | `PgUp/PgDn page` | 1 | 650 |
| `Enter` | on the Inbox tab | `OpenItem` | `Enter open` | 1 | 659 |
| `Enter` | any other list tab | `Drill` | `Enter open` | help | 668 |
| `d` | no detail column beside the list | `OpenDetail` | `d detail` | help | 677 |

### 3.4 Detail, 5 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `d` | none | `CloseDetail` | `d/Esc close` | 1 | 686 |
| `Esc` | none | `CloseDetail` | `d/Esc close` | 1 | 695 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 704 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 713 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 722 |

### 3.5 Overlay (answer prompt), 31 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Up` | not typing, not gone, no send out, no confirm line | `MoveUp` | `↑↓ move` | 1 | 735 |
| `Down` | same four | `MoveDown` | `↑↓ move` | 1 | 749 |
| `1` to `9` | same four | `Pick(n)` | `1-9 pick` | 1 | 763 |
| `t` | same four | `EnterText` | `t type` | 1 | 777 |
| `n` | same four | `Deny` | `n deny` | 1 | 791 |
| `y` | the item offers no options, plus the same four | `ApproveOnce` | `y approve once` | 1 | 805 |
| `Enter` | a grant confirm line is drawn | `GrantConfirm` | `Enter confirm` | 1 | 820 |
| `Esc` | a grant confirm line is drawn | `GrantBack` | `Esc back` | 1 | 829 |
| any printable | typing | `TypeChar(c)` | `type answer` | 1 | 838 |
| `Enter` | typing | `SendText` | `Enter send` | 1 | 847 |
| `Backspace` | typing | `DeleteChar` | `Bksp delete` | 1 | 856 |
| `Esc` | no confirm line | `Close` | `Esc close` | 1 | 865 |
| `Left` | typing | `CaretLeft` | `←→ Home End move` | 2 | 874 |
| `Right` | typing | `CaretRight` | `←→ Home End move` | 2 | 883 |
| `Home` | typing | `CaretHome` | `←→ Home End move` | 2 | 892 |
| `End` | typing | `CaretEnd` | `←→ Home End move` | 2 | 901 |
| `Ctrl+A` | typing | `CaretHome` | `Ctrl+A/E line ends` | help | 910 |
| `Ctrl+E` | typing | `CaretEnd` | `Ctrl+A/E line ends` | help | 919 |
| `Ctrl+W` | typing | `DeleteWordBefore` | `Ctrl+W delete word` | help | 928 |
| `Ctrl+K` | typing | `DeleteToEnd` | `Ctrl+K delete to end` | help | 937 |
| `Ctrl+Y` | typing | `PutBack` | `Ctrl+Y put back` | help | 946 |
| `Alt+B` | typing | `WordLeft` | `Alt+B/F word` | help | 955 |
| `Alt+F` | typing | `WordRight` | `Alt+B/F word` | help | 964 |
| `Alt+D` | typing | `DeleteWordAfter` | `Alt+D delete next word` | help | 973 |
| `Enter` | not typing, not gone, no send out, no confirm line | `PickRow` | `Enter pick` | 2 | 982 |
| `PgUp` | none | `PageUp` | `PgUp/PgDn page` | 2 | 996 |
| `PgDn` | none | `PageDown` | `PgUp/PgDn page` | 2 | 1005 |
| `Ctrl+C` | none | `Close` | `Ctrl+C close` | 2 | 1014 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 1023 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 1032 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 1041 |

### 3.6 Command menu, 13 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Up` | no confirm line | `PaletteUp` | `↑↓ select` | 1 | 384 |
| `Down` | no confirm line | `PaletteDown` | `↑↓ select` | 1 | 393 |
| any printable | no confirm line | `PaletteType(c)` | `type to filter` | 1 | 402 |
| `Backspace` | no confirm line | `PaletteDelete` | `Bksp delete` | 1 | 411 |
| `Enter` | no confirm line | `PaletteRun` | `Enter select` | 1 | 420 |
| `Esc` | no confirm line | `Close` | `Esc close` | 1 | 429 |
| `Enter` | a confirm line is drawn | `PaletteConfirm` | `Enter confirm` | 1 | 438 |
| `Esc` | a confirm line is drawn | `PaletteBack` | `Esc back` | 1 | 447 |
| `y` | a confirm line is drawn | `PaletteConfirm` | `y run` | help | 456 |
| `Ctrl+C` | none | `Close` | `Ctrl+C close` | 2 | 465 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 474 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 483 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 492 |

### 3.7 Help, 10 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Up` | none | `HelpUp` | `↑↓ scroll` | 1 | 501 |
| `Down` | none | `HelpDown` | `↑↓ scroll` | 1 | 510 |
| `PgUp` | none | `HelpPageUp` | `PgUp/PgDn page` | 1 | 519 |
| `PgDn` | none | `HelpPageDown` | `PgUp/PgDn page` | 1 | 528 |
| `?` | none | `Close` | `Esc/? close` | 1 | 537 |
| `Esc` | none | `Close` | `Esc/? close` | 1 | 546 |
| `Ctrl+C` | none | `Close` | `Ctrl+C close` | 2 | 555 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 564 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 573 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 582 |

### 3.8 Theme list, 7 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Up` | none | `ThemeUp` | `↑↓ preview` | 1 | 20 |
| `Down` | none | `ThemeDown` | `↑↓ preview` | 1 | 29 |
| `Enter` | none | `ThemeKeep` | `Enter keep` | 1 | 38 |
| `Esc` | none | `ThemeRestore` | `Esc restore` | 1 | 47 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 56 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 65 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 74 |

### 3.9 Chat, 38 rows

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Enter` | typing, the character before the caret is a backslash | `BackslashNewLine` | `\ Enter new line` | help | 1117 |
| `Enter` | typing, no send out | `SendText` | `Enter send` | 1 | 1126 |
| `Ctrl+J` | typing | `TypeChar('\n')` | `Ctrl+J new line` | 1 | 1135 |
| `Esc` | typing | `Close` | `Esc leave` | 1 | 1144 |
| `Alt+1` | typing | `SelectTab(Activity)` | `Alt+1..4 tabs` | help | 1153 |
| `Alt+2` | typing | `SelectTab(Inbox)` | `Alt+1..4 tabs` | help | 1162 |
| `Alt+3` | typing | `SelectTab(Routines)` | `Alt+1..4 tabs` | help | 1171 |
| `Alt+4` | typing | `SelectTab(Chat)` | `Alt+1..4 tabs` | help | 1180 |
| `?` | typing, the draft holds no text | `OpenHelp` | `? every key` | 1 | 1189 |
| any printable | typing | `TypeChar(c)` | `type message` | help | 1199 |
| `Up` | typing | `ChatHistoryUp` | `↑↓ history` | help | 1208 |
| `Down` | typing | `ChatHistoryDown` | `↑↓ history` | help | 1217 |
| `Backspace` | typing | `DeleteChar` | `Bksp delete` | help | 1226 |
| `Ctrl+U` | typing | `ChatClear` | `Ctrl+U clear` | help | 1235 |
| `Ctrl+S` | typing | `ChatStash` | `Ctrl+S stash` | help | 1244 |
| `Shift+Enter` | typing | `TypeChar('\n')` | `Shift+Enter new line` | help | 1253 |
| `Alt+Enter` | typing | `TypeChar('\n')` | `Alt+Enter new line` | help | 1262 |
| `Left` | typing | `CaretLeft` | `←→ Home End move` | help | 1271 |
| `Right` | typing | `CaretRight` | `←→ Home End move` | help | 1280 |
| `Home` | typing | `CaretHome` | `←→ Home End move` | help | 1289 |
| `End` | typing | `CaretEnd` | `←→ Home End move` | help | 1298 |
| `Ctrl+A` | typing | `CaretHome` | `Ctrl+A/E line ends` | help | 1307 |
| `Ctrl+E` | typing | `CaretEnd` | `Ctrl+A/E line ends` | help | 1316 |
| `Ctrl+W` | typing | `DeleteWordBefore` | `Ctrl+W delete word` | help | 1325 |
| `Ctrl+K` | typing | `DeleteToEnd` | `Ctrl+K delete to end` | help | 1334 |
| `Ctrl+Y` | typing | `PutBack` | `Ctrl+Y put back` | help | 1343 |
| `Alt+B` | typing | `WordLeft` | `Alt+B/F word` | help | 1352 |
| `Alt+F` | typing | `WordRight` | `Alt+B/F word` | help | 1361 |
| `Alt+D` | typing | `DeleteWordAfter` | `Alt+D delete next word` | help | 1370 |
| `Ctrl+C` | typing | `Close` | `Ctrl+C leave` | help | 1379 |
| `Up` | the bot picker is open | `MoveUp` | `↑↓ select` | 1 | 1388 |
| `Down` | the bot picker is open | `MoveDown` | `↑↓ select` | 1 | 1397 |
| `Enter` | the bot picker is open | `ChatChoose` | `Enter choose` | 1 | 1406 |
| `Esc` | the bot picker is open | `Close` | `Esc close` | 1 | 1415 |
| `Ctrl+C` | the bot picker is open | `Close` | `Ctrl+C close` | 2 | 1424 |
| `Ctrl+L` | none | `Redraw` | `Ctrl+L redraw` | help | 1433 |
| `Ctrl+Z` | none | `Suspend` | `Ctrl+Z suspend` | help | 1442 |
| `Ctrl+D` | none | `Exit(CtrlD)` | `Ctrl+D exit` | 2 | 1451 |

### 3.10 Too small, 1 row

| Key | Conditions | Action | Label | Line | `keys.rs` |
|---|---|---|---|---|---|
| `Ctrl+D` | none | `Quit` | `Ctrl+D exit` | 2 | 591 |

### 3.11 Keys that are not bound

`Tab`, `Shift+Tab`, `Delete`, `q`, `Ctrl+Tab`, `Home` in `main` and `list`, `Ctrl+R`, `Ctrl+F`, `Ctrl+O`, `Ctrl+G`, `Ctrl+Enter` and `@` as a list opener have no row (`src/keys.rs:19` to `src/keys.rs:1461`; the same list is stated at `terminal-screen.md:79`). A printable key on a list is not text, so `j` and `k` move the selection there (`src/keys.rs:623`).

---

## 4. MOUSE, SELECTION, COPY, LINKS

Capture is on by default and off under `--no-mouse`, `TERM=dumb`, a stdout that is not a terminal, or a stdin that is not a terminal (`src/lib.rs:128`, `src/lib.rs:136`, `src/lib.rs:247`). `--mouse` is still accepted and changes nothing (`src/lib.rs:246`). Capture is a terminal mode, turned off on exit and on `Ctrl+Z` and on again after the stop (`src/terminal.rs:39`, `src/terminal.rs:294`, `src/terminal.rs:267`).

Event mapping is one match: wheel up and down, left click, `Ctrl` or `Super` plus left click opens a link, left drag, left release (`src/event.rs:268`).

### 4.1 Click targets

A click runs only while the screen holds the mouse (the default; `--no-mouse` turns it off), and only where the tab keys bind, so an open panel, prompt or detail keeps the keys (`src/state.rs:1750`).

| Target | What a click does | Source |
|---|---|---|
| A footer key hint | Runs that key in whatever context the footer draws, so a click on `Esc close` closes the panel | `src/state.rs:1757`, `src/components/footer_keys.rs:136` |
| A theme list row | Walks the cursor to it, previewing each theme passed, then `Enter` keeps it | `src/state.rs:1876` |
| A command menu entry | Selects it and runs it as `Enter` does; a verb opens its confirm line, and a click never answers past one | `src/state.rs:1884` |
| An answer overlay choice row | Puts the cursor on it and picks it, as the arrows and `Enter` would, unless a confirm line is drawn | `src/state.rs:1768`, `src/layout/overlay.rs:584` |
| A bot picker row | Picks that bot or conversation as `Enter` does | `src/state.rs:1912` |
| A welcome key line | `Focus` focuses the composer, `Tab` picks a tab, `?` opens help, `Esc /` opens the menu | `src/state.rs:1925`, `src/components/welcome.rs:158` |
| A composer cell | At rest focuses the composer; while typing puts the caret on the clicked character | `src/state.rs:1938`, `src/screens/chat.rs:353` |
| A chat notice key | `Enter send again` sends, `r retry` reads the conversation again | `src/state.rs:1944`, `src/state.rs:4989` |
| A transcript marker | `↑ N earlier` scrolls to the top of the window, `Jump to bottom` to the newest | `src/state.rs:1954`, `src/components/scroll_marker.rs:26` |
| A tab's digit or label | Selects that tab, as its `Alt` key does | `src/state.rs:1795`, `src/components/tab_bar.rs:22` |
| A list row on Activity, Inbox or Routines | Selects that row and keeps the window the list draws; the caption, a group heading, a blank row, the rows under the last one and the detail column select nothing | `src/state.rs:1959`, `src/README.md` section 7 |
| A row while a detail, prompt, menu, help panel, theme list or fields panel is open | No row click, because the context stack's first entry is not `Main` or `Inbox` | `src/state.rs:1788` |

### 4.2 Wheel

A wheel step is one action per report, and it does nothing without capture, on the too-small frame, with a detail open, or with the theme list open, which is exclusive (`src/state.rs:1702`).

| Where the pointer is | What one step does | Source |
|---|---|---|
| Help panel | Scrolls one row | `src/state.rs:1709` |
| Command menu, no confirm line | Walks the selection one entry | `src/state.rs:1712` |
| Command menu, confirm line drawn | Nothing, so a step never moves past the verb it names | `src/state.rs:1714` |
| Answer overlay | Moves the cursor one row | `src/state.rs:1724` |
| Chat bot picker | Walks the picker as the arrows do | `src/state.rs:1730` |
| Chat transcript | Scrolls one line, also while a draft is typed | `src/state.rs:1731` |
| Activity, Inbox, Routines list | Moves the selection one row | `src/state.rs:1741` |
| Theme list | Nothing | `src/state.rs:1705` |
| Detail open | Nothing | `src/state.rs:1705` |
| No capture | Nothing, even if another program left the terminal in mouse mode | `src/state.rs:1704`, `src/README.md` section 7 |

### 4.3 Selection

A selection is a run of cells in reading order, held inside the body rectangle, and its text is read from the cells the screen draws (`src/selection.rs:5`, `src/selection.rs:30`).

| Path | What selects | Source |
|---|---|---|
| Press then drag | Every cell from the press to the pointer, clamped to the body; a drag that ends on its anchor leaves no selection | `src/state.rs:1834`, `src/state.rs:1800` |
| Double click | The word, file path or link under the pointer | `src/state.rs:1851`, `src/selection.rs:141` |
| Triple click | The whole row (line) under the pointer | `src/state.rs:1851`, `src/selection.rs:169` |
| Release | Copies the selection, if it holds more than blanks | `src/state.rs:1191`, `src/state.rs:1821` |
| `Ctrl+Shift+C` | Copies the current selection again; with nothing selected it does nothing and never falls through to `Ctrl+C` | `src/state.rs:1150`, `src/event.rs:239` |
| Any arrow, `Enter` or a typed character | Clears the selection | `src/state.rs:1161` |
| A wheel step or a click | Clears the selection | `src/state.rs:1177`, `src/state.rs:1182` |
| A tab change or a resize | Clears the selection | `src/state.rs:1169`, `src/state.rs:1233` |
| The marked cells | The selection role is painted over whatever the cells draw | `src/screens/mod.rs:75`, `src/components/selection_mark.rs:5` |

### 4.4 Copy paths

| Path | When it is used | Source |
|---|---|---|
| `pbcopy` | macOS | `src/clipboard.rs:73` |
| `wl-copy`, then `xclip`, then `xsel` | Linux, the first that works takes the copy | `src/clipboard.rs:81` |
| `tmux load-buffer -` | Inside tmux, taken as well as the local tool | `src/clipboard.rs:89` |
| OSC 52 | Over SSH (`SSH_CONNECTION` set), because a local tool would copy on the remote host | `src/clipboard.rs:69`, `src/clipboard.rs:132` |
| Result line | `Copied N characters with <paths>` or `Copy failed: <reasons>` on the status row | `src/clipboard.rs:159` |
| Native selection past the capture | `Fn`-drag in macOS Terminal, `Option`-drag in iTerm2, `Shift`-drag elsewhere, named from `TERM_PROGRAM` | `src/lib.rs:176`, `src/keys.rs:1533`, `src/keys.rs:1521` |

### 4.5 Link open

| Step | What happens | Source |
|---|---|---|
| Trigger | `Cmd`-click on macOS, `Ctrl`-click elsewhere; the terminal reports `Super` where it reports it, so either modifier is taken on every platform | `src/event.rs:285` |
| Which text | Only a word starting `http://` or `https://`; any other clicked word opens nothing | `src/selection.rs:186` |
| Where | Body cells only, so a link in a panel above the body is not a target | `src/state.rs:1808`, `src/layout/frame.rs:132` |
| The open | The opener program is spawned on its own thread; a failure draws `Open failed: <reason>` on the status row | `src/app.rs:129` |
| A plain click on a link | Selects nothing; the word selection needs a double click | `USER-GUIDE.md:1376` |

---

## 5. START-UP FLOW

| Step | What happens | Source |
|---|---|---|
| The opening state | `start_state` sets `active_tab: Tab::Chat` and `start_on_chat: true` | `src/state.rs:2936` |
| The first frame | Nothing is drawn until the first resize arrives, so the frame before the loop knows its size stays empty | `src/screens/mod.rs:56` |
| The terminal title | Written before the first read lands, `bots`, then `! N waiting - bots` when items wait | `src/app.rs:586`, `src/app.rs:70` |
| The bot | After the first status read, the last bot chatted with in this repository while the checkout still defines it, else the only bot, else the first in the picker's order | `src/state.rs:2981`, `src/state.rs:2950` |
| The composer | Focused at start-up, so typing and `Enter` talk to that bot at once, unless the bot is held | `src/state.rs:2957`, `src/state.rs:2961` |
| More than one bot at start-up | A bot is still chosen, last chatted first, so the picker does not open on the first visit | `src/state.rs:2957` |
| More than one bot on a later visit | One bot is chosen silently, several open the picker with the first row marked | `src/state.rs:2965` |
| No bot at all | The welcome block says `No bots in this repository yet.` and `Create one with /bots:create.`; a list tab draws the first run check page | `src/components/welcome.rs:216`, `src/components/first_run.rs:31` |
| What the welcome block names | The bot, `N bots ready`, the bot's last run, then `type + Enter`, `Alt+1 2 3`, `?`, `Esc /` and, while the mouse is captured, `click` | `src/components/welcome.rs:158`, `src/components/welcome.rs:205` |
| Welcome block click targets | Each key line is a target: `Focus`, `Tab`, `Help`, `Menu`; the tab line is three targets, one per word | `src/components/welcome.rs:158`, `src/components/welcome.rs:195` |
| A short welcome space | Under three rows, or where a key line does not fit, the block folds to one line, `? help`, which opens help | `src/components/welcome.rs:75` |
| Typing always types | In Chat typing, any printable character is text, so a message may start with `1` to `4`; tabs switch with `Alt+1` to `Alt+4`, a click, or `Esc` then the digit | `src/keys.rs:1199`, `src/keys.rs:1153`, `decision-record.md:164` |
| `?` while typing | Opens help only while the draft holds no text, because `?` is a letter of a draft | `src/keys.rs:1189` |
| Leaving typing | `Esc` or `Ctrl+C` leaves typing and keeps the draft | `src/keys.rs:1144`, `src/keys.rs:1379` |
| The poll | Every 5 seconds while something changes and every 10 once a poll found nothing new; a key pulls the next poll to at most 5 seconds away | `src/state.rs:1366`, `src/state.rs:1297` |
| The first read | `status --json` names the checkout's identity and its bots, and every other read is filtered to those bots | `src/state.rs:2807`, `USER-GUIDE.md:1134` |

---

## 6. DISPLAY MODES AND SIZES

### 6.1 Themes and colour

| Mode | What it does | Source |
|---|---|---|
| `--theme system` (default) | The sheet as written | `src/style/look.rs:447`, `src/lib.rs:248` |
| `--theme dark` | The sheet with its quiet inks lifted for a dark background | `src/style/sheet.rs:140`, `src/style/look.rs:452` |
| `--theme light` | Quiet inks darkened, the operator's band given a light pair | `src/style/sheet.rs:152`, `src/style/look.rs:454` |
| `--theme mono` | No colour at all | `src/style/look.rs:456` |
| Any other value | Refused as a usage error | `src/lib.rs:251` |
| Theme list | Offers all four, or `Mono` alone while colour is off whatever the theme | `src/state.rs:252`, `src/style/look.rs:459` |
| Theme list keys | `Up` and `Down` preview on the whole screen, `Enter` keeps, `Esc` puts back the theme the list opened on (not the launch theme) | `src/keys.rs:20`, `src/state.rs:2516`, `decision-record.md:155` |
| Colour tier | `COLORTERM` `truecolor` or `24bit` takes 24-bit, a `TERM` holding `256color` takes the 256 table, every other terminal the 16 words | `src/lib.rs:198`, `src/style/look.rs:492` |
| One palette | Every colour, weight, border and glyph is taken from one sheet and resolved once per frame | `src/style/sheet.rs:7`, `src/README.md` section 3 |

### 6.2 Mono sources

| Source | Effect | Source |
|---|---|---|
| `--mono` | Mono palette, no colour, weights kept | `src/lib.rs:241` |
| `NO_COLOR` set to any non-empty value | Mono | `src/lib.rs:188` |
| `NO_COLOR` set to an empty value | Not mono by itself, and the environment can only add mono | `src/lib.rs:189` |
| `TERM=dumb` | Mono | `src/lib.rs:190` |
| stdout not a terminal (pipe or redirect) | Mono, so a piped screen writes no colour | `src/lib.rs:159`, `src/lib.rs:372` |
| A mono forced by any of these | Wins over `--theme`, so the named theme never puts a colour back | `src/style/mod.rs:123` |
| What mono keeps | Every glyph, every weight and every label, so the frame reads the same | `src/style/mod.rs:30`, `USER-GUIDE.md:1360` |

### 6.3 `--ascii`, `--bell`, `--no-mouse`

| Flag | What it does | Source |
|---|---|---|
| `--ascii` | Last pass over every cell replaces a non-ASCII symbol with its fallback and blanks the cells it spanned; a symbol with no fallback draws `?` | `src/screens/mod.rs:253`, `src/style/ascii.rs:16` |
| `--ascii` table | `·` `-`, `…` `.`, `→` `>`, `←` `<`, `↑` `^`, `↓` `v`, `❯` `>`, `›` `>`, `─` `-`, `│` `|`, `●` `!`, `◑` `*`, `◌` `o`, `⊘` `-`, `⎿` `\`, any other box-drawing run `+` | `src/style/ascii.rs:16` |
| `--bell`, off by default | On a read that finds more open inbox items than the read before, posts one OSC 9 desktop notification naming the count | `src/lib.rs:243`, `src/README.md` section 6 |
| `--bell`, which terminals | iTerm2 and WezTerm show any body, Ghostty 255 bytes; wrapped for tmux inside tmux and followed there by the plain bell; any other terminal gets the plain bell | `src/notify_osc.rs:65`, `src/notify_osc.rs:159`, `src/notify_osc.rs:164` |
| `--bell`, piped stdout | Only ever the plain bell | `src/README.md` section 6 |
| `--no-mouse` | Leaves the mouse to the terminal, so its own selection and copy-on-select keep working | `src/lib.rs:247`, `src/README.md` section 6 |
| `--mouse` | Accepted and changes nothing, because capture is already the default | `src/lib.rs:246` |

### 6.4 Sizes, with the exact numbers

| Constant | Value | What it decides | Source |
|---|---|---|---|
| `MIN_COLS` | 24 | Narrowest frame drawn | `src/style/metrics.rs:12` |
| `MIN_ROWS` | 8 | Shortest frame drawn | `src/style/metrics.rs:15` |
| `CHROME_ROWS` | 5 | Rows the bands take; body is rows less 5, so 24x8 keeps three body rows | `src/style/metrics.rs:19`, `src/screens/mod.rs:73` |
| `SIDEBAR_FROM` | 132 | Columns from which the bots sidebar draws, once a status read names a bot | `src/style/metrics.rs:23`, `src/state.rs:1144` |
| `SIDEBAR_WIDTH` | 29 | Body columns the sidebar takes (0 to 28) | `src/style/metrics.rs:27`, `src/layout/frame.rs:104` |
| divider | body column + 30 | The `│` between the sidebar and the pane | `src/layout/frame.rs:112`, `terminal-screen.md:473` |
| pane start | body column + 32 | The main pane's first column beside the sidebar | `src/layout/frame.rs:118`, `terminal-screen.md:473` |
| `SIDEBAR_LIST` | 48 | Columns a list keeps beside the sidebar | `src/style/metrics.rs:31` |
| `DETAIL_FROM` | 100 | Columns from which the detail column draws beside a list | `src/style/metrics.rs:35`, `src/state.rs:1140` |
| `WIDE` | 120 | Columns treated as wide | `src/style/metrics.rs:38`, `src/state.rs:1138` |
| `DETAIL_BAND` | 48 | Columns the detail column and its rule take | `src/style/metrics.rs:41` |
| `DETAIL_WIDTH` | 47 | Columns one detail line is cut to | `src/style/metrics.rs:44` |
| `DOCK_FROM_ROWS` | 28 | Body rows from which a narrow list docks four detail lines | `src/style/metrics.rs:49` |
| `DOCK_ROWS` | 6 | Rule row, four lines and the blank row a dock takes | `src/style/metrics.rs:53` |
| `DOCK_LINES` | 4 | Detail lines a dock holds | `src/style/metrics.rs:57` |
| `PANEL_MAX_COLS` | 100 | Widest a panel's inner measure goes, read by the help label fit | `src/style/metrics.rs:60`, `src/state.rs:2426` |
| `PANEL_MARGIN` | 2 | Columns a docked panel gives up, one at each side | `src/style/metrics.rs:63`, `src/layout/overlay.rs:42` |
| `PANEL_PADDING` | 1 | Padding inside a panel border | `src/style/metrics.rs:66` |
| `PROMPT_MAX_ROWS` | 17 | Rows a prompt covers at its tallest, as the design names it; the code caps by the main pane's height instead | `src/style/metrics.rs:69`, `src/layout/overlay.rs:163` |
| `PROMPT_LABEL` | 9 | Columns a prompt field's key takes | `src/style/metrics.rs:72` |
| `ROUTINE_LINES` | 4 | Display lines one routine takes | `src/style/metrics.rs:75` |
| `COMPOSER_FRAMED_ROWS` | 8 | Body rows from which the composer draws its two rules and the caption | `src/style/metrics.rs:78`, `src/state.rs:4843` |
| `CHAT_ASK_ROWS` | 28 | Body rows from which the Chat pane folds the bot's open ask above the composer, beside the sidebar | `src/style/metrics.rs:82`, `src/state.rs:4921` |
| `COMPOSER_MAX_ROWS` | 5 | Rows the composer grows to at most | `src/style/metrics.rs:85` |
| `HELP_CELL` | 24 | Columns one help label holds | `src/style/metrics.rs:88` |
| `HELP_DESCRIPTION_MIN` | 16 | Fewest columns a description keeps beside its cell | `src/style/metrics.rs:92` |
| `BARE_BELOW_ROWS` | 6 | Main pane rows under which a docked panel draws no rule row and no blank row | `src/layout/overlay.rs:38` |
| `TOP_COLS` / `TOP_ROWS` | 80 / 20 | Columns and body rows from which the Chat transcript starts at the top of its pane instead of above the composer | `src/screens/chat.rs:44`, `src/screens/chat.rs:47` |

Behaviour at the breakpoints:

| Frame | What draws | Source |
|---|---|---|
| Below 24 columns or 8 rows | One line, `Too small · Ctrl+D exit`, and `Ctrl+D` is the only key | `src/screens/mod.rs:73`, `src/keys.rs:591` |
| 24x8 | Five bands with a three-row body | `terminal-screen.md:747` |
| 24 to 99 columns, 28 body rows or more | List with four lines of the selected row docked under a rule | `terminal-screen.md:748`, `src/style/metrics.rs:49` |
| 24 to 99 columns, under 28 body rows | List alone | `terminal-screen.md:749` |
| 100 columns or wider | List plus the detail column, no rule between | `terminal-screen.md:750`, `src/style/metrics.rs:35` |
| 132 columns or wider with a bot installed | Sidebar, divider in column 30, pane from column 32 | `terminal-screen.md:751`, `src/state.rs:1144` |
| 46x36 portrait | Body of 31 rows with four detail lines docked, the bottom 16 rows holding detail, an open approval or the composer | `README.md:383` |
| 92x12 landscape | Body of seven rows, no dock, the composer one bare row | `README.md:384` |
| Top bar forms | Full, full without the right-hand text, compact, compact bare, in that order | `src/components/tab_bar.rs:53`, `terminal-screen.md:411` |
| Footer | Whole labels only, kept by priority: `Ctrl+D exit`, then `? help`, then the other close and quit keys, then the rest in line order | `src/components/footer_keys.rs:104`, `terminal-screen.md:266` |
| Chat footer at 80 columns | Line 1 `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type`, line 2 `/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit` | `src/components/footer_keys.rs:227`, `terminal-screen.md:270` |

---

## 7. MARKDOWN AND CODE RENDERING

A reply's markdown is parsed into display lines with no cell and no look, so a caller can measure it before it knows the frame (`src/text/markdown.rs:4`, `src/text/markdown.rs:100`). A width of zero reads as one, and a marker whose partner is missing stays as the character it was (`src/text/markdown.rs:101`).

The supported block and inline kinds are exactly the variants of `Mark`, so anything else has no renderer:

| Kind | Recognised form | Drawn as | Source |
|---|---|---|---|
| `Plain` | text with no structure | The turn's own text | `src/text/markdown.rs:27`, `src/components/markdown.rs:33` |
| `Heading` | `#` to `######`, indent at most 3, closing hashes dropped | The heading look, without its hashes | `src/text/markdown.rs:285`, `src/text/markdown.rs:358` |
| `Bullet` | a bullet item, nested items kept | The sheet's list glyph, so no `-` or `*` reaches the cell | `src/text/markdown.rs:319`, `src/components/markdown.rs:41` |
| Ordered item | digits then a delimiter, up to 9 digits | An item column, hung like a bullet | `src/text/markdown.rs:337` |
| `Code` | a backtick pair, verbatim | The code look | `src/text/markdown.rs:33`, `src/components/markdown.rs:36` |
| `Bold` | a `**` or `__` pair | The bold look | `src/text/markdown.rs:29` |
| `Italic` | a single `*` or `_` pair | The italic look | `src/text/markdown.rs:31` |
| `Block(Token)`, tagged | a fence of three or more backticks or tildes, with a tag, closed by the same character and at least the same length | One run per token, coloured | `src/text/markdown.rs:154`, `src/text/markdown.rs:195` |
| `Block(Plain)`, untagged or unknown tag | the same fence with no tag, or a tag the tokenizer does not know | One plain block look | `src/text/markdown.rs:223`, `src/text/highlight.rs:142` |

Code tokens are a closed set of seven: `Plain`, `Keyword`, `Str`, `Comment`, `Number`, `Added`, `Removed` (`src/text/highlight.rs:41`).

| Tag | Tokenizer | Source |
|---|---|---|
| `rust`, `rs` | Rust keyword table | `src/text/highlight.rs:142`, `src/text/highlight.rs:63` |
| `ts`, `typescript`, `js`, `javascript`, `jsx`, `tsx`, `mjs`, `cjs` | Script keyword table | `src/text/highlight.rs:145`, `src/text/highlight.rs:71` |
| `py`, `python` | Python keyword table | `src/text/highlight.rs:148` |
| `sh`, `bash`, `shell`, `zsh`, `console` | Shell keyword table | `src/text/highlight.rs:149` |
| `json`, `jsonc` | JSON | `src/text/highlight.rs:150` |
| `diff`, `patch` | Diff lines, `Added` and `Removed` | `src/text/highlight.rs:151`, `src/text/highlight.rs:162` |
| any other tag | Plain block | `src/text/highlight.rs:152` |

| Behaviour | What it does | Source |
|---|---|---|
| `Alt+H` | Turns the colouring of fenced blocks off and back on; it is bound on the Chat tab only and listed in help only | `src/keys.rs:213`, `src/state.rs:2486` |
| Colouring off | Every block run takes the one block look, so the text is unchanged | `src/components/markdown.rs:46`, `src/components/markdown.rs:47` |
| The operator's own turn | Draws as it was typed, never as markdown | `src/components/turn.rs:43`, `src/state.rs:972` |
| Wrapping | Word wrap to the text column, an item's hang kept under it | `src/text/markdown.rs:387`, `src/text/markdown.rs:415` |
| No tables, no quotes, no images | Not among the `Mark` variants, so they draw as plain text | `src/text/markdown.rs:25` |

---

## 8. PENDING: NOT BUILT YET

Each row below is marked "pending" on the evidence named in its own row. `006` and `007` both read `Status | Draft` in their `spec.md`, and `011`'s `implementation-summary.md` states that nothing in the crate has changed.

The test-name evidence, run with its control so an empty result means something: `rg -c 'fn tx_26_' tests src` prints `tests/chat.rs:7` and `src/clipboard.rs:4`, so the pattern matches names that exist, while `rg -c 'fn tx_NN_'` for each of `05`, `06`, `12`, `15`, `16`, `18`, `22`, `25` and `28` prints nothing, and `rg -c 'fn dl_'` prints nothing. The rows already built do have their tests (`tx_01`, `02`, `03`, `04`, `07`, `08`, `09`, `10`, `11`, `13`, `14`, `17`, `19`, `20`, `23`, `24`, `26`, `27`), so the nine missing prefixes are the nine pending `006` and `007` rows.

| Row | What it adds | Marked pending | Evidence in the crate | Source |
|---|---|---|---|---|
| TX-05 | Reverse history search, `Ctrl+R` while typing, `Ctrl+R` steps older, `Enter` uses, `Esc` restores | pending | No `Ctrl+R` row in `keys.rs`; no search line module | `020-terminal-ux-build/006-history-and-search/spec.md:106`, `src/keys.rs:1461` |
| TX-12 | `Home` to the first message and `End` to the newest, `End` pins the follow, the newer marker names `End` in place of `PgDn` | pending, with `End` already bound | `End` is bound as `JumpToBottom` and the newer marker names `End`; `Home` has no row outside Chat typing, so the jump-to-first half is not built | `spec.md:107`, `src/keys.rs:1090`, `src/components/scroll_marker.rs:26` |
| TX-16 | Transcript search, `Ctrl+F`, typing highlights, `Enter` jumps, `n` and `N` move, `Esc` restores the scroll | pending | No `Ctrl+F`, `n` or `N` row outside the overlay's `n deny` | `spec.md:108`, `src/keys.rs:791` |
| TX-18 | Full-screen read-only transcript viewer on `Ctrl+O` | pending | No `Ctrl+O` row and no viewer module | `spec.md:109`, `src/keys.rs:1461` |
| TX-22 | Sticky header naming the newest operator line above a scrolled window | pending | No sticky row in `ChatLine`; `rg` for `sticky` returned no row | `spec.md:110`, `src/state.rs:978` |
| TX-25 | A menu command `print` that writes the shown conversation to the shell scrollback | pending | `Command` holds only `Verb`, `Key`, `Bot` and `Filter` | `spec.md:111`, `src/state.rs:935` |
| TX-06 | `Enter` during a send holds the draft as one queued line, drawn dim under the working line, sent when the send returns | pending | `Enter` binds only while `NotSending`, so a send in flight leaves it unbound and nothing queues | `020-terminal-ux-build/007-composer-extras/spec.md:101`, `src/keys.rs:1126` |
| TX-15 | `Ctrl+G` external editor, temporary owner-only draft file, `VISUAL` or `EDITOR`, suspend and return | pending | No `Ctrl+G` row and no `external_editor` module | `spec.md:102`, `src/keys.rs:1461` |
| TX-28 | `@` at a word start opens a file list; `Enter` inserts the relative path; no file content read | pending | `@` is an ordinary printable character in Chat typing | `spec.md:103`, `src/keys.rs:1199` |
| DL-01 | Surface pairs, six inks per surface and polarity, `Look::on(surface)`, fills derived from a reported background | pending | No `Surface` pair type, no `Look::on`, no `surface pair` string in `src/` | `020-terminal-ux-build/011-desktop-grade-look/spec.md:137`, `src/style/look.rs:502` |
| DL-02 | OSC 11 background query with device attributes, 200 ms poll, luminance 0.18, `BOTS_NO_BG_QUERY=1` skip switch | pending | No `OSC 11` and no background query in `src/` | `spec.md:138`, `src/terminal.rs:39` |
| DL-03 | Synchronized output, `CSI ? 2026 h` around each frame, ended on a failed draw and by `leave_all` | pending | No `2026` mode and no `SyncUpdate` in `src/` | `spec.md:140`, `src/terminal.rs:39` |
| DL-04 | Chrome top bar row on the chrome pair at every width | pending | The top bar draws roles from the current sheet only | `spec.md:141`, `src/components/header.rs:213` |
| DL-05 | Active tab cut-out standing on the page | pending | The rule row draws `━` under the active tab with no cut-out | `spec.md:142`, `src/components/rule.rs:32` |
| DL-06 | Raised panels for the docked panel, the command menu and the help panel | pending | Panels draw under a rule with no raised pair | `spec.md:143`, `src/components/panel.rs:5` |
| DL-07 | Raised detail column and raised dock | pending | Detail draws from the row roles only | `spec.md:144`, `src/components/detail_block.rs:6` |
| DL-08 | A `row_band` selection fill painted edge to edge, with `row_selected` left weight only | pending | No `row_band` role; `row_selected` carries the weight | `spec.md:145`, `src/style/sheet.rs:7` |
| DL-09 | State chips behind `●` on a needs-you row and `✗` on a failed row | pending | The marks draw in their role with no chip | `spec.md:146`, `src/components/status_mark.rs:5` |
| DL-10 | The open ask filled on the chrome pair, one column in from each edge of the detail column, no border | pending | The ask draws as two plain lines | `spec.md:147`, `src/components/detail_block.rs:586` |
| DL-11 | OSC 8 links for `http` and `https` URLs, under a `TERM_PROGRAM` allow-list | pending | No `]8;` sequence in `src/` | `spec.md:150`, `src/clipboard.rs:132` |
| DL-12 | `--theme dark` and `--theme light` pick the polarity and skip the query | pending in the query half | `--theme` already picks a sheet; with no query there is no polarity to skip | `spec.md:139`, `src/lib.rs:248` |
| DL-13 | Docs for the surfaces, the query, the sync bracket, the composer, the Chat blocks and links | pending | The crate README's flag table names none of them | `spec.md:151`, `README.md:127` |
| DL-14 | After shots into `captures/after/`, desktop and phone grids, one light shot | pending | No `captures/after/` under the child | `spec.md:152` |
| DL-15 | The composer on the raised pair across the body's width, both rules and every input row | pending | The composer draws two quiet rules and its draft rows | `spec.md:148`, `src/components/composer.rs:5` |
| DL-16 | Each Chat exchange as one raised block, gaps left on the page, the operator band kept | pending | Turns draw one line at a time with no block fill | `spec.md:149`, `src/components/turn.rs:43` |
| DL-17 | Q125 names a new `DL-17` that raises the welcome block onto the surface fill | pending, and the row is absent | `020.011`'s spec table runs `DL-01` to `DL-16`; no `DL-17` row exists, so UNKNOWN where it is tracked | `decision-record.md:161`, `spec.md:137` |

Two source conflicts worth naming rather than resolving here:

| Conflict | What one source says | What the other shows | Source |
|---|---|---|---|
| `020.011` approval | Q116 records the design approved as it stands | `design/visual-spec.md`'s approval line reads `Pending` | `decision-record.md:152`, `011-desktop-grade-look/design/visual-spec.md:357` |
| Prompt cap | The guide says the panel is capped at 100 columns and 17 rows | `PROMPT_MAX_ROWS` is declared but read nowhere, and the panel's height comes from the main pane's capacity | `USER-GUIDE.md:1329`, `src/style/metrics.rs:69`, `src/layout/overlay.rs:163` |
