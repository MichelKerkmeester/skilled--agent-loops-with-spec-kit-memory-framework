---
title: "Dynamic Loop Mode: Research Synthesis (b-vibe lineage)"
description: "Answers the ten dynamic-loop research questions with path:line evidence, ranks recommendations under the five-part evidence bar, and states a loop-spec contract with the bots open-work loop expressed in it."
importance_tier: important
contextType: research
status: draft
---

# 1. Executive Summary

A dynamic loop should not be a new framework. Four primitives already exist and cover most of what the
operator asked for: the goal directive (a linted cap-and-exit contract that nests in any packet, phase
child or goal), the packet's blocking completion gates, the deep-loop runtime's externalized state and
convergence, and the fan-out executor plumbing. What is missing is narrow and nameable: the goal lint
cannot see a loop shape that does not say "until clean" (`lint-goal-criteria.cjs:61-62`), node closure
trusts a worker's sentence rather than the evidence the packet already gates
(`completion-evidence/README.md:78`), loop state is scoped to a checkout rather than a packet
(`goal-core.cjs:231`), and concurrency is guarded by a warning rather than a refusal
(`git-worktree-guard/README.md:21`).

The recommended shape is one run = an ordered list of work items, each with an executor, an evidence bar
and an optional `after:` list. No `after:` entries means a plain list. A closing `repeat over:` line means an
area rotation. Declared `after:` entries mean a dependency graph. That single model expresses the three
hand-rolled loops in the corpus (`004/cycles.md:12`, `005/fanout-config.json:1`, `005-011/plan.md:59`)
without a graph store, an edge schema or a reducer.

The command is `/deep:loop` with `:auto` and `:confirm`, registered with `metadata` routing and a null
`runtimeLoopType`. `/deep:research` and `/deep:review` stay separate. Nine of the eleven integration
surfaces are the honest minimum, and that choice keeps the advisor projection maps and their drift guard
out of the change, which was the largest single cost in the mode removal that took 550 files
(`003-deprecate-improvement-modes/spec.md:58`).

This lineage ran 5 iterations, recorded 50 findings, answered 9 of 10 questions, and stopped at its
iteration cap with `maxIterationsReached`.

# 2. Scope and Method

Scope: the ten questions in the packet spec (`spec.md:89-99`), answered with repository evidence at the
five-part bar stated in the packet goal (`goal.md:50`): a concrete failure, `path:line` evidence, why the
current guard misses it, the smallest change, and a check against the decision records. Anything short of
that is labelled an observation.

Method: five research iterations, each reading primary sources only (scripts, hooks, specs, decision
records, the copied hand-rolled loops), with every finding cited and every iteration's stop decision
computed by `convergence.cjs` rather than by judgement.

Limits: this is a detached fan-out lineage with write authority inside its own artifact directory only, so
it changes no code and no packet document. The bots build-wave worker logs are not in the copied corpus,
so the re-queue guard defect is carried as an operator observation, not as a citation (see Section 12).

# 3. Evidence Base

Primary sources: `.skilled/skills/system-deep-loop/` (mode registry, hub router, runtime scripts), the two
`/deep:*` commands and their workflow YAML, `.skilled/hooks/` (goal, session-handover, git-worktree-guard,
completion-evidence), `.skilled/skills/sk-doc/sk-create-goal/` (authoring standard and linter),
`.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/` (the integration checklist),
`.skilled/skills/system-spec-kit/SKILL.md`, `loop-architecture/002-graph-engineering`,
`003-deprecate-improvement-modes`, `007-bounded-re-review-loops`, and the read-only hand-rolled corpus in
`scratch/bots-loops/`.

Measured sizes quoted in this document come from `wc -l` on the named files and are marked as inference
where they are counts rather than quotations.

# 4. Q1: Primitives That Already Exist

| Primitive | What it gives | What it lacks |
|---|---|---|
| `goal.md` durable directive | A frozen decisions table, command-checkable criteria, a volatile log, and a lint rule requiring a round cap plus a no-progress exit for any repeat-until-clean loop (`authoring-standards.md:70`) | The lint only fires on specific wording (`lint-goal-criteria.cjs:61-62`), and its cap units are round-shaped (`lint-goal-criteria.cjs:67`) |
| Goal hooks | Packet-bound session state, read fresh from `goal.md` each turn, scoped by workspace, runtime and session with a per-scope lock (`goal/README.md:33`, `goal-core.cjs:242`, `goal-core.cjs:751`) | State is scoped to the checkout, not the packet (`goal-core.cjs:231`) |
| Phase children | A coordination parent with working children, the standard nest for work under a packet (`system-spec-kit/SKILL.md:20`, `:106`) | No loop state of their own; a phase child closes on handoff criteria only |
| `cycles.md` logs | A prose rotation plus one evidence-carrying row per cycle (`004/cycles.md:12`, `:20`) | No schema, no reducer, nothing reads it |
| Runtime JSONL state and convergence | An append-only ledger projected into a state log, a stop decision computed from config plus state plus registry plus graph (`deep-research/SKILL.md:81`), a 2637-line evaluator | A missing graph decision blocks every non-terminal stop, so an empty graph can only end at the cap |
| CLI fan-out | Per-lineage budgets, per-lineage state, a concurrency cap, a refusal of `--extend` on a fan-out run (`deep-research.yaml:365`) | Refuses extension entirely, which is why the corpus needed two child packets |
| `validate.sh` | A rule-less front end to the validation orchestrator, with `AC_CLOSURE` and `AC_COVERAGE` gates (`system-spec-kit/SKILL.md:123`, `validate.sh:5-10`) | Validates documents, not loop progress |
| `generate-context.js` continuity | The canonical save path that writes `_memory.continuity` (`system-spec-kit/SKILL.md:144`) | Requires an explicit payload; nothing loops it for you |

# 5. Q2: The Smallest Loop Spec

The smallest honest spec is the `goal.md` durable directive plus one row per run, not a new file format.
Every field the operator listed already has a home:

| Field | Existing home | Note |
|---|---|---|
| Nodes or stages | A row per work item | The `cycles.md` table shape (`004/cycles.md:20`) |
| Edges or order | An `after:` cell per row | Empty means source order |
| Executor per node | The same cell | Kind, model, effort, as `005/fanout-config.json:1` does |
| Evidence bar | The packet's checklist gate | A completed P0 or P1 item must cite evidence (`system-spec-kit/SKILL.md:117`) |
| Per-round verify | A command column per row | The cycles table already carries gate numbers (`004/cycles.md:20`) |
| Round cap | A `Loop:` decision row | The lint's own requirement (`authoring-standards.md:70`) |
| No-progress exit | The same row | Same source |
| Convergence | The closing criteria | The two closure gates (`system-spec-kit/SKILL.md:123`) |

Only two things are genuinely new: the `Loop:` decision row that names the shape, and the rule that a node
closes only on evidence. Both are small edits to surfaces that already exist. A separate YAML file would
duplicate the directive's own fields and re-open the wiring problem that made the retired modes expensive.

# 6. Q3: Graph, Rotation or Plain List

One shape covers all three if the edge is optional. The evidence:

- A rotation is five named areas in a fixed order with one evidence row per cycle and no edges at all
  (`004/cycles.md:12`).
- A hybrid already worked: a stage-1 closer over a plain list of open items, then a per-area review cycle
  that appends a record and checks convergence (`005-011/plan.md:59`, `:67`).
- A graph costs a 2637-line evaluator, a 731-line upsert, a 1401-line frontier admission and a mandatory
  graph decision before any non-terminal stop (`convergence.cjs`, `upsert.cjs`, `frontier-admit.cjs`,
  `deep-research/SKILL.md:81`).
- The graph contract itself is still In Progress at the parent level
  (`002-graph-engineering/spec.md:46`), so a dynamic mode must not depend on it.

A graph is right when several items must be ordered by real dependency and the stop condition is coverage.
A rotation is right when the areas are known up front and independence is the point. A plain list is right
when the items finish once. Modelling all three as ordered items with optional `after:` entries keeps the
graph opt-in and makes the other two free.

# 7. Q4: Why the Retired Modes Cost What They Cost

The two retired modes ran on their own `deep-improvement` packet and loop host rather than the shared
runtime loop, and their wiring reached the hub registry and router, the advisor projection maps and their
drift guard, the `/deep:*` commands, the mode agent plus a copy in every CLI runtime, other skills and many
READMEs. More than 550 files outside `specs/` mentioned one of them (`003-.../spec.md:58`). Nobody held a
complete map, so the retirement opened with two parallel forced-depth research runs whose only job was
inventory (`003-.../001-removal-research/spec.md:40`), and the removal itself became a multi-phase program
through runtime libraries, advisor wiring, docs, drift guards and a residual reference sweep
(`003-.../spec.md:100`).

The four cost drivers to avoid are: a second loop host, a per-runtime mirror copy of the mode surface,
advisor projection maps that need a drift guard, and registry plus router entries every gate re-reads.

# 8. Q5: Bounding a Shape That Is Invented Per Run

Four of the five bounded-review fixes transfer unchanged because they bind to a round or a process: the
goal-lint block (`007/002-blocking-goal-loop-lint/spec.md:5`), the scoped rereview with a cap of three
(`007/004-bounded-re-review-mode/spec.md:5`), the scope rule that sweeps describing docs in and records why
(`007/005-review-scope-rules/spec.md:5`), and the reap for a finished lineage that did not exit
(`007/006-finished-lineage-reap/spec.md:5`). Stable finding identity (`007/003-stable-finding-identity/spec.md:5`)
transfers only when the shape emits finding rows, so it must be conditional.

The bound must therefore be a field of the run, not a constant of the mode: each run declares its round
cap, its scope predicate and its no-progress exit in the same durable place, and the goal lint is widened to
require all three for any declared loop shape. The three-generation cap is a policy measured against one
scope definition (`007/004-.../spec.md:5`), so a different shape re-derives both.

# 9. Q6: Verification Ownership

The pieces exist at the wrong trust level. The completion-evidence hook detects a completion claim in the
last 160 characters of a reply and runs `check-completion.sh` against `tasks.md`, advising on an incomplete
P0 or P1 item, a missing priority, missing evidence or unmet acceptance criteria
(`completion-evidence/README.md:47`, `:49`). It never blocks a turn (`completion-evidence/README.md:78`),
so a "done" over an unchanged file produces at most an advisory.

The packet layer already has the blocking gates that path lacks: an incomplete P0 or P1, an untagged item
or a completed item with no cited evidence blocks, and `AC_CLOSURE` blocks while any criterion is `Unmet`
(`system-spec-kit/SKILL.md:117`, `:123`). Orchestrator-side verification becomes the default when a node
closes only through those gates. The hand-rolled synthesis already demanded exactly that discipline per
accepted item: evidence, why the guard misses it, the smallest change, and provenance naming which
orchestrator verified it (`005/combined-synthesis.md:110`, `:114`).

The worker-side form of the defect is recorded as a gap in the bounded packet: the single-executor path let
a child stop at Gate 3 and write nothing (`007/spec.md:87`).

# 10. Q7, Q8 and Q9: Nesting, Concurrency and Wiring

**Nesting.** Two contracts already carry a loop across compaction and hand-over. The hand-over hook nudges
a session near its context threshold to write a handoff note and prepare a relaunch record, and a current
record lets the loop start a fresh session with a claim seed (`session-handover/README.md:19`). Continuity
is a document block: `_memory.continuity` with packet pointer, recent action, next safe action, blockers
and key files, written through `generate-context.js` on `/speckit:save`
(`007/decision-record.md:9`, `system-spec-kit/SKILL.md:144`). The three nesting surfaces differ only in
what closes them: a packet on its two gates, a phase child on its handoff criteria, a goal on its criteria
(`system-spec-kit/SKILL.md:106`, `003-.../001-removal-research/spec.md:31`).

The nesting bug is a wrong scope, not a missing mechanism. Goal state is keyed by workspace, runtime and
session (`goal-core.cjs:231`), so a hook that resolves the workspace from the session's start checkout
records there. Loop state must bind to the packet path.

**Concurrency.** The recorded incident is precise: the first fix wave ran while two reviewer lineages were
still reviewing, so those two read some files mid-change; containment reported the edits and reverted
nothing, and both lineages completed (`004/cycles.md:47`). The guard that should have prevented it only
warns when a top-level session starts in the shared checkout (`git-worktree-guard/README.md:21`). The loop
already holds a per-packet advisory lock with a TTL and a heartbeat before and after each dispatch
(`deep-research.yaml:222`, `:531`, `:245`), but that lock protects packet state files, not the source tree.
A write-set conflict graph already exists as a library that canonicalizes resources and derives a
deterministic schedule (`write-set-conflict-graph/graph.ts:23`).

The smallest rule that works is one writer per worktree, with parallel nodes admitted only across
worktrees, and a refused dispatch when two active nodes name the same worktree with intersecting paths.
Per-node file locks are the wrong default because the failure was readers seeing a checkout mid-change, not
two writers to one file.

**Wiring.** The integration checklist names eleven surfaces and states which have gates: `parent-skill-check`
covers packet registration, stage-one signals, the tie-break and the leaf manifest; mirrors have their own
checkers; the hub `SKILL.md` table is checked only for being named; and rows 4, 5, 6, 8 and 10 have no gate
at all (`parent-skills-nested-packets.md:257`, `:269`). The two most-missed surfaces are that mode table and
the runtime command mirrors (`skill-hub-routing.md:69`, `:73`). The routing class sets the floor: a `metadata`
mode skips the advisor projection row that a `lexical` mode needs
(`parent-skills-nested-packets.md:266`). The registry today holds exactly two modes, both `lexical`, both
with a command (`mode-registry.json:22`), and command metadata is one fleet-wide array with a row per
command carrying the argument hint, mutation class, Gate 3 location and ask-first set
(`command-metadata.json:1`).

# 11. Recommendations

Ranked by value over effort. Each carries the five parts of the evidence bar.

**R1. Widen the goal loop lint to a declared shape marker.** Value high, effort S.
Failure: a rotation or graph loop passes the lint with no cap and no exit. Evidence:
`lint-goal-criteria.cjs:61-62` requires a repeat word and a clean target on one line, and `:67` accepts only
round-shaped units. Why the guard misses it: the trigger is wording, not a declared shape. Smallest change:
accept a `Loop:` row in Decisions naming the shape, the round cap and the no-progress exit, and add graph
units to the cap vocabulary. Decision-record check: `007/002-blocking-goal-loop-lint` made the linter
blocking for the review wording; this extends coverage rather than changing the policy.

**R2. Make node closure run the blocking gates.** Value high, effort M.
Failure: a worker reports complete and the loop records a closed node over an unchanged file; the same class
produced the Gate 3 child that wrote nothing (`007/spec.md:87`). Evidence: the completion-evidence hook is
advisory by design and never blocks (`completion-evidence/README.md:78`), while the checklist and closure
gates already block on missing evidence (`system-spec-kit/SKILL.md:117`, `:123`). Why the guard misses it:
it reads the model's reply, not the artifact. Smallest change: a node closes only when those gates pass on
disk, and a failure is a refused close rather than an advisory. Decision-record check: the packet's own D2
five-part bar (`goal.md:50`) is the same discipline applied to findings.

**R3. Bind loop state to the packet path, not the checkout.** Value high, effort S.
Failure: operator answers land in an unrelated packet when the session started in another checkout.
Evidence: the goal scope key hashes workspace, runtime and session (`goal-core.cjs:231`) and the default
state directory is repository-local (`goal/README.md:37`). Why the guard misses it: packet identity is not
in the scope key. Smallest change: pass the packet as the scope root, and refuse a record whose packet
pointer differs from the dispatching packet. Decision check: `001-research` D1 scopes the run to this packet.

**R4. Admit a parallel node only across worktrees.** Value high, effort M.
Failure: two reviewer lineages read files mid-change during a fix wave (`004/cycles.md:47`). Evidence: the
guard only warns (`git-worktree-guard/README.md:21`), the packet lock covers state files only
(`deep-research.yaml:222`), and a write-set graph already exists (`write-set-conflict-graph/graph.ts:23`).
Why the guard misses it: no admission step consults the graph. Smallest change: at dispatch, refuse a node
whose write set intersects another active node's in the same worktree. Decision check: none conflicts; this
adds a refusal where the corpus recorded only a report.

**R5. Register with `metadata` routing and a null `runtimeLoopType`.** Value high, effort S.
Failure: the retired modes needed 550 files of removal (`003/spec.md:58`). Evidence: the registry already
reserves the null-backend extension point (`mode-registry.json:21`), and `metadata` skips the advisor
projection row (`parent-skills-nested-packets.md:266`). Why the guard misses it: no gate covers rows 4, 5, 6,
8 and 10 (`parent-skills-nested-packets.md:269`). Smallest change: register on nine surfaces and sync the
mirrors. Decision check: consistent with the retirement's own conclusion.

**R6. Keep `/deep:research` and `/deep:review` separate.** Value medium, effort S.
Failure: folding them in repeats the preset-refactor cost with no user-visible gain. Evidence: each owns a
2322-line workflow, its own reducer, dashboard and stop policy (`research.md:2`, `review.md:2`). Why the
guard misses it: nothing forbids the refactor, so the argument is cost. Smallest change: none; record the
decision. Decision check: `FIT` in Section 12.

**R7. Brief workers by symbol, not by line number.** Value medium, effort S.
Failure: 134 architecture anchors moved by a script and stale anchors were found and fixed a cycle later
(`004/cycles.md:21`). Evidence: that row. Why the guard misses it: `validate.sh` resolves a `SOURCE` tag to
an existing path and line, which proves the line exists and not that it says what is claimed
(`prompt-pack-iteration.md.tmpl` cites the same limit). Smallest change: a brief names the symbol and the
file, and the verifier resolves the symbol. Decision check: none conflicts.

**R8. Record a verify-check repair as its own ledger row.** Value medium, effort S.
Failure: a per-hub gate run without its hub argument is green and about a hub you never touched
(`skill-hub-routing.md:84`). Evidence: that paragraph, which names it the green-run-lies case. Why the
guard misses it: the command has a default subject. Smallest change: a repair row recording the old command,
why it misfired and the new command, so a repaired check is never a silent one. Decision check: none
conflicts.

**OBSERVATION-1.** The worker whose guard fix would have re-queued a run on every later answer rests on the
operator's brief; no repository record was found in the copied corpus. It is not counted as a recommendation
input beyond R2, which stands on its own evidence.

# Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| Reuse the deep-research workflow YAML as the dynamic substrate | Its prompt pack, ledger and reducer assume a fixed loop type and a fixed shape, which is the machinery to avoid | `.skilled/commands/deep/assets/deep-research.yaml` (2322 lines), `deep-research/SKILL.md` (329 lines) | 1 |
| Introduce a new loop-spec file format before checking the goal lint | The lint already covers cap and exit for the shapes it can see, so a new format duplicates it | `lint-goal-criteria.cjs:61-67`, `authoring-standards.md:70` | 1 |
| Use the graph as the universal shape | It charges a node store, an upsert path and a mandatory graph decision before any stop | `convergence.cjs`, `frontier-admit.cjs`, `deep-research/SKILL.md:81` | 2, 3 |
| Reproduce the retired modes' separate host | That host pattern is what cost 550 files of removal | `003-.../spec.md:58`, `:100` | 2 |
| Reuse the three-generation cap as a universal constant | It is a policy measured against one scope definition | `007/004-bounded-re-review-mode/spec.md:5` | 3 |
| Use the completion-evidence hook as the loop gate | It never blocks a turn | `completion-evidence/README.md:78` | 3 |
| Per-node file locks as the default concurrency rule | The failure was readers seeing a checkout mid-change, not two writers to one file | `004/cycles.md:47` | 4 |
| Rely on the advisory worktree guard | It warns, and the incident still happened | `git-worktree-guard/README.md:21` | 4 |
| Register the mode as `lexical` | Adds advisor projection maps plus a drift guard, two of the four cost drivers | `parent-skills-nested-packets.md:266`, `:269` | 5 |
| Fold research and review into presets of the new mode | Each owns a 2322-line workflow plus reducer, dashboard and stop policy | `research.md:2`, `review.md:2` | 5 |

# Divergence Map

No divergent pivots were taken in this lineage and no direction was marked saturated. The five iterations
moved forward through the ten questions in a fixed order chosen at init, so there is no saturation record to
report and no frontier node was opened. `registry.divergence` is empty for this run.

# 12. Open Questions

1. **Contract detail: per-node executor and per-round verify.** Section 5 places both in the item row, but
   the exact cell grammar (how an executor triple and a verify command share a Markdown cell without
   becoming a table-of-tables) is undecided. That is a formatting decision for the build phase, not a
   research gap.
2. **Q10 fit, the alternative left open.** `/deep:loop` with `:auto` and `:confirm` is the recommendation,
   but `/deep:loop:auto` reading as a third suffix level in a family that already uses `:auto` and
   `:confirm` is a naming risk worth one operator decision.
3. **Whether research and review should later become presets.** The recommendation is no, on cost grounds.
   The evidence that would reverse it is a measured saving from shared state rather than shared code, which
   no run has measured.
4. **The re-queue guard defect** (Observation-1) is unverified in this repository. One read of the bots
   build-wave log in its own worktree would settle it.

# 13. Later-Phase Proposal

1. **Phase A: contract and lint** (small). Add the `Loop:` decision row to the goal authoring standard,
   widen the linter, extend `authoring-standards.md` §4. Closes R1 and R5's registration decision.
2. **Phase B: node closure** (medium). Wire node closure to the blocking gates and record refused closes.
   Closes R2.
3. **Phase C: state and concurrency** (medium). Bind state to the packet path and admit parallel nodes only
   across worktrees, using the existing write-set graph. Closes R3 and R4.
4. **Phase D: command and wiring** (small). Ship `/deep:loop`, the mode registry entry with `metadata`
   routing, the router signals, the `SKILL.md` table row, doctor metadata, the leaf manifest and the mirror
   syncs. Closes R5 and R6.
5. **Phase E: proof** (medium). Express the bots open-work loop (`005-011/plan.md:59`) and the overnight
   rotation (`004/cycles.md:12`) as the two acceptance runs, with a recorded stop reason for each.

# 14. Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 9 / 10
- Remaining questions: 1 (the contract-format detail, Section 12 item 1)
- Iteration ratios: 0.90, 0.92, 0.88, 0.86, 0.90
- Convergence threshold: 0.05
- Frontier: not used (default depth, no open nodes)
- Divergence summary: no pivots recorded

# 15. References

- `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:46-100`
- `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:55-90,275-330,639-721`
- `.skilled/hooks/goal/README.md:20-42`, `.skilled/hooks/goal/lib/goal-core.cjs:200-250,689-760`
- `.skilled/hooks/session-handover/README.md:17-45`
- `.skilled/hooks/git-worktree-guard/README.md:15-30`
- `.skilled/hooks/completion-evidence/README.md:40-80`
- `.skilled/skills/system-deep-loop/mode-registry.json:20-40`, `command-metadata.json`
- `.skilled/skills/system-deep-loop/deep-research/SKILL.md:81`
- `.skilled/skills/system-deep-loop/runtime/scripts/{convergence,upsert,frontier-admit,workflow-steps}.cjs`
- `.skilled/skills/system-deep-loop/runtime/lib/write-set-conflict-graph/graph.ts:1-40`
- `.skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md:31`
- `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/{skill-hub-routing,parent-skills-nested-packets}.md`
- `.skilled/skills/system-spec-kit/SKILL.md:14-150`, `runtime/cli/spec/validate.sh:1-15`
- `.skilled/commands/deep/{research,review}.md`, `.skilled/commands/deep/assets/deep-research.yaml`
- `specs/system-deep-loop/loop-architecture/{002-graph-engineering,003-deprecate-improvement-modes,007-bounded-re-review-loops}/`
- `specs/.../001-research/scratch/bots-loops/{004/cycles.md,005/fanout-config.json,005/combined-synthesis.md,005-011/plan.md}`

# 16. Method Notes

Negative knowledge was kept as a first-class output rather than an appendix, per the loop protocol's
requirement (`loop-protocol.md:597`). No `resource-map.md` existed at init and `config.resource_map.emit` was
initialized false for this lineage, so no resource map is produced and none is cited.

The `_memory.continuity` save was skipped deliberately: this lineage's dispatch forbids running
`generate-context.js`, so continuity for the merge is carried by this document and the iteration files.

# 17. Hand-off Note

The merge should read this file for the answers and the ranking, and the iteration files for the evidence
trail. This lineage wrote nothing outside its own artifact directory, so no packet document, plan, task list
or implementation summary was modified; the recommendations, the contract and the phase proposal above are
the inputs for the lead's `implementation-summary.md`.
