# Review Evidence: Phase 2: cli-clarity

One Fable medium review read `git diff bd3433033ee..6a295122689` against the REQ rows, the build goal's D1 to D7, this child's D-rows and the child-write bar. The coordinator relayed the result: 0 P0, 3 P1 and 8 P2, verdict `revise`. Each finding is fixed in its own commit after `6a295122689`, except P2-4, P2-10 and P2-11, which the coordinator ruled to record. Each fix row names the test that proves it and whether that test fails when the fix is reverted. A revert proof swapped in the pre-fix code or the review's mutation, ran the filtered tests, then restored the file and matched it with `cmp`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 6a295122689 | Whole-diff review of the build, with 0 P0, 3 P1 and 8 P2 | The row tests of S1, then one test per finding below | yes | fable | medium | revise |
| 224e04d1693 | P1-1: the install refusal missed a dotted id and a line naming the bot by its bare id, and kept only the first line of the one invariant | Four `IO-04 named checker refusal` cases in `installer.vitest.ts`: a dotted parse id, a bare-id skill line, a bare-id line as a second invariant and the joined detail. `installer.ts` reverted gives 4 failed | yes | fable | medium | fixed |
| 60578d56cef | P1-2: REQ-004 had no test at the CLI, because every CLI test passed the flag | `runs under the keyed tree when no flag is given` fails with `configured = undefined` in `skilledTreeFor`, and `runs under the flag tree when both the key and the flag are set` fails with the key before the flag | yes | fable | medium | fixed |
| 5ea2bf4611e, e8b326eecc0 | P1-3: 66 `ARCHITECTURE.md` citations of `bots.cjs` and `installer.ts` no longer named their code, and the Z3 fixes moved six citations in the contracts | None, docs. Each pair holds identical code text at its old and new line, and each file equals HEAD with its map applied | n/a | fable | medium | fixed |
| 47ed69785d7 | P2-4: the `skilledTree` key can steer one run folder write before approval, because `resolveRunFolder` runs before `checkApproval` in `runner.ts` | None. Known Limitation 4 in `implementation-summary.md` records it, and this phase does not own `runner.ts` | n/a | fable | medium | recorded |
| f37a85a348a | P2-5: `bots ui` ignored the key | `uses the key when no flag is given` in `IO-05 ui reads the skilledTree key` fails with `bots.cjs` reverted | yes | fable | medium | fixed |
| 248735db08a | P2-6: four `--json` refusal sites had no test | Three `IO-26 json refusal object` cases for activity, channel list and chat transcript. Each fails with its site turned back to prose | yes | fable | medium | fixed |
| a3631ab7e67 | P2-7: the `runner-unresolved` detail, the unlistable needs-you folder line and an empty `skilledTree` had no test | `refuses an unresolved runner with the path tried and the fix`, `prints the failed-read line when the needs-you folder cannot be listed` and the empty and blank key assertions each fail with their change reverted. The `installer.ts:580` detail cannot be reached by a test, as deviation 9 records | yes | fable | medium | fixed |
| db4175853c5 | P2-8: a `not.toContain('did not read')` assertion could no longer fail | The assertion now names `read failed`, and fails when every routine prints the failed-read line | yes | fable | medium | fixed |
| f7a4ed2b258 | P2-9: the test inventory had no row for `cli-json-error.vitest.ts` | None, docs. `rg -n 'cli-json-error.vitest.ts' .skilled/skills/system-skilled-bots/runtime/tests/README.md` prints the row | n/a | fable | medium | fixed |
| 47ed69785d7 | P2-10: the crate fixture and `cli.rs:823` still print `did not read` | None. Known Limitation 5 hands both lines to 018.003, which owns the crate | n/a | fable | medium | recorded |
| 47ed69785d7 | P2-11: both guides describe the old output | None. Known Limitation 6 hands the eight guide lines to 016-guide-refresh | n/a | fable | medium | recorded |

## Round 2

One Fable medium review re-read every round 1 fix commit, `6a295122689..47ed69785d7`. The coordinator relayed the result: 0 P0, 1 P1 and 3 P2, verdict `revise`. Each is fixed in its own commit. The P1 class takes one character more than the review named, because the checker prints `definition.spec_folder-invalid`, and the coordinator kept it.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 47ed69785d7 | Re-review of every round 1 fix, with 0 P0, 1 P1 and 3 P2 | The round 1 rows above, re-run in a scratch copy | yes | fable | medium | revise |
| 2ab9e0a9371 | P1: the id class held no capital, so `budget.timeoutSeconds-out-of-bounds` still read as `checker-failed` | `names an invariant whose id holds a capital letter` and `names an invariant whose id holds an underscore` fail with `installer.ts` reverted, and the underscore case fails with the class the review named | yes | fable | medium | fixed |
| 452417131fb | P2: two `repo-config.ts:76` citations in `ARCHITECTURE.md` named a blank line | None, docs. Lines 158 and 719 cite `repo-config.ts:78`, which holds `export const repositoryIdentity` | n/a | fable | medium | fixed |
| 9d632c33168 | P2: a relative key and a missing config had no `bots ui` test | `resolves a relative key against the checkout` fails with the key resolved against the working directory, and `falls back without a config file` fails when the config read rethrows | yes | fable | medium | fixed |
| 9371096df24 | P2: the `refusals.md` 3.11 paragraph named only the `bots/<id>/BOT.md` form and the first line as the detail | None, docs. The paragraph names both forms and the `; ` join | n/a | fable | medium | fixed |
| 5109ddc3485 | Deviation 10: the id class takes an underscore | None. `implementation-summary.md` deviation 10 records why | n/a | fable | medium | recorded |

## Round 3

One narrow Fable medium review re-read `47ed69785d7..5109ddc3485` and found 0 findings. It ran the real checker on eleven one-defect definitions and read each FAIL line as this bot's own with the right id.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 5109ddc3485 | Narrow re-read of every round 2 fix, with 0 findings | The round 2 rows above, plus a class without capitals, which fails `names an invariant whose id holds a capital letter` | yes | fable | medium | pass |
