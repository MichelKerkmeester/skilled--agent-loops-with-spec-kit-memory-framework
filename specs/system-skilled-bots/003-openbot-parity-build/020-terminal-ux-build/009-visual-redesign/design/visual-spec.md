---
title: "Design: bots-ui visual redesign"
description: "The visual redesign of the bots-ui terminal app in the four areas the operator named: layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing, with the mockups that wait for the operator's approval."
trigger_phrases:
  - "bots ui visual redesign"
  - "terminal screen visual spec"
  - "bots ui mockups approval"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# bots-ui visual redesign

The operator said on 2026-12-02 that the terminal UI "looks pretty bad" and named four areas. This document is the design. The mockups in `design/mockups/` show it beside the before set of 020.008. Nothing is built until the approval record at the end reads Met.

A citation R:<n> is line <n> of `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`.

---

## 1. PURPOSE AND INPUTS

- Repository root (WT): `/Users/michelkerkmeester/worktrees/public/639-openbot-020-009-visual-redesign`
- Unit folder (F): `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`
- Base head of this design: `ce58a78e8d9`
- Before set (read only, owned by 020.008, not merged yet): `/Users/michelkerkmeester/worktrees/public/638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/emulated/`, run at head `211659f8ff2` (its `run-meta.txt`) and committed there as `40bcf40eb75`. After 020.008 merges, the same files sit at `../008-screen-captures/captures/before/emulated/` beside this folder.
- Renderer: `/Users/michelkerkmeester/worktrees/public/638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/scratch/capture/render.py`, run as `/usr/bin/python3 <that path> <in.ans> <out.png>`. It reads the caret from the `.txt` beside the `.ans` (last line `cursor X Y V`).
- Crate: `.skilled/crates/bots-tui` (CR). Survey: `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md` (R).

---

## 2. PRINCIPLES

| ID | Principle |
|----|-----------|
| P1 | One reading order on every screen: the active tab, then group headings, then rows, then captions. Weight and the muted style make that order, not colour. |
| P2 | Every meaning rides on a glyph or a word. Colour and weight only repeat it, so `NO_COLOR`, `TERM=dumb`, a stdout that is not a terminal and `--ascii` lose nothing. |
| P3 | A restrained palette: hue sits on glyphs, markers, rules and borders only. Every word is the terminal's own foreground, bold where it needs emphasis, or the muted style. Four hues mark state (attention, working, done, error), and the accent marks focus. |
| P4 | Chrome takes five rows, never seven. No band is drawn blank in the middle of the screen. |
| P5 | Anything secondary or transient is a rounded card as tall as its content. The primary list is open, with no box around it. |
| P6 | The key map is frozen. Every footer label, its line and its priority stay as `016.004` approved them. Only their drawing changes. |

---

## 3. PALETTE ROLES

The default theme is `system`. Its 16-colour column is what the screen emits, so the terminal's own palette, light or dark, picks the shade. The 256-colour and truecolor columns are one pinned value per role that measures at least 3:1 against both the dark reference `#1e1e1e` and the light reference `#fafafa`. They are the reference a pinned theme can use and they are what the contrast table below measures. 005's `--theme` varies this default as its PD-5 states.

| Role | Used for | 16-colour (SGR) | 256-colour | Truecolor | Contrast dark / light | Mono |
|------|----------|-----------------|------------|-----------|-----------------------|------|
| text | Row text, values, keys in the footer | terminal default (39) | default | default | terminal's own | unchanged |
| muted | Captions, verbs, times, field keys, rules, card borders, quiet states | terminal default plus dim (39 with 2) | 244 `#808080` | `#808080` | 4.22 / 3.78 | dim kept |
| accent | Focus mark, composer prompt, active tab underline, focused card border | cyan (36) | 31 `#0087af` | `#2b98aa` | 4.90 / 3.26 | no colour |
| attention | Needs-you marker `!` in rows and in the notice | yellow (33), bold on markers | 136 `#af8700` | `#af8700` | 4.99 / 3.20 | no colour, bold kept |
| working | Working marker | cyan (36) | 31 `#0087af` | `#2b98aa` | 4.90 / 3.26 | no colour |
| done | Done marker, reply mark | green (32) | 65 `#5f875f` | `#4a9d4a` | 4.93 / 3.24 | no colour |
| error | Failed marker and the `✗` of a failure line | red (31) | 167 `#d75f5f` | `#d75f5f` | 4.52 / 3.53 | no colour |

Quiet states (scheduled, recurring, stopped, unknown) draw in the muted style. Today they draw in blue, magenta and DarkGray, and blue measures 1.77:1 on a dark terminal (before shot 05, the two `○` rows).

Words, measured with the WCAG formula and the renderer's colours on `#1e1e1e` and on `#fafafa` (the M18 pair): text and bold text 11.25 dark and 14.13 light, muted 3.83 and 3.02. Every word on every screen is one of those two, so every word measures at least 3:1 on both.

Glyphs, markers, rules and borders in hue, with xterm's default 16 colours: yellow 9.79 dark and 1.63 light, cyan 8.43 and 1.90, green 7.73 and 2.07, red 2.85 and 5.60. The renderer draws a bold yellow or cyan glyph in its bright colour: 15.52 and 1.03 for yellow, 13.30 and 1.20 for cyan. A hue below 3:1 therefore sits only on a glyph whose word beside it says the same thing (P2), and no word depends on it. 005's `light` theme moves attention to magenta.

Struct mapping in `theme.rs` for the build: `SYSTEM.dim`, `stopped`, `scheduled`, `recurring` and `unknown` become `Color::Reset`, and the draw sites add `Modifier::DIM` through `Theme::muted()` and `Theme::state_style()`. `accent`, `stale`, `needs_you`, `working`, `done`, `failed` and `error` keep their names (Cyan, Yellow, Yellow, Cyan, Green, Red, Red). The `Colors` field list does not change, so 005's PD-5 overrides still apply field by field.

---

## 4. GLYPHS

| Glyph | Use | ASCII stand-in | New |
|-------|-----|----------------|-----|
| `❯` U+276F | Focus mark on the selected row, the selected menu entry and the composer prompt | `>` | Replaces `›` as the focus mark |
| `━` U+2501 | Active tab underline in the rule row | `=` | Yes |
| `╭` `╮` `╰` `╯` U+256D to U+2570 | Rounded card corners | `+` | Yes |
| `─` `│` | Card edges and the rule | `-` and `\|` | No |
| `!` `·` `○` `✓` `✗` `–` `↻` `?` | Row state markers, unchanged | `!` `*` `o` `+` `x` `-` `r` `?` | No |
| `·` | Separator in captions and the footer | `-` | No |
| `→` `↑` `↓` `…` | Unchanged | `>` `^` `v` `.` | No |

`ascii_symbol` gains explicit rows for `━` to `=` and keeps the box range rule that maps the rounded corners to `+`. The focus mark's ASCII stand-in stays `>`.

---

## 5. FRAME GRAMMAR

| Row | 24x8 | 80x24 | 100x30 | 140x40 | Content |
|-----|------|-------|--------|--------|---------|
| Top bar | 1 | 1 | 1 | 1 | Brand, the four tabs, the Inbox open count and on the right the index info or the warning flag |
| Rule | 2 | 2 | 2 | 2 | Muted `─`, with `━` in the accent under the active tab's label |
| Body | 3-5 | 3-21 | 3-27 | 3-37 | Panes, cards and docked panels |
| Status | 6 | 22 | 28 | 38 | Status text on the left and the notice on the right |
| Footer | 7-8 | 23-24 | 29-30 | 39-40 | The two key lines of the approved key map |

Chrome is 5 rows, so the body is `rows - 5`: 3 at 24x8, 19 at 80x24, 25 at 100x30 and 35 at 140x40 (today 1, 17, 23 and 33). The 24x8 floor and the `Too small` line below it are unchanged.

Inside the body every pane keeps its caption row and the blank row under it, so a list draws `body - 2` rows. Every band and the body draw with a 1-column margin on the left and right, except the two footer rows, which have the left margin only. A footer row is therefore `cols - 1` wide, so the approved 79-column typing line fits 80 columns whole (M19).

---

## 6. LAYOUT AND EMPTY SPACE

### Current
- Before 05, 10, 15 and 27: from 120 columns a 47-column detail column with a `│` rule down the full body height. Its content ends by row 13, so 20 or more rows of rule stand beside nothing (panes.rs:283 `geometry`, panes.rs:375 the rule loop).
- Before 04, 09 and 60: an empty pane still draws the detail column with `Detail` and `No row selected.` (panes.rs:570 `activity_empty_body`, panes.rs:481 `filter_miss_body`).
- Before 40, 41, 53 and 56: overlays and panels clear the whole body, draw a fixed box (17 rows, or the whole body for the command menu and help) and leave up to 30 empty rows inside it (overlay.rs:59 `overlay_rect`, overlay.rs:325 and mod.rs:374 and mod.rs:471 `Clear, body`, mod.rs:122 `palette_rect`).
- Before 10 and 09: a blank status row or banner row sits between the body and the footer (mod.rs:81 `bands`, seven bands with fixed rows).
- Before 77: at 24x8 the body is one row, so no list row shows at all (mod.rs:81, state.rs:857 `body_rows`).
- Before 05 and 74: the list starts at column 0 with no margin.

### Target
- Claude Code shortens hints rather than wrapping them on a narrow terminal (R:58), and its fullscreen renderer keeps one view of the conversation (R:77).
- lazygit zooms the focused view and gitui keeps help in context (R:83, R:84). k9s describes the selected resource on demand (R:85). openhuman-tui draws a list and detail split on our stack (R:72, a GPL-3.0 pattern only).
- Textual and yazi show transient content as sized toasts and panels (R:87, R:91).

### Change
- Five chrome rows (section 5). The body gains 2 rows at every size and the 24x8 floor shows one list row.
- From 120 columns the detail becomes a rounded card 46 columns wide at column `width - 47`, top-aligned with the caption row and as tall as its fields. No full-height rule.
- An empty, loading, error, filter-miss or first-run pane draws no detail card.
- Approval and question overlays, the command menu and the help panel dock to the bottom of the body as cards as tall as their content and as wide as the body inside its margins (section 10 framing rules). The body above stays drawn, in the muted style, so the item being answered stays in view.
- Empty states: the caption row, a blank row, then the state's first line in text and its other lines muted, indented 3.

---

## 7. HEADER AND TAB BAR

### Current
- Before 05, 17 and 21: a plain title row `bots · 4 bots · index 6d ago` and a separate tab row ` [1 Activity]  2 Inbox   3 Routines   4 Chat` with the active tab in brackets and reverse video (header.rs:64 `title`, header.rs:121 `draw`, tabs.rs:28 `segments`, tabs.rs:48 `draw`).
- No tab shows a count, so the Inbox's open items show only as a yellow banner line at the bottom (banner.rs:53).
- Before 18, 19 and 20: the warning flag shares the title row (header.rs:88 `flag`).
- Before 77: at 24 columns the tab row is cut from the left (mod.rs:298 `draw_tabs`).

### Target
- k9s keeps breadcrumbs that say where the operator is (R:85), and zellij keeps its mode and hints in one compact bar (R:89).
- Claude Code ships dark, light and ANSI theme presets, and lazygit overrides its theme for dark and light terminals (R:57, R:83).
- Textual highlights the matching part of a palette entry rather than the whole row (R:91).

### Change
- One top bar replaces the title row and the tab row: ` bots` bold, three spaces, then the four tabs as `N Label` separated by three spaces. The digit is muted, the active label is bold text and the other labels are muted.
- The Inbox tab shows its open count as ` (N)` in bold text while it is above zero.
- The right side, ending one column from the edge, shows `4 bots · index 6d ago` muted, or in its place the warning flag (`status failed`, `listener down: ...` and `stale 2m`, each in bold text).
- The rule row under it is muted `─` with `━` in the accent exactly under the active tab's `N Label` span (ASCII `=` and `-`). The underline is the active mark that survives every colour mode.
- Narrow fitting, in this order, until the bar fits: drop the right-side info, collapse each inactive tab to its digit (the Inbox digit in bold text while items are open), drop the brand, then move a warning flag that still does not fit to the status row (section 8 priority 3). At 24 columns the bar reads ` 1 Activity  2  3  4`.

---

## 8. FOOTER AND KEY HINTS

### Current
- Before 05 and 66 to 73: two footer lines in one weight, eight to ten labels each, joined by ` · ` (footer.rs:27 `SEPARATOR`, footer.rs:76 `key_line`, footer.rs:186 `draw`). Nothing tells the eye which word is the key.
- Before 05: the banner, the status row and the two footer lines stack four lines of equal weight at the bottom (mod.rs:81, banner.rs:74, footer.rs:202).

### Target
- Claude Code has one status line (R:52) and shortens hints rather than wrapping them (R:58). zellij's compact bar shows the keys of the current mode (R:89). lazygit's keybindings menu and gitui's help carry the full key list, so the operator need not memorise it (R:83, R:84).

### Change
- Labels, their lines and their priority are the approved key map's, unchanged (P6). The footer still comes from `keys.rs`, which this unit does not edit.
- Each label splits into its key and its verb: the key is the first word plus any following `jk`, `Home`, `End` or `]`, and the verb is the rest. Keys draw in text and verbs muted. The labels `type message`, `type to filter` and `type answer` hold no key, because `type` is a verb, so each draws muted whole. `t type` keeps its key `t`.
- Footer line 1 always draws that way. Footer line 2 draws muted whole only when it holds the global help hint `? help`. While typing, in an overlay, in the command menu and in the help panel, line 2 holds context keys and draws like line 1. Separators are muted.
- The banner joins the status row. Priority, highest first: 1 the exit hint, 2 a failure line, its `✗ ` prefix in error and its words in bold text, 3 a warning flag the top bar could not hold, 4 the slot 002's TX-08 toast will use, 5 the working text muted on the left with the notice right-aligned. Priorities 1 to 4 take the whole row, so the notice is not drawn beside them and the tab count keeps the open items in view.
- The notice draws `!` in bold attention, `2 pending approvals` in bold text and ` · Alt+2 → inbox` muted. When 5's two parts do not fit, the notice stays and the working text goes. The notice shortens to `! N pending · Alt+2`, then `! N pending`. It is hidden while the Inbox tab is active, because the tab already shows the count, and while any docked panel is open (overlay, command menu, help).
- "Fewer at once" within P6: the eye now meets one bright line of context keys instead of four equal lines. A cut in the number of labels needs a key-map amendment and is listed in section 16.

---

## 9. COLOUR, BORDERS AND FRAMING

### Current
- Before 05: the selected row is reverse video that stops where its text stops (panes.rs:754, panes.rs:949, panes.rs:1076, tabs.rs:57).
- Before 05: quiet states in blue and magenta. Blue measures 1.77:1 on a dark terminal (theme.rs:21 `SYSTEM`).
- Before 40, 41, 53 and 56: square box corners on overlays and panels, the rest unframed. Group headings and rows share one weight (panes.rs:655).
- Before 81 and 83: `NO_COLOR` and ASCII keep the structure, which the redesign must keep.

### Target
- Claude Code draws its input as a prompt box (R:49) and dims secondary text such as its sticky header (R:120).
- lazygit zooms the focused view (R:83). Codex fits colours to the terminal (R:78). Claude Code and openhuman-tui ship dark, light and monochrome themes (R:57, R:72), so a default palette has to read on both backgrounds.

### Change
- Palette per section 3. Glyphs per section 4.
- Selection: `❯` in bold accent at the row's first column, the row's name in bold, no reverse video. The tab bar uses no reverse video either.
- Group headings bold with their row count muted beside them. Pane captions muted.
- Cards: rounded border. A card that holds the keys (overlay, command menu, help, the composer while typing) draws its border in the accent, and a docked panel's title in bold text. The composer's title stays muted. A card that only shows (detail, first run, the composer at rest) draws its border muted and its title bold.
- Docked panels span columns 1 to `cols - 2`, end on the last body row and mute the body behind them instead of clearing it. The help panel keeps three label columns. While one is open the notice is hidden.

---

## 10. SCREEN BY SCREEN

| Screen | Change |
|--------|--------|
| Activity rows (M01) | Caption `Activity  7 groups · 10 rows` muted. Group heading bold plus count. Row: focus at column 1, marker at 3, bot at 5 padded to 20, time muted. The state word column is dropped because the group heading names the state. Detail card fields: state (in bold text, underscore drawn as a space), when, actor, identity, run |
| Inbox rows (M02, M03) | Caption `Inbox  2 open · 1 expired`. Row: focus, marker `!` bold attention for an open item, bot padded to 17, time muted padded to 9, question. A row that cannot be answered draws all muted with ` · expired` (or its answered word) after the question. The expired note muted, indented 3. Card fields: question, kind, state, asked, expires, options, item, grant when present, then a blank row and the hint `Enter answers it.` (open) or `Enter shows it is no longer open.` |
| Routines rows (M04) | Four lines per routine as today. Line 0: focus, name at column 3, bold on the selected routine and plain text on every other, so the bold name repeats the selection as on the other tabs. Line 1: `starts` `does` `until` labels muted, values text. Line 2 muted, with a failed last outcome in bold text. Card fields: what, starts, does, until, until met, streak, next, last run, last fire, missed, switch |
| Chat with a reply (M05, M12) | Caption `Chat  hello · 4 messages`. Operator header `ada → hello  21:02` at column 3 with the name bold and the rest muted. Reply header `✓` in done at column 1 and `hello  21:03` at column 3, name bold. Body text at column 5. A blank row between messages. Composer: a rounded box across the transcript width when the body has at least 6 rows, title the bot id muted, prompt `❯` then `Enter to type` muted at rest, border and prompt in the accent and placeholder `Enter sends` while typing. Card fields: conversation, default bot, messages, last reply, run, file |
| Approval and question overlay (M06) | Docked card, title `Approval` or `Question` in bold text, border accent. Content as today: head muted, blank, question bold, blank, numbered options with the number muted, then a blank row and the status line muted (error when refused). The selected option shows `❯` in bold accent and its text bold (M24) |
| Command menu (M13) | Docked card, title `Commands`, the position count on the right of the top border muted. Filter line, blank, entries. The selected entry `❯` in bold accent and its name bold, its command muted. The compact confirm fallback is unchanged |
| Help panel (M17) | Docked card, title `Keys`, the context name bold as the first content row, section names bold, each label's key in text and verb muted |
| First run (M07) | A card at column 1, `min(76, body width - 2)` wide, title `First run`. Rows: `No bot in this repository yet.` bold, blank, `✓  bots CLI       answered the status read` (`✓` in done), `○  status index   not built yet` with a `run  bots status --rebuild` line under its description, `○  bot            none installed` with `run  /bots:create  to write the first one`, blank, `The tabs fill in once a bot is installed.` muted. Not-yet items use the muted `○`. Commands in bold text |
| Empty Activity, Inbox, Routines, Chat (M08, M11) | Caption, blank, first line text, other lines muted, indent 3, no card. The text of each line is today's |
| Loading | Caption, blank, `Loading…` text and the command muted |
| Error | Caption, blank, `✗ ` in error plus the failure's first line in bold text, blank, the note muted |
| Stale | Caption `Activity` muted with ` · stale 2m` in bold text in place of the counts (M22) |
| Filter | Caption with ` · filter <text>` muted. A miss draws `Nothing matches <text>.` as an empty state |
| 100 columns (M09) | No detail card (below 120). Everything else as at 140 |
| 24x8 floor (M10, M16) | Top bar ` 1 Activity  2  3  4`. Caption drops its counts when they do not fit whole. Activity row bot padded to `list width - 12`. Status row shows the short notice. Footer by the approved priority: `Alt+1..4 tabs` and `? help · Ctrl+D exit`. A chat body under 6 rows draws the caption, the newest transcript line and the bare composer row `❯ Enter to type` |
| Too small | Unchanged |

---

## 11. CONSTRAINT CHECK

| Constraint | How the design meets it |
|------------|-------------------------|
| No new dependency (PD-3) | Rounded borders are ratatui 0.30's `BorderType::Rounded` and dim is `Modifier::DIM`. `Cargo.toml` does not change |
| No key change | `keys.rs` is not edited. Labels, lines and priority stay as the approved key map states. Only `footer.rs` changes how a label is drawn |
| `NO_COLOR`, non-tty, `TERM=dumb` | P2: the active tab is the `━` underline, the selection is `❯`, attention is `!`, failure is `✗`, a panel is its border. M14 shows the Mono frame |
| `--ascii` | Every new glyph has a stand-in (section 4), and the ASCII pass maps any glyph left. M15 shows the ASCII frame |
| Widths 24, 100, 140 and the 24x8 floor | section 7 narrow fitting, section 10 rows. M09, M10 and M16 |
| Dark and light contrast | Running text is the terminal default or dim, so it follows the background. Pinned values measure at least 3:1 on both references (section 3). Every word measures at least 3:1 on both, and M18 shows the light terminal with xterm's palette |
| Compatible with 005's `--theme` | `system` is this palette. PD-5's `dark`, `light` and `mono` override the same `Colors` fields, and the muted style multiplies whatever `dim` they set |

---

## 12. FIT WITH 020.002 TO 020.007

| Child | Row | How it lands in the new look |
|-------|-----|------------------------------|
| 002 | TX-07 spinner | The spinner frames replace the `·` working marker in the row's marker column and in the chat working line, in the working colour |
| 002 | TX-08 toast | Status row priority 4 is reserved for it |
| 002 | TX-23 non-tty | P2 means a frame with no SGR at all still reads |
| 004 | TX-03 detail at any width | Below 120 columns `d` opens the same detail card as a docked panel |
| 004 | TX-09, TX-14, TX-20 | Help rows and menu entries keep the key and verb styling, and TX-20's bold match letters sit inside the muted verb |
| 005 | TX-04, TX-19 | Markdown and code render inside the transcript body column at column 5 |
| 005 | TX-17 | Its theme list is a docked panel. Its themes vary section 3. Its `light` theme must not put blue on a quiet state such as `scheduled`: PD-5 does today, and Phase 1b carries the matching note into 020.005, so quiet states stay at the muted default in every theme |
| 006 | TX-22 sticky header | The sticky row uses the muted style |
| 006 | TX-16, TX-18 | The search line uses the status row, the viewer uses the full body |
| 007 | TX-06, TX-28 | The queued line and the file list sit inside or above the composer box as a docked panel |

---

## 13. DESIGN DECISIONS

| ID | Decision | Why |
|----|----------|-----|
| DV-01 | Merge the title row and the tab row into one top bar | Saves a row and reads as one place to look |
| DV-02 | The rule row carries the active tab underline `━` | The active mark must survive no colour and no style, and a glyph row does |
| DV-03 | Merge the banner into the status row and hide the notice on the Inbox tab and while a docked panel is open | Removes a band and a repeat of the count the tab shows |
| DV-04 | Five chrome rows, body `rows - 5` | P4 and the 24x8 floor shows a list row |
| DV-05 | Focus mark `❯` in bold accent, no reverse video anywhere | A reverse bar that stops at the text looks broken, and a heavier pointer reads at every width |
| DV-06 | Quiet states drop to the muted style | Blue fails on dark terminals and four hues are enough |
| DV-07 | The muted style is the dim modifier on the default colour, not DarkGray | DarkGray equals the background in some dark palettes, and dim follows any background |
| DV-08 | The detail is a card as tall as its fields, and empty panes draw none | Removes the full-height rule beside empty rows |
| DV-09 | Human field labels in cards (`run` not `runId`, `expires` not `expiresAt`) | The card is for reading, and the JSON names stay in the payload |
| DV-10 | Drop the Activity row's state word | The group heading already names the state |
| DV-11 | Transient panels dock to the bottom at the full width inside the margins, as tall as their content, body behind muted and the notice hidden | One rule for every panel, and the answered item stays in view |
| DV-12 | Footer keys in text and verbs muted, line 2 muted whole only when it holds `? help`, `type` never a key | Less noise with no key-map change, and a context key is never the faint one |
| DV-13 | Inbox open count on its tab, bold text | The count reaches every screen without a band |
| DV-14 | First run is a card with the next command on its own line | The page names what to run, in bold text |
| DV-15 | Rounded cards: accent when they hold keys, muted when they only show | Focus is visible without colour on text |
| DV-16 | 1-column margins on every band, left only on the two footer rows | Text never touches the left edge, and the approved 80-column key lines still fit whole |
| DV-17 | The composer is a rounded box with the `❯` prompt | It is the one input on the screen and reads as one |
| DV-18 | Mockups render with the 16-colour codes the build emits | The after set matches what the operator will see on the same renderer as the before set |
| DV-19 | Hue only on glyphs, markers, rules and borders, words in text, bold text or the muted style | A word in yellow or cyan measures under 2:1 on a light terminal |

---

## 14. MOCKUPS

All frames sit in `F/design/mockups/frames.md` as tagged text, and `F/design/mockups/build.py` turns each into `<id>-<name>.ans`, `.txt` and `.png`. `compare.html` shows the before shot left and the target right. A frame with no before shot in the set (`none`) shows a plain note on the left.

| ID | Name | Size | Before | Screen | Note |
|----|------|------|--------|--------|------|
| M01 | activity-rows | 140x40 | 05-activity-rows | Activity tab with rows | Top bar, underline, groups, detail card, status row with notice |
| M02 | inbox-rows | 140x40 | 10-inbox-rows | Inbox tab with rows | Question column, expired row muted, card with the hint |
| M03 | inbox-detail | 140x40 | 59-detail-wide | Inbox detail | The selection moved to the choice item so the card shows its options. The before shot has the first item selected |
| M04 | routines-rows | 140x40 | 15-routines-rows | Routines tab with rows | Muted labels, failed outcome in bold text, card |
| M05 | chat-reply | 140x40 | 27-chat-rows | Chat with a reply | Message headers, composer box at rest |
| M06 | overlay-approval | 140x40 | 40-overlay-approval | Approval overlay | Docked card, inbox behind it muted |
| M07 | first-run | 140x40 | 16-first-run | First-run page | Card with the next commands |
| M08 | activity-empty | 140x40 | 04-activity-empty | Empty state | No card, no rule |
| M09 | narrow-100 | 100x30 | 74-narrow | 100 columns | No card below 120 |
| M10 | floor-24x8 | 24x8 | 77-tight-activity | 24x8 view | One list row now shows |
| M11 | inbox-empty | 140x40 | 09-inbox-empty | Empty Inbox | Count gone from the tab |
| M12 | chat-typing | 140x40 | 32-chat-typing | Chat while typing | Accent box and caret |
| M13 | command-menu | 140x40 | 53-palette-filter | Command menu | Docked at full width and sized to its one entry |
| M14 | no-color | 140x40 | 81-no-color | `NO_COLOR` | Mono: every meaning still reads |
| M15 | ascii | 140x40 | 83-ascii-activity | `--ascii` | Stand-ins for every glyph |
| M16 | floor-24x8-chat | 24x8 | 80-tight-chat | 24x8 chat | Caption, newest line, bare composer |
| M17 | help-panel | 140x40 | 56-help-panel | Help panel | Full width, sized to its rows, notice hidden |
| M18 | light-terminal | 140x40 | 05-activity-rows | Light terminal | M01 on a light background with xterm's 16 colours, the worst case. The before shot is the dark one |
| M19 | chat-typing-80x24 | 80x24 | none | Chat while typing at 80x24 | The 79-column typing line whole. The before set has no 80x24 shot |
| M20 | failure-line | 140x40 | 62-status-failure-line | Failure line | `✗` in error, words in bold text, and the failed flag in the top bar |
| M21 | warning-flag | 140x40 | 20-header-listener-down | Warning flag | The flag replaces the index info |
| M22 | stale | 140x40 | 03-activity-stale | Stale with the rows kept | Caption, rows and the failure line |
| M23 | loading | 140x40 | 01-activity-loading | Loading | No card |
| M24 | overlay-selected | 140x40 | 41-overlay-question | Question overlay, first option selected | The before shot has no option selected |

---

## 15. BUILD ROWS

Every row lands in Phase 3 only, after the approval line reads Met. Each row's test is named `vr_NN_<what>` so `ct vr_NN_` finds it. Paths are relative to `.skilled/crates/bots-tui/`. Each commit also updates exactly the crate frame documents with their packet copies (PD-11), snapshots and tests its change breaks, which the Breaks column lists, so the crate suite is green after each commit. VR-02, VR-03 and VR-04 land as one build wave in one commit, because VR-02 has no drawable state without the other two, and the wave ends green. The Breaks lists come from reading the tests at `ce58a78e8d9`. A test outside its row's list that turns red stops the row until the list in `spec.md` names it. After each commit 020.008's harness retakes the shots the After column names into `F/captures/after/`.

| Row | Change | Files | Test | Breaks, updated in the same commit | After shots |
|-----|--------|-------|------|------------------------------------|-------------|
| VR-01 | Palette roles and glyphs of visual-spec.md sections 3 and 4 as values: quiet states at the default colour, `Theme::muted()`, `Theme::state_style()`, focus mark `❯`, `━` and rounded corners with ASCII stand-ins | `src/theme.rs` | `vr_01_theme_roles_hold_the_designed_values` in `src/theme.rs`, on the returned values and styles only | `src/theme.rs` unit tests, `src/view/mod.rs` unit tests, `tests/panes/activity.rs`, `tests/panes/routines.rs`, `tests/panes/reorder.rs`, `tests/panes/budget.rs`, `tests/panes/support.rs`, `tests/chat.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` (the mark `›` becomes `❯`) | 05, 83 |
| VR-02 | Five chrome rows of section 5 and `body_rows` as `rows - 5` | `src/view/mod.rs`, `src/state.rs`, `src/view/banner.rs` | `vr_02_bands_give_the_body_every_row_the_chrome_leaves` in `tests/panes.rs`: body `(0,2,80,19)` at 80x24, `(0,2,140,35)` at 140x40 and `(0,2,24,3)` at 24x8 | One wave with VR-03 and VR-04: `src/view/mod.rs`, `src/view/overlay.rs` and `src/state.rs` unit tests, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/budget.rs`, `tests/panes/chat.rs`, `tests/panes/markers.rs`, `tests/panes/routines.rs`, `tests/panes/states.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/support.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 75, 77 |
| VR-03 | Top bar and tab underline of section 7, with its narrow fitting order | `src/view/header.rs`, `src/view/tabs.rs`, `src/view/mod.rs` | `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` in `tests/panes.rs`, at 140, 100 and 24 columns and with Mono | The wave list of VR-02, and `src/view/header.rs` and `src/view/tabs.rs` unit tests | 17, 18, 19, 20, 21, 77 to 80 |
| VR-04 | Status row priority, the notice and the footer's left margin of section 8 | `src/view/footer.rs`, `src/view/banner.rs`, `src/view/mod.rs` | `vr_04_status_row_holds_the_notice_beside_the_working_count` in `tests/panes.rs` | The wave list of VR-02, and `src/view/footer.rs` and `src/view/banner.rs` unit tests and `tests/pty_smoke.rs` (it waits for `pending approval`) | 22, 61 to 65 |
| VR-05 | Footer key and verb styling of section 8, labels unchanged | `src/view/footer.rs` | `vr_05_footer_keeps_every_label_and_mutes_the_verbs` in `tests/render_keys.rs`: the typing line whole at 80x24, `type` never in the key style, line 2 muted whole only with `? help` | None: the frame documents compare text and no text moves | 66 to 73 |
| VR-06 | List panes of section 10: margins, captions, group headings, row columns, an unselected routine name in plain text, quiet markers drawn through `Theme::state_style()`, selection by `❯` | `src/view/panes.rs` | `vr_06_selected_row_reads_by_its_mark_not_reverse_video` in `tests/panes.rs`, which also asserts the dim drawn style of a quiet marker and that only the selected routine name is bold | `src/view/panes.rs` unit tests, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/budget.rs`, `tests/panes/filter.rs`, `tests/panes/inbox.rs`, `tests/panes/markers.rs`, `tests/panes/reorder.rs`, `tests/panes/routines.rs`, `tests/panes/sanitize.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | 05, 10, 15, 74, 81 |
| VR-07 | Detail card of sections 6 and 10, sized to its fields, with human labels | `src/view/panes.rs` | `vr_07_detail_card_is_as_tall_as_its_fields` in `tests/panes.rs` | `src/view/panes.rs` unit tests, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/inbox.rs`, `tests/panes/routines.rs`, `tests/panes/sanitize.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 05, 10, 15, 27, 59, 60 |
| VR-08 | Empty, loading, error, stale and filter bodies and the first-run card of section 10 | `src/view/panes.rs` | `vr_08_first_run_card_names_the_next_command` in `tests/panes.rs` | `src/view/panes.rs` unit tests, `tests/panes/filter.rs`, `tests/panes/first_run.rs`, `tests/panes/routines.rs`, `tests/panes/states.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 01 to 04, 06 to 09, 11 to 14, 16, 58 |
| VR-09 | Chat headers and the composer box of section 10 | `src/view/panes.rs`, `src/state.rs` | `vr_09_composer_box_turns_accent_while_typing` in `tests/chat.rs` | `src/view/panes.rs` and `src/state.rs` unit tests, `tests/panes.rs`, `tests/panes/chat.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/chat/support.rs`, `tests/pty_smoke.rs`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 23 to 39, 64, 72, 80, 86 |
| VR-10 | Docked panels of sections 6, 9 and 10: overlay, command menu, help | `src/view/overlay.rs`, `src/view/mod.rs`, `src/state.rs` | `vr_10_panels_dock_to_the_bottom_and_fit_their_content` and `vr_10_ascii_draws_a_stand_in_for_every_new_glyph` in `tests/panes.rs` | `src/view/overlay.rs`, `src/view/mod.rs` and `src/state.rs` unit tests, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/support.rs`, `tests/render_keys.rs`, `tests/end_to_end.rs`, `tests/pty_smoke.rs`, `tests/panes/support.rs`, `tests/chat.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 40 to 47, 52 to 57, 69, 70, 73, 87 |
| VR-11 | Final sweep: confirm every frame document and packet copy pair is identical and run the whole crate gate once more. No copy work, because each row updates its packet copies in its own commit (PD-11) | None, a check only | The diff CI runs, `diff specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md .skilled/crates/bots-tui/design/mockups.md` and `diff specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md .skilled/crates/bots-tui/design/chat-mockups.md` from the repository root, prints nothing, and the full crate gate passes | None | None |
| VR-12 | Docs: the glyph table, the colour roles, the `NO_COLOR` line, the five bands, the top bar and the status row | `README.md`, `src/README.md`, `src/view/README.md`, `tests/README.md`, `tests/panes/README.md`, `tests/chat/README.md`, `tests/answer_flow/README.md`, `design/README.md`, and from the repository root `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | `rg -c '❯' README.md` and `rg -c '━' README.md` each print at least `1`, and `rg -n 'row above the status row\|bracketed and reversed\|h-4' src/view/README.md` prints nothing | None | None |
| VR-13 | The after set: 020.008's harness takes all 87 shots into `F/captures/after/` and `compare.html` gains the after shot as a third column | `F/captures/after/`, `F/design/mockups/compare.html` | `ls F/captures/after/emulated/*.png \| wc -l` prints `87` | None | All |

---

## 16. NOT IN THIS UNIT

- Fewer footer labels. Cutting labels (for example `[ ] cycle`, `PgUp/PgDn page` and `Ctrl+C exit` to help only) changes the approved key map, which is 020.001's to propose and the operator's to approve. The design here draws the approved labels.
- Pinned 256-colour or truecolor themes. Section 3 lists the values. Whether a theme pins them is 005's choice.
- Any new key, any behaviour change, any data change.

---

## 17. APPROVAL RECORD

`visual-spec.md` ends with this table.

| Field | Value |
|-------|-------|
| **Mockups** | `design/mockups/compare.html` |
| **Asked** | Pending |
| **Approved** | Pending |
