# Iteration 1: Primitives a dynamic loop can compose, and the smallest loop spec

## Focus

Answered research questions 1 (primitives) and 2 (contract) for this lineage: which existing
artifacts a dynamic loop can compose instead of rebuilding, what each gives and lacks, and what the
smallest on-the-spot loop spec is plus where it should live.

Selected interpretation of "smallest loop spec": the durable surface a run is created from, not the
executor brief and not the reducer. Deferred alternatives are named in Edge Cases.

## Actions Taken

1. Read the goal lint contract, the goal state module, the mode registry extension block, the
   spec-kit nesting and completion-gate rules, and the two hand-rolled bot loops.
2. Measured the machinery the mode must avoid copying (`wc -l` on the research workflow and skill).
3. Compared the hand-rolled specs (`cycles.md`, `fanout-config.json`) against the runtime's contract.

## Findings

1. `goal.md` is already a loop-spec surface with a linted cap-and-exit contract. The authoring
   standard requires every repeat-until-clean loop to name a round cap and a no-progress exit, and
   forbids an iteration count as that cap. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:70]
2. The failure that rule exists for is recorded in the same place: an uncapped "review again until
   clean" ran one packet for 25 rounds and never reached zero. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:72]
3. That rule is executable today: `lint-goal-criteria.cjs` scans only the Decisions and Completion
   Criteria sections, prints a `loop_cap` row naming the missing part, and exits 1.
   [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:312]
   [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:721]
4. The guard's blind spot is its trigger. It fires only when one line carries both a repeat word
   (`until`, `again`, `reruns`, `each round`, ...) and a clean target (`0 active P0`, `round ... clean`,
   ...). A loop shaped as a rotation or a graph whose criteria never use those words passes with no
   cap and no exit at all. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:61]
   [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:62]
   [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:305]
5. The cap vocabulary is round-shaped, not graph-shaped: the accepted units are rounds,
   generations, re-reviews, reruns, passes and cycles, so a bounded graph walk has no phrasing that
   satisfies the linter. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:67]
6. The mode registry already reserves the extension point a dynamic mode needs: `extensions.runtime-loop`
   states that custom backends carry an explicit null `runtimeLoopType` and name their own backend
   path, and that `runtimeLoopType` is never inferred from `workflowMode`.
   [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21]
   [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:22]
7. Goal state is already isolated per (workspace, runtime, session): the scope key hashes all three,
   the state file is named by that digest, and mutations take a per-scope file lock.
   [SOURCE: .skilled/hooks/goal/lib/goal-core.cjs:228]
   [SOURCE: .skilled/hooks/goal/lib/goal-core.cjs:242]
   [SOURCE: .skilled/hooks/goal/lib/goal-core.cjs:751]
8. The hand-rolled overnight loop's durable shape is one prose rotation line plus one table row per
   cycle, each row carrying area, executors and outcome, findings by severity, fixed and held items,
   commits and gate numbers. No reducer, no schema, no dashboard.
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:12]
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:20]
9. The hand-rolled fan-out spec is five lines of JSON: executor kind, model, effort, service tier,
   iteration budget, label, count, plus a concurrency number.
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/fanout-config.json:1]
   Against that, the machinery the new mode must not copy measures 2322 lines in the research workflow
   alone, plus a 329-line mode skill. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:2322]
   [SOURCE: .skilled/skills/system-deep-loop/deep-research/SKILL.md:329] [INFERENCE: line counts from `wc -l` on both files]
10. The packet layer already supplies the missing verification bar: two completion gates, where a
    completed P0 or P1 item must cite evidence and `AC_COVERAGE` requires each criterion's evidence to
    trace into the merged tasks document. [SOURCE: .skilled/skills/system-spec-kit/SKILL.md:117]
    [SOURCE: .skilled/skills/system-spec-kit/SKILL.md:123]

## Questions Answered

- PRIMITIVES: answered at finding level. Each primitive's give and lack is recorded: goal.md gives a
  linted cap and exit (findings 1 to 5), the registry gives a null-backend extension point (6), goal
  state gives scoped locking (7), cycles.md gives a row-per-cycle log (8), the packet gives the
  evidence bar and gate vocabulary (10).
- CONTRACT: answered as a recommendation in INFERENCE-1 below.

## Questions Remaining

All eight other questions, plus the second half of Q2 (executor per node, per-round verify).

## Ruled Out

- Treating the deep-research YAML as the reusable substrate. Its per-iteration prompt pack, gateway
  ledger and reducer assume a fixed loop type and a fixed shape, which is the machinery the operator
  asked to avoid.
- Proposing a new loop-spec file format before checking the goal lint. The lint already covers cap and
  no-progress exit for the loop shapes it can see.

## Dead Ends

- Reading `goal.md` as prose only. It is the linted durable directive, so any new loop-spec surface
  must either extend it or explain why the lint cannot see the new shape.

## Edge Cases

- Ambiguous input: "smallest loop spec" could mean the dispatch brief or the durable surface. Taken as
  the durable surface, because the brief is rendered by the workflow and the operator asked for what a
  run is created from.
- Contradictory evidence: none found this iteration.
- Missing dependencies: no `resource-map.md` at this packet, so no coverage gate applies; recorded and
  continued.
- Partial success: none; every intended read resolved.

## Sources Consulted

- .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:46-100
- .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:55-90, 275-330, 519-560, 639-721
- .skilled/hooks/goal/lib/goal-core.cjs:200-250, 689-760
- .skilled/skills/system-deep-loop/mode-registry.json:1-40
- .skilled/skills/system-spec-kit/SKILL.md:14-30, 100-150
- .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:1-15
- .skilled/commands/deep/assets/deep-research.yaml (line count)
- .skilled/skills/system-deep-loop/deep-research/SKILL.md (line count)
- specs/.../001-research/goal.md:37-70, spec.md:57-100
- specs/.../001-research/scratch/bots-loops/004/cycles.md:12-20
- specs/.../001-research/scratch/bots-loops/005/fanout-config.json:1-5

## Assessment

- New information ratio: 0.90
- Questions addressed: PRIMITIVES, CONTRACT
- Questions answered: PRIMITIVES (evidence complete for the composition list)

## Reflection

- What worked and why: reading the goal lint source rather than the goal docs alone exposed the
  trigger regular expressions, which is where the real limit sits. The doc promised a guard; the code
  showed which loops the guard can see.
- What did not work and why: an early `head -40` of `cycles.md` returned a very large row and had to be
  re-read with `grep -n`, because the table rows are paragraph-length. Narrow reads are the correct
  default for this corpus.
- What I would do differently: for the remaining questions, quote the decision record's own wording
  before proposing a change, so the "check against the decision records" part of the evidence bar is
  answered inside the iteration rather than deferred.

## Recommended Next Focus

GRAPH VS ROTATION plus RETIRED MODES: read `loop-architecture/002-graph-engineering` for the graph-shape
decision already taken, and `loop-architecture/003-deprecate-improvement-modes` for the cost that
retired two modes, then decide whether one shape can cover graph, rotation and list.

## INFERENCE

- INFERENCE-1 (CONTRACT): the smallest loop spec is the existing `goal.md` durable directive plus a
  row-per-run table, not a new YAML file. The directive already carries the cap, the no-progress exit,
  the frozen decisions and the command-checkable criteria, and it already nests in any packet or phase
  child. The smallest change that makes it express a graph is to widen the linter's loop trigger to a
  declared shape marker (for example a `Loop:` row in Decisions naming the shape and the round cap),
  and to accept graph vocabulary in the cap unit list. [INFERENCE: based on findings 1 to 6 and 10]
