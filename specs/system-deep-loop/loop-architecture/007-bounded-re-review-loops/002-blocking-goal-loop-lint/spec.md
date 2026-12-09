---
title: "Feature Specification: Blocking goal lint for uncapped review loops"
description: "The goal linter exits 1 when a goal's decisions or criteria repeat a review until zero P0 or P1 without a round cap and a no-progress exit, and the create-goal handoff stops on it."
trigger_phrases:
  - "blocking goal loop lint"
  - "uncapped review loop goal lint"
  - "loop_cap lint rule"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Blocking goal lint for uncapped review loops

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
| **Phase** | 2 of 9 |
| **Predecessor** | 001-research-five-fixes |
| **Successor** | 003-stable-finding-identity |
| **Handoff Criteria** | The lint suite passes and an uncapped loop goal exits 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the bounded re-review build.

**Scope Boundary**: The goal linter, its tests and docs, the create-goal workflow step and the acceptance-criteria template guidance. No change to check-goal.cjs.

**Dependencies**:
- The research verdict for Fix 2 in `../001-research-five-fixes/research/research.md` section 7

**Deliverables**:
- A blocking `loop_cap` rule in the goal linter
- A create-goal workflow step that stops on it
- The normative rule in the authoring standards
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The goal linter cannot reject anything: `main` printed its findings and returned 0 on every run. It also read only the Completion Criteria, while the audited "review again after each fix until 0 active P1" rule sat in decision D5. So a goal that ran one packet for 25 review rounds passed every check the create-goal workflow ran.

### Purpose
A goal that repeats a review until zero P0 or P1 must name a round cap and a no-progress exit before the create-goal handoff completes.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes --root <worktree 661>
goals_scanned=1
criteria=7
scored=7
rule4_violations=4
rule5_violations=0
...
exit=0
(no row names the uncapped D5 loop)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- A `loop_cap` rule over the durable Decisions and Completion Criteria sections
- Exit 1 when a `loop_cap` row exists; rules 4 and 5 stay advisory
- A blocking `step_loop_cap` in both create-goal workflow modes
- The rule in `references/authoring-standards.md` section 4, and the skill, README, scripts README, test README and playbook wording
- Conditional guidance in the acceptance-criteria template's fill comment

### Out of Scope
- check-goal.cjs: its five checks and its RESULT line stay as they are, so packets that pass it today still pass
- Fixing the one existing goal the census flags (`019-memory-decommission-branch-landing`): it is a completed packet outside this build

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` | Modify | Loop-cap rule, report rows, exit 1 |
| `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs` | Modify | Positive and negative loop cases, exit codes |
| `.skilled/commands/create/assets/create-goal-auto.yaml`, `create-goal-confirm.yaml` | Modify | Blocking lint step before handoff |
| `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md` | Modify | Normative review-loop rule |
| `sk-create-goal` `SKILL.md`, `README.md`, `scripts/README.md`, `scripts/tests/README.md`, playbook SCG-009 and index | Modify | Describe the blocking rule |
| `.skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl` | Modify | Fill guidance for review-loop rows |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The linter flags a line in the Decisions or Completion Criteria that pairs repeat wording with a zero P0 or P1 target, when the goal names no round cap or no no-progress exit. |
| REQ-002 | The linter exits 1 when any `loop_cap` row exists. Rule 4 and rule 5 rows alone leave it at 0, and a usage error still exits 2. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | An iteration count does not count as a round cap, quoted or backticked wording and the log are not read, and a cap or exit in another line of the same two sections counts. |
| REQ-004 | Both create-goal workflow modes stop before handoff on a `loop_cap` row. |
| REQ-005 | The authoring standards state the rule, and the acceptance-criteria template carries fill guidance for review-loop rows. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The audited D5 wording without its later cap exits 1 with `loop_cap ... missing round cap | no-progress exit`.
- **SC-002**: A whole-repo census flags only goals with a real uncapped loop.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | A paraphrase such as "latest pass is clean" escapes the pattern | Med | The authoring standard states the rule in words, so a reviewer applies it where the pattern misses |
| Risk | False positives block a legitimate goal | Med | Census over 1,289 goals before shipping. The one false positive found, "a /deep:review loop", was removed by dropping bare "loop" from the repeat words |
| Dependency | `goal-slice.cjs` durable-slice boundary | Low | Reused unchanged, the same import the rule 4 and 5 reader uses |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The census over 1,289 goals still completes in one run with no added file reads per goal.

### Security
- **NFR-S01**: The linter stays read-only: it writes no file.

### Reliability
- **NFR-R01**: The rule is deterministic: the same goal text gives the same rows and exit code.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a goal with no Decisions and no criteria yields no `loop_cap` row and exit 0.
- Broken frontmatter: the reader returns its error and no loop row, as the criteria reader does.
- Failure path: a `loop_cap` row exits 1 and names the line and the missing parts.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | One script, its test, two workflow files, six docs |
| Risk | 8/25 | A new blocking exit code on a script no CI calls |
| Research | 6/20 | Done in child 001 |
| **Total** | **22/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None open. The census decided the one wording question, bare "loop", during the build.
<!-- /ANCHOR:questions -->

---
