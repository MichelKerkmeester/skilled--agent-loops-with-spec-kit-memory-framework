---
title: "Feature Specification: Give a single-executor iteration the child-dispatch preamble"
description: "Every prompt the single-executor dispatcher sends now opens with the same three lines a fan-out lineage gets: Gate 3 is pre-resolved, the child is non-interactive, and its write authority is bound to the artifact folder."
trigger_phrases:
  - "dispatch gate preamble"
  - "gate 3 pre-resolved iteration"
  - "single-executor child preamble"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Give a single-executor iteration the child-dispatch preamble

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
| **Phase** | 8 of 9 |
| **Predecessor** | 007-doc-drift-severity-rule |
| **Successor** | 009-review-archive-retention |
| **Handoff Criteria** | Every executor kind's iteration prompt opens with the pre-resolved Gate 3 lines in the fan-out wording |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the bounded re-review build.

**Scope Boundary**: The prompt reader in `dispatch-iteration.cjs`. The executors, their command builders and the fan-out runner do not change.

**Dependencies**:
- Research section 12A item 5: the gap and the fan-out wording to match

**Deliverables**:
- `childDispatchPreamble` in `dispatch-iteration.cjs`
- `readPrompt` prefixes it and is exported for the test
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The fan-out runner opens every lineage prompt by telling the child that Gate 3 is pre-resolved and nobody is at a prompt. The single-executor dispatcher sent the iteration prompt with no such opening, so during this packet's own research the first cli-codex iteration stopped at the documentation-scope question, wrote nothing and exited 0.

### Purpose
A single-executor iteration child knows it is a non-interactive worker and does its iteration instead of asking.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
git show HEAD:.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs | grep -c 'PRE-RESOLVED'
0
grep -n 'GATE 3 IS PRE-RESOLVED' .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs
3028:    `GATE 3 IS PRE-RESOLVED. DO NOT ASK THE DOCUMENTATION-SCOPE QUESTION.`,
From the research run (read, not re-run here): iteration 1's first cli-codex dispatch
stopped at Gate 3, wrote nothing, exit 0.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add `childDispatchPreamble(artifactDir)` with the fan-out runner's three opening lines
- Prefix it in `readPrompt`, which every executor kind calls
- Export `readPrompt` and test the prefix and the wording match

### Out of Scope
- Sharing one constant between the two scripts: the wording test keeps them in step and the runner's prompt builder is not touched
- The fan-out runner's retry and completion lines: they describe a detached lineage, not one iteration
- Changing `AI_SESSION_CHILD` handling: the executors already set it

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs` | Modify | Preamble, prefix and export |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration-preamble.vitest.ts` | Create | Prefix and wording cases |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/README.md` | Modify | Test row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | For research and review, the prompt `readPrompt` returns starts with `GATE 3 IS PRE-RESOLVED. DO NOT ASK THE DOCUMENTATION-SCOPE QUESTION.`, names `AI_SESSION_CHILD=1`, binds write authority to the artifact folder, and is followed by the iteration prompt itself. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-002 | The Gate 3 line and the non-interactive line match the fan-out lineage prompt word for word. |
| REQ-003 | Every existing dispatch test still passes. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `npx vitest run tests/unit/dispatch-iteration-preamble.vitest.ts` prints 2 passed.
- **SC-002**: The existing dispatch tests pass, 96 of 96.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The fan-out runner's opening wording | Low | The wording test fails if either side changes alone |
| Risk | An executor kind that builds its prompt elsewhere misses the preamble | Low | All six call sites read the prompt through `readPrompt` |
| Risk | The DeepSeek harness prefix puts the root line first | Low | The preamble still opens the iteration prompt; the root line is a path instruction |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Three lines of text per iteration prompt.

### Security
- **NFR-S01**: The preamble names the artifact folder as the write boundary and grants no write outside it.

### Reliability
- **NFR-R01**: Deterministic: the same artifact folder gives the same preamble.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Research and review loops both get the preamble.
- The DeepSeek harness adds its repository-root line before the preamble.
- An agent persona is wrapped around the prompt body, after the preamble.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 3/25 | One function, one export, one test |
| Risk | 5/25 | Changes every iteration prompt |
| Research | 4/20 | A gap found while running the research |
| **Total** | **12/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None open.
<!-- /ANCHOR:questions -->

---
