---
title: "Feature Specification: Phase 4: reference-routing-wiring"
description: "The seven rules phase 1 moved into skills sit in each skill's folder, but no router loads them. Wire each one into its owning skill's routing and docs, and drop the leftover rule framing."
trigger_phrases:
  - "reference routing wiring"
  - "phase 4 reference routing wiring"
  - "wire moved references into routing"
  - "orphan universal references"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: reference-routing-wiring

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
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 4 |
| **Predecessor** | 003-router-retirement |
| **Successor** | None |
| **Handoff Criteria** | Every moved reference is named by its owning skill's router or docs, and the hub gates pass |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the repo rule slimdown. Phase 1 moved the action rules into skills, and this phase makes those skills actually load them.

**Scope Boundary**: the routers, docs and moved references of sk-code, cli-external-orchestration, sk-git and sk-doc's sk-create-skill, plus their changelog entries. The three reply rules and Barter are out of scope.

**Dependencies**:
- Phase 1 moved the files, and phase 3 retired the router that used to name them.

**Deliverables**:
- Router load sets and doc links for the seven moved references.
- Reworded framing in the six references that still read as repo rules.
- Patch changelog entries for the four affected skills.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Phase 1 moved seven rules into skill folders, but no router or skill doc names them, so an agent reaches them only through `AGENTS.md` links. sk-code's own router-sync check flags its four as orphans.

### Purpose
Each moved reference loads with the intent its owning skill routes, and reads as a reference of that skill.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/sk-code/sk-code-skilled/assets/scripts/verify-router-sync.cjs
FAIL check 1b: every routable reference or asset doc is routed (4 problem(s))
  - orphan (routable doc no router names): shared/references/universal/evidence-and-proof.md
  - orphan (routable doc no router names): shared/references/universal/prevent-overengineering.md
  - orphan (routable doc no router names): shared/references/universal/root-cause-and-debugging.md
  - orphan (routable doc no router names): shared/references/universal/scope-discipline.md
router-sync: 4/5 checks passed
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add the four sk-code references to the IMPLEMENTATION, CODE_QUALITY, DEBUGGING and VERIFICATION load sets and to `SHARED_CONTROL_RESOURCES`.
- Load `blast-radius.md` with sk-git's FINISH intent, and `skill-hub-routing.md` with sk-create-skill's PARENT_HUB intent.
- Link `delegation-and-orchestration.md` from the CLI hub's `SKILL.md` and README, because that router holds only packet-qualified paths.
- Reword the "expands `AGENTS.md`" line and the "WHAT THIS RULE IS NOT" headings.
- Write patch changelog entries for the four skills.

### Out of Scope
- A new intent for destructive git actions - it would change sk-git's scoring for a gain FINISH already covers.
- The Barter repin - it follows this phase as its own change.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/sk-code/ROUTER.md`, `SKILL.md`, `README.md`, `shared/README.md` | Modify | Load sets, shared controls and listings |
| `.skilled/skills/sk-code/shared/references/universal/*.md` (four) | Modify | Framing line, heading, version |
| `.skilled/skills/cli-external-orchestration/SKILL.md`, `README.md`, `shared/references/delegation-and-orchestration.md` | Modify | ALWAYS rule, reference rows, framing |
| `.skilled/skills/sk-git/ROUTER.md`, `SKILL.md`, `README.md`, `references/blast-radius.md` | Modify | FINISH load set, rows, framing |
| `.skilled/skills/sk-doc/ROUTER.md`, `sk-create-skill/ROUTER.md`, `manual-testing-playbook/token-cost-baseline/max-load.md` | Modify | PARENT_HUB and full-inventory lists |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `verify-router-sync.cjs` prints `router-sync: 5/5 checks passed` with no orphan line |
| REQ-002 | `parent-skill-check.cjs` passes with 0 warnings on sk-code, cli-external-orchestration and sk-doc |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | sk-git's FINISH map and sk-create-skill's PARENT_HUB map name their moved reference |
| REQ-004 | No moved reference still says it expands `AGENTS.md` or carries a "WHAT THIS RULE IS NOT" heading |
| REQ-005 | Each affected skill has a patch changelog entry that passes the shape and voice gates |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: router-sync reports 5/5 where it reported 4/5.
- **SC-002**: the router, leaf-manifest and hub-check suites pass with 0 failures.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The commit hook's route re-mint | A stale compiled manifest blocks the commit | The hook re-mints and stages both manifests itself |
| Risk | Larger first-slice loads for four sk-code intents | Med | Each reference joins only the intent its workflow doc already links |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

N/A: this phase changes routing documents and runs no service.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a request matching no intent loads none of the moved references, as before.
- Maximum input: the sk-doc full-inventory scenario now expects `skill-hub-routing.md` in both of its lists.
- Failure path: an unregistered path in a hub map fails `parent-skill-check.cjs` before commit.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | Four skills, about 20 files, documents and router maps only |
| Risk | 8/25 | Routing load sets change, guarded by the hub and sync checks |
| Research | 4/20 | The orphan check named the gap |
| **Total** | **22/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->
