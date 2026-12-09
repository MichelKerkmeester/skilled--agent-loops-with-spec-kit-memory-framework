---
title: "Implementation Plan: Phase 6: root-folder-removal"
description: "Delete the root repo-rules symlink folder, drop the doctor symlink extra that linked it into projects, and drop its CI path filter. Prove it with the symlink suites, the gate-input check and check-repo-rules."
trigger_phrases:
  - "root folder removal plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: root-folder-removal

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | JSON manifest, YAML workflow assets, Markdown |
| **Framework** | Skilled doctor commands and GitHub Actions |
| **Storage** | None |
| **Testing** | `node --test` symlink suites, `check-gate-inputs.test.sh`, `check-repo-rules.cjs` |

### Overview
The root `repo-rules/` folder and the doctor extra that linked it go. Reply rules stay at `.skilled/repo-rules/`, which every linked project already reaches through `.skilled`. The symlink suites, the gate-input check and the corpus check prove nothing else depended on the root path.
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
- [x] Both symlink suites pass and `check-gate-inputs` prints `61 passed, 0 failed`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single source path.

### Key Components
- **`symlink-manifest.json`**: what `/doctor:symlink` links into a project. The core `.skilled` link already carries the rules.

### Data Flow
A session reads reply rules and cards from `.skilled/repo-rules/`, in this repository and through the `.skilled` link in a consumer project.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| Root `repo-rules/` | Symlinks into `.skilled/repo-rules/` | Delete | `ls repo-rules` fails |
| Doctor symlink manifest, YAMLs, `symlink.md` | Offer the `repo-rules` extra | Update | Symlink suites 25/25 and 34/34 |
| `repo-rules-corpus.yml` | Path filters | Update | `check-gate-inputs` 61/0 |
| Authoring docs naming `repo-rules/` as the no-`.skilled` fallback | Describe other repositories | Unchanged | Out of scope |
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
| Unit | Symlink engine and its command contract | `node --test` |
| Integration | CI path filters and the reply rule corpus | `check-gate-inputs.test.sh`, `check-repo-rules.cjs` |
| Manual | `--include repo-rules` on a temp folder | `symlink-engine.cjs check` exits 2 |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 2 card delivery from `.skilled/repo-rules/cards/` | Internal | Green | Sessions would lose their cards |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a project or tool still needs the root path.
- **Procedure**: `git revert` the phase commit on main, which restores the symlinks and the extra.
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
