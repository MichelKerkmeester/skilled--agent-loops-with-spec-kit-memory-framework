# Iteration 1: As built today — the bots-tui screen as it actually draws

## Focus
Frontier node F-1-001. Read the shipped crate, not the plan: what the bots-tui app draws today for chrome, lists, cards, spacing, palette, surfaces, glyphs, focus, the palette and the composer, and where the result already reads like a desktop app rather than a plain terminal.

## Actions Taken
1. Listed the crate and sized every source file (31,266 lines of Rust in `src/`) plus the design docs and tests.
2. Read the frame, band, rule, top-bar, tab-bar, pane-frame, panel, sidebar, detail-block, activity-row, composer, scroll-marker and status-line modules with line numbers.
3. Read the style sheet, the look model, the theme/palette resolver, the metrics constants and the terminal mode guard.
4. Read the approved 009 visual spec (sections 3, 4, 5, 6, 7, 8, 9, 11.2, 11.4, 16, 17, 18) and the 010 style-model sections for the intended versus built comparison.
5. Searched the whole crate for pointer, hover, graphics-protocol, hyperlink and synchronized-output support.

## Findings
1. Window chrome is five full-width bands and nothing else: a one-row top bar, a one-row rule, the body, a one-row status row and two footer rows, with `CHROME_ROWS = 5` deciding the body height. There is no outer bezel, no second title row and no border around the terminal's own edge, so the terminal window is the app window. [SOURCE: .skilled/crates/bots-tui/src/layout/frame.rs:72] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:19]
2. The top bar is typographic, not a tab strip: the brand, then `digit + label` per tab, a muted digit, a bold active label, and a right-aligned bot count or warning. The active tab is marked by weight plus a heavy `━` run on the rule row beneath it, and the rule meets the sidebar divider with `┬` or `┯`. There is no tab background, pill, separator or rounded corner anywhere. [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:22] [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:182] [SOURCE: .skilled/crates/bots-tui/src/components/rule.rs:32]
3. The only drawn vertical line is the sidebar divider: a single `│` column with a blank column on each side, present only at 132 columns and wider, joined to the rule row by a tee glyph. Panes below it draw their own divider only when the layout gives them a detail column. [SOURCE: .skilled/crates/bots-tui/src/layout/frame.rs:104] [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:133] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:23]
4. Cards and blocks are not boxes. The sheet declares `Borders { panel: PLAIN }` but the bordered `Block` is used only for floating panels, while the detail page is a flat column of lines separated by single blank rows and section headings. The docked panel's only frame is a full-width bold rule. "No box anywhere" is the approved design, not an omission. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:106] [SOURCE: .skilled/crates/bots-tui/src/components/panel.rs:27] [SOURCE: .skilled/crates/bots-tui/src/components/detail_block.rs:273] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209]
5. There is no surface system: every role is an ink (foreground) plus optional weight, and only two roles carry a background at all, the bot initial tile and the operator turn band. `row_selected` is `on_top().bold()`, a patch with no ink, so a selected row keeps the surface underneath it and gains only weight. Under mono all thirteen colours resolve to `Reset`, leaving the glyph and the word to carry every meaning. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50] [SOURCE: .skilled/crates/bots-tui/src/style/mod.rs:32] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:484]
6. Rhythm is metric-driven and coarse: sidebar 29 columns at 132+, list 48 columns, detail column from 100 columns, detail band 48 with 47 usable columns, four docked detail lines from 28 body rows, and a composer that grows to five rows. Vertical rhythm is one blank line between blocks; there is no intra-pane padding, no inset, and no gap scale beyond the constants. [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:31] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:41] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:49] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:85]
7. Typography inside cells is one binary pair, bold or dim, plus italic at every tier and the 16-colour-only variants; there is no weight scale, no letter-spacing and no font control. The glyph set is 24 hand-picked Unicode symbols, each with an ASCII stand-in, and the box-drawing vocabulary is limited to `─ │ ┬ ┯ ━`; no Nerd Font private-use codepoint is used anywhere. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:79] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:557] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:587]
8. There is no pointer path at all: no mouse event, no `EnableMouseCapture`, no hover state, and no hit-testing. The terminal guard enables only raw mode, the alternate screen, bracketed paste, the hidden cursor and the title stack, and selection is expressed by a `❯` at the row's first column plus bold on the name. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:36] [SOURCE: .skilled/crates/bots-tui/src/components/activity_row.rs:86] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:324]
9. The palette and composer are the most desktop-like parts of the app: the command menu is a bottom-docked panel with a `/filter` line, a marked selection, a confirm line and a "Nothing matches" state, and the chat composer is two muted rules that only change the `❯` to bold while typing, so nothing shifts when focus changes hands. [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:29] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:58] [SOURCE: .skilled/crates/bots-tui/src/components/composer.rs:196]
10. Terminal richness is thin: the only sequence written outside the frame is the OSC 2 title, colour tier comes from `COLORTERM`/`TERM`, and `NO_COLOR` only adds mono when non-empty. There is no synchronized-output guard, no OSC 8 link, no kitty graphics or sixel, no undercurl, and no capability query of any kind. [SOURCE: .skilled/crates/bots-tui/src/app.rs:106] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:124] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:134] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:108]
11. The parts that already read desktop-grade are structural rather than decorative: a persistent bots sidebar at 132+ columns, a master-detail list with a fixed detail band, a top bar with tabs and a right-aligned status field, a bottom status row with a right-aligned notice, a two-line key hint footer, a command palette and a framed composer. The parts that still read plain terminal are the absent window frame, absent cards and elevation, absent hover and pointer, absent scrollbars (only `↑`/`↓` count markers), flat single-surface colour, and one-weight typography. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:107] [SOURCE: .skilled/crates/bots-tui/src/components/scroll_marker.rs:26] [SOURCE: .skilled/crates/bots-tui/src/components/status_line.rs:216]

## Questions Answered
- As built today, after the 009 redesign and the 010 style sheet and component library, what does the bots-tui terminal app draw for window chrome, the header, panes and dividers, cards and lists, spacing, palette roles and surfaces, glyphs and box drawing, focus and mouse, the palette and the composer, and where does it already read like a desktop app and where does it still read like a plain terminal?

## Questions Remaining
- 5 of 6 seeded questions remain open: Warp's public visual language, the two context-repo groups, TUI references, and terminal protocols plus phone/mono degradation.

## Ruled Out
- Reading the 009/010 packets as a description of the build: the docs describe target and history, so every claim here was re-read from the crate source at the cited line.
- Treating absence of cards, mouse or background surfaces as a defect: 009 explicitly decided "no box anywhere" and left mouse to a later opt-in, so those are ranked as opportunities against the desktop look, not as regressions.

## Dead Ends
- Searching for hover or pointer state in `event.rs`/`keys.rs` produced nothing; the app has no pointer input path, so any hover recommendation has to start at the terminal mode guard.
- Searching for a bordered-card renderer outside `panel.rs` produced nothing; the only `Block::bordered()` call site is the overlay panel box.

## Edge Cases
- Ambiguous input: none. The focus named the crate and the two design packets explicitly.
- Contradictory evidence: the 009 spec's "no box anywhere" conflicts with the desktop-app goal a reader may expect; recorded as a design decision to respect, not a contradiction to resolve.
- Missing dependencies: none. All sources were local and readable.
- Partial success: none. Five research actions completed; no tool failure.

## Sources Consulted
- .skilled/crates/bots-tui/src/layout/frame.rs
- .skilled/crates/bots-tui/src/style/metrics.rs
- .skilled/crates/bots-tui/src/style/sheet.rs
- .skilled/crates/bots-tui/src/style/look.rs
- .skilled/crates/bots-tui/src/style/mod.rs
- .skilled/crates/bots-tui/src/components/tab_bar.rs
- .skilled/crates/bots-tui/src/components/header.rs
- .skilled/crates/bots-tui/src/components/rule.rs
- .skilled/crates/bots-tui/src/components/pane_frame.rs
- .skilled/crates/bots-tui/src/components/panel.rs
- .skilled/crates/bots-tui/src/components/detail_block.rs
- .skilled/crates/bots-tui/src/components/activity_row.rs
- .skilled/crates/bots-tui/src/components/sidebar.rs
- .skilled/crates/bots-tui/src/components/composer.rs
- .skilled/crates/bots-tui/src/components/palette_panel.rs
- .skilled/crates/bots-tui/src/components/scroll_marker.rs
- .skilled/crates/bots-tui/src/components/status_line.rs
- .skilled/crates/bots-tui/src/terminal.rs
- .skilled/crates/bots-tui/src/app.rs
- .skilled/crates/bots-tui/src/lib.rs
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md
- .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md

## Assessment
- New information ratio: 0.90
- Questions addressed: F-1-001 built-state survey
- Questions answered: F-1-001

## Reflection
- What worked and why: reading the smallest primitive first (the frame bands, then the sheet, then one component at a time) produced a model of the screen where every later claim had a line to cite, and it exposed that the visual system is a text-and-weight system rather than a box-and-surface one.
- What did not work and why: grep for mouse and hover found nothing because the crate has no pointer path; that absence is the finding, but it cost a search that a read of `terminal.rs`'s `Mode` enum would have answered faster.
- What I would do differently: read `metrics.rs` before the components, because its constants explain the whole responsive grammar (sidebar, list, detail, dock) in 88 lines.

## Recommended Next Focus
Frontier node F-1-002: Warp's public documentation, blog and changelog for the visual grammar of blocks, the input editor, tabs and panes, themes and surfaces, spacing and typography, focus and hover, with a URL for each claim and a note on which of them ratatui can draw in cells.
