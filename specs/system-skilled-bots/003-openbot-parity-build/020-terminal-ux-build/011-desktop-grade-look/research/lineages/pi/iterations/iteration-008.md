# Iteration 8: Verifying the chrome and block opportunities against their call sites

## Focus
Verification. Check DG-01 to DG-08 against the crate's real call sites, revise value and cost where the build already covers part of the change, retire what is already built, and assign the first rank.

## Actions Taken
1. Read the shell draw order and every band call in `screens/mod.rs`.
2. Read `header::draw_top_bar`, `status_line::draw_status_row`, the tab-run layout and the rule.
3. Read `layout/pane.rs` geometry for every split, the pane paint path, `detail_block::page`, the sidebar line builder, the activity row width math, and the overlay and palette draw paths.
4. Re-scored the eight opportunities with High=3 / Medium=2 / Low=1 over S=1 / M=2 / L=3.

## Findings
1. DG-01 is confirmed cheap: `header::draw_top_bar` renders one `Paragraph` over the bar's whole rectangle, so a style on that paragraph fills every cell of the row; the status row and footer are separate calls in `draw_shell`, so each can take the same fill independently. The cost is S, not M. [SOURCE: .skilled/crates/bots-tui/src/components/header.rs:213] [SOURCE: .skilled/crates/bots-tui/src/screens/mod.rs:71]
2. DG-02 stays M: the active tab is assembled from a digit run and a label run, so a fill that covers the tab's padded width needs extra spans in the row layout; a fill on the label alone is cheaper but reads as a patch rather than a tab. [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:194] [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:182]
3. DG-04 gets better and narrower: the pane reserves exactly one blank row between the title and the list, so a rule replacing that blank costs no row at all; but the detail column starts at the body's first row, so the rule must span the list width only or it would cut through the detail text. [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:99] [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:143]
4. DG-05 is revised from High/M to Medium/S: the sidebar already draws a muted `Bots N` header and a blank row under it, so only the full-width fill behind the marked bot row is missing, and that is a background role plus a width-spanning span. [SOURCE: .skilled/crates/bots-tui/src/components/sidebar.rs:312]
5. DG-06 is revised from High/M to Medium/S: each activity row already spends a cell on the state marker after a two-cell lead, so a one-cell background chip behind that marker costs no width; a full-height gutter would collide with the focus mark in the first column. [SOURCE: .skilled/crates/bots-tui/src/components/activity_row.rs:107]
6. DG-10 is retired: every non-sidebar split already insets its list by one column, and the sidebar split is deliberately flush because the blank column and divider in front of it are the margin. There is nothing to add. [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:96] [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:161]
7. DG-08 is confirmed S: `page` joins blocks with a blank line, so swapping that line for a rule is a one-line change with no row cost. [SOURCE: .skilled/crates/bots-tui/src/components/detail_block.rs:273]
8. DG-07 stays M and stays contested: the detail page is a `Vec<Line>` rendered as a paragraph, so a card border has to be drawn as glyph lines rather than a `Block`; and a box contradicts the approved "no box anywhere" decision, so it can only proceed as an operator decision. [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:132] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209]
9. DG-14 is revised from M to S: the overlay already renders its paragraph with a role style, and the palette clears its rectangle before drawing, so a raised background is a role change plus the same style on the palette, not a layout change. [SOURCE: .skilled/crates/bots-tui/src/components/overlay_panel.rs:148] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:41]
10. First rank for chrome and blocks: DG-01 and DG-04 lead at 3.0; DG-03, DG-05, DG-06 and DG-08 follow at 2.0; DG-02 sits at 1.5 and DG-07 at 1.0; DG-10 is retired. Every fill-based change in this group depends on DG-12's surface roles, so DG-12 stays a prerequisite rather than a competitor. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50]

## Questions Answered
- Which chrome and block opportunities survive contact with the call sites, and how do they rank?

## Questions Remaining
- Rhythm, surfaces and type verification (iteration 9); focus, palette and protocol verification (iteration 10); the phone and mono matrix (iteration 11); the final roadmap (iteration 12).

## Ruled Out
- DG-10 pane inset: already built in every split, and intentionally absent beside the sidebar.
- A full-height state gutter: it would collide with the focus mark and cost a column on the phone; the existing marker cell is the right place.

## Dead Ends
- Looking for a `Block`-based detail renderer produced none; the detail is a line vector, so any card must be hand-drawn glyphs.
- Looking for a tab abstraction that owns padded width produced none; the row is a list of runs with explicit gaps.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: DG-07 conflicts with the 009 no-box decision; recorded as contested and excluded from the top rank.
- Missing dependencies: DG-01, DG-02, DG-05 and DG-06 need DG-12; without it they degrade to bold or a glyph.
- Partial success: none.

## Sources Consulted
- .skilled/crates/bots-tui/src/screens/mod.rs
- .skilled/crates/bots-tui/src/components/header.rs
- .skilled/crates/bots-tui/src/components/tab_bar.rs
- .skilled/crates/bots-tui/src/components/status_line.rs
- .skilled/crates/bots-tui/src/components/pane_frame.rs
- .skilled/crates/bots-tui/src/components/sidebar.rs
- .skilled/crates/bots-tui/src/components/activity_row.rs
- .skilled/crates/bots-tui/src/components/detail_block.rs
- .skilled/crates/bots-tui/src/components/overlay_panel.rs
- .skilled/crates/bots-tui/src/components/palette_panel.rs
- .skilled/crates/bots-tui/src/layout/pane.rs
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md

## Assessment
- New information ratio: 0.55
- Questions addressed: chrome and block feasibility and first rank
- Questions answered: none new; two revisions and one retirement

## Reflection
- What worked and why: reading the draw order first showed which bands are independent, which turned four "M" guesses into "S"; the geometry file showed two candidates were already built.
- What did not work and why: estimating cost from the component summary in iteration 7 was too coarse; call-site verification changed three values and retired one item.
- What I would do differently: verify geometry and draw order before writing any plan seed, because both decide cost more than the component does.

## Recommended Next Focus
Rhythm, surfaces and type verification: DG-09, DG-11 to DG-16, checking the rhythm helper, the sheet's ink and role model, the theme resolver and the emphasis call sites, and revising the surface prerequisite's exact shape.
