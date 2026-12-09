---
title: "Feature Specification: Review scope rules: describing-doc sweep and round records"
description: "A first review sweeps the docs that describe what the packet changed into scope and records why, and every review treats a packet doc's record of an earlier round as history."
trigger_phrases:
  - "describing doc sweep"
  - "round record exclusion"
  - "scope sweep review"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Review scope rules: describing-doc sweep and round records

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
| **Phase** | 5 of 9 |
| **Predecessor** | 004-bounded-re-review-mode |
| **Successor** | 006-finished-lineage-reap |
| **Handoff Criteria** | Spec-folder scope discovery ends with a recorded first-review sweep, and the iteration prompt carries the round-record rule |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the bounded re-review build.

**Scope Boundary**: Spec-folder scope discovery, the deep-review skill boundary, the iteration prompt and the scope-discovery playbook scenario. The scope file stays a plain list of paths.

**Dependencies**:
- Research section 8, which found that the scope rules belong in the workflow and need no resolver module
- Phase 004's re-review plan, which a later generation uses in place of the sweep

**Deliverables**:
- A describing-doc sweep step in the spec-folder resolve rule, recorded in `review/scope-sweep.md`
- A ROUND RECORDS section in the iteration prompt
- The skill boundary and playbook scenario updated to match
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Two scope gaps kept the audited review running. Its first scope file held 29 paths and missed the user guide and the terminal screen reference, which only entered scope in round 20 after a fix touched them; rounds 21 to 24 then found pre-redesign drift in both. And 46 of 102 raw active P0 and P1 rows were filed against the packet's own docs, many about earlier rounds' own write-ups, such as a round record saying round sixteen was still in the future.

### Purpose
A first review sees the docs that describe what changed, and no review files findings against a record of an earlier round.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
From the research audit of the chat UX review (read, not re-run here):
round 1 scope file: 29 paths, no USER-GUIDE.md, no terminal-screen.md
round 20 scope file: lines 83-84 add USER-GUIDE.md and terminal-screen.md
rounds 21-24: pre-redesign drift found in both
46 of 102 raw active P0/P1 rows: against the packet's own docs
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Step 7 of the spec-folder resolve rule: seed terms, generic-term drop, allowlisted search, a cap of 20 added files and the `scope-sweep.md` record
- First generation only: a re-review generation keeps its plan scope
- A ROUND RECORDS section in the iteration prompt, which every executor path renders
- The skill boundary sentence and the scope-discovery playbook scenario

### Out of Scope
- Excluding whole packet docs from later rounds: it would also hide a changed acceptance condition or a false completion claim
- Section-level exclusion in the scope file: the file is a plain list of paths, so that needs a contract change with no current caller
- A resolver module for the sweep: the research found the scope rules already live in workflow instructions

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/deep/assets/deep-review.yaml` | Modify | Sweep step in the spec-folder resolve rule |
| `.skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl` | Modify | ROUND RECORDS section |
| `.skilled/skills/system-deep-loop/deep-review/SKILL.md` | Modify | Boundary names the sweep; round history is the review packet's |
| `.skilled/skills/system-deep-loop/deep-review/manual-testing-playbook/initialization-and-state-setup/scope-discovery-and-dimension-ordering.md` | Modify | Scenario checks the sweep |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/review-scope-rules.vitest.ts` | Create | Wiring checks |
| `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Modify | Regenerated compiled contract |
| `.skilled/skills/system-deep-loop/runtime/tests/fixtures/golden-review-default/prompt-pack.md` | Modify | The new section inserted by hand, so the depth-mode guard still covers the rest |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | A first review of a spec folder adds the docs that describe what the packet changed, found from terms the packet docs name on an allowlisted doc surface, and records each term and added file. |
| REQ-002 | Every iteration is told that a packet doc's record of an earlier review round is not a finding target, while requirement text, acceptance conditions and completion claims stay in scope. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | The sweep runs on the first generation only, drops generic terms and adds at most 20 files. |
| REQ-004 | The skill boundary names the sweep as its one widening of scope. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Scope discovery for a spec folder writes `review/scope-sweep.md` before dispatch on a first review.
- **SC-002**: The rendered iteration prompt carries the ROUND RECORDS rule on every executor path.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | Generic terms pull in unrelated history | Med | Terms under 4 characters, common words and terms matching over 25 files are dropped, and added files cap at 20 |
| Risk | Exact identifiers miss prose that uses a synonym | Med | Visible labels are seeds too; the sweep narrows the gap, it does not close it |
| Risk | A reviewer reads the round rule as excluding real requirement drift | Low | The rule keeps acceptance conditions and completion claims in scope by name |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The sweep runs fixed-string searches on an allowlisted surface once per first review.

### Security
- **NFR-S01**: No new file write outside the review packet the run already owns.

### Reliability
- **NFR-R01**: The sweep records every term and added file, so the same packet gives a scope a reviewer can retrace.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- A re-review generation skips the sweep: its plan already names its scope.
- A term matching more than 25 files is recorded as dropped, not searched further.
- A packet with no seed terms adds nothing and still writes the record.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 5/25 | One resolve step, one prompt section, two doc lines |
| Risk | 6/25 | Wider first-round scope costs more per lineage |
| Research | 8/20 | Measured on the audited run's scope files |
| **Total** | **19/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None open. Whether the sweep would have produced the round 21 to 24 findings in round 1 is not provable from the archive, and the research says so.
<!-- /ANCHOR:questions -->

---
