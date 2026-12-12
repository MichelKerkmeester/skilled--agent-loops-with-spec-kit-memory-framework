# Iteration 2: Graph versus rotation, and what made the retired modes costly

## Focus

Answered research questions 3 (graph vs rotation vs list) and 4 (retired modes) for this lineage.
The link between them is cost: a shape is worth its machinery only when the machinery is what makes the
work correct, and the two retired modes are the clearest local example of a mode whose machinery
outlived its value.

## Actions Taken

1. Read the graph-engineering parent spec and the status of its children, and measured the graph runtime
   that already exists.
2. Read the retired modes' problem statement and the removal-research problem statement, then the
   phase map of the removal.
3. Read the two hand-rolled loop shapes that a dynamic mode must express: the area rotation and the
   open-work hybrid.
4. Reused this lineage's own convergence run as evidence for the graph's stop gate.

## Findings

1. The two retired modes did not run on the shared runtime convergence loop. They ran on a separate
   `deep-improvement` packet and loop host, and their wiring reached the hub registry and router, the
   advisor's projection maps and drift guard, the `/deep:*` commands, the mode agent plus a copy in
   every CLI runtime, other skills and many READMEs. More than 550 files outside `specs/` mentioned one
   of the two modes or the packet. [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58]
2. Nobody held a complete map of that wiring, so a removal planned from a grep alone would leave dead
   routes, broken drift guards and stale mirrors. That is why the retirement opened with two parallel
   forced-depth research runs whose only job was inventory.
   [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:40]
   [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:5]
3. The removal itself became a multi-phase program: the phase map runs through runtime libraries and
   tests, advisor and cross-skill wiring, docs and READMEs, drift-guard repairs and a residual
   reference sweep. [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:100]
4. The four cost drivers a dynamic mode must not reproduce are therefore: a second loop host outside
   the shared runtime, a per-runtime mirror copy of the mode surface, advisor projection maps that need
   a drift guard, and registry plus router entries that every gate re-reads. [INFERENCE: based on
   findings 1 to 3]
5. The graph shape already carries production machinery, not a sketch: the stop decision script is 2637
   lines, the graph upsert is 731, the frontier admission is 1401, and there is a coverage-graph library
   plus a per-lineage graph store.
   [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:2637]
   [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/upsert.cjs:731]
   [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs:1401]
   [INFERENCE: line counts from `wc -l`]
6. The graph is not optional for a stop on the shared runtime: a missing graph decision blocks every
   non-terminal stop, and an empty graph yields `CONTINUE`. This lineage's own run shows it: with
   `nodeCount: 0` the decision came back `CONTINUE`, so an empty graph can only end at the iteration cap.
   [SOURCE: .skilled/skills/system-deep-loop/deep-research/SKILL.md:81]
   [SOURCE: convergence.cjs output for this lineage, iteration 1, nodeCount 0, graph_decision CONTINUE]
7. A rotation needs no edges. The overnight loop's whole shape is five named areas in a fixed order
   plus one row per cycle, and the row carries the evidence. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:12]
8. One shape already covered list plus rotation in a hand-rolled run. The open-work plan names its
   pattern "Evidence-gated repeat loop": a stage-1 closer reconciling a plain list of open items, a
   behavior map keeping catalog, playbook and code aligned, and a cycle runner that fans out one review
   per area, applies evidence-backed fixes, runs the gates, appends the cycle record and then checks
   convergence. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:59]
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:67]
9. The graph contract a dynamic mode would build on is not finished: the graph-engineering parent is
   In Progress while its research children are Complete, so the graph is stable enough to read and not
   stable enough to depend on. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md:46]

## Questions Answered

- GRAPH VS ROTATION: answered. A graph is the right shape when the work items have real dependency
  edges and the stop condition is coverage of the graph. A rotation is right when the areas are known
  up front and independence is the point. A plain list is right when the items are unrelated and finish
  once.
- RETIRED MODES: answered at the cost-driver level (findings 1 to 4).

## Questions Remaining

Contract detail (executor per node, per-round verify), bounding, verification ownership, nesting,
concurrency, wiring cost, fit.

## Ruled Out

- Using the graph as the universal shape. It buys dependency ordering and coverage-based stopping, and
  charges a node store, an upsert path and a mandatory graph decision before any stop.
- Reusing the retired modes' host pattern: a mode with its own packet and loop host is the exact shape
  that cost 550 files of wiring to remove.

## Dead Ends

- Treating "graph" and "rotation" as different features. They differ by one field, the declared edge,
  and one gate, whether the stop reads coverage.

## Edge Cases

- Ambiguous input: "one shape covers all three" could mean a single file format or a single mental
  model. Taken as the mental model, because a format decision belongs to the contract question.
- Contradictory evidence: none.
- Missing dependencies: the graph-engineering parent has no finished contract, so any recommendation
  that depends on graph-rooted stopping is marked provisional.
- Partial success: none.

## Sources Consulted

- specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md:46,54-66
- specs/system-deep-loop/loop-architecture/002-graph-engineering/007-expansive-depth-mode/spec.md:25
- specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58,100
- specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:5,40
- .skilled/skills/system-deep-loop/deep-research/SKILL.md:81
- .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs (line count, run output)
- .skilled/skills/system-deep-loop/runtime/scripts/upsert.cjs, frontier-admit.cjs (line counts)
- specs/.../001-research/scratch/bots-loops/004/cycles.md:12
- specs/.../001-research/scratch/bots-loops/005-011/plan.md:59-67

## Assessment

- New information ratio: 0.92
- Questions addressed: GRAPH VS ROTATION, RETIRED MODES
- Questions answered: GRAPH VS ROTATION, RETIRED MODES

## Reflection

- What worked and why: reading the retired modes' own problem statement gave the cost in one measured
  number and one failure mode, which is stronger than inferring cost from the removal plan.
- What did not work and why: the first attempt to find a "why they were costly" sentence in the child
  specs returned nothing, because the cost sentence sits in the parent spec and in the removal-research
  problem statement. Searching the parent first would have saved a call.
- What I would do differently: for the remaining questions, prefer the decision records' own wording
  over reconstructed reasoning, because the evidence bar asks for a check against those records.

## Recommended Next Focus

BOUNDING plus VERIFICATION OWNERSHIP: read the decision record and child specs of
`loop-architecture/007-bounded-re-review-loops` for the five fixes, then test each against a loop whose
shape is invented per run, and gather the build-wave evidence for workers that reported complete while
defects remained.

## INFERENCE

- INFERENCE-2 (one shape): model the run as an ordered list of work items, each item naming an executor
  and an optional `after:` list. With no `after:` it is a plain list. With a closing `repeat over:` line
  it is an area rotation. With declared `after:` entries it is a dependency graph. The three shapes then
  differ in one optional field and one gate, and a mode needs neither a graph store nor an edge schema to
  express the first two. [INFERENCE: based on findings 5 to 9]
