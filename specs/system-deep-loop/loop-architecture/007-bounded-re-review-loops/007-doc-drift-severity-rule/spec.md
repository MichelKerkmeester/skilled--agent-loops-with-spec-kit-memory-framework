---
title: "Feature Specification: Rate documentation drift by what a reader does with it"
description: "Descriptive documentation drift is P2, while drift in a documented step, an accepted contract or an expected value a real caller or reviewer acts on stays P1. The rule is stated once in the review doctrine and the deep-review severity table and iteration prompt point to it."
trigger_phrases:
  - "doc drift severity rule"
  - "documentation drift p2"
  - "descriptive drift"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Rate documentation drift by what a reader does with it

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
| **Phase** | 7 of 9 |
| **Predecessor** | 006-finished-lineage-reap |
| **Successor** | 008-dispatch-gate-preamble |
| **Handoff Criteria** | The rule is stated once in `review-core.md` §2 and both deep-review surfaces carry it, checked by a test |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the bounded re-review build.

**Scope Boundary**: Review severity wording in `review-core.md`, the deep-review severity table and the iteration prompt template. No reducer, merge or verdict code changes.

**Dependencies**:
- Research section 10: the rule's design and the round 24 counter-case

**Deliverables**:
- A `### Documentation Drift` section in `review-core.md` §2
- A pointer line in the deep-review severity table
- A pointer line after `Severity scale:` in the iteration prompt template
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Reviewers rated descriptive documentation drift, such as a stale count or an outdated explanation, as P1, which kept review loops open on findings no reader acts on. The deep-review table already rates documentation gaps P2 and `review-core.md` rates spec mismatches P1, but nothing said where descriptive drift ends and drift a caller acts on begins.

### Purpose
A reviewer has one place that says which documentation drift blocks and which is advisory.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
git show HEAD:<file> | grep -ci 'documentation drift', before the change:
review-core.md                 0
deep-review/SKILL.md           0
prompt-pack-iteration.md.tmpl  0
From the research audit of round 24 (read, not re-run here): three P1s remained.
Two described observable UI states (a send-in-flight caption, a caption threshold).
The third was two changed files missing from scope.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- State the rule once in `review-core.md` §2 under `### Documentation Drift`
- Point the deep-review severity table at it with both sides of the rule
- Point the iteration prompt template at it, and insert the same line in the golden prompt baseline
- Add a test that the rule exists once and both pointers carry it

### Out of Scope
- Changing how the reducer or merge treats severities: the rule is reviewer guidance
- Relying on the rule to end loops: research section 10 shows round 24's P1s stay P1 under it
- A broad exception for every user-facing description, or a command-only exception: the research rejected both

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/sk-code/sk-code-review/references/review-core.md` | Modify | Add the Documentation Drift section |
| `.skilled/skills/system-deep-loop/deep-review/SKILL.md` | Modify | Pointer line in the severity table |
| `.skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl` | Modify | Pointer line after the severity scale |
| `.skilled/skills/system-deep-loop/runtime/tests/fixtures/golden-review-default/prompt-pack.md` | Modify | Same line in the golden baseline |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/doc-drift-severity-rule.vitest.ts` | Create | Rule and pointer checks |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/README.md` | Modify | Test row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `review-core.md` §2 has exactly one `### Documentation Drift` section that rates descriptive drift `P2` and keeps a documented step, an accepted contract and an expected value at `P1`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-002 | The deep-review severity table and the iteration prompt template both state the two sides and name `review-core.md`. |
| REQ-003 | A default review run's prompt pack still matches its golden baseline apart from the inserted line. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `npx vitest run tests/unit/doc-drift-severity-rule.vitest.ts` prints 2 passed.
- **SC-002**: The review golden tests pass, 14 of 14.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The research's rule design | Low | Taken as written in section 10 |
| Risk | Reviewers read the rule as lowering wrong guidance to P2 | Med | The rule names a documented step, a contract and an expected value as staying P1 |
| Risk | The three surfaces drift apart later | Low | The test checks all three |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: one line added to each iteration prompt.

### Security
- **NFR-S01**: N/A: the change is review wording with no code path or input.

### Reliability
- **NFR-R01**: The rule is stated once; the two pointers carry the same two sides and a test fails if they drift apart.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- A changed file missing from scope: a scope gap, not documentation drift.
- A caption or threshold a reviewer checks by running the app: an expected value, so P1.
- A stale count in a README: descriptive, so P2.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | Three doc surfaces, a golden line and one test |
| Risk | 4/25 | Wording only |
| Research | 6/20 | Design from research section 10 |
| **Total** | **14/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Research open question: would the rule have changed any earlier round's outcome? Only round 24 was checked, and it would not have.
<!-- /ANCHOR:questions -->

---
