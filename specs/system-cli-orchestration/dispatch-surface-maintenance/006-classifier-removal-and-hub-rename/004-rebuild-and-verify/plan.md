---
title: "Implementation Plan: Phase 4: rebuild-and-verify"
description: "Run each artifact's own generator, then the test gates, and record counts against main."
trigger_phrases:
  - "rebuild and verify plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: rebuild-and-verify

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js, Python 3, SQLite |
| **Framework** | None |
| **Storage** | Advisor SQLite database |
| **Testing** | vitest, node --test, pytest |

### Overview
Run each artifact's own generator, then the test gates, and record counts against main.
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
- [ ] Every suite matches or beats its main baseline
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Regenerate then verify

### Key Components
- **Generators**: Each artifact's own builder
- **Gates**: The suites named in tasks.md

### Data Flow
Generators run in dependency order, then the suites run and their counts are compared with main.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records main baselines. Implementation runs the generators. Verification runs the suites and the final grep. The ordered work and each task's check live in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Compare each suite's counts with main.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The repository's own generators. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a regenerated artifact breaks routing. Revert the rebuild commit and rerun the generator.
<!-- /ANCHOR:rollback -->

---
