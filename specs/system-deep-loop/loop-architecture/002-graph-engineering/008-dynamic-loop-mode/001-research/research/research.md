---
title: "Research Synthesis: Dynamic Loop Mode"
description: "Consolidated answer to the ten dynamic-loop research questions from two DeepSeek Flash max lineages (opencode-go and Vibe), with orchestrator-checked evidence, a ranked recommendation list, a loop-spec contract and a later-phase proposal."
importance_tier: important
contextType: research
---

# Research Synthesis: Dynamic Loop Mode

Packet: `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research`
Run: fan-out `1796923822082-1a8tdu`, two lineages, 5 iterations each, both stopped at `maxIterationsReached`.
Lineage syntheses: `lineages/a-opencode-go/research.md` (43 findings, 10 of 10 questions) and `lineages/b-vibe/research.md` (50 findings, 9 of 10 questions). The merged registry holds 93 key findings.

---

## 1. Executive Summary

Build one new mode, `/deep:loop` with `:auto` and `:confirm`. It registers as a `metadata` route with a custom backend and a null `runtimeLoopType`, and it composes existing primitives rather than adding a loop framework. Both lineages reached this independently.

A run's shape is data, not a mode. One model covers all three observed loops: an ordered list of work items, each with an executor, an evidence bar and a verify step, plus optional `after:` edges and an optional bounded `repeat` over an area list. No edges is a plain list. A repeat over areas is a rotation. Edges are a dependency graph, run in topological waves.

Four gaps are real and narrow, and each one is confirmed below:

1. The goal lint only catches a loop phrased as "until clean".
2. Closing a node trusts a worker's claim instead of the gates on disk.
3. Loop state is keyed to the checkout, not the packet.
4. Concurrency is a warning, not a refusal.

`/deep:research` and `/deep:review` stay separate.

The lineages disagreed on one point: where the contract lives. Section 5 settles it with a split recommendation and leaves one operator question.

---

## 2. Method

Two lineages ran the same topic in parallel. Lineage `a-opencode-go` used `opencode-go/deepseek-v4.1-flash#max` and lineage `b-vibe` used the Vibe `deepseek-flash` alias. All 10 iteration records carry `target_agent: deep-research`, `agent_definition_loaded: true` and the resolved route.

The orchestrator then reopened the load-bearing citations. Three were wrong and are corrected here:

- The fan-out wave refusal is at `fanout-run.cjs:885`, not `:331`.
- The worktree-guard warning is at `git-worktree-guard/README.md:23`, not `:21`.
- The write-set conflict graph exists as a library, but nothing in `runtime/scripts` calls it.

Every other citation below was opened and says what the claim says.

---

## 3. Q1: Primitives

| Primitive | What it gives | What it lacks | Evidence |
|---|---|---|---|
| `goal.md` + `lint-goal-criteria.cjs` | Objective, frozen Decisions, checkable criteria, volatile log. A blocking `loop_cap` rule | The rule fires only on repeat-until-clean wording, and its cap units are rounds, generations, re-runs, passes or cycles | `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:61` `:62` `:67` |
| `goal.cjs packet` | Durable slice with a 4,000-character budget, hash and chat slice | No loop shape or round history | `.skilled/hooks/goal/bin/goal.cjs` |
| Goal hook state | Per-scope state, read fresh each turn | Scope key is workspace + runtime + session, not the packet | `.skilled/hooks/goal/lib/goal-core.cjs:231` |
| Phase children | An owned folder and scope for nested work | No loop state | `system-spec-kit/references/structure/phase-definitions.md` §3 |
| `cycles.md` logs | One evidence row per cycle | Human-only, nothing reads it | `scratch/bots-loops/004/cycles.md:20` |
| Deep-loop runtime state + convergence | Ledger-backed JSONL, reducer, legal stop | Closed `runtimeLoopType` vocabulary of research and review | `.skilled/skills/system-deep-loop/mode-registry.json:21` |
| CLI fan-out | Isolated lineages, concurrency cap, merge | Refuses `--extend` and refuses wave assignment "requires conflict-safety substrate" | `.skilled/commands/deep/assets/deep-research.yaml:365`, `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:885` |
| `validate.sh` | Structural and closure gates | Validates documents, not round progress | `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh` |
| `generate-context.js` | Canonical continuity write | Continuity only, no round state | `system-spec-kit/references/memory/save-workflow.md` |
| Session handover | Goal, Done, Remaining, Active command, Running workers | No round table | `.skilled/hooks/session-handover/handoff-protocol.md` |

The only missing primitive is a small loop contract plus a runner that reads it and enforces bounds and verification.

---

## 4. Q3: Graph, Rotation or List

- **List.** Independent items, each with its own check, as in the open-item closure: `scratch/bots-loops/005-011/tasks.md`.
- **Rotation.** The same bar sweeps known areas in a fixed order, one row per cycle: `scratch/bots-loops/004/cycles.md:20`. The 005-011 plan adds the stop rule of one clean rotation or two consecutive cycles with no P0 or P1.
- **Graph.** Changes that share files must land in order. In the bots 005 build, 010 waits on 006 and 009 because they edit the same screen files: `scratch/bots-loops/005/decision-record.md`.

One shape covers all three: ordered items, optional `after:` edges and an optional bounded `repeat`. A rotation is a bounded repeat, not a back-edge, so no cyclic graph engine is needed. The graph research itself scopes graphs to "complex/high-concurrency, not simple/linear work" (`specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md:146`). That keeps `list` first-class, and the mode must not depend on 002's unfinished graph substrate.

---

## 5. Q2: The Contract

### Where the lineages split

- **a-opencode-go** wants a packet file, `loop.md` (a YAML header) beside `goal.md`, plus an append-only `loop-state.jsonl`. Its reasons are the 4,000-character durable budget, Decisions being frozen amendment targets, and command arguments not surviving compaction.
- **b-vibe** wants no new file. It puts a `Loop:` Decision row in `goal.md` and one row per work item, reusing the `cycles.md` table shape. Its reason is that a separate format duplicates fields the goal already lints and reopens wiring cost.

### Recommendation (orchestrator judgment, open to the operator)

Split by volatility:

1. **Frozen bounds go in `goal.md`.** One `Loop:` Decision row names the shape, the round cap, the no-progress exit and the scope exclusions. The goal lint already blocks a missing cap or exit, and the slice travels with every handover. This is b-vibe's R1, and it costs about 300 characters of the budget.
2. **Work items go in `loop.md`.** It is a markdown table, not YAML, with columns `id`, `after`, `executor`, `mutates`, `evidence bar` and `verify`. Items can be added between rounds without amending the goal, which answers a-opencode-go's frozen-Decisions objection.
3. **Round state goes in `loop-state.jsonl`.** It is append-only and records `packet_path` and the worktree on every row. This is the machine half that `cycles.md` lacks.

What would change this: if every loop fits in ten rows, the item table can live in `goal.md`'s log instead and `loop.md` disappears. The first dogfood run should measure this.

### The fields

| Field | Home | Required |
|---|---|---|
| shape (list, rotation, graph) | `goal.md` `Loop:` row | yes |
| round cap (rounds, never iterations) | `goal.md` `Loop:` row | yes, refused without it |
| no-progress exit | `goal.md` `Loop:` row | yes, refused without it |
| scope include and exclude (loop records always excluded) | `goal.md` `Loop:` row | default: exclude `loop.md` and `loop-state.jsonl` |
| items, `after`, executor, `mutates`, evidence bar, verify | `loop.md` table | yes per item |
| round results | `loop-state.jsonl` | written by the runner |

---

## 6. Q4: Why the Retired Modes Were Costly

`agent-improvement` and `model-benchmark` ran on their own `deep-improvement` packet and loop host. Their wiring reached the registry, the router, the advisor projection maps and drift guard, the commands, an agent copy in every runtime and many READMEs, which came to more than 550 files outside `specs/` (`specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58`). Removal needed an inventory research run before thirteen phases of deletion.

There were four cost drivers: a second loop host, per-runtime agent copies, advisor projection maps with their drift guard, and registry and router entries every gate rereads.

The way to avoid that fate is to register one identity and treat shapes as data. A new loop shape adds a `loop.md`, never a command, agent, alias or mirror. The mode must be `metadata`, since both existing modes are `lexical` with legacy aliases, and must not mint a new `runtimeLoopType`.

---

## 7. Q5: Bounding an Invented Shape

| 007 fix | Measured failure | Default in the dynamic mode |
|---|---|---|
| Round cap | 25 generations ran while `maxIterations` was 6 (`007-bounded-re-review-loops/004-bounded-re-review-mode/spec.md:60`) | Cap in rounds is required, default 3, raised only explicitly |
| Scope rules | 46 of 102 active P0 and P1 rows were about the packet's own docs (`005-review-scope-rules/spec.md:72`) | Loop records are excluded by default |
| Stable finding identity | 11 active P1 rows in round 14 were four findings (`003-stable-finding-identity/spec.md:57`) | Applies only when a stage emits findings, keyed by content |
| Lineage reap | A finished lineage did not exit and was killed by hand 30 minutes later (`006-finished-lineage-reap/spec.md:58`) | Settle-and-reap after the report lands |
| Archive retention | Generations held 8.8G (`009-review-archive-retention/spec.md:68`) | Keep reports and state, expire baselines |
| Dispatch preamble | A single-executor child stopped at Gate 3 and wrote nothing | Every worker gets the pre-resolved preamble, and an empty artifact at exit 0 fails |

The bound is a field of the run, not a constant of the mode. The 3-round default came from one scope definition, so a run may re-derive it but must state it.

---

## 8. Q6: Verification Ownership

The pieces exist at the wrong trust level:

- The completion-evidence hook "never blocks a turn" (`.skilled/hooks/completion-evidence/README.md:78`).
- The workflow's post-dispatch check proves only that the iteration artifacts exist (`deep-research.yaml:1700`).
- The bots loop's own rule, "The main session verifies every worker result by checking its export or exit status, reviewing the diff, rerunning tests, checking comment hygiene and running strict validation" (`scratch/bots-loops/005-011/spec.md:140`), worked only because the orchestrator followed it by hand. The 005 synthesis records the orchestrator reopening every recommendation and correcting R25 (`scratch/bots-loops/005/combined-synthesis.md:51`).

**Rule.** A node closes only on an orchestrator `verify` row in `loop-state.jsonl`. The row carries the command run, its exit status, the diff read and the artifact opened. A worker's "complete" is input to that row, never the closure. The verify step depends on the item: research items reopen the cited lines, code items run the gates and read the diff, and list items run the item's own check.

**Repairing a check.** A verify command can misfire. The green-run-lies case is a gate whose default subject is a different hub (`skill-hub-routing.md` §verify). A repair is its own row, holding the old command, why it misfired and the new command. A check is never silently swapped.

---

## 9. Q7: Nesting, Compaction and Close

- **State lives in the packet.** A loop's files sit beside the owning packet, phase child or goal folder, following the same local-artifact rule deep-loop packets use.
- **Bind to packet and checkout, not cwd.** Goal state hashes `[workspace, runtime, sessionId]` (`goal-core.cjs:231`). Decision capture queues answers where the session started, while a save may run in a linked worktree (`.skilled/hooks/decision-capture/lib/README.md:88`). That is the misfiled-answer mechanism. Every `loop-state.jsonl` row records `packet_path` and the worktree, and the runner refuses a row whose packet differs from the dispatching one.
- **Compaction and handover.** The `goal.md` slice carries the bounds. `loop-state.jsonl` carries the round position. The handover note's Active command names `/deep:loop` with the packet path. `generate-context.js` writes continuity at close.
- **Clean close.** Write a final `converged` or `capped` row with its evidence, save continuity, complete the handover note and release the lock. No round is left half open.

---

## 10. Q8: Concurrency

The runtime has no conflict-safe parallel-write substrate: fan-out rejects wave assignment (`fanout-run.cjs:885`). The write-set conflict graph library exists (`runtime/lib/write-set-conflict-graph/graph.ts`) but nothing calls it.

The recorded failures are readers seeing a checkout mid-change. Fix workers ran beside live review lineages (`004/cycles.md:47`), and two workers plus the orchestrator mutated `bots.cjs` in the same minutes (`004/cycles.md:57`). The worktree guard only warns (`git-worktree-guard/README.md:23`), and a child with `AI_SESSION_CHILD=1` exits before it (`:31`).

**Smallest rule.** Every item declares `mutates`. Read-only items may share a worktree. A mutating item runs either alone in the orchestrator's worktree or in its own worktree, never beside a reader or another writer. Per-file locks are the wrong default, because `git status` scope checks cover the whole worktree. Wiring the write-set graph to allow parallel writers in one worktree is a later option, not phase-one work.

---

## 11. Q9 and Q10: Wiring and Fit

**Wiring.** The add-a-mode table has eleven rows (`parent-skills-nested-packets.md` §7). A `metadata` mode skips row 10, the projection maps and scorer. That leaves ten surfaces: registry, router signals, tie-break, `ROUTER.md` intent and resource map, hub `graph-metadata.json`, hub `SKILL.md` table, `description.json`, regenerated leaf manifest, the command with its assets and `command-metadata.json` row, and the runtime command mirrors through their sync scripts. Row 5 applies only to `sk-doc`, which makes nine honest surfaces for this hub.

`parent-skill-check` covers rows 1 to 3 and 9. Rows 4, 6 and 8 have no gate, so both routing stages must be replayed with a real request ("A green gate is not integration").

**Fit.**

| | `/deep:research` | `/deep:review` | `/deep:loop` |
|---|---|---|---|
| Shape | Fixed iterations | Fixed dimensions | Per run: list, rotation or graph |
| Stop | newInfoRatio convergence | Severity verdict | Round cap, no-progress exit, all items verified |
| Evidence | Iteration files | P0, P1 and P2 registry | Item evidence bar plus orchestrator verify rows |
| Best at | Open investigation | Audit | Improve, refine, close, mixed work |

Research and review stay separate. Each owns a mature workflow (`deep-research.yaml` is 2,322 lines) with its own reducer, ledger and advisor identity. Folding them in would repeat the retired-mode migration for no user-visible gain. A loop item may name `/deep:research` or `/deep:review` as its executor, so the new mode composes them instead of replacing them.

---

## 12. Ranked Recommendations

Each one meets the five-part bar. A recommendation only one lineage reached is marked with that lineage.

**R1. Require a `Loop:` row with cap, exit and scope, and widen the lint to it.**
- Failure: a rotation or graph loop not phrased as "until clean" passes the lint uncapped.
- Evidence: `lint-goal-criteria.cjs:61-62` triggers on repeat-plus-clean wording, and `:67` limits the units.
- Why the guard misses it: the trigger is wording, not a declared shape.
- Smallest change: treat a `Loop:` Decision row as a loop declaration that must name a cap and an exit.
- Decision check: extends 007/002's blocking lint and changes none of its policy.

**R2. Close a node only on an orchestrator verify row.**
- Failure: a worker exits 0 with nothing written, or with a wrong fix (007/008's Gate 3 child, and 005's R25 correction).
- Evidence: `completion-evidence/README.md:78`, `deep-research.yaml:1700`, `005-011/spec.md:140`.
- Why the guard misses it: existing checks prove existence or only advise.
- Smallest change: a `verify` row per item with command, exit, diff read and artifact opened, where closure requires `verified`.
- Decision check: the bots verification rule, made the default.

**R3. Bind loop state to the packet and worktree.**
- Failure: answers were filed in the wrong packet and checkout.
- Evidence: `goal-core.cjs:231`, `decision-capture/lib/README.md:88`.
- Why the guard misses it: scope keys come from process state.
- Smallest change: every state row records `packet_path` and the worktree, and a mismatch is refused.
- Decision check: consistent with the goal posture rule.

**R4. One writer per worktree, declared by `mutates`.**
- Failure: readers saw files mid-change (`004/cycles.md:47`, `:57`).
- Evidence: `fanout-run.cjs:885`, `git-worktree-guard/README.md:23`, `:31`.
- Why the guard misses it: the guard warns, and children skip it.
- Smallest change: per-item `mutates`, with writers serialized or isolated.
- Decision check: matches sk-git's isolation guidance.

**R5. Register `/deep:loop` as `metadata` with a null `runtimeLoopType`.**
- Failure: the retired modes cost 550+ files to remove (`003/spec.md:58`).
- Evidence: `mode-registry.json:21` (the null-backend contract), and both current modes being `lexical`.
- Why the guard misses it: wiring rows 4, 6 and 8 have no gate.
- Smallest change: nine surfaces, then replay both routing stages.
- Decision check: follows 003's lesson.

**R6. Make bounds required fields with 007's defaults** (a-opencode-go).
- Failure: 25 generations ran, and 46 of 102 rows were about the loop's own records.
- Evidence: the 007 specs cited in section 7.
- Why the guard misses it: a packet-file contract bypasses the goal lint.
- Smallest change: the runner refuses a contract without a cap or exit and excludes loop records by default.
- Decision check: 007's decisions.

**R7. Keep research and review separate, and let items call them.**
- Failure: the preset rewrite cost has no measured gain.
- Evidence: `deep-research.yaml` at 2,322 lines, and `003/spec.md:58`, `:100`.
- Why the guard misses it: nothing prices a rewrite.
- Smallest change: none beyond allowing them as item executors.
- Decision check: 003.

**R8. Record a check repair as its own row** (b-vibe).
- Failure: a gate run against its default subject is green and wrong.
- Evidence: `skill-hub-routing.md` and `parent-skills-nested-packets.md` §7, "Always pass the hub path".
- Why the guard misses it: the command has a default subject.
- Smallest change: a repair row holding the old command, the reason and the new command.
- Decision check: none conflicts.

**R9. Brief workers by symbol, not line number** (b-vibe).
- Failure: architecture anchors moved and stale anchors were fixed a cycle later (`004/cycles.md:21`, "The 134 architecture anchors were moved by a git-diff script").
- Evidence: that row, plus `SOURCE` tags proving only that a line exists.
- Why the guard misses it: validation checks existence, not content.
- Smallest change: briefs name the file and symbol, and verify resolves the symbol.
- Decision check: none conflicts.

**R10. Prove the contract on the three bots shapes before calling the mode done** (a-opencode-go).
- Failure: hand-rolled loops kept hitting the same walls.
- Evidence: `004/cycles.md`, `005/decision-record.md`, `005-011/plan.md`.
- Why the guard misses it: nothing tests that one contract expresses all three shapes.
- Smallest change: three dogfood fixtures, where the mode fails if any shape needs a special case.
- Decision check: the operator's no-overengineering bar.

---

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| Reuse `deep-research.yaml` as the substrate | Assumes a fixed loop type and shape, which is the machinery to avoid | `deep-research.yaml` (2,322 lines) | b-vibe 1 |
| Graph as the universal shape | Charges a node store and a mandatory graph decision, and 002 is unfinished | `002-graph-engineering/spec.md:146` | a 2, b 2-3 |
| A new `runtimeLoopType` per shape | Reopens the per-mode wiring cost | `mode-registry.json:21`, `003/spec.md:58` | a 5, b 5 |
| `lexical` routing | Adds projection maps and a drift guard | `parent-skills-nested-packets.md` §7 row 10 | b 5 |
| Command arguments as the contract | Do not survive compaction or handover | `session-handover/handoff-protocol.md` | a 1 |
| Completion-evidence hook as the gate | Never blocks | `completion-evidence/README.md:78` | b 3 |
| Per-file locks | The scope check is worktree-wide, and the failure was readers mid-change | `004/cycles.md:47` | a 4, b 4 |
| Research and review as presets | No measured gain, migration cost known | `003/spec.md:100` | a 5, b 5 |
| A universal 3-round constant | Measured against one scope definition | `007/004-bounded-re-review-mode/spec.md` | b 3 |

## Divergence Map

No divergent pivots were taken and no frontier nodes were opened in either lineage. The one substantive divergence between lineages was the contract location (section 5). It is resolved by splitting by volatility and is left open for the operator.

---

## 13. Open Questions

1. **Contract location.** Should the split (bounds in `goal.md`, items in `loop.md`, state in `loop-state.jsonl`) stand, or should the operator pick a-opencode-go's all-in-`loop.md` or b-vibe's all-in-`goal.md`?
2. **Naming.** `/deep:loop:auto` reads as a third suffix level. Is `/deep:loop` the name?
3. **The re-queue guard defect** from the bots build is not in the copied corpus. One read of the bots build-wave log in worktree 671 would confirm it.
4. **Parallel writers.** Should a later phase wire the unused write-set conflict graph, or should one writer per worktree stay the rule?

---

## 14. Later-Phase Proposal

| Phase | Deliverable | Recommendation |
|---|---|---|
| 002-contract | `Loop:` row standard, lint widening, `loop.md` item table and `loop-state.jsonl` schema with a validator | Build first. Small and testable, no routing. Closes R1, R6 and R8 |
| 003-runner | Runner for list, rotation and graph waves, with the orchestrator verify stage, `mutates` isolation, packet binding, reap and retention defaults | Build second. Closes R2, R3, R4 and R9 |
| 004-wiring | `/deep:loop` command and assets, metadata registration on nine surfaces, mirrors, routing replay | Build third. Closes R5 and R7 |
| 005-docs-playbook | Hub `SKILL.md`, feature catalog and manual testing playbook entries | With or right after wiring |
| 006-live-trials | Express bots 004 (rotation), 005 (graph) and 005-011 (list) and run two for real, each with a recorded stop reason | Required before "done". Closes R10 |
| (deferred) | Preset templates delegating to research and review, and retiring hand-rolled `cycles.md` loops | Defer until the mode has run twice |

Executors for the build: GPT Luna max on the fast tier through cli-codex by default, and DeepSeek Flash max where it fits better, per the operator's standing choice.

---

## 15. Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 10 (5 per lineage)
- Questions answered: 10 / 10 (a-opencode-go 10, b-vibe 9)
- Remaining questions: 0 of the ten; four operator questions in section 13
- Last 3 iteration summaries: a 4 hooks and concurrency (0.82), a 5 routing and fit (0.80), b 5 wiring and fit (0.90)
- Convergence threshold: 0.05 (not reached, since each iteration opened a new evidence surface)
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.

## 16. References

- `lineages/a-opencode-go/research.md`, `lineages/b-vibe/research.md`, `fanout-attribution.md`, `resource-map.md`
- Contracts and code cited inline above
- `scratch/bots-loops/` read-only copies of the bots 004, 005 and 005-011 loops
