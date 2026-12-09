---
title: "Feature Specification: Phase 3: overlay-docs"
description: "The engine's --guard and pre-commit entry points appear in no doctor routing surface, and the reference spells one as guard. A doc block in the engine sits above the wrong function, and 004-alignment-remediation's summary names six of its eight needs-review items."
trigger_phrases:
  - "overlay docs"
  - "phase 3 overlay docs"
  - "guard pre-commit entry points docs"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: overlay-docs

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 4 |
| **Predecessor** | 002-capture-guard-and-validators |
| **Successor** | 004-open-items |
| **Handoff Criteria** | The new contract test failed before the doc edit and passes after, each edited doc validates with 0 issues, and the overlay suite prints `fail 0` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the review remediation for the overlay-engine deep review.

**Scope Boundary**: Findings R7-P2-001, R8-P2-001 and R2-P2-001 of `../../004-alignment-remediation/review/review-report.md`: the doctor docs that name the engine's entry points, one doc block in the engine, and `004-alignment-remediation`'s implementation summary.

**Dependencies**:
- Phase 2 is merged first, because both phases edit `references/overlays.md` and `overlay-engine.cjs`.

**Deliverables**:
- The router, the skill README and the reference name `--guard` and `pre-commit`, the `auditVendoredTree` doc block sits on its function, and `004-alignment-remediation`'s summary names all nine alignment ids.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The engine's `--guard <path>` and `pre-commit` entry points, its only write-time gate, are named in `references/overlays.md` alone. The `/doctor:overlay` router and the skill README never mention them, and `overlays.md:51` lists the first as `guard`, which the engine does not accept. In the engine, the doc block for `auditVendoredTree` (`overlay-engine.cjs:8416-8426`) sits above `unownedVendoredJudge`, so that helper reads as documented twice and the function that decides `AUDIT skipped` has no doc. `004-alignment-remediation`'s summary reports `needs_review=8` and names six ids.

### Purpose
A reader who starts at the router or the README learns the hook entry points exist, under the names the engine accepts, and every doc block and evidence row says what it points at.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rg -c -e "--guard" -e "pre-commit" .skilled/commands/doctor/overlay.md .skilled/skills/system-skilled-doctor/README.md; echo "exit=$?"
exit=1

$ rg -n -o '`status`, `apply`, `guard` and `pre-commit`' .skilled/skills/system-skilled-doctor/references/overlays.md
51:`status`, `apply`, `guard` and `pre-commit`

$ awk 'NR>=8414 && NR<=8436 && (/^\/\*\*/ || /^function / || /@returns/)' .skilled/commands/doctor/scripts/overlay-engine.cjs   (with line numbers)
8416: /**
8423:  * @returns {{isAvailable: boolean, findings: {kind: string, path: string}[]}}
8427: /**
8432:  * @returns {{settings: object, isJudged: (key: string) => boolean}}
8434: function unownedVendoredJudge(ctx, manifest) {
8478: function auditVendoredTree(ctx, manifest) {   (line 8477 above it is blank)

$ rg -n -o -e "B-2" -e "D-2" -e "needs_review=8" specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md
109:needs_review=8
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add one sentence under the `/doctor:overlay` argument table that names `--guard <path>` and `pre-commit` as engine entry points a git hook runs, and points at `references/overlays.md`.
- Name the same two entry points in the README's `/doctor:overlay` row, and change `guard` to `--guard` at `overlays.md:51`.
- Add a contract test that the router names both entry points.
- Move the `auditVendoredTree` doc block from above `unownedVendoredJudge` to above `auditVendoredTree`.
- Name B-2, D-2 and BAT-01 with their dispositions on the recheck row of `004-alignment-remediation`'s summary, so all nine alignment ids are named.

### Out of Scope
- New `_routes.yaml` routes for the two entry points. `doctor-overlay-contract.test.cjs:97` pins the overlay routes to `status`, `apply` and `repin`, and each route needs a workflow. A hook entry point has no workflow to route to.
- Building B-2's playbook scenario or fixing D-2's routing. `004-open-items` owns both. This phase only names their dispositions in `004-alignment-remediation`'s summary.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/overlay.md` | Modify | One sentence naming the hook entry points. Both runtime copies are symlinks to it |
| `.skilled/skills/system-skilled-doctor/README.md` | Modify | The `/doctor:overlay` row names them |
| `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modify | `guard` becomes `--guard` at `:51` |
| `.skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` | Modify | The router names both entry points |
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | The `auditVendoredTree` doc block moves to its function |
| `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md` | Modify | The recheck row names all nine ids |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The router names both hook entry points | The new contract test asserts `overlay.md` holds `` `--guard <path>` `` and `` `pre-commit` ``. It fails before the edit and passes after |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | The README and the reference use the engine's spelling | `rg -n -e "--guard" -e "pre-commit" .skilled/skills/system-skilled-doctor/README.md` prints the overlay row, and line 51 of `references/overlays.md` lists `--guard`, not `guard` |
| REQ-003 | Each doc block sits on the function it describes | The line above `function auditVendoredTree` is ` */` of the block whose `@returns` names `isAvailable`, and only one block sits above `function unownedVendoredJudge` |
| REQ-004 | `004-alignment-remediation`'s summary names every alignment id | `rg -c -e A-1 -e X-1 -e A-2 -e B-1 -e B-2 -e C-1 -e D-1 -e D-2 -e BAT-01` finds each of the nine ids on the recheck row |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 598`, `fail 0`.
- **SC-002**: `python3 .skilled/skills/sk-doc/scripts/validate_document.py` prints `Total issues: 0` for `overlay.md`, the README and `overlays.md`, and `validate.sh --strict` passes `004-alignment-remediation`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The contract test pins the router's headings, target rows and no code fences | A new block in `overlay.md` could break it | Add one plain sentence, no heading and no fence, and run the contract test |
| Risk | Editing `004-alignment-remediation`'s summary changes its derived metadata | Med | Run `repair-derived.cjs --folder` on it, then `validate.sh --strict` |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Which of the nine ids did the recheck resolve? Inference: BAT-01, the release-coverage battery leg, since `004-alignment-remediation`'s coverage check now prints `missing=0`. T008 confirms it from the run folder before the row is written, and names all three unnamed ids either way.
<!-- /ANCHOR:questions -->

---
