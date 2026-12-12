# Iteration 17: W8 — The Unmined Sources and Q10's Not-a-Graph Boundary

## Focus

W8 asks what wave 1 missed in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`. The same pass answers the open half of Q10: when the loops-versus-graphs guidance says a graph is not needed at all.

Wave 1's settled items were treated as binding and not re-researched: the Q10 rejection list (no graph runtime, P1-P8 artifact, authority plane, event-sourced ledger, lease, fence, policy compiler, coverage graph, dashboard, table generator, sixth stop value or token, wall-clock, hierarchical or concurrency budget), the one-shape rule, the five stops, the child-loop closure, `record` verify equality, and the status/next output changes. This iteration looked only for teachings those items did not already cover.

## Actions Taken

1. Read `steering-wave-2.md` §1-4, the run config, the strategy's remaining questions and the last eight state records to fix the iteration number and avoid rework.
2. Mined `handover.md`, `reference/01-graph-engineering-primer.md`, `reference/03-graph-primitives-and-snippets.md`, study 004's plain-language findings and research, and three `007-expansive-depth-mode` decision records (completed-run extension, review dimension coverage, review frontier admission).
3. Read the runner's `getStatus`, `getReadyItems` and `completedRounds`, and the contract's table and running sections, to price each candidate against real code.
4. Classified the yield: three adopt-now contract-line changes, four rejects with cheaper alternatives, and one source that confirms an existing rule rather than adding one.

## Findings

| # | Teaching | Change | Cost | Rating (UX/Auto/Rel/Eff) | Verdict |
|---|---|---|---|---|---|
| 1 | A fake `after` edge serializes work without carrying an input | 2 contract lines | 2 lines, 0 code | H/L/M/M | adopt-now |
| 2 | The evidence bar is the row's competency question; the verify is its answer | 2 contract lines | 2 lines, 0 code | H/L/M/M | adopt-now |
| 3 | A capped rotation with open findings continues as a child loop, not a cap edit | 2 contract lines | 2 lines, 0 code | M/M/H/M | adopt-now |
| 4 | A mechanical acceptance-criteria coverage check | new input + mapping | 30-40 lines + new input | L/L/M/L | reject |
| 5 | Frontier admission for child loops | node store + admission gate | 100+ lines + new file | L/L/L/L | reject |
| 6 | Per-row dimension coverage | per-row dimension set | 20-30 lines + reducer work | L/L/M/L | reject |
| 7 | An approval stop (`NEEDS_APPROVAL` analog) | sixth stop value | 15-25 lines + vocabulary | L/L/L/L | reject |
| 8 | `handover.md`'s "one real next step" | none | 0 lines | — | confirmed |

### 1. The fake-edge test is the missing `after` rule — adopt-now, 2 lines

The primer's task-graph section says an edge is real only when downstream work consumes upstream output or depends on its completion; an edge that exists because two nodes happen to run in the same workflow is a fake edge, and the test is to remove it and ask whether the downstream job still has its input [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:261-273]. The loop has no such rule. `getReadyItems` treats `after` purely as completion and returns every ready non-mutating item in table order [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-732], so a decorative edge silently removes a row from the ready set for a round.

**Change**: add two lines to the loop.md table section beside the existing `after` definition [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-32]: "Add an `after` edge only when the downstream row consumes an artifact the upstream row produces or genuinely needs its completion. If removing the edge leaves the row with its inputs, drop it." No runner change: the runner cannot see consumed artifacts, and a lint would be prose-shaped.

**Rating**: UX H (one authoring rule replaces guesswork), automation L (no code), reliability M (fewer needless blocked rounds), effectiveness M (a list stays a list). **Verdict**: adopt-now. This is also the cheap operational form of Q10's "not a graph" test.

### 2. The evidence bar is the row's competency question — adopt-now, 2 lines

Study 004's one net-new method is competency questions first: the ten to twenty real questions the product must answer are simultaneously the specification and the acceptance corpus [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/findings-plain-language.md:38], and the minimal schema is derived from the questions that must be answered [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:73]. Iteration 12 used the method to settle the verify form (one runnable command, the test). What wave 1 left implicit is the bar form: the bar is the question, the verify is the answer.

**Change**: two contract lines at the same table section: "Write each evidence bar as the yes/no question the row must answer, and each verify as the command that answers it. The goal's acceptance criteria are the question set; every criterion the loop closes should appear as a row's bar." Cost: 2 lines, zero code. **Rating**: UX H (the operator writes a question instead of a slogan), automation L, reliability M (a question is easier to falsify), effectiveness M. **Verdict**: adopt-now. This subsumes the tempting `Closes:` column (finding 4).

### 3. A capped loop continues as a child loop — adopt-now, 2 lines

The completed-run extension record chose "document the window and warn when nothing is queued" over forcing a new required input, because the flag should stay simple and the coupling visible without being mandatory [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/001-completed-run-extension/decision-record.md:61-63]. The review pilot shows the other half: an answered unit kept consuming budget to the iteration cap because no stop was computed for it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:39], and only one of six pilot stops was script-computed while four leaves wrote their own reasons unchecked [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:44].

`getStatus` already computes `capped` without reading any executor claim [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-654], and the contract already routes continuation through `status --packet <child> --expect done` (Q1). The missing piece is the interaction rule.

**Change**: two contract lines in the status section [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:100-110]: "A capped rotation with open findings is continued as a child loop whose verify is `loop.cjs status --packet <child> --expect done`. Do not raise the cap in place: the goal row is the contract, and the digest will mark the prior rows as built under the old one." Do not add an `--extend` flag: the extension record's own lesson is warn-and-document, and the digest plus `capped` reason already warn. **Rating**: UX M, automation M (reuses Q1), reliability H (prevents the cap edit that stales the log), effectiveness M. **Verdict**: adopt-now.

### 4. Reject: a mechanical acceptance-criteria coverage check

The failure behind 007's dimension coverage is real: a configured dimension the reducer cannot mark covered silently disables the clean stop, and the only guard was a prose workflow line [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/008-review-dimension-coverage/decision-record.md:49]. Applied to the loop, the analogous failure is a loop that verifies every row and reports `done` while a goal criterion was never a row. But the mechanical fix needs to read `acceptance-criteria.md`, map criteria to rows, and carry a mapping field — a new input and a seventh-column-like surface, already priced at 50-70 lines when proposed before. The cheaper alternative is finding 2's question-form bar plus `check`'s normalized table, which prints every row's bar in one line [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120]. **Rating**: L/L/M/L. **Verdict**: reject; revisit only if a real loop reports `done` with a named uncovered criterion.

### 5. Reject: frontier admission for child loops

007's frontier exists because fan-out lineages discover nodes dynamically: a node store, an admission gate, depth/fan-out/prune checks and per-node budgets [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:45]. Our child loops are authored tables; `check` is the admission gate and runs before any row executes, and Q1's parent verify is the closure. Porting the machinery would add a new file and 100+ lines with no dynamic discovery to police. **Rating**: L/L/L/L. **Verdict**: reject; the cheaper alternative is Q1 plus `check`, already settled.

### 6. Reject: per-row dimension coverage

The same record shows the cost of custom dimensions: eight reducer sites plus the workflow, agent, prompt pack and contract surfaces had to move in step [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/008-review-dimension-coverage/decision-record.md:64-66]. Our rotation's coverage axis is already `repeat:` items × areas, and `completedRounds` computes it from the log [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:575-586]. A per-row dimension set would duplicate that with new state. **Rating**: L/L/M/L. **Verdict**: reject; add an area or a repeat item instead.

### 7. Reject: an approval stop

reference/03 keeps `NEEDS_APPROVAL` distinct from `ADMITTED` because an admission system may not treat approval as a slow allow [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/03-graph-primitives-and-snippets.md:339-350]. The loop has no registry or policy layer, so the condition has no producer. A sixth stop value is already blocked; the cheaper gate is a row whose verify fails until the operator approves. **Rating**: L/L/L/L. **Verdict**: reject.

### 8. `handover.md` confirms, it does not add

The handover's transferable rule is that the program is research-only and "the one real next step" would touch shipped runtime, so it is scoped as its own packet with an operator decision before implementation [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/handover.md:34-38]. That is Q1's child loop plus the packet binding the contract already enforces. No new loop change. **Verdict**: confirmed; no action.

### Cross-check: the computed stop is already the stronger primitive

The review pilot's worst stop defect was leaf-written stop reasons that nothing checked [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:44]. `/deep:loop` cannot have that defect: `getStatus` folds the log and returns `stop` and `reason`; no executor field feeds either [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:623-690]. The pilot also judges lineage completion by file position because iteration stamps are model-written [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:72]; our runner supplies `ts` and appends in order, so the same protection is structural. No change.

## Questions Answered

- **W8**: What did wave 1 miss in study 004, `handover.md`, `reference/01`, `reference/03` and `007-expansive-depth-mode`? Three cheap contract-line teachings (findings 1-3), four rejects with cheaper alternatives (findings 4-7), and one confirmation (finding 8).
- **Q10**: Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? The rejection list is wave 1's, plus this iteration's four rejects. The not-a-graph conditions are explicit: linear and low-state, no meaningful parallelism, one pass with a clear output, genuinely sequential dependencies, approval at nearly every step, more routing and failure modes than it removes, aggregation rather than relationship traversal, and no durable identity, provenance or resume need [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:810-836]. The corpus verdict is hybrid loop-plus-graph, not replacement [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:736-750]. Because our runner never spawns, the `graph` shape buys ordering, not concurrency: use `list` unless a real `after` edge passes finding 1's test.

## Questions Remaining

Three strategy boxes remain unticked although prior iterations settled them: W2 (iteration 13), W4 (iteration 15) and W7 (iteration 12). The state log records those iterations as `complete`; the strategy's box text differs from the text those records carried, and the reducer ticks only on an exact match. This is a projection mismatch, not open research. It was not repaired here because the strategy is reducer-owned.

## Ruled Out

- **Rehearsing wave 1's Q10 rejection list.** The steering marks it settled; only the not-a-graph boundary was open.
- **Re-reading the verification files for W8.** W1 already counter-checked them; no W8 recommendation rests on a corrected claim.
- **Mining the context repositories again for these five sources.** The tracked references and decision records carry the same lines with repo-relative paths, so the context repositories added no unique claim this iteration.

## Dead Ends

- Mechanical coverage of goal criteria by loop rows (finding 4).
- Frontier admission for authored child loops (finding 5).
- Per-row dimension or coverage state (finding 6).
- An approval stop or `--extend` reopen flag (findings 3 and 7).

## Edge Cases

- **Ambiguous input**: none. W8's source list is explicit.
- **Contradictory evidence**: the strategy shows W2/W4/W7 unchecked while the state log records them complete; recorded above and left to the reducer.
- **Missing dependencies**: none. Every named source exists in the worktree.
- **Partial success**: none. Every planned source was read; the three adopt-now changes are contract-line edits, not code.

## Sources Consulted

- specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:12-50
- specs/system-deep-loop/loop-architecture/002-graph-engineering/handover.md:34-38
- specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/01-graph-engineering-primer.md:257-273,736-750,794-836
- specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/03-graph-primitives-and-snippets.md:275-312,339-350
- specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/findings-plain-language.md:38
- specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:73
- specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/001-completed-run-extension/decision-record.md:61-63
- specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/008-review-dimension-coverage/decision-record.md:49,64-66
- specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/011-review-frontier-mode/decision-record.md:39,44,45,70,72
- .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:26-32,100-110,114-120
- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:575-586,623-690,700-732

## Assessment

- New information ratio: 0.79
- Questions addressed: W8, Q10
- Questions answered: W8, Q10

## Reflection

- **What worked and why**: reading each source against a specific runner function turned doctrine into priced lines. The fake-edge test found a real gap because `getReadyItems` was read beside it; the competency-question method paid off only after iteration 12 had already separated bar from verify.
- **What did not work and why**: the first pass at a coverage check assumed `check` could read goal criteria; the contract has no such input, and pricing the mapping exposed it as the seventh-column class already blocked.
- **What I would do differently**: read the strategy's box text against the prior iteration records before concluding what remains open; the W2/W4/W7 mismatch would have been visible in one comparison.

## Recommended Next Focus

Reconcile the three unticked boxes by matching their exact text to the records of iterations 12, 13 and 15, then run the wave 2 synthesis pass: merge the adopt-now changes from iterations 11-17 into one ranked list, re-price each against the current runner, and name the smallest complete set for a single implementation packet. Do not re-research the settled questions.

## SCOPE VIOLATIONS

None. The iteration file, the delta file and the one-record gateway event are the only writes; the strategy, registry, dashboard and state projection were not edited directly.
