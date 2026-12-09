---
title: "Tasks: Phase 3: router-retirement"
description: "Ordered tasks for deleting the REPO RULES.md router and Gate 5 and cutting every tool that served them back to the reply rules and their cards."
trigger_phrases:
  - "router retirement tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: router-retirement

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

- [x] T001 Record the template and router state (`agents-md-manifest.cjs --check`). Verify: it prints `PASS: 44 sections, 31 pins`.
- [x] T002 Inventory every live mention (`rg -c 'REPO RULES|REPO%20RULES'` outside specs and changelogs). Verify: the list is the handoff's 86 files plus the doctor and CI hits.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Delete Gate 5, the two router mentions, the Gate 2 back-reference and the self-check line (`AGENTS.md`), and drop the Gate 5 anchor (`check-rule-copies.js`). Verify: `rg -n 'REPO RULES|Gate 5|GATE 5' AGENTS.md` prints nothing.
- [x] T004 Remove the gate-5 section, its two pins and `router_file`, retarget the section-numbers pin, regenerate `derived` (`agents-md-manifest.json`, `agents-md-manifest.cjs`). Verify: `--check` prints `PASS: 43 sections, 29 pins`.
- [x] T005 Replace A11 with the retired-router row (`agents-md-check.cjs`). Verify: `--source` prints `A11 retired router: no REPO RULES.md, as shipped (PASS)`.
- [x] T006 Remove `--create-router`, the router rows and the post-write checker run (`agents-md-embed.cjs`). Verify: `plan --create-router` exits 2 with `unknown argument`.
- [x] T007 Update the four doctor suites (`agents-md-{check,embed,manifest}.test.cjs`, `doctor-agents-md-contract.test.cjs`). Verify: each prints `fail 0`.
- [x] T008 [P] Update the doctor docs and assets (`agents-md.md`, `_routes.yaml`, embed, check and symlink YAMLs, presentation, `symlink-manifest.json`, `scripts/README.markdown`, two playbooks, `overlays.md`). Verify: `route-validate.sh` prints `32 routes validated`.
- [x] T009 [P] Rescope the repo-rule skill, its four scripts, their tests and `/create:repo-rule`, and delete the router template and the router-bootstrap scenario (`sk-create-repo-rule/**`). Verify: `check-repo-rules.cjs` prints `RESULT: PASSED (7/7 checks)`.
- [x] T010 [P] Reword CI filters, the six `markdown` agent copies, root docs and the system-spec-kit and advisor mentions. Verify: both workflows parse and the runtime-mirror checks pass.
- [x] T011 Delete `REPO RULES.md` and regenerate the command bridges, the skill graph and the trigger index. Verify: `derive-command-bridges.cjs --check` reports no change.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Run every doctor `*.test.cjs` and `run-all.sh`. Verify: no file reports a failure and `run-all.sh` prints `7 suite(s) passed, 0 failed`.
- [x] T013 Run the repo-rule pytest suites, the cite-drift test and the playbook validator. Verify: `69 passed`, `67` node tests pass, `violations=0`.
- [x] T014 Rerun the baseline battery. Verify: the only failure is the stale `system-skilled-doctor` leaf-aliases that failed in the baseline too.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `agents-md-check.cjs --source` prints `STATUS=OK rows=12 findings=0 unknown=0`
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

- [x] CHK-010 [P0] Every changed script passes `node --check` or `py_compile`
- [x] CHK-011 [P0] No check in the baseline battery regresses
- [x] CHK-012 [P1] A surviving router is reported, never written or deleted
- [x] CHK-013 [P1] Code comments carry the durable why and no ephemeral label
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] The source check reports `STATUS=OK`
- [x] CHK-022 [P1] A11 tested with the router present and absent
- [x] CHK-023 [P1] The embed tested with a surviving router
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class recorded: `cross-consumer`, every tool that read, wrote or checked the router.
- [x] CHK-FIX-002 [P0] Same-class producers inventoried with `rg -n 'router_file|repo_rules|create-router'`.
- [x] CHK-FIX-003 [P0] Consumer inventory: doctor engines, symlink manifest, repo-rule scripts, CI filters, agents, root docs, advisor and trigger index.
- [x] CHK-FIX-004 [P0] N/A: no security, path, parser or redaction code changes.
- [x] CHK-FIX-005 [P1] Matrix: router present or absent, by check and embed, four rows, each tested.
- [x] CHK-FIX-006 [P1] N/A: no test reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence pinned to the worktree diff, uncommitted pending the operator's commit instruction.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] N/A: no input handling changes beyond a removed flag
- [x] CHK-032 [P1] N/A: no auth surface
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments adequate
- [x] CHK-042 [P2] Doctor and skill READMEs updated
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only
- [x] CHK-051 [P1] scratch/ cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-09
<!-- /ANCHOR:summary -->

---



