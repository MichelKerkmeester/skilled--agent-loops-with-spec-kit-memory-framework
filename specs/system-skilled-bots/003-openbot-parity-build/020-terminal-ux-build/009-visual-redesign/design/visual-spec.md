---
title: "Design: bots-ui visual redesign"
description: "The visual redesign of the bots-ui terminal app toward Orca: colour values, status shapes, words, a bots sidebar, a bot page, docked approvals and the phone grids of the Orca mobile app, with the mockups that wait for the operator's approval."
trigger_phrases:
  - "bots ui visual redesign"
  - "terminal screen visual spec"
  - "bots ui mockups approval"
importance_tier: "important"
contextType: "implementation"
version: 2.0.0.0
---

# bots-ui visual redesign

The operator said on 2026-12-02 that the terminal UI "looks pretty bad" and named four areas. Later that day the operator asked for a redesign closer to Orca, and then: "Our app should also work seamlessly when opened as terminal in orca mobile app". This document is the second version of the design. The mockups in `design/mockups/` show it beside the before set of 020.008. Nothing is built until the approval record at the end reads Met.

An Orca path is relative to `specs/system-skilled-bots/context/orca-main`, the clone at pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`. A citation OX-NN is a row of `research/research.md` in this folder.

---

## 1. PURPOSE AND INPUTS

- Repository root (WT): `/Users/michelkerkmeester/worktrees/public/639-openbot-020-009-visual-redesign`
- Unit folder (F): `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`
- Base head of this design: `5642c84f779`. Version 1 was written at `ce58a78e8d9`. This text also answers the review of version 2 at `96976382f69`. The design was checked again at the merge `5fef2225ede`, whose crate draws a `bots setup` line on the first-run page.
- Before set (owned by 020.008): `../008-screen-captures/captures/before/emulated/` beside this folder, retaken with 020.008's harness at the merge `5fef2225ede`. `design/mockups/before/` holds copies of the shots `compare.html` shows.
- Renderer: `scratch/capture/render.py` of 020.008, run as `/usr/bin/python3 render.py <in.ans> <out.png>`.
- Crate: `.skilled/crates/bots-tui` (CR).
- The goal of version 2: beside Orca a reader sees the family at first glance, on desktop and on the phone, while every key, every read and the four tabs stay.

---

## 2. PRINCIPLES

| ID | Principle |
|----|-----------|
| P1 | One reading order on every screen: the active tab, then group headings, then rows, then captions. Weight and the muted style make that order, not colour. Orca states the same: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5). |
| P2 | Every meaning rides on a glyph or a word. Colour and weight only repeat it, so `NO_COLOR`, `TERM=dumb`, a stdout that is not a terminal and `--ascii` lose nothing. |
| P3 | Three hues: question, working and failed. They sit on glyphs only. Every word is the terminal's own foreground, bold where it needs emphasis, or the muted style. The focus mark, the active tab and a focused border are the bold foreground. |
| P4 | Chrome takes five rows. No band is drawn blank in the middle of the screen. |
| P5 | Anything secondary or transient is a rounded card as tall as its content. The primary list is open, with no box around it. |
| P6 | The key map is frozen. Every footer label, its line and its priority stay. A key change a phone needs is named for 020.001 in section 11 and is not made here. |
| P7 | Nothing sits only in the top rows of a phone screen, because the soft keyboard hides them. What the operator acts on docks at the bottom. |

---

## 3. PALETTE ROLES

| Role | Used for | 16-colour (SGR) | 256-colour | Truecolor | Contrast dark / light | Mono |
|------|----------|-----------------|------------|-----------|-----------------------|------|
| text | Row text, values, keys in the footer | terminal default (39) | default | default | terminal's own | unchanged |
| muted | Captions, group headings, verbs, ages, field keys, rules, card borders, quiet and done states | default plus dim (39 with 2) | default plus dim | default plus dim | 3.83 / 3.02 as drawn, 4.22 / 3.78 for `#808080` | dim kept |
| accent | Focus mark, active tab underline, border of the card that holds the keys | default, bold | default, bold | default, bold | terminal's own | bold kept |
| attention | The needs-you dot `●` (Orca's question) | yellow (33), bold | 166 | `#ea580c` | 4.68 / 3.41 | bold kept |
| working | The working marker `◑` | yellow (33) | 136 | `#be8104` | 5.03 / 3.18 | no colour |
| done | The done marker `✓`, muted because no Orca green clears 3:1 on both backgrounds | default plus dim | default plus dim | default plus dim | as muted | dim kept |
| error | The failed marker `✗` | red (31) | 160 | `#e40014` | 3.42 / 4.67 | no colour |

- The question and failed hues are light-palette values of Orca's phone app, `agentQuestion` `#ea580c` and `statusRed` `#e40014` (mobile/src/theme/mobile-theme.ts:169 and 173). They are chosen because the dark-palette values `#f97316` and `#ff6568` (lines 73 and 79) fall under 3:1 on light, at 2.69 and 2.75.
- The working hue is Orca's light-palette `statusAmber` `#ca8a04` (line 165) darkened by about 6 percent to `#be8104`. Orca's `agentWorking` is `#eab308` on dark (line 70), which measures 1.84 on light, and `#a16207` on light (line 167), which reads as a dull brown on dark at 3.39. `#ca8a04` itself measures 2.81 on light.
- The indexed values measure 4.39 / 3.64 for 166, 4.99 / 3.20 for 136 and 3.09 / 5.17 for 160.
- References: dark `#1e1e1e`, light `#fafafa`. On the phone's own default background `#1a1b26` (mobile/src/terminal/terminal-webview-html/theme.ts:4-10) question, working and failed measure 4.80, 5.15 and 3.51. Orca's terminal also enforces a floor of 3 on dark and 4.5 on light (src/shared/terminal-themes/terminal-contrast-correction.ts:5-6), so the light phone lifts `#ea580c` and `#be8104` by itself.
- Tier rule, read once at start: `COLORTERM` of `truecolor` or `24bit` gives RGB, else a `TERM` holding `256color` gives the indexed values, else the 16-colour column. Orca sets `TERM=xterm-256color` and `COLORTERM=truecolor` (src/main/providers/local-pty/local-pty-spawn-environment.ts:64-65), so the phone gets RGB. 020.008's harness sets no `COLORTERM`, so its after shots show the indexed tier.
- The initial tile is black on Orca's sky blue `#b3dbf4` (src/shared/bots/bot-avatar-color.ts:6), 16 on 153 in the indexed tier and `[H]` bold in the 16-colour, mono and ASCII tiers.
- 005's `--theme` still varies the same `Colors` fields.

---

## 4. GLYPHS

| Glyph | Use | ASCII stand-in | New |
|-------|-----|----------------|-----|
| `●` U+25CF | Needs you | `!` | Replaces `!` |
| `◑` U+25D1 | Working, Orca's ring with its right half filled | `*` | Replaces `·` as a state |
| `◌` U+25CC | Scheduled | `o` | Replaces `○` |
| `✓` `✗` `↻` `?` | Done, failed, recurring, unknown | `+` `x` `r` `?` | No |
| `⊘` U+2298 | Stopped | `-` | Replaces `–` |
| `❯` U+276F | Focus mark and composer prompt | `>` | Replaces `›` |
| `━` U+2501 | Active tab underline | `=` | Yes |
| `▌` U+258C | The bot the main pane shows, and an operator line where no bubble fits | `\|` | Yes |
| `┬` U+252C | The sidebar divider meets the rule | `+` | Yes |
| `╭` `╮` `╰` `╯` | Rounded card corners | `+` | Yes |
| `·` `→` `↑` `↓` `…` `─` `│` | Unchanged | `-` `>` `^` `v` `.` `-` `\|` | No |

The shapes follow src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4: a dashed ring, a ring with its right half filled, an orange dot, a check and a slashed circle. Each glyph is one cell in the unicode-width table the crate uses. On the phone none of them is in a face Orca ships (mobile/src/terminal/fonts/terminal-font-face-css.mjs:21-39), so the system font draws them, and only a real phone shows how (task T021).

---

## 5. FRAME GRAMMAR

| Band | 24x8 | 46x36 | 92x12 | 80x24 | 100x30 | 140x40 |
|------|------|-------|-------|-------|--------|--------|
| Top bar | 1 | 1 | 1 | 1 | 1 | 1 |
| Rule | 2 | 2 | 2 | 2 | 2 | 2 |
| Body | 3-5 | 3-33 | 3-9 | 3-21 | 3-27 | 3-37 |
| Status | 6 | 34 | 10 | 22 | 28 | 38 |
| Footer | 7-8 | 35-36 | 11-12 | 23-24 | 29-30 | 39-40 |

Chrome is 5 rows, so the body is `rows - 5`. The 24x8 floor and the `Too small` line are unchanged. Every band has a 1-column margin on both sides, and the two footer rows on the left only, so the approved 79-column typing line fits 80 columns.

Width classes:

| Columns | Layout |
|---------|--------|
| 132 and up | Sidebar columns 1 to 29, divider column 31, main pane from 33 to `cols - 2`. List 48 wide, two blank columns, then a card to the pane's end. At 140: list 33 to 80 and card 83 to 138. Chat: transcript 33 to 90 and card 93 to 138 |
| 100 to 131 | No sidebar. List and card side by side on the three list tabs, with two blank columns between them. The card is 56 wide from 120 columns and 46 wide below that, and the list takes the rest: at 120 list 1 to 60 and card 63 to 118, at 100 list 1 to 50 and card 53 to 98 (M09, M31, M35). Chat keeps its own card from 120 columns, as today |
| 24 to 99 | From 28 body rows a short card of four rows docks above the status row on the three list tabs. Below that, the list alone |

---

## 6. LAYOUT AND EMPTY SPACE

### Current
- Before 05, 10, 15 and 27: from 120 columns a detail column with a `│` rule down the full body height. Its content ends by row 13, so 20 or more rows of rule stand beside nothing (panes.rs:283 `geometry`).
- Before 04, 09 and 60: an empty pane still draws `Detail` and `No row selected.`
- Before 40, 41, 53 and 56: overlays and panels clear the whole body and leave up to 30 empty rows inside a fixed box (overlay.rs:59 `overlay_rect`, mod.rs:122 `palette_rect`).
- Before 77: at 24x8 the body is one row, so no list row shows.
- Version 1 fixed the chrome and the framing and still left about 30 empty rows at 140x40, with no bots list on the screen.

### Target
- Orca's main window is a sidebar of bots beside the bot's own page: picture, name and age on one line and its newest line under it, healthy states unmarked (src/renderer/src/components/bots/BotSidebarRow.tsx:21-58).
- A bot page holds its now line, then Needs you, Activity and Upcoming (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85 and BotUpcomingSection.tsx:1-4).
- An empty list is one glyph, a title and a muted sentence, centred (src/renderer/src/components/bots/items/BotItemsSection.tsx:93-102).
- An ask is one card with a title, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44).

### Change
- **Bots sidebar at 132 columns and up: FOR.** Header `Bots` with the count, muted. Two lines per bot and a blank row: tile and name, then the bot's newest line muted with its state glyph. `▌` marks the bot the main pane shows. It takes no focus and no key. When the bots do not fit, one line each, then `N more`. With no bot installed no sidebar is drawn.
- The sidebar's second line takes the first rule that applies:
  1. One open Inbox item: `●` and its question. More than one: `● N need you`. The first line ends with the age of the newest item.
  2. A working row in the last good Activity read, only while that read is under 30 s old: `◑ Working`. The first line ends with `now`.
  3. A status word other than ok, held, never-run or completed: that word.
  4. No last run: `No run yet`.
  5. A failed last run: `✗ Last run failed <age>`. A last run has failed when its exit class is `author`, `environment`, `hub` or `budget`, or `operator` with a reason other than `awaiting-decision`. Those five are every class a run can carry (runtime `lib/run-record.ts:52` in `.skilled/skills/system-skilled-bots/`), and a parked run is the one that carries a class without failing (`lib/activity.ts:146-152`).
  6. Else `Last run ended <age>`, which covers a clean run, a run refused before it started and a parked run whose ask is answered.
- Rules 5 and 6 give the age on the second line, and the first line ends empty. So an age at the end of the first line always belongs to an open item or to a bot at work.
- **The limit outside Activity.** The app reads Activity only while the Activity tab is open (`refresh` in `src/state.rs`), and no row adds a read. Half a minute after the operator leaves Activity no sidebar line says a bot is working, even when one is. Every line then comes from the Inbox and status reads, which run on every tab, and rules 5 and 6 are worded in the past with their age, so no line is a claim about now that the app cannot hold. M02 to M06, M11, M12, M24, M26, M27 and M34 draw that state, M01 the fresh one.
- The card beside the list is the selected row's bot page: the now line, Needs you, This run, then that bot's Activity and Upcoming rows from the Activity read already made.
- The card's now line on Activity takes the first that applies: `● 1 needs you` or `● N need you` while the bot has an open Inbox item, `◑ Working` while sidebar rule 2 holds, the word of sidebar rule 3, `Idle` while the last good Activity read is under 30 s old, else the sidebar's own line. No frame draws `Idle`, because every selected bot in the set has an open item.
- An empty, loading, error or filter-miss pane draws no card. From 20 body rows its glyph, title and sentence are centred (OX-02). Below sidebar width the empty Activity tab draws the bots list under the sentence (OX-07), every bot while they fit, else the first ones and `N more`.
- Chat from 80 columns and 20 body rows starts its transcript at the top of the pane with the composer at the bottom, an ordinary top-anchored scroll container as in Orca (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59), and scrolls once the transcript is taller than the pane. Below that size it stays at the bottom, so the newest reply is above the keyboard on a phone (P7). Its card adds the bot's `Needs you` from the Inbox read and its `Last run` from the status read, so the column beside the transcript holds 18 rows in place of 7 (M05).
- First run is the card centred in the body, with the four tabs and what fills each one under it, as Orca's landing page centres its card and list (src/renderer/src/components/onboarding/landing/Landing.tsx:254-285). The card keeps the line `bots setup sets up this repository and its first bot.`, which the app draws since the merge. Under 20 body rows the card sits at the top and the tab list is dropped (M07).
- Approval, question, command menu and help dock to the bottom of the main pane, as tall as their content, with the body behind them muted.

#### The sidebar decision

Tried in mockups at 140: M01 with the sidebar, M33 without it.

- For: it is the shape a reader knows Orca by. It answers "which bot needs me" on every tab, though "which bot works" only on Activity. Its data comes from the status and Inbox reads the app makes on every tab, so it adds no read. It takes no focus, so the key map is untouched. It fills the rows that stood empty at 140x40. The frames pinned at 120x40 do not move.
- Against: 31 columns less for the list and the card, which still hold 48 and 56. It repeats the Inbox's newest question, which the list shows too. `lastRun` fields of the status payload must be parsed in `model.rs`, though no new read is made.
- Limits checked: no dependency, no key, mono and ASCII (M14, M15), the 24x8 floor (M10, M30), 100 and 120 columns without it (M09, M35), light terminal (M18), indexed and 16-colour tiers (M32, M36).

---

## 7. HEADER AND TAB BAR

### Current
- Before 05, 17 and 21: a title row and a separate tab row with the active tab in brackets and reverse video (header.rs:64 `title`, tabs.rs:28 `segments`).
- No tab shows a count. Before 77: at 24 columns the tab row is cut from the left.

### Target
- Orca marks the active tab with a foreground line (docs/reference/plugin-theme-tokens.md:56).

### Change
- One top bar: ` bots` bold, then the four tabs as `N Label`. The digit is muted, the active label bold and the other labels muted. The Inbox tab shows ` (N)` in bold while items are open. A collapsed Inbox tab has no room for the count, so its digit is bold instead while items are open (M10, M37, M40).
- The right side is empty with a sidebar, because the sidebar carries the bot count, else `4 bots` muted (OX-18). A warning flag takes the right side at every width.
- The rule row is muted `─` with `━` in bold under the active label.
- Narrow fitting, in order: drop the right side, collapse each inactive tab to its digit, drop the brand, move a flag that still does not fit to the status row. At 46 columns the bar reads ` 1 Activity  2  3  4`, with the bot count kept while it fits.

---

## 8. FOOTER AND KEY HINTS

### Current
- Before 05 and 66 to 73: two footer lines in one weight (footer.rs:76 `key_line`). The banner, the status row and the footer stack four lines of equal weight.

### Target
- Orca's landing list draws the verb muted beside its key (src/renderer/src/components/onboarding/landing/landing-layout.tsx:36-55).

### Change
- Labels, lines and priority are unchanged. Keys draw in text and verbs muted. `type message`, `type to filter` and `type answer` hold no key and draw muted whole. Line 2 draws muted whole only when it holds `? help`.
- The banner joins the status row. Priority: 1 the exit hint, 2 a failure line with `✗`, 3 a warning flag the top bar could not hold, 4 the slot of 002's toast, 5 the working text with the notice right-aligned. The working text reads `1 working · read 4s ago` while the last good Activity read is under 30 s old, else `Activity read 2m ago`, and nothing before the first read. It drops before the notice shortens. The notice reads `● 2 need you · Alt+2 → inbox` in Orca's words (`bots.panel.needYou`, src/shared/bots/bot-row-line.ts:214-218). It shortens to `● 2 need you · Alt+2`, then `● 2 need you`, and is hidden on the Inbox tab and while a docked panel is open.
- Fewer labels is OX-13, a key-map change. It waits for 020.001 and is not drawn here.

---

## 9. COLOUR, BORDERS AND FRAMING

### Current
- Before 05: the selected row is reverse video that stops where its text stops, quiet states in blue and magenta (blue 1.77:1 on dark).
- Before 40, 41, 53 and 56: square boxes on overlays, the rest unframed, one weight for headings and rows.

### Target
- Orca: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5), an orange dot for needs you, a half ring for working, muted headings with a count (src/renderer/src/components/bots/ActivitySection.tsx:30-50).

### Change
- Palette per section 3, glyphs per section 4. No reverse video anywhere.
- Selection: bold `❯` at the row's first column and the row's name in bold.
- Group headings muted with their count, rows in text, ages muted at the row's right end. A second muted line only on a needs-you row (mobile/src/bots/items/MobileBotItemRow.tsx:64-70).
- A card that holds the keys has a bold border, a card that only shows has a muted one.

---

## 10. SCREEN BY SCREEN

| Screen | Change |
|--------|--------|
| Activity (M01, M09, M25, M35) | Caption in counts, `2 need you · 1 working · 1 failed`. Group headings muted. Row: focus, marker, bot, age at the right end, and the ask under a needs-you row. A list without a card is at most 64 wide. The card is the bot page (M25 shows upcoming work) |
| Inbox (M02, M03) | Groups `Permission needed`, `Waiting for you` and `Expired`. The question is the row, with its tile and bot under it. Card: `Wants your approval` or `Waiting for your answer` first, the question bold, then options and fields (OX-01) |
| Routines (M04) | Four lines per routine, the start at the first line's right end, the name bold only when selected. Card fields as today in human labels |
| Chat (M05, M12, M19, M26) | The operator's message is a right-aligned rounded bubble of at most 80 percent with its label in the top border, the reply plain. Below 40 columns or 10 body rows the bubble becomes a `▌` line. One open ask is drawn as a line above the composer (OX-12). The composer is a rounded box, bold border while typing. The transcript starts at the top from 80 columns and 20 body rows, and the card adds Needs you and Last run (section 6) |
| Approval and question (M06, M24, M34) | Docked card in the main pane, title `Permission needed` or `Question`, head tile, question bold, numbered replies, status line. Under 6 body rows the card drops its border and blank rows (M30) |
| Command menu (M13), help (M17) | Docked cards `Commands` and `Keys`, sized to their rows |
| Empty (M08, M11, M27, M28) | Glyph, title, sentence, centred. `No items yet`, `Nothing needs you` (src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15) |
| First run (M07) | Card titled `Your AI teammate` (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57) with each next command on its own line and the app's `bots setup` line last, centred. Under it `The tabs fill in once a bot is installed.` and one line per tab with its key and what fills it. M29 is the same card with one mascot, declined by the operator and kept as a record |
| Loading, error, stale, filter (M20 to M23, M31) | `Loading activity…`, a title and the error, `stale 2m` in bold in place of the counts, `Nothing matches <text>.` |
| 24x8 floor (M10, M16, M30) | One list row, the bare composer row or the bare question |
| Phone (M37 to M53) | Section 11 |
| Too small | Unchanged |

Words taken from Orca: `N need you`, `1 needs you`, `N working`, `Permission needed`, `Waiting for you`, `Waiting for your answer`, `Wants your approval`, `Nothing needs you`, `No items yet`, `Your AI teammate`, `Idle` (the card's now line on Activity, where the read is fresh), `Loading activity…`, `Needs you`, `Activity`, `Upcoming`. Left out: OX-06's guard on approve and OX-15's reordering and day words (behaviour), OX-19's unseen mark (new state), washes behind rows (colour carries no meaning here).

---

## 11. THE ORCA MOBILE APP'S TERMINAL

### 11.1 What the source says

| Topic | Fact | Source |
|-------|------|--------|
| Grid | `cols = floor(width / cellWidth)` and `rows = floor(height / cellHeight)`, with at least 20 columns and 8 rows. No fixed table | mobile/src/terminal/viewport/terminal-grid-fit.ts:12-23, src/shared/terminal/viewport/terminal-viewport.ts:1-5 |
| Font | 13 pt on a phone and 15 pt on a tablet, the system mono face first, then a fixed fallback stack | mobile/src/terminal/preferences/terminal-font-defaults.ts:13-18, terminal-font-style.ts:74-82 |
| Who owns the size | A phone that opens a terminal of a desktop host takes the pty to its own grid. On a headless host the default is the desktop grid, and the phone scales the picture down until `Phone width` is chosen | src/main/runtime/terminal/layout/mobile-terminal-subscribe-internal.ts:127-141, terminal-layout-application.ts:168-174 |
| Soft keyboard | It does not refit the pty. Height refits wait until it closes. On the alternate screen the whole frame is lifted by the keyboard's height, so the top rows leave the view and the bottom rows stay | mobile/src/terminal/viewport/terminal-viewport-refit-state.ts:52-73, mobile/src/terminal/keyboard/terminal-keyboard-avoidance-lift.ts:30-32, mobile/src/terminal/session/pane-layout/TerminalPaneView.tsx:190-195 |
| Open keys | `More` covers the bottom of the frame the same way and keeps at least 3 rows | mobile/src/session/MobileSessionCommandDock.tsx:104-108, mobile/src/terminal/session/accessory-keys/phone-dock-geometry.ts:25-26 |
| Rotation | A width change refits 150 ms later, and the pty resize reaches the app | mobile/src/terminal/viewport/terminal-viewport-refit.ts:192-207 |
| Environment | `TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM=Orca` | src/main/providers/local-pty/local-pty-spawn-environment.ts:64-66 |
| Fixed keys | Paste, `↑`, `↓`, `⌫`, `Enter`, `More` | mobile/src/terminal/session/accessory-keys/MobileSessionAccessoryKeys.tsx:249-293 |
| Keys under More | `Esc`, `Tab`, `Ctrl`, `Alt`, `←`, `→`, Shift+Tab, Space, Del, Home, End, PgUp, PgDn, Insert, F1 to F12, nine Ctrl keys (C D Z R A E W U L) and the user's own keys | mobile/src/terminal/session/accessory-keys/MobileTerminalPhoneDockKeys.tsx:299-379, phone-dock-shortcuts.ts:8-10 |
| Modifiers | `Ctrl` and `Alt` arm for one key with a tap and lock with a second tap within 350 ms. The next typed character becomes the chord | mobile/src/terminal/key-input/terminal-sticky-modifiers.ts:9-23, mobile/src/terminal/session/accessory-keys/use-terminal-dock-keys.ts:66-82 |
| Bytes | `Alt+1` is `ESC 1`, arrows `ESC [ A` to `D`, Enter `CR`, Esc `ESC`, `⌫` `7f`, PgUp `ESC [5~`. Arrows become `ESC O A` only in application cursor mode, which the app never sets | mobile/src/terminal/key-input/terminal-accessory-keys.ts:209-223, terminal-key-definitions.ts:135-170, terminal-key-mode-encoding.ts:10-34 |
| Tap, drag | A tap on an http link or on a file path as written opens it first. The chat card's `conversations/hello.jsonl` and an identity such as `skilled-scratch/hello` are such cells. Elsewhere, without mouse mode, a tap opens the keyboard, and a drag on the alternate screen sends up to 32 arrow keys. With mouse mode a tap sends a press and a release at its cell | mobile/src/terminal/document/surface-input/surface-tap.ts:31-63, mouse-input-encoding.ts:202-221 and 130-142 |
| Typing | Each change is sent at once, as backspaces plus new text. Return sends `CR`. Dashes `U+2013` and `U+2014` become `--`. Autocorrect is off. Paste is bracketed when the app asks for it, and the app does | mobile/src/terminal/live-input/terminal-live-preedit-mirror.ts:94-96, use-terminal-live-input-commit.ts:308-313, terminal-text-input-normalization.ts:1-6, use-mobile-terminal-paste.ts:29-36 |
| Focus, OSC | The phone's xterm textarea is inert, so no focus report is expected from it (read, not observed). The only OSC handler it registers is 52. OSC 8 links open on tap | mobile/src/terminal/document/engine/query-reply.ts:47-57, osc52-clipboard-bridge.ts:11-12, mobile/src/terminal/document/surface-input/surface-tap.ts:22-30 |
| Lost connection | The pty lives on the host. A reattach resumes the missed output, or redraws from a snapshot, and a repaint is forced by a one-row resize and back | src/shared/rpc-contract/terminal/terminal-stream-params.ts:46-55, src/main/daemon/sessions/session-repaint-nudge.ts:8-41 |

Grids the design is drawn at, computed from those rules with a 7.8 by 15 pt cell. The cell and the frame height are measured on the device, so these are an estimate that T021 confirms.

| State | Grid | Visible rows |
|-------|------|--------------|
| Portrait, 390x844 pt | about 46x36 | 36 |
| Portrait, keyboard open | 46x36, not refitted | the bottom 16 |
| Portrait, `More` open | 46x36, not refitted | the bottom 9 |
| Landscape, 844x390 pt | about 92x12 | 12 |
| Landscape, keyboard open | 92x12, not refitted | 0 to 2, so a letter key is out of reach by sight in landscape |
| Tablet | over 90 columns, 15 pt, no fixed key bar | as a desktop window of that width |

### 11.2 What the app does at each grid

- Portrait (M37 to M42): the top bar collapses, the list takes the body and a four-row card of the selected row docks above the status row. The approval card docks at the bottom with each reply on its own row. Chat keeps its bubble, the open ask and the composer at the bottom.
- Portrait with the keyboard open (M49 to M53): the bottom 16 rows hold the selected row's card, or the whole approval card, or the composer with the open ask and the newest reply, and the status row and both footer rows. The tab bar is out of view, and the caption of the card names the bot.
- Landscape (M43 to M48): seven body rows, no card, the composer in one row and the approval card over the body.
- The app never learns that the keyboard opened, because no resize is sent. The design therefore does not react to it. It keeps what the operator acts on at the bottom at all times (P7).
- A larger text size on the phone can ask for 20 to 23 columns, because Orca's floor is 20 (src/shared/terminal/viewport/terminal-viewport.ts:1) and the app's is 24 (`too_small` in `src/state.rs`). The screen then shows `Too small` until the text size is lowered.
- A rotation or a reattach is a resize. ratatui clears and redraws the frame on a size change. VR-15's test pins it at 46x36 to 92x12 and back.
- No colour query, theme query or focus report is needed. The app writes one OSC sequence, the OSC 2 title (src/app.rs:104), and the phone's document registers an OSC handler for 52 only (mobile/src/terminal/document/engine/osc52-clipboard-bridge.ts:11), so the title has no effect on the screen.

### 11.3 Every needed action with the phone's keys

| Action | Keys today | Taps |
|--------|-----------|------|
| Select a row | `↑` `↓` on the bar, or drag | 1 |
| Open, choose a reply, confirm | `Enter` on the bar | 1 |
| Scroll a page | `More`, `PgUp` or `PgDn` | 2 |
| Answer an approval | `↑` `↓` then `Enter` | 2 for the first reply, one more per reply below it |
| Answer by letter | tap the screen, then the key | 2, or 1 while the keyboard is open |
| Answer by number | tap the screen, the number page, the digit | 3, or 2 while the keyboard is open |
| Type and send | `Enter` to open the composer, the keyboard, `Enter` | 2 plus the text |
| Leave a panel or the composer | `More`, `Esc` (or `More`, `Ctrl C`) | 2 |
| Leave the app | `More`, `Ctrl C` twice, because the first press shows the exit hint | 3, by the app's own guard |
| Switch tab | `More`, `Alt`, tap the screen, the number page, the digit | 5 |
| Switch tab by `[` or `]` | tap the screen, the symbols page, the key | 3 or 4 by keyboard |
| Help `?`, commands `/` | tap the screen, the number page, the key | 3 |
| Redraw | `More`, `Ctrl L` | 2 |

Every action the operator needs is within two taps except switching tabs, leaving the app (three, the guard against an accidental exit) and, seldom needed, help and commands. A reply by number takes three, and the same reply by arrows and `Enter` takes two or more. **Switching tabs on the phone stays slow, at 3 to 5 taps, until 020.001 lands its key change.** Today one setup step closes the first gap without a code change: add the text keys `[` and `]` under `Your keys`, then a switch is `More` and the key, two taps. The composer takes `[` as text, so there `Alt` digits as custom keys do the same.

Named for 020.001, not made here. T007 carries the three items below and OX-13 into that child's spec:

- A tab switch on `Tab` and `Shift+Tab` (or `→` and `←`) in the list contexts, so it is `More` and one key. `Tab` is free in the key map today.
- Label priority at 46 columns: `Enter open` and `Enter type` are dropped before `[ ] cycle`, though Enter is the phone's main key. The labels `n deny` and `y approve once` are dropped while `t type` stays, so the replies must be read from the card.
- In the composer a drag on the screen sends arrows, which walk the message history. A guard needs a key-map rule.

### 11.4 Mouse mode, weighed and left out

Turning on click reporting would make a tap select a row and press a reply, and a drag send wheel reports. It costs the tap that opens the soft keyboard, Orca's swipe to its own sidebar (surface-sidebar-swipe.ts:51-61), text selection by drag in every desktop terminal and a second input path to test. Arrow keys and Enter already reach every row and reply in one tap each. It stays out unless the operator approves it, and it is recorded as a decision for the operator. 020.004's TX-26 already plans an opt-in `--mouse` flag that selects a tab or a row by click. This design neither builds nor blocks it, and the flag carries the same cost on the phone.

### 11.5 What only a real phone can show

The cell size, the fallback font's drawing of `● ◑ ◌ ⊘ ❯ ▌ ╭`, the rows left above the keyboard, the feel of the taps and the redraw after a reconnect. Task T021 is an operator step with that list.

---

## 12. CONSTRAINT CHECK

| Constraint | How the design meets it |
|------------|-------------------------|
| No new dependency (PD-3) | Rounded borders, dim and RGB colours are ratatui 0.30's. `Cargo.toml` does not change |
| No key change | `keys.rs` is not edited. Labels, lines and priority stay |
| No read the app does not make | The sidebar and the bot page read the status, Inbox and Activity payloads already fetched. `lastRun` is already in the status payload |
| `NO_COLOR`, non-tty, `TERM=dumb` | P2. M14 |
| `--ascii` | Every new glyph has a stand-in (section 4). M15 |
| Widths 24, 46, 92, 100, 120, 140 and the 24x8 floor | Section 5. M09, M10, M16, M30, M35, M37 to M53 |
| Dark and light contrast | Section 3, M18 |
| Compatible with 005's `--theme` | The same `Colors` fields. 005's `light` must not put blue on a quiet state, nor magenta on `needs_you`, which would undo the orange dot. PD-5 gives both today and T007 carries the amendment |
| Licence | Orca is MIT, Copyright (c) 2026 Lovecast Inc., at the pin. A row that lifts a part needs the Orca section in `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, and VR-01, the first lifting row, writes it. Not lifted: the name Orca, its logo, third-party icons and fonts, vendored packages, and any surface that hands work from bot to bot or starts a run from the screen. Mascots: none is lifted, because the operator declined M29 on 2026-12-02 |

---

## 13. FIT WITH 020.002 TO 020.007

| Child | Row | How it lands in the new look |
|-------|-----|------------------------------|
| 002 | TX-07 spinner, TX-08 toast, TX-23 non-tty | The frames replace `◑` in the marker column, the toast takes status priority 4, P2 covers a frame with no SGR |
| 004 | TX-03 detail at any width | Where no card is drawn `d` opens the same card as a docked panel, and where one is drawn, from 100 columns on a list tab, it does nothing. 004 and PD-6 say 120, so T007 carries the new wording |
| 004 | TX-09, TX-14, TX-20 | Help rows and menu entries keep the key and verb styling |
| 005 | TX-04, TX-17, TX-19 | Markdown renders inside the transcript column, themes vary section 3 |
| 006 | TX-16, TX-18, TX-22 | The search line uses the status row, the viewer the full body, the sticky row the muted style |
| 007 | TX-06, TX-28 | The queued line and the file list sit above the composer, where the folded ask sits |

---

## 14. DESIGN DECISIONS

| ID | Decision | Why |
|----|----------|-----|
| DV-01 | One top bar instead of a title row and a tab row | Saves a row and reads as one place to look |
| DV-02 | The rule row carries the active tab underline `━` in bold | The active mark must survive no colour, and Orca marks it with a foreground line |
| DV-03 | The banner joins the status row in Orca's words | Removes a band and a repeat of the tab's count |
| DV-04 | Five chrome rows, body `rows - 5` | The 24x8 floor shows a list row |
| DV-05 | Bold `❯`, no reverse video anywhere, a monochrome accent | Orca's identity is monochrome, and a bar that stops at the text looks broken |
| DV-06 | Three hues on glyphs only: two of Orca's light-palette phone values and its amber darkened by about 6 percent | They clear 3:1 on dark and light, and the amber reads as yellow on dark where Orca's light value is brown |
| DV-07 | Done is muted | No Orca green clears 3:1 on both backgrounds |
| DV-08 | A bots sidebar from 132 columns, not focusable, a last result worded in the past with its age | Section 6 |
| DV-09 | The card beside the list is the bot page, from 100 columns | Orca's shape, from reads already made, and at 100 columns it fills what stood empty |
| DV-10 | Status shapes of Orca, with `◑` for working | The right half is filled in Orca |
| DV-11 | Group headings muted, rows in text, ages at the row's end | The row is the content in Orca |
| DV-12 | Inbox grouped Permission needed, Waiting for you, Expired | Approvals first, then questions |
| DV-13 | The question first on the card and in the overlay | Orca's approval card |
| DV-14 | Transient panels dock to the bottom, body behind muted | The answered item stays in view, and on the phone the bottom stays visible |
| DV-15 | Footer keys in text, verbs muted, line 2 muted whole only with `? help` | Less noise with no key change |
| DV-16 | 1-column margins, left only on the footer | The approved 80-column lines fit whole |
| DV-17 | The operator's message is a bubble, the reply plain, the transcript from the top on a desktop | Orca's chat |
| DV-18 | The open ask sits above the composer | Orca's prompt strip |
| DV-19 | Empty states and the first-run card centred | Orca's empty list and its landing page |
| DV-20 | Initial tile on sky blue, `[H]` without colour | Orca's avatar without a picture |
| DV-21 | Tier rule by `COLORTERM`, then `TERM` | A pinned hue only where the terminal can draw it |
| DV-22 | A four-row card docks above the status row under 100 columns | On the phone the selected row stays in view when the keyboard hides the top |
| DV-23 | The app does not detect the keyboard | No event is sent, so nothing to react to |
| DV-24 | Mouse mode stays out | Section 11.4 |
| DV-25 | No mascot. M29 is kept as a declined record | The operator answered "Leave it out (Recommended)" on 2026-12-02 (OX-20) |
| DV-26 | Mockups render in the tier the build draws, RGB | The after set on the harness shows the indexed tier, which M32 shows |

---

## 15. MOCKUPS

All frames are in `F/design/mockups/frames.md`. `build.py` turns each into `.ans`, `.txt` and `.png`, and `compare.html` puts the before shot on the left, the target in the middle and the matching Orca screen in words on the right, with its source path. No Orca screenshot is embedded. M29 is marked declined and M33 weighed. A phone frame at 46x16 shows the 16 rows left above the keyboard.

| ID | Name | Size | Before | Shows |
|----|------|------|--------|-------|
| M01 | activity-rows | 140x40 | 05-activity-rows | Activity with rows at 140x40: the bots sidebar, the list with the ask under its row and the bot page of the selected row as the card. |
| M02 | inbox-rows | 140x40 | 10-inbox-rows | Inbox with rows at 140x40: approvals first, then questions, then expired, with the whole question on the card. |
| M03 | inbox-detail | 140x40 | 59-detail-wide | Inbox detail at 140x40: the choice item is selected, so the card shows its numbered options. |
| M04 | routines-rows | 140x40 | 15-routines-rows | Routines with rows at 140x40: four lines a routine, the failed outcome in bold text and the routine card. |
| M05 | chat-reply | 140x40 | 27-chat-rows | Chat with a reply at 140x40: the transcript starts at the top of the pane, the operator message in a muted bubble at the right edge, the reply plain under its mark, the folded ask above the composer at the bottom. The card adds the bot's open ask and its last run to the chat fields. |
| M06 | overlay-approval | 140x40 | 40-overlay-approval | Approval at 140x40: the docked card in the main pane, its border bright because it holds the keys, the body behind it muted. |
| M07 | first-run | 140x40 | 16-first-run | First run at 140x40: the card centred in the body, the three next commands on it and the four tabs under it with what fills each one. No sidebar, because there is no bot to list. |
| M08 | activity-empty | 140x40 | 04-activity-empty | Empty Activity at 140x40: the muted glyph, the bold title and the two sentence lines centred in the main pane, with no card and no rule beside it. |
| M09 | narrow-100 | 100x30 | 74-narrow | Activity at 100x30: no sidebar, the list in 50 columns and the bot page of the selected row beside it in 46. |
| M10 | floor-24x8 | 24x8 | 77-tight-activity | The 24x8 floor: the top bar collapses to digits, one Activity row shows and the status row carries the short notice. |
| M11 | inbox-empty | 140x40 | 09-inbox-empty | Empty Inbox at 140x40: the tab carries no count and the centred all clear line stands alone in the main pane. Activity is not the open tab, so every sidebar line is a last result with its age and the status row gives the age of the Activity read. |
| M12 | chat-typing | 140x40 | 32-chat-typing | Chat while typing at 140x40: the composer border and its title bright, the caret in the empty row and the placeholder one cell after it, the transcript from the top of the pane. |
| M13 | command-menu | 140x40 | 53-palette-filter | Command menu at 140x40: the docked card in the main pane sized to its one entry, the filter line above the selected entry and the body behind it muted. |
| M14 | no-color | 140x40 | 81-no-color | Activity at 140x40 in the monochrome look: every mark and the tile draw in bold text, with no colour. |
| M15 | ascii | 140x40 | 83-ascii-activity | Activity at 140x40 in the monochrome ASCII look: every glyph has an ASCII stand-in, so the marks read ! * o + - x r and the borders read + - |. |
| M16 | floor-24x8-chat | 24x8 | 80-tight-chat | Chat at the 24x8 floor: the caption, the newest line clipped and the bare composer row. |
| M17 | help-panel | 140x40 | 56-help-panel | Help panel at 140x40: the docked card in the main pane, the context name above three label columns and the section names bold, with the body behind it muted. |
| M18 | light-terminal | 140x40 | 05-activity-rows | Activity at 140x40 on a light terminal: the same frame drawn for a light background. |
| M19 | chat-typing-80x24 | 80x24 | none | Chat while typing at 80x24: no sidebar and no card, so the transcript takes the width and the composer spans it. |
| M20 | failure-line | 140x40 | 62-status-failure-line | Failure line at 140x40: the mark in the failed hue, its words bold and the failed flag at the right of the top bar. |
| M21 | warning-flag | 140x40 | 20-header-listener-down | Warning flag at 140x40: the listener flag takes the right of the top bar in place of the index info. |
| M22 | stale | 140x40 | 03-activity-stale | Stale at 140x40: the stale word in bold on the caption, the rows kept and the failure line under them. |
| M23 | loading | 140x40 | 01-activity-loading | Loading at 140x40: the caption alone, the loading line in text and the command muted, with no card. No Activity read has landed yet, so the status row gives no working count and the sidebar no working line. |
| M24 | overlay-selected | 140x40 | 41-overlay-question | Question overlay at 140x40: the docked card in the main pane with the first option selected in bold and the inbox behind it muted. |
| M25 | bot-page | 140x40 | 05-activity-rows | The bot page of digest at 140x40: the Scheduled row selected in the list and digest marked in the sidebar. The card shows its needs item, its run fields and its one upcoming routine. |
| M26 | chat-working | 140x40 | 34-chat-working | Chat while a reply is working at 140x40: the working line under the last bubble and the caption counting five messages. The chat's own reply is the one thing this tab knows is working. The composer stays open, so the footer drops Enter send while the reply is out. |
| M27 | routines-empty | 140x40 | 14-routines-empty | Empty Routines at 140x40: the centred title and the two sentence lines that say what a routine is. |
| M28 | activity-empty-100 | 100x30 | none | Empty Activity at 100x30: the same centred state in the narrower pane, with every bot of the compact bots block under it, since all four fit. |
| M29 | first-run-mascot | 140x40 | 16-first-run | DECLINED: the first-run card with the A1 mascot at its right, centred over the four tabs. The operator left the mascot out on 2026-12-02, so this frame is a record and nothing builds it. |
| M30 | floor-24x8-approval | 24x8 | none | Approval at the 24x8 floor: under 6 body rows the panel drops its border and its blank rows so that the question and the options show. |
| M31 | inbox-100 | 100x30 | none | Inbox at 100x30: no sidebar, the list in 50 columns with the approval selected and its card beside it in 46. |
| M32 | colour-256 | 140x40 | 05-activity-rows | Activity at 140x40 in the 256-colour look: the state marks and the tile use the 256-colour tier. |
| M33 | no-sidebar | 140x40 | 05-activity-rows | WEIGHED: the list and the card without a sidebar at 140x40, the list at 76 columns and the card at 58. The layout was weighed against the sidebar and not chosen. |
| M34 | overlay-grant | 140x40 | 47-overlay-grant-confirm | Grant confirmation at 140x40: the docked card in the main pane with the second option selected, the grant and confirm rows under the options and the inbox behind it muted. |
| M35 | wide-120 | 120x40 | none | Activity at 120x40: no sidebar, the list at 60 columns and the card at 56 beside it, with the bot count at the right of the top bar. |
| M36 | colour-16 | 140x40 | 05-activity-rows | Activity at 140x40 in the 16-colour look: the marks use yellow and red and the tile falls back to bold text. |
| M37 | phone-activity | 46x36 | none | Phone portrait at 46x36: the list, then the selected row as a short card docked above the status row. |
| M38 | phone-inbox | 46x36 | none | Phone portrait at 46x36: the Inbox with the selected ask repeated on the docked card. |
| M39 | phone-routines | 46x36 | none | Phone portrait at 46x36: the routines with the selected one on the docked card. |
| M40 | phone-chat | 46x36 | none | Phone portrait at 46x36: the conversation, the folded ask and the composer at rest. |
| M41 | phone-approval | 46x36 | none | Phone portrait at 46x36: the approval card docked at the bottom, every reply on its own row. |
| M42 | phone-empty | 46x36 | none | Phone portrait at 46x36: the empty Activity tab. |
| M43 | phone-wide-activity | 92x12 | none | Phone landscape at 92x12: seven body rows and no card. |
| M44 | phone-wide-inbox | 92x12 | none | Phone landscape at 92x12: the Inbox without a card. |
| M45 | phone-wide-routines | 92x12 | none | Phone landscape at 92x12: the first routine in full and the second under it. |
| M46 | phone-wide-chat | 92x12 | none | Phone landscape at 92x12: the newest lines and a composer of one row. |
| M47 | phone-wide-approval | 92x12 | none | Phone landscape at 92x12: the approval card takes the body, with its question and every reply. |
| M48 | phone-wide-empty | 92x12 | none | Phone landscape at 92x12: the empty Activity tab. |
| M49 | keyboard-activity | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The docked card keeps the selected row in view. |
| M50 | keyboard-inbox | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The docked card keeps the selected ask in view. |
| M51 | keyboard-routines | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The docked card keeps the selected routine in view. |
| M52 | keyboard-chat | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The composer, the folded ask and the newest reply stay in view. |
| M53 | keyboard-approval | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The question and every reply stay in view. |

---

## 16. BUILD ROWS

The rows VR-01 to VR-18, their files, tests, breaks and after shots are the table of `spec.md` section 3, the one copy. Order: VR-01, then VR-02 with VR-03 and VR-04 as one wave, VR-05, VR-06, VR-07, VR-14, VR-08, VR-09, VR-10, VR-15, VR-16, VR-11, VR-12, VR-13, VR-17. VR-18 (mascot) is declined and keeps its number so no other row moves. The Orca part a row lifts:

| Row | Lifted part, with its Orca path |
|-----|--------------------------------|
| VR-01 | The hue values (mobile/src/theme/mobile-theme.ts:165, 169 and 173), the status shapes (src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4) and the tile colour (src/shared/bots/bot-avatar-color.ts:6). Writes the Orca section of THIRD_PARTY_NOTICES.md |
| VR-03 | The active tab's foreground line (docs/reference/plugin-theme-tokens.md:56) |
| VR-04 | `N need you` and `1 needs you` (src/shared/bots/bot-row-line.ts:214-218) |
| VR-06 | Group heading with its count (src/renderer/src/components/bots/ActivitySection.tsx:30-50), the second line only on a needs-you row (mobile/src/bots/items/MobileBotItemRow.tsx:64-70), the Inbox groups in their order (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3), `Permission needed` (src/renderer/src/components/bots/BotNeedsYouSection.tsx:120), `Waiting for you` (src/renderer/src/components/bots/BotChatOriginIcon.tsx:48, a chat label in Orca and the name of an Inbox group here), `N working` (src/shared/bots/bot-row-line.ts:220) |
| VR-07 | The bot page sections (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85, src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4), `Waiting for your answer` and `Wants your approval` (src/renderer/src/components/bots/BotHoverNeedsYou.tsx:26 and 48), `Idle` (src/renderer/src/components/bots/BotPanelHeader.tsx:69) |
| VR-08 | Empty list (src/renderer/src/components/bots/items/BotItemsSection.tsx:93-102), `No items yet` with its sentence (the same lines), `Nothing needs you` (src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15), `Your AI teammate` (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57), `Loading activity…` (mobile/src/bots/MobileBotActivityTab.tsx:113), the centred landing with its key list (src/renderer/src/components/onboarding/landing/Landing.tsx:254-285, src/renderer/src/components/onboarding/landing/landing-layout.tsx:36-55) |
| VR-09 | Message bubble (src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14-19), folded ask (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19) |
| VR-10 | Approval card (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44) |
| VR-14 | Sidebar row (src/renderer/src/components/bots/BotSidebarRow.tsx:21-58) |

Declined: VR-18 lifts nothing (operator, 2026-12-02).

---

## 17. NOT IN THIS UNIT

- Fewer footer labels, a `Tab` key for tabs and any other key change: 020.001 (sections 8 and 11.3).
- Mouse mode (section 11.4).
- Pinned themes beyond section 3: 005's choice.
- Any new read, behaviour or data change.
- The mascot (VR-18, M29): declined by the operator on 2026-12-02, verbatim "Leave it out (Recommended)".

---

## 18. APPROVAL RECORD

`visual-spec.md` ends with this table.

| Field | Value |
|-------|-------|
| **Mockups** | `design/mockups/compare.html` |
| **Asked** | 2026-12-02, not approved: "Make sure all screenshots are recaptured and we first do 10 iters of deep review using luna max fast and swe 2 max cli devin and cli codex" |
| **Approved** | Pending |
