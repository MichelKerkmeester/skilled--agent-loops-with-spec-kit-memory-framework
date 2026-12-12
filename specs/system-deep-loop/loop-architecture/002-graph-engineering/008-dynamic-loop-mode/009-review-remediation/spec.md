---
title: "Feature Specification: Phase 9: review-remediation"
description: "Fix every finding that the deep review, the skilled-alignment run and the doc-alignment run raised against the /deep:loop mode, so its runner, routing, mirrors and docs agree and the CI checks it broke pass again."
trigger_phrases:
  - "review remediation"
  - "phase 9 review remediation"
  - "deep loop review fixes"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 9: review-remediation

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 9 of 9 |
| **Predecessor** | 008-teachings-build |
| **Successor** | None |
| **Handoff Criteria** | Every finding is fixed with its proof command passing, or named as not done with its reason |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 9** of the dynamic loop mode packet. It fixes what three read-only checks found in phases 2 to 8.

**Scope Boundary**: every open finding of three reports, P0 to P2, as the operator directed on 2026-12-11 ("All"). The reports are `../review/review-report.md` (4 P1, 23 P2), the skilled-alignment run `20261211T050326Z` (7 P0, 18 P1, 34 P2) and the doc-alignment run `20261211T050239Z` (6 P1, 14 P2). Many findings repeat across reports and close with one fix. The findings inventory in `scratch/findings-inventory.tsv` maps each id to its workstream.

**Dependencies**:
- The review report's Planning Packet, which lists the active findings this phase imports
- The sync, compile and check scripts named in the plan, which this phase runs and never edits

**Deliverables**:
- A runner, a goal lint and a router that agree with the loop contract
- Runtime mirrors, compiled contracts and catalogs regenerated from their sources
- Docs that name three deep-loop modes and pass their validators
- Changelog entries for the hub, the deep-loop packet and sk-create-goal
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The loop mode shipped with four confirmed P1 defects in its own behavior. A rotation can report `done` while an item never ran. The runner and the goal lint read the round cap differently. A prompt that names only the hub routes to loop mode. The dsh and Vibe runtimes cannot reach `/deep:loop`. The same change also left seven CI checks red, because their mirrors, compiled contracts, catalogs and playbook prompts were not regenerated or updated.

### Purpose
Every finding is closed with a command that proves it, or named as not done with the reason, and the CI checks this change broke pass again.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/system-spec-kit/runtime/cli/dsh/sync-prompts-dsh.cjs --check
[dsh-prompt-sync] MISSING .dsh/prompts/deep-loop.md
exit=1
$ node .skilled/skills/system-spec-kit/runtime/cli/vibe/sync-prompts-vibe.cjs --check
[vibe-prompt-sync] MISSING .vibe/prompts/deep-loop.md
exit=1
$ node .skilled/skills/system-spec-kit/runtime/cli/dsh/sync-skills-dsh.cjs --check
[dsh-skill-sync] MISSING .dsh/skills/deep-loop
exit=1
$ node .skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs
    "family count mismatch: 3",
    "report index mismatch: folders=[\"2026-11-28--manual-testing-playbook--executor-audit\", ...] index=[...]"
exit=1
$ node .skilled/bin/compiled-route-admission.cjs --hub system-deep-loop
  system-deep-loop            drift                   13 pass, 4 drift, 0 stale, 0 n/a
exit=1
$ node .skilled/skills/system-deep-loop/runtime/scripts/check-contract-drift.cjs
[CONTRACT DRIFT] command=deep/review class=STALE_SOURCE_DIGEST reason=source digest mismatch for .skilled/skills/system-deep-loop/mode-registry.json
exit=2
$ node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt "use the system-deep-loop skill"
{"hubId":"system-deep-loop","action":"route","selectionKind":"single","targets":[{... "workflowMode":"loop"}], ...}
exit=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- **W1 Runner.** Fix the rotation stop (R1-P1-001). Read the round cap through one shared pattern module that also parses hyphenated numbers. Reject duplicate repeat ids and areas. Close an item only on its declared or repaired verify. Refuse a symlinked state file. Bind the non-git path through realpath. Pin the approved contract by digest and add a `rebind` command that re-approves a moved or edited loop. Print the internal error text. Route `check` through the shared argument parser. Remove the dead progress branch. Print finding counts and open items from `status`. Add tests for each.
- **W2 Workflow.** In `deep-loop.yaml`, quote `{spec_folder}`, give the failed-row note a slot, read open items and finding counts from `status`, carry out the no-progress exit, and name `rebind` as the binding repair. Align `deep-loop/SKILL.md`'s run cycle and shape rule with it.
- **W3 Routing.** Drop the bare `deep-loop` alias from the hub router, `ROUTER.md` and the registry. Give the LM-002 to LM-004 prompts loop vocabulary and SC-004 a prompt that routes. Add a hub-name canary case. Refresh the manifest and copy it to its authored path. Add `/deep:loop` to the Gate 3 classifier, the Gate 4 tiebreaker and the cursor routing rule. Rebuild the advisor command bridges and close the ratchet ledger entry.
- **W4 Generated surfaces.** Regenerate the dsh and Vibe prompt and skill mirrors and the two compiled command contracts. Fix the drift checker's family count and its report index. Bring the command catalog in line (count, table, tree and the three argumentHint divergences).
- **W5 Docs.** Fix `loop-contract.md`, the hub `SKILL.md`, the hub README, the feature catalog, the playbook index and scenarios (RB-004 included), the root README, `orchestrate.md`, `quick-reference.md`, the speckit and system-spec-kit READMEs, the loop-guard README, the sk-create-goal docs, and the changelogs. Reconcile the parent phase map and the child statuses.

### Out of Scope
- The canonical skill-graph reindex (D-10) and the advisor probes that depend on it (D-11, PRB-01, PRB-02) - `skill-graph-freshness.cjs` marks the reindex operator-gated, so the operator runs it and the probes are rescored after.
- A Deep Loop entry in the root release notes (C-11) - v4.2.1.0 is already tagged, so the entry belongs to the next release note, which does not exist yet.
- Findings the skilled-alignment critic overturned as duplicates - each closes with the finding it duplicates.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Modify | W1 runner fixes |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop-patterns.cjs` | Create | The Loop-row cap and exit patterns, required by the runner and the goal lint, so the two cannot drift again |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Modify | Cases for every W1 fix |
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` and its test | Modify | Use the shared patterns |
| `.skilled/commands/deep/assets/deep-loop.yaml`, `.skilled/commands/deep/loop.md` | Modify | W2 workflow fixes |
| `.skilled/skills/system-deep-loop/hub-router.json`, `ROUTER.md`, `mode-registry.json` | Modify | W3 alias and intent signals |
| `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json` and the authored copies | Modify | Hub-name canary case, manifest copy |
| `.skilled/skills/system-spec-kit/shared/gate-3-classifier.ts`, its test and `dist/` | Modify | `/deep:loop` write trigger |
| `AGENTS.md`, `.cursor/rules/skill-routing.md` | Modify | Gate 4 tiebreaker and the cursor trigger list name `/deep:loop` |
| `.skilled/skills/system-skilled-advisor/runtime/tests/parity/fixtures/local-native-approved-divergences.json` | Modify | Ledger entry when the ratchet shows it resolved |
| `.skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs` and its test | Modify | Family count from the registry |
| `.skilled/commands/README.txt`, `.skilled/skills/*/command-metadata.json` | Modify | Catalog count, rows, tree and argumentHints |
| Docs listed under W5 | Modify | Text corrections |
| `.dsh/`, `.vibe/`, compiled contracts, manifest, command bridges | Generate | Regenerated by their own scripts, never hand-edited |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A rotation does not report `done` while an item that depends on a repeat item has not run | The review's rotation probe offers the dependent item from `next`, and `status` says `done` only after it is recorded. The loop tests pass with the new case |
| REQ-002 | The CI checks this change broke pass | Admission for the hub reports 0 drift, `check-contract-drift.cjs` exits 0, the four dsh and Vibe sync checks exit 0, the route guard and the route sync check exit 0, `derive-command-bridges.cjs --check` exits 0, the catalog check reports no issue, the ratchet passes, and `loop-contract.md` and the hub README pass their validators |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | The runner and the goal lint read the Loop row from one module | Both `require` `loop-patterns.cjs`. `Cap: 3 rounds`, `at most 3 re-runs`, `twenty-one rounds` and `Round cap 3` get the same verdict from both, and `twenty-one rounds` gives cap 21 |
| REQ-004 | A prompt that names only the hub defers | `compiled-route.cjs --hub system-deep-loop --prompt "use the system-deep-loop skill"` returns defer, and the new canary case pins it |
| REQ-005 | `/deep:loop` reaches every runtime and gate | A plain `/deep:loop` prompt fires Gate 3, the dsh and Vibe prompt and skill mirrors exist, and the advisor bridge maps `loop` to `/deep:loop` |
| REQ-006 | The runner closes the security and reliability gaps the review found | Tests show: a verify command other than the declared or repaired one is refused, a symlinked state file is refused, an edited contract is refused until `rebind`, the same packet through two paths binds once, duplicate repeat ids fail `check`, and an internal error prints its message |
| REQ-007 | A capped or no-progress close names what is still open | `status` prints open items and finding counts, and the workflow's report step reads them instead of deriving them |
| REQ-008 | The docs match the shipped behavior | Every W5 finding id in the inventory is closed by an edit, each doc validator the battery ran on it passes, and the root README counts match the registries |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: A battery rerun of the run `20261211T050326Z` failing rows shows every row this change caused as passing.
- **SC-002**: Every finding id in `scratch/findings-inventory.tsv` has a closing task in `tasks.md` with evidence, or is named under Out of Scope.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The generator scripts for mirrors, contracts, bridges and the manifest | A generator that fails leaves a check red | Run each with its check form after, and report any that stays red with its output |
| Risk | A stricter cap grammar or contract pin could refuse loops already written | Med | Keep every wording the runner accepts today, run `check` over the existing loop packets before and after, and make `rebind` the documented way past a pin |
| Risk | Dropping the `deep-loop` alias could stop real loop prompts from routing | Med | Rerun admission and the canary set, and keep `/deep:loop`, `deep loop mode` and the other loop aliases |
| Risk | Regenerating dsh and Vibe mirrors deletes entries the generator calls extra | Low | Run `--check` first and read the EXTRA lines before the write |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A - the runner and the checks are short CLI calls with no performance target in scope.

### Security
- **NFR-S01**: The runner writes state only to a regular file inside the bound packet, never through a symlink.
- **NFR-S02**: Every command the workflow builds quotes the packet path.

### Reliability
- **NFR-R01**: Every existing loop test, goal lint test and Gate 3 test still passes (baseline 51, 47 and 69).
- **NFR-R02**: No loop packet that passes `check` today fails it after the change, unless it has duplicate repeat ids.

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a rotation with no non-repeat items stops exactly as before, and a state file that does not exist yet is created as a regular file.
- Maximum input: `thirty-nine rounds` parses as 39, and a cap word past the supported range fails `check` with the cap message.
- Failure path: a refused record leaves `loop-state.jsonl` byte-identical and exits 1 with the reason, and an internal error exits 1 with its message.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | About 60 files across runner, routing, generated mirrors and docs, near 900 changed lines |
| Risk | 12/25 | Routing and the cap grammar affect live prompts and goals, all behind tests and checks |
| Research | 6/20 | Every finding already carries file, line and proof from the three reports |
| **Total** | **38/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The scope, the location and the build go-ahead were set by the operator on 2026-12-11.
<!-- /ANCHOR:questions -->

---
