---
title: "Implementation Plan: Phase 2: docs-and-release"
description: "Two docs change to describe the stage allow-list and the flat layout, system-skilled-doctor gets a version bump and changelog entry, and main is pushed after the gates pass so Barter can pin the commit."
trigger_phrases:
  - "docs and release plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: docs-and-release

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown |
| **Framework** | Skilled doctor docs, sk-doc changelog format |
| **Storage** | None |
| **Testing** | Doctor overlay suite, sk-doc checks on the changed docs |

### Overview
Docs and a release, no code. The docs state what a stage copies and how a flat consumer sets its setting file and pin. The push happens only after the gates pass and the operator says yes.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Phase 001 is merged on local `main` and its suite run is recorded

### Definition of Done
- [ ] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs` reports 0 failures on the release commit
- [ ] `git branch -r --contains <id>` lists `origin/main`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Docs and release.

### Key Components
- **`overlay.md`**: the command doc's re-pin step names what a stage copies.
- **`references/overlays.md`**: the flat-layout section a consumer follows.

### Data Flow
None. The phase changes text and pushes one branch.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads both docs and records the release base. Implementation edits the two docs, bumps the version and writes the changelog. Verification reruns the doctor overlay suite, then pushes after the operator's yes and records the id. `tasks.md` holds the ordered steps.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The doctor overlay suite must report 0 failures from the release commit, and `git branch -r --contains <id>` must list `origin/main` after the push.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Push access to the Skilled remote, and phase 001.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a doc states something the code does not do. Before the push, amend the docs commit. After the push, land a follow-up docs commit. Do not rewrite a pushed commit, because Barter may already pin it.
<!-- /ANCHOR:rollback -->

---
