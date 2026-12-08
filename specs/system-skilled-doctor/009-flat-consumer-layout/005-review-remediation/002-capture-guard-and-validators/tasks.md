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

- [ ] T001 Record the suite count after phase 1 (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 592`, `fail 0` and exits 0.
- [ ] T002 Rerun the three probes on the unchanged engine (`scratch/`). Verify: `TMPDIR=$(mktemp -d /tmp/tokenizer-XXXX) node --test scratch/token-and-case-probe.test.cjs` prints `CAPTURE relative code=2`, `node --test scratch/state-key-probe.test.cjs` prints `LINKS code=0 no state refusal`, and `node --test scratch/marked-section-repro.test.cjs` prints `[overlay-engine] live file is missing the begin marker`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Add the test `capture takes a file under a token-named folder` (`$TS`): a `directory` entry whose destination holds `design-tokens/readme.md`, applied, hand-edited, then captured once by relative path and once by absolute path. In `GUARD`, flip the `tokens/readme.md` row to `false` and add a `false` row for an absolute input under a `tokenizer-service` ancestor. Verify: `node --test --test-name-pattern="token" $TS` prints `fail 2`.
- [ ] T004 Test the token rule with `isTokenName` (`$E`, `isCaptureRestricted`). Verify: `node --test --test-name-pattern="token" $TS` prints `fail 0`, and every token-named row in `GUARD` still asserts `true` for a walked entry.
- [ ] T005 Add `isRefusedAdoptName` rows to `GUARD` (`$TS`): `false` for a token-named name ending in each of `.md`, `.css`, `.ts`, `.js`, `.cjs`, `.mjs`, `.svelte`, and `true` for `api-token.json` and `.env.local`. Verify: `node --test --test-name-pattern="token-named paths" $TS` prints `fail 1` with `isRefusedAdoptName is not a function`.
- [ ] T006 Export `isRefusedAdoptName` (`$E`, the export list). Verify: `node --test --test-name-pattern="token-named paths" $TS` prints `fail 0`.
- [ ] T007 [P] Name the seven adopt extensions in the adopt paragraph (`$R:359`). Verify: `rg -n "\.svelte" $R` prints a line in that paragraph, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $R` prints `Total issues: 0`.
- [ ] T008 Add `..\\..\\secrets\\github-token.txt` and a null-byte value to the `protectedPaths` refusal loop (`$TF`, the test at `:585`). Verify: `node --test --test-name-pattern="protectedPaths value that escapes" $TF` prints `fail 1`.
- [ ] T009 Refuse a `protectedPaths` value holding `\0` or `\`, or absolute by `path.win32.isAbsolute` (`$E`, `protectedPathsFor`). Verify: `node --test --test-name-pattern="protectedPaths value that escapes" $TF` prints `fail 0`.
- [ ] T010 [P] Add the backslash and null-byte refusals to the `protectedPaths` sentence (`$R:199`). Verify: `rg -n "protectedPaths. value that points outside" $R` prints a line that names a backslash and a null byte.
- [ ] T011 Add the test `a state file whose link, item, set or key map names an unsafe path is refused` (`$TS`): write `../escape` into each map in turn and run `status`. Verify: `node --test --test-name-pattern="unsafe path is refused" $TS` prints `fail 1`.
- [ ] T012 Run the `files` key test on the keys of `links`, `items`, `sets` and `keys` too (`$E`, `loadState`). Verify: `node --test --test-name-pattern="unsafe path is refused" $TS` prints `fail 0`.
- [ ] T013 Add the test `a marked-section destination holding its base copy waits for apply` (`$TS`): drop `pinnedSha256` from `marked-block`, apply, restore `marked.md` to `# Header\n`, then run `status` and `apply`. Verify: `node --test --test-name-pattern="holding its base copy" $TS` prints `fail 1`, because `status` prints `live-edited marked.md`.
- [ ] T014 Read a live file equal to the entry's base copy as `overlay-edited` (`$E`, `classifyDestination` and its caller). Verify: `node --test --test-name-pattern="holding its base copy" $TS` prints `fail 0`, with no `live-edited` line and `apply` exiting 0 with the block back in `marked.md`.
- [ ] T015 Add the test `a capture of a marked-section file without its markers refuses with a Next line` (`$TS`): apply, replace `marked.md` with text that has no markers, then capture it. Verify: `node --test --test-name-pattern="without its markers" $TS` prints `fail 1`, because the output is `[overlay-engine] live file is missing the begin marker`.
- [ ] T016 Turn a missing marker in a capture into a `refuse:` line, a reason line and a `Next:` line with exit 2 (`$E`, `captureUnderLock`). Verify: `node --test --test-name-pattern="without its markers" $TS` prints `fail 0`.
- [ ] T017 Add the test `pre-commit names only the restore remedy for a path adopt refuses` (`$TW`, on the git fixture of the test at `:492`): stage unowned changes to `.env.sample` and `api-token.json`. Verify: `node --test --test-name-pattern="path adopt refuses" $TW` prints `fail 1`, because the output holds `apply --adopt .env.sample`.
- [ ] T018 Leave out the `apply --adopt` line when `isRefusedAdoptName(change.key)` is true, and print the restore line as the `Next:` line (`$E`, `commandPreCommit`). Verify: `node --test --test-name-pattern="pre-commit" $TW` prints `fail 0`.
- [ ] T019 Close R1-P2-001 with the probe and change no code (`scratch/token-and-case-probe.test.cjs`). Verify: `TMPDIR=$(mktemp -d /tmp/plain-XXXX) node --test scratch/token-and-case-probe.test.cjs` prints `BELOW STATUS code=1 escapes=false` and `ROOT-CASE STATUS code=1 escapes=false`, and both lines are quoted in `implementation-summary.md`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T020 Run the sk-code checks on the changed code files (`$E`, `$TS`, `$TF`, `$TW`). Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files $E $TS $TF $TW` exits 0, and `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh <file>` prints nothing and exits 0 for each file.
- [ ] T021 Confirm no finding id reached the code (`$E`, `$TS`, `$TF`, `$TW`). Verify: `rg -n "R[0-9]+-(P[0-9]|REFINE)-[0-9]{3}" $E $TS $TF $TW` prints nothing and exits 1.
- [ ] T022 Validate the edited reference (`$R`). Verify: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $R` prints `Total issues: 0`.
- [ ] T023 Run the whole suite on the final state (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `tests 597`, `pass 597`, `fail 0` and exits 0. The delta from T001 is the five new tests.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Each test task recorded its failing run before the fix task that follows it
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Review report**: `../../004-alignment-remediation/review/review-report.md`
<!-- /ANCHOR:cross-refs -->

---
