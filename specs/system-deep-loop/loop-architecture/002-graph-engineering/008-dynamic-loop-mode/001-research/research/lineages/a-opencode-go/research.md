---
title: "Research Synthesis: Dynamic Loop Mode"
description: "Answers the ten dynamic-loop research questions from five evidenced iterations and proposes a packet-local loop contract, a /deep:loop command, ranked recommendations and later phases."
importance_tier: important
contextType: research
---

# Research Synthesis: Dynamic Loop Mode

Packet: `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research`
Lineage: `a-opencode-go` (`fanout-a-opencode-go-1796923822082-1a8tdu`)
Iterations: 5 of 5 · Findings: 43 · Questions answered: 10 of 10

---

## 1. Executive Answer

Build **one** new mode, `/deep:loop` with `:auto` and `:confirm`, that registers as a **metadata** route with a **custom backend** (`runtimeLoopType: null`) and reads its shape from a **packet-local `loop.md` contract**. The contract is a fenced YAML header (ordered stages with optional `depends_on`, an optional bounded `repeat` over an area list, an executor per stage, an evidence bar, a mandatory orchestrator `verify` stage, a round cap, a no-progress exit, scope/exclude, a worker reap and a retention rule) plus an append-only `loop-state.jsonl` for round state.

That contract covers all three observed shapes without a graph engine:

| Shape | Contract encoding | Observed precedent |
|---|---|---|
| Plain list | stages, no `depends_on`, `repeat: 1` | bots Stage 1 open-item closure |
| Area rotation | one stage with `repeat.over: [areas]` and `repeat.cap` + exit | bots 004 six-area rotation |
| Dependency graph | stages with `depends_on`, run in topological waves | bots 005 eight build phases |

Everything else is composed, not rebuilt: `goal.md` keeps the durable objective and one Decision pointing at `loop.md`; a phase child supplies nesting and scope; `generate-context.js` and the session-handover note carry state across compaction and relaunch; `validate.sh`, tests and diff review are the verify stage's tools; the existing mode registry, hub router and command mirrors are the only routing surfaces. `/deep:research` and `/deep:review` stay separate, mature modes; they are not rewritten as presets.

The two rejected alternatives are named in the evidence: a mode that only renames `/deep:research` fails the "no overengineering" bar, and a new framework where goals plus a small loop spec would do fails the same bar.

---

## 2. Method and Evidence Standard

Five iterations answered two questions each. Every finding carries a `[SOURCE: path:line]` marker or an explicit `[INFERENCE: ...]`; every recommendation below meets the five-part bar — a concrete failure, `path:line` evidence, why the current guard misses it, the smallest change, and a check against the decision records. Claims that could not be verified in this checkout are collected in §13 as observations, not recommendations.

The evidence base is the repository's own live contracts: the goal template and lint, the deep-loop registry/router/runtime, the two command workflows, the deprecation and bounded re-review packets, the continuity and hand-over hooks, and the read-only bots loop copies at `scratch/bots-loops/`.

---

## 3. Q1 — Primitives: What Can a Dynamic Loop Compose?

**Evidence tags:** [SOURCE: .skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:8] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:331] [SOURCE: .skilled/hooks/session-handover/handoff-protocol.md:45]

| Primitive | What It Gives | What It Lacks | Evidence |
|---|---|---|---|
| `goal.md` + `lint-goal-criteria.cjs` | Durable Objective, Decisions, checkable Completion Criteria, volatile Log; a blocking `loop_cap` rule for review loops | No executor, graph, round state or machine evidence; durable slice capped at 4,000 chars | `.skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41`; `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:58`; `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68` |
| `goal.cjs packet` + goal posture | Prints `packet_budget`, hash, `objective_slice`, `chat_slice`; compaction-safe goal continuity across sessions | No loop shape, node status, executor or round history | `.skilled/hooks/goal/bin/goal.cjs:207`; `AGENTS.md:143` |
| Phase children | Owned folder, valid packet scope, lean parent, heavy docs in the child | No runtime loop, no cycle state | `.skilled/skills/system-spec-kit/references/structure/phase-definitions.md:61`; `:146`; `:171` |
| `cycles.md`-style logs | One human row per cycle with area, executors, findings, fixes, held items, commits and gates | Human-owned only; no machine-readable state the next round can read | `scratch/bots-loops/004/cycles.md:1` |
| Deep-loop runtime JSONL + reducer | Externalized config/state/strategy/registry/dashboard; per-iteration record schema; legal STOP/CONTINUE | Closed `runtimeLoopType` vocabulary (`research|review`); reducer and ledger machinery bound to those modes | `.skilled/skills/system-deep-loop/mode-registry.json:8`; `.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:12`; `.skilled/skills/system-deep-loop/deep-research/references/state/state-format.md:120` |
| CLI fan-out (`fanout-run.cjs`) | Isolated per-lineage dirs, capped concurrency, merge, executor provenance | Multi-run parallelizer, not an in-packet graph; refuses native lineages and `--extend`; no wave/conflict substrate | `.skilled/commands/deep/assets/deep-research.yaml:365`; `:422`; `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:331` |
| `validate.sh` | Objective structural gate; exit 0/1/2/3; `--strict` rules | Not loop-aware; cannot judge a defect or a round's evidence | `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:60` |
| `generate-context.js` | `--full-auto` continuity block; leaf routing at a phase parent; 96-char action lines and 5-item key files | No loop shape or round state; writes continuity only | `.skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133` |
| Session handover | Note with Goal/Done/Remaining/In-flight, Active command and Running workers; `goal_packet`/`goal_root` lookup | Carries continuation, not the loop's own round table | `.skilled/hooks/session-handover/handoff-protocol.md:45`; `goal-carry-over.md:81` |
| Decision capture | Byte-exact answer queue with dedupe and lock | Binds to process `cwd`, so a linked worktree can split the queue from the save | `.skilled/hooks/decision-capture/lib/README.md:88` |

**Verdict:** compose these. The only genuinely missing primitive is a small, packet-local loop contract and a runner that reads it.

---

## 4. Q2 — Contract: The Smallest Loop Spec

**Evidence tags:** [SOURCE: .skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:70] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133] [SOURCE: .skilled/hooks/session-handover/handoff-protocol.md:45]

### 4.1 Location

Put it at `{packet}/loop.md`, beside `goal.md`, with an append-only `{packet}/loop-state.jsonl` sidecar.

- `goal.md` cannot host it: the durable slice is capped at 4,000 characters, Decisions are frozen amendment targets, and the Log is explicitly volatile (`.skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41`; `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:58`).
- Command arguments cannot host it: they do not survive compaction or hand-over (`generate-context.js:133`).
- A packet file survives both and is the artifact the hand-over note's Active command can point at (`.skilled/hooks/session-handover/handoff-protocol.md:45`).
- One goal Decision records the pointer: "This packet runs the loop in `loop.md`; its round cap is 3."

### 4.2 Header fields (the whole contract)

```yaml
version: 1
kind: graph            # graph | rotation | list
stages:
  - id: close-open-items
    area: payload and command-asset records
    executor: orchestrator
    mutates: true
    depends_on: []
    evidence_bar: "concrete failure + path:line + missed guard + smallest change + decision-record check"
    verify: "validate.sh --strict; targeted tests; diff read"
repeat:                 # rotation only
  over: [runtime, docs, commands, cli-ux, tests, terminal-ui]
  cap: 3                # rounds, never iterations
  no_progress_exit: "two consecutive rounds with no P0/P1, or a round with no evidence-bar fix"
scope:
  include: [runtime, docs, commands, tests]
  exclude: ["loop-state.jsonl", "loop.md#rounds"]   # never review the loop's own records
worker_reap: {settle_ms: 120000}
retention: {keep: [reports, registries, state], expire: [baselines, session-dirs]}
stop: "all stages verified and no unticked criterion"
```

Rules that make it honest:

1. **`round_cap` and `no_progress_exit` are mandatory**; the mode refuses a contract without them. The goal lint blocks the same gap at authoring time (`.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68`).
2. **The cap is expressed in rounds/generations**, because the lint's pattern accepts only those units, never iterations (`.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:70`).
3. **`verify` is a stage, not a worker claim.** A worker node closes only on an orchestrator verify row (see Q6).
4. **`mutates` drives concurrency** (see Q8).
5. **`scope.exclude` must include the loop's own records**, or later rounds review earlier rounds' write-ups (the bounded packet measured 46 of 102 active P0/P1 rows on the packet's own docs: `007-bounded-re-review-loops/005-review-scope-rules/spec.md:58`).

### 4.3 Round state

`loop-state.jsonl`, one object per line:

```json
{"round":1,"stage":"close-open-items","status":"verified","evidence":["npm test exit 0"],"verify":"orchestrator","started":"...","ended":"..."}
```

That is the machine half the hand-over note and `generate-context.js` cannot carry. It is append-only, small, and excludes itself from review scope.

---

## 5. Q3 — Graph Versus Rotation Versus List

**Evidence tags:** [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/tasks.md:49] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:163] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/decision-record.md:40] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/spec.md:146]

**Selection rule from the evidence:**

- **List** when items are independent and each has its own observable check. The bots Stage 1 closes open records task-by-task with per-task verify commands and no cycles or dependencies (`scratch/bots-loops/005-011/tasks.md:49`).
- **Rotation** when the same quality bar must sweep every area repeatedly. The bots 004 log fixes the six-area order and records one row per cycle (`scratch/bots-loops/004/cycles.md:1`); 005-011 adds the convergence rule — one clean six-cycle rotation, or two consecutive cycles with no P0/P1 (`scratch/bots-loops/005-011/plan.md:163`).
- **Dependency graph** when changes share files or must land in order. The bots 005 build splits into eight phases (003-009 plus 010); 003→004 may land in any order, while 010 requires 006 and 009 because it edits the same screen files (`scratch/bots-loops/005/decision-record.md:40`; `005/spec.md:150`; `:179`).

**Can one shape cover all three?** Yes, as one data contract: ordered stages plus optional `depends_on` plus an optional bounded `repeat`. A list is stages with no edges and one pass; a rotation is one repeated stage over an area list; a graph is stages with edges run in topological waves. An arbitrary cyclic graph is not needed: a rotation is a bounded repeat, not a back-edge. The repository's own graph research explicitly bounds graphs to complex/high-concurrency work and rejects them as the default for simple or linear work (`002-graph-engineering/spec.md:146`), which is why the contract keeps `kind: list` first-class.

---

## 6. Q4 — Why the Retired Modes Were Costly, and How to Avoid Their Fate

**Evidence tags:** [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58] [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:40] [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:100] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21]

**Cost.** `system-deep-loop` registered five modes; `agent-improvement` and `model-benchmark` ran on a shared `deep-improvement` packet and host rather than the runtime convergence loop. Their wiring reached the hub registry and router, the advisor's projection maps and drift guard, the `/deep:*` commands, the agent and its copies in every CLI runtime, other skills, and many READMEs — more than 550 files outside `specs/` (`003-deprecate-improvement-modes/spec.md:58`). Removal needed two parallel 10-iteration inventories because nobody held the map (`003-deprecate-improvement-modes/001-removal-research/spec.md:40`), then thirteen phases from command deletion through runtime libraries, advisor wiring, docs, residual sweeps and drift-guard repairs (`003-deprecate-improvement-modes/spec.md:100`).

**Avoidance rule.** One routing identity, shape as data. A new shape adds no advisor alias, no command, no mirror and no drift-guard corpus entry; it adds one `loop.md`. That is why the new mode must be `metadata` (no projection maps) and why the shape must not become a new `runtimeLoopType` (`mode-registry.json:21`).

---

## 7. Q5 — Bounding an Invented Shape

**Evidence tags:** [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode/spec.md:59] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/spec.md:56] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/spec.md:58] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/spec.md:57] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention/spec.md:57] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/008-dispatch-gate-preamble/spec.md:56]

The bounded re-review packet's fixes become contract invariants the mode validates and defaults:

| Fix | Measured failure | Contract field / default |
|---|---|---|
| Round cap | An uncapped "review until clean" ran 25 generations while `maxIterations` was 6 (`007/004-bounded-re-review-mode/spec.md:59`) | `repeat.cap`, default 3, explicit raise only |
| Stable finding identity | Round 14's 11 active P1 rows were 4 distinct findings under 4 ids/wordings (`007/003-stable-finding-identity/spec.md:56`) | Compare distinct by content hash, not raw rows |
| Scope rules | 46 of 102 rows were about the packet's own round records; describing docs entered at round 20 (`007/005-review-scope-rules/spec.md:58`) | `scope.include`/`exclude`; round records excluded by default |
| Lineage reap | A finished lineage hung; a hand kill 30 minutes later discarded its findings (`007/006-finished-lineage-reap/spec.md:57`) | `worker_reap.settle_ms`, default 120000 |
| Archive retention | 26 generations held 8.8 GB, almost all bulk copies (`007/009-review-archive-retention/spec.md:57`) | `retention.keep` / `retention.expire` |
| Dispatch preamble | A single-executor child stopped at Gate 3, wrote nothing and exited 0 (`007/008-dispatch-gate-preamble/spec.md:56`) | Every worker gets the pre-resolved preamble; an empty artifact fails at exit 0 |
| Doc-drift severity | Describing-doc drift read as blocking | Doc drift is P2, stated once |

The mode applies these as defaults when the contract omits them and refuses a contract that omits the cap or the exit. This is the difference between "the worker was asked to bound itself" and "the shape cannot run unbounded".

---

## 8. Q6 — Verification Ownership

**Evidence tags:** [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/spec.md:140] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/combined-synthesis.md:353] [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1700] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/008-dispatch-gate-preamble/spec.md:56]

**The gap.** The bots loop's own rule is that the main session verifies every worker result by checking export or exit status, reviewing the diff, rerunning tests, checking comment hygiene and running strict validation (`scratch/bots-loops/005-011/spec.md:140`). The combined synthesis records why: the orchestrator re-opened every top-tier research item and refuted a leaf's fix (`R25`) before carrying the corrected version (`scratch/bots-loops/005/combined-synthesis.md:49`; `:353`). But the deep-research workflow's mechanical post-dispatch check verifies only that the iteration file, state record, delta and route proof exist (`.skilled/commands/deep/assets/deep-research.yaml:1700`), and the dispatch-preamble child shows a worker exiting 0 with nothing written (`007/008-dispatch-gate-preamble/spec.md:56`). A worker's `complete` is a claim about itself.

**The fix.** Make verification a stage the orchestrator owns:

- Every mutating or producing node is followed by `verify`, whose evidence row records the command, exit status, the diff read, and the artifact opened.
- A node's status closes only when its verify row is `verified`; worker self-report is an input, never closure.
- For research-shaped stages, verify re-opens the cited lines; for code-shaped stages, verify runs the gates and reads the diff; for list-shaped stages, verify runs the task's own check.
- An empty artifact at exit 0 is a failure, not a pass.

That is the smallest change that turns the existing bots practice into the default.

---

## 9. Q7 — Nesting, Compaction and Clean Close

**Evidence tags:** [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-structure.md:263] [SOURCE: .skilled/skills/system-spec-kit/references/workflows/quick-reference.md:491] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133] [SOURCE: .skilled/hooks/session-handover/goal-carry-over.md:81] [SOURCE: .skilled/hooks/decision-capture/lib/README.md:88]

- **Artifact root.** Deep-loop packets are local to the target: root specs use `{spec_folder}/research/`, child phases and sub-phases use a local packet under the target's own `research/`, and a `pt-NN` wrapper appears only when prior content belongs to a different target (`system-spec-kit/references/structure/folder-structure.md:263`; `deep-research/SKILL.md:160`). The dynamic loop adopts the same rule with `loop/` or a flat `loop.md` + `loop-state.jsonl`.
- **Continuity.** Recovery is packet-first: `handover.md` → `_memory.continuity` → spec docs (`system-spec-kit/references/workflows/quick-reference.md:491`). A `--full-auto` save writes the continuity fields into the leaf holding the work, follows `last_active_child_id` at a phase parent, and writes nothing when paths name two children (`generate-context.js:133`).
- **Hand-over.** The note carries Goal, Done, Remaining work and In-flight state, with `Active command` and `Running workers`; a receiver reads `goal.md`, re-runs the active command, resumes the packet and completes the note (`session-handover/handoff-protocol.md:45`; `:63`). The goal itself travels by `goal_packet`/`goal_root`, and a finished goal is skipped (`goal-carry-over.md:81`; `:106`).
- **The checkout hazard.** Decision capture queues answers under the session's `cwd`; a linked worktree shares the primary checkout's folder, while the save may run in the worktree (`decision-capture/lib/README.md:88`). The loop must record `packet_path` and the worktree in its own state, not rely on `cwd`.
- **Clean close.** Close the `loop-state.jsonl` with a final row, mark the packet's continuity through `generate-context.js` (when the owning workflow allows it), complete the hand-over note, and release the packet lock. The mode must not leave a half-open round.

---

## 10. Q8 — Concurrency: The Smallest Rule

**Evidence tags:** [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:331] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:57] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md:84] [SOURCE: .skilled/hooks/git-worktree-guard/README.md:31]

The runtime has **no conflict-safe parallel-write substrate**. `fanout-run.cjs` rejects `assignment_model: wave` and `depends_on`/`touches` with "requires conflict-safety substrate" and forces a flat pool (`fanout-run.cjs:331`). The bots notes show the cost when writers overlap anyway: fix workers beside live lineages read files mid-change (`004/cycles.md:47`), and two workers plus the orchestrator mutated `bots.cjs` in place from `/tmp` copies in the same minutes (`004/cycles.md:57`).

`git status` is a whole-worktree predicate, so a scope check like the 008 goal's "changes only under 008" (`008-dynamic-loop-mode/goal.md:84`) is honest only when one writer owns the worktree. The worktree guard warns top-level sessions but `AI_SESSION_CHILD=1` exits before it (`git-worktree-guard/README.md:31`).

**Rule:** every node declares `mutates`. Readers may share a worktree. Writers are either serialized in the orchestrator's worktree or each gets an isolated worktree; never both at once. Per-file locks do not work because the check is worktree-wide. This is smaller than a lock manager and stronger than a convention.

---

## 11. Q9 — Wiring Cost: The Minimum Honest Set

**Evidence tags:** [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21] [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:130] [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:255] [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:285] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:5]

A `metadata` mode avoids the advisor projection maps and the drift guard; its vocabulary reaches the advisor only through the hub's `graph-metadata.json` (`parent-skills-nested-packets.md:130`; `mode-registry.json:5`). The registry already documents a custom backend with an explicit null `runtimeLoopType` (`mode-registry.json:21`).

The authoritative add-a-mode list has eleven rows, and the per-hub gate covers only rows 1-3 and 9 (`parent-skills-nested-packets.md:255`; `:285`). The minimum honest set for `/deep:loop`:

1. `mode-registry.json` entry: `workflowMode: loop`, `backendKind: custom`, `runtimeLoopType: null`, backend path, packet, command, aliases.
2. `hub-router.json`: `routerSignals.loop`, `vocabularyClasses.loop-aliases`, and `routerPolicy.tieBreak` as an exact permutation of the registry.
3. Root `ROUTER.md`: `INTENT_SIGNALS` and `RESOURCE_MAP` keys equal.
4. Hub `graph-metadata.json` vocabulary and description (the only advisor path for a metadata mode).
5. Hub `SKILL.md` mode table and packet count (fallback discovery).
6. Hub `description.json` keywords and description.
7. Regenerated `leaf-manifest.json` (`compiled-route-manifest.cjs mint`, never hand-edit).
8. `.skilled/commands/deep/loop.md`, its presentation asset, the compiled command contract and the `command-metadata.json` entry (argument hint, mutating flag, Gate 3 location, ask-first, choreography).
9. Runtime command mirrors (`.opencode`, `.claude`, `.codex`, `.cursor`, `.pi`, and any other served tree), generated by the sync scripts.
10. The `deep-loop` packet: `SKILL.md`, `ROUTER.md`, references.
11. Verification: `parent-skill-check.cjs` with the hub path, `compiled-route.cjs` replay, and the advisor replay with a real request.

Skip only row 10 of the reference (the advisor projection maps), because the mode is `metadata`. A green gate is not integration; rows 4-6 and 8 have no gate and must be replayed by hand (`parent-skills-nested-packets.md:270`).

---

## 12. Q10 — Fit: Command, Modes and Siblings

**Evidence tags:** [SOURCE: .skilled/commands/deep/research.md:1] [SOURCE: .skilled/commands/deep/review.md:1] [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md:54] [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/spec.md:58]

**Command:** `/deep:loop`, modes `:auto` and `:confirm`.

| | `/deep:research` | `/deep:review` | `/deep:loop` |
|---|---|---|---|
| Fixed shape | Research iterations | Review dimensions | Per-run: list, rotation or graph |
| Evidence | `newInfoRatio` convergence | P0/P1/P2 and verdict | Contract's `evidence_bar` and `verify` stage |
| Output | `research/research.md` | Review report and registry | The contract's own artifacts, plus `loop-state.jsonl` |
| State | Ledger-backed JSONL, reducer | Ledger-backed JSONL, reducer | Packet `loop.md` + append-only `loop-state.jsonl` |
| Best at | Open-ended investigation | Audit with severity | Improve, refine, close, mixed work |

**Keep research and review separate.** They are 2,322-line and comparably large mature workflows with their own reducer, ledger, convergence vocabulary, command surface and advisor identity (`deep-research.yaml:1`; `008-dynamic-loop-mode/spec.md:54`). Rewriting them as presets would repeat the retired-mode migration cost — 550+ files and thirteen phases (`003-deprecate-improvement-modes/spec.md:58`; `:100`) — for no user-visible gain. A later phase may add *preset templates* to `/deep:loop` that delegate to the existing workflows, but the commands and their machinery stay.

**No overengineering test.** The mode must pass three dogfood cases before it is called done: the bots 004 rotation, the bots 005 build graph and the bots 005-011 open-work list. If it cannot express all three with the contract in §4, the contract is wrong; if it only renames `/deep:research`, the mode is wrong.

---

## 13. Ranked Recommendations (Five-Part Bar)

### R1 — Ship the packet-local `loop.md` + `loop-state.jsonl` contract

- **Concrete failure:** a hand-rolled loop has no machine state; `cycles.md` is human-only, so a resumed round cannot tell what was verified.
- **Evidence:** [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl:41] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133]
- **Why the current guard misses it:** goal lint checks only Decisions/Completion Criteria, and the deep-loop config has no nodes/executor-per-node fields (`mode-registry.json:21`).
- **Smallest change:** add the contract file and the append-only sidecar; one goal Decision points at it.
- **Decision-record check:** consistent with 003's one-identity rule and 008's nesting goal; does not add a mode identity.

### R2 — Make the bounds defaults, not advice

- **Concrete failure:** an uncapped review ran 25 generations (`007/004-bounded-re-review-mode/spec.md:59`); 46 of 102 findings were on the loop's own records (`007/005-review-scope-rules/spec.md:58`).
- **Evidence:** [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs:44] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68]
- **Why the guard misses it:** the lint only sees `goal.md`; a packet-file contract bypasses it unless the mode validates.
- **Smallest change:** `round_cap`, `no_progress_exit`, `scope.include/exclude` are required fields; defaults 3 rounds, two clean rounds, records excluded.
- **Decision-record check:** matches 007's bounded decisions and the goal authoring standard.

### R3 — Make `verify` a mandatory orchestrator stage

- **Concrete failure:** a worker exited 0 with nothing written (`007/008-dispatch-gate-preamble/spec.md:56`); a leaf fix had to be refuted by the orchestrator (`005/combined-synthesis.md:353`).
- **Evidence:** [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/spec.md:140] [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1700]
- **Why the guard misses it:** mechanical validation proves existence, not correctness.
- **Smallest change:** every producing node gets a `verify` row with command, exit, diff read and artifact opened; closure requires `verified`.
- **Decision-record check:** consistent with 007's terminal gates and the bots verification rule.

### R4 — One writer per worktree

- **Concrete failure:** overlapping fix workers read mid-change; two workers and the orchestrator mutated `bots.cjs` in place (`004/cycles.md:47`; `:57`).
- **Evidence:** [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:331] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md:84]
- **Why the guard misses it:** the worktree guard exits early for `AI_SESSION_CHILD=1` (`git-worktree-guard/README.md:31`).
- **Smallest change:** `mutates` per node; readers share, writers serialize or isolate.
- **Decision-record check:** matches the 007 scope decisions and sk-git's isolated-worktree guidance (`worktree-workflows.md:19`).

### R5 — Bind state to packet and checkout explicitly

- **Concrete failure:** decision capture queues answers under `cwd`; a linked worktree splits the queue from the save (`decision-capture/lib/README.md:88`).
- **Evidence:** [SOURCE: .skilled/hooks/session-handover/handoff-protocol.md:45] [SOURCE: .skilled/hooks/session-handover/goal-carry-over.md:81] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133]
- **Why the guard misses it:** the hooks bind to process state, not the packet.
- **Smallest change:** record `packet_path` and worktree in `loop-state.jsonl`; pass them to every worker; put the packet path in the hand-over note.
- **Decision-record check:** consistent with the goal posture rule (`AGENTS.md:143`).

### R6 — Register as `metadata` with a custom backend

- **Concrete failure:** the retired modes' per-mode wiring reached 550+ files (`003-deprecate-improvement-modes/spec.md:58`).
- **Evidence:** [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:21] [SOURCE: .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md:130]
- **Why the guard misses it:** a lexical mode adds projection maps with no gate (`parent-skills-nested-packets.md:285`).
- **Smallest change:** one metadata entry, eleven surfaces, no advisor projection.
- **Decision-record check:** follows 003's one-identity lesson and the registry's custom-backend contract.

### R7 — Keep `/deep:research` and `/deep:review` separate

- **Concrete failure:** converting mature modes would repeat the 550-file, thirteen-phase migration (`003-deprecate-improvement-modes/spec.md:58`; `:100`).
- **Evidence:** [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md:54]
- **Why the guard misses it:** there is no migration test that prices a rewrite; the cost is only visible in the deprecation packet.
- **Smallest change:** `/deep:loop` is a third command; research/review stay.
- **Decision-record check:** consistent with 008's operator framing and 003's retirement lesson.

### R8 — Prove the contract on the three bots shapes before calling it done

- **Concrete failure:** hand-rolled loops hit the same walls repeatedly (fan-out `--extend` refusal, worker claims, shared worktree) (`008-dynamic-loop-mode/spec.md:54`).
- **Evidence:** [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:1] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/spec.md:150] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/plan.md:163]
- **Why the guard misses it:** there is no acceptance test that a generic mode expresses all three shapes.
- **Smallest change:** three dogfood fixtures and a dry-run comparison; fail the mode if any shape needs a new special case.
- **Decision-record check:** matches the operator's "no overengineering" bar and 008's handoff criteria.

---

## 14. Worked Example: The Bots Open-Work Loop

```yaml
version: 1
kind: rotation
stages:
  - id: close-open-records
    area: payload and command-asset records
    executor: orchestrator
    mutates: true
    depends_on: []
    evidence_bar: "concrete failure + path:line + missed guard + smallest change + decision-record check"
    verify: "task Verify command; validate.sh --strict"
  - id: refresh-catalog-and-playbook
    area: feature-catalog and manual-testing-playbook
    executor: orchestrator
    mutates: true
    depends_on: [close-open-records]
    verify: "every scenario row has command, output, verdict"
  - id: rotate-review
    area: runtime | docs | commands | cli-ux | tests | terminal-ui
    executor: review fan-out
    mutates: false
    depends_on: [refresh-catalog-and-playbook]
    verify: "orchestrator confirms each finding against code or a failing test"
repeat:
  over: [runtime, docs, commands, cli-ux, tests, terminal-ui]
  cap: 3
  no_progress_exit: "one full six-cycle rotation with no evidence-bar fix, or two consecutive cycles with no P0/P1"
scope:
  include: [runtime, docs, commands, tests]
  exclude: ["cycles.md", "loop-state.jsonl"]
worker_reap: {settle_ms: 120000}
retention: {keep: [cycles.md, loop-state.jsonl], expire: [lineage baselines]}
stop: "all stages verified and the no-progress exit has fired"
```

Round rows then read, in order: `close-open-records` verified, `refresh-catalog-and-playbook` verified, a rotation cycle row per area with its findings and fix commit, and a final row whose `status` is `converged` with the clean-rotation or two-clean-cycles evidence. This is the same information `cycles.md` carries, but the contract and the state file make it resumable and review-proof.

**Second fixture (graph):** the bots 005 build as stages `003…010` with `depends_on` only on the file-sharing pairs (010 after 006 and 009); the runner executes topological waves and serializes writers.
**Third fixture (list):** the bots Stage 1 open-item closure as stages with no edges and `repeat: 1`.

---

## 15. Later-Phase Proposal

| Phase | Deliverable | Recommendation |
|---|---|---|
| 1 | This research and synthesis | Complete |
| 2 | `loop.md` schema, validator and goal-lint alignment | Build first; small, testable, no routing |
| 3 | Loop runner: list/rotation/graph, verify stage, `mutates` isolation, reap and retention defaults | Build second; dogfood the three bots fixtures |
| 4 | `/deep:loop` command, packet, eleven-surface wiring and mirrors | Build third; replay both routing stages |
| 5 | Optional preset templates that delegate to research/review | Defer; do not rebuild the siblings |
| 6 | Retirement or absorption of hand-rolled `cycles.md` loops | Defer until the mode has run twice |

Recommendation per phase: build phases 2-4 only after operator approval; phase 5 is optional and must delegate, never reimplement; phase 6 waits for evidence.

---

## 16. Observations (Not Recommendations)

These were named in the research brief but could not be verified in this checkout, so they are recorded as observations:

- The operator's specific guard-fix defect (a fix that would re-queue a run on every later answer) is not recorded here; the broader point that worker `complete` is not evidence stands on the exit-0 and refuted-fix cases (`007/008-dispatch-gate-preamble/spec.md:56`; `005/combined-synthesis.md:353`).
- The exact answer-recording incident is not recorded here; the cwd-bound capture mechanism that explains it is documented (`decision-capture/lib/README.md:88`).
- Literal line numbers in worker briefs going stale after an earlier wave edits a file is plausible and consistent with the route notes, but no specific stale-brief record was found in the copied loops. Mitigation: briefs name symbols, and the verify stage re-reads the cited line.
- A verify command misfiring is consistent with the bots gates being rerun per cycle, but no specific misfire record was found. Mitigation: the verify stage records the command and exit and allows a repaired check only when the repair is itself recorded.
- A Vibe worker in the read-only sandbox needing `--add-dir` plus `--auto-approve` was not tested here; the fan-out CLI executor contract is documented in `deep-research/SKILL.md:108`, not in this checkout's runs.
- The `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` recursion guard was not exercised here.

Verified hypotheses from the brief: fan-out refuses `--extend` (`deep-research.yaml:365`); a fan-out lineage writes its own config and session identity (`fanout-run.cjs:2972`); single-executor children need the pre-resolved prompt (`007/008-dispatch-gate-preamble/spec.md:56`).

---

## 17. Convergence Report

- **Stop reason:** `maxIterationsReached` (5 of 5; convergence threshold 0.05 was not reached).
- **Total iterations:** 5.
- **Questions answered:** 10 / 10.
- **Findings:** 43 (43 structured, 10 answered-question matches).
- **newInfoRatio trend:** 0.83 → 0.78 → 0.80 → 0.82 → 0.80; average 0.806. The ratio stayed high because each iteration opened a new evidence surface (goal/lint, bots shapes, bounded packet, hooks, routing), not because the same fact was restated.
- **Remaining questions:** none from the ten; the observations in §16 are the carry-forward set.
- **Source diversity:** every key finding cites at least one repository path; the major claims cite two or more (a contract file plus its linter or runtime).

---

## 18. References

Primary contracts:

- `.skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl`
- `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md`
- `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`
- `.skilled/hooks/goal/bin/goal.cjs`
- `.skilled/skills/system-deep-loop/mode-registry.json`, `hub-router.json`, `command-metadata.json`
- `.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs`, `rereview.cjs`, `fanout-run.cjs`
- `.skilled/commands/deep/research.md`, `review.md`, `assets/deep-research.yaml`
- `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh`
- `.skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js`
- `.skilled/hooks/session-handover/handoff-protocol.md`, `goal-carry-over.md`
- `.skilled/hooks/decision-capture/lib/README.md`
- `.skilled/hooks/git-worktree-guard/README.md`
- `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md`, `skill-hub-routing.md`

Packets:

- `specs/system-deep-loop/loop-architecture/002-graph-engineering/` (spec, 008 parent)
- `specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/`
