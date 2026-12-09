---
title: "Feature Specification: Bound review-until-clean loops: build the five fixes and four gaps the research found"
description: "Builds the five fixes and four gaps the bounded re-review research found, so a review-until-clean loop is capped, scoped, reaped and authored safely."
trigger_phrases:
  - "bounded re review loops parent phase parent spec"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops"
    last_updated_at: "2026-12-09T16:10:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Built and committed all nine phases; every child Complete and strict-valid"
    next_safe_action: "Operator decides whether to push branch worktrees/666-bounded-re-review-build"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-bounded-re-review-loops-parent"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->
<!-- CONTENT DISCIPLINE: PHASE PARENT
  FORBIDDEN content (do NOT author at phase-parent level):
    - merge/migration/consolidation narratives (consolidate*, merged from, renamed from, collapsed, X→Y, reorganization history)
    - migrated from, ported from, originally in
    - heavy docs: plan.md, tasks.md, decision-record.md, implementation-summary.md — these belong in child phase folders only
  REQUIRED content (MUST author at phase-parent level):
    - Root purpose: what problem does this entire phased decomposition solve?
    - Sub-phase list: which child phase folders exist and what each one does
    - What needs done: the high-level outcome the phases work toward
-->

# Feature Specification: Bound review-until-clean loops: build the five fixes and four gaps the research found

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/666-bounded-re-review-build` |
| **Predecessor** | `006-sk-code-and-readme-alignment` |
| **Successor** | None |
| **Handoff Criteria** | Every build child validates strict, the deep-loop runtime suite and typecheck pass, and the goal lint tests pass |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A `/deep:review` remediation loop on the chat UX packet ran 25 rounds without reaching 0 active P0 and 0 active P1. Nothing in the deep-loop stack caps review generations, the goal linter cannot reject an uncapped "review until clean" rule, later rounds review the packet's own round records, a finished reviewer lineage that hangs is killed by hand and its findings are marked untrusted, and the single-executor dispatch path lets a child stop at Gate 3 and write nothing. The research in `001-research-five-fixes/research/research.md` checked five proposed fixes and found all of them worth building in adapted form, plus four gaps.

### Purpose
A review-until-clean loop is either refused at authoring time or runs as a capped, typed workflow that scopes each round to what changed, reaps finished lineages safely and stops with a named outcome instead of running on.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
N/A: a phase parent changes no behavior. Each build child measures the behavior it changes in its own spec.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Fix 2: a blocking goal-lint rule against an uncapped review-until-clean loop, read across the Decisions and Completion Criteria sections.
- Gap: stable finding identity, so repeated rows of one finding count once.
- Fix 1: a bounded re-review mode for `/deep:review` with a generation cap, delta scope, a stall stop and typed stop reasons, run through the workflow rather than the bare fan-out runner.
- Fix 3: scope rules that keep volatile round records out of review and sweep describing docs in round 1.
- Fix 4: the fan-out runner reaps a lineage that finished legally but did not exit.
- Fix 5: one-place wording that descriptive doc drift is P2.
- Gap: the single-executor dispatch path carries the child-dispatch preamble.
- Gap: review archive retention that keeps reports, registries and state and expires bulky baselines.

### Out of Scope
- Resuming or finishing the audited chat UX review in worktree 661.
- Changing the deep-research loop beyond what the shared dispatch path needs.
- Measuring the generation cap against past runs. The cap ships as 3 with an explicit override, as the research recommends.

### Files to Change
Files each phase changes, for the audit trail. Per-phase detail lives in each child plan.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` and its tests, references and template | Modify | 002 | Blocking loop-cap rule |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs` and synthesis code | Modify | 003 | Stable finding identity |
| `.skilled/commands/deep/review.md`, `deep-review.yaml`, `workflow-steps.cjs`, `convergence.cjs`, lifecycle taxonomy and ledger schema | Modify | 004 | Bounded re-review mode |
| `.skilled/commands/deep/assets/deep-review.yaml`, `deep-review/SKILL.md` | Modify | 005 | Scope rules |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` and its tests | Modify | 006 | Finished-lineage reap |
| `sk-code-review/references/review-core.md`, deep-review severity table and prompt pack | Modify | 007 | Doc-drift severity wording |
| `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs` and its tests | Modify | 008 | Child-dispatch preamble |
| `.skilled/commands/deep/assets/deep-review.yaml` restart archive step | Modify | 009 | Archive retention |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-research-five-fixes/ | Research verdicts on the five fixes and the gaps they miss | Complete |
| 2 | 002-blocking-goal-loop-lint/ | Blocking goal-lint rule for uncapped review loops | Complete |
| 3 | 003-stable-finding-identity/ | Stable finding identity across rows and rounds | Complete |
| 4 | 004-bounded-re-review-mode/ | Bounded re-review mode with cap, delta scope and stall stop | Complete |
| 5 | 005-review-scope-rules/ | Round-record exclusion and round-1 describing-doc sweep | Complete |
| 6 | 006-finished-lineage-reap/ | Reap a legally finished lineage that does not exit | Complete |
| 7 | 007-doc-drift-severity-rule/ | Descriptive doc drift is P2, stated once | Complete |
| 8 | 008-dispatch-gate-preamble/ | Child-dispatch preamble on the single-executor path | Complete |
| 9 | 009-review-archive-retention/ | Review archive retention | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-research-five-fixes | 002-blocking-goal-loop-lint | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 002-blocking-goal-loop-lint | 003-stable-finding-identity | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 003-stable-finding-identity | 004-bounded-re-review-mode | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 004-bounded-re-review-mode | 005-review-scope-rules | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 005-review-scope-rules | 006-finished-lineage-reap | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 006-finished-lineage-reap | 007-doc-drift-severity-rule | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 007-doc-drift-severity-rule | 008-dispatch-gate-preamble | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
| 008-dispatch-gate-preamble | 009-review-archive-retention | Prior child Complete and strict-valid | `validate.sh <child> --strict` reports `RESULT: PASSED` |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- Where round-by-round history should live once it leaves the reviewed packet docs. Phase 005 decides it.
- Whether the tree snapshot for delta scope is a content-hash manifest or a WIP commit. The research leans to a content-hash manifest. Phase 004 decides it.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Research**: See `001-research-five-fixes/research/research.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer

---

<!-- ANCHOR:requirements -->
## 5. REQUIREMENTS

- Each build child ships behind tests that fail before the change and pass after it.
- The operator's redirect of 2026-12-09, "Implement that research and all it includes fully", covers all eight build children. Operator answers for this build are recorded in `001-research-five-fixes/decision-record.md`, because a phase parent carries no decision record.
<!-- /ANCHOR:requirements -->
