---
title: "Design: bots-ui visual redesign"
description: "The visual redesign of the bots-ui terminal app toward Orca in its bots sidebar, states and colours and toward Claude Code in its conversation text, for the desktop and the Orca mobile app, with the mockups that wait for the operator's approval."
trigger_phrases:
  - "bots ui visual redesign"
  - "terminal screen visual spec"
  - "bots ui mockups approval"
importance_tier: "important"
contextType: "implementation"
version: 3.0.0.0
---

# bots-ui visual redesign

The operator said on 2026-12-02 that the terminal UI "looks pretty bad" and named four areas. Later that day the operator asked for a redesign closer to Orca, and then: "Our app should also work seamlessly when opened as terminal in orca mobile app". The version 2 images then drew this answer, verbatim: "Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded". This document is the third version of the design. The mockups in `design/mockups/` show it beside the before set of 020.008. Nothing is built until the approval record at the end reads Met.

An Orca path is relative to `specs/system-skilled-bots/context/orca-main`, the clone at pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`. A citation OX-NN is a row of `research/research.md` in this folder and CC-NN a row of `research/claude-code-shapes.md`.

---

## 1. PURPOSE AND INPUTS

- Repository root (WT): `/Users/michelkerkmeester/worktrees/public/639-openbot-020-009-visual-redesign`
- Unit folder (F): `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`
- Base head of this design: `5642c84f779`. Version 1 was written at `ce58a78e8d9`. This text also answers the review of version 2 at `96976382f69`. The design was checked again at the merge `5fef2225ede`, whose crate draws a `bots setup` line on the first-run page.
- Before set (owned by 020.008): `../008-screen-captures/captures/before/emulated/` beside this folder, retaken with 020.008's harness at the merge `5fef2225ede`. `design/mockups/before/` holds copies of the shots `compare.html` shows.
- Before set of version 3: `captures/before/`, all 87 emulated and 7 real-window shots retaken at `f34615e45da` in SF Mono Medium 15, and the copies of the shots `compare.html` shows in `design/mockups/before/`. The harness is a copy of 020.008's capture folder with its renderer swapped for the one below and the two font lines of `scratch/window-font.patch` in `window.sh`.
- Renderer: `design/mockups/render_sfmono.py`, owned by this unit, run as `/usr/bin/python3 render_sfmono.py <in.ans> <out.png>`. 020.008's `render.py` and its committed set are not touched.
- Crate: `.skilled/crates/bots-tui` (CR).
- The goal of version 2: beside Orca a reader sees the family at first glance, on desktop and on the phone, while every key, every read and the four tabs stay.
- The goal of version 3: the conversation, the approval, the composer, the status and footer lines and the detail text read like Claude Code's conversation, in the operator's own type, and nothing on the screen reads as boxed in, floating, over-labelled, mixed in weight or empty without a reason. Every read, key, tab, colour and state of version 2 stays.

### Type

- A terminal app cannot choose its font. The operator's terminal draws SF Mono 15 at weight 500 and line height 1, so every image is drawn in that face: `/System/Library/Fonts/SFNSMono.ttf` at its Medium instance, Bold for bold text, two pixels to the point, a cell of 18 by 36 pixels. A glyph advances 18.54 pixels and the terminal's grid rounds down, which is read from xterm's renderer and not measured in Orca. A real Terminal window in SF Mono Medium 15 measures 9 points per column.
- Weight, dim, italic and underline are the only type controls the app has. It uses bold and dim. Italic and underline stay out (CC-17 uses italic on one hint form the app does not have).
- Drawn by SF Mono: letters, digits, `● ✓ ✗ • … · → ↑ ↓`. Drawn as geometry that reaches the cell edges, as a terminal draws them: `─ │ ━ ┬ ┯ ▌` and the corners of the M29 record. Drawn by Menlo, the first fallback: `❯ ◑ ◌ ⊘ ↻`. Drawn by Apple Symbols: `⎿`. The app's own `–` `○` `›` of today are SF Mono and its `↻` is Menlo. No glyph is double width. The fallback order of the operator's terminal can differ, and only a real window shows it.

---

## 2. PRINCIPLES

| ID | Principle |
|----|-----------|
| P1 | One reading order on every screen: the active tab, then group headings, then rows, then captions. Weight and the muted style make that order, not colour. Orca states the same: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5). |
| P2 | Every meaning rides on a glyph or a word. Colour and weight only repeat it, so `NO_COLOR`, `TERM=dumb`, a stdout that is not a terminal and `--ascii` lose nothing. |
| P3 | Three hues: question, working and failed. They sit on glyphs only. Every word is the terminal's own foreground, bold where P8 allows it, or the muted style. The focus mark, the active tab and a panel's rule are the bold foreground. The operator's own turn carries one quiet band behind its text. |
| P4 | Chrome takes five rows. No band is drawn blank in the middle of the screen. |
| P5 | No box anywhere. Text stands on the page. A rule separates only where the keys change hands: above a panel, above and below the composer, under the tabs. |
| P6 | The key map is frozen. Every footer label, its line and its priority stay. A key change a phone needs is named for 020.001 in section 11 and is not made here. |
| P7 | Nothing sits only in the top rows of a phone screen, because the soft keyboard hides them. What the operator acts on docks at the bottom. |
| P8 | Bold has one job per line: the active tab, the selected row's name, a panel's title, an empty state's title. Metadata is one muted weight, joined by ` · `, never a column of labels. |
| P9 | One rhythm: one blank line between turns, groups and parts, none inside them. A list that does not fit with all its blank lines keeps as many as fit, from the top, with one blank row left under the list. A list that does not fit without them draws none, nor the blank row under its caption. |
| P10 | One bold `❯` on the screen, at the place the keys act on. A turn's own `❯` in Chat is muted on its band and is not a focus mark. A panel whose replies have no chosen one shows none. |
| P11 | Times and values are for people. A time is relative first, then a short local date and time where the exact one matters: `18:15` for today, `25 Nov 21:12` for another day of this year, `25 Nov 2025 21:12` before that. A chat turn is the exception: it gives an age only, today's turns too (DV-43). A missing, empty or zero value draws nothing, so no line ends in a dash. No run id and no item id stands in resting text. |

---

## 3. PALETTE ROLES

| Role | Used for | 16-colour (SGR) | 256-colour | Truecolor | Contrast dark / light | Mono |
|------|----------|-----------------|------------|-----------|-----------------------|------|
| text | Row text, values, keys in the footer | terminal default (39) | default | default | terminal's own | unchanged |
| muted | Captions, group headings, verbs, ages, field keys, rules, quiet and done states | default plus dim (39 with 2) | 244 | `#808080` | 4.22 / 3.78 | dim kept |
| accent | Focus mark, active tab underline, the rule above a panel | default, bold | default, bold | default, bold | terminal's own | bold kept |
| attention | The needs-you dot `●` (Orca's question) | yellow (33), bold | 166 | `#ea580c` | 4.68 / 3.41 | bold kept |
| working | The working marker `◑` | yellow (33) | 136 | `#be8104` | 5.03 / 3.18 | no colour |
| done | The done marker `✓`, muted because no Orca green clears 3:1 on both backgrounds | default plus dim | 244 | `#808080` | as muted | dim kept |
| error | The failed marker `✗` | red (31) | 160 | `#e40014` | 3.42 / 4.67 | no colour |

- The question and failed hues are light-palette values of Orca's phone app, `agentQuestion` `#ea580c` and `statusRed` `#e40014` (mobile/src/theme/mobile-theme.ts:169 and 173). They are chosen because the dark-palette values `#f97316` and `#ff6568` (lines 73 and 79) fall under 3:1 on light, at 2.69 and 2.75.
- The working hue is Orca's light-palette `statusAmber` `#ca8a04` (line 165) darkened by about 6 percent to `#be8104`. Orca's `agentWorking` is `#eab308` on dark (line 70), which measures 1.84 on light, and `#a16207` on light (line 167), which reads as a dull brown on dark at 3.39. `#ca8a04` itself measures 2.81 on light.
- The indexed values measure 4.39 / 3.64 for 166, 4.99 / 3.20 for 136 and 3.09 / 5.17 for 160.
- References: dark `#1e1e1e`, light `#fafafa`. On the phone's own default background `#1a1b26` (mobile/src/terminal/terminal-webview-html/theme.ts:4-10) question, working and failed measure 4.80, 5.15 and 3.51. Orca's terminal also enforces a floor of 3 on dark and 4.5 on light (src/shared/terminal-themes/terminal-contrast-correction.ts:5-6), so the light phone lifts `#ea580c` and `#be8104` by itself.
- Tier rule, read once at start: `COLORTERM` of `truecolor` or `24bit` gives RGB, else a `TERM` holding `256color` gives the indexed values, else the 16-colour column. Orca sets `TERM=xterm-256color` and `COLORTERM=truecolor` (src/main/providers/local-pty/local-pty-spawn-environment.ts:64-65), so the phone gets RGB. 020.008's harness sets no `COLORTERM`, so its after shots show the indexed tier.
- The initial tile is black on Orca's sky blue `#b3dbf4` (src/shared/bots/bot-avatar-color.ts:6), 16 on 153 in the indexed tier and `[H]` bold in the 16-colour, mono and ASCII tiers.
- The band behind the operator's turn is a pair, text `#e6e6e6` and mark `#a8a8a8` on `#3a3a3a`, 254 and 248 on 237 in the indexed tier and no band in the 16-colour, mono and ASCII tiers, where `❯` alone marks the turn. Text 9.1 and mark 4.8 on the band. Claude Code's own band is background 237 with text 231 (CC-01). It is the only background besides the tile.
- Muted was dim alone, which the images draw at 3.83 on dark and 3.02 on light. `#808080` (244, the grey of Claude Code's own rules, CC-09) lifts both, and measures 4.33 on the phone's `#1a1b26`. The best balance on both is `#7c7c7c` at 3.99 and 4.00, and 244 is taken because it is one value in both tiers. The 16-colour and mono tiers keep dim.
- A band that is quiet on both backgrounds does not exist. The grey that is least loud on both, `#7c7c7c`, stands at 4:1 against each, where `#3a3a3a` stands at 1.47 on dark and 10.9 on light. The app does not know its background: `COLORTERM` and `TERM` do not say it, the operator's terminal sets no `COLORFGBG` (no hit in the Orca source at the pin) and an OSC 11 query is a new read with a reply that arrives among the keys. Dropping the band wherever the background is unknown would drop it on the operator's own dark terminal. So `system` keeps the dark pair, readable on light (M55), and the light pair waits for 020.005, whose `--theme light` is the first point at which the app is told. The light pair 005 takes is text `#1e1e1e` and mark `#636363` on `#dedede` (234, 241 and 253), at 12.4 and 4.5 on the band and 1.29 for the band on `#fafafa` (M58). T007 carries it to PD-5.
- 005's `--theme` still varies the same `Colors` fields and this pair.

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
| `▌` U+258C | The bot the main pane shows | `\|` | Yes |
| `┬` U+252C `┯` U+252F | The sidebar divider meets the rule, or the active tab's underline | `+` | Yes |
| `•` U+2022 | A bot's finished reply in Chat | `+` | Yes |
| `⎿` U+23BF | A detail nested under its line (CC-08) | `\` | Yes |
| `·` `→` `↑` `↓` `…` `─` `│` | Unchanged | `-` `>` `^` `v` `.` `-` `\|` | No |

The shapes follow src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4: a dashed ring, a ring with its right half filled, an orange dot, a check and a slashed circle. Each glyph is one cell in the unicode-width table the crate uses. `•` stands in for Claude Code's `⏺`, which a phone may draw as an emoji of two cells. On the phone none of them is in a face Orca ships (mobile/src/terminal/fonts/terminal-font-face-css.mjs:21-39), so the system font draws them, and only a real phone shows how (task T021).

In ASCII `>` stands for both `❯` and `→` and `+` for both `•` and `✓`. Place tells them apart: the focus mark and a turn's mark open a line, the arrow stands between two names, `•` opens a reply in Chat, and `✓` stands in a list's state column. `✓` never opens a reply.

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
| 132 and up | Sidebar columns 1 to 29, divider column 31, main pane from 33 to `cols - 2`. List 48 wide, three blank columns, then the detail text to the pane's end. At 140: list 33 to 80 and detail 84 to 138. Chat: one column from 33 to 138, its text at most 100 wide. At 132: list 33 to 80 and detail 84 to 130, 47 wide (M56) |
| 100 to 131 | No sidebar. List and detail text side by side on the three list tabs, with three blank columns between them: at 120 list 2 to 60 and detail 64 to 118, at 100 list 2 to 50 and detail 54 to 98 (M09, M31, M35). Chat is one column |
| 24 to 99 | From 28 body rows four lines of detail under one rule, and a blank row, dock above the status row on the three list tabs. Below that, the list alone. The four lines are, on Activity, the bot with its state and age, the ask, its words, the actor and the date, on Inbox the bot with its words, the question, the expiry and `Enter answers it.`, and on Routines the bot with its start, what it does, the next fire and the last run. The rest of the facts need 100 columns or 004's `d` panel |

A fact line wider than its column breaks at its last ` · ` that fits. The dot is dropped at the break and the next part starts at the column's left edge. A single part wider than the column wraps at a word. No fact line of the drawn frames breaks at 100, 120, 132 or 140 columns.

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
  5. A failed last run: `✗ Run failed <age>`. A last run has failed when its exit class is `author`, `environment`, `hub` or `budget`, or `operator` with a reason other than `awaiting-decision`. Those five are every class a run can carry (runtime `lib/run-record.ts:52` in `.skilled/skills/system-skilled-bots/`), and a parked run is the one that carries a class without failing (`lib/activity.ts:146-152`).
  6. Else `Run ended <age>`, which covers a clean run, a run refused before it started and a parked run whose ask is answered. The line says `Run` and not `Last run`, because with a two-digit age the longer form is 30 columns and the sidebar holds 29.
- Rules 5 and 6 give the age on the second line, and the first line ends empty. So an age at the end of the first line always belongs to an open item or to a bot at work.
- **The limit outside Activity.** The app reads Activity only while the Activity tab is open (`refresh` in `src/state.rs`), and no row adds a read. Half a minute after the operator leaves Activity no sidebar line says a bot is working, even when one is. Every line then comes from the Inbox and status reads, which run on every tab, and rules 5 and 6 are worded in the past with their age, so no line is a claim about now that the app cannot hold. M02 to M06, M11, M12, M24, M26, M27 and M34 draw that state, M01 the fresh one.
- The text beside the list is the selected row's bot page with no border: the tile, the name and the now line on one line, then the ask with its words, then the run facts as one muted block, then that bot's Activity and Upcoming rows from the Activity read already made. Each of the two has its muted heading with its count (`Activity 1`, `Upcoming 1`) and its rows two columns in, `✓ Done · 7d ago` and `↻ every 6h`. A heading without rows is not drawn.
- The facts of an Activity row are two lines: `asked 7d ago · 25 Nov 21:12` on a needs-you row and the state word with its age and date on any other (`scheduled · 6d ago · 26 Nov 00:15 · every 6h`), then `by ada · skilled-scratch/hello`. An actor that is missing draws nothing.
- Run ids and item ids leave the resting text. No action of the screen asks for one: the prompt answers the item it opened and the command menu names a bot. What a user would copy one for is the CLI (`bots answer <item-id>`, `bots skill propose <run-id>`), and it still shows there: `bots inbox` prints the item id on each line, `bots runs --json` and `bots activity --json` hold the run id and `bots chat <id> --transcript --json` the run of a reply. The one place the screen offers an action with a value in it, the `Re-run:` line of a failed answer, keeps its whole command. 004's `d` panel may hold the ids as its last quiet line.
- The now line on Activity takes the first that applies: `● 1 needs you` or `● N need you` while the bot has an open Inbox item, `◑ Working` while sidebar rule 2 holds, the word of sidebar rule 3, `Idle` while the last good Activity read is under 30 s old, else the sidebar's own line. No frame draws `Idle`, because every selected bot in the set has an open item.
- An empty, loading, error or filter-miss pane draws no detail. Its title is bold where the first row would stand and its sentence muted under it, with no glyph and no centring (CC-15). Below sidebar width the empty Activity tab draws the bots list under the sentence (OX-07) in the sidebar's own two-line form while every bot fits, else one line each without a tile, then `N more`.
- Chat is one column at every width (section 10). From 80 columns and 20 body rows its transcript starts at the top of the pane with the composer at the bottom, which is how Claude Code's own screen stands (CC-15, live) and an ordinary top-anchored scroll container as in Orca (src/renderer/src/components/native-chat/NativeChatTranscriptViewport.tsx:59). It scrolls once the transcript is taller than the pane. Below that size it stays at the bottom, so the newest reply is above the keyboard on a phone (P7).
- What the chat's side column held has one place each: bot, message count and file in the caption (file from 100 columns), the bot a message goes to in the composer's rule, the last reply's run in the CLI only (above), the sending state in the working line, an unanswered turn in its own metadata (`no reply yet`), the open ask above the composer, the last run in the sidebar. `d` opens the same fields as a docked panel once 004 builds it, so nothing is lost at any width.
- First run is plain lines from the top left: title, the checks, the next command nested under its check with `⎿`, the app's line `bots setup sets up this repository and its first bot.` and the four tabs with what fills each one. Under 20 body rows the tab lines are dropped (M07).
- Approval, question, command menu and help dock to the bottom of the main pane under one bold rule, as tall as their content, with a blank row under them from 20 body rows. The body behind them keeps its weight and loses its `❯` (P10).

#### The sidebar decision

Tried in mockups at 140: M01 with the sidebar, M33 without it.

- For: it is the shape a reader knows Orca by. It answers "which bot needs me" on every tab, though "which bot works" only on Activity. Its data comes from the status and Inbox reads the app makes on every tab, so it adds no read. It takes no focus, so the key map is untouched. It fills the rows that stood empty at 140x40. Claude Code has no such column, and the operator asked for Orca's, so it stays. The frames pinned at 120x40 do not move.
- Against: 31 columns less for the list and the detail text, which still hold 48 and 55. It repeats the Inbox's newest question, which the list shows too. `lastRun` fields of the status payload must be parsed in `model.rs`, though no new read is made.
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
- The rule row is muted `─` with `━` in bold under the active label, and `┯` where that underline crosses the sidebar divider.
- Narrow fitting, in order: drop the right side, collapse each inactive tab to its digit, drop the brand, move a flag that still does not fit to the status row. At 46 columns the bar reads ` 1 Activity  2  3  4`, with the bot count kept while it fits.

---

## 8. FOOTER AND KEY HINTS

### Current
- Before 05 and 66 to 73: two footer lines in one weight (footer.rs:76 `key_line`). The banner, the status row and the footer stack four lines of equal weight.

### Target
- Orca's landing list draws the verb muted beside its key (src/renderer/src/components/onboarding/landing/landing-layout.tsx:36-55).

### Change
- Labels, lines and priority are unchanged. Both lines draw muted whole, one weight, as Claude Code's hint line does (CC-10). The key and its verb stay apart by their order and the ` · ` between pairs.
- The banner joins the status row. Priority: 1 the exit hint, 2 a failure line with `✗` and its words in text, 3 a warning flag the top bar could not hold, 4 the slot of 002's toast, 5 the working text with the notice right-aligned. The working text reads `1 working · read 4s ago` while the last good Activity read is under 30 s old, else, and with nothing working, `Activity read 2m ago`, and nothing before the first read. It drops before the notice shortens. The notice reads `● 2 need you · Alt+2 → inbox` in Orca's words (`bots.panel.needYou`, src/shared/bots/bot-row-line.ts:214-218), its dot in the attention hue and its words in text. It shortens to `● 2 need you · Alt+2`, then `● 2 need you`. It is hidden on the Inbox tab, while a docked panel is open and wherever the sidebar is drawn, because the sidebar and the Inbox tab's count already say it.
- Fewer labels is OX-13, a key-map change. It waits for 020.001 and is not drawn here.

---

## 9. COLOUR, BORDERS AND FRAMING

### Current
- Before 05: the selected row is reverse video that stops where its text stops, quiet states in blue and magenta (blue 1.77:1 on dark).
- Before 40, 41, 53 and 56: square boxes on overlays, the rest unframed, one weight for headings and rows.

### Target
- Orca: monochrome and quiet, colour only for state (docs/STYLEGUIDE.md:5), an orange dot for needs you, a half ring for working, muted headings with a count (src/renderer/src/components/bots/ActivitySection.tsx:30-50).

### Change
- Palette per section 3, glyphs per section 4. No reverse video anywhere, and no box anywhere.
- Selection: bold `❯` at the row's first column and the row's name in bold.
- Group headings muted with their count, rows in text, ages muted at the row's right end. A second muted line only on a needs-you row (mobile/src/bots/items/MobileBotItemRow.tsx:64-70).
- A panel is a bold rule across its pane and its text under it. The composer is two muted rules that never change, and only its `❯` turns bold while typing, so nothing moves when the keys change hands (CC-09).

---

## 10. SCREEN BY SCREEN

| Screen | Change |
|--------|--------|
| Activity (M01, M09, M25, M35) | Caption in counts without the tab's name, `2 need you · 1 working · 1 failed`. Group headings muted. Row: focus, marker, bot, age at the right end, and the ask under a needs-you row. The detail text is the bot page (M25 shows upcoming work) |
| Inbox (M02, M03) | Groups `Permission needed`, `Waiting for you` and `Expired`. The question is the row, its bot muted under it with no tile. Detail: the bot with `Wants your approval` or `Waiting for your answer`, the question bold, numbered options, `asked 7d ago · 25 Nov 21:12` and `expires in 20h · 3 Dec 18:00` as one muted block (`expired 6d ago` once it has passed), `Enter answers it.` (OX-01). The kind word draws only when it is neither a decision nor a choice, because the first line already says those. |
| Routines (M04) | Four lines per routine, the start at the first line's right end, the name bold only when selected: `tell · until the digest is sent`, `next in 2h · 3 Dec 00:15` (`due 1d ago` once it has passed), `enabled · last run completed`. The condition draws without quotes. Detail: what it does in text, then `last run` with its age and time and `last fire` with its slot and its lateness word, each muted. The condition, `next` and the switch stand in the row only. A streak of two or more reads `last 3 runs failed` in place of `last run failed`, a missed slot `1 slot missed`, a lateness word `on time`, `late` or `caught up`. Missed slots and the met condition draw only when they hold something. The detail beside the list and the dock leave out every line the selected row already shows, so they hold the description, the last run with its age and the last fire (DV-45). |
| Chat, operator turn (M05, M54) | `❯ ` and the text on the band, the band as wide as the text and one cell, further lines two columns in on a band of the longest line. `ada → hello · 7d ago` muted on the next line, two columns in, at every width. A turn's facts give an age only, never a clock time or a date, today's turns too: `now`, `4m ago`, `7d ago` (DV-43, M16, M26). The age is dropped when the line would not fit. `no reply yet` joins it as today. Nothing floats beside the band. No right alignment, no bubble, no border (CC-01) |
| Chat, reply (M05, M54) | `• ` and the text in the default colour, two column hang, at most 100 columns of text. One muted line under it, `hello · 7d ago`, with no run id. `✗` in the failed hue for a text that begins `failed: ` and `●` for `needs you: `, as today. One blank line between turns (CC-02 to CC-05) |
| Chat, lists and code (M54) | A list item and a code line hang under the reply's text column, code two columns further in with a blank line around it, no box and no fill. 005's TX-04 and TX-19 draw their styles inside these columns (CC-16) |
| Chat, working (M26) | One line where the reply will stand: `◑` in the working hue and `hello is working… 0s` muted (CC-06) |
| Chat, notices and errors | One muted line in the same column, the load error with `✗` and its words in text (CC-07) |
| Composer (M05, M12, M19) | A muted rule, the line, a muted rule. The bot it goes to sits at the right end inside the top rule, `─ hello ──`. `❯ Enter to type` muted at rest. While typing `❯` is bold, the caret stands in the row and `Enter sends` is muted one cell after it. The hidden row counts of today sit inside the rules. Under 8 body rows the composer is one bare row with no rules and no label, in landscape (M46) and at the floor (M16) (CC-09) |
| Folded ask (M05) | One line above the composer, `● hello asks: Ship the release? · Alt+2 → inbox`, kept from Orca (OX-12). It draws from 28 body rows and only where the status row does not hold the notice, that is beside the sidebar (DV-46). Elsewhere the status row's notice and the Inbox count say it, on the phone too (M19, M40, M46, M52). It never draws under 132 columns, so its long form always fits |
| Approval and question (M06, M24, M34) | Bold rule, then `Permission needed` or `Question` in bold with `hello · 7d ago` muted on the same line (the state word draws only when it is not `open`) wherever they fit, at 44 columns too (M41, M53), a blank row, the question in text, a blank row, the numbered replies with `❯` and bold on the chosen one. The status line draws only when it says more than `ready`. The grant's confirming question and its facts stand under the replies (CC-11, CC-12). The grant's facts name the kind and the rung that made the bot ask, one phrase a rung: `asks because of its kind` (kind), `asks because of a rule` (rule), `asks after an auto-review` (auto-review), `asks because it is extra vigilant` (extra-vigilant) and `asks because its bot always asks` (bot), as in `post · asks because of its kind`. Its expiry is local, `until 22:20`. The panel opens with no chosen reply, as the app does today (section 11.3). A panel that does not fit drops its title first, and its facts then follow the question on one line (M47, seven body rows). Under 6 body rows the rule and the blank rows go as well (M30). A panel that still does not fit pages with the existing `↓N`, as today |
| Command menu (M13), help (M17) | The menu: bold rule, `Commands` with the count at the right, the filter line, entries in two columns. Help: bold rule, section names bold, keys in three plain columns of one weight (CC-13, CC-14) |
| Empty (M08, M11, M27, M28) | Title and sentence where the first row would stand. `No items yet`, `Nothing needs you` (src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15) |
| First run (M07) | Title `Your AI teammate` (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57), then section 6's plain lines. M29 is the version 2 card with one mascot, declined by the operator and kept as a record |
| Loading, error, stale, filter (M20 to M23, M31) | `Loading activity…`, a title and the error, `stale 2m` in bold in place of the counts, `Nothing matches <text>.` |
| 24x8 floor (M10, M16, M30) | Three body rows, so the selected row, its ask and the next row show, or the newest reply and the bare composer row, or the bare question |
| Phone (M37 to M53) | Section 11 |
| Too small | Unchanged |

Words taken from Orca: `N need you`, `1 needs you`, `N working`, `Permission needed`, `Waiting for you`, `Waiting for your answer`, `Wants your approval`, `Nothing needs you`, `No items yet`, `Your AI teammate`, `Idle` (the card's now line on Activity, where the read is fresh), `Loading activity…`, `Needs you`, `Activity`, `Upcoming`. Left out: OX-15's reordering and day words (behaviour), OX-19's unseen mark (new state), washes behind rows (colour carries no meaning here). OX-06's guard on approve is built in VR-10, folded in by the operator (Q082, section 11.3).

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
| Tap, drag | A tap on an http link or on a file path as written opens it first. The redesign draws no path in a caption or a facts line (DV-44), so only a path inside a turn's text is such a cell. Elsewhere, without mouse mode, a tap opens the keyboard, and a drag on the alternate screen sends up to 32 arrow keys. With mouse mode a tap sends a press and a release at its cell | mobile/src/terminal/document/surface-input/surface-tap.ts:31-63, mouse-input-encoding.ts:202-221 and 130-142 |
| Typing | Each change is sent at once, as backspaces plus new text. Return sends `CR`. Dashes `U+2013` and `U+2014` become `--`. Autocorrect is off. Paste is bracketed when the app asks for it, and the app does | mobile/src/terminal/live-input/terminal-live-preedit-mirror.ts:94-96, use-terminal-live-input-commit.ts:308-313, terminal-text-input-normalization.ts:1-6, use-mobile-terminal-paste.ts:29-36 |
| Focus, OSC | The phone's xterm textarea is inert, so no focus report is expected from it (read, not observed). It registers one OSC content handler, 52, and answers an OSC 7501 status query the way desktop does (mobile/src/terminal/document/engine/query-reply.ts:69-79, terminal-init.ts:57). OSC 8 links open on tap | mobile/src/terminal/document/engine/query-reply.ts:47-57, osc52-clipboard-bridge.ts:11-12, mobile/src/terminal/document/surface-input/surface-tap.ts:22-30 |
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

- Portrait (M37 to M42): the top bar collapses, the list takes the body and four lines of the selected row dock under one rule above the status row. The approval docks at the bottom with each reply on its own row. Chat keeps its turns in the full width, the open ask and the composer at the bottom.
- Portrait with the keyboard open (M49 to M53): the bottom 16 rows hold the selected row's detail, or the whole approval, or the composer with the open ask and the newest reply, and the status row and both footer rows. The tab bar is out of view, and the first line of the detail names the bot.
- Landscape (M43 to M48): seven body rows, no detail, the composer in one bare row (under 8 body rows) and the approval over the body without its title.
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

Named for 020.001, not made here. T007 carries the first four items below and OX-13 into that child's spec. The fifth, the approve guard, is built in VR-10 by the operator's answer Q082, and 020.001 reads it as already made, as a note and not a row:

- A tab switch on `Tab` and `Shift+Tab` (or `→` and `←`) in the list contexts, so it is `More` and one key. `Tab` is free in the key map today.
- Label priority at 46 columns: `Enter open` and `Enter type` are dropped before `[ ] cycle`, though Enter is the phone's main key. The labels `n deny` and `y approve once` are dropped while `t type` stays, so the replies must be read from the card.
- In the composer a drag on the screen sends arrows, which walk the message history. A guard needs a key-map rule.
- A prompt opens with no chosen reply: the list's cursor is none until the first arrow, and `Enter` does nothing before it (`overlay_view.cursor` in `src/state.rs`). Opening on the first reply, as Claude Code's list does, makes a first `Enter` approve and the first `↓` land on the second reply. That is a change of what two keys do, so 020.001 decides it and M06, M41, M47 and M53 draw the app's own state.
- The approve key `y` acts whatever the panel shows, while a numbered pick checks that its row is shown (`src/state.rs`, the `ApproveOnce` arm). The operator folded OX-06's guard into VR-10 (Q082, DV-42): `y` approves only when the approval panel shows the ask, that is when the last line of the question is in view. Before that `y` sends nothing and the status line reads `read the ask first`. The key stays `y`, `keys.rs` is not edited and deny stays open.

### 11.4 Mouse mode, weighed and left out

Turning on click reporting would make a tap select a row and press a reply, and a drag send wheel reports. It costs the tap that opens the soft keyboard, Orca's swipe to its own sidebar (surface-sidebar-swipe.ts:51-61), text selection by drag in every desktop terminal and a second input path to test. Arrow keys and Enter already reach every row and reply in one tap each. It stays out unless the operator approves it, and it is recorded as a decision for the operator. 020.004's TX-26 already plans an opt-in `--mouse` flag that selects a tab or a row by click. This design neither builds nor blocks it, and the flag carries the same cost on the phone.

### 11.5 What only a real phone can show

The cell size, the fallback font's drawing of `● ◑ ◌ ⊘ ❯ ▌ • ⎿`, the rows left above the keyboard, the feel of the taps and the redraw after a reconnect. Task T021 is an operator step with that list.

---

## 12. CONSTRAINT CHECK

| Constraint | How the design meets it |
|------------|-------------------------|
| No new dependency (PD-3) | Dim, bold and RGB colours are ratatui 0.30's. `Cargo.toml` does not change |
| No key change | `keys.rs` is not edited. Labels, lines and priority stay. One operator amendment (Q082): VR-10's approve guard changes what `y` does, in `src/state.rs` only |
| No read the app does not make | The sidebar and the bot page read the status, Inbox and Activity payloads already fetched. `lastRun` is already in the status payload |
| `NO_COLOR`, non-tty, `TERM=dumb` | P2. M14, M57 |
| `--ascii` | Every new glyph has a stand-in (section 4). M15 |
| Widths 24, 46, 92, 100, 120, 132, 140 and the 24x8 floor | Section 5. M09, M10, M16, M30, M35, M37 to M53, M56 |
| Dark and light contrast | Section 3, M18 |
| Compatible with 005's `--theme` | The same `Colors` fields. 005's `light` must not put blue on a quiet state, nor magenta on `needs_you`, which would undo the orange dot. PD-5 gives both today and T007 carries the amendment. 005's `light` gives the operator's band its light pair (section 3) |
| Licence | Orca is MIT, Copyright (c) 2026 Lovecast Inc., at the pin. A row that lifts a part needs the Orca section in `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, and VR-01, the first lifting row, writes it. Not lifted: the name Orca, its logo, third-party icons and fonts, vendored packages, and any surface that hands work from bot to bot or starts a run from the screen. Mascots: none is lifted, because the operator declined M29 on 2026-12-02 |

---

## 13. FIT WITH 020.002 TO 020.007

| Child | Row | How it lands in the new look |
|-------|-----|------------------------------|
| 002 | TX-07 spinner, TX-08 toast, TX-23 non-tty | The frames replace `◑` in the marker column, the toast takes status priority 4, P2 covers a frame with no SGR |
| 004 | TX-03 detail at any width | Where no detail is drawn `d` opens it as a docked panel, Chat included at every width, and where one is drawn, from 100 columns on a list tab, it does nothing. 004 and PD-6 say 120, so T007 carries the new wording |
| 004 | TX-09, TX-14, TX-20 | Help rows and menu entries keep the key and verb styling |
| 005 | TX-04, TX-17, TX-19 | Markdown renders inside the reply's text column, themes vary section 3 and the band pair, and `light` gives the band its light pair (M58) |
| 006 | TX-16, TX-18, TX-22 | The search line uses the status row, the viewer the full body, the sticky row the muted style |
| 007 | TX-06, TX-28 | The queued line and the file list sit above the composer, where the folded ask sits |

---

## 14. DESIGN DECISIONS

| ID | Decision | Why |
|----|----------|-----|
| DV-01 | One top bar instead of a title row and a tab row | Saves a row and reads as one place to look |
| DV-02 | The rule row carries the active tab underline `━` in bold | The active mark must survive no colour, and Orca marks it with a foreground line |
| DV-03 | The banner joins the status row in Orca's words and is hidden where the sidebar is drawn | Removes a band and two repeats of the tab's count |
| DV-04 | Five chrome rows, body `rows - 5` | The 24x8 floor shows a list row |
| DV-05 | Bold `❯`, no reverse video anywhere, a monochrome accent | Orca's identity is monochrome, and a bar that stops at the text looks broken |
| DV-06 | Three hues on glyphs only: two of Orca's light-palette phone values and its amber darkened by about 6 percent | They clear 3:1 on dark and light, and the amber reads as yellow on dark where Orca's light value is brown |
| DV-07 | Done is muted | No Orca green clears 3:1 on both backgrounds |
| DV-08 | A bots sidebar from 132 columns, not focusable, a last result worded in the past with its age | Section 6 |
| DV-09 | The text beside the list is the bot page, from 100 columns, with no border | Orca's content and order, from reads already made, in Claude Code's plain form |
| DV-10 | Status shapes of Orca, with `◑` for working | The right half is filled in Orca |
| DV-11 | Group headings muted, rows in text, ages at the row's end. A list that would not fit drops its blank rows, and no heading stands last without a row | The row is the content in Orca, and one rhythm (P9) |
| DV-12 | Inbox grouped Permission needed, Waiting for you, Expired | Approvals first, then questions |
| DV-13 | The question first in the detail and in the panel | Orca's approval card, Claude Code's prompt order (CC-11) |
| DV-14 | Transient panels dock to the bottom under a bold rule, and the body behind keeps its weight without its `❯` | The answered item stays in view, the phone's bottom stays visible and Claude Code dims nothing behind a prompt |
| DV-15 | Both footer lines muted whole | Claude Code's hint line is one weight (CC-10), and two weights per pair read as noise |
| DV-16 | 1-column margins, left only on the footer | The approved 80-column lines fit whole |
| DV-17 | The operator's turn is a band behind its text, the reply plain, the transcript from the top on a desktop | Claude Code's conversation (CC-01, CC-02, CC-15) in place of Orca's bubble |
| DV-18 | The open ask sits above the composer | Orca's prompt strip |
| DV-19 | Empty states and first run are plain lines from the top left, in Orca's words | A centred island in a wide terminal floats, and Claude Code's start screen stands at the top left (CC-15) |
| DV-20 | Initial tile on sky blue in the sidebar, the compact bots list and the detail's first line only, `[H]` without colour | Orca's avatar without a picture, where Orca's own picture stands. A tile on every row and panel repeated one colour up to seven times |
| DV-21 | Tier rule by `COLORTERM`, then `TERM` | A pinned hue only where the terminal can draw it |
| DV-22 | Four lines under a rule dock above the status row under 100 columns | On the phone the selected row stays in view when the keyboard hides the top |
| DV-23 | The app does not detect the keyboard | No event is sent, so nothing to react to |
| DV-24 | Mouse mode stays out | Section 11.4 |
| DV-25 | No mascot. M29 is kept as a declined record | The operator answered "Leave it out (Recommended)" on 2026-12-02 (OX-20) |
| DV-26 | Mockups render in the tier the build draws, RGB | The after set on the harness shows the indexed tier, which M32 shows |
| DV-27 | Every image in SF Mono Medium 15 at line height 1, by a renderer this unit owns | The operator's terminal. 020.008's renderer and set stay valid |
| DV-28 | The operator's band is a pair of colours, dropped below 256 colours | It must be readable on dark and light with no colour query |
| DV-29 | `•` marks a finished reply, and the bot and time follow the text as one muted line | Claude Code's mark and its line after a turn (CC-02, CC-05). `●` is taken by needs you and `⏺` may be two cells wide |
| DV-30 | Chat is one column at every width | Claude Code's conversation, and thirteen label rows beside it repeated the caption, the sidebar and the ask |
| DV-31 | Rules only, no box | P5. Boxes of different widths were the first cause of the drawn-by-hand look |
| DV-32 | Bold has one job per line | P8 |
| DV-33 | One bold `❯`, at the place the keys act on, and a muted one on a turn's band | P10, so the place the keys act on is never in doubt |
| DV-34 | No caption repeats its tab's name | The active tab says it, and the 24x8 floor gains a list row |
| DV-35 | Detail facts are muted lines joined by ` · `, not a label column | Claude Code's metadata (CC-05). Values that are missing or zero draw nothing |
| DV-36 | Times are relative first, then a short local date and time. The zone comes from `libc::localtime_r`, already a dependency, per instant | P11. The app draws UTC today and a raw ISO stamp is a machine value |
| DV-37 | Run and item ids leave the resting text | No screen action needs one, and the CLI still prints them (section 6) |
| DV-38 | Muted is `#808080` where the tier holds it | Secondary text rises from 3.02 to 3.78 on light and from 3.83 to 4.22 on dark |
| DV-39 | The turn's facts stand under the turn at every width | Nothing floats beside the band |
| DV-40 | The dark band pair stays in `system`, the light pair waits for 005 | Section 3 |
| DV-41 | Blank rows between groups stay as far as they fit, from the top | A dropped blank row with empty rows under the list reads as a mistake |
| DV-42 | The approve guard of OX-06: folded into VR-10 by operator answer Q082 | The operator chose "Approve, fold guard in" on 2026-12-03. `y` then carries the guard a numbered pick already has (section 11.3) |
| DV-43 | A chat turn's facts give an age only, today's turns too (`now`, `4m ago`). No clock time and no date. The age is dropped when the line would not fit | The date repeated on every turn, and Claude Code's conversation shows no time on a turn |
| DV-44 | No file path or identity path in a caption or a facts line | They are machine values the operator does not act on |
| DV-45 | The Routines detail leaves out every line its selected row already shows | A line repeated beside itself reads as a mistake |
| DV-46 | The folded ask draws only where the status row does not hold the notice | One place says the ask, so the phone does not show it twice |

---

## 15. MOCKUPS

All 58 frames are in `F/design/mockups/frames.md`. `build.py` turns each into `.ans`, `.txt` and `.png` through `render_sfmono.py`, and `compare.html` puts the app today on the left, the target in the middle and the matching Orca screen and the Claude Code shape in words on the right, with their sources. No screenshot of either is embedded. A frame's PNG is its columns times 18 by its rows times 36 pixels. Ages are drawn at 2 December 21:20 with the zone UTC, the clock of the before shots. M34's grant is drawn from that hour, and M26's newest turn, sent at 21:20, reads `now`. The fixtures' next fires, last runs and open expiries had passed by then. M04, M39, M45, M51 and M56 draw the routine times two days later, at the same clock time, and M02, M03, M31, M38 and M50 draw the expiry at 3 December 18:00. M56 gives the sidebar the routine's own last run, because the two fixtures disagree. M29 is marked declined and M33 weighed. A phone frame at 46x16 shows the 16 rows left above the keyboard. M55 shows the light terminal as this unit draws it and M58 the pair that waits for 005.

| ID | Name | Size | Before | Shows |
|----|------|------|--------|-------|
| M01 | activity-rows | 140x40 | 05-activity-rows | Activity with rows at 140x40: the bots sidebar, the list with the ask under its row and the bot page of the selected row as plain text beside it, with no box. |
| M02 | inbox-rows | 140x40 | 10-inbox-rows | Inbox with rows at 140x40: approvals first, then questions, then expired, with the whole question in the detail text and no tile in the rows. |
| M03 | inbox-detail | 140x40 | 59-detail-wide | Inbox detail at 140x40: the choice item is selected, so the detail shows its numbered options in text, then when it was asked and when it expires. |
| M04 | routines-rows | 140x40 | 15-routines-rows | Routines with rows at 140x40: four lines a routine and the selected one as text, its schedule facts in one muted block that leaves out every value that is missing or zero. |
| M05 | chat-reply | 140x40 | 27-chat-rows | Chat with a reply at 140x40: one column. The operator turn is a band behind its text, the reply plain text after its mark, the facts of each turn one muted line under it, two columns in, and the composer between its two rules. |
| M06 | overlay-approval | 140x40 | 40-overlay-approval | Approval at 140x40: a rule across the main pane, the title and its facts on one line, the question and the numbered replies under it. No box, and the body behind it keeps its own weight while its selection mark is gone, because the panel holds the keys. |
| M07 | first-run | 140x40 | 16-first-run | First run at 140x40: plain lines from the top left, the next command under the line it belongs to and the four tabs with what fills each one. No card and no centring. |
| M08 | activity-empty | 140x40 | 04-activity-empty | Empty Activity at 140x40: the bold title and two muted lines where the first row would stand, beside the sidebar that still names every bot. |
| M09 | narrow-100 | 100x30 | 74-narrow | Activity at 100x30: no sidebar, the list in 49 columns with as many blank rows between groups as fit, from the top, and the bot page of the selected row as text beside it. |
| M10 | floor-24x8 | 24x8 | 77-tight-activity | The 24x8 floor: the top bar collapses to digits, two Activity rows and the ask of the selected one show, because no caption row repeats the tab name. |
| M11 | inbox-empty | 140x40 | 09-inbox-empty | Empty Inbox at 140x40: the tab carries no count and the all clear line stands where the first row would. Activity is not the open tab, so every sidebar line is a last result with its age. |
| M12 | chat-typing | 140x40 | 32-chat-typing | Chat while typing at 140x40: the composer mark bold, the caret in the empty row and the placeholder one cell after it. The rules do not change, so nothing jumps. |
| M13 | command-menu | 140x40 | 53-palette-filter | Command menu at 140x40: a rule, the filter line and its one entry in two columns, with no frame. |
| M14 | no-color | 140x40 | 81-no-color | Activity at 140x40 in the monochrome look: every mark and the tile draw in bold text, with no colour. |
| M15 | ascii | 140x40 | 83-ascii-activity | Activity at 140x40 in the monochrome ASCII look: every glyph has an ASCII stand-in, so the marks read ! * o + - x r and the rules read - and \|. |
| M16 | floor-24x8-chat | 24x8 | 80-tight-chat | Chat at the 24x8 floor: the newest line clipped, its metadata and the bare composer row. |
| M17 | help-panel | 140x40 | 56-help-panel | Help panel at 140x40: a rule, then the context name and the command menu name in bold with their keys in three plain columns of one weight. The rule and the footer say it is a panel, so it carries no title. |
| M18 | light-terminal | 140x40 | 05-activity-rows | Activity at 140x40 on a light terminal: the same frame drawn for a light background. |
| M19 | chat-typing-80x24 | 80x24 | none | Chat while typing at 80x24: the same column at 78 columns, the newest reply above the composer. |
| M20 | failure-line | 140x40 | 62-status-failure-line | Failure line at 140x40: the mark in the failed hue, its words in text and the failed flag at the right of the top bar. |
| M21 | warning-flag | 140x40 | 20-header-listener-down | Warning flag at 140x40: the listener flag takes the right of the top bar. |
| M22 | stale | 140x40 | 03-activity-stale | Stale at 140x40: the stale word in bold in place of the counts, the rows kept and the failure line under them. |
| M23 | loading | 140x40 | 01-activity-loading | Loading at 140x40: the loading line where the first row will stand and the command muted. No Activity read has landed yet, so the status row gives no working count and the sidebar no working line. |
| M24 | overlay-selected | 140x40 | 41-overlay-question | Question overlay at 140x40: the first option is selected, so the only mark on the screen stands before it. |
| M25 | bot-page | 140x40 | 05-activity-rows | The bot page of digest at 140x40: the Scheduled row selected in the list and digest marked in the sidebar. The detail gives its ask, its run facts in one muted block and its upcoming routine under a heading. |
| M26 | chat-working | 140x40 | 34-chat-working | Chat while a reply is working at 140x40: one working line where the reply will stand, with the bot, the word and the time. The composer stays open, so the footer drops Enter send while the reply is out. |
| M27 | routines-empty | 140x40 | 14-routines-empty | Empty Routines at 140x40: the title and the two lines that say what a routine is, where the first row would stand. |
| M28 | activity-empty-100 | 100x30 | none | Empty Activity at 100x30: the same lines and every bot of the compact bots block under them, since all four fit. |
| M29 | first-run-mascot | 140x40 | 16-first-run | DECLINED: the first-run card of version 2 with the A1 mascot at its right. The operator left the mascot out on 2026-12-02, so this frame is a record of version 2 and nothing builds it. |
| M30 | floor-24x8-approval | 24x8 | none | Approval at the 24x8 floor: under 6 body rows the panel drops its rule, its title and its blank rows so that the question and the replies show. |
| M31 | inbox-100 | 100x30 | none | Inbox at 100x30: no sidebar, the list in 49 columns with the approval selected and its detail text beside it. |
| M32 | colour-256 | 140x40 | 05-activity-rows | Activity at 140x40 in the 256-colour look: the state marks and the tile use the 256-colour tier. |
| M33 | no-sidebar | 140x40 | 05-activity-rows | WEIGHED: the list and the detail text without a sidebar at 140x40, the list at 76 columns. The layout was weighed against the sidebar and not chosen. |
| M34 | overlay-grant | 140x40 | 47-overlay-grant-confirm | Grant confirmation at 140x40: the second reply is selected, the grant and the confirming question stand under the replies and the last line says that nothing is written yet. |
| M35 | wide-120 | 120x40 | none | Activity at 120x40: no sidebar, the list at 59 columns and the detail text beside it, with the bot count at the right of the top bar. |
| M36 | colour-16 | 140x40 | 05-activity-rows | Activity at 140x40 in the 16-colour look: the marks use yellow and red and the tile falls back to bold text. |
| M37 | phone-activity | 46x36 | none | Phone portrait at 46x36: the list with as many blank rows between groups as fit, from the top, then the selected row as four lines of text under one rule above the status row. |
| M38 | phone-inbox | 46x36 | none | Phone portrait at 46x36: the Inbox with the selected ask repeated under the rule. |
| M39 | phone-routines | 46x36 | none | Phone portrait at 46x36: the routines with the selected one under the rule. |
| M40 | phone-chat | 46x36 | none | Phone portrait at 46x36: the conversation in the full width, the composer between its rules, and the ask in the status row. |
| M41 | phone-approval | 46x36 | none | Phone portrait at 46x36: the approval under one rule at the bottom, its title and facts on one line and every reply on its own row. |
| M42 | phone-empty | 46x36 | none | Phone portrait at 46x36: the empty Activity tab. |
| M43 | phone-wide-activity | 92x12 | none | Phone landscape at 92x12: seven body rows and no detail. |
| M44 | phone-wide-inbox | 92x12 | none | Phone landscape at 92x12: the Inbox without a detail. |
| M45 | phone-wide-routines | 92x12 | none | Phone landscape at 92x12: the first routine in full and two lines of the second under it. |
| M46 | phone-wide-chat | 92x12 | none | Phone landscape at 92x12: the newest turn and, under 8 body rows, a composer of one bare row. |
| M47 | phone-wide-approval | 92x12 | none | Phone landscape at 92x12: the approval drops its title before anything else, so its facts stand after the question and every reply shows. |
| M48 | phone-wide-empty | 92x12 | none | Phone landscape at 92x12: the empty Activity tab. |
| M49 | keyboard-activity | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The selected row stays in view under its rule. |
| M50 | keyboard-inbox | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The selected ask stays in view under its rule. |
| M51 | keyboard-routines | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The selected routine stays in view under its rule. |
| M52 | keyboard-chat | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The composer, the status notice and the newest reply stay in view. |
| M53 | keyboard-approval | 46x16 | none | Phone portrait with the soft keyboard open: the bottom 16 of 36 rows. The question and every reply stay in view. |
| M54 | chat-long | 140x40 | 27-chat-rows | A longer chat at 140x40: a list and a code line hang under the reply, a failed turn carries its mark and its word, and one blank line separates every turn. |
| M55 | chat-light | 140x40 | 27-chat-rows | The same chat on a light terminal as this unit draws it: the band keeps its dark pair, readable and loud, because the app cannot know the background. M58 shows the pair of 005. |
| M56 | routines-132 | 132x40 | none | Routines at 132x40, the narrowest width with the sidebar: the list at 48 columns and the detail text at 47, with the routine that failed selected, so its missed slot shows. |
| M57 | chat-mono | 140x40 | 27-chat-rows | Chat at 140x40 in the monochrome look: no band, so the muted mark alone opens an operator turn and the dot a reply, and every meaning still reads. |
| M58 | chat-light-theme | 140x40 | 27-chat-rows | WAITS FOR 020.005: the same chat on a light terminal with the light pair the theme of 005 takes. This unit does not draw it, because the app cannot know the background until then. |

---

## 16. BUILD ROWS

The rows VR-01 to VR-19, their files, tests, breaks and after shots are the table of `spec.md` section 3, the one copy. Order: VR-01, then VR-02 with VR-03 and VR-04 as one wave, VR-05, VR-06, VR-07, VR-14, VR-08, VR-09, VR-10, VR-15, VR-16, VR-11, VR-12, VR-13, VR-17, VR-19. VR-18 (mascot) is declined and keeps its number so no other row moves. The Orca part a row lifts:

| Row | Lifted part, with its Orca path |
|-----|--------------------------------|
| VR-01 | The hue values (mobile/src/theme/mobile-theme.ts:165, 169 and 173), the status shapes (src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4) and the tile colour (src/shared/bots/bot-avatar-color.ts:6). Writes the Orca section of THIRD_PARTY_NOTICES.md |
| VR-03 | The active tab's foreground line (docs/reference/plugin-theme-tokens.md:56) |
| VR-04 | `N need you` and `1 needs you` (src/shared/bots/bot-row-line.ts:214-218) |
| VR-06 | Group heading with its count (src/renderer/src/components/bots/ActivitySection.tsx:30-50), the second line only on a needs-you row (mobile/src/bots/items/MobileBotItemRow.tsx:64-70), the Inbox groups in their order (src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3), `Permission needed` (src/renderer/src/components/bots/BotNeedsYouSection.tsx:120), `Waiting for you` (src/renderer/src/components/bots/BotChatOriginIcon.tsx:48, a chat label in Orca and the name of an Inbox group here), `N working` (src/shared/bots/bot-row-line.ts:220) |
| VR-07 | The bot page sections (src/renderer/src/components/bots/BotPanelHeader.tsx:54-85, src/renderer/src/components/bots/BotUpcomingSection.tsx:1-4), `Waiting for your answer` and `Wants your approval` (src/renderer/src/components/bots/BotHoverNeedsYou.tsx:26 and 48), `Idle` (src/renderer/src/components/bots/BotPanelHeader.tsx:69) |
| VR-08 | Empty list (src/renderer/src/components/bots/items/BotItemsSection.tsx:93-102), `No items yet` with its sentence (the same lines), `Nothing needs you` (src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15), `Your AI teammate` (src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39-57), `Loading activity…` (mobile/src/bots/MobileBotActivityTab.tsx:113), the list of what each tab holds beside its key (src/renderer/src/components/onboarding/landing/landing-layout.tsx:36-55) |
| VR-09 | Folded ask (mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19) |
| VR-10 | The order of the ask, the request and the replies as rows of one group (mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-44) |
| VR-14 | Sidebar row (src/renderer/src/components/bots/BotSidebarRow.tsx:21-58) |

Declined: VR-18 lifts nothing (operator, 2026-12-02). The Claude Code shapes of `research/claude-code-shapes.md` are screen shapes that were looked at, with no code, text, name or logo taken.

---

## 17. NOT IN THIS UNIT

- Fewer footer labels, a `Tab` key for tabs and any other key change: 020.001 (sections 8 and 11.3).
- Mouse mode (section 11.4).
- Pinned themes beyond section 3: 005's choice.
- Any new read, behaviour or data change.
- The mascot (VR-18, M29): declined by the operator on 2026-12-02, verbatim "Leave it out (Recommended)".

---

## 18. WHAT READ AS VIBECODED

Read from the version 2 PNGs at real size before version 3 was drawn. "Cause" is what a reader saw, "Fix" is where it went.

| Frame | Cause in version 2 | Fix in version 3 |
|-------|--------------------|------------------|
| M01, M09, M35 | A rounded box on the right with a title, a tile and three label groups beside a list with no box. Corners with gaps. `Needs you 1` in the box, the sidebar, the list, the caption and the status row | No box. The bot page is text, its facts one muted block. The status notice goes where the sidebar is. The caption loses the tab's name |
| M02, M03, M31 | A label column (`kind`, `asked`, `expires`, `item`) as loud as the question, a tile under every row | The question is the one bold line, the facts are muted lines joined by dots, no tile in the rows |
| M04, M39 | Eleven label rows in a box | What it does in text, the rest in four muted lines |
| M05, M12, M26 | Right-aligned boxes of four different widths, each with a title in its border, a boxed composer, a boxed column of thirteen label rows. Three centres of gravity and an empty middle | One column. Band, text, muted line, one blank line. The composer is two rules. The column's facts moved (section 6) |
| M06, M24, M34 | A wide box with a thick border holding four short lines, the whole body behind it greyed out, `status   ready` with nothing to say, `confirm` and `grant` as labels | A rule, a title line, the question, the replies. The body keeps its weight and loses its mark. `ready` is not drawn |
| M07 | A box floating in the middle of a wide empty screen with a second list under it | Plain lines from the top left, each next command hanging under its check |
| M08, M11, M27, M28, M42 | A glyph, a title and a sentence floating in the middle of the pane | Title and sentence where the first row would stand, the sidebar beside them |
| M13, M17 | Boxes with a title in the border and two weights in every key and verb pair | A rule, plain columns, one weight |
| Footer, all frames | Two lines with a bright key and a dim verb each, a third line above them with a bright count | Both lines muted whole, as one quiet hint |
| M10, M16 | One list row of three, because a caption repeated the tab's name | Two rows and the ask, or the reply with its metadata |
| M37 to M41, M49 to M53 | A six-row box for four rows of text at phone width, bubbles that wrap at 28 columns | Four lines under one rule, turns in the full 44 columns, a blank row above the status row |
| M43 to M48 | A box over a seven-row body | A rule and the replies |
| M18, M14, M15, M32, M36 | The same as M01, in its tiers | The same fixes. M55 is added for the band on light |
| All | Menlo in the images, where the operator's terminal draws SF Mono Medium | SF Mono Medium 15 at line height 1, rules drawn to the cell edge |

Read again from the version 3 PNGs by its Fable review, and fixed in the same frames:

| Frame | Cause in version 3 | Fix |
|-------|--------------------|-----|
| M01, M02, M04, M09, M31, M33, M35, M38, M39, M49 to M51 | ISO stamps, run ids and item ids in the detail text | P11, DV-36, DV-37 |
| M04, M39, M45 | `until met -`, `streak 0`, `missed 0`, one condition quoted in the list and bare in the detail | Empty and zero values draw nothing, no quotes |
| M01, M09, M25 | `✓ Done` and `↻ Every 6h` alone under the facts | A muted heading with its count |
| M05, M12, M19, M26, M46, M54, M55 | Facts beside each band, at a different column on each turn | One line under the turn (DV-39) |
| M09, M37 | No blank row between groups while rows stood empty under the list | DV-41 |
| M05, M19, M40, M52, M54 | A run id on the last reply | DV-37 |
| M06, M24, M34, M41, M47, M53 | `open` as a bare state word in the title's facts | Drawn only when it is not `open` |
| M04, M39, M56 | `streak 1`, `missed 1`, `catch-up` | Words: `last 3 runs failed`, `1 slot missed`, `caught up` |
| M37 to M39, M49 to M51 | No rule said which facts the four docked lines hold | Section 5 |
| M07, M08, M28, M42, M48 | `0 working` in the status row | `Activity read 0s ago` |
| M34 | `kind post · rung kind` and a UTC time | `post · asks because of its kind`, a local time |
| M41, M53 | The title and its facts on two lines though they fit one | One line |
| M45 | A blank row kept while the second routine was cut | The blank row goes first |
| M01 and every sidebar | `Last run failed` overflows the sidebar with a two-digit age | `Run failed` |
| M18, M55 | Secondary text at 3:1 on light | DV-38. The band on light waits for 005 (DV-40) |
| M06, M41, M47, M53 | No chosen reply | Named for 020.001 (section 11.3) |
| M05, M12, M16, M19, M26, M40, M46, M52, M54, M55, M57, M58 | A full date or a clock time on a turn | An age only (DV-43) |
| M01, M05, M09, M12 to M15, M17, M18, M20 to M22, M25, M26, M32, M33, M35, M36, M54, M55, M57, M58 | `conversations/hello.jsonl` in the chat caption and `skilled-scratch/hello` in the facts | No path (DV-44) |
| M04, M39, M51, M56 | The Routines detail repeated two lines of its row | DV-45 |
| M40, M52 | The ask twice on the phone, as the folded ask and as the status notice | DV-46 |

Empty space that stays, with its reason: a 140x40 screen with four short messages or two routines has more rows than content. Claude Code's own screen leaves the same space between the text and the input (CC-15, live). No filler is drawn.

---

## 19. ORCA PARTS KEPT AND REPLACED

| Part | Choice | Why |
|------|--------|-----|
| Bots sidebar, its rows, ages and the stripe | Kept | The operator asked for it, and it answers which bot needs a reply on every tab |
| Hue values, status shapes, words, group headings | Kept | They are Orca's language for bots, and Claude Code has none for them |
| Tab underline and top bar | Kept | Claude Code's settings tabs have no mark that survives without colour |
| Initial tile | Kept in the sidebar, the compact bots list and the bot page's first line, dropped elsewhere | DV-20 |
| Bot page content and order | Kept as text | DV-09, DV-35 |
| Folded ask above the composer | Kept | Claude Code has no such line, and a chat must show that its bot waits |
| Message bubble | Replaced by Claude Code's band (CC-01) | Plainly better in a terminal: no border, no width of its own, the text on one left edge |
| Reply plain under a header line | Replaced by mark, text and a muted line after it (CC-02, CC-05) | The text comes first |
| Chat's side card | Replaced by one column | DV-30 |
| Composer box | Replaced by two rules with a label in the top one (CC-09) | No box, and the reference has exactly this shape |
| Approval card | Replaced by Claude Code's prompt form (CC-11, CC-12), in Orca's words and order | Four short lines do not need a frame |
| Centred empty list and landing page | Replaced by lines at the top left, in Orca's words | DV-19 |
| Muted verb beside its key | Replaced by one muted weight (CC-10) | DV-15 |
| Muted body behind a panel | Replaced by a body at its own weight with no `❯` | DV-14 |

---

## 20. APPROVAL RECORD

`visual-spec.md` ends with this table.

| Field | Value |
|-------|-------|
| **Mockups** | `design/mockups/compare.html` |
| **Asked** | 2026-12-02, not approved: "Make sure all screenshots are recaptured and we first do 10 iters of deep review using luna max fast and swe 2 max cli devin and cli codex" |
| **Version 3 asked for** | 2026-12-02, verbatim: "Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded" |
| **Approved on** | 2026-12-03 at 06:03, "Approve, fold guard in": the approve guard of OX-06 is built in VR-10 (DV-42) |
| **Answer** | Q082 |
| **Approved** | Met |
