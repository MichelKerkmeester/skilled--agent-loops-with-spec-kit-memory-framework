---
title: "Implementation Plan: Phase 1: classifier-live-removal"
description: "Delete the classifier trees, then remove each integration at its source: registries, configs, scripts and their tests, and live docs. Three code units and two doc units go to DeepSeek Flash workers, the rest is edited directly."
trigger_phrases:
  - "classifier live removal plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: classifier-live-removal

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js (ESM and CJS), Python 3, TOML, JSON |
| **Framework** | None |
| **Storage** | None |
| **Testing** | node --test, vitest, pytest |

### Overview
Delete the classifier trees, then remove each integration at its source: registries, configs, scripts and their tests, and live docs. Three code units and two doc units go to DeepSeek Flash workers, the rest is edited directly.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] The live grep in spec.md prints only generated index files
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Remove at source

### Key Components
- **Hook registry**: Source of every runtime's hook settings; regenerated after the entry goes
- **Script owners**: Citation drift, fan-out scorer and dispatch guards each lose their Jev arm

### Data Flow
The registry entry is removed, the sync script rewrites the runtime settings, and each script owner drops its arm with its tests.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup measures the live mentions. Implementation deletes the trees and removes each integration. Verification reruns the grep and the touched suites. The ordered work and each task's check live in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Run each touched suite with its own runner and compare any failure against the same suite on main.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

DeepSeek Flash through cli-pi (OpenScale and opencode-go routes). No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a runtime loses a hook it still needs. Revert the phase commit; the deleted trees return with it.
<!-- /ANCHOR:rollback -->

---
