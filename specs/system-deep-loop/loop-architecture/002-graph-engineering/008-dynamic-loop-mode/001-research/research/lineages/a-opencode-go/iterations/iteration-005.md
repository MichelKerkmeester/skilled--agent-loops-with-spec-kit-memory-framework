# Iteration 5: Wiring cost and the command's fit beside research and review

## Focus

Answer Q9 (WIRING COST) and Q10 (FIT). Q9 asks the minimum honest set of registry, router, command metadata, advisor and mirror changes for a new mode. Q10 asks the command name and modes, how it differs from `/deep:research` and `/deep:review` without duplicating them, and whether those should become presets. Iteration 4's recommended focus named both.

## Actions Taken

1. Read the parent-hub add-a-mode surface table and its verification commands.
2. Read `mode-registry.json`'s custom-backend extension and the hub's `hub-router.json`.
3. Read the hub `SKILL.md` mode table and `command-metadata.json` entries.
4. Read the `/deep:research` and `/deep:review` argument hints and discriminator blocks.
5. Read the deprecation packet's 550-file and thirteen-phase cost again as the migration baseline.
6. Checked which runtime command mirrors exist in this checkout.

## Findings

1. **The registry already has a documented slot for a custom backend, so the new mode does not need a new convergence loop type.** The `extensions.runtime-loop` block says custom backends carry an explicit null `runtimeLoopType` and name their backend path, and the hub `SKILL.md` repeats that `runtimeLoopType` is explicitly null for a custom backend and never inferred from `workflowMode`. A `/deep:loop` entry can therefore register as `backendKind: custom`, `runtimeLoopType: null`, and a named backend, leaving `convergence.cjs`'s two loop types untouched. [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21] [SOURCE: .skilled/skills/system-deep-loop/SKILL.md:61]

2. **A `metadata` routing class avoids the advisor projection maps entirely; a `lexical` class adds permanent synchronization work.** The registry says the advisor keeps hardcoded projection maps in sync with the registry via a CI drift-guard test, and the parent-hub reference says a `metadata` mode needs none of the projection or scorer work while a `lexical` or `alias-fold` mode does. The new mode should be `metadata`: its vocabulary reaches the advisor only through the hub's `graph-metadata.json`. [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:5,21] [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:130-137]

3. **The authoritative add-a-mode surface list has eleven rows, and a green gate covers only four of them.** The table names packet registration, stage-one signals, stage-one tie-break, stage-two intent, stage-two inventory, advisor vocabulary, the human-facing mode table, doctor metadata, the leaf manifest, projection maps (non-metadata only) and command mirrors. The reference states plainly that `parent-skill-check` covers rows 1-3 and 9, while rows 4, 5, 6, 8 and 10 have no gate, so a hub can pass every check with a mode no request can reach. That is the real wiring cost: not the registry line, but the ungated vocabulary on both stages. [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:255-285]

4. **Two surface rules fail silently if the keys diverge: the tie-break must be an exact permutation of the registry, and `INTENT_SIGNALS` keys must equal `RESOURCE_MAP` keys.** The reference calls out both as specific failures (tie-break check 5e, stage-two keys), and says a new workflow mode belongs after the workflow modes in the permutation. A dynamic mode added in the wrong tie-break position loses every keyword tie to an existing mode. [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:259-266]

5. **Command mirrors are a separate surface from the hub gate and are generated, not hand-created.** The reference assigns `.codex/prompts/`, `.pi/prompts/`, `.cursor/commands/` and `.claude/commands/` to their own sync scripts, and warns that a command present in one runtime tree and absent from three is unreachable from those three. This checkout already carries `.opencode/commands/deep/` beside `.claude/commands/deep/` and `.codex/prompts/deep/`, so `/deep:loop` has five or more mirror targets, not one. [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:270-274] [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md:58-64]

6. **The command surface is itself a contract: `command-metadata.json` carries the argument hint, mutating flag, Gate 3 location, ask-first budget question and choreography.** The existing research and review entries each declare their choreography as hub SKILL, packet SKILL, then presentation asset. A new command that omits this file is still reachable through the registry, but it loses the runtime's intent and budget handling. [SOURCE: .skilled/skills/system-deep-loop/command-metadata.json:1-56]

7. **Research and review are large, mature, fixed workflows, and turning them into presets would repeat the retired-mode migration.** `/deep:research` alone runs a 2,322-line workflow; review has its own bounded re-review mode, convergence vocabulary, reducer, ledger and fan-out. The deprecation packet priced a two-mode retirement at more than 550 files outside `specs/` and thirteen phases; rewriting the two healthy modes as presets would touch the same surfaces plus their runtime contracts, for no user-visible gain. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1-10] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md:54] [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58,100-125]

8. **`/deep:loop` fits as a third, shape-agnostic command with `:auto` and `:confirm`, and its differentiator is the per-run shape and evidence bar rather than a fixed metric.** Research's contract is novelty convergence toward `research/research.md`; review's is severity-weighted findings and a verdict; neither can express a six-area rotation or a dependency wave without hand-rolling `cycles.md`. The loop command should take the shape from the packet contract, apply the mode's bounds (round cap, no-progress exit, verify stage, isolation), and compose the existing goal, phase-child, continuity and `validate.sh` surfaces. [SOURCE: .skilled/commands/deep/research.md:1-45] [SOURCE: .skilled/commands/deep/review.md:1-45] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:163]

9. **The minimum honest build is: register one `metadata` mode, wire both routing stages, regenerate the leaf manifest, add the command and its mirrors, and verify with a real request; keep research and review separate.** Concretely: (1) `mode-registry.json` entry with null `runtimeLoopType` and a backend path; (2) `hub-router.json` signal, vocabulary class and exact tie-break permutation; (3) root `ROUTER.md` intent and resource keys; (4) hub `graph-metadata.json` vocabulary; (5) hub `SKILL.md` mode table; (6) hub `description.json`; (7) regenerated `leaf-manifest.json`; (8) `.skilled/commands/deep/loop.md` plus presentation, compiled contract and `command-metadata.json`; (9) runtime command mirrors; (10) the `deep-loop` packet with `SKILL.md`, `ROUTER.md` and references; (11) replay both stages and run `parent-skill-check.cjs` with the hub path. [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:255-290] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21-22]

## Ruled Out

- Making `/deep:research` and `/deep:review` presets in the first build: rejected because their migration cost matches the retired-mode program and gains nothing a user can see.
- Registering the loop as `lexical`: rejected because it adds permanent advisor projection and drift-guard maintenance for no routing benefit; `metadata` is the documented default for new hubs and surfaces.
- A new `runtimeLoopType`: rejected because the registry already documents `null` for a custom backend and `convergence.cjs` accepts only `research|review`.
- Adding the mode as a fourth lexical identity with its own advisor entry: rejected by the one-identity rule and the retired-mode cost.

## Dead Ends

- Looking for a command-mirror generator that writes every runtime in one call: the reference names separate sync scripts per runtime, so the build must run each or the CI check will report the missing trees.

## Edge Cases

- Ambiguous input: "minimum honest set" could mean the smallest set that passes a gate or the smallest set that actually routes. Selected interpretation: the set that routes, because the reference explicitly separates green-gate from reachability.
- Contradictory evidence: `command-metadata.json` is called optional in the hub-structure list but the existing hub owns slash commands and carries it; resolved by treating it as required for a command-owning hub, optional only for a hub without commands.
- Missing dependencies: none; all routing references exist in this checkout.
- Partial success: the fit recommendation is reasoned from the three loops' contracts, not from a user study; it is an inference and labeled as such where it goes beyond the cited contracts.

## Sources Consulted

- `.skilled/skills/system-deep-loop/mode-registry.json:5,21-22`
- `.skilled/skills/system-deep-loop/SKILL.md:61,142-147`
- `.skilled/skills/system-deep-loop/hub-router.json:1-60`
- `.skilled/skills/system-deep-loop/command-metadata.json:1-56`
- `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:255-290`
- `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md:58-64`
- `.skilled/commands/deep/research.md:1-45`
- `.skilled/commands/deep/review.md:1-45`
- `.skilled/commands/deep/assets/deep-research.yaml:1-10`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md:54`
- `specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58,100-125`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:163`

## Assessment

- New information ratio: 0.8
- Questions addressed: WIRING COST, FIT
- Questions answered: both; Q9 has the eleven-surface set and the metadata shortcut, Q10 names the command and keeps the siblings separate.

## Reflection

- What worked and why: the reference's own admission that the gate covers only four of eleven surfaces made the wiring cost concrete; counting mirror trees in the checkout turned "mirrors" into a list.
- What did not work and why: no single mirror generator exists, so the build must name each script; assuming one would have understated the cost.
- What I would do differently: read the parent-hub surface table before estimating any mode's cost; it is the authoritative list and it is deliberately conservative.

## Recommended Next Focus

All ten questions are answered. The synthesis should rank the recommendations under the five-part evidence bar and write the loop-spec contract with the bots open-work loop as its worked example.
