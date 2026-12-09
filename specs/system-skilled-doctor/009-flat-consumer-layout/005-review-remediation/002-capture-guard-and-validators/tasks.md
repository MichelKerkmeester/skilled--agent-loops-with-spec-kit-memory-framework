---
title: "Tasks: Phase 2: capture-guard-and-validators"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "capture guard and validators tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: capture-guard-and-validators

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

`E` is `.skilled/commands/doctor/scripts/overlay-engine.cjs`. `TS` is `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs`. `TF` is `.skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs`. `TW` is `.skilled/commands/doctor/scripts/tests/overlay-engine-strict-writes.test.cjs`. `R` is `.skilled/skills/system-skilled-doctor/references/overlays.md`. `SUITE` is `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs`. `GUARD` is the existing test `token-named paths pass only when a manifest entry names them exactly, and .env never does` in `$TS`. Each test task runs before its fix task, on the engine as the previous task left it.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the suite count after phase 1 (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 592`, `fail 0` and exits 0. Evidence: `$SUITE` printed `tests 592`, `pass 592`, `fail 0`, exit 0, before any edit.
- [x] T002 Rerun the three probes on the unchanged engine (`scratch/`). Verify: `TMPDIR=$(mktemp -d /tmp/tokenizer-XXXX) node --test scratch/token-and-case-probe.test.cjs` prints `CAPTURE relative code=2`, `node --test scratch/state-key-probe.test.cjs` prints `LINKS code=0 no state refusal`, and `node --test scratch/marked-section-repro.test.cjs` prints `[overlay-engine] live file is missing the begin marker`. Evidence: with `TMPDIR` a fresh `tokenizer-XXXX` folder in the session scratchpad, the token probe printed `CAPTURE relative code=2 refuse: protected capture path: directory-live/readme.md`. The state probe printed `FILES code=2 [overlay-engine] sync-state.json has an invalid file entry: ../escape` and `LINKS code=0 no state refusal`. The marked probe printed `STATUS code=1`, `live-edited marked.md`, `CAPTURE code=2` and `[overlay-engine] live file is missing the begin marker`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add the test `capture takes a file under a token-named folder` (`$TS`): a `directory` entry whose destination holds `design-tokens/readme.md`, applied, hand-edited, then captured once by relative path and once by absolute path. In `GUARD`, flip the `tokens/readme.md` row to `false` and add a `false` row for an absolute input under a `tokenizer-service` ancestor. Verify: `node --test --test-name-pattern="token" $TS` prints `fail 2`. Evidence: on the engine before T004 it printed `tests 2`, `pass 0`, `fail 2`. `GUARD` failed on the `tokens/readme.md` row (`actual: true`, `expected: false`), and the new test failed with `refuse: protected capture path: directory-live/design-tokens/readme.md` (`actual: 2`, `expected: 0`).
- [x] T004 Test the token rule with `isTokenName` (`$E`, `isCaptureRestricted`). Verify: `node --test --test-name-pattern="token" $TS` prints `fail 0`, and every token-named row in `GUARD` still asserts `true` for a walked entry. Evidence: `tests 2`, `pass 2`, `fail 0`, exit 0. The `GUARD` loop still asserts `true` for each of the eight token-named rows under the walked entry, and the existing test `guard resolves cwd-relative paths and capture refuses ...` still refuses `directory-live/access-token.txt` in the full suite.
- [x] T005 Add `isRefusedAdoptName` rows to `GUARD` (`$TS`): `false` for a token-named name ending in each of `.md`, `.css`, `.ts`, `.js`, `.cjs`, `.mjs`, `.svelte`, and `true` for `api-token.json` and `.env.local`. Verify: `node --test --test-name-pattern="token-named paths" $TS` prints `fail 1` with `isRefusedAdoptName is not a function`. Evidence: `tests 1`, `pass 0`, `fail 1`, exit 1, with `TypeError [Error]: engine.isRefusedAdoptName is not a function`.
- [x] T006 Export `isRefusedAdoptName` (`$E`, the export list). Verify: `node --test --test-name-pattern="token-named paths" $TS` prints `fail 0`. Evidence: `tests 1`, `pass 1`, `fail 0`, exit 0.
- [x] T007 [P] Name the seven adopt extensions in the adopt paragraph (`$R:359`). Verify: `rg -n "\.svelte" $R` prints a line in that paragraph, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $R` prints `Total issues: 0`. Evidence: `rg` printed line 359, the adopt paragraph, which now reads `a token-named file that does not end in .md, .css, .ts, .js, .cjs, .mjs or .svelte`. `validate_document.py` printed `VALID` and `Total issues: 0`.
- [x] T008 Add `..\\..\\secrets\\github-token.txt` and a null-byte value to the `protectedPaths` refusal loop (`$TF`, the test at `:585`). Verify: `node --test --test-name-pattern="protectedPaths value that escapes" $TF` prints `fail 1`. Evidence: `tests 1`, `pass 0`, `fail 1`, exit 1, failing on the backslash row (`actual: 1`, `expected: 2`, status printed no `protectedPaths` line). The null-byte row run alone on the same engine from a scratch probe (since deleted) printed `NULL code=1 namesProtectedPaths=false`, so it fails on its own too.
- [x] T009 Refuse a `protectedPaths` value holding `\0` or `\`, or absolute by `path.win32.isAbsolute` (`$E`, `protectedPathsFor`). Verify: `node --test --test-name-pattern="protectedPaths value that escapes" $TF` prints `fail 0`. Evidence: `tests 1`, `pass 1`, `fail 0`, exit 0.
- [x] T010 [P] Add the backslash and null-byte refusals to the `protectedPaths` sentence (`$R:199`). Verify: `rg -n "protectedPaths. value that points outside" $R` prints a line that names a backslash and a null byte. Evidence: `rg` printed line 200: `... an absolute path in either the POSIX or the Windows form, a value with a backslash or a null byte, an empty value or a .env name is refused before anything is read.`
- [x] T011 Add the test `a state file whose link, item, set or key map names an unsafe path is refused` (`$TS`): write `../escape` into each map in turn and run `status`. Verify: `node --test --test-name-pattern="unsafe path is refused" $TS` prints `fail 1`. Evidence: `tests 1`, `pass 0`, `fail 1`, exit 1, on the `links` row: `actual: 0`, `expected: 2`, status printed `in-sync=6 ...` with no state refusal.
- [x] T012 Run the `files` key test on the keys of `links`, `items`, `sets` and `keys` too (`$E`, `loadState`). Verify: `node --test --test-name-pattern="unsafe path is refused" $TS` prints `fail 0`. Evidence: `tests 1`, `pass 1`, `fail 0`, exit 0. The refusal reads `sync-state.json has an invalid link entry: ../escape` (and `item`, `set`, `key` for the other maps), and the rerun state probe now prints `LINKS code=2`.
- [x] T013 Add the test `a marked-section destination holding its base copy waits for apply` (`$TS`): drop `pinnedSha256` from `marked-block`, apply, restore `marked.md` to `# Header\n`, then run `status` and `apply`. Verify: `node --test --test-name-pattern="holding its base copy" $TS` prints `fail 1`, because `status` prints `live-edited marked.md`. Evidence: `tests 1`, `pass 0`, `fail 1`, exit 1, because `status` printed `live-edited marked.md ... fix: ... apply --capture marked.md`.
- [x] T014 Read a live file equal to the entry's base copy as `overlay-edited` (`$E`, `classifyDestination` and its caller). Verify: `node --test --test-name-pattern="holding its base copy" $TS` prints `fail 0`, with no `live-edited` line and `apply` exiting 0 with the block back in `marked.md`. Evidence: `tests 1`, `pass 1`, `fail 0`, exit 0. `status` prints `overlay-edited marked.md` and no `live-edited` line, `apply` exits 0, and `marked.md` holds the block again. `analyze` passes the entry's base copy to `classifyDestination` as `baseBytes`.
- [x] T015 Add the test `a capture of a marked-section file without its markers refuses with a Next line` (`$TS`): apply, replace `marked.md` with text that has no markers, then capture it. Verify: `node --test --test-name-pattern="without its markers" $TS` prints `fail 1`, because the output is `[overlay-engine] live file is missing the begin marker`. Evidence: [DEVIATION: the planned shape cannot fail after T014] Markers deleted by hand already reach a clean refusal on the engine T014 left (the planner blocks the entry, so the capture never calls `extractMarkedSection`), and the base-copy shape that threw is now `overlay-edited`. The test keeps the hand-deleted-markers case and adds the one shape that still threw: a placed block left below its `insertBefore` line and edited by hand. On the engine before T016 it printed `tests 1`, `pass 0`, `fail 1`, exit 1, with the output `[overlay-engine] live file is missing the insertBefore line`.
- [x] T016 Turn a missing marker in a capture into a `refuse:` line, a reason line and a `Next:` line with exit 2 (`$E`, `captureUnderLock`). Verify: `node --test --test-name-pattern="without its markers" $TS` prints `fail 0`. Evidence: `tests 1`, `pass 1`, `fail 0`, exit 0. The capture prints `refuse: marked.md has no block to capture: live file is missing the insertBefore line`, a reason line and a `Next:` line that reruns the capture, exits 2 and leaves the overlay source unchanged. Any other error from `extractMarkedSection` is rethrown.
- [x] T017 Add the test `pre-commit names only the restore remedy for a path adopt refuses` (`$TW`, on the git fixture of the test at `:492`): stage unowned changes to `.env.sample` and `api-token.json`. Verify: `node --test --test-name-pattern="path adopt refuses" $TW` prints `fail 1`, because the output holds `apply --adopt .env.sample`. Evidence: `tests 1`, `pass 0`, `fail 1`, exit 1, because the output held `apply --adopt` for both staged paths.
- [x] T018 Leave out the `apply --adopt` line when `isRefusedAdoptName(change.key)` is true, and print the restore line as the `Next:` line (`$E`, `commandPreCommit`). Verify: `node --test --test-name-pattern="pre-commit" $TW` prints `fail 0`. Evidence: `tests 8`, `pass 8`, `fail 0`, exit 0. For a name adopt refuses, the reason line says adopt never takes a name that may hold a credential and the `Next:` line is `Next: drop it: git -C <tree> restore --staged -- <path>`.
- [x] T019 Close R1-P2-001 with the probe and change no code (`scratch/token-and-case-probe.test.cjs`). Verify: `TMPDIR=$(mktemp -d /tmp/plain-XXXX) node --test scratch/token-and-case-probe.test.cjs` prints `BELOW STATUS code=1 escapes=false` and `ROOT-CASE STATUS code=1 escapes=false`, and both lines are quoted in `implementation-summary.md`. Evidence: with `TMPDIR` a fresh `plain-XXXX` folder in the session scratchpad, the probe printed `BELOW STATUS code=1 escapes=false` and `ROOT-CASE STATUS code=1 escapes=false`, `tests 3`, `pass 3`, `fail 0`, exit 0. No engine code changed for this. Both lines are quoted in `implementation-summary.md`.
- [x] T024 Add the test `a set on a ./-prefixed destination is recorded, loads again and returns to the pin` (`$TS`), and extend the unsafe-path test with `a/../../escape`, `/etc/escape`, `C:/escape`, a backslash key and a null-byte key in each of the four maps. Verify: each test fails on the engine T012 left. Evidence: the new test printed `fail 1`, exit 1, with `[overlay-engine] sync-state.json has an invalid set entry: ./baseline.json` (`actual: 2`, `expected: 0`), so the engine refused a state file it wrote. The extended test printed `fail 1`, exit 1, on `links "C:/escape"` with `actual: 0`, `expected: 2`.
- [x] T025 Judge the link, item, set and key map keys by where they lead (`$E`, `loadState`): refuse a backslash, a null byte, an absolute path in either dialect, or a key whose `path.posix.normalize` form is `.`, `..` or starts with `../`. The `files` map keeps its segment test and gains the same checks. The write side and every reader are unchanged, so a state file keyed by the raw manifest destination loads as before. Verify: both tests print `fail 0`. Evidence: `tests 2`, `pass 2`, `fail 0`, exit 0.
- [x] T027 Add `C:escape`, a drive-relative key, to the unsafe-path test (`$TS`) and to the `protectedPaths` refusal loop (`$TF`). Verify: both tests fail on the engine T025 left. Evidence: the unsafe-path test failed on `links "C:escape"` with `actual: 0`, `expected: 2`, status printing `in-sync=6 ...`. The `protectedPaths` test failed on `C:escape` with `actual: 1`, `expected: 2`, status printing `overlay-edited guarded.txt` and no refusal. `path.win32.isAbsolute('C:escape')` is false, so neither check caught it.
- [x] T028 Refuse any value matching `/^[A-Za-z]:/` (`$E`, the new `DRIVE_PREFIX` constant, used in `loadState`'s `leavesTree` and in `protectedPathsFor`). Verify: both tests print `fail 0`. Evidence: both passed, in the five-test run quoted under T030.
- [x] T029 Add the test `capture refuses a live-only file under a token-named folder the overlay holds no copy of` (`$TS`): a live-only `directory-live/tokens/prod.json` holding `{"token":"ghp_REAL"}` shows as `live-edited`, and its capture must exit 2 with `refuse: protected capture path: directory-live/tokens/prod.json` and the `Next:` line, leaving no copy in the overlay folder. In `GUARD`, the `tokens/readme.md` row now asserts `true` while the overlay holds no copy and `false` once it does. Verify: both fail on the engine T028 left. Evidence: the new test failed with `captured directory-live/tokens/prod.json`, `actual: 0`, `expected: 2`, after its `live-edited` precondition passed. `GUARD` failed on `no overlay copy yet`, `actual: false`, `expected: true`.
- [x] T030 Refuse a capture under a token-named folder while the overlay holds no copy of the file (`$E`, `isCaptureRestricted`). The file-name test, the `.env` test and the exact-record escape are unchanged. Only the folders of the tree-relative key and of the overlay-relative source path are tested, so a token-named folder above the tree never refuses. Verify: the four tests from T027 and T029 and `capture takes a file under a token-named folder` print `fail 0`. Evidence: `node --test --test-name-pattern=... $TS $TF` printed `tests 5`, `pass 5`, `fail 0`, exit 0. The `design-tokens/readme.md` test writes its source copy first, so it still captures by relative and absolute path with no change to that test.
- [x] T031 [P] State the capture rule after the `protectedPaths` sentence, and name the drive-relative refusal in that sentence (`$R:200-202`). Verify: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $R` prints `Total issues: 0`. Evidence: `VALID`, `Document type: reference`, `Total issues: 0`. `hvr_scan.py` printed hard blockers 2 and mechanical deductions -27 on both `HEAD` and the edited file. The version moved to `1.0.64.0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T020 Run the sk-code checks on the changed code files (`$E`, `$TS`, `$TF`, `$TW`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files $E $TS $TF $TW` exits 0, and `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh <file>` prints nothing and exits 0 for each file. Evidence: `quality-gate.cjs --files <file>`, run once per file, printed `gate: NO_BLOCKER_FOUND`, `exit_code: 0` and a summary of zero P0, P1 and P2 findings for all four files. `check-comment-hygiene.sh <file>`, run by direct execution once per file, printed nothing and exited 0 for all four, and the same checker printed a `[spec path reference]` finding and exit 1 on a scratch control file holding a finding id (since deleted).
- [x] T021 Confirm no finding id reached the code (`$E`, `$TS`, `$TF`, `$TW`). Verify: `rg -n "R[0-9]+-(P[0-9]|REFINE)-[0-9]{3}" $E $TS $TF $TW` prints nothing and exits 1. Evidence: `rg` printed nothing and exited 1. The same pattern matched `// R1-P1-002` piped on stdin, exit 0, so the pattern does find an id.
- [x] T022 Validate the edited reference (`$R`). Verify: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $R` prints `Total issues: 0`. Evidence: `validate_document.py` printed `VALID`, `Document type: reference`, `Total issues: 0`.
- [x] T023 Run the whole suite on the final state (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 597`, `pass 597`, `fail 0` and exits 0. The delta from T001 is the five new tests. Evidence: `$SUITE` printed `tests 597`, `pass 597`, `fail 0`, exit 0. The delta from T001 is +5 tests, the five new ones, and no test failed.
- [x] T026 Rerun the checks after T025 (`$E`, `$TS`, the suite). Verify: `$SUITE` prints `tests 598`, `pass 598`, `fail 0`, and `quality-gate.cjs` and `check-comment-hygiene.sh` pass on `$E` and `$TS`. Evidence: `$SUITE` printed `tests 598`, `pass 598`, `fail 0`, exit 0, six tests over the T001 baseline. `quality-gate.cjs --files` printed `gate: NO_BLOCKER_FOUND`, `exit_code: 0`, zero findings, for each file. `check-comment-hygiene.sh` printed nothing and exited 0 for each, `node --check` exited 0, and the finding-id `rg` exited 1.
- [x] T032 Rerun the checks after T030 (`$E`, `$TS`, `$TF`, the suite with the phrase-reach test). Verify: `$SUITE .skilled/commands/doctor/scripts/tests/doctor-phrase-reach.test.cjs` prints `fail 0`, and `quality-gate.cjs` and `check-comment-hygiene.sh` pass on each changed file. Evidence: before any edit the command printed `tests 602`, `pass 601`, `fail 1`, the one failure being the phrase-reach test phase 4 fixes. On the final state it printed `tests 603`, `pass 603`, `fail 0`, exit 0, the one new test being T029's. `quality-gate.cjs --files <file>`, once per file, printed `gate: NO_BLOCKER_FOUND` with exit 0 for `$E`, `$TS` and `$TF`. `check-comment-hygiene.sh <file>`, run directly, printed nothing and exited 0 for each. `node --check $E` exited 0, and an id scan of the added lines exited 1.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Each test task recorded its failing run before the fix task that follows it
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Review report**: `../../004-alignment-remediation/review/review-report.md`
<!-- /ANCHOR:cross-refs -->

---
