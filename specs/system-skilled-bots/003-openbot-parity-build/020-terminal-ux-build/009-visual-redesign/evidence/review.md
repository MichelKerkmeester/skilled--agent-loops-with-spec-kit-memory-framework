# Review Record

Round one is a Fable 5.2 medium review of the design at `32612d71bcf`. It returned VERDICT revise with 0 P0, 5 P1 and 8 P2. Each finding row reads `revise` until a later round reads its fix.

| Finding | Fix in round 2 | Model | Effort | Verdict |
|---------|----------------|-------|--------|---------|
| r1-1 P1: the margin drops a label at 80 columns | Footer rows keep a left margin only, so the 79-column typing line fits 80 columns (section 5, DV-16, M19) | fable | medium | revise |
| r1-2 P1: the crate gate is red from VR-01 to VR-10 | Each row updates the fixtures with their packet copies and the tests it breaks in its own commit, VR-02 to VR-04 are one wave in one commit, VR-11 is a final sweep with no copy work (D6, plan.md section 5, VR-11) | fable | medium | revise |
| r1-3 P1: the files table omits the real test files | The files table and each VR row name the real test files | fable | medium | revise |
| r1-4 P1: VR-01 cannot pass on its files | VR-01 asserts the theme values in `src/theme.rs` only, the drawn style moved to VR-06 | fable | medium | revise |
| r1-5 P1: words in hue fall under 3:1 on a light terminal | Hue only on glyphs, markers, rules and borders, every word at least 3:1 on both backgrounds (section 3, DV-19) | fable | medium | revise |
| r1-6 P2: context keys on line 2 draw faint | Line 2 draws muted whole only when it holds `? help` (section 8) | fable | medium | revise |
| r1-7 P2: `type` drawn as a key | `type` is a verb and draws muted (section 8) | fable | medium | revise |
| r1-8 P2: panel column and notice rule unstated | Full-width docked panels, the notice hidden while one is open, the full stop in `Enter answers it.` (sections 8 and 9, DV-11) | fable | medium | revise |
| r1-9 P2: dangling sheet references | References name `visual-spec.md` sections | fable | medium | revise |
| r1-10 P2: AC-009 and AC-010 pass without proof | AC-009 prints `unchanged` only with a build base, AC-010 runs two tests that do not exist at base | fable | medium | revise |
| r1-11 P2: states without a mockup | Mockups M19 to M24 added | fable | medium | revise |
| r1-12 P2: VR-12 misses READMEs | VR-12 names the READMEs of the crate | fable | medium | revise |
| r1-13 P2: 005 light theme and quiet states | Section 12 says 005's `light` must not put blue on a quiet state | fable | medium | revise |
