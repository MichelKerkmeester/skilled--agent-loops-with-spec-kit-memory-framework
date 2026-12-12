---
title: "Tasks: Alignment remediation for the bots work"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "bots alignment remediation tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Alignment remediation for the bots work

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

`B` is `.skilled/skills/system-skilled-bots`. Run every verify command from the worktree root.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Aggregate both alignment runs with their critics (the two run folders). Verify: `aggregate-findings.cjs` prints `findings=33` for the skilled run and `findings=54` for the doc run.
- [x] T002 Check each finding to fix against the code before editing it. Verify: the disposition table in `implementation-summary.md` names every finding.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add the OVERVIEW sections and keep the mockup copies identical (`$B/runtime/bots-tui/design/`, `$B/assets/screenshots/`). Verify: `validate_document.py` prints VALID for all four, and `cmp` of each mockup with its spec source exits 0.
- [x] T004 Replace the accent chip wording in docs and comments (`$B`). Verify: `rg -n "accent chip" $B` prints nothing.
- [x] T005 Correct the stale doc claims the lanes and critics named (`$B`, `.skilled/commands/`, `README.md`). Verify: `validate_document.py` prints VALID on all 41 changed docs.
- [x] T006 Re-anchor drifted playbook citations (`$B/manual-testing-playbook/conversations/`). Verify: each changed citation points at the line holding the thing named.
- [x] T007 Add the routing vocabulary, regenerate the signals, pin canaries and refresh the manifest (`$B/hub-router.json`, `$B/ROUTER.md`, `$B/graph-metadata.json`, `.skilled/bin/lib/compiled-routing/`). Verify: `compiled-route-status.cjs --hub system-skilled-bots` prints `compiled-serving`.
- [x] T008 Add the Bots section to the open release notes (`.skilled/changelog/skilled/v4.2.2.0.md`). Verify: `check_changelog_shape.py` prints PASS.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Run the crate gates (`$B/runtime/bots-tui`). Verify: `cargo test --locked --no-fail-fast` prints 1323 passed and 0 failed, and fmt and clippy exit 0.
- [x] T010 Run the runtime suite (`$B/runtime`). Verify: `npx vitest run --no-coverage` prints 1972 passed.
- [x] T011 Score the probes and compare the compiled-route tests with HEAD. Verify: P06 and P10 pass, and no compiled-route test file fails more cases than at HEAD.
- [x] T012 Validate the packet. Verify: `validate.sh <this folder> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `implementation-summary.md` records every finding's disposition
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

This packet has no blocked tasks.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md. Verify: `grep -c '^| REQ-' spec.md` prints 6.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Verify: `grep -n '^## 4' plan.md` prints one line.
- [x] CHK-003 [P1] Dependencies available. Verify: both run folders hold `report.md`, and `command -v cargo` prints a path.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Format and lint pass. Verify: `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` exit 0.
- [x] CHK-011 [P0] No test warnings or failures. Verify: cargo prints 0 failed and vitest prints 1972 passed.
- [x] CHK-012 [P1] Error handling implemented: N/A, no code path changes.
- [x] CHK-013 [P1] Project patterns followed. Verify: `generate-router-intent-signals.cjs --check --hub system-skilled-bots` prints RESULT: PASSED.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Verify: every row of `acceptance-criteria.md` reads Met.
- [x] CHK-021 [P0] Manual testing complete. Verify: the probes and the five canary prompts were scored (T011).
- [x] CHK-022 [P1] Edge cases tested. Verify: the command-assets suite passes with the concrete channel in the listen refusal.
- [x] CHK-023 [P1] Error scenarios validated. Verify: the earlier canaries still route as before.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a class: the stale chip wording is `class-of-bug`, the routing gap is `cross-consumer`, the rest are `instance-only`.
- [x] CHK-FIX-002 [P0] Same-class inventory done. Verify: `rg -n "accent chip"` and `rg -n "launchd"` over the bots skill were worked to the end.
- [x] CHK-FIX-003 [P0] Consumers checked: the advisor and the compiled router both re-scored the routes.
- [x] CHK-FIX-004 [P0] Security, path, parser or redaction fixes: N/A, none in scope.
- [x] CHK-FIX-005 [P1] Matrix axes listed in `plan.md`: routing stage by mode.
- [x] CHK-FIX-006 [P1] Hostile env variant: N/A, no code reads process-wide state here.
- [x] CHK-FIX-007 [P1] Evidence pinned to commit `d8fcfe4e57d` and the merge with origin/main.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets. Verify: the diff adds docs, phrases and comments only.
- [x] CHK-031 [P0] Input validation: N/A, no input path changes.
- [x] CHK-032 [P1] Auth: N/A, no access path changes.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks name the same six requirements. Verify: `grep -c '^| REQ-' spec.md` prints 6.
- [x] CHK-041 [P1] Code comments adequate. Verify: the three comment edits name no packet, phase or task id.
- [x] CHK-042 [P2] READMEs updated. Verify: the runtime, lib, tests and tui READMEs validate.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Verify: `find scratch -type f` prints only `.gitkeep`.
- [x] CHK-051 [P1] scratch/ cleaned. Verify: the same command prints only `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-12
<!-- /ANCHOR:summary -->

---



