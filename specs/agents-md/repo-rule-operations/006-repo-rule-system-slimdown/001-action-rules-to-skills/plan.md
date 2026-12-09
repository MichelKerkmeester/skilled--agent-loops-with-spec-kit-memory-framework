---
title: "Implementation Plan: Phase 1: action-rules-to-skills"
description: "Move seven action rules with git mv, convert each to the skill reference shape with a script, then retarget the pointers by grep and regenerate the AGENTS.md manifest."
trigger_phrases:
  - "action rules to skills plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: action-rules-to-skills

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, JSON, YAML |
| **Framework** | Skilled skill references and the AGENTS.md manifest |
| **Storage** | None |
| **Testing** | `validate_document.py`, `check-repo-rules.cjs`, `agents-md-manifest.cjs`, `agents-md-check.cjs`, grep |

### Overview
`git mv` carries each rule to its new folder so history follows it. A one-off script in `scratch/` rewrites the header into the reference shape and renumbers the sections, and grep finds every pointer to retarget.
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
- [x] `rg -l '(\.skilled/)?repo-rules/(evidence|root-cause|prevent|scope|blast|delegation|skill-hub)' --hidden -g '!specs/**' -g '!**/changelog/**' -g '!.git/**'` prints nothing
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: documents relocated to the skill that applies them.

### Key Components
- **sk-code universal references**: evidence, root cause, restraint and scope, which the implement, debug and verify workflows already cite.
- **sk-git, cli-external-orchestration, sk-doc references**: blast radius, delegation and hub routing beside the workflows that act on them.

### Data Flow
A session loads a skill's workflow reference, which links to the rule beside it. `AGENTS.md` links to the same paths for its headline clauses.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `AGENTS.md` and its manifest | Points at six moved rules | update | `agents-md-manifest.cjs --check` prints PASS |
| Orchestrate agent, six runtime copies | Points at delegation rule | update | grep for the old path prints nothing |
| `REPO RULES.md` and the corpus checker | Lists all ten rules | update | `check-repo-rules.cjs` prints RESULT: PASSED |

Required inventories:
- Same-class producers: `rg -l '<rule>\.md' --hidden -g '!specs/**' .` per moved rule, captured before the edit.
- Consumers of changed symbols: the same grep after the edit prints only the new paths.
- Matrix axes: seven rules by their pointer files, listed in `tasks.md`.
- Algorithm invariant: N/A, no parser or resolver changes.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup captures the pointer inventory and the baseline checks. Implementation moves and converts the seven files and retargets the pointers. Verification reruns the validator, the corpus checker, the manifest check and the routing drift checks.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Each moved reference | `validate_document.py --type reference` |
| Integration | Router, manifest, routing metadata | `check-repo-rules.cjs`, `agents-md-check.cjs --source`, the routing drift scripts |
| Manual | Content preservation | `git diff -M --stat` and a word diff per moved file |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Destination reference folders | Internal | Green | A missing folder would need a new one, which the scope does not add |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A check in the Definition of Done fails and cannot be fixed inside the scope.
- **Procedure**: `git revert` the phase commit on the worktree branch. Nothing leaves the worktree before merge.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Baseline capture | Implementation |
| Implementation | Pointer inventory | Verification |
| Verification | All moves and edits | Phase 2 |
<!-- /ANCHOR:phase-deps -->

---
