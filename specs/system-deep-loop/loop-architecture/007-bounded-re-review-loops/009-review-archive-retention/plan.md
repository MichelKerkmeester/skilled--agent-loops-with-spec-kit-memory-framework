---
title: "Implementation Plan: Strip bulk from older review archives"
description: "A retention CLI called after each restart archive."
trigger_phrases:
  - "review archive retention plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Strip bulk from older review archives

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS, YAML workflow, TypeScript tests |
| **Framework** | None |
| **Storage** | None |
| **Testing** | Vitest |

### Overview
The script lists archive folders by name, keeps the newest `--keep-whole` whole, and for each older archive removes the three bulk paths at the packet root and in each lineage, then records what went and how many bytes in `retention.json`. The review workflow calls it after the archive and the re-review plan in both restart paths, and treats a failure as a warning.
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
- [x] `npx vitest run tests/unit/review-archive-retention.vitest.ts` prints 4 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Standalone CLI called from two workflow steps

### Key Components
- **applyRetention**: keep the newest archives, strip bulk from older ones, write the manifest
- **Workflow calls**: after the lifecycle archive and re-review plan, and in the confirm restart path

### Data Flow
A restart moves the packet into `review-archive/<timestamp>/`. If `--rereview` was given, the plan reads that archive. Then the retention script lists the archives, keeps the newest, removes bulk from the rest and prints one JSON line naming kept and pruned archives.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `review-archive-retention.cjs` | New CLI | Create | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:51`, `:82` and `:99` |
| `step_apply_lifecycle_request` | Workflow step | Update: call after `rereview_plan` | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:114` |
| Confirm `on_restart_choice` | Workflow step | Update: call after the archive move | `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts:114` |
| Compiled contract | Generated | Regenerated | `check-contract-drift.cjs` exit 0 |
| `rereview.cjs plan` move-back | Consumer of the newest archive | Unchanged | The newest archive is never pruned |

Required inventories:
- Writers to `review-archive/`: `rg -n 'archive_root' .skilled/commands/deep/assets/deep-review.yaml` shows the lifecycle step and the confirm restart path, both now followed by retention.
- Matrix axes: archive count, bulk present or not, symlinked bulk, keep-whole value, missing root.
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
| Unit | Retention over temp archives | Vitest |
| Unit | Workflow wiring | Vitest |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Re-review plan's move-back of the newest archive | Internal | Green | Pruning the newest archive would break a refused re-review |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A pruned archive turns out to be needed for a restore.
- **Procedure**: Revert the phase commit. Archives already pruned stay pruned; `retention.json` in each names what was removed.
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
