---
title: "Implementation Plan: Review scope rules: describing-doc sweep and round records"
description: "Add a recorded first-review sweep to spec-folder scope discovery and a round-record rule to the iteration prompt."
trigger_phrases:
  - "describing doc sweep plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Review scope rules: describing-doc sweep and round records

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Workflow YAML, prompt template, Markdown |
| **Framework** | None |
| **Storage** | None |
| **Testing** | Vitest contract checks over the asset text |

### Overview
Scope discovery is model-executed workflow text, and the fan-out root runs the same resolve rule, so one new step covers both paths. The round-record rule goes into the iteration prompt template, which every executor renders, rather than into the scope file, whose plain path list cannot name sections.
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
- [x] `npx vitest run tests/unit/review-scope-rules.vitest.ts` prints 4 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Workflow and prompt instructions, no new module

### Key Components
- **Spec-folder resolve step 7**: the describing-doc sweep and its record
- **ROUND RECORDS**: the iteration prompt's rule

### Data Flow
On a first review, scope discovery seeds terms from the packet docs, searches the allowlisted surface, appends matches to the scope list and writes `scope-sweep.md`. The fan-out root runs the same rule and hands the list to each lineage. Every iteration prompt carries the round-record rule.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| Spec-folder resolve rule | Scope owner | Update: step 7 | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts` |
| `step_fanout_scope_discovery` | Runs the same resolve rule | Unchanged | It already names step_scope_discovery's rule |
| Iteration prompt template | Prompt owner | Update: one section | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts` |
| Scope file contract | Plain path list | Unchanged | No section exclusion added |

Required inventories:
- Callers of the resolve rule: `rg -n "step_scope_discovery's resolve rule" .skilled/commands/deep/assets/deep-review.yaml` shows the fan-out root step.
- Matrix axes: first generation or re-review, terms generic or specific, matches under or over the cap.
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
| Contract | Sweep step, record file, first-generation rule, boundary, prompt section | Vitest |
| Manual | Scope-discovery playbook scenario | Playbook |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 004 re-review plan | Internal | Green | A re-review would sweep again |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: First-review scope grows so large that lineages time out, or reviewers drop real requirement findings as round records.
- **Procedure**: Revert the phase commit. Scope discovery and the prompt return to their prior text.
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
