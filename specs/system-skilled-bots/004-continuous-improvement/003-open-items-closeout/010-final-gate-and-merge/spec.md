---
title: "Feature Specification: Phase 10: final-gate-and-merge"
description: "The close-out ends with one whole gate over the integration head, a real run of every bots playbook scenario on the stub and on an external executor, and the merge into main. Without the full scenario run, completion criterion 4 of the parent goal cannot be checked."
trigger_phrases:
  - "final gate and merge"
  - "phase 10 final gate and merge"
  - "full playbook scenario run"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 10: final-gate-and-merge

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P0 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Phase** | 10 of 11 |
| **Predecessor** | 009-docs-refresh |
| **Successor** | None |
| **Handoff Criteria** | `evidence/scenario-runs.md` holds one row per scenario the playbook validator counts, every FAIL is reported to the coordinator with its class and reproduction, and the coordinator's gate, push and merge steps follow |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 10** of the Open items closeout children specification.

**Scope Boundary**: this child holds the final gate, the full playbook run and the merge. The scenario-run lane writes only inside this child folder and, for a scenario whose text is wrong, that scenario file. The gate, the push, the merge and the worktree removal are the coordinator's steps.

**Dependencies**:
- Children 001 to 009 and 011 landed on the integration head `744bb64dcea`.
- The `pi` CLI logged in to llmgateway, `tmux`, `cargo` and the runtime's installed dependencies.

**Deliverables**:
- `evidence/scenario-runs.md` with one row per scenario id and the raw run logs under `evidence/runs/`.
- The whole gate output, then the merge of `system-skilled-bots` into `main` (coordinator).
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Each child ran only the scenarios it added or changed, so no single record shows that every one of the playbook's 160 scenarios holds on the merged head. Completion criterion 4 of the parent goal needs that record before the merge, with every run driven by an external agent on the stub and on a real external executor (D8, Q146).

### Purpose
Run every scenario the validator counts, record one verdict row per scenario with its logs, and hand every product FAIL to the coordinator before the merge.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots
contract=operator-scenario routing_gold_contract=routing-gold strict=on
manifest=.skilled/skills/sk-doc/sk-create-manual-testing-playbook/playbook-corpus-manifest.json
warn_packages=
PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=160 categories=19 operator=154 routing_gold_excluded=6 violations=0 warnings=0
exit=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Build the scenario list from the validator's own file walk and check its count against `scenarios=160`.
- Run each scenario through a `pi-worker.sh` DeepSeek worker in a detached tmux session under `env -i`: once on the stub executor and once on `pi` llmgateway `glm-5.3-flash` where the scenario dispatches a bot, once where it has no executor.
- Record one row per scenario in `evidence/scenario-runs.md`, keep the raw logs in `evidence/runs/` with the key redacted.
- Correct a scenario file whose Expected line is wrong about designed behaviour, then rerun both variants.
- Run the whole gate, then push and merge with sk-git (coordinator).

### Out of Scope
- Fixing a product defect a run finds - it goes back to the owning child's lane before the merge.
- Worktree archive and removal - the coordinator does it after the operator confirms each untracked set.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `evidence/scenario-runs.md` | Create | One row per scenario id with both variants' results and log paths |
| `evidence/runs/` | Create | Raw run logs, one per scenario and variant |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/**` | Modify | Only a scenario whose Expected text is wrong about designed behaviour |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Every scenario the validator counts has one row in the run record | `rg -c '^\| BOT-[0-9]{3} \|' evidence/scenario-runs.md` prints 160, equal to the validator's `scenarios=160` |
| REQ-002 | Every run is driven by an external agent outside any AI ancestry | Each log in `evidence/runs/` opens with the `env -i` launch line and its environment listing, and each row names the worker report |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | No API key is committed | `rg -c 'LLMGATEWAY_API_KEY=[^<]' evidence` prints nothing |
| REQ-004 | A corrected scenario keeps the package valid | The validator prints `violations=0` after each correction |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `evidence/scenario-runs.md` holds 160 rows, one per scenario id in id order, and no `| FAIL |` row once the owning lanes have fixed what the run found.
- **SC-002**: The whole gate passes on the merge head and `origin/system-skilled-bots` is an ancestor of `origin/main`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | llmgateway for the worker model and the external executor | A 429 kills a worker before it reports | At most three workers at once, and the driver retries a run once when the worker died without a verdict |
| Risk | A worker's PASS is a claim, not proof | A wrong PASS hides a defect | Every row's decisive lines are read in the log, and a log that disagrees with its worker is judged from the log |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None for the run lane. Product FAILs go to the coordinator in the lane's handoff.
<!-- /ANCHOR:questions -->

---
