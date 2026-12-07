---
title: "Design: a desktop-grade look for bots-ui"
description: "The stage 3 design of 020.011: three surface pairs derived from the reported background with a surface-scoped look, the background query and its late-reply rule, synchronized output, the chrome strip, raised panels and detail, the selection band, state chips, a filled ask, a Warp-style composer and Chat blocks, and OSC 8 links, with the mockups that wait for the operator's approval."
trigger_phrases:
  - "desktop grade look design"
  - "bots ui surface pairs"
  - "desktop look mockups approval"
importance_tier: "important"
contextType: "implementation"
version: 1.1.0.0
---

# A desktop-grade look for bots-ui

The operator asked on 2026-12-03 for a terminal app that "looks more like a dedicated desktop app visually like the repo's in context whilst still being a terminal, kinda like warp also" (Q108). This design turns the ranked synthesis in `research/research.md` into values, rules, mockups and build rows. It keeps every key, every read, every glyph and every word of 020.009's design, and adds depth with fills only. Nothing is built until the approval record at the end reads Met, and the build waits for 020.010 cut 2 in PD-1's order.

A citation DG-NN is a row of `research/research.md`. A build row DL-NN is a row of `spec.md` section 3, the one copy of the build rows. Paths are relative to `.skilled/crates/bots-tui/` and name the layout 020.010 cut 2 left: `src/style/`, `src/components/`, `src/screens/`, `src/layout/` and `src/text/`, and the folders `src/state/`, `src/update/`, `src/keys/` and `src/cli/` that replaced `state.rs`, `keys.rs` and `cli.rs`.

---

## 1. PURPOSE AND INPUTS

- Unit folder (F): `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look`
- Base head of this design: `c7f509e1ce3`, the crate as the synthesis read it (no crate file changed since `dcb270ff343`). The review fixes of round 1 land on `cf0c61c26f5`.
- Inputs: `research/research.md` with its review fixes (`research/review.md`), 009's `design/visual-spec.md` for the principles P1 to P11, the seven answers of ADR-002 to ADR-008 and the review choices of ADR-010 to ADR-014, all taken under the epic's overnight order Q110 and awaiting the operator at 07:00.
- Review: the design review's 13 findings and their fixes are `design/review.md`.
- Mockups: `design/mockups/frames.md`, built by `design/mockups/build.py` through a copy of 009's `render_sfmono.py` in SF Mono Medium 15, a cell of 18 by 36 pixels.

What a desktop app has that the app lacks today is depth: every region stands on the terminal's own background. This design adds three surfaces, a selection band, a raised composer and raised Chat blocks, and nothing that costs a row, a column, a key or a meaning.

---

## 2. PRINCIPLES

009's P1 to P11 stand. Two readings are added, both from the Q110 answers.

| ID | Principle |
|----|-----------|
| P5 | No box anywhere, and a rule only where the keys change hands. A fill is not a box: a region may stand on a surface with no border (ADR-003). A rule that already stands, such as the composer's two rules, may stand on a fill; no new rule is drawn. |
| P12 | A surface is a pair. Every fill carries its own text, muted and hue inks, and every role drawn inside it resolves against those inks, never against the terminal's own foreground. |
| P13 | Colour only repeats. At the 16-colour tier, under `NO_COLOR` mono and under `--ascii` the frame is today's frame cell for cell. A fill never carries a meaning a glyph, a weight or a word does not. |
| P14 | A protocol is used only where its absence is harmless. A sequence a terminal ignores is safe. A query is sent once, before the key loop, and its silence picks the safe answer. |

---

## 3. SHEET KEYS AND SURFACE PAIRS

Three surfaces and two chips. Each value is a 256-colour index and a truecolor value, and every surface ink is `DEFAULT` at the 16-colour tier, so no fill draws there. The dark pairs are the default. The light pairs draw when the background query of section 5 reports a light background. The fills below are the fixed greys: they draw when no reply arrives, and at truecolor a reply replaces them with fills derived from the reported background (section 3.5). On the mockups' pages, `#1e1e1e` and `#fafafa`, the derivation gives these same greys.

New sheet keys, in `src/style/sheet.rs`: one `Pair` per surface and polarity, each with the six inks `fill`, `text`, `muted`, `question`, `working` and `failed`, held in a `Surfaces { dark, light }` block beside `colors`. The chips are four inks in `colors`: `chip_question`, `chip_question_text`, `chip_failed` and `chip_failed_text`.

### 3.1 Dark pairs, the default

| Surface | Fill | Text | Muted | Question | Working | Failed | Where it draws |
|---------|------|------|-------|----------|---------|--------|----------------|
| chrome | 236 `#303030` | 254 `#e4e4e4` | 248 `#a8a8a8` | 166 `#ea580c` | 136 `#be8104` | 203 `#ff5f5f` | The top bar row (DL-04) |
| raised | 235 `#262626` | 252 `#d0d0d0` | 244 `#808080` | 166 `#ea580c` | 136 `#be8104` | 203 `#ff5f5f` | Docked panels, the command menu, help (DL-06), the detail column and dock (DL-07), the composer (DL-15) and the Chat blocks (DL-16) |
| selection | 237 `#3a3a3a` | 255 `#eeeeee` | 248 `#a8a8a8` | 208 `#ff8700` | 178 `#d7af00` | 203 `#ff5f5f` | The selected row (DL-08) |

The open ask (DL-10) draws on the chrome pair, so the ask and the selection band never share a fill (ADR-012).

### 3.2 Light pairs, when the terminal reports a light background

| Surface | Fill | Text | Muted | Question | Working | Failed |
|---------|------|------|-------|----------|---------|--------|
| chrome | 253 `#dadada` | 234 `#1c1c1c` | 240 `#585858` | 130 `#af5f00` | 94 `#875f00` | 124 `#af0000` |
| raised | 254 `#e4e4e4` | 234 `#1c1c1c` | 240 `#585858` | 130 `#af5f00` | 94 `#875f00` | 124 `#af0000` |
| selection | 252 `#d0d0d0` | 232 `#080808` | 238 `#444444` | 94 `#875f00` | 58 `#5f5f00` | 88 `#870000` |

### 3.3 Chips

| Chip | Fill | Glyph ink | Rows |
|------|------|-----------|------|
| question | 166 `#ea580c` | 16 `#000000` | A needs-you row's `●` (DL-09) |
| failed | 160 `#e40014` | 231 `#ffffff` | A failed row's `✗` (DL-09) |

A chip keeps its own pair on any surface, as the tile and the turn band do.

### 3.4 Contrast, computed with the WCAG formula

Every ink on its fill, at truecolor and at the 256-colour value (the same figure where the two values are equal). The floor is 4.5 for text and 3 for muted text and a hue. No figure is rendered; these are computed from the values above.

| Pair | Text | Muted | Question | Working | Failed | Fill against the page |
|------|------|-------|----------|---------|--------|-----------------------|
| dark chrome | 10.38 | 5.55 | 3.71 / 3.47 | 3.98 / 3.95 | 4.43 | 1.26 on `#1e1e1e`, 1.29 on the phone's `#1a1b26` |
| dark raised | 9.81 | 3.83 | 4.25 / 3.98 | 4.56 / 4.53 | 5.08 | 1.10 on `#1e1e1e`, 1.13 on `#1a1b26` |
| dark selection | 9.80 | 4.78 | 4.72 | 5.43 | 3.82 | 1.47 on `#1e1e1e`, 1.50 on `#1a1b26` |
| light chrome | 12.19 | 5.09 | 3.37 | 4.10 | 5.32 | 1.34 on `#fafafa` |
| light raised | 13.40 | 5.60 | 3.70 | 4.50 | 5.85 | 1.22 on `#fafafa` |
| light selection | 12.98 | 6.31 | 3.71 | 4.36 | 6.71 | 1.48 on `#fafafa` |

Failed on the raised surface was the page's `#e40014` in the synthesis. It measures 3.11 at truecolor but 2.80 at its 256 value 160, under the floor, so every surface takes 203 `#ff5f5f` for failed. The figures were computed for this design with the WCAG relative-luminance formula. Whether a 1.10 step reads on the operator's display is the one thing only a real window shows (section 11).

The dim weight is outside these figures. `row_closed` adds the dim weight to the muted ink at every tier, and the terminal decides how far dim fades an ink, so a closed row on a band draws a fainter ink than the muted figure says. The row's glyph and words carry its meaning, so the dim weight adds no meaning a reader could lose (P13).

### 3.5 Fills derived from the reported background

The review measured the fixed greys on four common dark themes and found the raised fill darker than the page, or level with it, on each: 1.03 on Gruvbox `#282828`, 1.06 on Dracula, 1.08 on One Dark and 1.01 on Solarized dark. The query already returns the real background, so at truecolor the fills come from it (ADR-011).

- **The rule.** Each fill is the reported background mixed toward white on a dark reply, or toward black on a light reply, by the least amount that reaches its target step over the page: raised 1.10, chrome 1.26 and selection 1.46 on dark, raised 1.21, chrome 1.33 and selection 1.47 on light. The mix keeps the background's hue, so a blue page gets blue-grey fills. The inks of each pair stay the values of 3.1 and 3.2.
- **The guard.** Before the first frame each pair is checked: its fill stands at least 1.05 from the page on the right side, its text at least 4.5 and every other ink at least 3. If any pair fails, no surface draws at all, and the frame is the page's, as at the 16-colour tier (P13). All or none keeps the look whole.
- **At 256 colours.** The derived fills have no index of their own, and the nearest grey of the 232 to 255 ramp fails the hue floor on three of the four themes (the question ink falls to 2.56 on Dracula's chrome). So at 256 the fixed greys stand, and the guard turns the surfaces off where they do not stand above the page. On all four themes below the fixed raised grey is darker than the page, so at 256 those themes draw today's frame.
- **No reply.** The fixed greys of 3.1 stand, unchecked against a page the app cannot see. D03 shows that case on a light page.

Every ink on its derived fill at truecolor, computed with the same formula as 3.4. Each figure meets its floor.

| Theme | Page | Pair | Fill | Step | Text | Muted | Question | Working | Failed |
|-------|------|------|------|------|------|-------|----------|---------|--------|
| Gruvbox | `#282828` | raised | `#2f2f2f` | 1.10 | 8.68 | 3.39 | 3.76 | 4.04 | 4.50 |
| Gruvbox | `#282828` | chrome | `#393939` | 1.28 | 9.08 | 4.86 | 3.24 | 3.48 | 3.88 |
| Gruvbox | `#282828` | selection | `#424242` | 1.47 | 8.66 | 4.23 | 4.17 | 4.80 | 3.38 |
| Dracula | `#282a36` | raised | `#2f313c` | 1.10 | 8.38 | 3.27 | 3.63 | 3.90 | 4.34 |
| Dracula | `#282a36` | chrome | `#383a45` | 1.26 | 8.88 | 4.75 | 3.17 | 3.41 | 3.79 |
| Dracula | `#282a36` | selection | `#42444e` | 1.47 | 8.35 | 4.07 | 4.02 | 4.62 | 3.25 |
| One Dark | `#282c34` | raised | `#2f333a` | 1.10 | 8.22 | 3.21 | 3.56 | 3.82 | 4.26 |
| One Dark | `#282c34` | chrome | `#383c43` | 1.26 | 8.71 | 4.66 | 3.11 | 3.34 | 3.72 |
| One Dark | `#282c34` | selection | `#42464d` | 1.48 | 8.17 | 3.99 | 3.94 | 4.52 | 3.18 |
| Solarized dark | `#002b36` | raised | `#09333d` | 1.11 | 8.77 | 3.42 | 3.80 | 4.08 | 4.54 |
| Solarized dark | `#002b36` | chrome | `#143c46` | 1.26 | 9.36 | 5.00 | 3.34 | 3.59 | 4.00 |
| Solarized dark | `#002b36` | selection | `#20464f` | 1.47 | 8.83 | 4.31 | 4.25 | 4.89 | 3.44 |
| Default dark | `#1e1e1e` | all three | 3.1's greys | 1.10, 1.26, 1.47 | as 3.4 | | | | |
| Default light | `#fafafa` | all three | 3.2's greys | 1.22, 1.34, 1.48 | as 3.4 | | | | |

The lowest figures are One Dark's: muted on raised at 3.21, question on chrome at 3.11 and failed on selection at 3.18. A theme lighter than these sits nearer the guard. Solarized light `#fdf6e3` derives `#e7e1d0`, `#ddd7c7` and `#d3cdbd`, with its lowest figure 3.28 (question on chrome).

---

## 4. THE SURFACE-SCOPED LOOK

This is the mechanism the peer review asked for (P1-1 of `research/review.md`). Without it a fill under today's roles draws a `DEFAULT` ink, `text`, `accent` or `unknown`, in the terminal's own foreground: dark text on `#262626` on a light terminal, 1.10 to 1.

- `Look::on(surface)` returns a look scoped to one surface. A component that draws inside a surface takes that look and calls `role` as it does today.
- Inside a scoped look, `role` resolves the role's ink through the pair: `Text`, `Accent`, `Unknown`, `BandText` and every ink with no hue map to the pair's `text`. `Stale` maps to `working`, so the top bar's stale warning keeps a warm ink on the chrome strip as it has a yellow one on the page. `Dim`, `Scheduled`, `Done`, `Stopped` and `Recurring` map to `muted`. `NeedsYou` maps to `question`, `Working` to `working`, `Error` and `Failed` to `failed`. The fill is the pair's `fill`.
- A role with its own `on` ink, the tile and the turn band, keeps its own pair inside a surface.
- Weights are unchanged: a bold role stays bold on a surface.
- A scoped look draws the page's style, unchanged, wherever `banded` is false: under mono, at the 16-colour tier and under `--ascii` (ADR-006). So those three frames are today's frames.
- The selection band is a surface like the others. A selected row inside the raised column takes the selection pair, because the innermost surface wins.
- `Surface` has four values: `Chrome`, `Raised`, `Selection` and `Ask`. `Ask` resolves through the chrome pair (section 8.3), so it needs no pair of its own.

The first check of DL-01 is the review's: at 256 and truecolor, no role drawn through any scoped look resolves its foreground to `Color::Reset`.

---

## 5. THE BACKGROUND QUERY (OSC 11)

The answer to question 1 is C with A as the fallback (ADR-002). lazygit ships the same rule, and the Orca PTY owner answers the query (`research/research.md` section 6).

- **When.** Once, at startup, after raw mode is on and before the first frame and the key loop. Only when stdin and stdout are both a terminal, the look is not mono and the tier is 256 or truecolor. Never under `--ascii`, because the surfaces do not draw there.
- **What is sent.** `ESC ] 11 ; ? ESC \` then `ESC [ c`, the primary device attributes query. Every terminal answers the second, so its reply marks the end of what the terminal will say.
- **How it is read.** From the terminal's file descriptor with `libc::poll`, before crossterm's event reader exists. `libc` is already a dependency, so nothing is added to `Cargo.toml` (REQ-007).
- **Timeout.** 200 ms in all. The read stops at the device attributes reply or at the timeout, whichever comes first.
- **Polarity.** A reply `rgb:RRRR/GGGG/BBBB` (any of 1 to 4 hex digits per channel) is scaled to 0 to 1. A relative luminance of 0.18 or above is light; under 0.18 is dark. 0.18 is where black text and white text have the same WCAG contrast on the background (`(L + 0.05)^2 = 0.0525`, so L is 0.179): from there up the dark inks of the light pairs read better than the light inks of the dark pairs. A mid grey such as `#808080` (0.22) is light, with black text at 5.32 against white at 3.95. No hysteresis band is needed, because the background is read once per start, so there is no second reading to flip against. A live switch in the theme list after start flips the pairs with the page inks, and a switch back to `system` after a skipped query takes the no-reply pairs (DL-12). The fills then derive from the same reply (section 3.5).
- **Silence.** No reply, a malformed reply or a timeout picks dark, the fallback of answer A.
- **A reply inside the window.** A terminal that answers the device query has answered the colour query first if it ever will, because terminals answer in order (Orca holds a colour query so that "a DA1 sentinel never overtakes the reply", `pty-query-asker-wait.ts`). So when the device attributes reply arrives inside the 200 ms, nothing more can arrive and the key loop starts clean.
- **A late reply.** On a link slower than 200 ms, ssh or a slow relay, both replies can arrive after the window. crossterm drops a late device attributes reply as an internal event, but it has no OSC parser: `ESC ] 11 ; rgb:1e1e/1e1e/1e1e ESC \` would become Alt+`]`, the digits, `;`, `r`, `g`, `b`, hex digits, `/` and Alt+`\` as key presses, and in this app digits pick tabs, `r` refreshes and `/` opens the command menu. So the input path in `src/event.rs` keeps a swallow rule (ADR-010):
  - It is armed only when the startup read ended on the timeout, before any device attributes reply.
  - While armed, an Alt+`]` key event opens a candidate. The events after it are buffered, not dropped, up to the first Alt+`\` (ST) or Ctrl+G (BEL), or 64 events, whichever comes first.
  - The buffer is discarded only when it validates as a complete OSC 11 reply: the digits `11`, then `;`, then `rgb:` with three slash-separated groups of 1 to 4 hex digits, then the terminator. Anything else, such as a real Alt+`]` typed by the user followed by ordinary keys, or 64 events with no terminator, is replayed to the key handler in order, the Alt+`]` first, so no key the user typed is lost.
  - If the startup read timed out inside a reply, after `ESC ]` and before its terminator, the swallow starts already open.
  - It drops one sequence. It disarms after that sequence or 2 seconds after the key loop starts, whichever comes first, so a later Alt+`]` from the keyboard is a key again. A reply later than 2 s is not swallowed. That is an accepted limit, because a link that slow also delays every key, and `BOTS_NO_BG_QUERY=1` or `--theme` avoids the query on such links.
- **Type-ahead is lost.** Bytes read inside the 200 ms window that are not part of a reply are dropped. A key pressed in the first 200 ms of a start does nothing, and the reader does not replay it.
- **The skip switch.** `BOTS_NO_BG_QUERY=1` in the environment skips the query and its window and takes the no-reply path: the fixed dark pairs, no wait and no swallow. The pty tests and 020.008's emulated harness set it, so each start does not pay 200 ms against a terminal that never answers, apart from the DL-02 tests that exercise the query. `src/main.rs` reads it, the one place the crate reads the environment, and passes it to `main_with_env`.
- **Override.** Once 020.005's `--theme` exists, `--theme dark` and `--theme light` skip the query and pick the polarity (DL-12).

---

## 6. SYNCHRONIZED OUTPUT (DEC MODE 2026)

- Each drawn frame is written between `CSI ? 2026 h` and `CSI ? 2026 l`, with crossterm 0.29.0's `BeginSynchronizedUpdate` and `EndSynchronizedUpdate`, so a wide redraw with fills never shows half painted.
- Only when stdout is a terminal. A test backend and a pipe see neither sequence.
- No query: a terminal that does not know the mode ignores it (P14).
- The bracket wraps the draws that already happen. It adds no frame and no timer (NFR-P01).
- If the draw fails between the two sequences, the end sequence is still written, so a terminal never stays in the mode.
- The bracket goes through the `Modes` trait of `src/terminal.rs` as a new `Mode::SyncUpdate`, so a recording double in a unit test sees each begin and end, and a test backend writes neither.
- A panic inside a frame goes through the panic hook to `leave_all`. While a bracket is open, `leave_all` writes `CSI ? 2026 l` first, before it leaves the other modes and the mouse capture, so a panic never leaves the screen frozen until the terminal's own timeout. `enter_all`, which re-enters the modes after a stop, never begins a bracket.

No mockup shows it, because no cell changes.

---

## 7. CHROME

The top bar only (ADR-004).

### Current

The top bar is one row of text on the terminal's background. The rule row under it carries the heavy `━` run under the active tab.

### Target

- The top bar row takes the chrome pair across its full width (DG-01).
- The active tab's run, from the column where its `━` underline starts to the column where it ends, stands on the page, so the tab joins the page under it (DG-02). Where the underline crosses the sidebar divider with `┯`, the cut ends with it.
- The rule row, the status row and the two footer rows stay on the page.

### Change

`src/components/header.rs` draws the row through `look.on(Surface::Chrome)`, and `src/components/tab_bar.rs` draws the active run through the page look. Mono and the 16-colour tier keep the bold label and the `━` run as today. At 46 columns the compact tab row still shows the active tab's label, so its cut-out reads as a tab (D06).

---

## 8. FILLS

Fills are allowed and rules are not (ADR-003). No border and no new rule is drawn anywhere.

### 8.1 Raised panels (DG-14)

The docked panel, the command menu and the help panel draw every cell of their rectangle under their accent rule on the raised pair, blank rows included. The rule stays as the edge. On the phone the panel is where the keys go, so this is its largest gain (D07).

### 8.2 The raised detail column (DG-15)

From 100 columns the detail rectangle beside the list stands on the raised pair, from the body's first row to its last, so list and detail read as two surfaces. On a tall narrow frame the docked detail under its rule takes the same pair (D06, from 28 body rows). At 92x12 no detail draws, so nothing changes (D08).

### 8.3 The filled ask (DG-07)

From 100 columns the open ask's whole block in the detail, however many lines it wraps to, draws on the chrome pair with no border, inside the raised rectangle less one column on each side, where the raised rectangle is the detail's text rectangle plus one column on the left and out to the body's right edge, so it is the one block the eye lands on (D01, D13). The ask and the selection band carry two meanings, what needs an answer and where the cursor is, so they take two fills, and the inset keeps the ask from touching a band that ends at the column's edge (ADR-012). The ask is painted on its rectangle in `src/components/pane_frame.rs`, because the detail is a `Paragraph`, which styles only the cells that hold a glyph. The dock shows the ask's lines without the fill, since the dock is one block.

### 8.4 State chips (DG-06)

A needs-you row's `●` and a failed row's `✗` draw on a one-cell chip of section 3.3. Quiet states keep the bare glyph. A chip costs no cell: it sits where the glyph already stands. At the 16-colour tier, under mono and under `--ascii` the glyph alone draws, as today.

### 8.5 The composer as an input editor (Warp's input editor)

Warp's input editor is a raised field at the foot of the window with its prompt and a hint. In Chat the composer's rectangle, from its top rule to its bottom rule and every input row between, stands on the raised pair across the body's width (D04, D09, DL-15).

- The prompt glyph `❯` stays bold, and the placeholder `Enter sends` stays as the hint on the input row, in the pair's muted ink.
- The input has three looks. Focused: the prompt in the accent ink and the rules in the typing weight. Resting: the muted row. Held: the reason in the muted ink and no caret. On a tier without fills the weight change alone carries them.
- The two rules stay where 009 drew them, now on the fill, with the bot name in the top rule. P5 allows no new rule, and the editor adds none.
- Under 8 body rows the composer is one bare row, as 009 drew it, and that row stands on the pair (D09).
- It costs no row and no column. Mono, 16 colours and `--ascii` draw today's composer.
- How the editor behaves, its keys, history and multi-line rules, stays with 020.003's TX-02, TX-11 and TX-27. This row changes only its look.

### 8.6 Chat exchanges as blocks (Warp's command blocks)

Warp draws each command with its output as one block. In Chat an exchange is an operator turn and the replies that answer it, up to the next operator turn. A reply with no operator turn above it, such as a scheduled run's output, is a block of its own (D04, D09, DL-16).

- Each exchange stands on the raised pair across the body's width, from its first line to the facts line of its last reply.
- The blank row between two exchanges stays on the page, so the gap between blocks is the divider. No rule is drawn (ADR-003).
- The operator turn keeps its own band inside the block, as a role with its own fill does (section 4).
- A working line and a failed turn draw inside their exchange's block with their own marks.
- A failed exchange keeps the raised pair, and its mark takes the failed chip of section 3.3, with no red fill.
- It costs no row and no column. Mono, 16 colours and `--ascii` draw today's turns, with the muted `❯` and the reply dot carrying every meaning (009's M57).

### 8.7 The welcome block

The Chat tab's welcome, the centred text an empty conversation shows, stands on the raised pair across its rectangle, with no rule and no row added (DL-17). Mono, 16 colours and `--ascii` draw today's welcome.

---

## 9. SELECTION BAND (DG-17, with DG-05 merged)

- The selected row draws on the selection pair from its first cell to the list's last, every line of the row, the gaps between spans included.
- In the lists, the command menu, the picker and the sidebar's shown bot (D13, D15, D17).
- The band is a new sheet role, `row_band`, which carries the selection fill. `row_selected` stays weight only. Five parts use `row_selected` as plain bold, `overlay_panel.rs`, `help_panel.rs`, `detail_block.rs`, `empty_state.rs` and the sidebar's weight, and a fill on it would band them all.
- The band is painted on the row's whole rectangle in `src/components/pane_frame.rs`, because a `Paragraph` styles only the cells that hold a glyph.
- The band follows the `❯`. When a panel holds the keys the list's selection mark is gone, as 009 drew it, and so is its band (D05, D15, D16). The sidebar's shown bot keeps its band while a panel is open, because its `▌` stays.
- The `❯` and the bold stay, so mono and the 16-colour tier draw today's selection.
- A chip on the band keeps its own pair (D01, row 5).
- It costs no row and no column and draws down to 24 columns (D18).

---

## 10. LINKS (OSC 8, DG-24)

URLs only, with an `http` and `https` scheme allow-list (ADR-005).

- A run of text in the detail and in a bot's reply that parses as an `http://` or `https://` URL is wrapped in an OSC 8 pair. Any other scheme, `javascript:` and `file:` included, writes none.
- The target is the URL as the bot wrote it, after `printable` has run, so no control character reaches the sequence.
- The pair is written into the link's first cell with ratatui-core 0.1.2's `CellDiffOption::ForcedWidth`, so the cell keeps its width. A ratatui span drops control characters, so the cell is written into the buffer after the paragraph is drawn, by the component that drew it.
- Written only when `TERM_PROGRAM` is one of `Orca`, `iTerm.app`, `WezTerm` and `ghostty`, the look is not mono and the frame is not `--ascii`. `src/main.rs` reads `TERM_PROGRAM` and passes it through `main_with_env` in `src/lib.rs`. Elsewhere the label draws as plain text (NFR-R01).
- A link changes no cell's text, so no mockup shows it. On the phone a tap reads the link; a label cut at 46 columns keeps its target.

---

## 11. TIERS, MONO, ASCII AND THE PHONE

| Look | What draws |
|------|------------|
| Truecolor, dark reply | Fills derived from the reply with the dark inks (section 3.5); on `#1e1e1e` the greys of D01, D04 to D09 and D13 to D18 |
| Truecolor, light reply | Fills derived from the reply with the light inks; on `#fafafa` the greys of D02 and D14 |
| 256 colours, dark or light reply | The fixed greys of the reply's polarity, or no surface where the guard of section 3.5 finds them not above the page |
| No reply, truecolor or 256 | The fixed dark pairs |
| Light terminal that does not answer | The dark pairs, readable and loud (D03) |
| 16 colours | No surface and no chip: today's frame (D12) |
| `NO_COLOR` or `TERM=dumb` | No colour at all: today's mono frame (D10) |
| `--ascii` | Colours as today, no surface and no chip: today's ASCII frame (D11, ADR-006) |
| Orca phone, 46x36 and 92x12 | Truecolor pairs derived from the reply. Every fill costs no row or column (D06 to D09) |

The phone row is inferred from Orca's source, not observed on a phone. The reply comes from the PTY owner and carries the host-wide viewer theme, not the phone view's own: "its viewer pushes one host-wide theme for all panes" (`orca-main/src/shared/terminal/pty/ingress/pty-owner-color-query-colors.ts`). So a host on a light theme gives a dark phone view the light pairs. `--theme dark` is the answer for that case (DL-12). Orca holds a colour query for about 20 ms (`ASKER_WAIT_MS = 20` in `pty-query-asker-wait.ts`), which is the startup cost there.

What only a real window shows: whether the 1.10 step between page and raised reads on the operator's display, whether the derived fills read on the operator's own theme, and the fallback order of the glyph fonts. macOS Terminal was not checked: 020.008's real-window harness opens and drives Terminal windows on the operator's desktop, which the overnight order rules out, so the check is skipped and saved for the operator (ADR-007). AC-011 carries it, so the build cannot close without it.

---

## 12. MOCKUPS

All 18 frames are in `design/mockups/frames.md`. Each is a body of 009's built design, or for D17 the crate's golden picker frame, with this design's surfaces laid over it by a `Fills:` line, so every word, glyph and position is the base frame's, and only fills change. `build.py` writes each frame's `.ans`, `.txt` and `.png`, and `build.py --check` prints `checked=18 stale=0` when the files match. The pages are `#1e1e1e` and `#fafafa`, where the derived fills of section 3.5 equal the fixed greys.

| ID | Name | Size | Shows |
|----|------|------|-------|
| D01 | activity-120x40 | 120x40 | Chrome top bar with the Activity tab cut out, the selection band on the selected row, the raised detail column with its open ask on the chrome pair one column in, and chips on the needs-you and failed glyphs |
| D02 | activity-120x40-light | 120x40 | The same frame on a light terminal that answered the query: the light pairs |
| D03 | activity-120x40-no-reply | 120x40 | The same frame on a light terminal that did not answer: the dark fallback pairs |
| D04 | chat-80x24 | 80x24 | Chat while typing: the chrome top bar with the Chat tab cut out, each exchange a raised block, the composer a raised input editor and the turn band kept |
| D05 | approval-140x40 | 140x40 | The approval panel raised under its accent rule, the sidebar's shown bot on its band and the inbox row with no band while the panel holds the keys |
| D06 | phone-activity-46x36 | 46x36 | Phone portrait: chrome, the full-width selection band, chips and the raised dock |
| D07 | phone-approval-46x36 | 46x36 | Phone portrait: the approval panel raised at the bottom |
| D08 | phone-wide-activity-92x12 | 92x12 | Phone landscape: chrome and the selection band, the same seven body rows |
| D09 | phone-wide-chat-92x12 | 92x12 | Phone landscape chat: chrome, the newest exchange as a raised block and the bare composer row raised |
| D10 | mono-140x40 | 140x40 | `NO_COLOR`: today's mono frame cell for cell |
| D11 | ascii-140x40 | 140x40 | `--ascii`: today's ASCII frame, no surface |
| D12 | colour-16-140x40 | 140x40 | 16 colours: today's frame, no fill |
| D13 | activity-140x40 | 140x40 | The operator's desktop window: sidebar, list and raised detail, the sidebar's shown bot and the list's selected row each on the band, the ask on the chrome pair and the chips |
| D14 | activity-140x40-light | 140x40 | The same desktop frame with the light pairs |
| D15 | command-menu-140x40 | 140x40 | The command menu raised under its rule with its selected entry on the band, the raised detail above it and no list band while the menu holds the keys |
| D16 | help-panel-140x40 | 140x40 | The help panel raised under its rule, the raised detail above it and the sidebar band |
| D17 | picker-80x24 | 80x24 | The Chat bot picker with the highlighted bot on the band across the full width |
| D18 | floor-24x8 | 24x8 | The 24x8 floor: chrome with the tab cut out, the band and the chips, no row or column spent |

Two cases are drawn by their 009 frames rather than by a frame here, because a fill does not change them: the bot page (009's M25, which has the same detail column as D13) and the keyboard-open phone frames (M49 to M53, the bottom rows of D06 and D07).

---

## 13. BUILD ROWS

The rows DL-01 to DL-17, their files, tests, verify commands and phone and mono forms are the table of `spec.md` section 3, the one copy. Order: DL-01, DL-02, DL-12, DL-03, DL-04, DL-05, DL-06, DL-07, DL-08, DL-09, DL-10, DL-15, DL-16, DL-17, DL-11, DL-13, DL-14. DL-12 follows DL-02 so that from the query's commit on, `--theme light` never draws light page inks under dark surfaces. Each code row has a test named `dl_NN_<what>`, so `ct dl_NN_` finds it. No value is lifted from a context repo: Orca, OpenMausBot, OpenBot, openhuman-tui and Warp are cited for token roles and patterns only, so no row writes `THIRD_PARTY_NOTICES.md`.

---

## 14. NOT IN THIS UNIT

- The status row and footer rows on the chrome pair (ADR-004 keeps the top bar only).
- The hairline rules DG-08 and DG-04 (ADR-003 holds them). The gaps between Chat blocks stand in for Warp's block dividers.
- The composer's behaviour: its keys, history and multi-line rules stay with 020.003's TX-02, TX-11 and TX-27. Its look is in (section 8.5).
- File paths as links (ADR-005).
- The mouse and hover states: TX-26 in 020.004 (ADR-008).
- The command palette's prefixes, DG-20, until TX-14 in 020.004 lands. The command menu itself is raised and banded (D15).
- The blank row above the composer, DG-11 (ADR-009).
- Images, sixel, kitty graphics and undercurl (`research/research.md` section 8).

---

## 15. APPROVAL RECORD

Approval is saved as a question for the operator at 07:00 on 2026-12-04 under Q110 and is not asked before then. The question offers three answers: approve the design as it stands, Warp rows included; approve it without the Warp rows DL-15 and DL-16, which leaves D04 and D09 as 009's M19 and M46 with the chrome top bar; or revise.

### Warp parity

The operator asked for a look "kinda like warp also". Each of Warp's marks, whether this design takes it, and why.

| Warp trait | In or out | Reason | Row |
|------------|-----------|--------|-----|
| Blocks: each command and its output as one card | In | Chat is the screen nearest to Warp. Each exchange stands on the raised pair and the gap between exchanges divides them, which costs no row or column and draws nothing in mono (section 8.6, ADR-013) | DL-16 |
| Input editor: a raised field with its prompt and a hint | In, look only | The composer stands on the raised pair with its bold `❯` and its `Enter sends` hint. Its behaviour stays with 020.003 (section 8.5, ADR-013) | DL-15 |
| Command palette | In part | The command menu is raised and its selected entry banded, as Warp's palette is (D15). Palette prefixes, DG-20, wait for TX-14 in 020.004 | DL-06, DL-08 |
| Hairline dividers between blocks | Out | P5 allows no new rule (ADR-003). The gap between raised blocks does the divider's work | None |
| Title chrome: a title bar and tab strip | In, top bar only | The top bar stands on the chrome pair with the active tab cut out to the page (section 7). A strip at the foot waits (ADR-004) | DL-04, DL-05 |

| Field | Value |
|-------|-------|
| **Mockups** | `design/mockups/D01-activity-120x40.png` to `D18-floor-24x8.png` |
| **Asked** | 07:00 on 2026-12-04, saved under Q110 |
| **Answer** | Approved as it stands, all 16 DL rows, with the Q110 choices ratified (Q116, about 07:30 on 2026-12-04) |
| **Approved** | Met |
