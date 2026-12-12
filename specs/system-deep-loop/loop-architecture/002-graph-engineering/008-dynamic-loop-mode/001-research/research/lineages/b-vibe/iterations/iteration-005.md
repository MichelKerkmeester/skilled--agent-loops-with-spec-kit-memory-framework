# Iteration 5: Wiring cost, fit, and the operator hypotheses checked one by one

## Focus

Answered research questions 9 (wiring cost) and 10 (fit), and checked the operator's remaining
hypotheses against the repository. This is the last iteration in this lineage's budget, so the
recommendations that span iterations are consolidated in the synthesis, not here.

## Actions Taken

1. Read the mode-integration checklist in the create-skill parent reference and the routing reference's
   two-stages section.
2. Read the command metadata array and both `/deep:*` command headers.
3. Verified the fan-out extend refusal, the host-session executor guard, the single-executor refusal for
   this executor kind, the anchor-rot incident and the per-hub gate misfire.

## Findings

1. Adding a mode touches eleven named surfaces, and only four of them have a gate. `parent-skill-check`
   covers packet registration, the stage-one signals, the tie-break and the leaf manifest; the command
   mirrors belong to separate mirror checkers; the hub `SKILL.md` mode table is checked only for being
   named; rows 4, 5, 6, 8 and 10 have no gate at all.
   [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:257]
   [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:269]
2. The two surfaces most often missed are the hub's own `SKILL.md` mode table, because it is the fallback
   discovery surface when the advisor is unreachable, and the runtime command mirrors, because a command
   present in one runtime tree and absent from three is unreachable from those three.
   [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md:69]
   [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md:73]
3. The routing class sets the floor. A `metadata` mode skips the advisor projection row entirely, while a
   `lexical` or `alias-fold` mode is advisor-visible by name and needs it plus a drift guard.
   [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:266]
   [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:250]
4. The registry today holds exactly two modes, both `lexical`, both carrying a command. That is the whole
   shipped surface a third mode would sit beside.
   [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:22]
5. Command metadata is one fleet-wide array with a row per command, carrying the command string, owning
   mode, description, argument hint, mutation class, Gate 3 location and the ask-first set. A new command
   is therefore one row here plus one shipped command file plus a mirror sync per runtime.
   [SOURCE: .skilled/skills/system-deep-loop/command-metadata.json:1]
6. Hypothesis confirmed: a fan-out run refuses `--extend` as a hard stop before any lineage spawns, with a
   usage error that says nothing was spawned and the run is unchanged.
   [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365]
   [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:375]
7. Hypothesis confirmed: a dispatch from the operator's own CLI session is refused by an ancestry check and
   a session-variable check, and `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` skips exactly those two layers
   while the lineage, stack and lockfile layers still refuse. The child environment filter drops the
   variable so a nested dispatch never inherits it.
   [SOURCE: .skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md:31]
8. Hypothesis partly confirmed, partly corrected: this executor kind cannot run as a single executor at
   all, because the workflow's own branch refuses it and names the fan-out requirement. The read-only
   sandbox write failure is therefore a flag and configuration outcome, not a runtime limit: this lineage's
   own invocation record shows no sandbox mode and no sandbox enforcement.
   [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:457]
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/b-vibe/invocation-metadata.json:1]
9. Hypothesis confirmed: literal line citations rot between waves. The bots cycle log records 134
   architecture anchors moved by a git-diff script rather than a worker, and the same cycle table records
   stale `ARCHITECTURE.md` anchors found and fixed.
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:21]
10. Hypothesis confirmed: a verification command can be green and about something else. A per-hub gate run
    without its hub argument reports on whichever hub it defaults to, and the reference names that as the
    green-run-lies case.
    [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md:84]
11. Fit: both shipped commands are thin routers that execute an owned workflow YAML, both use the same
    `:auto` and `:confirm` suffix pair, and both are `lexical`. A new command in that family with the same
    suffix pair would be `/deep:loop` with `:auto` and `:confirm`.
    [SOURCE: .skilled/commands/deep/research.md:2]
    [SOURCE: .skilled/commands/deep/review.md:2]

## Questions Answered

- WIRING COST: answered. The minimum honest set for a `metadata`-routed dynamic mode is nine of the eleven
  rows: packet registration, stage-one signals, tie-break, stage-two intent, advisor vocabulary in
  `graph-metadata.json`, the hub `SKILL.md` mode table, doctor metadata, the regenerated leaf manifest and
  the command mirrors. Row 5 applies only to a hub that defines a full inventory, and row 10 only to a
  non-`metadata` mode.
- FIT: answered as a recommendation in INFERENCE-8.

## Questions Remaining

Only the contract detail (executor per node, per-round verify shape) is open, and it belongs to the
synthesis rather than to another iteration; the budget is spent.

## Ruled Out

- Registering the dynamic mode as `lexical`. It would add the advisor projection maps and their drift
  guard, which are two of the four cost drivers iteration 2 identified.
- Converting `/deep:research` and `/deep:review` into presets of the new mode. Each owns a workflow YAML of
  more than two thousand lines, its own reducer, dashboard and stop policy; folding them in is the shape of
  the removal that cost 550 files.

## Dead Ends

- Looking for a gate that covers all eleven surfaces. None exists, and the reference says so explicitly:
  a hub can pass every check with a mode no request can reach.

## Edge Cases

- Ambiguous input: "minimum honest set" could mean the fewest files that route, or the fewest that route and
  stay reachable. Taken as the second, because the reference's whole argument is that the two differ.
- Contradictory evidence: the workflow refuses this executor kind as a single executor, yet the same kind
  runs as a fan-out lineage, which this run proves by executing. Both recorded; the distinction is
  single-executor versus lineage.
- Missing dependencies: the bots build-wave worker logs are still not in the corpus, so the re-queue guard
  defect rests on the operator's brief alone and is reported as an observation, not a citation.
- Partial success: none of the five hypotheses was left unchecked; one was corrected in part (finding 8).

## Sources Consulted

- .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:245-300
- .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md:63-96
- .skilled/skills/system-deep-loop/mode-registry.json:20-40
- .skilled/skills/system-deep-loop/command-metadata.json
- .skilled/commands/deep/research.md:1-5, review.md:1-5
- .skilled/commands/deep/assets/deep-research.yaml:365-376
- .skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md:31
- .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:457
- specs/.../lineages/b-vibe/invocation-metadata.json
- specs/.../001-research/scratch/bots-loops/004/cycles.md:21

## Assessment

- New information ratio: 0.90
- Questions addressed: WIRING COST, FIT
- Questions answered: WIRING COST, FIT (as a recommendation)

## Reflection

- What worked and why: the integration checklist already stated which rows have no gate, so the wiring
  answer needed no inference about gate coverage. Verifying each hypothesis against one file also cost one
  call each, because the guard names are searchable strings.
- What did not work and why: the build-wave logs are still absent, so one hypothesis can only be carried as
  an operator observation. Repeating the search in a fifth iteration would have been waste.
- What I would do differently: verify the executor-hypothesis before the wiring question in the same
  iteration, because it is cheap and it changes how strongly the fit recommendation can lean on the sandbox
  argument.

## Recommended Next Focus

None: this lineage's iteration budget is spent. The synthesis consolidates the ten answers, the
recommendation ranking under the five-part evidence bar, the loop-spec contract and the later-phase
proposal.

## INFERENCE

- INFERENCE-7 (wiring): register the dynamic mode with `routingClass: metadata` and a null
  `runtimeLoopType`, and touch nine surfaces. That keeps the advisor projection maps and their drift guard
  out of the change, which is the single largest saving available.
  [INFERENCE: based on findings 1 to 4]
- INFERENCE-8 (fit): ship `/deep:loop` with `:auto` and `:confirm`, keep `/deep:research` and
  `/deep:review` separate, and let the new command own only the loop-shape decision and its state.
  The two existing modes stay as they are because their cost is already paid and their shape is already
  fixed; the new mode earns its place by expressing shapes neither of them can.
  [INFERENCE: based on findings 4, 5 and 11]
- OBSERVATION-1 (unverified): the worker that reported complete while its guard fix would have re-queued a
  run on every later answer rests on the operator's brief. No repository record of that defect was found in
  the copied corpus. The recommendation that follows from it in the synthesis is therefore argued from the
  Gate 3 child stop (recorded at `007-bounded-re-review-loops/spec.md:87`) and the four-part proof shape in
  `005/combined-synthesis.md:110`, both of which are repository evidence for the same failure class.
