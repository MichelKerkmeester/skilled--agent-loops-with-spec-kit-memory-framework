---
title: "Implementation Plan: Phase 5: authoring-alignment"
description: "Correct the repo rule authoring mode, its command metadata and its playbook to the three-reply-rule system, and trim the seven moved references to the skill reference template's 8 trigger phrases. Prove it with check-repo-rules, the document validator and the trigger index check."
trigger_phrases:
  - "authoring alignment plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 5: authoring-alignment

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown docs with YAML frontmatter, one JSON metadata file |
| **Framework** | Skilled `sk-doc` mode packets |
| **Storage** | None |
| **Testing** | `check-repo-rules.cjs`, `validate_document.py`, `generate-trigger-index.mjs --check` |

### Overview
The `sk-create-repo-rule` docs, its playbook and the `/create:repo-rule` metadata change to describe three reply rules and to send an action rule to its skill's `ROUTER.md`. The seven moved references keep their body and lose trigger phrases down to 8. `check-repo-rules.cjs` 7/7, a clean validator run per doc and a fresh trigger index prove it.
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
- [x] `check-repo-rules.cjs` prints `RESULT: PASSED (7/7 checks)`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Documentation alignment only.

### Key Components
- **`sk-create-repo-rule`**: the mode that admits, writes and retires reply rules.
- **Moved references**: seven skill references whose frontmatter must match the skill reference template.

### Data Flow
An author reads the mode docs, runs the four decision tests, and either writes a reply rule under `.skilled/repo-rules/` or adds an action rule to its skill's router load set.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `sk-create-repo-rule` docs and playbook | Teach the authoring workflow | Update | `check-repo-rules.cjs` 7/7, `validate_document.py` VALID |
| `sk-doc/command-metadata.json` | Discriminates `/create:repo-rule` | Update | Command bridges report `changed: []` |
| Seven moved references | Retrieval phrases | Update | Phrase count 8 each |
| Trigger index | Generated phrase index | Regenerate | `generate-trigger-index.mjs --check` |
| `agents-md-check.cjs` | Doctor retired-router check | Unchanged, out of scope | Matches HEAD |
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
| Unit | Reply rule corpus invariants | `check-repo-rules.cjs` |
| Integration | Doc structure and trigger index | `validate_document.py`, `generate-trigger-index.mjs --check` |
| Manual | Each playbook prompt walked through the four decision tests | Reading |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 4 router wiring | Internal | Green | The docs would name a load set that does not exist |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a check fails after commit or an author follows the docs to the wrong destination.
- **Procedure**: `git revert` the phase commits on main, then rebuild the trigger index.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | None | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Commit |
<!-- /ANCHOR:phase-deps -->
