---
title: "Design: a desktop-grade look for bots-ui"
description: "The stage 3 design of 020.011: three surface pairs with a surface-scoped look, the background query that picks their polarity, synchronized output, the chrome strip, raised panels and detail, the selection band, state chips, a filled ask and OSC 8 links, with the mockups that wait for the operator's approval."
trigger_phrases:
  - "desktop grade look design"
  - "bots ui surface pairs"
  - "desktop look mockups approval"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# A desktop-grade look for bots-ui

The operator asked on 2026-12-03 for a terminal app that "looks more like a dedicated desktop app visually like the repo's in context whilst still being a terminal, kinda like warp also" (Q108). This design turns the ranked synthesis in `research/research.md` into values, rules, mockups and build rows. It keeps every key, every read, every glyph and every word of 020.009's design, and adds depth with fills only. Nothing is built until the approval record at the end reads Met, and the build waits for 020.010 cut 2 in PD-1's order.

A citation DG-NN is a row of `research/research.md`. A build row DL-NN is a row of `spec.md` section 3, the one copy of the build rows. Paths are relative to `.skilled/crates/bots-tui/` and name the layout 020.010 cut 1 left: `src/style/`, `src/components/`, `src/screens/`, `src/layout/` and `src/text/`. If 020.010 cut 2 moves a file, the build row names the moved path in its commit and the row's meaning does not change.

---

## 1. PURPOSE AND INPUTS

- Unit folder (F): `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look`
- Base head of this design: `c7f509e1ce3`, the crate as the synthesis read it (no crate file changed since `dcb270ff343`).
- Inputs: `research/research.md` with its review fixes (`research/review.md`), 009's `design/visual-spec.md` for the principles P1 to P11, and the seven answers of ADR-002 to ADR-008, taken under the epic's overnight order Q110 and awaiting the operator at 07:00.
- Mockups: `design/mockups/frames.md`, built by `design/mockups/build.py` through a copy of 009's `render_sfmono.py` in SF Mono Medium 15, a cell of 18 by 36 pixels.

What a desktop app has that the app lacks today is depth: every region stands on the terminal's own background. This design adds three surfaces and a selection band, and nothing that costs a row, a column, a key or a meaning.

---

## 2. PRINCIPLES

009's P1 to P11 stand. Two readings are added, both from the Q110 answers.

| ID | Principle |
|----|-----------|
| P5 | No box anywhere, and a rule only where the keys change hands. A fill is not a box: a region may stand on a surface with no border (ADR-003). |
| P12 | A surface is a pair. Every fill carries its own text, muted and hue inks, and every role drawn inside it resolves against those inks, never against the terminal's own foreground. |
| P13 | Colour only repeats. At the 16-colour tier, under `NO_COLOR` mono and under `--ascii` the frame is today's frame cell for cell. A fill never carries a meaning a glyph, a weight or a word does not. |
| P14 | A protocol is used only where its absence is harmless. A sequence a terminal ignores is safe. A query is sent once, before the key loop, and its silence picks the safe answer. |

---

## 3. SHEET KEYS AND SURFACE PAIRS

Three surfaces and two chips. Each value is a 256-colour index and a truecolor value, and every surface ink is `DEFAULT` at the 16-colour tier, so no fill draws there. The dark pairs are the default. The light pairs draw when the background query of section 5 reports a light background.

New sheet keys, in `src/style/sheet.rs`: one `Pair` per surface and polarity, each with the six inks `fill`, `text`, `muted`, `question`, `working` and `failed`, held in a `Surfaces { dark, light }` block beside `colors`. The chips are four inks in `colors`: `chip_question`, `chip_question_text`, `chip_failed` and `chip_failed_text`.

### 3.1 Dark pairs, the default

| Surface | Fill | Text | Muted | Question | Working | Failed | Where it draws |
|---------|------|------|-------|----------|---------|--------|----------------|
| chrome | 236 `#303030` | 254 `#e4e4e4` | 248 `#a8a8a8` | 166 `#ea580c` | 136 `#be8104` | 203 `#ff5f5f` | The top bar row (DL-04) |
| raised | 235 `#262626` | 252 `#d0d0d0` | 244 `#808080` | 166 `#ea580c` | 136 `#be8104` | 203 `#ff5f5f` | Docked panels, the command menu, help (DL-06), the detail column and dock (DL-07) |
| selection | 237 `#3a3a3a` | 255 `#eeeeee` | 248 `#a8a8a8` | 208 `#ff8700` | 178 `#d7af00` | 203 `#ff5f5f` | The selected row (DL-08) and the open ask (DL-10) |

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

---

## 4. THE SURFACE-SCOPED LOOK

This is the mechanism the peer review asked for (P1-1 of `research/review.md`). Without it a fill under today's roles draws a `DEFAULT` ink, `text`, `accent` or `unknown`, in the terminal's own foreground: dark text on `#262626` on a light terminal, 1.10 to 1.

- `Look::on(surface)` returns a look scoped to one surface. A component that draws inside a surface takes that look and calls `role` as it does today.
- Inside a scoped look, `role` resolves the role's ink through the pair: `Text`, `Accent`, `Unknown`, `Stale`, `BandText` and every ink with no hue map to the pair's `text`. `Dim`, `Scheduled`, `Done`, `Stopped` and `Recurring` map to `muted`. `NeedsYou` maps to `question`, `Working` to `working`, `Error` and `Failed` to `failed`. The fill is the pair's `fill`.
- A role with its own `on` ink, the tile and the turn band, keeps its own pair inside a surface.
- Weights are unchanged: a bold role stays bold on a surface.
- A scoped look draws the page's style, unchanged, wherever `banded` is false: under mono, at the 16-colour tier and under `--ascii` (ADR-006). So those three frames are today's frames.
- The selection band is a surface like the others. A selected row inside the raised column takes the selection pair, because the innermost surface wins.

The first check of DL-01 is the review's: at 256 and truecolor, no role drawn through any scoped look resolves its foreground to `Color::Reset`.

---

## 5. THE BACKGROUND QUERY (OSC 11)

The answer to question 1 is C with A as the fallback (ADR-002). lazygit ships the same rule, and the Orca PTY owner answers the query (`research/research.md` section 6).

- **When.** Once, at startup, after raw mode is on and before the first frame and the key loop. Only when stdin and stdout are both a terminal, the look is not mono and the tier is 256 or truecolor. Never under `--ascii`, because the surfaces do not draw there.
- **What is sent.** `ESC ] 11 ; ? ESC \` then `ESC [ c`, the primary device attributes query. Every terminal answers the second, so its reply marks the end of what the terminal will say.
- **How it is read.** From the terminal's file descriptor with `libc::poll`, before crossterm's event reader exists. `libc` is already a dependency, so nothing is added to `Cargo.toml` (REQ-007).
- **Timeout.** 200 ms in all. The read stops at the device attributes reply or at the timeout, whichever comes first.
- **Polarity.** A reply `rgb:RRRR/GGGG/BBBB` (any of 1 to 4 hex digits per channel) is scaled to 0 to 1. Relative luminance of 0.5 or above is light; under 0.5 is dark.
- **Silence.** No reply, a malformed reply or a timeout picks dark, the fallback of answer A.
- **A late reply.** A terminal that answers the device query has answered the colour query first if it ever will, so a reply cannot arrive after the key loop starts. A terminal that answers neither inside 200 ms is treated as dark. This is the 009 concern, a reply among the keys, and this ordering is what answers it.
- **Override.** Once 020.005's `--theme` exists, `--theme dark` and `--theme light` skip the query and pick the polarity (DL-12).

---

## 6. SYNCHRONIZED OUTPUT (DEC MODE 2026)

- Each drawn frame is written between `CSI ? 2026 h` and `CSI ? 2026 l`, with crossterm 0.29.0's `BeginSynchronizedUpdate` and `EndSynchronizedUpdate`, so a wide redraw with fills never shows half painted.
- Only when stdout is a terminal. A test backend and a pipe see neither sequence.
- No query: a terminal that does not know the mode ignores it (P14).
- The bracket wraps the draws that already happen. It adds no frame and no timer (NFR-P01).
- If the draw fails between the two sequences, the end sequence is still written, so a terminal never stays in the mode.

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

From 100 columns the open ask in the detail, the question line and the line under it, draws on the selection pair to the column's width, with no border, so it is the one block the eye lands on (D01). The dock shows the ask's lines without the fill, since the dock is one block.

### 8.4 State chips (DG-06)

A needs-you row's `●` and a failed row's `✗` draw on a one-cell chip of section 3.3. Quiet states keep the bare glyph. A chip costs no cell: it sits where the glyph already stands. At the 16-colour tier, under mono and under `--ascii` the glyph alone draws, as today.

---

## 9. SELECTION BAND (DG-17, with DG-05 merged)

- The selected row draws on the selection pair from its first cell to the list's last, every line of the row, the gaps between spans included.
- In the lists, the command menu, the picker and the sidebar's shown bot.
- The `❯` and the bold stay, so mono and the 16-colour tier draw today's selection.
- A chip on the band keeps its own pair (D01, row 5).
- It costs no row and no column and draws down to 24 columns.

---

## 10. LINKS (OSC 8, DG-24)

URLs only, with an `http` and `https` scheme allow-list (ADR-005).

- A run of text in the detail and in a bot's reply that parses as an `http://` or `https://` URL is wrapped in an OSC 8 pair. Any other scheme, `javascript:` and `file:` included, writes none.
- The target is the URL as the bot wrote it, after `printable` has run, so no control character reaches the sequence.
- The pair is written into the link's first cell with ratatui-core 0.1.2's `CellDiffOption::ForcedWidth`, so the cell keeps its width.
- Written only when `TERM_PROGRAM` is one of `Orca`, `iTerm.app`, `WezTerm` and `ghostty`, the look is not mono and the frame is not `--ascii`. Elsewhere the label draws as plain text (NFR-R01).
- A link changes no cell's text, so no mockup shows it. On the phone a tap reads the link; a label cut at 46 columns keeps its target.

---

## 11. TIERS, MONO, ASCII AND THE PHONE

| Look | What draws |
|------|------------|
| Truecolor or 256, dark reply or no reply | The dark pairs (D01, D04 to D09) |
| Truecolor or 256, light reply | The light pairs (D02) |
| Light terminal that does not answer | The dark pairs, readable and loud (D03) |
| 16 colours | No surface and no chip: today's frame (D12) |
| `NO_COLOR` or `TERM=dumb` | No colour at all: today's mono frame (D10) |
| `--ascii` | Colours as today, no surface and no chip: today's ASCII frame (D11, ADR-006) |
| Orca phone, 46x36 and 92x12 | Truecolor dark pairs. Every fill costs no row or column (D06 to D09) |

What only a real window shows: whether the 1.10 step between page and raised reads on the operator's display, and the fallback order of the glyph fonts. macOS Terminal was not checked: 020.008's real-window harness opens and drives Terminal windows on the operator's desktop, which the overnight order rules out, so the check is skipped and saved for the operator (ADR-007).

---

## 12. MOCKUPS

All 12 frames are in `design/mockups/frames.md`. Each is a body of 009's built design with this design's surfaces laid over it by a `Fills:` line, so every word, glyph and position is 009's, and only fills change. `build.py` writes each frame's `.ans`, `.txt` and `.png`, and `build.py --check` prints `checked=12 stale=0` when the files match.

| ID | Name | Size | Shows |
|----|------|------|-------|
| D01 | activity-120x40 | 120x40 | Chrome top bar with the Activity tab cut out, the selection band on the selected row, the raised detail column with its open ask on the selection pair, and chips on the needs-you and failed glyphs |
| D02 | activity-120x40-light | 120x40 | The same frame on a light terminal that answered the query: the light pairs |
| D03 | activity-120x40-no-reply | 120x40 | The same frame on a light terminal that did not answer: the dark fallback pairs |
| D04 | chat-80x24 | 80x24 | Chat while typing: the chrome top bar with the Chat tab cut out, the turn band and composer as today |
| D05 | approval-140x40 | 140x40 | The approval panel raised under its accent rule |
| D06 | phone-activity-46x36 | 46x36 | Phone portrait: chrome, the full-width selection band, chips and the raised dock |
| D07 | phone-approval-46x36 | 46x36 | Phone portrait: the approval panel raised at the bottom |
| D08 | phone-wide-activity-92x12 | 92x12 | Phone landscape: chrome and the selection band, the same seven body rows |
| D09 | phone-wide-chat-92x12 | 92x12 | Phone landscape chat: chrome only |
| D10 | mono-140x40 | 140x40 | `NO_COLOR`: today's mono frame cell for cell |
| D11 | ascii-140x40 | 140x40 | `--ascii`: today's ASCII frame, no surface |
| D12 | colour-16-140x40 | 140x40 | 16 colours: today's frame, no fill |

---

## 13. BUILD ROWS

The rows DL-01 to DL-14, their files, tests and verify commands are the table of `spec.md` section 3, the one copy. Order: DL-01, DL-02, DL-03, DL-04, DL-05, DL-06, DL-07, DL-08, DL-09, DL-10, DL-11, DL-12, DL-13, DL-14. Each code row has a test named `dl_NN_<what>`, so `ct dl_NN_` finds it. No value is lifted from a context repo: Orca, OpenMausBot, OpenBot and openhuman-tui are cited for token roles and patterns only, so no row writes `THIRD_PARTY_NOTICES.md`.

---

## 14. NOT IN THIS UNIT

- The status row and footer rows on the chrome pair (ADR-004 keeps the top bar only).
- The hairline rules DG-08 and DG-04 (ADR-003 holds them).
- File paths as links (ADR-005).
- The mouse and hover states: TX-26 in 020.004 (ADR-008).
- Palette prefixes, DG-20, until TX-14 in 020.004 lands.
- The blank row above the composer, DG-11 (ADR-009).
- Images, sixel, kitty graphics and undercurl (`research/research.md` section 8).

---

## 15. APPROVAL RECORD

`visual-spec.md` ends with this table. Approval is saved as a question for the operator at 07:00 on 2026-12-04 under Q110 and is not asked before then.

| Field | Value |
|-------|-------|
| **Mockups** | `design/mockups/D01-activity-120x40.png` to `D12-colour-16-140x40.png` |
| **Asked** | Pending, saved for 07:00 on 2026-12-04 (Q110) |
| **Answer** | Pending |
| **Approved** | Pending |
