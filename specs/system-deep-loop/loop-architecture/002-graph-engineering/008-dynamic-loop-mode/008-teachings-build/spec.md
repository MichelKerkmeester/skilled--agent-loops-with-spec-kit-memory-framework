---
title: "Feature Specification: Phase 8: teachings-build"
description: "Build the five adopt-now teachings from the graph-teachings research into the loop contract, the /deep:loop workflow and the loop runner."
trigger_phrases:
  - "teachings build"
  - "phase 8 teachings build"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 8: teachings-build

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 8 of 8 |
| **Predecessor** | 007-graph-teachings-research |
| **Successor** | None |
| **Handoff Criteria** | Every adopt-now item is built with its proof passing or logged as blocked, and the four gates pass |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the Build the adopt-now teachings from the graph-engineering research specification.

**Scope Boundary**: The five adopt-now items in `../007-graph-teachings-research/implementation-summary.md` (the build sheet), plus one stale playbook scenario found failing at baseline. Adopt-later and reject items stay out.

**Dependencies**:
- The final ranking from 007-graph-teachings-research, written by the Opus high pass.
- DeepSeek V4.1 Flash max through cli-opencode's opencode-go route, with cli-mistral-vibe as the fallback.

**Deliverables**:
- The verify rule, counts rule, one shape rule, `--diff-read` removal and child-loop sentence, each with its proof command passing.
- A hub patch bump with a changelog line per item.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The live trials showed the loop could close a fix row as `verified` while the work was not done, because the verify cell was a test suite that passes either way. The workflow also wrote a missing findings count as 0, the shape rules carried five branches the readiness check never needed, and `--diff-read` is written but never read.

### Purpose
The loop refuses to verify unmet work, never invents a zero count and carries less code, with every gate still green.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ grep -c 'must exit nonzero when the evidence bar is unmet' references/loop-contract.md
0
$ grep -c 'git diff --check' references/loop-contract.md
1
$ grep -c 'Use 0 for each count that is absent' .skilled/commands/deep/assets/deep-loop.yaml
1
$ grep -c 'does not allow after edges' scripts/loop.cjs
1
$ grep -c -e diff-read -e diff_read -e diffRead (runner, YAML, contract, tests)
deep-loop.yaml:1  loop-contract.md:2  loop.cjs:4  loop.test.cjs:3
$ grep -c 'make that cycle a child loop' references/loop-contract.md
0
$ wc -l scripts/loop.cjs references/loop-contract.md deep-loop.yaml
882 / 122 / 74
$ node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/
pass 51, fail 0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Add the verify rule to the loop contract and the drafting step, and replace `git diff --check` in the rotation example.
- Rewrite the workflow's `finding_counts` line so a missing required count records a `failed` row instead of 0.
- Replace the five shape-agreement branches in `loop.cjs` with one two-branch rule.
- Delete the unread `--diff-read` flag from the runner, workflow, contract and tests.
- Add the child-loop sentence to the contract.

### Out of Scope
- The nine adopt-later items, such as `next` printing `reason` - no real loop failed for want of them.
- The fourteen rejected items, such as leases, budgets and an event-sourced ledger - each prevents no observed failure or adds a runtime.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Modify | Verify rule, shape sentence, `--diff-read` removal, child-loop sentence |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Modify | Verify drafting line, counts rule, `--diff-read` removal |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Modify | One shape rule, `--diff-read` removal |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Modify | Shape tests and `--diff-read` expectations |
| `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md` | Modify | Add the counts the runner now requires |
| system-deep-loop hub version files and `changelog/v2.3.0.1.md` | Modify/Create | Patch bump with one line per item |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The contract requires a verify that exits nonzero when the evidence bar is unmet | `grep -c 'must exit nonzero when the evidence bar is unmet'` on the contract prints 1 and `grep -c 'git diff --check'` prints 0 |
| REQ-002 | The workflow never records a missing required count as 0 | `grep -c 'Use 0 for each count that is absent'` on `deep-loop.yaml` prints 0 and `grep -c 'never as 0'` prints 1 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | One shape rule replaces the five branches | `grep -c 'does not allow after edges'` on `loop.cjs` prints 0 and the runner suite passes |
| REQ-004 | `--diff-read` is gone | grep for `diff-read`, `diff_read` and `diffRead` over the four files prints nothing, and the run-2 trial `status` still prints `"stop":"capped"` |
| REQ-005 | The contract names the child-loop pattern | `grep -c 'make that cycle a child loop'` on the contract prints 1 |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: Each REQ proof command prints its expected value.
- **SC-002**: The runner suite, the goal-lint suite, `parent-skill-check.cjs` and the four loop-mode playbook scripts all exit 0 after the last item.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | DeepSeek V4.1 Flash max on opencode-go | An item cannot be built | Fall back to cli-mistral-vibe, then log the item as blocked |
| Risk | Items 1, 3, 4 and 5 edit the same contract and items 3 and 4 the same runner | Med | Build one item at a time, read each diff and rerun every gate before the next |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None. The build runs unattended, and each open choice takes the recommended option and is logged in `goal.md`.
<!-- /ANCHOR:questions -->

---


