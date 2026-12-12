---
title: "Feature Specification: Phase 1: research"
description: "Research for a dynamic system-deep-loop mode: which primitives to compose, the smallest loop-spec contract, bounding, verification ownership, nesting, concurrency, wiring cost and fit beside /deep:research and /deep:review."
trigger_phrases:
  - "dynamic loop mode research"
  - "loop spec contract research"
  - "phase 1 research"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: research

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 1 |
| **Predecessor** | None |
| **Successor** | None |
| **Handoff Criteria** | `research/research.md` exists, its recommendations carry `path:line` evidence, and the later-phase proposal is written |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the dynamic loop mode specification.

**Scope Boundary**: Research and synthesis only. No code, command, registry or mirror changes.

**Dependencies**:
- `/deep:research` and its workflow `.skilled/commands/deep/assets/deep-research.yaml`
- DeepSeek V4.1 Flash at max effort through cli-opencode (`opencode-go`) and cli-mistral-vibe (`deepseek-flash`)
- Read access to worktree `/Users/michelkerkmeester/worktrees/public/671-bots-refinement-research` for the two hand-rolled loops

**Deliverables**:
- `research/research.md` with a ranked recommendation list
- A proposed loop-spec contract with a worked example of the bots open-work loop
- A proposed list of later phases with a recommendation for each
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The only loop modes are `research` and `review`, both bound to a fixed runtime loop type. Loops of any other shape are hand-rolled per packet, and the last two hand-rolled loops hit the same walls: fan-out runs that cannot be extended, worker "complete" claims that hid defects, and scope checks that lied in a shared worktree.

### Purpose
Answer the ten research questions with evidence so the operator can approve a design and build plan for a dynamic loop mode that composes existing primitives instead of adding a framework.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node -e '...print mode-registry.json modes...'
[{"id":"research","backend":"runtime-loop-type","rt":"research"},{"id":"review","backend":"runtime-loop-type","rt":"review"}]
$ rg -n "step_reject_extend_with_fanout" .skilled/commands/deep/assets/deep-research.yaml
365:  step_reject_extend_with_fanout:
$ wc -l .skilled/commands/deep/assets/deep-research.yaml
2322 .skilled/commands/deep/assets/deep-research.yaml
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Answer the ten research questions below, each with `path:line` evidence
- Rank recommendations under a five-part evidence bar: a concrete failure, `path:line` evidence, why the current guard misses it, the smallest change, and a check against the decision records
- Propose a loop-spec contract and express the bots open-work loop in it
- Propose later phases with a recommendation per phase

### Research Questions
1. **Primitives.** What exists that a dynamic loop can compose: `goal.md` and the goal hooks (`goal.cjs packet`, `lint-goal-criteria.cjs` and its `loop_cap` rule), phase children, `cycles.md`-style logs, the deep-loop runtime's JSONL state and convergence code, CLI fan-out, `validate.sh`, `generate-context.js` continuity? What does each give and lack?
2. **Contract.** What is the smallest loop spec a run can be created from: nodes, order or edges, executor per node, evidence bar, per-round verify, round cap, no-progress exit, convergence? A `goal.md` section, a small file in the packet, or command arguments?
3. **Graph versus rotation.** When is a dependency graph right, when an area rotation, when a plain list? Can one shape cover all three?
4. **Retired modes.** Why were `agent-improvement` and `model-benchmark` costly (`loop-architecture/003-deprecate-improvement-modes`), and how does a dynamic mode avoid that fate?
5. **Bounding.** How do the fixes in `loop-architecture/007-bounded-re-review-loops` apply to a loop whose shape is invented per run?
6. **Verification ownership.** How does the mode make orchestrator-side verification the default rather than optional?
7. **Nesting.** How does a loop in a packet, phase child or goal record state, survive compaction and session hand-over, and close cleanly?
8. **Concurrency.** Serial, isolated worktrees or per-node file locks: what is the smallest rule that keeps scope checks honest?
9. **Wiring cost.** What is the minimum honest set of registry, router, command metadata, advisor and mirror changes for a new mode?
10. **Fit.** Name the command and its modes, how it differs from `/deep:research` and `/deep:review`, and whether those become presets.

### Out of Scope
- Building the mode - building waits for operator approval of the phase plan
- Changing `/deep:research` or `/deep:review` - the research only recommends

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | Deep-research state, iterations and synthesis |
| `spec.md`, `plan.md`, `tasks.md`, `implementation-summary.md` | Modify | Phase docs and the findings summary |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Each of the ten questions has an answer with `path:line` evidence | `research/research.md` has a section per question, each citing at least one existing `path:line` |
| REQ-002 | Recommendations are ranked and each meets the five-part evidence bar, or is recorded as an observation | The ranked list in `research/research.md` shows the five parts per recommendation |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | A loop-spec contract with a worked example of the bots open-work loop | The example appears in `implementation-summary.md` |
| REQ-004 | A later-phase proposal with a recommendation per phase | The proposal appears in `implementation-summary.md` |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints `RESULT: PASSED`.
- **SC-002**: Every iteration record in `research/deep-research-state.jsonl` carries the route-proof fields the workflow requires.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | opencode-go and Vibe routes for DeepSeek Flash | No iterations run | Check both routes before dispatch. If one is down, run the other with all iterations |
| Risk | Workers cite paths or lines that do not exist | Med | The orchestrator spot-checks every recommendation's evidence before it is ranked |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking. The ten research questions are the scope of this phase.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Findings synced from `research/research.md`, which remains the source of truth.

- Build one `/deep:loop` mode (`:auto`, `:confirm`), registered as `metadata` with a null `runtimeLoopType`, that composes goals, phase children, fan-out and `validate.sh`.
- One shape covers list, rotation and graph: ordered items with optional `after:` edges and an optional bounded `repeat`.
- Bounds (shape, round cap, no-progress exit, scope) belong in a `goal.md` `Loop:` row that the widened lint blocks on. Items go in `loop.md`, and round state in an append-only `loop-state.jsonl`.
- A node closes only on an orchestrator verify row. State binds to the packet and worktree. Mutating items run one writer per worktree.
- `/deep:research` and `/deep:review` stay separate and may be called as item executors.
- Operator questions remain on the contract location, the command name, the re-queue defect record and parallel writers.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
