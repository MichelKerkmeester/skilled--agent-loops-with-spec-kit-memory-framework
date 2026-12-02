# Review Record

Round one is a Fable 5.2 medium review of the design at `32612d71bcf`. It returned VERDICT revise with 0 P0, 5 P1 and 8 P2. Round two is a narrow Fable 5.2 medium review at `328d291956c`. It returned VERDICT pass, and each r1 row reads `pass` because round two read its fix.

Round two left one P2, r2-1: on the Routines tab both routine names were bold, so only the accent mark showed the selection. It is fixed after round two: an unselected routine name draws in plain text (section 10, VR-06, M04). No review has read that fix, so it has no verdict row.

Version 2 of the design, toward Orca and for the Orca mobile app's terminal, was written after both rounds at `5642c84f779`. A Fable 5.2 medium review read it at `96976382f69`. It returned VERDICT revise with 0 P0, 4 P1 and 10 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-v2-r1.md`. Each finding has a `v2-` row below with its fix. A narrow Fable 5.2 medium re-check read the fixes at `45df5292859` and returned VERDICT pass with 0 P0, 0 P1 and 4 P2, so each `v2-` row reads `pass`. It is `.skilled/skills/.state/openbot-build/review-020-009-v2-r2.md`. Its four P2 are fixed after the pass and no review has read those fixes. The operator's 10-iteration deep review follows and is not recorded here.

| Finding | Fix in round 2 | Model | Effort | Verdict |
|---------|----------------|-------|--------|---------|
| r1-1 P1: the margin drops a label at 80 columns | Footer rows keep a left margin only, so the 79-column typing line fits 80 columns (section 5, DV-16, M19) | fable | medium | pass |
| r1-2 P1: the crate gate is red from VR-01 to VR-10 | Each row updates the fixtures with their packet copies and the tests it breaks in its own commit, VR-02 to VR-04 are one wave in one commit, VR-11 is a final sweep with no copy work (D6, plan.md section 5, VR-11) | fable | medium | pass |
| r1-3 P1: the files table omits the real test files | The files table and each VR row name the real test files | fable | medium | pass |
| r1-4 P1: VR-01 cannot pass on its files | VR-01 asserts the theme values in `src/theme.rs` only, the drawn style moved to VR-06 | fable | medium | pass |
| r1-5 P1: words in hue fall under 3:1 on a light terminal | Hue only on glyphs, markers, rules and borders, every word at least 3:1 on both backgrounds (section 3, DV-19) | fable | medium | pass |
| r1-6 P2: context keys on line 2 draw faint | Line 2 draws muted whole only when it holds `? help` (section 8) | fable | medium | pass |
| r1-7 P2: `type` drawn as a key | `type` is a verb and draws muted (section 8) | fable | medium | pass |
| r1-8 P2: panel column and notice rule unstated | Full-width docked panels, the notice hidden while one is open, the full stop in `Enter answers it.` (sections 8 and 9, DV-11) | fable | medium | pass |
| r1-9 P2: dangling sheet references | References name `visual-spec.md` sections | fable | medium | pass |
| r1-10 P2: AC-009 and AC-010 pass without proof | AC-009 prints `unchanged` only with a build base, AC-010 runs two tests that do not exist at base | fable | medium | pass |
| r1-11 P2: states without a mockup | Mockups M19 to M24 added | fable | medium | pass |
| r1-12 P2: VR-12 misses READMEs | VR-12 names the READMEs of the crate | fable | medium | pass |
| r1-13 P2: 005 light theme and quiet states | Section 12 says 005's `light` must not put blue on a quiet state | fable | medium | pass |
| r2: the round 2 design at `328d291956c`, VERDICT pass with 0 P0, 0 P1 and 1 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-design-r2.md`. It read each r1 fix and found all thirteen fixed in substance | fable | medium | pass |
| v2-1 P1: frames show a working sidebar and count on tabs that do not read Activity | No read added. Outside Activity the sidebar line is a last result worded in the past with its age, and the status row gives way to `Activity read <age>` after 30 s. M02 to M06, M11, M12, M19, M23, M24, M26, M27, M31, M34, M38, M44 to M46 and M50 redrawn, the limit stated in section 6, VR-04 and VR-14 tests named | fable | medium | pass |
| v2-2 P1: rule 5 calls a parked run failed | Rule 5 names the failing classes of `run-record.ts:52` and leaves out `operator` with `awaiting-decision`. Rule 6 reads `Last run ended <age>`. Both cases are in the named test | fable | medium | pass |
| v2-3 P1: nothing carries the phone key items to 020.001 | T007 amends 020.001's scope with the three items and OX-13, section 11.3 and T010 say phone tab switching stays slow until it lands | fable | medium | pass |
| v2-4 P1: lifted words without a path | Section 16 names each path in the VR-04, VR-06, VR-07 and VR-08 rows | fable | medium | pass |
| v2-5 P2: wrong footer citation | Replaced by Orca's landing key list (section 8) | fable | medium | pass |
| v2-6 P2: hues are light-palette values | Section 3 says so with the dark values and their contrast. The working hue is now `#be8104` | fable | medium | pass |
| v2-7 P2: taps for digits | Section 11.3: 3 for a number, 5 for a tab by digit | fable | medium | pass |
| v2-8 P2: a tap can open a link or a path | Section 11.1, the tap row | fable | medium | pass |
| v2-9 P2: 20 to 23 columns | Section 11.2 names the `Too small` line | fable | medium | pass |
| v2-10 P2: TX-26 not named | Section 11.4 names it | fable | medium | pass |
| v2-11 P2: TX-03 wording | Section 13 reads where no card is drawn, T007 carries it to PD-6 | fable | medium | pass |
| v2-12 P2: stale risk row and PD-5 | Risk row rewritten, sections 12 and 13 and T007 name `needs_you` | fable | medium | pass |
| v2-13 P2: the review criterion passes on version 1 rows | REQ-007, AC-007, CHK-010 and the goal criterion require a `v2 design: ` row | fable | medium | pass |
| v2-14 P2: mockup and doc slips | The age on a sidebar's first line is defined (section 6), M01 reads `now`, M11 and M28 redrawn, the bold collapsed digit is stated (section 7), the summary's files and C1 row fixed | fable | medium | pass |
| v2-15: three weak points on empty space and the brown working mark | M07 and M29 centred over the tab list, the card beside the list from 100 columns (M09, M31), the chat transcript from the top with a fuller card (M05, M12, M26), the hue `#be8104` | fable | medium | pass |
| v2 design: the version 2 design at `45df5292859`, VERDICT pass with 0 P0, 0 P1 and 4 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-v2-r2.md`. It read each v2 fix and found all fourteen findings and the T013 rewording fixed in substance | fable | medium | pass |
