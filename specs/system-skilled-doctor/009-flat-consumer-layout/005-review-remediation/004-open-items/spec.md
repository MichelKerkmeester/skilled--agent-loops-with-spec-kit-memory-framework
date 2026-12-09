---
title: "Feature Specification: Phase 4: open-items"
description: "Three items left open by the overlay-engine review and the 004-alignment-remediation alignment run: the deep-review self-check loop lets node drain its heredoc so only the first row reaches the ledger, no manual scenario covers the repository-root re-pin stage, and staged re-pin requests route to sk-git or the status command row."
trigger_phrases:
  - "open items"
  - "phase 4 open items"
  - "deep review selfcheck stdin"
  - "repository root repin stage scenario"
  - "repin stage routing sk-git"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: open-items

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Draft |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 4 |
| **Predecessor** | 003-overlay-docs |
| **Successor** | None |
| **Handoff Criteria** | The self-check loop probe prints `fed=2 reached=2`, the playbook validator passes with 81 scenarios, the re-pin probes route top-1 to system-skilled-doctor and the sk-git controls still route to sk-git |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the review remediation for the overlay-engine deep review. The operator added it to this packet.

**Scope Boundary**: Three items. (1) The stdin bug in the deep-review self-check loop, which the review report records under its process deviations. (2) B-2 of the alignment run `~/.local/state/local-skilled-alignment/Skilled/20261208T153503Z`: a manual scenario `SKD-015` for the repository-root re-pin stage. (3) D-2 of the same run: re-pin requests with a stage that do not route top-1 to system-skilled-doctor.

**Dependencies**:
- Phase 3 names B-2 and D-2 in `004-alignment-remediation`'s summary as planned here, so this phase runs after it.
- The D-2 fix runs through `/doctor:skill-advisor tune`, which asks the operator to approve each phase boundary.

**Deliverables**:
- A `</dev/null` on the self-check gateway call with a vitest that feeds two rows, the `SKD-015` scenario with its index rows and ranges, and routing vocabulary that sends the re-pin probes to system-skilled-doctor.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
In `.skilled/commands/deep/assets/deep-review.yaml`, the self-check step runs `node "$GATEWAY" ... --event-json "$EVENT_FILE"` (`:2218`) inside `while read -r FINDING_ID FINAL_SEVERITY; do ... done <<'DEEP_LOOP_SELFCHECK_ADJUDICATIONS'` (`:2212-2223`). node inherits the heredoc as stdin and the gateway reads it, so every row after the first is lost, which is how only one of five rows reached the ledger in the `004-alignment-remediation` review. No manual scenario stages a re-pin of a tree vendored at the repository root, the case phase 1 of this packet's parent changed. And re-pin requests that mention a stage or a repository root route top-1 to sk-git or to the `/doctor:overlay status` command row.

### Purpose
Every self-check row reaches the ledger, the repository-root stage has an operator scenario, and a staged re-pin request reaches system-skilled-doctor without taking sk-git's own git requests from it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node scratch/selfcheck-loop-probe.cjs   (runs the self-check block of deep-review.yaml as written, two rows, a stub gateway that reads stdin)
fed=2 reached=1 ids=F-001 exit=0

$ node scratch/selfcheck-loop-probe.cjs <copy of deep-review.yaml with </dev/null on the gateway line>
fed=2 reached=2 ids=F-001,F-002 exit=0

$ rg -n -e "while read" -e "while IFS" .skilled/commands/deep
assets/deep-review.yaml:2212:            while read -r FINDING_ID FINAL_SEVERITY; do

$ node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-doctor
PASS package=system-skilled-doctor tier=FAIL_CLOSED scenarios=80 categories=3 operator=80 routing_gold_excluded=0 violations=0 warnings=12

$ node .skilled/commands/assets/local-skilled-alignment/run-probes.cjs --probes scratch/repin-routing-probes.json
STATUS=FINDINGS run-probes: pass=2 fail=5 cannot_run=0

$ node .skilled/commands/assets/local-skilled-alignment/run-probes.cjs --probes scratch/sk-git-control-probes.json
STATUS=OK run-probes: pass=5 fail=0 cannot_run=0

$ advisor_recommend, top two per prompt
Re-pin my repository root to the new upstream commit, staging it first -> sk-git score=0.613 | system-skilled-doctor score=0.241
Stage the re-pin of vendored Skilled at the repo root before I commit -> sk-git score=0.589 | system-skilled-doctor score=0.373
Move the vendored Skilled at my repository root to a newer upstream commit and show the staged plan -> command-doctor-helper score=0.000
Stage these files and commit them -> sk-git score=0.746 | system-skilled-doctor score=0.314
```
The alignment run's two original re-pin failures, P02 and P04, still route to `command-doctor-overlay-status`. The run did not record the wordings behind its sk-git scores of 0.632 and 0.591, so the probe file carries the three wordings above, which reproduce the same pattern.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add `</dev/null` to the self-check gateway call, add a vitest that runs the block with two rows, and regenerate the compiled `deep/review` contract.
- Author scenario `SKD-015` for the repository-root re-pin stage through sk-doc's manual-testing-playbook contract, with its section in `manual-testing-playbook.md`, the overlays index row, the coverage row and the `SKD-001` to `SKD-015` ranges in the two READMEs.
- Run `/doctor:skill-advisor tune` for system-skilled-doctor and add repository-root and staged-plan wording to the repin route's trigger phrases, then rebuild the advisor.

### Out of Scope
- Other loops in the deep command family. The search above found only this one, and deep-research.yaml has none.
- Changelog entries for system-deep-loop, system-skilled-doctor and system-skilled-advisor. `/speckit:implement` raises them with the operator before the commit.
- A route for `/doctor:overlay repin --stage` of its own. The repin route already owns `--stage`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/deep/assets/deep-review.yaml` | Modify | `</dev/null` on the self-check gateway call at `:2218` |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/deep-review-bookkeeping-emission.vitest.ts` | Modify | The two-row self-check test |
| `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Modify, generated | Regenerated by `compile-command-contracts.cjs --write` |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/overlays/repository-root-repin-stage.md` | Create | Scenario `SKD-015` |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/manual-testing-playbook.md` | Modify | The `SKD-015` section, the overlays index row at `:121`, the range at `:410` and the coverage row at `:512` |
| `.skilled/skills/system-skilled-doctor/README.md`, `manual-testing-playbook/doctor-commands/README.md` | Modify | Ranges to `SKD-015` at `:163` and `:44` |
| `.skilled/commands/doctor/_routes.yaml` | Modify | Repin route trigger phrases at `:713-716` |
| `.skilled/skills/system-skilled-doctor/graph-metadata.json`, advisor boost tables | Modify | What `tune` proposes and the operator approves |
| `.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/command-bridges.generated.json` | Modify, generated | Regenerated from `_routes.yaml` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Every self-check row reaches the gateway | The new vitest runs the block from `deep-review.yaml` with two rows against a scratch run folder and a stub gateway that reads stdin, and counts two calls. It fails before the fix with one call |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | The compiled contract matches its sources | `check-contract-drift.cjs` prints `[CONTRACT DRIFT] OK commands=2` after the regeneration |
| REQ-003 | `SKD-015` exists and is indexed | `validate-playbook-package.cjs --package system-skilled-doctor` prints `PASS` with `scenarios=81` and `violations=0`, and `rg -c "SKD-015"` finds it in the scenario file, the root playbook and both READMEs |
| REQ-004 | Staged re-pin requests reach system-skilled-doctor | `run-probes.cjs --probes scratch/repin-routing-probes.json` prints `pass=7 fail=0` |
| REQ-005 | sk-git keeps its own requests | `run-probes.cjs --probes scratch/sk-git-control-probes.json` prints `pass=5 fail=0`, and the advisor suite the `tune` workflow runs passes |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node scratch/selfcheck-loop-probe.cjs` on the edited `deep-review.yaml` prints `fed=2 reached=2`, and the bookkeeping vitest prints 3 passed.
- **SC-002**: The two probe files print `pass=7 fail=0` and `pass=5 fail=0`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `/doctor:skill-advisor tune` asks for approval at each phase boundary | An unattended implement run cannot finish the D-2 item | Run its dry run first, then hand the approval to the operator. The other two items do not wait on it |
| Risk | New "stage" wording pulls git staging requests to doctor | High | "Stage these files and commit them" already has doctor second at 0.314. Phrases must pair stage with re-pin or vendored wording, and the sk-git control file must still print `pass=5` |
| Risk | The repin command row, not the skill, takes top-1 | Med | `run-probes.cjs` counts only the skill id as a pass. If tuning puts `command-doctor-overlay-repin` on top, stop and ask the operator whether that row counts, since it is the right command |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Does a top-1 `command-doctor-overlay-repin` row satisfy D-2? Decision for now: no, the probe expects system-skilled-doctor as the operator asked. The implementer asks if tuning lands on the command row.
- Do the sk-git control probes stand in for sk-git's own routing gold? Decision: they are the floor. The advisor suite that `tune` runs is the wider check.
<!-- /ANCHOR:questions -->

---
