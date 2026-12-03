# Iteration 11: The phone and mono matrix

## Focus
Degradation. For every surviving opportunity, state the exact behaviour at 24-46 columns, at an 11-row body (a 16-row phone with the keyboard open), at 140 columns, and under `NO_COLOR` mono, and flag the ones that cannot hold.

## Actions Taken
1. Recomputed the band math from the crate's constants: five chrome rows, a 24-column and 8-row floor, a 132-column sidebar, a 100-column detail column, a 28-row dock, an 8-row composer frame and a 28-row chat ask fold.
2. Walked each surviving opportunity through the four grids and mono.
3. Cross-checked the two contested opportunities against the 009 decisions they touch.

## Findings
1. At 24-46 columns only two chrome changes survive: the top-bar fill (DG-01) and the pane-title rule (DG-04). Tab fills (DG-02) collapse because the tab row falls to its compact-bare form with digits only, and the gutter (DG-03), sidebar fill (DG-05), ask card (DG-07) and palette preview (DG-21) never reach their thresholds. [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:67] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:12]
2. At an 11-row body the dock (28 rows), the chat ask fold (28 rows) and the composer breathing row (20 rows) are all off, while the composer frame (8 rows) and the pane rule stay. On the phone, block treatment is therefore limited to per-row chips (DG-06) and the selection band (DG-17). [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:49] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:78]
3. At 140 columns every surviving opportunity draws, and the wide-only wins are the sidebar fill (DG-05), the window gutters (DG-03), the ask card (DG-07), the detail surface (DG-15) and the palette preview (DG-21). A desktop user sees the full set; a phone sees the row-level set. [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:23]
4. Under mono every background change collapses to weights by construction: `Look::role` rebuilds the style with modifiers only, so DG-01, DG-02, DG-05, DG-06, DG-12, DG-14, DG-15 and DG-17 all draw exactly their pre-change mono frames unless the design names a weight or glyph to carry the meaning. That is a single requirement covering eight opportunities. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:645]
5. DG-13's `system` default must leave surfaces at `Reset`: the app cannot learn the terminal's background without an OSC 11 query and a reply that arrives among keystrokes, so a light or dark pair is the only honest way to get elevation polarity right, and it is opt-in. [SOURCE: .skilled/crates/bots-tui/src/style/mod.rs:32] [SOURCE: openhuman-main/crates/openhuman-tui/src/theme.rs:61]
6. DG-19's phone cost is concrete and already weighed by 009: enabling click reporting takes the tap that opens the soft keyboard, the swipe to Orca's own sidebar and drag text selection. It can only ship off by default. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:324]
7. DG-24's phone payoff is real because Orca registers an OSC 8 tap handler, but at 42 columns a URL label is usually clipped, so only short labels (an item id, a run id, a short path) would be tappable; long URLs would need a shortened label anyway. [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts:25] [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:96]
8. Two opportunities cannot be ranked without an operator decision: DG-07 (a card border against 009's "no box anywhere") and DG-19 (mouse against the phone keyboard). Both are recorded as contested rather than ranked, and both are excluded from the top tier. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:324]
9. DG-23 and DG-09 are the only opportunities with no grid behaviour at all: synchronized output is a frame-timing change and the spacing constants are a naming change, so neither can degrade a phone or a mono screen. [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:19]

## The Matrix

| DG | 24-46 cols | 11-row body | 140 cols | Mono |
|---|---|---|---|---|
| DG-01 top-bar fill | Draws; one row of chrome | Draws; unchanged | Draws | No fill; heavy active-tab rule carries |
| DG-02 tab fills | Dropped (compact-bare digits) | Draws in full forms only | Draws | Bold label plus heavy rule |
| DG-03 gutters | Dropped (<80) | Dropped (<80) | Draws | Rule glyph |
| DG-04 pane rule | Draws; replaces the blank row | Draws; replaces the blank row | Draws | Rule glyph |
| DG-05 sidebar fill | Absent (<132) | Absent (<132) | Draws | Mark plus bold |
| DG-06 state chip | Draws; one cell of 42 | Draws | Draws | Marker glyph only |
| DG-07 ask card | Dropped (<100) | Dropped | Draws | Border works |
| DG-08 section rule | Draws in the dock only | Dropped (no dock) | Draws | Rule glyph |
| DG-09 spacing constants | No visual change | No visual change | No visual change | No change |
| DG-11 composer row | Dropped (<20 body rows) | Dropped | Draws | No change |
| DG-12 surface roles | Rgb fills; C16 none | Same | Same | All Reset |
| DG-13 light/dark | System uses Reset; dark pair on request | Same | Same | No effect |
| DG-14 raised dialog | Fills the overlay | Fills the overlay | Fills | Border only |
| DG-15 detail surface | Fills the dock at 28+ rows | No dock to fill | Fills the column | Divider carries |
| DG-17 selection band | Draws, full 22-44 cells | Draws | Draws | Mark plus bold |
| DG-18 focus edge | Overlay and palette only | Overlay and palette only | Draws | Bold edge |
| DG-19 mouse | Off by default; tap cost | Same | Same | No effect |
| DG-20 palette prefixes | Optional; typing costs taps | Same | Same | No change |
| DG-21 palette preview | Dropped (<120) | Dropped | Draws | Text only |
| DG-23 synchronized output | Supported by xterm.js | Same | Terminal-dependent, ignored if absent | No effect |
| DG-24 OSC 8 links | Short labels only | Short labels only | Draws; long labels | Label stays |

## Questions Answered
- What does every surviving opportunity do at 24-46 columns, an 11-row body, 140 columns and under mono, and which cannot hold?

## Questions Remaining
- The final ranked roadmap and the operator decisions (iteration 12).

## Ruled Out
- Ranking DG-07 and DG-19: both need an operator decision first.
- A phone-specific surface ladder: the row-level changes (chip, selection) are the only block treatment that survives the grids.

## Dead Ends
- Looking for a phone-specific breakpoint already encoded produced none beyond the existing thresholds; the matrix is the breakpoint.
- Trying to keep tab fills at 44 columns fails because the tab row has no labels to fill in its compact-bare form.

## Edge Cases
- Ambiguous input: the exact phone grids vary by device; the matrix uses the crate's own thresholds rather than invented device sizes.
- Contradictory evidence: DG-13 needs a flag to know polarity, while 009 deliberately leaves background detection out; resolved as opt-in, with system as Reset.
- Missing dependencies: DG-01, DG-02, DG-05, DG-06, DG-15 and DG-17 all require DG-12; DG-04 and DG-08 require only a rule role, which already exists.
- Partial success: none.

## Sources Consulted
- .skilled/crates/bots-tui/src/style/metrics.rs
- .skilled/crates/bots-tui/src/style/look.rs
- .skilled/crates/bots-tui/src/style/mod.rs
- .skilled/crates/bots-tui/src/components/tab_bar.rs
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md (sections 11.2, 11.4 and 5)
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs

## Assessment
- New information ratio: 0.40
- Questions addressed: phone and mono degradation for every surviving opportunity
- Questions answered: the degradation question for all of them

## Reflection
- What worked and why: deriving the matrix from the crate's own thresholds made the results checkable and exposed that tab fills have no phone form to fill.
- What did not work and why: treating the phone as one grid was too coarse; the 11-row body (keyboard open) removes three opportunities that a portrait grid keeps.
- What I would do differently: compute the four grids before costing anything, because the grid, not the component, decides which opportunities exist.

## Recommended Next Focus
Final ranking: consolidate the verified scores, dependencies and grid results into a ranked roadmap with a first wave, a second wave and an operator-decision list, and state what would falsify each recommendation.
