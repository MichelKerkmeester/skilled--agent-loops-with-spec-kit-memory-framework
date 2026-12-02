# Review Record

Both reviews of this unit ran on Fable 5.2 medium. Each finding is fixed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or under the mutant the review named. The revert and mutant outputs are kept in the worktree under `.skilled/skills/.state/vibe-runs/018-014/gates/z3/`.

## Round one

The Z2 review read `git diff 811950ffaf9..9bc91c17ddb` with the unit's earlier commits back to the base and returned VERDICT revise with 2 P1 and 11 P2. It killed 11 of 22 mutants. The review is `.skilled/skills/.state/openbot-build/review-018-014-r1.md` in the primary checkout.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 9bc91c17ddb | Whole-diff review of the build after the surface set, with 2 P1 and 11 P2 | The row tests, then one test per finding below | Yes | fable | medium | revise |
| d184fe49a6a | r1-1 P1: the poll enqueued the current status of a task edited since the cursor though it entered that status long before | `WF-17` case `skips a task that changed since the cursor but entered its status before it` in `event-poll-clickup.vitest.ts` | Yes. Dropping the entered-after-cursor filter fails it | fable | medium | pass |
| 04d63e682bd | r1-2 P1: status, activity and routines read only the first cron expression of a bot with several starts | `IO-11` case `names the earliest merged fire of a bot with two cron starts` in `status.vitest.ts`, step l of `row sources` in `activity.vitest.ts` and the `IO-37` record check in `installer.vitest.ts` | Yes. Reverting `status.ts` or `installer.ts` fails them | fable | medium | pass |
| a21c9bef185 | r1-3 P2: the status-entry marker stayed after a failed enqueue, so the retry read duplicate | `WF-17` case `releases the status-entry marker when the enqueue fails, so the retry enqueues` in `event-intake.vitest.ts` | Yes. Reverting the release fails it | fable | medium | pass |
| a8ee7831d91 | r1-4 P2: a bot cursor or poll cursor file of another version, or damaged, read as none and was overwritten | `WF-15` case `refuses the fire and leaves a newer or damaged cursor file untouched` in `runner.vitest.ts` and `WF-17` case `refuses a newer or damaged cursor file and leaves it untouched` in `event-poll-clickup.vitest.ts` | Yes. Reverting either reader fails its test | fable | medium | pass |
| 6047a51817c | r1-5 P2: no test failed when the webhook leg's event-name or status-field guard was removed | `WF-17` cases `claims no status-entry marker for a ClickUp event that is not a status move` and `claims no status-entry marker when the first history item is not the status field` | Yes. Removing either guard fails its test. The provider guard cannot be reached while `clickup` is the only event source, which deviation 22 records and the round two review accepted | fable | medium | pass |
| 2473b329ce3 | r1-6 P2: the poll leg's disabled branch had no test | `WF-17` case `answers a disabled bot without enqueueing` | Yes. Deleting the branch fails it | fable | medium | pass |
| 14ae5543656 | r1-7 P2: the id de-duplication, the bulk chunk, the early-wake guard and the one-day timer cap had no test | `WF-17` cases `asks for time in status in chunks of 100 ids`, `asks for each task once when it shows on two pages`, `arms the following slot when a timer wakes a moment early` and `waits at most one day on one timer` | Yes. Each of the four mutants fails its test | fable | medium | pass |
| 6fdc8810449 | r1-8 P2: the merged floor's 900-second boundary had no test | `IO-37` case `accepts two cron starts exactly 15 minutes apart` in `routine.vitest.ts` | Yes. The `>` mutant fails it | fable | medium | pass |
| 02051a3cc69 | r1-9 P2: no test kept the caller namespace from widening to the whole bot prefix | `apps child environment` case `refuses a key outside the kind list and outside dispatchEnvKeys` in `apps.vitest.ts` | Yes. The widened pattern fails it | fable | medium | pass |
| 03f5d9380da | r1-10 P2: the intake job renderer's own team check had no test | `WF-17` case `the intake job renderer refuses a team that is not digits on its own` in `installer.vitest.ts` | Yes. Deleting the check fails it | fable | medium | pass |
| 909d9229756 | r1-11 P2: the intake polled on a poll start under the floor, and a cron start beside a GitHub or Linear start was not pinned | `WF-17` case `leaves a bot whose poll start breaks the floor out of the poll` and `IO-37` checker cases `fails a poll start under the floor as the intake does` and `fails a cron start beside an event start of a source that has no poll` | Yes. Reverting `event-intake.ts` fails the first, and listing GitHub and Linear as event sources fails the last | fable | medium | pass |
| bceb3ad7613 | r1-12 P2: the bot template still said a routine takes its one start | `author template` case `names the three shapes a routine start list takes` in `definition.vitest.ts` | Yes. Reverting the template fails it | fable | medium | pass |
| 61ee670d17e | r1-13 P2: `USER-GUIDE.md` line 223 quotes the old one-start refusal | None, docs owned by the guide refresh child 016 | Not applicable. Left for 016 by the coordinator's decision, recorded as deviation 17 | fable | medium | deferred |
| 61ee670d17e | Citations re-anchored and the review fix turn recorded | None, docs | Not applicable, docs. Strict validation prints `RESULT: PASSED` | fable | medium | pass |

## Round two

The re-review read `git diff 9bc91c17ddb..61ee670d17e` and returned VERDICT pass with 3 new P2 and no P0 or P1. It confirmed every round one fix, accepted deviations 22 to 26 and killed 17 of 20 mutants. The review is `.skilled/skills/.state/openbot-build/review-018-014-r2.md` in the primary checkout.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 61ee670d17e | Whole-diff re-review of the round one fixes, with 3 P2 | The row tests, then one test per finding below | Yes | fable | medium | pass |
| daa0d1e1844 | r2-1 P2: the marker release on a returned enqueue refusal had no test | `WF-17` case `releases the status-entry marker when the enqueue returns a refusal` in `event-intake.vitest.ts` | Yes. Deleting the release on a returned refusal fails it | fable | medium | pass |
| 64e98948f5c | r2-2 P2: a bot left out of the poll for breaking the floor was named nowhere at run time | `WF-17` case `names a bot left out of the poll for breaking the floor, once` in `event-poll-clickup.vitest.ts` | Yes. Reverting `event-poll-clickup.ts` fails it, and so does logging the same bot on every arm | fable | medium | pass |
| d14e402a438 | r2-3 P2: the poll filter's boundary at the cursor had no test | `WF-17` case `skips an entry entered exactly at the cursor` in `event-poll-clickup.vitest.ts` | Yes. The `>=` mutant fails it | fable | medium | pass |

## Round three

The re-check read `git diff 61ee670d17e..77c8ca77bdc`, confirmed the three round two fixes and returned VERDICT pass with 2 new P2 and no P0 or P1. It killed 5 of 6 mutants. The review is `.skilled/skills/.state/openbot-build/review-018-014-r3.md` in the primary checkout. Its first finding is fixed in `7fcf01f1029`, where the left-out test now holds a plain event bot and fails when that bot is named. Its second finding, a test file count and the three round two verdicts above, is fixed in the docs commit that follows.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 77c8ca77bdc | Re-check of the round two fixes and the Z4 docs, with 2 P2 | `WF-17` case `names a bot left out of the poll for breaking the floor, once` in `event-poll-clickup.vitest.ts`, now with a plain event bot | Yes. Naming a bot with no cron start as left out fails it | fable | medium | pass |
