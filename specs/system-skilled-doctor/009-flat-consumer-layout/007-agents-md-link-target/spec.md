---
title: "Feature Specification: Phase 7: agents-md-link-target"
description: "The doctor's AGENTS.md check passes any linked runtime copy whose target file is named AGENTS.md, so a CLAUDE.md that links to another repository's AGENTS.md, or to one that does not exist, reports as correct. The check now passes a link only when it resolves to this repository's root document."
trigger_phrases:
  - "agents md link target"
  - "phase 7 agents md link target"
  - "agents md check symlink resolves"
  - "claude md link to another repository"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 7: agents-md-link-target

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 7 of 7 |
| **Predecessor** | 006-fresh-review-fixes |
| **Successor** | None |
| **Handoff Criteria** | The doctor test suite passes with the two new link cases, and no later phase depends on this one |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the flat consumer layout work. It runs in Skilled and fixes one doctor check that a review of Barter's setup scripts turned up while comparing how each tool judges a link.

**Scope Boundary**: the runtime-copy verdict in `agents-md-check.cjs` for a path that is a symbolic link, and its tests. Nothing else in the doctor changes.

**Dependencies**:
- None. Phase 6 is not a prerequisite.

**Deliverables**:
- A link verdict that compares where the link resolves with where the root document resolves
- Two failing-first test cases, one for a link into another repository and one for a dangling link
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
`agents-md-check.cjs` judges a linked runtime copy such as `CLAUDE.md` by the last segment of the link text: any link whose file name is `AGENTS.md` passes. A `CLAUDE.md` that links to another repository's `AGENTS.md`, or to an `AGENTS.md` that does not exist, therefore reports `PASS`, and the operator is told Claude loads the root document when it loads another file or nothing.

### Purpose
A linked runtime copy passes only when it resolves to the same file as the repository's root document, and every other link is a finding that says why.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
Three scratch repositories, each holding a copy of Skilled's `AGENTS.md`. `good` has `CLAUDE.md -> AGENTS.md`, `foreign` has `CLAUDE.md -> ../other/AGENTS.md` where `other/AGENTS.md` is a different file, and `dangling` has `CLAUDE.md -> ../nowhere/AGENTS.md`. The `CLAUDE.md` entry of row A10 from `agents-md-check.cjs --root <repo> --json`:

```text
== good
{"path":"CLAUDE.md","kind":"symlink","state":"PASS","detail":"links to AGENTS.md","lines":[]}
== foreign
{"path":"CLAUDE.md","kind":"symlink","state":"PASS","detail":"links to ../other/AGENTS.md","lines":[]}
== dangling
{"path":"CLAUDE.md","kind":"symlink","state":"PASS","detail":"links to ../nowhere/AGENTS.md","lines":[]}

$ node --test agents-md-check.test.cjs
ℹ tests 44
ℹ pass 44
ℹ fail 0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Pass a linked runtime copy only when its resolved path equals the resolved root document.
- Report a dangling link as a finding of kind `broken symlink`.
- Report a link that resolves to any other file as a finding of kind `symlink elsewhere`.
- Add one test per new finding, each failing on the unchanged checker.

### Out of Scope
- The `symlink where none belongs` verdict for a path the checklist expects absent - it already fires before the name test and stays as it is.
- `symlink-engine.cjs`, which judges whole links by resolved path already and keeps its deliberate exact-text match on unlink - a stricter rule there keeps links rather than deleting them.
- A doctor skill version bump and changelog - a release is a separate decision.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/agents-md-check.cjs` | Modify | The symbolic-link branch of the runtime-copy verdict compares resolved paths |
| `.skilled/commands/doctor/scripts/tests/agents-md-check.test.cjs` | Modify | A case for a link into another repository and a case for a dangling link |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A `CLAUDE.md` link that resolves to a different file named `AGENTS.md` is a finding. | In the `foreign` repository the A10 `CLAUDE.md` entry has state `FINDING` and kind `symlink elsewhere`. |
| REQ-002 | A dangling `CLAUDE.md` link is a finding. | In the `dangling` repository the entry has state `FINDING` and kind `broken symlink`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | A link that resolves to the root document still passes, whatever its text. | In the `good` repository the entry has state `PASS` and kind `symlink`, and `node --test agents-md-check.test.cjs` passes every earlier case. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: The two new cases fail on the unchanged checker with `PASS` where `FINDING` is expected, and pass after the change.
- **SC-002**: `node --test agents-md-check.test.cjs` reports 46 tests, 46 pass and 0 fail.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `fs.realpathSync` on the link and on the root document | A root document that is missing cannot be resolved | Treat a root document that fails to resolve as no match, so the link is a finding rather than a crash |
| Risk | A consumer whose `CLAUDE.md` links through a chain, such as a project link into a framework checkout, now gets a different verdict | Med | Both sides are resolved fully, so a chain that ends at the same file still passes. A chain that ends elsewhere was always loading another file |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None.
<!-- /ANCHOR:questions -->

---

