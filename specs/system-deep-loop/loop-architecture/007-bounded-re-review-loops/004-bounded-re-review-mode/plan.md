---
title: "Implementation Plan: Bounded re-review mode"
description: "Add a re-review script and wire its snapshot, plan and decision into the review workflow."
trigger_phrases:
  - "bounded re-review plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Bounded re-review mode

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS, workflow YAML, TypeScript tests |
| **Framework** | None |
| **Storage** | None |
| **Testing** | Vitest |

### Overview
`rereview.cjs` holds all re-review logic behind three subcommands. The workflow calls `snapshot` on every run, `plan` after the restart archive when `--rereview` is set, and `decide` after the convergence report. The plan's scope replaces scope discovery, and its generation and finding count reach the config, which the replay gate reads.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `npx vitest run tests/unit/rereview.vitest.ts tests/unit/rereview-workflow-wiring.vitest.ts` prints 18 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Script with three subcommands plus workflow steps that call it

### Key Components
- **takeSnapshot / changedSince**: HEAD plus dirty-file hashes, compared by content
- **planRereview**: refusals, cap and scope
- **decideGeneration**: clean, fixAndRerun, stalled, capReached or notRun
- **fixCompletenessReplayGate**: replay required on later generations

### Data Flow
A run writes `rereview-snapshot.json` at its start and `rereview-state.json` after synthesis. `--rereview` archives the packet, plans from the archive into `rereview-plan.json` and a new snapshot, scopes the run to the plan and writes `rereview` into the config. The fan-out runner copies that block to each lineage, whose stop check then demands the replay rows.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `deep-review.yaml` restart step | Archive owner | Update: plan sub-step with rollback | `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview-workflow-wiring.vitest.ts` runs the shell |
| Both scope-discovery steps | Scope owners | Update: plan scope wins | Wiring test |
| `convergence.cjs` stop decision | Gate owner | Update: replay on later generations | `.skilled/skills/system-deep-loop/runtime/tests/unit/stop-decision.vitest.ts` |
| `fanout-run.cjs` lineage values | Lineage config writer | Update: copy rereview | `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts` |
| Session `STOP_REASONS` and the ledger schema | Session stop enum | Unchanged | Taxonomy test asserts the generation reasons stay out |

Required inventories:
- Consumers of the restart archive: `rg -n 'archived_path' .skilled/commands/deep/assets/deep-review.yaml` shows the restart output and the new plan step only.
- Matrix axes: prior state present or missing, outcome clean, notRun, stalled, fixAndRerun or capReached, cap raised or kept, scope empty or not, fan-out or single executor.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Snapshot, changed files, plan refusals, decisions, command line | Vitest in a temp git repository |
| Contract | Workflow wiring, and the plan step's shell run against temp folders | Vitest |
| Manual | A two-generation chain through the CLI | Temp repository in the session scratchpad |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 003 distinct counts | Internal | Green | The stall rule would compare raw rows |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A review run fails at a new step, or a restart without `--rereview` behaves differently.
- **Procedure**: Revert the phase commit. Packets keep their snapshot and state files, which nothing else reads.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Research child 001 and the prior build child | Implementation |
| Implementation | Setup baselines | Verification |
| Verification | Implementation | The next build child |
<!-- /ANCHOR:phase-deps -->

---
