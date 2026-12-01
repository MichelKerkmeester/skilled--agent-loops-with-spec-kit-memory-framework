# Review Record

The pre-review and round two ran on Opus 5.5 high and round one ran on Fable 5.2 medium. Each finding is fixed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or the reviewer's mutant is applied. The orchestrator ran every proof below and restored the file each time. A fix row carries the model and effort of the round that raised its finding.

## Pre-review

The pre-review read the open build at `b93357eca3f` and returned VERDICT revise with 3 P1 and 7 P2. The review is `.skilled/skills/.state/openbot-build/prereview-018-011.md`. Round one re-read every fix below and found all ten held, killing the mutants named in each row.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| b93357eca3f | Whole-diff pre-review of the open build, with 3 P1 and 7 P2 | The row tests, then one test per finding below | Yes | opus | high | revise |
| 578535a69e9 | pre P1-1: two drains read and rewrote one chain run's progress with no lock, so a completed mark could be lost | `WF-10 bounds` case `lets two drains complete two steps of one chain run without losing either` | Yes. Reversing the lock fails it, and round one killed D6, C7, C7b and C12 with it | opus | high | pass |
| 7d816949170 | pre P1-2: the progress file was named by the chain run alone, so two workflows one run starts overwrote each other | `WF-10 follows` case `keeps apart two workflows one run starts` | Yes. Reversing the path fails it | opus | high | pass |
| 744ab4cd99f | pre P1-3: the guard that a parked step moves no chain on had no test | `WF-10 bounds` case `queues nothing after a step parks on a question` | Yes. Round one killed D2, any outcome followed, with it | opus | high | pass |
| 3e472a05c7b | pre P2-4: any bot or any step could count a completion in a chain run | `WF-10 bounds` case `ignores a chain request from another bot or for a step not started` | Yes. Round one killed D4 and D5 with it | opus | high | pass |
| 11f211bd174 | pre P2-5: what `setRunWorkflow` keeps and refuses had no test | `run-record.vitest.ts` case `sets only the workflow group and advances the generation stamp` and its refusal case | Yes. Round one killed R1, the generation stamp dropped, with it | opus | high | pass |
| aed6c8dd384 | pre P2-6: the rule that a chat message starts no chain had no test | `WF-10 bounds` case `starts no chain from a chat message` | Yes. Round one killed D3 with it | opus | high | pass |
| cf74218e6a1 | pre P2-7: a torn or foreign progress file had no test | `WF-10 bounds` case `stops a chain whose progress file is torn or names another chain run or workflow` | Yes. Round one killed C4 with it | opus | high | pass |
| 4cf6280d8e7 | pre P2-8: the checker's `workflow-chain` lines had no test | `bot-check.vitest.ts` `WF-08 workflow invariants` cases for the PASS line and the nine-step INFO line | Yes. Round one killed K1 and K2 with them | opus | high | pass |
| 4252bfda1aa | pre P2-9: the drain read the workflow file twice, so the digest and the parsed steps could come from different bytes | `WF-10 drift` case `hashes the bytes it parsed and refuses a linked workflow file` | Yes. Round one killed C6, the symlink refusal dropped, with it | opus | high | pass |
| 2e734a535c1 | pre P2-10: T002 did not name `request-drain.ts`, whose null default it had to replace | None, docs | Not applicable, docs. T002's Verify checks the null default is gone | opus | high | pass |

## Round one

The Z2 review read the build at `d2169582655` and returned VERDICT revise with 1 P1 and 5 P2 and no P0. It killed 24 of 41 mutants, and every trust, bound and concurrency rule it probed held. The review is `.skilled/skills/.state/openbot-build/review-018-011-r1.md`. Each fix below was proved by applying the reviewer's own mutants with its mutation script, which restores the file after each run, and every one was killed by the new case.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| d2169582655 | Whole-diff review of the build after the surface set, with 1 P1 and 5 P2 | The row tests, then one test per finding below | Yes | fable | medium | revise |
| b6b6e12ace2 | r1-1 P1: the workflow file reference said an operator's run or a schedule starts a chain, which neither does | None, docs. Known Limitation 7 records the same fact | Not applicable, docs. `followChain` has one caller, inside `drainQueue` | fable | medium | pass |
| 31e05a708e1 | r1-2: the approval store's own rules had no test | `WF-10 drift` case `keeps the approval owner-only in its own folder and reads a tampered one as unapproved` | Yes. Mutants S1, S2, S3, S5, I1 and I5 each fail it, 1 failed and 27 passed | fable | medium | pass |
| 33d3f877fe0 | r1-3: the bar's word reading, the `--json` refusal, the extra argument and the usage line were not pinned | `WF-10 approve` cases `refuses every form inside a bot run before the parser` and `refuses a missing workflow file with exit 4 and writes nothing` | Yes. Mutant B2 fails the first, and B8, B9 and B12 each fail the second | fable | medium | pass |
| 2a54aa4b419 | r1-4: three start rules were not pinned | `WF-10 bounds` cases `starts no chain when the first step needs another step` and `starts no chain from a resume request`, and `WF-08` case `says the drain starts no chain from a workflow whose first step needs another step` | Yes. Mutant C9 fails the checker case, K3 fails it too, and D9 fails the resume case run alone | fable | medium | pass |
| ec93ec4586c | r1-5: a chain lock with no pid was never taken over, two waiters could both take over, and the give-up had no test | `WF-10 bounds` cases `gives up on a live holder after the wait`, `leaves a fresh lock with no pid alone` and `takes over an old lock with no pid` | Yes. Restoring the old `lockHolderGone` fails the takeover case, and mutant C11, the deadline dropped, makes the give-up case never return within 90 seconds | fable | medium | pass |
| 36dcddf27fa | r1-6: the records heading still read planned, and the built records table named neither the approval file nor the chain progress file | None, docs. The map's records card gains the same two rows | Not applicable, docs | fable | medium | pass |

After the fixes, `2228128f01b` moved the one citation the lock fix shifted and re-pointed an inherited range that began on a blank line. The citation checker then reports, for every path:line citation into the seven code files this unit changed, across the skill docs and the contracts, nothing moved against HEAD and no citation that starts on a blank line or a brace.

## Round two

The narrow re-review ran on Opus 5.5 high. It read `ae7c7f47319` and returned pass with 3 P2 and no P0 or P1. Every round one fix held, and it killed 17 of 19 mutants: L3 needs an interleaving hook no deterministic test has, and L5 is finding r2-3. The review is `.skilled/skills/.state/openbot-build/review-018-011-r2.md`. Each finding is fixed in its own commit, and the orchestrator ran each revert proof and restored the file after it.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| ae7c7f47319 | Narrow re-review of the round one fixes, with 3 P2 | The round one tests, then one test per finding below | Yes | opus | high | pass |
| b2c62432254 | r2-1: the chain lock takeover swallowed every rename error, so a lock folder the drain could not write in spun it forever past its wait | `WF-10 bounds` case `throws rather than spins when a dead holder's lock cannot be renamed`, run in a child under a 15 second `spawnSync` timeout | Yes. With the old catch restored the child is killed at the timeout and the case fails with `expected 'SIGTERM' to be null` | opus | high | pass |
| a099f6718ac | r2-2: Known Limitation 6 still said the architecture page keeps its old records heading, which round one renamed | None, docs | Not applicable, docs. The summary no longer names the old heading | opus | high | pass |
| 8e67a5e478b | r2-3: the give-up case aged no lock, so mutant L5, a live holder's lock taken once its mtime is older than the wait, left the suite green | `WF-10 bounds` case `gives up on a live holder after the wait`, its lock now one minute old | Yes. Mutant L5 fails it with `expected 'ran' to be 'fallback'` | opus | high | pass |

The new constant and case moved the `chain.vitest.ts` lines that `acceptance-criteria.md` cites, so those ten citations were re-anchored. The lock fix moved no cited line in `chain.ts`.

## Post-merge follow-up

The race case follow-up was reviewed on Opus 5.5 high at `0dce2910c75` and passed with one P2 and no P0 or P1. Both lock mutants fail the race case in its first round, and the kill hook, the 180 s budget, the re-anchored citations and the comment hygiene held. The fix is in its own commit, and the orchestrator ran its revert proof and restored the file after it.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 0dce2910c75 | Review of the race case follow-up, with 1 P2 | The race case under load, without load and aborted, then the orphan proof below | Yes | opus | high | pass |
| 47836223195 | fu1-1 P2: the follower driver read its parent pid only after its load and ready write, so a follower whose test process died during the load read pid 1 as its parent and spun until its 60 s deadline | None in the suite. An orphan proof spawns the driver from a parent that exits at once, before the ready write, and times the driver from its ready write to its exit | Yes. With the old driver the follower still ran with parent pid 1 at 3 s and at 8 s and was killed by its pid. With the fix it quit 5 to 6 ms after its ready write in 3 of 3 runs, with `the test process that started this follower is gone` | opus | high | pass |
