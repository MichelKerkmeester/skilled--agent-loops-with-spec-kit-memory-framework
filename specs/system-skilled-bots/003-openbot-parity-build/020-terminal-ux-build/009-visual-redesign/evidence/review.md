# Review Record

Round one is a Fable 5.2 medium review of the design at `32612d71bcf`. It returned VERDICT revise with 0 P0, 5 P1 and 8 P2. Round two is a narrow Fable 5.2 medium review at `328d291956c`. It returned VERDICT pass, and each r1 row reads `pass` because round two read its fix.

Round two left one P2, r2-1: on the Routines tab both routine names were bold, so only the accent mark showed the selection. It is fixed after round two: an unselected routine name draws in plain text (section 10, VR-06, M04). No review has read that fix, so it has no verdict row.

Version 2 of the design, toward Orca and for the Orca mobile app's terminal, was written after both rounds at `5642c84f779`. No review has read it, so no row below covers it. The next design review reads version 2 and adds its own rows.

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
