# Iteration 2: Graph versus rotation, and why two retired modes were costly

## Focus

Answer Q3 (GRAPH VS ROTATION) and Q4 (RETIRED MODES). Q3 asks when a dependency graph is right, when an area rotation, when a plain list, and whether one shape can cover all three. Q4 asks what made `agent-improvement` and `model-benchmark` costly and how a dynamic mode avoids the same fate. The strategy's next unchecked question selected this focus; iteration 1's recommended focus named both.

## Actions Taken

1. Read the bots `004/cycles.md` rotation list, cycle rows and stop conditions.
2. Read the `005-011` plan and tasks: the Stage 1 open-item closure and the six-area review loop with its two convergence rules.
3. Read the `005` decision record and phase map: eight build phases, one per change set, with per-phase transition dependencies.
4. Read the `005/combined-synthesis.md` provenance columns for the orchestrator's verification role.
5. Read the graph-engineering packet's research summary for when graphs are recommended.
6. Read the deprecation packet's problem statement and removal-research statement to price a mode.

## Findings

1. **A plain list is the right shape when the items are independent and each has its own observable check.** The bots `005-011` Stage 1 closes open records with one task per item and a per-task verify command; the tasks carry no cycle and no dependency, only a command whose output closes the row. A list is therefore not a degraded graph; it is the correct shape when ordering is irrelevant. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/tasks.md:49-64]

2. **An area rotation is the right shape for continuous improvement where the same quality bar must sweep every area repeatedly.** The bots `004` log fixes the rotation as runtime/CLI, docs, slash commands and assets, CLI UX, tests, then back to the first with a new focus, and records one row per cycle with area, executors and outcome, findings by severity, fixed and held items, commits and gates. The `005-011` plan adds the stop rule: one full six-cycle rotation with no fix passing the evidence bar, or two consecutive cycles with no P0/P1. That is a rotation with a convergence exit, not a dependency graph. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1-20] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:163]

3. **A dependency graph is the right shape when changes share files or must land in an order, and the bots build is the worked case.** The `005` decision record splits the build into one phase per change set, children 003 to 009 plus a terminal polish phase 010, and the phase map states which transitions are free and which are blocked: 003 to 004 has no dependency because the change sets touch separate files, while 010 requires 006 and 009 to have landed because it edits the same screen files. Eight phases run as dependency waves and the orchestrator verifies each wave. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/decision-record.md:40] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/spec.md:150-179] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/README.md:6]

4. **The repository's own graph-engineering research says a graph is for complex or high-concurrency work and is the wrong default for simple or linear work.** The research summary records typed state/edges, admission-checked routing, subgraphs, checkpointing and work/control graph separation, then names the boundary: use graphs for complex/high-concurrency, not simple/linear work. A dynamic mode that always builds a graph would therefore contradict the packet that motivates it. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md:146]

5. **One representation can cover all three shapes if the contract is "ordered stages with optional dependencies and an optional repeat block".** A list is a stage list with no dependencies and one pass; a rotation is one stage repeated over an area list with a round cap and a convergence exit; a dependency graph is a stage list with `depends_on` edges. A free-form graph with cycle edges is not needed: the rotation's repeat is a bounded loop over a stage, not an arbitrary back-edge. That keeps the contract at three fields (`stages`, `depends_on`, `repeat`) instead of a graph engine. [INFERENCE: based on 004/cycles.md:1-20, 005/spec.md:150-179, and 005-011/plan.md:163]

6. **The retired modes were costly because each mode multiplied routing, packet and mirror surface across the repo, not because their loop logic was wrong.** `system-deep-loop` registered five modes; `agent-improvement` and `model-benchmark` ran on a shared `deep-improvement` packet and loop host rather than the runtime convergence loop, and their wiring reached the hub registry and router, the advisor's projection maps and drift guard, the `/deep:*` commands, the agent and its copies in every CLI runtime, other skills, and many READMEs. More than 550 files outside `specs/` mentioned one of them. [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58]

7. **Retiring those modes cost a full multi-phase program because nobody held the wiring map.** The removal research states that a removal planned from a grep alone leaves dead routes, broken drift guards and stale mirrors, so it needed two parallel 10-iteration inventories before planning. The deprecation packet then ran thirteen phases, from command and agent deletion through runtime libraries, advisor wiring, docs, residual sweeps and drift-guard repairs. That is the concrete price a per-shape mode charges when it is retired. [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:40] [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:100-125]

8. **A dynamic mode avoids that fate by being one routing identity with a per-run shape, not one identity per shape.** The cost driver above is per-mode surface: registry entry, advisor projection, commands, mirrors and a maintained packet. If the new mode registers once and reads the shape from the packet file, a new shape adds no advisor alias, no command, no mirror and no drift-guard corpus entry; the only shared surface is the generic mode's own file and validator. This is also why the shape must be data, not a new `runtimeLoopType`. [INFERENCE: based on mode-registry.json:21-22 and 003-deprecate-improvement-modes/spec.md:58]

## Ruled Out

- Always using a dependency graph: rejected because the repository's graph research explicitly bounds graphs to complex/high-concurrency work and the bots Stage 1 closure is a plain list.
- Modeling the area rotation as an arbitrary graph cycle: rejected because a rotation is a bounded repeat over a stage list; a cycle edge forces a counter and an exit anyway, so the `repeat` block is the smaller contract.
- Registering one mode per shape (`/deep:graph`, `/deep:rotation`, `/deep:list`): rejected by the deprecation evidence, which prices each extra mode at hundreds of files and a multi-phase retirement.

## Dead Ends

- Looking for a generic graph executor already wired into `system-deep-loop`: the runtime exposes only `research` and `review`; no generic graph runner exists, so the graph must be expressed in the loop contract.

## Edge Cases

- Ambiguous input: "one shape covers all three" could mean one visual shape or one data contract. Selected interpretation: one data contract (ordered stages + optional dependencies + optional repeat), because that is what an executor reads.
- Contradictory evidence: the phase map lets 003 to 004 land in any order while the build is described as waves; resolved by reading "wave" as a topological layer, not a fixed order — free transitions are the same wave.
- Missing dependencies: the copied `005` does not include the eight build phase bodies, only the phase map and decision record; the claims about dependency waves rest on those two documents plus the scratch README.
- Partial success: none.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1-20`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:30,100,163`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/tasks.md:49-64,92`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/decision-record.md:40`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/spec.md:150-179`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/README.md:6`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md:146`
- `specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58,100-125`
- `specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:40`
- `.skilled/skills/system-deep-loop/mode-registry.json:21-22`

## Assessment

- New information ratio: 0.78
- Questions addressed: GRAPH VS ROTATION, RETIRED MODES
- Questions answered: both; Q3 has a shape-selection rule and one contract, Q4 names the cost driver and the avoidance rule.

## Reflection

- What worked and why: reading the phase-map transition table rather than only the plan summary exposed the real dependency data (free 003→004, blocked 010 on 006 and 009). The deprecation packet's "550 files" line turned a vague "modes are costly" into a countable price.
- What did not work and why: the copied `005` folder does not include the build phase bodies, so the wave claim had to be grounded in the phase map and decision record instead of the code.
- What I would do differently: in iteration 3, read a packet's transition table before its prose whenever the question is about ordering.

## Recommended Next Focus

BOUNDING and VERIFICATION OWNERSHIP: read the bounded re-review-loop packet's fixes (stable finding identity, round caps, scope rules, lineage reaping) and the bots build's orchestrator-verification evidence, then state how both apply to a shape invented per run.
