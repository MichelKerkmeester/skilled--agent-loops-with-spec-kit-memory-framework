# Review Record

Round one is the Z2 review: a Fable 5.2 medium read of the design at `79a86ad0408`. It returned VERDICT revise with 0 P0, 3 P1 and 10 P2. The review is `.skilled/skills/.state/openbot-build/review-020-001-design-r1.md`. Its "What holds" section is the hand check of REQ-002 (every key a row's Target names has a line), REQ-003 (the rulings reversed and the one-meaning cases) and REQ-004 (each new key against the approved rows in the same context, with K1 as the one clash).

Round two is a narrow Fable 5.2 medium re-check of the r1 fixes at `bfb386da517`. It returned VERDICT revise with 0 P0, 2 P1 and 6 P2. It confirmed F1, F2 and F4 to F13 fixed and F3 partly fixed, and it raised N1 to N8. The review is `.skilled/skills/.state/openbot-build/review-020-001-design-r2.md`.

Round three is a narrow Fable 5.2 medium re-check of the r2 fixes at `8df940e8af0`. It returned VERDICT pass with 0 P0, 0 P1 and 2 P2. It confirmed N1 to N8 and the two parent lines fixed. The review is `.skilled/skills/.state/openbot-build/review-020-001-design-r3.md`.

Its two P2 are settled after the pass. R1, three lines of the 020 parent `spec.md` (85, 141 and 202) that cited PD-12 and named only `tx_NN_` or `vr_NN_`, is fixed at the close: each now also names `ph_NN_`. R2, a silent K1 default for an `Other` answer to question 2, is settled by the operator's answer: question 2 was answered `Approve, search Esc first` (Q087), so no default applies. No review has read those two, so they have no verdict row.

| Finding | Where | Model | Effort | Verdict |
|---------|-------|-------|--------|---------|
| r1 design: the design at `79a86ad0408`, VERDICT revise with 0 P0, 3 P1 and 10 P2 | `review-020-001-design-r1.md` | fable | medium | revise |
| REQ-002 hand check: the 16 rows and only those, every key a Target names has a line | r1 "What holds" item 1 | fable | medium | pass |
| REQ-003 hand check: the rulings reversed, among them the printable-key rule of line 171 of the approved map, which the delta reverses for `@` at a word start (TX-28) and a backslash before `Enter` (TX-11), and the one-meaning cases | r1 items 1 and 2, r2 F11 (eight reversal rows and five cases counted) | fable | medium | pass |
| REQ-004 hand check: each new key against the approved rows in the same context, no clash beyond K1, which is left for the operator | r1 "What holds" item 3 | fable | medium | pass |
| F1 P1: PH-03's burst trigger cannot be observed | Fixed as a draft guard, `design/key-map.md` section 1 | fable | medium | pass |
| F2 P1: question 1 presents TX-11 as unconditional | Question 1 names where each key still sends and the backslash and `Ctrl+J` ways | fable | medium | pass |
| F3 P1: K1 and the row-level strike rest on a free-text note | K1 became options of question 2, the `Other` route is told to the operator (closed by N2) | fable | medium | pass |
| F4 P2: eaten keys named for `Ctrl+S` only | Section 3 names the raw-mode keys, the multiplexers and the flag pops | fable | medium | pass |
| F5 P2: `Alt` keys without a fallback | Each fallback named, or none | fable | medium | pass |
| F6 P2: phone cost of the unlisted keys | Section 4 counts them | fable | medium | pass |
| F7 P2: leave-the-app count | Row and rule agree, left to 020.009's T021 | fable | medium | pass |
| F8 P2: K2 open and closed at once | K2 decided in the design | fable | medium | pass |
| F9 P2: first-reply decision without an ADR | ADR-006 with its reopen condition | fable | medium | pass |
| F10 P2: a struck group changes quoted lines | Section 7 says section 5 is rewritten after the answer | fable | medium | pass |
| F11 P2: counts drifted | Counts corrected in C, the parent PD-17 line changed under N8 | fable | medium | pass |
| F12 P2: CHK-015 matches its own line | Pattern `API_KEY[=]` | fable | medium | pass |
| F13 P2: small facts and edges | Section 1 and section 3 lines corrected | fable | medium | pass |
| r2 re-check: the fixes at `bfb386da517`, VERDICT revise with 0 P0, 2 P1 and 6 P2 | `review-020-001-design-r2.md` | fable | medium | revise |
| N1 P1: the drag-burst test passes on today's code | Seeded history, assert after the `Up` run | fable | medium | pass |
| N2 P1: the operator is not told how `Other` strikes rows | Each question's text says so, question 2 also asks for K1 | fable | medium | pass |
| N3 P2: wrong approved-map line in `goal.md` | AM:122 | fable | medium | pass |
| N4 P2: two existing tests not named | Both named with the two pins | fable | medium | pass |
| N5 P2: three guard edges unstated | Stated in section 1 | fable | medium | pass |
| N6 P2: header over 12 characters | `Footer` | fable | medium | pass |
| N7 P2: TX-11 failures not split per key | Split per key | fable | medium | pass |
| N8 P2: stale lines | `tasks.md`, `implementation-summary.md` and the parent PD-17 and PD-12 lines | fable | medium | pass |
| r3 re-check: the fixes at `8df940e8af0`, VERDICT pass with 0 P0, 0 P1 and 2 P2 | `review-020-001-design-r3.md` | fable | medium | pass |
