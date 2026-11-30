---
title: "Feature Specification: Research what system-spec-kit can learn from specloop"
description: "The spec kit had no ranked, evidence-cited answer to what it could take from specloop. The research is done; its first recommendation, a carriedBy referent rule and a decision worklist, is planned as two phase children."
trigger_phrases:
  - "specloop learnings research"
  - "research what system spec kit can learn"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Research what system-spec-kit can learn from specloop

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Draft |
| **Created** | 2026-11-30 |
| **Branch** | `main` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
specloop keeps a living product spec with checked links and a review loop, and the spec kit had no evidence-cited answer to which of its ideas would improve the kit and which would break it. Without that answer, any adoption would be picked by taste rather than by what the kit's validator, anchors and closure gate can carry.

### Purpose
A ranked list of what to adopt and what to reject, each row citing `file:line`, and the first recommendation planned as phase children of this packet.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
N/A: this packet is research; its output is `research/research.md`, not a change to a command. The behavior the follow-up changes is measured in `001-carried-by-rule/spec.md`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Research specloop's mechanisms against the kit's surfaces and rank what transfers, in `research/research.md`.
- Plan recommendation 1 as two phase children: the `carriedBy` referent rule, then the decision worklist.

### Out of Scope
- Recommendations 2 to 7 - each needs its own packet, and recommendation 5 needs a counter-case run first.
- Running specloop code - the clone was read as untrusted data only.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | Deep-research state, ten iterations and the synthesis |
| `001-carried-by-rule/` | Create | Phase 1 packet; its own spec names the files it changes |
| `002-decision-worklist/` | Create | Phase 2 packet, planned: a read-only decision worklist script plus the answer-log fix to the phase 1 helper |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The synthesis ranks adopt candidates with value, cost, landing spot and evidence tier, and lists rejected mechanisms with reasons. | `research/research.md` sections 11 and "Eliminated Alternatives" hold both tables. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | Recommendation 1 is planned as phase children of this packet. | `validate.sh --strict --recursive` on this folder ends `RESULT: PASSED` for the parent and both children. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `rg -c '^\| [1-7] \|' research/research.md` counts the seven ranked rows.
- **SC-002**: `001-carried-by-rule/` holds a filled spec, plan and tasks that pass strict validation.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The specloop clone in a session scratchpad | Citations into it stop resolving once the scratchpad is cleared | The synthesis names the upstream repository; packet-side citations stay repo-relative |
| Risk | One executor family ran all ten iterations | Med: the ranking is one model's judgment | Each phase measures its own claim before building, as phase 1's Measured Behavior does |
| Risk | Phase decomposition below the thresholds: `recommend-level.sh` printed Level 1 and `phase_score` 0 | Low: an extra folder level | The operator chose the child placement at setup, over a sibling packet |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- What can Skilled's system-spec-kit learn from specloop to improve itself, and what should it not adopt?

**Research Context:** a deep-research run is active for this topic. `research/research.md` remains the canonical synthesis; this note and any generated findings block here are abridged.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
**Deep-research findings (abridged from `research/research.md`, 10 iterations, stop reason maxIterationsReached):** adopt specloop's checks, not its state machine, and its concepts, not its UI. Ranked: (1) a decision worklist plus the first decision-record rule, checking each `carriedBy` referent; (2) symbol-level behavior-to-test links in acceptance-criteria Verification cells, with a derived current-state render; (3) a packet-level checked glossary; then a nearest-packet fallback, a spec-aware revision diff (untested counter-case), a rejected-options label and an explicit packet-listing command. Rejected: single-file JSON specs, in-document proposals and threads, the browser review queue, CWD routing authority, a decision status column, inventory on a lookup miss, and optimistic-versioning concurrency. Open: line-level landing designs for the top three.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, verification, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-carried-by-rule/ | Warn-tier `DECISION_CARRIED_BY` rule: each operator decision's Carried by cell must name a real task id, requirement id or packet doc | Complete |
| 2 | 002-decision-worklist/ | Read-only worklist of recorded operator decisions whose referent is unlinked or unresolved, built on phase 1's helper | Complete |
| 3 | 003-worklist-signal-quality/ | Worklist signal quality: wider Carried by referent forms, tracked records only, a capped rule detail list and a writer that keeps decisions in the decision table | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-carried-by-rule | 002-decision-worklist | The helper prints one `ROW` verdict line per operator decision and a `CHECKED` count | `node runtime/cli/rules/check-decision-carried-by-helper.mjs <fixture>` prints a `ROW` line per row and `CHECKED<TAB>N` |
| 002-decision-worklist | 003-worklist-signal-quality | The worklist prints one `ROW` line per open decision with a `COUNT` per verdict | `node runtime/cli/spec/decision-worklist.mjs` prints `COUNT` lines and a `CHECKED` total |
<!-- /ANCHOR:phase-map -->
