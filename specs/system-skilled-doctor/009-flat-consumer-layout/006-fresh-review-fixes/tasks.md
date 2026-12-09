---
title: "Tasks: Fresh review fixes: seven overlay engine findings"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "fresh review fixes tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Fresh review fixes: seven overlay engine findings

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

`E` is `.skilled/commands/doctor/scripts/overlay-engine.cjs`. `T` is `.skilled/commands/doctor/scripts/tests/`. `TS`, `TR` and `TF` are `overlay-engine-sync.test.cjs`, `overlay-engine-repin.test.cjs` and `overlay-engine-fixes.test.cjs` in `T`. `SUITE` is `node --test overlay-engine-*.test.cjs doctor-overlay-contract.test.cjs`, run from `T`. Every fail-first run below is `node --test --test-name-pattern="<name>" <file>` from `T` with `E` still unchanged for that finding.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the suite baseline before any edit (`T`). Verify: `$SUITE` prints `tests 600`, `pass 600`, `fail 0` and exits 0. Evidence: `$SUITE` printed `tests 600`, `pass 600`, `fail 0`, exit 0, in 53 s, before any edit.
- [x] T002 Record the starting `git status --short` and keep a copy of `E` outside the repository (`E`). Verify: the copy's `shasum` equals `git show HEAD:$E | shasum`. Evidence: `git status --short` listed six modified and two untracked paths, none of them in this packet's scope. The copy at the session scratchpad and `git show HEAD:$E` both hash to `7629bc03e75f`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add the test `a marked-section capture refuses live text after the block that apply would drop` (`$TS`). Verify: on the unchanged `E` it fails because the capture exits 0. Evidence: on the unchanged `E` it printed `✖` with `AssertionError [ERR_ASSERTION]: captured marked.md`, `actual: 0`, `expected: 2`.
- [x] T004 Refuse a marked-section capture whose live text differs from the rebuild around the captured block, with a `Next:` line (`E`, `captureUnderLock`). Verify: the T003 test passes. Evidence: `node --test --test-name-pattern="a marked-section capture refuses live text" $TS` printed `pass 1`, `fail 0`. The marked-section planner now builds its rebuild through the same `rebuildAroundBlock` the capture checks against.
- [x] T005 Add the tests `a re-pin replaces a folder upstream now ships as a file` and `... as a link`, each with a rollback step, plus `a re-pin still refuses a folder upstream now ships as a file while it holds a project file` (`$TR`). Verify: on the unchanged `E` the first two fail with exit 2 and the `is not in the old pin` refusal, and the third passes. Evidence: on the unchanged `E` both replace tests printed `AssertionError [ERR_ASSERTION]: refuse: unowned .skilled/x is not in the old pin, and the tree holds its own copy there` with `actual: 2`, `expected: 0`; the refuse test passed.
- [x] T006 Treat a live folder that holds only paths the run deletes as upstream's in `unownedDrift`, `treeShapeProblems` and `writeBackup` (`E`). Verify: the three T005 tests pass. Evidence: the three T005 tests printed `pass 3`, `fail 0`, each replace test including its rollback step.
- [x] T007 Add the test `a link a person adds inside a directory overlay reads live-edited and stops apply` (`$TS`). Verify: on the unchanged `E` it fails because `status` does not print `live-edited` for the link. Evidence: on the unchanged `E` it failed with `The input did not match the regular expression /^live-edited directory-live\/my-link ...` and an input that reads `overlay-edited directory-live/readme.md` and `in-sync=5`.
- [x] T008 Give an undesired live link in a directory overlay an output read by its target, and let capture copy a link as a link (`E`, `planDirectoryOverlay`, `analyze`, `captureUnderLock`). Verify: the T007 test passes. Evidence: `node --test --test-name-pattern="a link a person adds inside a directory overlay" $TS` printed `pass 1`, `fail 0`.
- [x] T009 Add the test `a mode change in a source or in the manifest reaches an existing destination` (`$TS`). Verify: on the unchanged `E` it fails because `status` exits 0 after the source `chmod`. Evidence: on the unchanged `E` it failed with `AssertionError [ERR_ASSERTION]: in-sync=6 overlay-edited=0 live-edited=0 both-changed=0 upstream-moved=0 cannot-apply=0` and `expected: 1`.
- [x] T010 Compare mode where an output names one, in every planner's no-write test and in `classifyDestination`, and `chmod` a given mode in `writeFile` (`E`). Verify: the T009 test passes. Evidence: `node --test --test-name-pattern="a mode change in a source or in the manifest" $TS` printed `pass 1`, `fail 0`. A skill-root retained file keeps its own live mode.
- [x] T011 Add the test `a json-entry set on a key the live file holds twice is refused with the key named` (`$TF`). Verify: on the unchanged `E` it fails because `apply` exits 0 and edits the first copy. Evidence: on the unchanged `E` it failed with `AssertionError [ERR_ASSERTION]: 1 changed`, the apply output, because apply exited 0.
- [x] T012 Walk every `planOperation` edit path with a lookup that throws on a repeated key, and give the reason its `Next:` line in `jsonEntryRemedy` (`E`). Verify: the T011 test passes. Evidence: `node --test --test-name-pattern="a json-entry set on a key the live file holds twice" $TF` printed `pass 1`, `fail 0`, with `cannot-apply settings.json` and `key "mode" appears 2 times` in the status.
- [x] T013 Add the test `a re-pin that fails in its backup step prints no rollback line and keeps no run folder` (`$TR`). Verify: on the unchanged `E` it fails on the `rollback:` line. Evidence: on the unchanged `E` it failed with `The input was expected to not match the regular expression /^rollback: node \.skilled\/commands\/doctor\/scripts\/overlay-engine\.cjs repin --rollback (\S+)/m`.
- [x] T014 Print the rollback line only after a backup, remove a failed backup's run folder, and split the backup refusal's remedy by path group (`E`, `repinUnderLock`, `writeBackup`). Verify: the T013 test passes. Evidence: `node --test --test-name-pattern="a re-pin that fails in its backup step" $TR` printed `pass 1`, `fail 0`, including the rerun after the printed `mv`, which exited 0.
- [x] T015 Add the test `apply, capture and adopt read the manifest once the lock is held` (`$TF`). Verify: on the unchanged `E` it fails because apply writes from the manifest read before the lock. Evidence: split into three tests, `apply reads ...`, `capture reads ...` and `adopt reads the manifest once the lock is held`. On the unchanged `E` they failed with `actual: 'overlay one\n'` against `'overlay two\n'`, `actual: 'directory one\n'` against `'hand edit\n'`, and `multiple overlays own the same destination: .skilled/extra.md` with `actual: null`, `expected: 2`.
- [x] T016 Move `loadManifest` inside the `withLock` callback of `commandApply`, `commandCapture` and `commandAdopt` (`E`). Verify: the T015 test passes. Evidence: `node --test --test-name-pattern="reads the manifest once the lock is held" $TF` printed `pass 3`, `fail 0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T017 Rerun the reviewer's probes against the fixed engine (`E`). Verify: the marked capture refuses, the folder-to-file re-pin exits 0, the link survives apply, the mode reaches the destination, and the failed backup prints no `rollback:` line. Evidence: p2 printed `exit=2` and `refuse: doc.md has text outside its block that apply would not keep` with the fragment unchanged; p3 printed `RESULT: PASSED`, `exit=0` and a file at `.skilled/x`; p1 printed `live-edited live/my-link` and `link still there? true` (its later chmod step stays blocked by that link, so the mode fix rests on the T009 test); p4 printed `Next: mv .../gen.fifo .../gen.fifo.keep`, no `rollback:` line and an empty run folder list; p5 printed `key "mode" appears 2 times` and left the file as it was.
- [x] T018 Run the sk-code checks on the changed files (`E`, `$TS`, `$TR`, `$TF`). Verify: `quality-gate.cjs --files <file>` prints no blocker, and `check-comment-hygiene.sh <file>` prints nothing, for each file. Evidence: `quality-gate.cjs --files <file>` printed `"gate": "NO_BLOCKER_FOUND"`, exit 0, for each of the four files; `check-comment-hygiene.sh <file>` printed nothing and exited 0 for each; `verify_alignment_drift.py --root .skilled/commands/doctor/scripts` printed `[alignment-drift] PASS`, `Errors: 0`.
- [x] T019 Reread `.skilled/commands/doctor/overlay.md` against the new behavior (`.skilled/commands/doctor/overlay.md`). Verify: every step it states is still true, or the one step that is not is corrected. Evidence: step 16 says the route shows the rollback line when the run fails after its backup, which the engine now does and no longer does before one. Steps 2 and 7 stay true. No edit to `overlay.md`.
- [x] T020 Run the whole suite on the final state (`T`). Verify: `$SUITE` prints `fail 0` and a count of 600 plus the new tests, and exits 0. Evidence: `$SUITE` printed `tests 611`, `pass 611`, `fail 0`, `cancelled 0`, exit 0. Delta from T001: +11 tests, the eleven new ones.
- [x] T021 Compare `git status --short` with the T002 list (repository root). Verify: the only new entries are this packet's folder and the files in `spec.md`'s Files to Change table. Evidence: beside the T002 list, the new entries are `E`, `$TS`, `$TR`, `$TF`, this folder, `../spec.md` (the phase map row) and `../graph-metadata.json` (written by the continuity writer's parent pointer). Five modified files under `.skilled/skills/system-spec-kit/runtime/` also appeared; this run never opened them for writing, so another session in this checkout changed them.
- [x] T022 Act on the post-execution `@review` (REQUESTED_CHANGES, one P1) (`E`, `$TF`, `$TS`). Verify: a test with a key repeated below an array index fails first, then passes, and `$SUITE` prints `fail 0`. Evidence: `a json-entry set below an array index refuses a key the item holds twice` failed first with `AssertionError [ERR_ASSERTION]: 1 changed`, because apply edited the first `cfg` copy; `editNodeAtPath` now steps through array items and checks each object below them, and the test passes. The review's P2 on the link remedy was also fixed: the link test now expects `, or rm <path> if the overlay stopped shipping it`, failed first, and passes. `$SUITE` printed `tests 612`, `pass 612`, `fail 0`, exit 0. The review's other P2, a person's chmod inside a directory overlay reading as `overlay-edited`, is recorded under Known Limitations.
- [x] T023 Act on the second `@review` (APPROVED, two P2) (`E`, `$TS`). Verify: a manifest mode written as a decimal 644 leaves an existing destination unchanged, failing first, and `$SUITE` prints `fail 0`. Evidence: `a manifest mode written as a decimal 644 leaves an existing destination as it is` failed first with `EACCES: permission denied` and exit 2, because the masked bits 0o204 left the file unreadable; `permissionBits` now returns null for a number above 0o777, and the test passes. `$SUITE` printed `tests 613`, `pass 613`, `fail 0`, exit 0. The other P2, the reason line for a dotenv-named refusal outside the copy group, is recorded under Known Limitations: the repository's env-secret guard blocks a fixture of that name.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Every new test recorded a failing line on the unchanged engine before its fix and a pass after it, except the folder-with-a-project-file guard, which passes on both engines by design
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decisions**: See `decision-record.md`
<!-- /ANCHOR:cross-refs -->

---
