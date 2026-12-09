---
title: "Feature Specification: Stable finding identity across lineage rows"
description: "The review merge groups rows that name one file with largely the same title into one identity and reports distinct active P0, P1 and P2 counts beside the raw ones."
trigger_phrases:
  - "stable finding identity"
  - "distinct active p1 count"
  - "finding identity grouping"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Stable finding identity across lineage rows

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
| **Branch** | `worktrees/666-bounded-re-review-build` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 9 |
| **Predecessor** | 002-blocking-goal-loop-lint |
| **Successor** | 004-bounded-re-review-mode |
| **Handoff Criteria** | The merged registry carries distinct counts the bounded re-review mode can compare between generations |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the bounded re-review build.

**Scope Boundary**: A new identity helper and the review merge's output. The verdict and the raw counts do not change.

**Dependencies**:
- Research section 12A item 1 and section 6's stall-rule risk

**Deliverables**:
- `finding-identity.cjs`
- Distinct counts and identities in the merged review registry and the merge's stdout
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Each lineage mints its own finding ids, and the merge keys findings by those ids, so one defect four lineages filed appears as four active rows. Round 14 of the audited run reported 11 active P1 rows; four were one AC-003 finding with four ids and four wordings of its title. A stall rule that compares raw P1 counts between rounds would read those repeats as no progress.

### Purpose
A caller can compare the number of distinct active findings between review rounds, so repeated rows stop reading as lack of progress.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node measure-identity.cjs (raw merged counts from each archived registry, before this change)
20261208T155338Z raw P0/P1 0/11
20261208T212315Z raw P0/P1 0/5
20261209T030819Z raw P0/P1 0/4
Round 14 (20261208T155338Z) P1 rows on acceptance-criteria.md:
  R3-P1-001--022506c9e0b2 AC-003 certifies a 167-scenario validator run where the package holds 170
  R14-P1-002              AC-003 certifies a 167-scenario validator run while the package holds 170
  V2-P1-002               AC-003 certifies a 167-scenario validator run while the package holds 170 leaves
  R14-P1-001--d212799c7e8c AC-003 certifies a 167-scenario validator run while the package holds 170 scenarios
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- `finding-identity.cjs`: path normalization, title tokens, grouping by file and title overlap, distinct counts
- `distinctActiveP0`, `distinctActiveP1`, `distinctActiveP2` and `findingIdentities` in the merged review registry
- `distinct_active_p0` and `distinct_active_p1` in the merge's stdout summary
- Tests, the lib and test README rows and the fan-out feature-catalog paragraph

### Out of Scope
- Changing the verdict: it keeps reading raw rows, because collapsing rows could only lower a count the strongest-restriction rule relies on
- Turning on the existing near-duplicate merge option: it keys on body text, which differs between lineages for one finding, so it would not have joined the round 14 rows
- Cross-generation matching of identities: the bounded re-review mode needs distinct counts per generation, not a join between them

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/finding-identity.cjs` | Create | Identity grouping and distinct counts |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs` | Modify | Report distinct counts and identities |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/finding-identity.vitest.ts` | Create | Grouping cases |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-merge.vitest.ts` | Modify | Merge-level distinct count case |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/README.md`, `.skilled/skills/system-deep-loop/runtime/tests/unit/README.md` | Modify | Rows for the new module and test |
| `.skilled/skills/system-deep-loop/deep-review/feature-catalog/loop-lifecycle/fanout-dispatch.md` | Modify | Describe the distinct counts |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Rows on the same normalized file whose title content words overlap at 0.5 or more share one identity, transitively, and rows on different files never do. |
| REQ-002 | The merged review registry reports distinct active counts per severity beside the unchanged raw counts and verdict. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | An identity's key does not depend on row order, and an identity takes the highest severity of its rows. |
| REQ-004 | Untitled rows never join, so a missing title cannot collapse distinct findings. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Round 14's four AC-003 rows count as one distinct P1.
- **SC-002**: No archived round groups two distinct defects, checked by listing every multi-row group.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | A rewording that shares under half its words stays a separate identity | Low | Distinct is never above raw, so the miss only keeps the count as high as before |
| Risk | Two distinct defects on one file with similar titles join | Med | Every multi-row group in 26 archived rounds was read by hand; none joined distinct defects |
| Dependency | Lineage findings carry `file` and `title` | Low | Rows without a title never join |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Pairwise grouping over a round's active rows: 52 rows at most in the archive, well under a millisecond scale concern.

### Security
- **NFR-S01**: No new file write outside the review packet the run already owns.

### Reliability
- **NFR-R01**: Deterministic: the same inputs give the same output and order.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no rows gives zero counts and no identities.
- Untitled rows: each stays its own identity.
- Path spellings: `./a\\b.md:12` and `a/b.md` normalize to the same path.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 6/25 | One new module, one call site, tests and three doc rows |
| Risk | 6/25 | Additive registry fields; the verdict is untouched |
| Research | 8/20 | Threshold measured on 26 archived rounds |
| **Total** | **20/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None open. The overlap threshold of 0.5 was measured on the archive.
<!-- /ANCHOR:questions -->

---
