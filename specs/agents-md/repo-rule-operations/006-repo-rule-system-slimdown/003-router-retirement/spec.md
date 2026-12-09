---
title: "Feature Specification: Phase 3: router-retirement"
description: "Delete REPO RULES.md and AGENTS.md Gate 5, and rescope the doctor engines, the repo-rule skill, its checker and CI so nothing loads, creates or checks the router any more."
trigger_phrases:
  - "router retirement"
  - "phase 3 router retirement"
  - "retire gate 5"
  - "delete repo rules router"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: router-retirement

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/664-repo-rule-slimdown` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 3 |
| **Predecessor** | 002-reply-card-delivery |
| **Successor** | None |
| **Handoff Criteria** | No live file outside specs, changelogs and fixtures needs `REPO RULES.md`, and every touched suite passes |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the repo rule system slimdown.

**Scope Boundary**: The router file, Gate 5 in `AGENTS.md`, the `/doctor:agents-md` engines and docs, the symlink manifest, the `sk-create-repo-rule` skill with its scripts and command, CI path filters and every live mention outside specs, changelogs and fixtures.

**Dependencies**:
- Phase 1, which moved the seven action rules into their skills, so the router routes only the three reply rules.
- Phase 2, which delivers those three as cards, so the router has no load left to make.

**Deliverables**:
- `REPO RULES.md` deleted and `AGENTS.md` without Gate 5.
- `/doctor:agents-md check` row A11 reports a surviving router as a finding to delete.
- `sk-create-repo-rule` scoped to the reply rules and their cards.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
After phases 1 and 2 the router names three rules that already reach every session through the brief, yet Gate 5 still tells a model to open it before the first write. The doctor embed engine still creates it, the corpus checker still validates it, and every one of those paths is upkeep for a load nobody needs.

### Purpose
Nothing in the shipped tree loads, creates or checks a router, and a consumer that still has one is told to delete it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/commands/doctor/scripts/agents-md-manifest.cjs --check
[agents-md-manifest] PASS: 44 sections, 31 pins, derived matches AGENTS.md
$ node .skilled/commands/doctor/scripts/agents-md-check.cjs --source
A11 REPO RULES.md: 0 shipped row(s) missing; [repo-rules-check] RESULT: PASSED (11/11 checks)   (PASS)
```
Before this phase the template carried 44 sections including Gate 5, two pins tied the gate to the router, and A11 passed only when the router existed with every shipped row.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Delete `REPO RULES.md`, the Gate 5 block, the router mentions in `AGENTS.md` and the Gate 5 self-check line, keeping Gate 6's number.
- Turn doctor row A11 into a retired-router check and drop `--create-router` and the router rows from the embed engine and the manifest.
- Rescope `sk-create-repo-rule`, its checker, card builder, compliance meter, experiment runner and `/create:repo-rule` to the reply rules and their cards.
- Drop `REPO RULES.md` from CI path filters, the symlink manifest and every live doc.

### Out of Scope
- Deleting a consumer repository's own `REPO RULES.md`. A11 reports it and the operator deletes it.
- Specs, changelogs and test fixtures, which record history.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `REPO RULES.md` | Delete | The router |
| `AGENTS.md`, `.skilled/commands/doctor/assets/agents-md-manifest.json` | Modify | Gate 5 gone, manifest regenerated at 43 sections and 29 pins |
| `.skilled/commands/doctor/scripts/agents-md-{check,embed,manifest}.cjs` and tests | Modify | Retired-router A11, no router composition, no router rows |
| `.skilled/skills/sk-doc/sk-create-repo-rule/**`, `.skilled/commands/create/*repo-rule*` | Modify, Delete | Reply rules and cards only |
| `.github/workflows/repo-rules-corpus.yml`, `spec-kit-check.yml` | Modify | No router path filter |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `REPO RULES.md` is gone and `rg -n 'REPO RULES|Gate 5|GATE 5' AGENTS.md` prints nothing. |
| REQ-002 | `agents-md-check.cjs --source` ends `STATUS=OK rows=12 findings=0 unknown=0` and A11 reads `no REPO RULES.md, as shipped`. |
| REQ-003 | A tree holding a `REPO RULES.md` gets A11 at `FINDING` with a line telling the operator to delete it. |
| REQ-004 | The embed engine rejects `--create-router` and never names `REPO RULES.md` as a plan target. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | `check-repo-rules.cjs` passes without a router, and the repo-rule script suites pass. |
| REQ-006 | Outside specs, changelogs and fixtures, every remaining `REPO RULES.md` mention is one that states the retirement or keeps a restore path working. |
| REQ-007 | The `AGENTS.md` delivery prefix stays within 16,384 bytes. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The doctor agents-md, embed, manifest, contract, symlink and overlay suites pass with no failure.
- **SC-002**: `agents-md-manifest.cjs --check` prints `PASS: 43 sections, 29 pins`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 2 card delivery | Without it the reply rules would lose their only mandatory load | Gate 6 still falls back to reading the three files when no `## Reply Rules` section arrived |
| Risk | A restore of an embed run recorded before the retirement names `REPO RULES.md` | Med | The path stays on the engine's write allowlist, so that restore still works, and no plan composes it |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: A11 reads one path instead of spawning the corpus checker, so the check does less work than before.

### Security
- **NFR-S01**: N/A, the change removes write paths and adds none.

### Reliability
- **NFR-R01**: A11 never writes, and the embed engine never deletes a consumer's router.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a repository with no router gets A11 at `PASS`.
- Maximum input: a router that survives as a symlink is still only reported, because no plan writes it.
- Failure path: `agents-md-embed.cjs plan --create-router` exits 2 with `unknown argument: --create-router`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 18/25 | About 90 files across doctor, sk-doc, CI and docs |
| Risk | 12/25 | Shipped template and doctor engines that consumers run |
| Research | 5/20 | Inventory by `rg`, design settled in the parent |
| **Total** | **35/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. Gate 6 keeps its number because older packets cite Gate 5 for the router.
<!-- /ANCHOR:questions -->

---
