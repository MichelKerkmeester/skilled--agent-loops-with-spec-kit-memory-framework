---
title: "Implementation Plan: Blocking goal lint for uncapped review loops"
description: "Add a blocking loop-cap rule to the goal linter and stop the create-goal handoff on it."
trigger_phrases:
  - "blocking goal loop lint plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Blocking goal lint for uncapped review loops

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS |
| **Framework** | None |
| **Storage** | None |
| **Testing** | node:test |

### Overview
A new reader scans the durable Decisions and Completion Criteria lines, masks quoted text, and pairs repeat wording with a zero P0 or P1 target. When such a loop exists and the two sections name no round cap or no no-progress exit, each loop line becomes a `loop_cap` row and the script exits 1. The create-goal workflows run the linter after the checker and treat that row as a blocking finding.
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
- [x] `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` prints `pass 20` and `fail 0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Pure reader functions plus one CLI entry point

### Key Components
- **readLoopCapFindings**: reads one goal and returns each loop line with what it misses
- **getLoopScanIndexes**: the Decisions and completion line ranges, on the same boundaries the criteria reader uses
- **main**: maps a `loop_cap` row to exit 1

### Data Flow
goal.md is split at the log anchor, the two sections are scanned line by line, findings join the report as `loop_cap` rows and set the exit code.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `lint-goal-criteria.cjs` | Producer of the lint report and exit code | Update | `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` |
| create-goal workflows | Run the checker before handoff | Update: add the lint step | Both YAML files parse |
| Docs that said the lint always exits 0 | Describe the lint | Update | `rg -n 'always exits 0' .skilled/skills/sk-doc/sk-create-goal` prints nothing |

Required inventories:
- Consumers: `rg -ln lint-goal-criteria .skilled .github` lists the skill docs, playbook, retrieval fixtures and one sk-create-skill test, and no CI workflow.
- Matrix axes: section (Decisions, Criteria, Log), quoting (plain, quoted), cap form (rounds, iterations, "round N is the last"), exit present or absent.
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
| Unit | Loop reader on fixture goals: uncapped, criterion-only, iteration count, capped, cap in another criterion, quoted, log, named loop | node:test |
| Integration | CLI exit codes 0, 1 and 2 and the text and JSON rows | node:test with spawnSync |
| Manual | Real-corpus census and the audited goal | `lint-goal-criteria.cjs --all` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `goal-slice.cjs` | Internal | Green | The durable slice could not be cut |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: The blocking exit stops goal authoring on a goal that has a real cap the pattern misses.
- **Procedure**: Revert the phase commit. The linter returns to advisory and the workflow step disappears with it.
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
