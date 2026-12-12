# Iteration 3: Q2 — Shape Taxonomy, Prerequisites and Rotations

## Focus

Q2: whether `list`, `rotation` and `graph` collapse into one shape with optional `after` and `repeat`, and how the sources express prerequisites and rotations. Iteration 2 released the stop-side gate: `capped` and `no_progress` can key on the `repeat:` attribute instead of the `rotation` label. This iteration decides the remaining question — whether the shape word survives as intent validation (it catches a forgotten `repeat:` line) or is deleted together with the agreement checks — and grounds both axes in the sources.

## Actions Taken

1. Read `deep-research-config.json`, `deep-research-state.jsonl` and `deep-research-strategy.md`; confirmed iteration 3 of 10, two recorded iterations, no `iteration-003` artifact, and no saturated direction touching Q2.
2. Re-read the full loop contract, with attention to the Loop row (line 20), the table agreement (line 32), readiness (line 90), record rules (line 96) and the stop order (lines 104-110).
3. Read `parseGoal` (`loop.cjs:105-142`), the agreement block (`loop.cjs:366-384`), `completedRounds`/`roundFindings` (`loop.cjs:557-601`) and `getStatus` (`loop.cjs:609-645`).
4. Read the fake-edge test in `reference/02` and the blog post ("does this step actually need the result of the one before it?"), the staged-loop cell, and the study-001 not-to-use list.
5. Read the study-003 task-instance identity evidence for repeated fan-out and the reference/05 fan-out projection lines.
6. Searched `reference/05` for an explicit repeat/rotation-to-graph mapping; it only treats fan-out as a work-graph frontier. Recorded as a dead end.

## Findings

1. **Prerequisites are consumed-artifact edges, not shape declarations, so `after` must be legal on every shape.** The source test is concrete: an edge is real only when the downstream job consumes something produced upstream; walk the workflow and ask at each step whether it needs the result of the one before it. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:81] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Graph Engineering explained: what it is, when to use it and when not to.md:56] If the answer is no, the wait is wasted; if yes, the edge is real and the order is kept. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Graph Engineering explained: what it is, when to use it and when not to.md:58] The staged-loop cell says the same at the workflow level: choose it when stages genuinely depend on one another, and do not force parallelism where the dependency is real. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:235] Study 001 puts the chain case on the not-a-graph list: when every step depends on the previous one, keep it a single loop. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/findings-plain-language.md:76] Our runner already computes readiness from `after` alone for every shape. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:90] Therefore `list shape does not allow after edges` and `graph shape requires at least one after edge` validate nothing the edges do not already say; they only manufacture the live trial's G1 failure. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:368] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:378] **Cost:** about -10 lines; no new field. **Rating** (UX/automation/reliability/effectiveness): high/high/high/medium. **Verdict:** adopt-now.

2. **A rotation is a for-each with per-instance identity; `repeat:` plus `area` is that identity, and the word `rotation` is only its label.** The mapping corpus treats fan-out as a work-graph concern — one branch of dispatch, evidence, fan-out, synthesis, convergence and recovery — not as a separate shape. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:20] Its flat-pool fan-out is a frontier of detached branches, which is parallel fan-out, not our serial per-area rotation. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:384] The concrete failure the sources record is instance identity: repeated fan-out instances at the same node lacked sufficient task-instance identity. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:89] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:219] Our contract already supplies the fix: the repeat line names the items and the ordered areas, each repeat row carries an `area`, and the runner keys readiness and totals on `repeat.items` × `repeat.areas`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:30] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:78] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:557] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:647] The load-bearing artifacts are the repeat line and the area field; the shape word adds nothing to identity. **Cost:** 0 lines. **Rating:** n/a (naming and justification). **Verdict:** keep `repeat:` and `area`; no change.

3. **The shape word survives only as a cross-check on the repeat axis.** `getStatus` branches on `shape === 'rotation'` to compute findings, `done`, `no_progress` and `capped` [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:630] and the last branch marks `done` when every item is verified. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:642] After Q3 the branch condition is equivalent to `repeat !== null`, so the word is not load-bearing for stop logic. What the word does add is a declared intent the table can be checked against. If the word is deleted, a rotation whose author forgot the `repeat:` line becomes a plain one-pass loop: each item runs once, every verify passes, and `done` fires without any round, cap or no-progress evaluation. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:107] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:109] A wrong `done` is the worst stop class because it ends the loop with nothing left to repair. That is the one failure the word catches and the table cannot catch for itself. **Cost:** one word the operator already types. **Rating:** medium/high/high/medium. **Verdict:** keep the word, repeat axis only.

4. **The checks to delete are the whole after-axis agreement, including `graph` requiring an edge and `graph` forbidding a repeat line.** A graph with zero edges is a list; a list with edges is a staged loop. Forbidding either direction blocks valid contracts, and no runner consumer reads the distinction: readiness uses `after` for every shape [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:90] and `done` for non-rotations checks only that every item is verified. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:642] The `graph` word remains useful as display intent — "dependency order over serial items", per iteration 1's finding 2 — but it should not constrain the table. The live trial is the proof: a real prerequisite was refused because the declared word was `list`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:368] **Cost:** included in finding 1; about -4 lines beyond it. **Rating:** high/high/high/medium. **Verdict:** adopt-now.

5. **Replace five agreement branches with one symmetric word/repeat rule; net about -14 lines, no format change.** The current block holds five error branches over 19 lines: list forbids `after`, list forbids `repeat`, rotation requires `repeat`, graph requires `after`, graph forbids `repeat`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:366] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:370] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:374] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:378] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:381] The replacement is one condition, `(shape === 'rotation') === hasRepeatLine`, with a message that names both fixes: add the repeat line, or declare `list`/`graph`. Keep the `Loop: list|rotation|graph` grammar, `status.shape`, and every existing packet unchanged; rewrite contract line 32 to say `after` is legal on every shape and the repeat line is what makes a loop rotate. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:32] Deferred: reducing the vocabulary to two words (`loop`, `rotation`) is adopt-later only if operators still stumble over `graph`; deleting the word entirely is rejected by finding 3. **Cost:** about 5 lines replacing 19, one contract paragraph, 0 new files. **Rating:** high/high/high/medium. **Verdict:** adopt-now.

**Q2 answer in one line:** keep the word, but only as a cross-check on the repeat axis; allow `after` on every shape, delete the after-axis agreement, and replace all five branches with one symmetric rotation/repeat rule — about -14 lines with no format change.

## Ruled Out

- **Deleting the `list`/`rotation`/`graph` word together with the agreement checks.** Without the declared word, a rotation that forgot its `repeat:` line runs once and can report `done`, never computing a round, cap or no-progress check. The word is the only cross-check that catches this.
- **Keeping the after-axis shape agreement (list forbids `after`, graph requires one).** Readiness already keys on `after` for every shape, so these checks block valid contracts and reproduce the G1 failure.
- **Adding an artifact column to prove each `after` edge is consumed.** The proof is prose; no mechanical check can read it, so it becomes a second unchecked free-text field beside the evidence bar.
- **A second shape field in `loop.md`.** It would duplicate the goal row's word with its own drift and validation.

## Dead Ends

- **`reference/05` has no explicit repeat/rotation-to-graph mapping.** The mapping study treats fan-out as a work-graph frontier, which is parallel fan-out, not our serial per-area rotation. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:384] No further Q2 evidence there; later iterations should not re-grep it for rotation semantics.

## Edge Cases

- **Ambiguous input:** the dispatched focus sentence ends at "it catches a forgotten...". Selected interpretation: a forgotten `repeat:` line, because that is the only agreement rule with a semantic consequence. The alternative readings — a forgotten `after` edge or a forgotten cap — are answered by finding 1 and by iteration 2's cap finding (a required cap that cannot fire for non-repeat shapes). No deferred branch remains.
- **Contradictory evidence:** iteration 1 finding 5 called the shape word "load-bearing for G3/G8" and deferred its deletion; iteration 2 showed the stop branch can key on `repeat !== null`. Resolution: the word is not load-bearing, the repeat attribute is. This iteration records a refinement, not an unresolved conflict.
- **Missing dependencies:** none. Every planned source was reachable; the context corpus remains readable only by absolute-path Bash, the constraint recorded in iterations 1 and 2.
- **Partial success:** none.

## Sources Consulted

- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20,30,32,78,90,96,102,104-110` — Loop row, repeat line, table agreement, state fields, readiness, record rules, stop order.
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:117,124-127,366-384,557-558,562,623,630-645,647-648` — shape regex, mandatory cap, agreement branches, repeat identity, round guard, stop branches.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/02-loops-vs-graphs-decision-guide.md:81,235,701` — fake-edge test, staged loops, decision summary.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:20,384` — fan-out as work-graph concern; flat-pool fan-out frontier.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/001-agent-swarms/research/findings-plain-language.md:76` — keep a single loop when every step depends on the previous one.
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:89,219` — repeated fan-out lacks task-instance identity.
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/blog-posts/Graph Engineering explained: what it is, when to use it and when not to.md:56,58` — the fake-edge test.

## Questions Answered

- **Q2 — Should list, rotation and graph collapse into one shape with optional after and repeat, and how do the sources express prerequisites and rotations? (G1; reference/02, reference/05, blog posts, study 003)** Answered. The sources express prerequisites as edges justified by a consumed artifact, and rotations as repeated units that need per-instance identity. Our `after` column already is the first and `repeat:` + `area` already is the second. Keep the shape word only as a rotation/repeat cross-check; allow `after` on every shape; replace five agreement branches with one symmetric rule; net about -14 lines and no format change. Deleting the word entirely is rejected because a forgotten repeat line would then end as a silent `done`.

## Questions Remaining

- **Q1** — child loops and sub-runs (G2).
- **Q4-Q9** — six questions untouched this iteration (event-sourced state, claims and leases, typed evidence, budgets, contract validations, authoring UX).

## Assessment

- New information ratio: 0.80 — 3 findings fully new (rotation instance identity, the silent-done risk, the one-rule replacement) and 2 partially new because they refine iteration 1's shape findings: (3 + 0.5 × 2) / 5.
- Questions addressed: Q2.
- Questions answered: Q2.

## Reflection

- **What worked and why:** reading the non-rotation `done` branch before the sources made the cost of deleting the word concrete. The sources then supplied the missing vocabulary — an edge is a consumption claim, and a rotation is an instance-identity problem — which turned a naming preference into two separable contract axes.
- **What did not work and why:** `reference/05` was grepped for a repeat mapping it does not contain. The mapping study addresses parallel fan-out as a work-graph frontier, not serial per-area rotation, so that call produced a dead end rather than evidence.
- **What I would do differently:** read the mapping study's concept table first to see whether rotation is in scope at all, rather than grepping the whole file for a term the study may not use.

## Recommended Next Focus

Q1 on child loops and sub-runs: how a node that is itself a loop is bounded, and how the parent item closes on the child's stop. Prefer study 002 (`002-graphene-main`, not yet cited) and study 004 (`004-graph-engineering-master`, not yet cited), plus the `graphene-main` and `graph-engineering-master` context repositories; look for the smallest contract change — a row-level `loop:` pointer or an executor convention rather than a nested schema — and keep the same cost and verdict discipline.
