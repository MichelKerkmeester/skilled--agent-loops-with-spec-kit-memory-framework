---
title: "Implementation Plan: Phase 4: alignment-remediation"
description: "Fix the re-pin stage so a copied link's in-tree target is copied too, prove it with stage-versus-live tests, correct the overlay docs both alignment runs flagged and fold the doctor work into the open v4.3.0.0 notes."
trigger_phrases:
  - "alignment remediation plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: alignment-remediation

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS, Markdown |
| **Framework** | None |
| **Storage** | None |
| **Testing** | `node --test` |

### Overview
One function changes: `copyTreeForStage` in the overlay engine follows each link it copies and copies the link's in-tree top-level target whole. Five tests in `overlay-engine-repin.test.cjs` prove the stage now ends as the live re-pin ends and that a sibling overlay folder's run records stay out. The rest is doc wording, a v1.3.1.1 skill changelog and the v4.3.0.0 fold.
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
- [x] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `fail 0` with 590 tests
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single function change.

### Key Components
- **`copyTreeForStage`**: the stage copy walk. It now records the top-level entry each copied link lands on inside the tree and copies that entry whole once the walk ends.

### Data Flow
`repinRun` builds the select with `stageSelection` and hands it to `copyTreeForStage`. The walk copies what the select allows, queues each link target the select left out, then copies the queued entries and follows their links the same way.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reruns the lane A repro and records the 585-test baseline. Implementation changes `copyTreeForStage`, adds five repin tests and corrects the docs and changelogs. Verification runs the overlay suite, the negative controls against the engine at `caa6504e33f` and `/local-skilled-alignment --recheck`. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The overlay suite must print `fail 0`. The two link tests must fail against the engine at `caa6504e33f`, and the sibling test must fail against an engine whose `repin-runs/` exclusion is disabled.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None. The fix uses `fs` and `path` only.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a stage copies a folder it should leave out, or a live re-pin changes. Revert the one commit that holds this phase.
<!-- /ANCHOR:rollback -->

---
