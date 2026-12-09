---
title: "Implementation Plan: Reap a finished lineage that does not exit"
description: "Poll a finished-lineage check while a lineage runs and reap it once it holds steady."
trigger_phrases:
  - "finished lineage reap plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Reap a finished lineage that does not exit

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
A pure readiness function reuses the runner's own completion check, bound to this attempt. The process wrapper polls it through an optional probe and ends the process only when one signature holds for the grace window. The reaped result reads as a clean exit, so the existing artifact and completion checks decide success as they do for any exit.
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
- [x] `npx vitest run tests/unit/fanout-run-reap.vitest.ts` prints 7 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Readiness predicate plus a polling timer in the process wrapper

### Key Components
- **lineageReapReadiness**: attempt-bound finish check and artifact signature
- **runLineageProcess reap**: grace window, group signal, SIGKILL fallback, `reaped` note

### Data Flow
While a lineage runs, the probe reads its config, state log and report every 15 seconds. When ready, it returns the artifact signature; the same signature for 120 seconds triggers the reap. The process closes, the result reads as exit 0 with `reaped`, the post-exit checks run, and the success path writes `lineage_reaped` to the ledger.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runLineageProcess` | Process wrapper | Update: optional reap probe | `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run-reap.vitest.ts:108`, `:122` and `:137` |
| Lineage dispatch options | Caller | Update: pass the probe | Fan-out run tests, 256 pass |
| `fanout-merge.cjs` status handling | Merge | Unchanged | A reaped lineage succeeds through the normal path |
| Stall watchdog and lag ceiling | Warnings | Unchanged | Neither counts as finished |

Required inventories:
- Callers of `runLineageProcess`: `rg -n 'runLineageProcess\(' .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` shows the dispatch only.
- Matrix axes: config complete or not, synthesis complete or incomplete, report and stop in or before the attempt, signature stable or changing.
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
| Unit | Readiness over lineage folders | Vitest |
| Integration | A real child process that never exits | Vitest |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Completion check in `lineage-timestamp-window.ts` | Internal | Green | Readiness would have no legal-stop test |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A lineage is reaped before it finished, or a reaped lineage's findings turn out incomplete.
- **Procedure**: Revert the phase commit. Lineages settle only on process close again.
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
