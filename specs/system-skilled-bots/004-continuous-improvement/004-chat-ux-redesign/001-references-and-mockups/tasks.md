---
title: "Tasks: Phase 1: references-and-mockups"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "references and mockups tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: references-and-mockups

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
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Capture Claude Code in a tmux pane: the empty input, a typed draft, the `/` menu, a working spinner and a finished reply (`scratch/references/claude-code/`). Verify: `ls scratch/references/claude-code/*.ans | wc -l` prints at least 5. Evidence: 8 captures in `scratch/references/claude-code/`.
- [x] T002 [P] Read Warp's clone for the input block, the transcript blocks and the status line, and list each pattern with its file and licence (`scratch/references/index.md`). Verify: `rg -c '^\| ' scratch/references/index.md` prints at least 6. Evidence: `rg -c '^\| ' scratch/references/index.md` printed 31.
- [x] T003 [P] Capture today's bots chat at 132x30 and 80x24 from the release binary on the stub (`scratch/references/today/`). Verify: `ls scratch/references/today/*.ans | wc -l` prints at least 4. Evidence: 8 frames in `scratch/references/today/`, drawn by bots-ui 0.1.0 at `d124e9cb6bc`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T004 Copy the 009 renderer and point its fallback font at JetBrainsMono Nerd Font (`scratch/mockups/render.py`). Verify: rendering today's 132x30 capture writes one PNG. Evidence: `render.py` drew today's 132x30 frame to one 2358x1200 PNG.
- [x] T005 Draw two or three directions for the input box, transcript, working line and typing at 132x30 and 80x24 (`scratch/mockups/frames/`). Verify: `ls scratch/mockups/*.png | wc -l` prints at least 6. Evidence: `ls scratch/mockups/*.png | wc -l` printed 7.
- [x] T006 Draw each direction's edge frames: empty chat, a ten-line draft, a reply taller than the window, a failed send and the ASCII fallback (`scratch/mockups/frames/`). Verify: each direction has five edge PNGs. Evidence: each of A, B and C has 5 edge PNGs in `scratch/mockups/frames/`.
- [x] T007 Write the index comparing each direction with its references and its row cost (`scratch/mockups/index.md`). Verify: `rg -c '^## ' scratch/mockups/index.md` prints at least 3. Evidence: `rg -c '^## ' scratch/mockups/index.md` printed 5.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T008 Send the pictures to the operator and ask for a pick, including the own-window terminal (Terminal.app is the only one installed). Verify: the parent decision record holds the answer word for word. Evidence: Q186 in the parent `decision-record.md`, with the answers word for word.
- [x] T009 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`. Evidence: `validate.sh --strict` printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the operator picked direction C (Q186)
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

- [x] CHK-001 [P0] `spec.md` holds the phase's requirements: `rg -c '^\| REQ-' spec.md` prints 3.
- [x] CHK-002 [P0] `plan.md` holds the approach: capture the references, draw the directions, then ask the operator.
- [x] CHK-003 [P1] The tools the phase needs were at hand: tmux for the Claude Code capture (T001), the release binary for today's frames (T003) and JetBrainsMono Nerd Font for the renderer (T004).
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] N/A: the phase changes no crate or runtime file, as the parent's decision D1 requires before the operator's pick. Its only script is the renderer copy under `scratch/mockups/`, which `T004` checks by rendering.
- [x] CHK-011 [P0] N/A: no app code changed, for the reason in CHK-010.
- [x] CHK-012 [P1] N/A: no app code changed, for the reason in CHK-010.
- [x] CHK-013 [P1] N/A: no app code changed, for the reason in CHK-010.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met: AC-001 to AC-003 read `Met` in `acceptance-criteria.md`.
- [x] CHK-021 [P0] The manual check is the operator's own look: the operator saw the directions and picked C (Q186 in the parent's `decision-record.md`).
- [x] CHK-022 [P1] The edge cases are drawn: each direction has its empty chat, ten-line draft, reply taller than the window and ASCII frames (T006).
- [x] CHK-023 [P1] The error case is drawn: each direction has its failed-send frame (T006).
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No capture holds a key, token or account name: `rg -i 'key|token|@' scratch/references` finds none in cell text. Evidence: the Claude Code captures match nothing. In today's frames the only matches are the stub's `@digest` mention, the footer's "every key" and a reply's "the cache key.", none of them a credential.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec, plan and tasks agree: `validate.sh --strict` on this folder prints `RESULT: PASSED`.
- [x] CHK-041 [P1] N/A: no app code changed, for the reason in CHK-010.
- [x] CHK-042 [P2] N/A: the phase adds no README; its two indexes are `scratch/references/index.md` and `scratch/mockups/index.md`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Every capture and picture is under `scratch/`, and the folder root holds only the packet docs.
- [x] CHK-051 [P1] N/A: `scratch/` keeps the references and mockups on purpose, because AC-001 and AC-002 count them and the operator's pick cites them.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 7 | 7/7 |
| P1 Items | 9 | 9/9 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



