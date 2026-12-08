---
title: "Feature Specification: Phase 4: alignment-remediation"
description: "The v1.3.1.0 re-pin stage copies a link but not the in-tree folder it points to, so a stage can end BLOCKED where the live re-pin passes. This phase fixes that regression, closes the other alignment findings on the flat-layout change and folds the work into the open v4.3.0.0 release notes."
trigger_phrases:
  - "alignment remediation"
  - "phase 4 alignment remediation"
  - "repin stage link target"
  - "stage dangling link blocked"
  - "flat layout v4.3.0.0 notes"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: alignment-remediation

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 4 |
| **Predecessor** | 002-docs-and-release |
| **Successor** | None |
| **Handoff Criteria** | The overlay engine suite passes with the new stage-versus-live tests, `/local-skilled-alignment --recheck` reports the findings resolved and the v4.3.0.0 notes name system-skilled-doctor |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the Flat consumer layout: re-pin stage allow-list and declarative leave-out specification. It follows phase 2 and does not wait on phase 3.

**Scope Boundary**: The findings of the `/local-skilled-alignment` run on range `5ec391aedd6..caa6504e33f` and the `/local-doc-alignment overlay-layout` run, plus the fold of the engine work into `.skilled/changelog/skilled/v4.3.0.0.md`.

**Dependencies**:
- The alignment run folder `~/.local/state/local-skilled-alignment/Skilled/20261208T153503Z`, whose `findings.json` this phase works from.

**Deliverables**:
- The stage fix with stage-versus-live tests, the sibling `repin-runs/` test, narrowed stage wording, a v1.3.1.1 skill changelog and the v4.3.0.0 System Skilled Doctor section.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Since v1.3.1.0, `stageSelection` copies only the top-level entries a re-pin names, and `copyTreeForStage` copies every link as a link. A link inside a copied entry that points at a top-level folder nothing names, a layout link or an ordinary project link, therefore dangles in the stage. When an overlay writes through that link, the stage ends `RESULT: BLOCKED` with a false `upstream-moved` or `refused ... does not exist` line, while the live re-pin passes and the engine before v1.3.1.0 staged the same tree clean.

### Purpose
A stage of any tree the engine accepts ends the way the live re-pin ends, and the docs and release notes describe what the stage actually copies.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node --test --test-name-pattern=REPRO repro.test.cjs   (createRepinFixture plus project-docs/keep.md, layout link docs -> project-docs, file overlay destination docs/tool.md; engine at caa6504e33f)
STAGE code=1
blocked tool: upstream-moved docs/tool.md
blocked layout: refused docs links to project-docs, which does not exist, and overlay tool writes under it
RESULT: BLOCKED
LIVE code=0
RESULT: PASSED

$ node --test --test-name-pattern=REPRO repro-old.test.cjs   (same fixture, engine at 5ec391aedd6)
STAGE code=0
RESULT: STAGED
LIVE code=0
RESULT: PASSED
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Make the stage copy take, whole, the top-level entry that any copied link resolves to inside the tree, and add stage-versus-live tests for a layout link and for an ordinary project link.
- Add an assertion that a sibling overlay folder's `repin-runs/` record never reaches the stage.
- Narrow the stage wording in `overlays.md`, `overlay.md` and the v1.3.1.0 changelog, which say the stage never copies project folders.
- Ship the fix as system-skilled-doctor v1.3.1.1 and add a System Skilled Doctor section, a glance row, the skill changelog names and the 009 spec folder to the open v4.3.0.0 notes.
- Fix the drift `/local-doc-alignment overlay-layout` found in the overlay route, its presentation contract, two relayout playbooks, the README claim about a documentation-only README and the two scenario ranges.
- Decide the playbook gap and the routing-probe gap with evidence.

### Out of Scope
- The advisor routing of repository-root re-pin requests. The critic showed the misroute without any flat-layout wording, and the range touched no routing input, so it predates this work.
- The ai-speckit side of the flat-layout migration, which its own packet in ai-speckit tracks.
- A new manual playbook scenario for the repository-root stage. The four automated stage tests cover the behavior, and a scenario adds a numbered `SKD-015` file, its index rows and both scenario ranges. It is named in the close-out as a follow-up.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | `copyTreeForStage` copies the in-tree target of each copied link |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | Modify | Stage-versus-live link tests and the sibling `repin-runs/` assertion |
| `.skilled/skills/system-skilled-doctor/references/overlays.md`, `.skilled/commands/doctor/overlay.md` | Modify | Narrowed stage wording |
| `.skilled/skills/system-skilled-doctor/SKILL.md`, `changelog/v1.3.1.0.md`, `changelog/v1.3.1.1.md` | Modify, Create | Version 1.3.1.1 and its changelog, narrowed 1.3.1.0 claim |
| `.skilled/changelog/skilled/v4.3.0.0.md` | Modify | System Skilled Doctor section, glance rows, changelog names, spec folder |
| `.skilled/commands/doctor/assets/doctor-overlay-{apply.yaml,repin.yaml,presentation.txt}` | Modify | Regeneration reason, relayout refusal causes, the backup-step re-pin failure, the STALE-only report |
| `.skilled/skills/system-skilled-doctor/README.md`, `manual-testing-playbook/doctor-commands/README.md`, `manual-testing-playbook/overlays/{relayout-moves-sources,sibling-folder-relayout}.md` | Modify | Scenario range to `SKD-014`, the relayout output lines the engine prints |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A stage of a tree whose layout link points at an unnamed top-level folder ends as the live re-pin ends | The new repin test stages that tree, asserts `RESULT: STAGED` and exit 0, and the live run passes. The same test fails against the engine at `caa6504e33f` |
| REQ-002 | A stage of a tree whose ordinary project link points at an unnamed top-level folder ends as the live re-pin ends | The second new repin test does the same with `.skilled/skills/mine -> ../../proj-skills/mine` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | A sibling overlay folder's `repin-runs/` record is never staged | The sibling stage test asserts it, and a mutant engine with the exclusion disabled fails that test |
| REQ-004 | No doc says the stage never copies a project folder | `rg -n "never copies the project|none of its \`.git\` or project folders" .skilled` prints nothing |
| REQ-005 | The open root release notes name the doctor work | `check-release-coverage.cjs` on the alignment scope prints no `MISSING` line |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` reports 0 failures with the new tests counted.
- **SC-002**: `/local-skilled-alignment --recheck` on the run folder reports every in-scope finding resolved.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Barter pins Skilled by commit | A Barter re-pin to the v1.3.1.0 commit still has the regression | The v1.3.1.1 notes name the fix, and the Barter migration pins a commit that holds it |
| Risk | A link into a large project folder now copies that folder whole | Med | Only a link the copy already took pulls in its target, which is what the engine before v1.3.1.0 staged anyway. The test asserts an unrelated project folder stays out |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Which version ships the fix? Decision: v1.3.1.1, the changelog contract's build bump for a same-day fix on a published version, since v1.3.1.0 is on `origin/main`.
- Where do the root notes go? Decision: the open v4.3.0.0 notes, not a new v4.2.1.0 file (operator, 2026-12-08: "Fold into v4.3.0.0").
- Does the playbook gap block this phase? Decision: no. The stage contract has four automated tests, so the scenario is a follow-up, not a fix.
- Does the routing-probe gap belong here? Decision: no. The critic reproduced the misroute without any flat-layout wording, and the range touched no routing input.
<!-- /ANCHOR:questions -->

---
