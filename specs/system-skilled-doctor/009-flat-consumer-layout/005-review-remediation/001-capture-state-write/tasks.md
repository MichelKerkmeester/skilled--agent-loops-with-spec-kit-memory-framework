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

- [x] T001 Record the suite baseline before any edit (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 590`, `pass 590`, `fail 0` and exits 0. Evidence: `$SUITE` printed `tests 590`, `pass 590`, `fail 0`, exit 0, before any edit.
- [x] T002 Confirm the capture write is the only hand-built state object (`$E`). Verify: `rg -n "writeStateIfChanged\(" $E` prints three call sites, and only the one in `captureUnderLock` omits `stateAfterWrites`. Evidence: `rg` printed the definition at `:988` and calls at `:5924` (spreads `stateAfterWrites`), `:5959` (`stateAfterWrites`) and `:6179` in `captureUnderLock`, the one hand-built literal.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add the test `capture keeps the setKeyOnItem keys an apply recorded` (`$TS`): an entry set with a `setKeyOnItem` on an item whose pinned copy lacks the key, apply, hand-edit another destination, capture it, then compare `state.keys` before and after. Verify: `node --test $NEW $TS` on the unchanged engine prints `fail 1`, with an assertion that `keys` is missing after the capture. Evidence: on the unchanged engine (`git diff` of `$E` empty) it printed `tests 1`, `pass 0`, `fail 1`, exit 1, with `AssertionError: the capture dropped the keys record` and `actual: undefined`.
- [x] T004 Add the test `capture keeps a regeneration a failed apply left pending` (`$TU`): a regenerate step that exits 3, apply, hand-edit `guarded.txt`, capture it, then read `status`. Verify: `node --test $NEW $TU` on the unchanged engine prints `fail 1`, because `status` exits 0 with `RESULT: PASSED`. Evidence: on the unchanged engine it printed `tests 1`, `pass 0`, `fail 1`, exit 1, with `actual: 0`, `expected: 1` and `RESULT: PASSED` in the status output.
- [x] T005 Pass the loaded state to the capture write, overriding only `files` and `pin` (`$E`, `captureUnderLock`). Any comment states the durable reason, that a capture owns only the captured hash, and names no finding id. Verify: `node --test $NEW $TS $TU` prints `pass 2`, `fail 0`. Evidence: `node --test $NEW $TS $TU` printed `tests 2`, `pass 2`, `fail 0`, exit 0. The comment names the durable reason and no id.
- [x] T006 Confirm the ux test also proves the rerun (`$TU`). Verify: the test's last step sets the step to exit 0, runs `apply`, and asserts exit 0 and no `REGEN` line in the next `status`, and `node --test $NEW $TU` prints `fail 0`. Evidence: the test rewrites the step to write `regen-ran.txt` and exit 0, asserts apply exit 0, the marker file present and no `REGEN` in the next `status`; `node --test $NEW $TU` printed `pass 1`, `fail 0`, exit 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Rerun the measured repro against the fixed engine (`scratch/capture-state-repro.test.cjs`). Verify: `node --test scratch/capture-state-repro.test.cjs`, run from this folder, prints `AFTER fields=schemaVersion,pin,files,sets,keys,regeneratePending` and `STATUS AFTER code=1 REGEN    pending: rebuild | RESULT: FAILED`. Evidence: printed `AFTER fields=schemaVersion,pin,files,sets,keys,regeneratePending` and `STATUS AFTER code=1 REGEN    pending: rebuild | RESULT: FAILED`, exit 0.
- [x] T008 Run the sk-code checks on the changed files (`$E`, `$TS`, `$TU`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files $E $TS $TU` exits 0, and `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh <file>` prints nothing and exits 0 for each file. Evidence: `quality-gate.cjs --files <file>`, one file per call, printed `gate: NO_BLOCKER_FOUND`, `exit_code: 0`, zero findings for each of the three files. `check-comment-hygiene.sh <file>` run directly printed nothing and exited 0 for each file.
- [x] T009 Confirm the reference states the invariant the code now keeps (`.skilled/skills/system-skilled-doctor/references/overlays.md`). Verify: `rg -n -e "drops it on its next write" -e "must not write" .skilled/skills/system-skilled-doctor/references/overlays.md` prints the lines at `:75` and `:490`, which closes R2-REFINE-001 with no doc edit. Evidence: `rg` printed `:75` (an older engine drops the `keys` record on its next write) and `:490` (a script must not write `sync-state.json`); no doc edit.
- [x] T010 Run the whole suite on the final state (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 592`, `pass 592`, `fail 0` and exits 0. The delta from T001 is the two new tests. Evidence: `$SUITE` printed `tests 592`, `pass 592`, `fail 0`, exit 0. Delta from T001: +2 tests, the two new ones.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Tasks T003 and T004 each recorded `fail 1` before T005 and a pass after it
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Review report**: `../../004-alignment-remediation/review/review-report.md`
<!-- /ANCHOR:cross-refs -->

---
