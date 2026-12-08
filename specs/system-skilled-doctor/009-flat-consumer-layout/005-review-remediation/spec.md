---
title: "Feature Specification: Review remediation: the 13 overlay-engine deep review findings and three open items"
description: "The deep review of the overlay engine after 004-alignment-remediation left 4 P1 and 9 P2 findings: a capture drops state records, the capture token guard refuses whole paths, and a set of validator, classifier and doc gaps. Three open items join them: the deep-review self-check stdin bug, the SKD-015 scenario and the staged re-pin routing. This phased packet fixes or closes each one with evidence."
trigger_phrases:
  - "overlay engine review remediation"
  - "capture drops sync state keys"
  - "capture token guard ancestor folder"
  - "overlay engine deep review findings"
  - "deep review selfcheck stdin repin routing"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation"
    last_updated_at: "2026-12-08T19:30:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Phase plan written from the overlay-engine deep review report"
    next_safe_action: "Run /speckit:implement on 001-capture-state-write"
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - "specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/review/review-report.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-005-review-remediation"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions:
      - "Four phases, as the operator set, though recommend-level.sh scored the work below the phase threshold"
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->

# Feature Specification: Review remediation: the 13 overlay-engine deep review findings and three open items

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | system-skilled-doctor/009-flat-consumer-layout |
| **Predecessor** | `004-alignment-remediation` |
| **Successor** | None |
| **Handoff Criteria** | Each child validates with `validate.sh --strict`, its new tests fail on the engine before its fix and pass after, and the overlay suite prints `fail 0` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The deep review of `.skilled/commands/doctor/scripts/overlay-engine.cjs` (`../004-alignment-remediation/review/review-report.md`, verdict CONDITIONAL) left 4 P1 and 9 P2 findings. `apply --capture` rewrites `sync-state.json` from a five-field literal, so it drops the recorded `setKeyOnItem` keys and a pending regeneration, and a failing `REGEN` status turns into `RESULT: PASSED`. The capture token guard tests the whole path, so any checkout under a folder whose name holds `token` cannot capture at all. The P2 rows are validator, classifier, remedy-line and doc gaps around the same guards. Three items stay open beside them: the deep-review self-check loop lets node drain its heredoc so only the first adjudication row reaches the ledger, no manual scenario covers the repository-root re-pin stage, and staged re-pin requests route to sk-git.

### Purpose
Every finding and open item is either fixed with a check that fails before the fix, or closed with recorded evidence that it does not hold.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- **Phase 1.** The capture state write keeps every field `loadState` reads and overrides only `files` and `pin` (R1-P1-001, R6-P1-001, R2-REFINE-001).
- **Phase 2.** The capture token guard keys on the file name, and the validator, classifier and remedy-line P2s around the guards are fixed or closed (R1-P1-002, R1-P2-001, R1-P2-002, R3-P2-001, R4-P2-001, R5-P2-001, R8-P2-002).
- **Phase 3.** The hook entry points reach the doctor docs, a stranded doc block moves to its function, and `004-alignment-remediation`'s summary names every needs-review item (R7-P2-001, R8-P2-001, R2-P2-001).
- **Phase 4.** The deep-review self-check gateway call reads `/dev/null`, scenario `SKD-015` covers the repository-root re-pin stage (B-2), and staged re-pin requests route to system-skilled-doctor (D-2).

### Out of Scope
- A version bump and changelog for the skill, and a line in the open v4.3.0.0 notes. The review does not call for them. `/speckit:implement` raises them with the operator before the commit.
- The deferred items in the review report's section 8: the skill surface gaps from iteration 7, the unproven `applyEdits` and `withLaterKeysMerged` edge cases.

### Files to Change
This table is an audit summary only. Each child's `plan.md` holds the per-phase detail.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | 001, 002, 003 | Capture state write, guards and validators, the moved doc block |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-{sync,ux,fixes,strict-writes}.test.cjs` | Modify | 001, 002 | Tests that fail before each fix |
| `.skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` | Modify | 003 | The router names both hook entry points |
| `.skilled/commands/deep/assets/deep-review.yaml`, `compiled/deep-review.contract.markdown`, `system-deep-loop/runtime/tests/unit/deep-review-bookkeeping-emission.vitest.ts` | Modify | 004 | The self-check stdin fix, its regenerated contract and its test |
| `.skilled/skills/system-skilled-doctor/manual-testing-playbook/**` | Create, Modify | 004 | Scenario `SKD-015` and its index rows and ranges |
| `.skilled/commands/doctor/_routes.yaml`, `system-skilled-doctor/graph-metadata.json`, advisor boost tables | Modify | 004 | Staged re-pin routing |
| `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modify | 002, 003 | Adopt extensions, `protectedPaths` refusals, `--guard` spelling |
| `.skilled/commands/doctor/overlay.md`, `.skilled/skills/system-skilled-doctor/README.md` | Modify | 003, 004 | The hook entry points, then the SKD-015 range in the README |
| `../004-alignment-remediation/implementation-summary.md` | Modify | 003 | The two unnamed needs-review items |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-capture-state-write/ | The capture keeps `keys` and `regeneratePending`, so a capture no longer erases key provenance or turns a pending `REGEN` failure into a pass | Complete |
| 2 | 002-capture-guard-and-validators/ | The capture token guard tests the file name. `loadState`, `protectedPaths`, the marked-section classifier and the pre-commit remedy get their P2 fixes, and the case-containment row is closed with evidence | Complete |
| 3 | 003-overlay-docs/ | The doctor docs name `--guard` and `pre-commit`, the `auditVendoredTree` doc block sits on its function, and `004-alignment-remediation`'s summary names all nine alignment ids | Complete |
| 4 | 004-open-items/ | The deep-review self-check loop hands every row to the gateway, scenario `SKD-015` covers the repository-root re-pin stage, and staged re-pin requests route top-1 to system-skilled-doctor while sk-git keeps its own | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-capture-state-write | 002-capture-guard-and-validators | Both capture state tests pass, and both fail on the engine before the fix | `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs .skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs` prints `fail 0` |
| 002-capture-guard-and-validators | 003-overlay-docs | Every phase 2 test passes and the overlay suite prints `fail 0` | `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `fail 0` |
| 003-overlay-docs | 004-open-items | The overlay suite prints `fail 0` with 598 tests and `004-alignment-remediation` validates strict | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation --strict` prints `RESULT: PASSED` |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- How many phases? `recommend-level.sh --recommend-phases --loc 420 --files 9` printed Level 1 and `recommended_phases: false`. Decision: four phases, as the operator set them, the fourth added for the open items.
- The guard table in `overlay-engine-sync.test.cjs` asserts that a capture of `tokens/readme.md` under a walked entry is refused. Decision: phase 2 flips that row, because `references/overlays.md` states the rule for a file whose name holds `token` and the read guard already allows that path.
- Does any P2 not hold? R1-P2-001 does not hold as recorded: a case-mismatched destination never printed `destination escapes the sync root` in a probe. Phase 2 closes it with that probe's output and changes no code.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Review report**: `../004-alignment-remediation/review/review-report.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer
