# Iteration 8: Q7 — Budgets and Caps

## Focus

Q7: Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop? (G8; study 003, graph-arch repo, study 006)

The dispatched focus line was cut mid-sentence at "The dispatch-claim slice from finding 5 is a reliability change, n...". The selected interpretation comes from iteration 7's own handoff: the dispatch-claim slice is a reliability change, not a budget change, so Q7 is the next independent gap. This iteration therefore decides each named budget idea — hierarchical, attempts, wall clock — plus token/cost and concurrency, and settles whether the mandatory round cap is honest for list and graph shapes.

## Actions Taken

1. Read the run state (`deep-research-config.json`, `deep-research-state.jsonl`, `deep-research-strategy.md`, `findings-registry.json`) and confirmed iteration 8 of 10, seven completed iteration records, and that `iteration-008.md` did not exist.
2. Read iterations 2 and 7 in full before researching, so Q3's retry-budget ground was reused rather than re-researched, and so the truncated focus sentence was resolved from iteration 7's recorded handoff.
3. Read the full loop contract (122 lines): cap declaration (line 20), `after`/acyclicity (28), repeat line (30), state row fields (68-80), readiness and serialization (90), verify-required closure (96), `status` output (102) and the five-value stop order (104-110).
4. Read the runner's cap parser (124-126), `completedRounds` (562), `getStatus` (609-676) and the `next` contract to confirm where a cap can and cannot fire.
5. Read study 003's R7 budget lifecycle (research.md lines 121-133), failure semantics (129), explicit when-not-to-use boundary (184) and the fresh-meter failure row (220), plus the plain-language R7 and verdict lines.
6. Read study 006's P5/P6 boundary: the graph owns budgets and the loop owns one bounded attempt (findings-plain-language.md 41-42, 60), repair creates a linked attempt (research.md 342), monotonic attempts are design-settled and local repair budgets/timeout policy are open (348, 350).
7. Read GraphARC's in-place budget implementation: `Budget` has four dimensions (runtime/budget.py 48-56), its docstring says wall-clock time needs an in-process interrupt (8-11), and `SpendMeter` states that an unreported cost makes a ceiling "a counter" rather than an enforcement (gateway/spend.py 15-19).
8. Searched the `graph-engineering-master` context repository for budget, max-round, attempts, wall-clock and timeout material: no matches. Clean no-hit, recorded as a coverage note rather than evidence.

## Findings

1. **GraphARC's `Budget` names four hard limits, and only the iteration dimension maps to this runner.** The struct declares `max_iterations`, `max_tokens`, `max_seconds` and `max_concurrency`. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py:48-56] Its docstring supplies the test for the rest: time "cannot be enforced by looking at a counter between nodes", so `max_seconds` becomes an interrupt delivered into the running node. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py:8-11] Our runner never spawns and never interrupts; the driving agent runs each verify. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:90] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:96] A `max_seconds` field in `loop.cjs` could therefore stop only the next dispatch, not the work in flight. **Cost:** ~8 lines for an optional dispatch deadline computed from the first row's `ts`. **Rating:** UX medium, automation low, reliability medium, effectiveness low. **Verdict:** reject a loop wall-clock budget; adopt-later an optional dispatch deadline only if unattended runs appear, and label it a dispatch gate rather than a time ceiling.

2. **Token and cost budgets are counters unless the caller reports usage — the source states its own enforcement test.** GraphARC's `SpendMeter` refuses before a call and charges after it, but its docstring is explicit that an unreported cost cannot be charged: "a ceiling on a backend that reports no cost is not an enforcement — it is a counter." [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/gateway/spend.py:15-19] Our state rows carry no usage field [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:68-80] and the runner does not make the model call, so it cannot observe tokens or cost. A token budget would be exactly the counter the source warns about. **Cost:** 0 lines. **Rating:** n/a (decision). **Verdict:** reject; the executor's own budget or timeout is the enforcement point.

3. **Hierarchical and concurrency budgets presuppose a fan-out this runner cannot produce.** Study 003 scopes budgets `program → mode → lineage → iteration`, reserves every ancestor and charges failed attempts. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:121-133] That machinery exists for concurrent dispatch and unreported provider spend; the same study's when-not-to-use boundary says not to deploy the full governance protocol for a static single-process DAG with no shared budget. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:184] Our readiness serializes mutating items and the runner never spawns [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:90], so there is no shared meter and no ancestor to reserve from. **Cost:** 0 lines. **Rating:** n/a (decision). **Verdict:** reject hierarchical, concurrency and attempt-ledger budgets; the cheaper alternative is the round cap plus the bounded retry.

4. **The small loop's budget is structural for finite shapes and a cap for the repeat shape.** A list or graph has a finite item set, `after` edges are acyclic [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:28], and with one retry per unit the total attempts are at most 2 × items before the second failure becomes `blocked`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:106] A rotation reuses the same items across areas, so its round cap is the only repeated-work bound; `completedRounds` advances only for rotations. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:562] This is the Q7 answer: cap the repeat shape, let finite shapes terminate structurally, add no other meter. **Cost:** 0 lines (the rule describes the existing design; one contract sentence makes it explicit). **Rating:** UX high (one rule to remember), automation medium, reliability high (termination is structural), effectiveness medium. **Verdict:** adopt as the budget model.

5. **The mandatory cap is a dead field for list and graph.** `parseGoalRow` requires a cap for every shape [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:124] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:126], but `completedRounds` returns 0 unless the shape is rotation [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:562], and `capped` is only reachable inside the rotation branch [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:638]. So the operator must type a number that can never fire — the exact G8 defect. **Cost:** ~4 lines in the parser plus one contract sentence. **Rating:** UX high (no dead number), automation neutral, reliability medium, effectiveness low. **Verdict:** adopt-now — make the cap optional for non-repeat shapes, or require the literal `cap: none`.

6. **Attempts earn a place as one retry, not as an attempt ledger.** Study 006 settles the attempt rule — repair creates a linked attempt and never rewrites the failed attempt — while listing "local repair budgets beyond shape repair, timeout policy, retry classification" as open. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md:342] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md:348] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md:350] Our append-only log already links attempts: a failed row stays, and the retry is a new row. The missing piece is the Q3 allowance — one retry per item or area, requiring new evidence, with the second failure becoming `blocked`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:96] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:106] **Cost:** ~15-20 lines as costed in iteration 2; no new field. **Rating:** UX high, automation high, reliability high, effectiveness high. **Verdict:** adopt the retry; reject the attempt ledger.

7. **Budget exhaustion must be explicit and never read as `done`; our `capped` does that, but `next` hides the reason.** Study 003's failure semantics say budget, time or iteration exhaustion yields an explicit incomplete-budget-exhausted or escalated terminal state, never success or convergence. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:129] Our stop order returns `capped` before `done` for rotations [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104] and `status` prints `reason` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102], but `next` prints only `round`, `ready` and `stop`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:88] A driving agent that reads only `next` sees work end without knowing whether the cap fired. **Cost:** 1 line (`reason` in the `next` payload) plus one contract sentence. **Rating:** UX high, automation high, reliability medium, effectiveness low. **Verdict:** adopt-now; no sixth stop value.

### Recommendation summary

| Recommendation | Rough cost | UX | Automation | Reliability | Effectiveness | Verdict |
|---|---|---|---|---|---|---|
| Cap for repeat shapes; structural bound for list and graph | 0 lines (one contract sentence) | high | medium | high | medium | adopt as the model |
| Make the cap optional for non-repeat shapes | -4 lines + 1 sentence | high | neutral | medium | low | adopt-now |
| One evidence-bearing retry per unit, no attempt ledger | ~15-20 lines | high | high | high | high | adopt-now |
| Add `reason` to the `next` payload | 1 line | high | high | medium | low | adopt-now |
| A wall-clock ceiling in `loop.cjs` | ~8 lines, later | medium | low | medium | low | reject now; adopt-later as a dispatch deadline |
| Token/cost meter | 0 lines | n/a | n/a | n/a | n/a | reject |
| Hierarchical, concurrency or attempt-ledger budgets | 0 lines | n/a | n/a | n/a | n/a | reject |

**Q7 answer in one line:** keep the round cap for rotations, make it optional where it cannot fire, adopt exactly one evidence-bearing retry per unit as the only attempt budget, and reject hierarchical, token/cost, concurrency and wall-clock meters; a finite acyclic list or graph needs no other bound, and the executor owns time.

## Ruled Out

- **A wall-clock ceiling in `loop.cjs`.** The runner cannot interrupt a running node; GraphARC needs an in-process `deadline_guard` for `max_seconds`, so a loop-level clock would gate only the next dispatch. The executor's timeout is the enforcement point.
- **A token or cost meter in `loop.cjs`.** No row carries usage and the runner does not make the model call; the source's own test makes such a ceiling a counter, not an enforcement.
- **Hierarchical, concurrency or attempt-ledger budgets.** There is no shared meter to partition and no fan-out to bound; study 003's own when-not-to-use boundary excludes the static single-process case.
- **Searching the `graph-engineering-master` context repository for Q7 evidence.** A bounded `rg` for budget, max-round, attempts, wall-clock and timeout returned no matches; clean no-hit with no evidence loss.

## Dead Ends

- **Using GraphARC's four-dimension `Budget` as a template for `loop.cjs`.** Only `max_iterations` maps; `max_tokens` and `max_seconds` need telemetry and an interrupt the runner lacks, and `max_concurrency` needs a fan-out it cannot produce. The struct is a catalogue of inapplicable dimensions, not a design to copy.
- **The `graph-engineering-master` context repo as a budget source.** No budget, attempt or timeout material exists there; the coverage preference is satisfied by the search, not by a citation.

## Edge Cases

- **Ambiguous input:** the dispatched focus line ended at "reliability change, n...". Selected interpretation: iteration 7's handoff says the dispatch-claim slice is "a reliability change, not a budget change", so Q7 is the independent focus. Deferred alternative — re-opening the dispatch-claim design — was rejected because Q5 is settled and out of this focus.
- **Contradictory evidence:** study 003 confirms hierarchical durable budgets as doctrine [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:133] while its own boundary says not to deploy the full governance protocol for a static single-process DAG with no shared budget. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:184] Resolution: scope condition, not conflict — R7 governs fan-out with shared spend; our serial, non-spawning runner is the documented boundary case. The contradiction is resolved for this iteration; a run with concurrent mutating items would reopen it.
- **Missing dependencies:** none. The optional GEM context repo was searched and had no budget material; the named sources (study 003, graph-arch repo, study 006) were all readable.
- **Partial success:** none. All findings carry cited evidence.

## SCOPE VIOLATIONS

None. No file outside the allowed iteration artifacts and `research.md` was written.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-config.json:1-117` — topic, budgets, lineage session id.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-state.jsonl` — seven iteration records; iteration 8 is next.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-002.md:21-33,79,87-89` — Q3 stop/budget answer and the retry costing.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/iterations/iteration-007.md:29,31,33-40,104-106` — dispatch-claim handoff and Q7 next-focus recommendation.
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20,28,30,66,68-80,88,90,96,102,104-110` — the full contract.
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:124,126,562,612,638` — mandatory cap, rotation-only completed rounds, blocked-first stop and the capped branch.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:121-133,184,220` — R7 budget lifecycle, when-not-to-use boundary and fresh-meter failure.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:37,45,51,54` — R7 plain-language verdict and run limits.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/research.md:342,348,350` — linked attempts, design-settled attempt rules and open repair/timeout items.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:41-42,60` — graph owns budgets, loop owns one attempt; child narrows budget/deadline.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/runtime/budget.py:1-56` — four-dimension `Budget` and the wall-clock interrupt rule.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/gateway/spend.py:1-19` — cost meter and the counter-versus-enforcement test.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-engineering-master/` — searched in place; no budget/cap material (no-hit).

## Assessment

- New information ratio: 0.81 — 3 findings are fully new (the four-dimension Budget and wall-clock interrupt rule, the counter-versus-enforcement test, and the termination model) and 4 are partially new refinements of iteration 2's Q3 findings: (3 + 0.5 × 4) / 7 = 0.714, plus the +0.10 simplicity bonus because the termination model closes Q7 without a new mechanism.
- Questions addressed: Q7; Q3 re-attested from iteration 2's evidence.
- Questions answered: Q7; Q3 closed by exact-text re-attestation.
- Findings: 7 (3 new, 4 partially new).

## Reflection

- **What worked and why:** reading the implementation rather than only the study summary. Two docstrings supplied the rejection tests in one sentence each — "a ceiling ... is not an enforcement — it is a counter" and "time cannot be enforced by looking at a counter between nodes" — which turned a vague budget question into a capability check the runner can pass or fail.
- **What did not work and why:** the focus line was truncated, and the optional GEM context repo had no budget material. The truncation was recoverable from iteration 7's handoff; the no-hit is a genuine coverage gap, not a source failure.
- **What I would do differently:** read the previous iteration's "Recommended Next Focus" before the strategy prose. It already named the truncation, the Q3 re-read, and Q7 as the next independent gap, which would have shortened the orientation by two reads.

## Questions Answered

- **Q7 — Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop?** Answered. Keep the round cap for rotations; make the cap optional for non-repeat shapes; adopt exactly one evidence-bearing retry per unit as the only attempt budget; reject hierarchical, token/cost, concurrency and wall-clock meters. A finite acyclic list or graph terminates structurally, and the executor owns time.
- **Q3 — re-attested from iteration 2's evidence.** The five stop values stand, one retry before `blocked` is the budget, and the exact question text is included in this iteration's record so the reducer can close the box left open by the earlier prefix mismatch.

## Questions Remaining

- Q2: substantively settled in iteration 3 and recorded in `research.md`, but its strategy box is still unchecked because of the same exact-text issue; a later iteration should re-attest its exact text rather than re-research it.
- Q8: contract validations and mutant tests (G4, G9).
- Q9: operator authoring and compact status (G9).
- Q10: heavy teachings to reject, and when a graph is not needed at all.

## Recommended Next Focus

Q8: Which contract validations and mutant tests would catch bad contracts at check time, such as prose verify cells or a cap that does nothing? (G4, G9; studies 003 and 005, graph-arch bench). Q7 hands Q8 two concrete mutants: a list or graph contract that carries a cap which can never fire, and a `next` payload that omits the stop reason. Then Q9, then Q10.
