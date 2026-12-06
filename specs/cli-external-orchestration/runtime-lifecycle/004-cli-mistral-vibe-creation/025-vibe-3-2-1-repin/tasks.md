---
title: "Tasks: Phase 25: vibe-3-2-1-repin"
description: "Capture vibe 3.2.1, move the pin and the changed contract through the packet, the rule check and the runner, then prove one live dispatch."
trigger_phrases:
  - "vibe 3 2 1 repin tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 25: vibe-3-2-1-repin

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Scaffold the child and its goal (`specs/cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin`). Verify: `ls goal.md spec.md plan.md tasks.md` lists all four.
- [x] T002 Capture 3.2.1 help, export records, approval, thinking and `--add-dir` runs (`evidence/`). Verify: `ls evidence` lists `capture-notes.md` and the `export-*.json` records.
- [x] T003 Snapshot `git status --short` before the first edit (peer files named in the brief). Verify: the snapshot lists the three peer paths.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Move the pin to 3.2.1 in the packet docs, the hub docs, the feature catalog, the playbook and `.vibe/` docs (`.skilled/skills/cli-external-orchestration/`). Verify: `rg -l 'vibe 3\.1\.2' .skilled/skills/cli-external-orchestration/cli-mistral-vibe .vibe/README.md` prints nothing.
- [x] T005 Parse `--thinking` and refuse levels below max (`.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs`). Verify: `node --test .skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs` prints `fail 0`.
- [x] T006 Cover the thinking cases (`.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs`). Verify: the same command prints `pass 66`.
- [x] T007 Move `VIBE_VERSION`, the read-only tool list, the shim, the contracts and the tests (`.skilled/skills/system-deep-loop/runtime/`). Verify: the three unit suites report no failed test.
- [x] T008 Move the bots stub version (`.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/vibe-stub.cjs`). Verify: the bots runtime suite reports no failed test.
- [x] T009 Record the contract choices and the catalog, thinking, approval and hook-source findings (`references/`, `SKILL.md`, `changelog/v1.0.1.0.md`). Verify: `rg -n 'thinking' .skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md` prints the gotcha lines.
- [x] T014 Add `--thinking` and `--approval-policy` to the value-taking Vibe options and test a hop (`.skilled/bin/skilled-loop`, `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-launch-arguments.test.cjs`). Verify: the launch-arguments suite prints `pass 70`, and `pass 68` with 2 failures against the old list.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run VIB-CLI-001 with a bound packet (`evidence/export-vib-cli-001.json`). Verify: the record holds `exit_code` 0, `outcome` `finished`, `vibe_version` `3.2.1` and the reply quotes the goal Objective line.
- [x] T011 Run the end-to-end write through `--add-dir` (`evidence/export-e2e.json`, `evidence/e2e-proof.txt`). Verify: the record holds `exit_code` 0 and `outcome` `finished`, and `e2e-proof.txt` holds `vibe 3.2.1 e2e`.
- [x] T012 Run the sk-code quality gate on the changed code. Verify: the gate prints `NO_BLOCKER_FOUND` with 0 findings.
- [x] T013 Validate the packet. Verify: `validate.sh <packet> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks
- [x] CHK-011 [P0] No console errors or warnings
- [x] CHK-012 [P1] Error handling implemented
- [x] CHK-013 [P1] Code follows project patterns
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Manual testing complete
- [x] CHK-022 [P1] Edge cases tested
- [x] CHK-023 [P1] Error scenarios validated
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: the thinking override is `class-of-bug`, the pin strings are `cross-consumer` and the `grep` tool is `instance-only`.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed with `rg -n '3\.1\.2'` over the tree, excluding specs and history.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for `VIBE_VERSION`, `VIBE_READ_ONLY_TOOLS` and `vibe-closed-roster`.
- [x] CHK-FIX-004 [P0] The thinking rule carries a table of refused and accepted forms: a lower level, an inline value, a bare flag and an unexpanded variable against `max` and absent.
- [x] CHK-FIX-005 [P1] Matrix axes: flag absent, `max`, lower level, bare, variable. Five rows.
- [x] CHK-FIX-006 [P1] N/A: the rule reads command text and no process-wide state.
- [x] CHK-FIX-007 [P1] Evidence is the working-tree diff, since nothing is committed yet.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] Input validation implemented
- [x] CHK-032 [P1] Auth/authz: N/A, the change has no auth surface
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments adequate
- [x] CHK-042 [P2] README updated (if applicable)
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only
- [x] CHK-051 [P1] scratch/ cleaned before completion (probe folders removed)
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->

---
