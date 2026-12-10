---
title: "Tasks: Phase 26: vibe-single-executor-loop"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "vibe single executor loop tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 26: vibe-single-executor-loop

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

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

- [x] T001 Record the refusal and the three test files' baseline (`dispatch-iteration.vitest.ts`). Verify: `npx vitest run` on the three files printed 79 passed and 2 skipped, and the refusal printed exit 2.
- [x] T002 Read the harness handler and the Vibe builder (`dispatch-iteration.cjs`). Verify: `rg -n 'function runDeepseekHarness|function buildVibeLineageCommand' .skilled/skills/system-deep-loop/runtime/scripts` prints two lines.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add the kind, `runMistralVibe` and the `--spec-folder` rule (`dispatch-iteration.cjs`). Verify: `node --check` exits 0 and `rg -n "case 'cli-mistral-vibe'" .skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs` prints one line.
- [x] T004 Admit `VIBE_SPEC_FOLDER`, `SYSTEM_SPEC_GATE_DISABLED` and `AI_SESSION_CHILD` for the kind (`executor-audit.ts`). Verify: the finished-run cell in `dispatch-iteration.vitest.ts` passes.
- [x] T005 Point both `if_cli_mistral_vibe` branches at the dispatcher (`deep-review.yaml`, `deep-research.yaml`). Verify: `executor-branch-contract.vitest.ts` passes and both files parse as YAML.
- [x] T006 Remove `refuse-single-vibe` and its test (`workflow-steps.cjs`). Verify: `rg -n 'refuse-single-vibe' --glob '!specs/**' .` prints only the negative assertion in `executor-branch-contract.vitest.ts`.
- [x] T007 Add the three single-Vibe cells and the branch cell (`dispatch-iteration.vitest.ts`, `executor-branch-contract.vitest.ts`). Verify: the three files print 81 passed and 2 skipped.
- [x] T008 Rewrite the fan-out-only wording (Vibe skill and README, both loop protocols, deep-research SKILL and README, the review catalog, the script docs, both presentation files). Verify: `rg -n 'fan-out only|only as a fan-out' --glob '!specs/**' --glob '!**/changelog/**' .` prints no Vibe line.
- [x] T009 Regenerate the compiled contracts (`compiled/*.contract.markdown`). Verify: `compile-command-contracts.cjs --command deep/review --write` and the research one exit 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the whole runtime suite and the typecheck (`.skilled/skills/system-deep-loop/runtime`). Verify: `npx vitest run --no-coverage` prints every file passed and `npx tsc --noEmit -p .` exits 0. Evidence: 240 files passed, 4164 passed and 11 skipped, exit 0. `npm run typecheck` exit 0.
- [x] T011 Run one live review iteration on `deepseek-flash` from this checkout's dispatcher (`dispatch-iteration.cjs`). Verify: the state log gains the iteration record, no `dispatch_failure` row and no `vibe-home` in the artifact folder. Evidence: Barter 010 generation 6 iteration 4, state line 13, 0 `dispatch_failure` rows. The leftover entries from the cleanup crash were removed by hand and the crash is fixed.
- [x] T012 Validate the packet (`026-vibe-single-executor-loop`). Verify: `validate.sh --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist
<!-- FILL: Fill each checklist section below. GOOD: Each CHK line names the command that answers it. WEAK: The checklist is done. -->

<!-- ANCHOR:protocol -->
## Verification Protocol
<!-- FILL: Keep the three rows and add the rule this packet uses for a blocked task. GOOD: P0 blocks close. P1 needs a recorded reason. WEAK: Follow the priorities. -->

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation
<!-- FILL: Write one check per setup fact, each with a command. GOOD: CHK-001 [P0] The start commit is in `goal.md` section 4. WEAK: Setup is ready. -->

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] Code passes lint/format checks. `node --check` on the dispatcher exits 0 and `npm run typecheck` exits 0
- [x] CHK-011 [P0] No console errors or warnings. The full suite exits 0
- [x] CHK-012 [P1] Error handling implemented. An unfinished export becomes a `dispatch_failure` row and a missing `--spec-folder` exits 64
- [x] CHK-013 [P1] Code follows project patterns. The handler reuses `buildLineageCommand` and the shared dispatch path
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Manual testing complete. One live Barter iteration on `deepseek-flash`
- [x] CHK-022 [P1] Edge cases tested. Read-only plugin folders and the compaction state folder are in the stub
- [x] CHK-023 [P1] Error scenarios validated. Interrupted export and missing flag cells pass
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No hardcoded secrets. The handler reads no key, Vibe reads its own sign-in
- [x] CHK-031 [P0] Input validation implemented. `--spec-folder` is required before any child starts
- [x] CHK-032 [P1] Auth/authz: N/A, the dispatcher adds no auth surface
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments adequate. They state why folders are made writable and why the run starts in the artifact folder
- [x] CHK-042 [P2] README updated. Vibe README, deep-research README and scripts README
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only. Run evidence lives in the session scratchpad
- [x] CHK-051 [P1] scratch/ cleaned before completion. It holds only `.gitkeep`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-10
<!-- /ANCHOR:summary -->

---



