# Iteration 12: The ranked roadmap

## Focus
Final ranking. Consolidate verified scores, dependencies and grid results into a ranked shipping roadmap with waves, operator decisions and a falsifier for each recommendation.

## Actions Taken
1. Collected the verified score for every surviving opportunity and every dependency edge between them.
2. Ordered the work by dependency first, then score, then grid reach.
3. Wrote a falsifier for each first-wave item and named the four decisions that are the operator's.

## Findings
1. The ranked shipping order is not the score order. DG-12 scores 1.5 but must ship first because nine other opportunities need its surface inks; the score list is therefore a tie-breaker within a wave, not the roadmap. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:632]
2. Wave 0 is one item: DG-12, the surface role set, with `Reset` at the sixteen-colour tier and under mono. Everything that follows can then be a role change rather than a new code path. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:645]
3. Wave 1 is six small changes that together change the screen's first impression: DG-01 (top-bar chrome fill), DG-04 (pane rule replacing the title's blank row), DG-14 (raised overlay and palette), DG-15 (raised detail column and dock), DG-17 (selection band) and DG-23 (synchronized output). Five of the six are S, one is M, and only DG-17 needs the selection ink from wave 0. [SOURCE: .skilled/crates/bots-tui/src/components/header.rs:213] [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:146] [SOURCE: .skilled/crates/bots-tui/src/components/overlay_panel.rs:148]
4. Wave 2 is the wide-and-phone row work: DG-03 (window gutters), DG-05 (sidebar row fill), DG-06 (state chip), DG-08 (section rule), DG-02 (tab fills) and DG-09 (a named spacing constant). These are the changes a 140-column reader notices immediately and a phone reader mostly does not. [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:23] [SOURCE: .skilled/crates/bots-tui/src/components/sidebar.rs:312]
5. Wave 3 is optional polish: DG-11 (composer breathing row), DG-18 (palette focus edge), DG-20 (palette prefixes), DG-21 (palette preview) and DG-13 (the light/dark pair, which is the same lever 009 deferred to the theme work). None of them changes the desktop impression on its own. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209]
6. Four decisions belong to the operator, not to this research: DG-07 (a card border against the approved "no box anywhere"), DG-13 (whether a light terminal is a real target), DG-19 (mouse against the phone keyboard) and DG-24 (OSC 8 at the cost of a custom backend). They are listed with their evidence and excluded from the waves. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:324] [SOURCE: https://github.com/Alhadis/OSC8-Adoption]
7. Three opportunities are already built and are recorded as retired rather than ranked: DG-10 (the pane already insets one column), DG-16 (every weight already lives in the sheet) and DG-22 (the terminal cursor is already placed at the composer caret). Reporting them as work would have inflated the roadmap by three items. [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:96] [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:35] [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:202]
8. What would falsify the first wave: DG-01 if the chrome fill reads as a second body on a light terminal or drops muted text under 3:1; DG-04 if the rule takes the only separating row at eight body rows; DG-14 and DG-15 if the raised fill pushes muted text under 3:1 on light; DG-17 if a filled row makes the state chip or the focus mark vanish; DG-23 if any supported terminal shows a stale or torn frame; DG-12 if the added inks fail the sheet's tier sweep or change a mono frame. Each is checkable without a measurement run. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:660] [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md#L171-L212]

## The Ranked Roadmap

### Wave 0 — the prerequisite

| Rank | DG | Change | Value | Cost | Why first |
|---|---|---|---|---|---|
| 1 | DG-12 | Surface role set: chrome, canvas, raised, hairline, selection, focus; Reset at C16 and mono | High | M | Nine opportunities depend on it; it converts them from code paths into role changes |

### Wave 1 — the desktop impression (all small, five S and one M)

| Rank | DG | Change | Value | Cost | Grid reach |
|---|---|---|---|---|---|
| 2 | DG-01 | Top-bar chrome fill | High | S | Every width including the phone |
| 3 | DG-04 | Pane rule replacing the title's blank row | High | S | Every width; no row cost |
| 4 | DG-14 | Raised overlay and palette | High | S | Every width at Rgb |
| 5 | DG-15 | Raised detail column and dock | High | S | Wide column and phone dock |
| 6 | DG-17 | Full-row selection band | High | M | Every width |
| 7 | DG-23 | Synchronized output around each draw | High | S | Phone and desktop; ignored when unsupported |

### Wave 2 — the wide-screen row work

| Rank | DG | Change | Value | Cost | Grid reach |
|---|---|---|---|---|---|
| 8 | DG-03 | Window edge gutters | Medium | S | 100+ columns |
| 9 | DG-05 | Sidebar marked-row fill | Medium | S | 132+ columns |
| 10 | DG-06 | State chip behind the marker cell | Medium | S | Every width |
| 11 | DG-08 | Section rule replacing the blank line | Medium | S | 100+ columns |
| 12 | DG-02 | Tab fills in the full forms | High | M | 80+ columns |
| 13 | DG-09 | Named spacing constant | Low | S | No visual change |

### Wave 3 — optional polish

| Rank | DG | Change | Value | Cost | Grid reach |
|---|---|---|---|---|---|
| 14 | DG-11 | Composer breathing row | Low | S | 20+ body rows |
| 15 | DG-18 | Palette focus edge | Low | S | Overlay and palette |
| 16 | DG-20 | Scoped palette prefixes | Medium | M | Every width |
| 17 | DG-21 | Palette preview column | Medium | M | 120+ columns |
| 18 | DG-13 | Light/dark surface pair | High | L | Opt-in |

### Operator decisions (not ranked)

| DG | Change | The decision |
|---|---|---|
| DG-07 | Boxed `Ask` card | A border against the approved "no box anywhere" |
| DG-13 | Light/dark pair | Whether a light terminal is a real target, or waits for the theme work 009 named |
| DG-19 | `--mouse` | Row click and wheel scroll at the cost of the phone's keyboard tap and text selection |
| DG-24 | OSC 8 links | Tappable links on the phone at the cost of a custom backend |

### Retired (already built)

| DG | Why |
|---|---|
| DG-10 | Every split already insets its list by one column; the sidebar split is deliberately flush |
| DG-16 | Every weight already lives in the sheet; components name roles |
| DG-22 | The terminal cursor is already positioned at the composer caret, and the composer rule already turns accent while typing |

## Questions Answered
- How do the changes rank, what ships first, what needs an operator decision, and what would prove a first-wave recommendation wrong?

## Questions Remaining
- None that this research can answer. The four operator decisions and the light-terminal target are the operator's.

## Ruled Out
- Shipping DG-13 with wave 1: it is the only L and it depends on a decision about light terminals.
- Counting the three retired opportunities as work: they are already built.

## Dead Ends
- Trying to put DG-12 and DG-17 in the same wave: the selection band needs the selection ink first.
- Trying to rank by score alone: it would put DG-14 and DG-15 before the surface roles they need.

## Edge Cases
- Ambiguous input: the waves assume one operator; a parallel team could take wave 0 and wave 1's rule-based items (DG-04, DG-23) at once.
- Contradictory evidence: DG-01 and DG-12 depend on a background the app does not know; the design answers with tier-gated fills and a mono Reset, not with a terminal query.
- Missing dependencies: none beyond DG-12.
- Partial success: none.

## Sources Consulted
- All prior iterations and their sources
- .skilled/crates/bots-tui/src/style/look.rs
- .skilled/crates/bots-tui/src/style/metrics.rs
- .skilled/crates/bots-tui/src/components/header.rs
- .skilled/crates/bots-tui/src/components/pane_frame.rs
- .skilled/crates/bots-tui/src/components/overlay_panel.rs
- .skilled/crates/bots-tui/src/components/sidebar.rs
- 009 visual-spec sections 9, 11.4 and 17

## Assessment
- New information ratio: 0.30
- Questions addressed: final ranking, shipping order, falsifiers
- Questions answered: the ranking question

## Reflection
- What worked and why: ordering by dependency before score produced a roadmap that can actually be executed; score-only ordering would have put a dependent item first.
- What did not work and why: the first score pass over-rated three already-built items; verification removed them, which is why the roadmap has 18 items rather than 21.
- What I would do differently: write the falsifier at the moment a plan seed is written, not at the end, because a seed without a falsifier is a wish.

## Recommended Next Focus
Synthesis: compile the ranked roadmap, the evidence, the matrix and the eliminated alternatives into the canonical research document, then close the run.
