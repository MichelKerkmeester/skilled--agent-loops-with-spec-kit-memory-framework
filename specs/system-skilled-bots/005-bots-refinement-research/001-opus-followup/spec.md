---
title: "Feature Specification: Phase 1: Opus follow-up research"
description: "Five Opus medium research iterations that close the open questions the 30-iteration bots fan-out left, check four lineage-only observations in code and read the schedule and status result paths it never examined."
trigger_phrases:
  - "opus followup"
  - "bots research opus follow-up"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: Opus follow-up research

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 2 |
| **Predecessor** | None |
| **Successor** | 002-tui-ux-followup |
| **Handoff Criteria** | `research/research.md` answers or narrows each focus item and the packet passes strict validation |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the bots refinement research. It extends the parent's 30-iteration fan-out with five more iterations on one executor. The `/deep:research` workflow refuses `--extend` on a fan-out run, so this child holds the extension as its own run. The operator chose this child over the phase-definitions threshold rule.

**Scope Boundary**: read-only research over `system-skilled-bots`, its commands and its screen. No bots code changes.

**Dependencies**:
- The parent synthesis `../research/research.md`, read as prior state.
- The `claude` binary running `claude-opus-5-5` at medium effort.

**Deliverables**:
- `research/research.md` in this child, with each focus item answered, narrowed or marked unresolved.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The parent run left five open questions, four observations that rest only on one lineage's reading (O1, O2, O6, O7), and two command result paths, `/bots:schedule` and `/bots:status`, that no lineage read end to end. Until those are checked, the ranked list may miss a defect or carry a false one.

### Purpose
Each focus item ends confirmed in code, refuted in code or marked unresolved with what would settle it.
### Research Findings
<!-- BEGIN GENERATED: deep-research/spec-findings -->
Source of truth: `research/research.md`. Five iterations, stop reason maxIterationsReached, 5 of 5 questions answered.

- R15: a bot's `onFailure` channel hears only failure 1 of a fatigue streak and nothing when the bot is switched off. Tell the targets on the run that trips the threshold.
- R16: `/bots:run` maps a remember "forget" or a chat search to a plain fact or message. Refuse the unmodelled forms and name the CLI form.
- R14: `/bots:schedule` success drops a preview's fire times and a non-bot job's install output. Add an output field, in the R3 pass.
- R17: `bots status` shows nothing for a failing intake job. Add one install-state note per non-ok intake check.
- R18: the quarantine resend procedure lives only in a 001 ADR. Copy it into the user guide.
- R19: the needs-you row hides the notice delivery state. Join it on the run id.
- Prior R1 to R4 stand; R5 is narrowed; O1, O2 and O6 confirmed and promoted; O7 stays an observation.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: research only. The parent synthesis lists the five open questions in section 12 and the observations in section 11.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Answer the parent's open questions 1 to 5 from code.
- Check observations O1, O2, O6 and O7 against the cited code.
- Read the `/bots:schedule` and `/bots:status` result paths end to end, as R3 did for `/bots:run`.
- Challenge the parent's R1 to R5 for a missed guard that would refute them.

### Out of Scope
- Changing bots code - this packet only researches.
- Reopening decisions the parent recorded as held - the parent's section 13 keeps them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `001-opus-followup/research/` | Create | The five-iteration run and its synthesis |
| `../spec.md` | Modify | Phase map row for this child |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Run five iterations through `/deep:research` on `cli-claude-code` with `claude-opus-5-5` at medium effort | `ls research/iterations/iteration-*.md \| wc -l` prints 5 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | Give every focus item a verdict with `path:line` evidence | `research/research.md` names each of the 11 items with confirmed, refuted or unresolved |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `validate.sh <this folder> --strict` prints `RESULT: PASSED`.
- **SC-002**: The parent's ranked list either stands or changes on cited evidence from this run.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The `claude` CLI and its Opus quota | The run cannot start | Stop and report; do not swap the executor |
| Risk | Iterations repeat the parent's ground | Low | The topic names the exact focus items and points at the parent synthesis as prior state |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Deep research topic: follow-up to the 30-iteration bots refinement research, covering the parent's open questions 1 to 5, observations O1, O2, O6 and O7, and a challenge of R1 to R5.

### Research Context
Deep research is active for this topic. `research/research.md` in this folder stays the canonical record.
<!-- /ANCHOR:questions -->

---
