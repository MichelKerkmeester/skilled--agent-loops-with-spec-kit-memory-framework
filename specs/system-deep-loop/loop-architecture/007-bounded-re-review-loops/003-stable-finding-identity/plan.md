---
title: "Implementation Plan: Stable finding identity across lineage rows"
description: "Group same-file, same-title rows into identities and report distinct counts in the review merge."
trigger_phrases:
  - "stable finding identity plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Stable finding identity across lineage rows

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS, TypeScript tests |
| **Framework** | None |
| **Storage** | None |
| **Testing** | Vitest |

### Overview
A new helper module clusters active findings with union-find: two rows join when they name the same normalized file and their title content words overlap at 0.5 or more. The review merge calls it on its active merged findings and adds distinct counts and the identity list to the registry and to its stdout summary. The verdict path still reads the raw counts.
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
- [x] `npx vitest run tests/unit/finding-identity.vitest.ts tests/unit/fanout-merge*.vitest.ts` prints 7 files and 122 tests passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Pure helper module plus a thin call site

### Key Components
- **groupFindingIdentities**: union-find over same-file rows by title overlap
- **countDistinctFindings**: distinct counts per severity
- **mergeReviewRegistries**: adds the counts and identities to its output

### Data Flow
Lineage registries are merged by id as before. The active merged rows go to the identity helper, and its counts and identities are added to the merged registry and the stdout summary.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `fanout-merge.cjs` review merge | Producer of the merged registry | Update: additive fields | `fanout-merge*.vitest.ts` 122 pass |
| `deep-review.yaml` `step_fanout_merge` | Binds `active_p0..2` for the verdict | Unchanged | The bound fields keep their names and values |
| Research merge | Same file | Unchanged | No call added there |

Required inventories:
- Consumers: `rg -n 'active_p1|activeP1' .skilled/commands/deep/assets/deep-review.yaml` shows the verdict binding only, which keeps the raw count.
- Matrix axes: same or different file, overlap above or below 0.5, titled or untitled, severity mix, row order.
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
| Unit | Grouping, keys, severity roll-up, untitled rows, path normalization | Vitest |
| Integration | Merge of three lineages filing one finding | Vitest |
| Manual | All 26 archived rounds of the audited run | `measure-identity.cjs` in the session scratchpad |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Lineage `file` and `title` fields | Internal | Green | Rows would not join, keeping counts at raw |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A merged registry consumer rejects the added fields, or groups are found joining distinct defects.
- **Procedure**: Revert the phase commit. The registry returns to raw counts only.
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
