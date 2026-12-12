---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Design research for a new system-deep-loop mode with its own command: a DYNAMIC loop that is set up on the spot from the situation (iterative improvement, refinement, review, research, or a mix shaped as a graph of work items), nests easily inside a spec-kit packet, phase child or goal, and does NOT need the large pre-defined machinery of /deep:research and /deep:review. The loop's shape (stages, rotation, executors, evidence bar, stop rule) is decided per run, not hard-coded per mode. Operator words: "Create on the fly graph loop style or iterative graph improvement, refinement, review, research loops, etc. through goals or something else that can be nested easily within our speckit system without needing a lot of pre-defined systems and logic like deep review and deep research but be more dynamic and able to create on the spot based on the situation."

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] PRIMITIVES: What already exists that a dynamic loop can compose instead of rebuilding, and what does each primitive give and lack?
- [x] CONTRACT: What is the smallest loop spec a run can be created from on the spot, and where should it live?
- [x] GRAPH VS ROTATION: When is a dependency graph right, when an area rotation, when a plain list, and can one shape cover all three?
- [x] RETIRED MODES: What made agent-improvement and model-benchmark costly, and how does a dynamic mode avoid the same fate?
- [x] BOUNDING: How do the bounded re-review-loop fixes apply to a loop whose shape is invented per run?
- [x] VERIFICATION OWNERSHIP: How does the mode make orchestrator-side verification the default rather than optional?
- [x] NESTING: How does a loop inside a packet, phase child or goal record state, survive compaction and hand-over, and close cleanly?
- [x] CONCURRENCY: What is the smallest rule that keeps scope checks honest when several workers share a worktree?
- [x] WIRING COST: What is the minimum honest set of registry, router, command metadata, advisor and mirror changes for a new mode?
- [x] FIT: What should the command be called, and how does it differ from /deep:research and /deep:review without duplicating them?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
Implementation of the mode, changes to /deep:research or /deep:review, and any code, registry, command or mirror edit. This phase produces research and a phase proposal only.

---

## 5. STOP CONDITIONS
Stop at the 5-iteration cap, at the 0.05 convergence threshold, or when every one of the ten questions has at least one path:line-backed answer.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- PRIMITIVES: What already exists that a dynamic loop can compose instead of rebuilding, and what does each primitive give and lack?
- CONTRACT: What is the smallest loop spec a run can be created from on the spot, and where should it live?
- GRAPH VS ROTATION: When is a dependency graph right, when an area rotation, when a plain list, and can one shape cover all three?
- RETIRED MODES: What made agent-improvement and model-benchmark costly, and how does a dynamic mode avoid the same fate?
- BOUNDING: How do the bounded re-review-loop fixes apply to a loop whose shape is invented per run?
- VERIFICATION OWNERSHIP: How does the mode make orchestrator-side verification the default rather than optional?
- NESTING: How does a loop inside a packet, phase child or goal record state, survive compaction and hand-over, and close cleanly?
- CONCURRENCY: What is the smallest rule that keeps scope checks honest when several workers share a worktree?
- WIRING COST: What is the minimum honest set of registry, router, command metadata, advisor and mirror changes for a new mode?
- FIT: What should the command be called, and how does it differ from /deep:research and /deep:review without duplicating them?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the lint rule's exact regex vocabulary before proposing the contract prevented a spec that would fail the goal lint. The `cycles.md` log confirmed that the human log and machine state are separate concerns. (iteration 1)
- reading the phase-map transition table rather than only the plan summary exposed the real dependency data (free 003→004, blocked 010 on 006 and 009). The deprecation packet's "550 files" line turned a vague "modes are costly" into a countable price. (iteration 2)
- reading the child specs' measured-behavior blocks gave exact failure counts (11 rows vs 4, 46 of 102, 8.8 GB, exit 0 with nothing written), which turned bounding from principle into evidence. (iteration 3)
- reading the capture queue's worktree note turned the operator's answer-recording hypothesis from anecdote into a documented mechanism with a named path rule. The fan-out rejection messages are stronger evidence than prose because they are enforced at runtime. (iteration 4)
- the reference's own admission that the gate covers only four of eleven surfaces made the wiring cost concrete; counting mirror trees in the checkout turned "mirrors" into a list. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- an initial attempt to treat the goal template's Log as the round log failed because the authoring standard marks it volatile and the durable slice capped; the log cannot be the source the next round reads. (iteration 1)
- the copied `005` folder does not include the build phase bodies, so the wave claim had to be grounded in the phase map and decision record instead of the code. (iteration 2)
- the operator's specific guard-fix defect is not recorded in this checkout; the broader verification claim stands on the exit-0 case and the refuted leaf fix, so the specific case is an observation. (iteration 3)
- the exact incident is still absent from this checkout, so the finding states the mechanism and marks the incident unverified. (iteration 4)
- no single mirror generator exists, so the build must name each script; assuming one would have understated the cost. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A new `runtimeLoopType`: rejected because the registry already documents `null` for a custom backend and `convergence.cjs` accepts only `research|review`. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A new `runtimeLoopType`: rejected because the registry already documents `null` for a custom backend and `convergence.cjs` accepts only `research|review`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new `runtimeLoopType`: rejected because the registry already documents `null` for a custom backend and `convergence.cjs` accepts only `research|review`.

### Adding the mode as a fourth lexical identity with its own advisor entry: rejected by the one-identity rule and the retired-mode cost. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Adding the mode as a fourth lexical identity with its own advisor entry: rejected by the one-identity rule and the retired-mode cost.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding the mode as a fourth lexical identity with its own advisor entry: rejected by the one-identity rule and the retired-mode cost.

### Always using a dependency graph: rejected because the repository's graph research explicitly bounds graphs to complex/high-concurrency work and the bots Stage 1 closure is a plain list. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Always using a dependency graph: rejected because the repository's graph research explicitly bounds graphs to complex/high-concurrency work and the bots Stage 1 closure is a plain list.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Always using a dependency graph: rejected because the repository's graph research explicitly bounds graphs to complex/high-concurrency work and the bots Stage 1 closure is a plain list.

### Applying the bounded re-review fixes by copying the review workflow: rejected because the fixes are contracts (identity, cap, scope, reap, retention), not review-only code; a dynamic loop needs them per shape, not a second review workflow. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Applying the bounded re-review fixes by copying the review workflow: rejected because the fixes are contracts (identity, cap, scope, reap, retention), not review-only code; a dynamic loop needs them per shape, not a second review workflow.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Applying the bounded re-review fixes by copying the review workflow: rejected because the fixes are contracts (identity, cap, scope, reap, retention), not review-only code; a dynamic loop needs them per shape, not a second review workflow.

### Carrying loop state only in the goal: rejected because the goal durable slice is capped and the goal carry-over deliberately carries only the packet goal, not run history. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Carrying loop state only in the goal: rejected because the goal durable slice is capped and the goal carry-over deliberately carries only the packet goal, not run history.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Carrying loop state only in the goal: rejected because the goal durable slice is capped and the goal carry-over deliberately carries only the packet goal, not run history.

### Looking for a command-mirror generator that writes every runtime in one call: the reference names separate sync scripts per runtime, so the build must run each or the CI check will report the missing trees. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for a command-mirror generator that writes every runtime in one call: the reference names separate sync scripts per runtime, so the build must run each or the CI check will report the missing trees.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a command-mirror generator that writes every runtime in one call: the reference names separate sync scripts per runtime, so the build must run each or the CI check will report the missing trees.

### Looking for a conflict-safety substrate in the fan-out runtime: the explicit rejection messages and the forced flat pool show there is none, so a dynamic mode must not assume one. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for a conflict-safety substrate in the fan-out runtime: the explicit rejection messages and the forced flat pool show there is none, so a dynamic mode must not assume one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a conflict-safety substrate in the fan-out runtime: the explicit rejection messages and the forced flat pool show there is none, so a dynamic mode must not assume one.

### Looking for a generic graph executor already wired into `system-deep-loop`: the runtime exposes only `research` and `review`; no generic graph runner exists, so the graph must be expressed in the loop contract. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Looking for a generic graph executor already wired into `system-deep-loop`: the runtime exposes only `research` and `review`; no generic graph runner exists, so the graph must be expressed in the loop contract.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a generic graph executor already wired into `system-deep-loop`: the runtime exposes only `research` and `review`; no generic graph runner exists, so the graph must be expressed in the loop contract.

### Making `/deep:research` and `/deep:review` presets in the first build: rejected because their migration cost matches the retired-mode program and gains nothing a user can see. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Making `/deep:research` and `/deep:review` presets in the first build: rejected because their migration cost matches the retired-mode program and gains nothing a user can see.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Making `/deep:research` and `/deep:review` presets in the first build: rejected because their migration cost matches the retired-mode program and gains nothing a user can see.

### Modeling the area rotation as an arbitrary graph cycle: rejected because a rotation is a bounded repeat over a stage list; a cycle edge forces a counter and an exit anyway, so the `repeat` block is the smaller contract. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Modeling the area rotation as an arbitrary graph cycle: rejected because a rotation is a bounded repeat over a stage list; a cycle edge forces a counter and an exit anyway, so the `repeat` block is the smaller contract.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Modeling the area rotation as an arbitrary graph cycle: rejected because a rotation is a bounded repeat over a stage list; a cycle edge forces a counter and an exit anyway, so the `repeat` block is the smaller contract.

### Per-file locks as the isolation rule: rejected because `git status` and the scope check are worktree-wide; a lock cannot stop an unrelated file from appearing. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Per-file locks as the isolation rule: rejected because `git status` and the scope check are worktree-wide; a lock cannot stop an unrelated file from appearing.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Per-file locks as the isolation rule: rejected because `git status` and the scope check are worktree-wide; a lock cannot stop an unrelated file from appearing.

### Registering one mode per shape (`/deep:graph`, `/deep:rotation`, `/deep:list`): rejected by the deprecation evidence, which prices each extra mode at hundreds of files and a multi-phase retirement. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Registering one mode per shape (`/deep:graph`, `/deep:rotation`, `/deep:list`): rejected by the deprecation evidence, which prices each extra mode at hundreds of files and a multi-phase retirement.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Registering one mode per shape (`/deep:graph`, `/deep:rotation`, `/deep:list`): rejected by the deprecation evidence, which prices each extra mode at hundreds of files and a multi-phase retirement.

### Registering the loop as `lexical`: rejected because it adds permanent advisor projection and drift-guard maintenance for no routing benefit; `metadata` is the documented default for new hubs and surfaces. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Registering the loop as `lexical`: rejected because it adds permanent advisor projection and drift-guard maintenance for no routing benefit; `metadata` is the documented default for new hubs and surfaces.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Registering the loop as `lexical`: rejected because it adds permanent advisor projection and drift-guard maintenance for no routing benefit; `metadata` is the documented default for new hubs and surfaces.

### Relying on the worker's own `status: complete`: rejected by the exit-0-with-nothing-written case and by the leaf fix the orchestrator had to refute. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Relying on the worker's own `status: complete`: rejected by the exit-0-with-nothing-written case and by the leaf fix the orchestrator had to refute.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Relying on the worker's own `status: complete`: rejected by the exit-0-with-nothing-written case and by the leaf fix the orchestrator had to refute.

### Reusing `deep-research-config.json` as the generic loop spec: rejected because it is reducer-owned, mode-bound, and has no field for nodes, edges or executor-per-node; copying it would recreate the machinery the operator asked to avoid. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reusing `deep-research-config.json` as the generic loop spec: rejected because it is reducer-owned, mode-bound, and has no field for nodes, edges or executor-per-node; copying it would recreate the machinery the operator asked to avoid.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reusing `deep-research-config.json` as the generic loop spec: rejected because it is reducer-owned, mode-bound, and has no field for nodes, edges or executor-per-node; copying it would recreate the machinery the operator asked to avoid.

### Searching for an existing generic loop-spec file under `.skilled/skills/system-deep-loop/`: the registry has only `research` and `review` modes, and `runtimeLoopType` is validated against exactly those two. A new generic file has to be introduced, not found. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Searching for an existing generic loop-spec file under `.skilled/skills/system-deep-loop/`: the registry has only `research` and `review` modes, and `runtimeLoopType` is validated against exactly those two. A new generic file has to be introduced, not found.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching for an existing generic loop-spec file under `.skilled/skills/system-deep-loop/`: the registry has only `research` and `review` modes, and `runtimeLoopType` is validated against exactly those two. A new generic file has to be introduced, not found.

### Searching the deep-research workflow for a semantic verification step: `post_dispatch_validate` is artifact-and-schema only, so there is no existing hook to reuse for defect-level verification. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Searching the deep-research workflow for a semantic verification step: `post_dispatch_validate` is artifact-and-schema only, so there is no existing hook to reuse for defect-level verification.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching the deep-research workflow for a semantic verification step: `post_dispatch_validate` is artifact-and-schema only, so there is no existing hook to reuse for defect-level verification.

### Searching this checkout for the operator's exact "guard fix would re-queue a run on every later answer" defect: no matching record in the copied loops or the packet. It remains an unverified observation, not evidence. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Searching this checkout for the operator's exact "guard fix would re-queue a run on every later answer" defect: no matching record in the copied loops or the packet. It remains an unverified observation, not evidence.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching this checkout for the operator's exact "guard fix would re-queue a run on every later answer" defect: no matching record in the copied loops or the packet. It remains an unverified observation, not evidence.

### Treating `goal.md` alone as the loop contract: rejected because the durable slice is capped at 4,000 characters and the Log is explicitly volatile, so per-round state cannot be read back reliably. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating `goal.md` alone as the loop contract: rejected because the durable slice is capped at 4,000 characters and the Log is explicitly volatile, so per-round state cannot be read back reliably.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `goal.md` alone as the loop contract: rejected because the durable slice is capped at 4,000 characters and the Log is explicitly volatile, so per-round state cannot be read back reliably.

### Treating the goal lint as sufficient bounding: rejected because it only scans goal Decisions and Completion Criteria; a packet-file contract can bypass it unless the mode validates the contract itself. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Treating the goal lint as sufficient bounding: rejected because it only scans goal Decisions and Completion Criteria; a packet-file contract can bypass it unless the mode validates the contract itself.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the goal lint as sufficient bounding: rejected because it only scans goal Decisions and Completion Criteria; a packet-file contract can bypass it unless the mode validates the contract itself.

### Trusting the process cwd to bind state to the packet: rejected by the decision-capture worktree behavior, which queues in the start checkout while the save runs elsewhere. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Trusting the process cwd to bind state to the packet: rejected by the decision-capture worktree behavior, which queues in the start checkout while the save runs elsewhere.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Trusting the process cwd to bind state to the packet: rejected by the decision-capture worktree behavior, which queues in the start checkout while the save runs elsewhere.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Reusing `deep-research-config.json` as the generic loop spec: rejected because it is reducer-owned, mode-bound, and has no field for nodes, edges or executor-per-node; copying it would recreate the machinery the operator asked to avoid. (iteration 1)
- Searching for an existing generic loop-spec file under `.skilled/skills/system-deep-loop/`: the registry has only `research` and `review` modes, and `runtimeLoopType` is validated against exactly those two. A new generic file has to be introduced, not found. (iteration 1)
- Treating `goal.md` alone as the loop contract: rejected because the durable slice is capped at 4,000 characters and the Log is explicitly volatile, so per-round state cannot be read back reliably. (iteration 1)
- Always using a dependency graph: rejected because the repository's graph research explicitly bounds graphs to complex/high-concurrency work and the bots Stage 1 closure is a plain list. (iteration 2)
- Looking for a generic graph executor already wired into `system-deep-loop`: the runtime exposes only `research` and `review`; no generic graph runner exists, so the graph must be expressed in the loop contract. (iteration 2)
- Modeling the area rotation as an arbitrary graph cycle: rejected because a rotation is a bounded repeat over a stage list; a cycle edge forces a counter and an exit anyway, so the `repeat` block is the smaller contract. (iteration 2)
- Registering one mode per shape (`/deep:graph`, `/deep:rotation`, `/deep:list`): rejected by the deprecation evidence, which prices each extra mode at hundreds of files and a multi-phase retirement. (iteration 2)
- Applying the bounded re-review fixes by copying the review workflow: rejected because the fixes are contracts (identity, cap, scope, reap, retention), not review-only code; a dynamic loop needs them per shape, not a second review workflow. (iteration 3)
- Relying on the worker's own `status: complete`: rejected by the exit-0-with-nothing-written case and by the leaf fix the orchestrator had to refute. (iteration 3)
- Searching the deep-research workflow for a semantic verification step: `post_dispatch_validate` is artifact-and-schema only, so there is no existing hook to reuse for defect-level verification. (iteration 3)
- Searching this checkout for the operator's exact "guard fix would re-queue a run on every later answer" defect: no matching record in the copied loops or the packet. It remains an unverified observation, not evidence. (iteration 3)
- Treating the goal lint as sufficient bounding: rejected because it only scans goal Decisions and Completion Criteria; a packet-file contract can bypass it unless the mode validates the contract itself. (iteration 3)
- Carrying loop state only in the goal: rejected because the goal durable slice is capped and the goal carry-over deliberately carries only the packet goal, not run history. (iteration 4)
- Looking for a conflict-safety substrate in the fan-out runtime: the explicit rejection messages and the forced flat pool show there is none, so a dynamic mode must not assume one. (iteration 4)
- Per-file locks as the isolation rule: rejected because `git status` and the scope check are worktree-wide; a lock cannot stop an unrelated file from appearing. (iteration 4)
- Trusting the process cwd to bind state to the packet: rejected by the decision-capture worktree behavior, which queues in the start checkout while the save runs elsewhere. (iteration 4)
- A new `runtimeLoopType`: rejected because the registry already documents `null` for a custom backend and `convergence.cjs` accepts only `research|review`. (iteration 5)
- Adding the mode as a fourth lexical identity with its own advisor entry: rejected by the one-identity rule and the retired-mode cost. (iteration 5)
- Looking for a command-mirror generator that writes every runtime in one call: the reference names separate sync scripts per runtime, so the build must run each or the CI check will report the missing trees. (iteration 5)
- Making `/deep:research` and `/deep:review` presets in the first build: rejected because their migration cost matches the retired-mode program and gains nothing a user can see. (iteration 5)
- Registering the loop as `lexical`: rejected because it adds permanent advisor projection and drift-guard maintenance for no routing benefit; `metadata` is the documented default for new hubs and surfaces. (iteration 5)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Packet docs (spec.md, plan.md, implementation-summary.md), loop-architecture packets 001/002/003/007, z_archive 023/029/030/004/006, and the read-only bots-loop copies at 001-research/scratch/bots-loops.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 5
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-10T17:33:49.683Z
