---
title: "Tasks: Phase 12: crate-move"
description: "The ordered tasks that move the bots-tui crate under the bots skill's runtime folder and prove every gate at the new path."
trigger_phrases:
  - "crate move tasks"
  - "bots tui crate move tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 12: crate-move

<!-- SPECKIT_LEVEL: 3 -->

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

Every command runs from the repository root. `CR` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `L` is `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Fast-forward the worktree to `system-skilled-bots` (the worktree branch). Verify: `git merge --ff-only system-skilled-bots` prints `Fast-forward` and HEAD reads `316e2cb3fdc`.
- [x] T002 Scaffold this child at the level `recommend-level.sh` gives (`012-crate-move/`). Verify: `recommend-level.sh --loc 400 --files 85 --architectural` prints `Score: 68/100`, Level 3.
- [x] T003 Count the live paths before the move. Verify: `rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' . | rg -c .` prints `74`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Move the crate in a commit of its own (`$CR`). Verify: `git show --stat 75c52a860a7` lists only renames.
- [x] T005 Rewrite the live paths and recompute relative links outside `specs/`, remove `.skilled/crates/README.md` and regenerate sk-doc's README manifest. Verify: the path search prints nothing and `test_readme_manifest.py` prints `manifest=reproducible`.
- [x] T006 Fix the two paths that leave the crate in code (`$CR/design/write-frames.sh`, `$CR/tests/notices.rs`). Verify: `write-frames.sh` exits 0 and the `notices` test passes.
- [x] T007 Keep the skill packager out of a crate's names and `target/` (`package_skill.py`, `test_package_skill_regressions.py`). Verify: `python3 -m pytest -q .skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py` prints `48 passed`.
- [x] T008 Re-point the open units' commands (`008-screen-captures/`, `010-ui-architecture/`). Verify: their crate shorthand and capture scripts name `$CR`.
- [x] T009 Record the child in the 020 spec and goal and in the epic spec. Verify: `check-goal.cjs` on 020 prints `RESULT: PASSED` and `goal.cjs packet` prints `packet_budget=ok`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the crate gate at the new path. Verify: `cargo fmt --check` and clippy `-D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 with 1,090 passed, 0 failed, 1 ignored.
- [x] T011 Run the runtime gate. Verify: `npm test` through `$L` exits 0 with 1,654 passed in 74 files, and `npm run typecheck` through `$L` exits 0.
- [x] T012 Run the skill tools with `target/` present. Verify: every row of `acceptance-criteria.md` for the tools reads `Met`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the path search prints nothing
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`, which holds ADR-001 and ADR-002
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
- [x] CHK-003 [P1] Dependencies identified and available: 011 merged at `316e2cb3fdc`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `cargo fmt --check` and clippy `-D warnings` exit 0 at `$CR`
- [x] CHK-011 [P0] `npm run typecheck` exits 0
- [x] CHK-012 [P1] `bots ui` still refuses with `ui-unavailable` or `ui-not-built`, naming `$CR` (`cli-ui.vitest.ts` passes)
- [x] CHK-013 [P1] Code comments carry the durable why and no ids or spec paths
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] `write-frames.sh` leaves `git status` unchanged
- [x] CHK-022 [P1] Edge case: a crate folder with a bad name is still reported, its contents are not
- [x] CHK-023 [P1] Edge case: a `target/` that is not under a crate root is not treated as build output
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No secret, credential or network call added: the change moves files and rewrites paths
- [x] CHK-031 [P1] The packager change only narrows what it walks, so no new path is read
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks name the same files and gates
- [x] CHK-041 [P1] `ARCHITECTURE.md` says only the CLI lives outside the skill folder and its tree shows the crate under `runtime/`
- [x] CHK-042 [P2] The crate's READMEs link the skill and the specs from their new depth
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in the session scratchpad only
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-100 [P0] ADR-001 and ADR-002 are in `plan.md`'s ARCHITECTURE DECISION RECORD section
- [x] CHK-101 [P1] Both ADRs read `Accepted`
- [x] CHK-102 [P1] Each ADR names its rejected alternative and why
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-110 [P1] NFR-P01: the packager check of the bots skill took 1.09 s with the 2.4 GB `target/` present
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Coordinator | Merges the unit into `system-skilled-bots` | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
