# Iteration 1: Primitives and the smallest loop-spec contract

## Focus

Answer Q1 (PRIMITIVES) and Q2 (CONTRACT). Q1 asks which existing primitives a dynamic loop can compose instead of rebuilding, and what each gives and lacks. Q2 asks what the smallest on-the-spot loop spec is and where it should live. The strategy's first unchecked question selected this focus; no exhausted approach applied.

## Actions Taken

1. Read the goal template, the goal authoring standard section 4, and the `loop_cap` rule in `lint-goal-criteria.cjs`.
2. Read `goal.cjs packet` output fields and the goal-posture rule in `AGENTS.md`.
3. Read the mode registry, the deep-research state-format index, and the convergence module's stop vocabulary.
4. Read the fan-out spawn contract in the deep-research YAML, `fanout-run.cjs`'s concurrency comment, and the native-lineage refusal.
5. Read `validate.sh` usage/exit codes and the continuity writer's `--full-auto` field contract.
6. Read the phase-definition thresholds and the bots rotation log (`cycles.md`) to test each primitive against a concrete loop.

## Findings

1. **`goal.md` is a durable directive with checkable completion criteria and a volatile log, and it already carries a review-loop bound — but it has no executor, graph, or round state.** The template fixes Objective, Decisions, Completion Criteria and Log sections; the authoring standard requires any loop that repeats until zero active P0/P1 to name a round cap and a no-progress exit, and `lint-goal-criteria.cjs` exits 1 with a `loop_cap` row when either is missing. The cap units are rounds/generations/passes/cycles, never iterations. What it lacks: no node graph, no executor per node, no machine-readable evidence record, and the durable slice is capped at 4,000 characters. [SOURCE: .skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41-89] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:58-74] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:65-79]

2. **The goal hook is a read/print surface, not a run-state store.** `goal.cjs packet` prints `packet_budget`, a hash, `objective_slice` and `chat_slice` for a packet, and the session actions (`bind`) are separate; the goal-posture rule forbids sending anything but the `chat_slice` and forbids sending it when `packet_budget` is over. That gives compaction-safe goal continuity across sessions, but it records no loop shape, node status, executor or round history. [SOURCE: .skilled/hooks/goal/bin/goal.cjs:207-218] [SOURCE: AGENTS.md:143-145]

3. **The deep-loop runtime already externalizes state, separates writers, and computes a legal stop; its cost is that the loop type is a closed vocabulary.** The packet keeps config, an append-only state JSONL, a strategy with machine-owned sections, a reducer-owned registry and dashboard, and one iteration record per pass with `type`, `iteration`, `status`, `focus`, `newInfoRatio`, `findingsCount` and `answeredQuestions`. `convergence.cjs` derives STOP/CONTINUE from those files (stop reasons include `converged`, `maxIterationsReached`, `consecutiveFailures`, `stuckThresholdReached`, `minIterationsNotReached`, `frontierOpen`), but the mode registry declares `runtimeLoopType` as exactly `research|review` and says it is never inferred from `workflowMode`. A third shape therefore costs a registry entry, reducer vocabulary and convergence wiring, which is the machinery the dynamic mode is meant to avoid copying. [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:7-9] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21-22] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:12-16] [SOURCE: .skilled/skills/system-deep-loop/deep-research/references/state/state-format.md:120-140]

4. **CLI fan-out gives isolated parallel execution but is a multi-run parallelizer, not an in-packet graph runner.** `fanout-run.cjs` builds `lineages/<label>/` directories, runs them under a concurrency cap, and later merges them; the workflow refuses a native fan-out lineage before anything spawns, and `step_reject_extend_with_fanout` refuses `--extend` on a fan-out config because a fan-out run jumps straight to synthesis. It is useful for breadth across executors, but it cannot express "node A then node B in the same packet" and it does not help a single nested loop. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365-376] [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:422-429] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3475,5660]

5. **`validate.sh` is the objective structural gate; `generate-context.js` is the compaction/hand-over writer, and neither knows about loop shape.** `validate.sh` exits 0 on pass, 1 on user error, 2 on validation error, 3 on system error, and `--strict` adds strict-only rules. `generate-context.js` defaults to plan-only and only `--full-auto` writes continuity, with `recent_action`/`next_safe_action` capped at 96 characters and 16 words and `blockers`/`key_files` capped at 5 items. Both are reusable as the loop's verify and close steps, but neither can carry the nodes, executor choice, round cap or no-progress exit. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:60-94] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:40-59] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133-136]

6. **Phase children and `cycles.md` are the two real precedents for nesting and logging, and they divide cleanly.** A phase parent is detected by child folders plus a child `spec.md`/`description.json`, keeps only the lean trio at parent level, and puts heavy docs in children, so a nested loop gets an owned folder and a valid packet scope for free. `cycles.md` demonstrates the log half: one row per area-rotation cycle with area, executors and outcome, findings by severity, fixed/held items, commits and gates. The log is complete but human-owned; nothing in it is machine state the next round can read. [SOURCE: .skilled/skills/system-spec-kit/references/structure/phase-definitions.md:61-64] [SOURCE: .skilled/skills/system-spec-kit/references/structure/phase-definitions.md:146-147] [SOURCE: .skilled/skills/system-spec-kit/references/structure/phase-definitions.md:171-173] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1-20]

7. **The smallest honest loop spec is a packet-local `loop.md` with a fenced machine header and a round log; a goal section or command arguments cannot hold it.** The required header fields are: `kind` (graph, rotation or list), `nodes`/`order` (or a rotation list), `executor` per node, `evidence_bar`, `verify` (the per-round command or check), `round_cap`, `no_progress_exit`, and `stop` (convergence rule). `goal.md` cannot host it: its durable slice is capped and its Decisions are frozen amendment targets, while the run shape must be replaceable per run. Command arguments cannot host it: they do not survive compaction or hand-over. A packet file survives both and can be pointed at from one goal Decision. [INFERENCE: based on goal.md.tmpl:41-89, authoring-standards.md:58-74, and generate-context.js:133-136]

8. **A loop spec that lives in a packet file must still satisfy the goal lint's vocabulary, so its cap must be expressed in rounds, not iterations.** The lint only scans Decisions and Completion Criteria, and its cap pattern accepts rounds/generations/re-reviews/re-runs/passes/cycles. If the loop header says `maxIterations: 5`, the goal lint sees no cap; if the goal Decision repeats `round_cap: 3` in words, the lint is satisfied. This is the smallest change that keeps both artifacts honest. [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:65-79] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:70-74]

## Ruled Out

- Treating `goal.md` alone as the loop contract: rejected because the durable slice is capped at 4,000 characters and the Log is explicitly volatile, so per-round state cannot be read back reliably.
- Reusing `deep-research-config.json` as the generic loop spec: rejected because it is reducer-owned, mode-bound, and has no field for nodes, edges or executor-per-node; copying it would recreate the machinery the operator asked to avoid.

## Dead Ends

- Searching for an existing generic loop-spec file under `.skilled/skills/system-deep-loop/`: the registry has only `research` and `review` modes, and `runtimeLoopType` is validated against exactly those two. A new generic file has to be introduced, not found.

## Edge Cases

- Ambiguous input: "loop spec" could mean a human document or a machine config. Selected interpretation: a packet-local markdown file with one fenced YAML block that a command can parse and a human can read; the alternative (pure JSON) is deferred because it loses the round log.
- Contradictory evidence: `authoring-standards.md` says the cap unit is rounds, while the deep-loop config uses iterations. Resolved by keeping the loop header in rounds and leaving iterations to the runtime's inner cap; both are named in the contract.
- Missing dependencies: none; all cited files exist in this checkout.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41-89`
- `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:58-74`
- `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:65-79`
- `.skilled/hooks/goal/bin/goal.cjs:207-218`
- `AGENTS.md:143-145`
- `.skilled/skills/system-deep-loop/mode-registry.json:7-9,21-22`
- `.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:12-16`
- `.skilled/skills/system-deep-loop/deep-research/references/state/state-format.md:120-140`
- `.skilled/commands/deep/assets/deep-research.yaml:365-376,422-429`
- `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3475,5660`
- `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:60-94`
- `.skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:40-59,133-136`
- `.skilled/skills/system-spec-kit/references/structure/phase-definitions.md:61-64,146-147,171-173`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1-20`

## Assessment

- New information ratio: 0.83
- Questions addressed: PRIMITIVES, CONTRACT
- Questions answered: both; Q1 has a give/lack row per primitive, Q2 has a concrete file shape and the lint constraint.

## Reflection

- What worked and why: reading the lint rule's exact regex vocabulary before proposing the contract prevented a spec that would fail the goal lint. The `cycles.md` log confirmed that the human log and machine state are separate concerns.
- What did not work and why: an initial attempt to treat the goal template's Log as the round log failed because the authoring standard marks it volatile and the durable slice capped; the log cannot be the source the next round reads.
- What I would do differently: read the goal budget rule before drafting the contract; the 4,000-character cap is the reason the contract cannot be a goal section.

## Recommended Next Focus

GRAPH VS ROTATION and RETIRED MODES: compare the bots 004 area rotation and the 005 dependency-wave build against a plain list, then read the deprecation packet to name the cost that retired `agent-improvement` and `model-benchmark`.
