---
title: "Tasks: Phase 1: capture-state-write"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "capture state write tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: capture-state-write

<!-- SPECKIT_LEVEL: 1 -->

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

`E` is `.skilled/commands/doctor/scripts/overlay-engine.cjs`. `TS` is `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs`. `TU` is `.skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs`. `SUITE` is `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs`. `NEW` is `--test-name-pattern="capture keeps"`. Every new test name starts with `capture keeps`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Record the suite baseline before any edit (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 590`, `pass 590`, `fail 0` and exits 0.
- [ ] T002 Confirm the capture write is the only hand-built state object (`$E`). Verify: `rg -n "writeStateIfChanged\(" $E` prints three call sites, and only the one in `captureUnderLock` omits `stateAfterWrites`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Add the test `capture keeps the setKeyOnItem keys an apply recorded` (`$TS`): an entry set with a `setKeyOnItem` on an item whose pinned copy lacks the key, apply, hand-edit another destination, capture it, then compare `state.keys` before and after. Verify: `node --test $NEW $TS` on the unchanged engine prints `fail 1`, with an assertion that `keys` is missing after the capture.
- [ ] T004 Add the test `capture keeps a regeneration a failed apply left pending` (`$TU`): a regenerate step that exits 3, apply, hand-edit `guarded.txt`, capture it, then read `status`. Verify: `node --test $NEW $TU` on the unchanged engine prints `fail 1`, because `status` exits 0 with `RESULT: PASSED`.
- [ ] T005 Pass the loaded state to the capture write, overriding only `files` and `pin` (`$E`, `captureUnderLock`). Any comment states the durable reason, that a capture owns only the captured hash, and names no finding id. Verify: `node --test $NEW $TS $TU` prints `pass 2`, `fail 0`.
- [ ] T006 Confirm the ux test also proves the rerun (`$TU`). Verify: the test's last step sets the step to exit 0, runs `apply`, and asserts exit 0 and no `REGEN` line in the next `status`, and `node --test $NEW $TU` prints `fail 0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T007 Rerun the measured repro against the fixed engine (`scratch/capture-state-repro.test.cjs`). Verify: `node --test scratch/capture-state-repro.test.cjs`, run from this folder, prints `AFTER fields=schemaVersion,pin,files,sets,keys,regeneratePending` and `STATUS AFTER code=1 REGEN    pending: rebuild | RESULT: FAILED`.
- [ ] T008 Run the sk-code checks on the changed files (`$E`, `$TS`, `$TU`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files $E $TS $TU` exits 0, and `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh <file>` prints nothing and exits 0 for each file.
- [ ] T009 Confirm the reference states the invariant the code now keeps (`.skilled/skills/system-skilled-doctor/references/overlays.md`). Verify: `rg -n -e "drops it on its next write" -e "must not write" .skilled/skills/system-skilled-doctor/references/overlays.md` prints the lines at `:75` and `:490`, which closes R2-REFINE-001 with no doc edit.
- [ ] T010 Run the whole suite on the final state (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 592`, `pass 592`, `fail 0` and exits 0. The delta from T001 is the two new tests.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Tasks T003 and T004 each recorded `fail 1` before T005 and a pass after it
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Review report**: `../../004-alignment-remediation/review/review-report.md`
<!-- /ANCHOR:cross-refs -->

---
