---
title: "Tasks: The open items the docs phase left"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "open items fixes tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: The open items the docs phase left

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

`C` is the crate, `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `DL` is `.skilled/skills/system-deep-loop/runtime`. `PB` is `.skilled/skills/system-skilled-bots/manual-testing-playbook`. `H` is this phase's `scratch/capture`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Measure the open items at `cd94e5bc204`. Verify: `git show HEAD:$C/src/layout/chat.rs | grep -n "at most five"` prints line 352, and `grep -n "two rules"` over the screens README prints lines 34 and 90. Done, quoted in `spec.md`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 [P] Correct the comment and the screens README (`$C/src/layout/chat.rs`, `$C/src/screens/README.md`). Verify: `rg -n "at most five" $C/src` and `rg -n "two rules" $C/src/screens/README.md` print nothing. Done.
- [x] T003 [P] Rewrite the quoted cells of the old bots column and turn marks from a live render (`$PB/terminal-screen/`). Verify: the playbook validator prints `PASS` with `violations=0`. Done in 14 scenarios.
- [x] T004 [P] Add `BOTS_GALLERY_NERD_FONT` to the gallery and a test for it, then retake the component pictures (`$C/tests/gallery.rs`). Verify: without the variable the 35 PNGs are byte-identical to the published ones. Done: same=35, and 4 PNGs changed with the variable set.
- [x] T005 [P] Add Apple Color Emoji as the last face of the shot renderer and retake shot 108 (`$H/render_wide.py`). Verify: 127 of 128 re-rendered shots are byte-identical, and 108 shows the rocket. Done.
- [x] T006 Run the first expansive deep review. Verify: a merged registry exists. Done: FAIL, 0 P0, 7 P1, 31 P2.
- [x] T007 Fix or refute each P0 and P1 finding of the first review. Verify: each one has a fixed or refuted line in `implementation-summary.md`. Done: the summary's round-one table gives all seven P1 findings a `Fixed:` line, and the first review had no P0. Each later round has its own fixed-or-refuted table there.
- [x] T011 Find why rounds eleven to thirteen lost lineages, from the runner code and the archived lineage state. Verify: `implementation-summary.md` names each cause with its file and line. Done: a model's claimed stamp decided completion, and pi's untrusted exit status hid a provider credit refusal behind `salvage_miss`.
- [x] T012 Replay the failed lineages' real records as tests and watch them fail on the unchanged runner (`$DL/tests/unit/lineage-timestamp-window.vitest.ts`, `fanout-run.vitest.ts`, `cli-guards-needs-input.vitest.ts`). Verify: the eight new tests fail before the fix. Done: 7 failed and 1 passed, the one pass being the anomaly test that pins behaviour kept on purpose.
- [x] T013 Judge a gateway-timed row on its commit time and read stderr for a provider refusal when a lineage has no artifact (`$DL/lib/deep-loop/lineage-timestamp-window.ts`, `$DL/scripts/fanout-run.cjs`, `$DL/scripts/lib/cli-guards.cjs`). Verify: the eight new tests pass. Done: 8 passed.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Run the crate suites and the frame script. Verify: `cargo test --release` has no `FAILED`, and `write-frames.sh` exits 0 with no `still failing:` line. Done: `cargo test --release` printed 16 suites `test result: ok` with 0 failed, as the summary's Verification table records. `write-frames.sh` was rerun on 2026-12-08 after the design doc fix: `WF_EXIT=0`, 0 `still failing:` lines, every suite `test result: ok` with 0 failed.
- [ ] T009 Run the expansive deep review again after each round's fixes, round after round, until one is clean. Verify: a round's merge reports 0 active P0 and 0 active P1 with no required gate failed. Open: rounds one to twenty-eight each reported P1 findings or lost coverage, round twenty-eight was the last (Q192), and the phase merged with this task open; AC-006 is waived by ADR-001, so AC-006 is `Unmet` and the next round runs after the latest round's fixes. The fleet was vibe and pi through round thirteen, then three vibe and four `opencode-go` lineages from round fourteen, because the DevPass credit pi uses returned a provider `402`.
- [x] T014 Run the whole deep-loop runtime suite and its typecheck. Verify: `npx vitest run --no-coverage` reports no failed test, and `npm run typecheck` exits 0. Done: `npm test` exit 0, 232 of 232 files and 4109 tests passed, 11 skipped, 0 failed.
- [x] T010 Validate this phase. Verify: `validate.sh <this folder> --strict` prints `RESULT: PASSED`. Done: rerun 2026-12-08 after the round-fifteen fixes, `Errors: 0  Warnings: 0` and `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`: T009 stays open until a review round is clean
- [x] No `[B]` blocked tasks remaining: no task carries `[B]`
- [x] Manual verification passed: the retaken pictures read as images. `composer.png`, `chat-status.png` and shot 108 show the icons and the rocket, as the summary's Verification table records
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Goal**: See `goal.md`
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
- [x] CHK-003 [P1] Dependencies identified and available: `cargo`, `python3` with Pillow and tmux on this Mac
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] This phase changed no `src/` behaviour: its own `src/` diff is doc comments in `src/layout/chat.rs`, `src/components/composer.rs` and `src/layout/palette.rs` and the screens README. The tree also holds the uncommitted build of the sibling phase `005-tellurion-picks` (three new modules and its screen behaviour across the other modified `src/` files), which 005 owns and its four children verified, and the two are committed together (see the scope clarification in `spec.md`). Evidence: the summary's Files Changed table and its round-fourteen row on the sibling build
- [x] CHK-011 [P0] `write-frames.sh` names no test as still failing: the 2026-12-08 rerun printed 0 `still failing:` lines and `WF_EXIT=0`
- [x] CHK-012 [P1] Code comments carry no spec, phase, task or finding ids: `rg` for a `BOT-`, `AC-`, `REQ-`, `CHK-` or `ADR-` id or a `specs/` path in a comment over the crate's `src` and `tests`, the three runner files and `render_wide.py` printed nothing, exit 1
- [x] CHK-013 [P1] The docs keep their structure and voice: no em dash, no semicolon. Evidence: the 77 prose lines this change added to the playbook that joined clauses with a semicolon were rewritten as two sentences or with a conjunction. A recount over every added playbook line outside code fences and backticks finds 0, a line-by-line diff against a snapshot shows only those 77 lines changed with every backtick span byte-identical, and the playbook validator prints `PASS` with `violations=0`
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met. Open: AC-006 is `Unmet` until a review round is clean
- [x] CHK-021 [P0] The gallery option is tested on and off: `tests/gallery.rs` tests both halves, and without the variable 35 of 35 PNGs came out byte-identical while 4 changed with it set, as the summary records
- [x] CHK-022 [P1] Edge cases tested: a glyph no face holds stops the renderer with its code point. The summary's round-one table records the guard raising `no face holds U+XXXX`, and round eight records `--self-test` printing `self-test ok`
- [ ] CHK-023 [P1] A deep review round reports no open P0 or P1 and no failed required gate. Open: round twenty-five reported none but left three questions unreviewed, round twenty-six reported 3 P1, round twenty-seven reported 11 P1 (six distinct) with two gates failed, and round twenty-eight, the last, reported 8 P1 (two distinct) with two gates failed; its two defects were fixed and the phase merged with this check open; waived by ADR-001
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets: the docs and scripts name no credential or token
- [x] CHK-031 [P0] Input validation implemented: N/A, test and capture tools only
- [x] CHK-032 [P1] Auth/authz working correctly: N/A, no service
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized: each task and checklist row matches `implementation-summary.md`, and the plan names repeated review rounds and the fleet each round ran on
- [x] CHK-041 [P1] Code comments adequate: the composer comment names the row cap
- [x] CHK-042 [P2] README updated: the screens README and both screenshot indexes
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only, and the `/tmp/bc.*` folders this phase made are removed. Done: the three review-run files at the repository root were moved out of the worktree to the session scratchpad. On the operator's yes of 2026-12-09 (Q190 in the parent's decision record) the 105 `/tmp/bc.*` folders from `capture.sh`, the 205,474 `bots-tui-*` folders and 196 `.err` files in `$TMPDIR` and the two moved root strays were deleted, and a recount finds 0 of each.
- [x] CHK-051 [P1] scratch/ keeps only the harness copy: it holds `.gitkeep` and `capture/`, the capture harness and its renderers
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 7/8 |
| P1 Items | 10 | 7/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-08
<!-- /ANCHOR:summary -->

---
