---
title: "Implementation Plan: Phase 1: stage-allow-list"
description: "repinRun copies an allow-list of the vendored surface into the stage instead of the whole tree root. The list comes from repinSettings, the overlay destinations, the setting file and the overlay folder, and a new test stages a flat root."
trigger_phrases:
  - "stage allow list plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: stage-allow-list

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js, CommonJS |
| **Framework** | Skilled doctor overlay engine |
| **Storage** | Files only |
| **Testing** | `node:test` suites under `.skilled/commands/doctor/scripts/tests/` |

### Overview
One function changes: `repinRun` in `overlay-engine.cjs`. Instead of one `copyTreeForStage(liveCtx.root, stagedRoot, ...)` call, it copies each allow-listed top-level entry with the same helper. A new repin test proves a flat-root stage holds only those entries and still produces the unstaged report.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] `repinUnderLock` and its helpers are read end to end, and every path they open is listed against the allow-list
- [ ] The baseline run of the doctor overlay tests is recorded with its pass count

### Definition of Done
- [ ] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs` reports 0 failures and the baseline count plus the new test
- [ ] The new test fails when run against the unchanged `repinRun`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
In-place function change.

### Key Components
- **`repinRun` (`overlay-engine.cjs:7576`)**: builds the allow-list from the loaded manifest and copies each entry that exists.
- **`copyTreeForStage` (`:7475`)**: unchanged. It already copies one entry's subtree faithfully and leaves `.env` files and the lock out.

### Data Flow
The manifest loads, `repinSettings` gives the roots and root files, the overlay destinations give their top-level entries, and the setting file and overlay folder are added. Each entry that exists under the live root is copied to the same relative path under the stage root, and the overlay folder's `repin-runs/` is skipped.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads `repinUnderLock` and records the baseline test count. Implementation changes `repinRun` and adds the flat-root test in `overlay-engine-repin.test.cjs`. Verification runs the new test against the old code to see it fail, then the whole doctor overlay suite. `tasks.md` holds the ordered steps.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs` must report 0 failures. The flat-root test asserts three things: no `.git` or `specs` under the stage, the root-file overlay destination is present, and the staged report equals an unstaged dry run's.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None beyond Node and the existing test fixtures.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a staged re-pin reports a missing path that the live tree holds. Revert the one commit, which restores the whole-root copy. No consumer data changes, because a stage writes nothing in the live tree.
<!-- /ANCHOR:rollback -->

---
