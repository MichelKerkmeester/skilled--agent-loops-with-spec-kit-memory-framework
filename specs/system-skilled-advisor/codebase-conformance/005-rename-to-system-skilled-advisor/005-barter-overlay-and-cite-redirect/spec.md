---
title: "Feature Specification: Phase 5: barter-overlay-and-cite-redirect"
description: "Two things outside the rename branch's main work still point at the old root: the Barter overlay manifest in the gitignored linked project, and old citations in frozen docs that no redirect row maps to the new root. This phase fixes both."
trigger_phrases:
  - "barter overlay and cite redirect"
  - "phase 5 barter overlay and cite redirect"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: barter-overlay-and-cite-redirect

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
| ------- | ------- |
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | In Progress |
| **Created** | 2026-11-29 |
| **Branch** | Set by decision D-002 in `../decision-record.md`; phases 001 to 004 share one branch |
| **Parent Spec** | ../spec.md |
| **Phase** | 5 of 5 |
| **Predecessor** | ../004-rebuilds-and-runtime-verification/spec.md |
| **Successor** | None |
| **Handoff Criteria** | The redirect row exists, the overlay manifest names the new root and `/doctor:overlay status` reports the overlays in place |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the Rename the skill system-skill-advisor to system-skilled-advisor specification.

**Scope Boundary**: Two files: `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` in this repository and `barter/ai-speckit/overlays/overlay-manifest.json` in the gitignored linked checkout, plus one repin of that project.

**Dependencies**:
- A commit that contains the rename exists
- For the Barter steps, that commit is on `main`
- Access to the `barter/` checkout

**Deliverables**:
- One redirect row from `.skilled/skills/system-skill-advisor/` to `.skilled/skills/system-skilled-advisor/`
- An overlay manifest with no old-root line
- `scratch/repin.txt` with the repin's path list and run id
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Frozen docs under `specs/` keep citing `.skilled/skills/system-skill-advisor/...` on purpose, and none of the 43 redirect rows that mention the old id maps the live root, so those citations stop resolving after the move. The Barter overlay manifest has 23 lines on the old root with `strictWrites: true`, so its next repin or apply would fail or write to a path that no longer exists upstream.

### Purpose
After this phase old citations in frozen docs resolve through one redirect row, and the Barter project is pinned to a commit with the rename and carries its overlays.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -c system-skill-advisor barter/ai-speckit/overlays/overlay-manifest.json
23
$ jq '[.rules[] | select((.from|tostring|test("system-skill-advisor")) or (.to|tostring|test("system-skill-advisor")))] | length' .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json
43
$ jq '[.rules[] | select(.from==".skilled/skills/system-skill-advisor/")] | length' .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json
0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add the redirect row, by rerunning the derivation the file's `source` block names when it produces the row, otherwise by hand
- Run a staged repin to learn the exact copy and delete list, and record it
- Rebase the 23 old-root lines of the overlay manifest
- Run the live repin and record its run id

### Out of Scope
- The 43 existing redirect rows and `relocation-ledger.json` - earlier moves, unchanged
- Any other Barter file - the repin engine writes what the manifest names, nothing is edited by hand
- Other linked projects - the research found one manifest with the old root

### Files to Change

| File Path | Change Type | Description |
| ----------- | ------------- | ------------- |
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` | Modify | One new row in `rules` |
| `barter/ai-speckit/overlays/overlay-manifest.json` | Modify | 23 lines: four overlay source and destination rows, five generated paths, three regeneration rows, two verification rows |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
| ---- | ------------- | --------------------- |
| REQ-001 | A redirect row maps the old live root to the new one | The T002 `jq` command prints 1 |
| REQ-002 | The overlay manifest has no old-root line | `grep -c system-skill-advisor barter/ai-speckit/overlays/overlay-manifest.json` prints 0 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
| ---- | ------------- | --------------------- |
| REQ-003 | The Barter project is pinned to a commit that contains the rename and carries its overlays | `/doctor:overlay status --root barter/ai-speckit` reports no missing overlay, and `scratch/repin.txt` holds the run id |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `jq '[.rules[] | select(.from==".skilled/skills/system-skill-advisor/")] | length'` on the redirect file prints 1.
- **SC-002**: `grep -c system-skill-advisor barter/ai-speckit/overlays/overlay-manifest.json` prints 0.
- **SC-003**: `/doctor:overlay status --root barter/ai-speckit` reports the overlays in place.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
| ------ | ------ | -------- | ------------ |
| Dependency | A commit with the rename on `main` | The repin has nothing to pin | T002 can land on the branch; T003 to T006 wait for the merge |
| Risk | A staged repin skips regeneration and verification, so a clean stage does not prove the manifest's commands work | Med | T005 runs the live repin, which writes a backup first; T006 reads the status afterwards |
| Risk | The redirect row hides a missed prose citation in a live doc | Low | The row is added only after phase 003's residue check passed |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- What is the exact repin copy and delete list? It cannot be known before a commit with the rename exists. T003 records it.
- Does rerunning `deriveRedirects` in `cite-drift-scan.mjs` produce the row on its own? The file's `source` block says rows are derived from `git log -M` renames with at least 50 records and 0.95 agreement, and the move has about 420 files, so it should. This is inferred, not run. T002 tries it first.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Cross-phase plan and decisions**: See `../plan.md` and `../decision-record.md`
