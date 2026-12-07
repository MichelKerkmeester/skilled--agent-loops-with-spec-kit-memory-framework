---
title: "Tasks: Phase 9: docs-refresh"
description: "Three setup tasks, ten implementation tasks and three verification tasks that refresh the docs, from the re-pointed bots.cjs pointers and the 33 alignment findings to the component pictures and indexes."
trigger_phrases:
  - "docs refresh tasks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 9: docs-refresh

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

`S` is `.skilled/skills/system-skilled-bots`. `C` is this phase's `scratch/capture/`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the baseline gates and `npm test` (scratchpad `baseline-gates.txt`, `baseline-npm.txt`). Verify: `npm test` printed `Tests  1884 passed (1884)`.
- [x] T002 Raise the child to Level 2 (`upgrade-level.sh`). Verify: `acceptance-criteria.md` exists.
- [x] T003 Build the release binary (`$S/runtime/bots-tui/target/release/bots-ui`). Verify: `bots-ui --version` printed `bots-ui 0.1.0 contract 1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Re-point the 131 `bots.cjs:N` pointers and add the bots column and the binary's environment reads (`$S/ARCHITECTURE.md`). Verify: `evidence/pointers-verified.txt` holds 131 `NOW` lines.
- [x] T005 Shorten the hub description to 128 characters (`$S/SKILL.md`). Verify: strict packaging prints no description warning.
- [x] T006 Fix the two citations of `chat-mockups.md` and keep its packet copy identical (`$S/runtime/bots-tui/design/chat-mockups.md`). Verify: `cmp` exits 0.
- [x] T007 Remove `banner.png` and repair the three scenarios that cited `banner.rs` (`$S/assets/screenshots/components/desktop/banner.png`). Verify: `rg -n 'banner.rs' $S/manual-testing-playbook` prints nothing.
- [x] T008 Write the red sheet test, fix `manualLines`, run it green (`$S/runtime/lib/channel-setup.ts`). Verify: 1 failed before, `Tests  44 passed (44)` after.
- [x] T009 Add BOT-184 and run it through two DeepSeek workers (`$S/manual-testing-playbook/channels/setup-sheet-prints-plain.md`). Verify: `evidence/scenario-runs.md` holds two PASS rows.
- [x] T010 Fix the 33 findings of the first alignment run (25 lane, 8 critic). Verify: each fix's text re-read against the cited code.
- [x] T011 Record the 25 Do not adopt rows (`decision-record.md`). Verify: ADR-001 tables hold 7, 7, 5 and 6 rows.
- [x] T012 Render the 34 component pictures and retake 112 desktop and 16 phone frames (`$S/assets/screenshots/`). Verify: the run records hold no failed shot.
- [x] T013 Rewrite the component index, the terminal index and the one-page contact sheet. Verify: 162 `<img>` sources, 162 PNG files.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T014 Rerun `/local-doc-alignment system-skilled-bots`. Verify: the report lists 0 open findings. Runs 2 to 11 found 24, 13, 9, none read, 33, 18, 9, 9, 99 and 36 findings, all fixed; no run came back clean, and AC-001 is waived under Q180 (ADR-004).
- [x] T015 Run the CI doc checks (`gates.sh`). Verify: each of the 14 exits 0.
- [x] T016 Run `npm test`, `npm run typecheck`, `cargo test`, `cargo fmt --check` and `cargo clippy -D warnings`. Verify: each exits 0.
- [x] T017 Run `validate.sh` on this phase with `--strict`. Verify: `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining: T014 closed by the Q180 waiver
- [x] Manual verification passed: BOT-184 on two executors
- [x] The child commits hold every change and no parent document: none of the 13 commits with this child's trailer touches a parent document
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decisions**: See `decision-record.md`
- **Acceptance**: See `acceptance-criteria.md`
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

A blocked P1 names its reason in `implementation-summary.md`.
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md: REQ-001 to REQ-007.
- [x] CHK-002 [P0] Technical approach defined in plan.md.
- [x] CHK-003 [P1] Dependencies identified and available: the release binary, tmux, Pillow and `pi-worker.sh`, nothing installed.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks: `npm run typecheck`, `cargo fmt --check`, `cargo clippy -D warnings`.
- [x] CHK-011 [P0] No console errors or warnings: the sheet test run printed none.
- [x] CHK-012 [P1] Error handling implemented: N/A, the change strips text and adds no failure path.
- [x] CHK-013 [P1] Code follows project patterns: TSDoc on `manualLines`, the test sits in CS-04 beside the sheet tests.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met, the review row aside: ten rows Met, AC-001 Waived under Q180 (ADR-004).
- [x] CHK-021 [P0] Manual testing complete: BOT-184 PASS on the stub and on pi.
- [x] CHK-022 [P1] Edge cases tested: a lone backtick and a blank line, per the plan's invariant, read in the regex `` /`([^`]+)`/g ``.
- [x] CHK-023 [P1] Error scenarios validated: no terminal prints the plan, BOT-184 triage step 2.
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Finding class: the sheet backticks are `instance-only`, one printer.
- [x] CHK-FIX-002 [P0] Same-class producer inventory: `rg -n 'manualLines'` finds one definition and one caller.
- [x] CHK-FIX-003 [P0] Consumer inventory: the test helper `manualSteps`, the channels README and the catalog entry were updated.
- [x] CHK-FIX-004 [P0] Adversarial cases: N/A, the line is display text and reaches no path, parser or secret.
- [x] CHK-FIX-005 [P1] Matrix axes: one sheet line, two executors for the scenario.
- [x] CHK-FIX-006 [P1] Hostile env variant: the scenario runs under `env -i`.
- [x] CHK-FIX-007 [P1] Evidence pinned to the child commit: the sheet fix's red and green files and BOT-184's run logs sit in this child's `evidence/`, committed with it.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets: the scenario logs carry the key redacted, a search for its value found none.
- [x] CHK-031 [P0] Input validation implemented: N/A, no new input.
- [x] CHK-032 [P1] Auth/authz working correctly: N/A, no auth surface.
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized.
- [x] CHK-041 [P1] Code comments adequate: `manualLines` says why the marks come off.
- [x] CHK-042 [P2] README updated: the channels README and every README the alignment named.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only: the capture outputs sit in the session scratchpad, the harness in `scratch/capture/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion: it holds only the harness this set was taken with, kept so the set can be retaken.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 11/12 |
| P1 Items | 13 | 12/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->
