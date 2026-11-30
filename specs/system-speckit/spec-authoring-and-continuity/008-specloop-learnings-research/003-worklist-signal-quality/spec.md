---
title: "Feature Specification: Phase 3: worklist-signal-quality"
description: "The decision worklist and the DECISION_CARRIED_BY rule flag many rows that are not real gaps: a Carried by cell naming a merged pull request, a commit or a file by its bare name, an ADR defined in plan.md, and records in git-ignored folders. The decision-record writer also places a new decision below an answer log. This phase widens the referent forms, lists tracked records only, caps the rule's details and fixes the writer."
trigger_phrases:
  - "worklist signal quality"
  - "phase 3 worklist signal quality"
  - "carried by referent forms"
  - "decision row below answer log"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: worklist-signal-quality

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-11-30 |
| **Branch** | `worktrees/622-worklist-signal-quality` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 3 |
| **Predecessor** | 002-decision-worklist |
| **Successor** | None |
| **Handoff Criteria** | Last phase, so nothing is handed on. The phase closes when the worklist run over tracked records in the primary checkout prints the same counts as the run in a clean worktree, and the advisor 008 record has all 95 decisions checked |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the parent packet's follow-up to its research recommendation 1. Phase 1 shipped the `DECISION_CARRIED_BY` rule and its helper. Phase 2 shipped the worklist over that helper, and PR #116 widened the helper's table reader so decisions written below an answer log were read again. A Fable high review of the result returned REQUESTED_CHANGES: most open rows are noise, not gaps. The operator chose to fix and widen the referent forms and to fix the writer that put decisions below an answer log.

**Scope Boundary**: the helper's referent forms and table reader, the worklist's record listing and helper call, the rule's detail cap, the writer's insert position, one decision record restructured so its decisions sit in one table, and the docs that state the accepted Carried by forms. Advisor paraphrase signals and silent skips of symlinked or unreadable folders are out.

**Dependencies**:
- The helper's verdicts and line protocol from phase 1 (`runtime/cli/rules/check-decision-carried-by-helper.mjs`)
- The worklist output contract from phase 2 (`runtime/cli/spec/decision-worklist.mjs`)

**Deliverables**:
- Writer, helper, worklist and rule changes with their tests, the restructured advisor 008 record, the reference, template, catalog and changelog updates
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The worklist over a clean worktree lists 454 open rows, and the Fable review found most of them are not gaps. A cell naming a merged pull request, a commit hash or a file by its bare name warns, an ADR defined in its packet's `plan.md` warns as unresolved, and the primary checkout lists 612 open rows at the same commit, 158 more, because it also reads records in git-ignored folders. The decision-record writer causes the table problem behind PR #116: it appends a new decision after the last table line in the anchor, which can be an answer log, so the helper needed a column-width guess to find it.

### Purpose
The worklist and the rule flag mostly real gaps, and the writer keeps every new decision inside the decision table.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Baseline before any change, commit `76238a36a17`. `$W` is the worklist script and `$H` the helper.

```text
$ node $W | grep -E "^(COUNT|CHECKED)"   # this worktree, no ignored folders
COUNT	unlinked	31
COUNT	unresolved	263
COUNT	no-referent	160
CHECKED	1570	240
$ (cd <primary checkout> && node $W | grep -E "^(COUNT|CHECKED)")   # same commit, with ignored folders
COUNT	unlinked	36
COUNT	unresolved	367
COUNT	no-referent	209
CHECKED	2042	299
$ node $H specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research | grep -v resolved
ROW	Q003	no-referent	PR #113, merged as 9244145bd13
CHECKED	3
$ node $W | awk -F"	" '$1=="ROW" && $5 ~ /^ADR-/' | wc -l
23
```

The worktree run took 6.85 seconds.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Make the writer insert a new decision after the last row of the table whose header has `Carried by`, and replace by id only inside that table.
- Move the advisor 008 record's decisions Q074 to Q095 into its decision table and its two answer logs out of the operator-decisions anchor, then drop the helper's column-width guess.
- Resolve `PR #N` and `#N` against local merge commits, a commit hash against the object store, a bare file name or path suffix against tracked files, and an ADR id in `plan.md` as well as `decision-record.md`.
- Make the worklist import the helper's check and list tracked and untracked-but-not-ignored records only, and cap the rule's details at 10 lines.
- State the accepted Carried by forms in the save workflow, the decision-record template, the rule reference, both catalog entries and the changelog.

### Out of Scope
- Advisor paraphrase signals for the worklist - the operator did not choose them.
- Silent skips of symlinked or unreadable folders - the operator did not choose them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts` | Modify | Insert and replace inside the Carried by table |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by-helper.mjs` | Modify | Drop the width guess, add referent forms, export a per-packet check |
| `.skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs` | Modify | Import the check, list records through git |
| `.skilled/skills/system-spec-kit/runtime/cli/rules/check-decision-carried-by.sh` | Modify | Cap details at 10 lines |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/decision-*.vitest.ts` | Modify | Failing tests first for each change |
| `specs/system-skilled-advisor/routing-and-scoring/008-command-surfacing-build/decision-record.md` | Modify | One decision table, answer logs after the anchor |
| `.skilled/skills/system-spec-kit/references/`, `templates/addons/decision-record.md.tmpl`, `feature-catalog/`, `README.md`, `changelog/`, `SKILL.md` | Modify | Accepted Carried by forms, release v2.17.0.0 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The writer inserts a new decision right after the last row of the Carried by table and replaces by id only inside it | A writer test with an answer log below the table finds the new row directly under the last decision row and the answer log unchanged |
| REQ-002 | No decision is hidden when the width guess goes | The helper's per-packet checked counts after the change are at least the counts before it for every tracked record, and the advisor 008 record checks 95 decisions |
| REQ-003 | The new referent forms resolve only when real | Rule tests show `PR #N` resolving with a merge commit and not without one, a hash resolving only in the object store, a bare name resolving only for exactly one tracked match and an ADR resolving in `plan.md` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | The worklist lists tracked and untracked-but-not-ignored records only and calls the helper in-process | A worklist test with a git-ignored record copy does not list it, and the primary checkout run prints the same counts as the worktree run |
| REQ-005 | The rule's details stay readable on a large record | A rule test with 12 warnings prints 10 detail lines and one line naming 2 more and the worklist command |
| REQ-006 | Every git call in the helper and worklist turns the file-system monitor off | `validator-git-fsmonitor.vitest.ts` passes |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The worklist over the worktree prints fewer open rows than the baseline 454, and the primary checkout's tracked-only run prints the same counts.
- **SC-002**: `validate.sh --strict` passes on this phase, phase 002, the parent and the advisor 008 packet.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | git on the path for merge commits, objects and tracked files | Without it the new forms do not resolve and the old verdicts stand | Every git call is guarded, so a missing git leaves the form unresolved, never an error |
| Risk | Dropping the width guess hides decisions in another record | High | Compare per-packet checked counts before and after over every tracked record |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

None. The operator chose "Fix + widen", "Yes, fix the writer" and a new child phase 003.
<!-- /ANCHOR:questions -->

---
