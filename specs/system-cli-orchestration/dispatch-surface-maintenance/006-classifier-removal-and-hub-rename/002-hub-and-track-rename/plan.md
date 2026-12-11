---
title: "Implementation Plan: Phase 2: hub-and-track-rename"
description: "Move path components shallowest first with git mv, retarget symlinks, then rewrite text with one scripted pass that skips binaries and this packet's docs."
trigger_phrases:
  - "hub and track rename plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: hub-and-track-rename

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | git, Python 3 |
| **Framework** | None |
| **Storage** | None |
| **Testing** | git ls-files, git grep, symlink resolution |

### Overview
Move path components shallowest first with git mv, retarget symlinks, then rewrite text with one scripted pass that skips binaries and this packet's docs.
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
- [ ] Both greps in spec.md print only this packet's paths
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Scripted mechanical rename

### Key Components
- **Path mover**: git mv per path component, shallowest first
- **Text rewriter**: Replaces the name and its variants in text files

### Data Flow
Paths move first, then symlinks are retargeted, then text is rewritten against the new tree.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup counts paths and text hits. Implementation moves, retargets and rewrites. Verification reruns the counts and resolves every symlink. The ordered work and each task's check live in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Count remaining old-name paths and text, and resolve every tracked symlink.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

git and Python 3. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a runtime cannot find the hub. Revert the rename commit.
<!-- /ANCHOR:rollback -->

---
