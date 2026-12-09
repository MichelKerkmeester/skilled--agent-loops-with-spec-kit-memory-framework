---
title: "Feature Specification: Phase 1: action-rules-to-skills"
description: "Move the seven action rules out of .skilled/repo-rules/ into the skills that own each action, convert them to skill references and retarget every pointer."
trigger_phrases:
  - "action rules to skills"
  - "move repo rules into skills"
  - "rule files as skill references"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: action-rules-to-skills

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/664-repo-rule-slimdown` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | 002-reply-card-delivery |
| **Handoff Criteria** | Only the three reply rules and the README remain in `.skilled/repo-rules/`, and no live file links a moved rule at its old path |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the repo rule system slimdown.

**Scope Boundary**: The seven action rules, their new homes and every live pointer to them. The reply rules, the router's own retirement and the doctor commands belong to phases 2 and 3.

**Dependencies**:
- The sk-code, sk-git, cli-external-orchestration and sk-doc reference folders, which receive the files.

**Deliverables**:
- Seven skill references that pass `validate_document.py` as type reference.
- A router that lists only the three reply rules, so the corpus checker keeps passing until phase 3 removes it.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The seven action rules load only when a session reads the router and then the rule, a path skipped before 19.1% of first writes. The skills that own the matching actions already point at these rules as the owners of their floors, for example `workflow-debug.md` at `root-cause-and-debugging.md` §1, so each rule is one hop away from a document that does load.

### Purpose
Each action rule lives beside the skill workflow that applies it, and every pointer names the new path.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ python3 .skilled/skills/sk-doc/sk-create-repo-rule/scripts/measure-rule-compliance.py ~/.claude/projects/-Users-michelkerkmeester-MEGA-Development-Skilled 200 2026-11-15
== claude: sessions=174 (write 136, read-only 38) window=2026-11-15..2026-12-09 malformed=0 unknown=0
gate5 miss: first write 19.1% of 136 [13.4-26.5] | every write 22.8% of 703 [19.8-26.0]
```
The 19.1% first-write miss is the rate at which the router path delivers no action rule at all.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Move `evidence-and-proof.md`, `root-cause-and-debugging.md`, `prevent-overengineering.md` and `scope-discipline.md` to `sk-code/shared/references/universal/`.
- Move `blast-radius.md` to `sk-git/references/`, `delegation-and-orchestration.md` to `cli-external-orchestration/shared/references/` and `skill-hub-routing.md` to `sk-doc/sk-create-skill/references/parent-skill/`.
- Convert each moved file to the skill reference shape: an intro hook, a `1. OVERVIEW` holding the rule and its firing conditions, renumbered sections.
- Retarget every live pointer, drop the moved rows from the router, and delete the root `repo-rules/` links to the moved files.

### Out of Scope
- Rewriting rule content. Moves and merges keep every clause.
- Historical changelogs and spec packets, which record what was true when written.
- The sk-create-repo-rule playbooks and creation standards, which phase 3 rescopes.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/repo-rules/{seven rules}.md` | Move | To the four skill reference folders above |
| `AGENTS.md` and `.skilled/commands/doctor/assets/agents-md-manifest.json` | Modify | Pointers retargeted, manifest regenerated |
| `REPO RULES.md`, `.skilled/repo-rules/README.md` | Modify | Moved rows and file rows removed |
| `.skilled/agents/orchestrate.md` and its five runtime copies | Modify | Delegation pointer retargeted |
| `sk-code/shared/references/*.md`, `speckit-plan.yaml`, `speckit-complete.yaml`, the three reply rules | Modify | Pointers retargeted |
| `repo-rules/{seven rules}.md` | Delete | Root symlinks to the moved files |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Each of the seven files exists at its new path and `validate_document.py --type reference` reports it VALID with no blocking error. |
| REQ-002 | No live file outside `specs/` and changelogs links a moved rule at `.skilled/repo-rules/` or `repo-rules/`. |
| REQ-003 | `check-repo-rules.cjs` prints `RESULT: PASSED` and `agents-md-manifest.cjs --check` prints `PASS`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Every rule clause survives the move: the moved file's body differs from the original only in the header, the overview and section numbers. |
| REQ-005 | The `AGENTS.md` delivery prefix stays within 16,384 bytes. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `ls .skilled/repo-rules/*.md` lists `communication.md`, `communication-handoff.md`, `uncertainty-and-honesty.md` and `README.md` only.
- **SC-002**: The routing drift checks print the same results as the baseline, where only `ci-skill-root-metadata` fails, on `system-skilled-doctor`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `AGENTS.md` is the global `CLAUDE.md` through a symlink | A broken pointer reaches every Claude session once merged | Work stays in the worktree, and a link check runs before merge |
| Risk | A runtime copy of the orchestrate agent keeps the old path | Medium | Edit all six copies and grep for the old path afterwards |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A, the change moves documents and runs no service.

### Security
- **NFR-S01**: N/A, no credential, auth or data path is touched.

### Reliability
- **NFR-R01**: The `AGENTS.md` prefix stays at or under 16,384 bytes, so every runtime still receives the gates.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: N/A, every moved file exists before the move.
- Maximum input: the longest rule, `evidence-and-proof.md` at 236 lines, keeps every section after the renumber.
- Failure path: a link that still names the old path fails the grep in REQ-002.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | Seven moved files and about twenty pointer edits |
| Risk | 12/25 | Global instruction file and six agent copies |
| Research | 4/20 | Pointers mapped by grep before the spec |
| **Total** | **30/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---
