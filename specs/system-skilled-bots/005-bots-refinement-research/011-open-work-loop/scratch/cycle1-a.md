# Cycle 1 Part A review: bots request lifecycle runtime

## Review scope

Path under review: `.skilled/skills/system-skilled-bots/runtime/`. Focus: enqueue, claim, drain, quarantine, answer and resume, retention, and what a crash between two writes leaves behind.

Overall assessment: REQUESTED_CHANGES
Files reviewed: `lib/request-queue.ts` (803 lines, read in full), `lib/request-drain.ts` (808 lines, read in full), `lib/answer.ts` (588 lines, read in full), `lib/request-record.ts` (436 lines, read in full, the key and id contract every request path uses), `lib/needs-you.ts` (read lines 430 to 730 plus the item lock and state helpers), `lib/status-index.ts` (read lines 490 to 812 plus the retention call sites), `lib/status.ts` (the index open path, the quarantine rows and the row formatter), `lib/runner.ts` (read lines 1300 to 1520 and 1860 to 2010, the resume hold and the park path), `tests/request-queue.vitest.ts` (full), `tests/quarantine.vitest.ts` (full), `tests/answer.vitest.ts` (the five new cases plus grep), `tests/status-index.vitest.ts` (the retention cases), `tests/queued-run.vitest.ts` (grep level).
Baseline used: the sk-code code-review mode's floor, `references/review-core.md` sections 2 to 8, the severity contract, the reach rule, the evidence rules and the default lens.
Surface evidence used: SKILLED, from the resolver (`quality-gate.cjs --explain`), which placed all nine paths in the SKILLED surface with the universal, skill-authoring and TypeScript checklists. No repository or skill-local override changed a rule this review relied on.
Quality gate evidence: absent
Rule sources: code-quality-standards, universal-checklist, skill-authoring, typescript-checklist. Overrides: review.todo-tracking replace from sk-code-skilled/assets/checklists/universal-checklist. Refused: none. Ignored: none. Conflicts: none
Advisory score: 82/100

## Advisory score breakdown

| Dimension | Score | Max | Basis |
| --- | --- | --- | --- |
| Correctness | 22 | 30 | One lifecycle guard rests on a retention-managed file, so a stated invariant fails in reach. One crash window in the grant answer path wedges a bot. The rest of the state machine is sound and the moves are one rename each. |
| Security | 22 | 25 | No auth, injection or secret exposure found. Answers are secret scanned before storage. Quarantine details carry causes, not values. No rate-limit surface is in scope. |
| Patterns | 17 | 20 | The `Result` refusal idiom, atomic writes through `tmp/` and the comment discipline hold throughout. Two places let a documented invariant drift from the code. |
| Maintainability | 12 | 15 | The seam between `quarantine/` and `done/` is implicit and load bearing, and nothing states which of the two owns "already ran". |
| Performance | 9 | 10 | Bounded directory listings per pass. The orphan sweep rescans the lease folder for each orphan, which is fine at the sizes the queue reaches. |
| **Total** | **82** | **100** | Advisory only. The verdict below follows severity alone. |

## Findings

### P1 - High

1. A finished resume keeps its quarantine record, so a later answer runs it again and `bots status` keeps reporting it as quarantined
- Case: one needs-you item passes through four ordinary states. Its resume `<R>` is quarantined once under `retry-bound`. The operator answers again, so the fresh copy runs and lands in `requests/done/<R>.json`. Later an index build prunes that copy, because a build applies `retention.doneRequestsPerIdentity` and deletes every finished request past the newest 200, and this identity has queued more than 200 since. Then, while the item is still unexpired (7 days by default), the operator answers the item again, which is exactly the step `USER-GUIDE.md:2786` prescribes for a quarantine line. `answer.ts:532` asks `requestAwaitingRequeue`, that function finds `<R>.json` in `quarantine/` and no copy in `inbox/`, `claimed/` or `done/`, so the duplicate guard passes, `answer.ts:552` clears the seen marker, and the enqueue returns `enqueued`. The drain dispatches `<R>` a second time for one answer.
- File: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:754`
- Evidence: `requestAwaitingRequeue` is the only gate, and it defines "already ran" as `listFolder(folders.done).includes(name)` (line 757). The `done/` copy is retention-managed: `doneRequestsPastBound` (line 393) lists the names, and `executeRetention` deletes them (`status-index.ts:632-637`) on every index build, reached from the first `bots status` on an index-less state root (`status.ts:522-528`) and from `bots index rebuild` (`status.ts:922`). Nothing ever removes the quarantine copy or its `.reason.json`, so the quarantine record outlives the only evidence that the resume ran. A probe against a real state root reproduced the whole chain: after quarantine `requestAwaitingRequeue` is `true`, after the requeue and `finishRequest` it is `false`, and after the retention planner's own `doneRequestsPastBound` list is removed it is `true` again, with the same request id and the quarantine secret still listing it. The same probe shows `quarantineByReason` returning `[{reason: "retry-bound", count: 1, requestIds: ["rq-68fcf788fe9b4e7ed60fb369d4f0175a"]}]` after the resume finished, and `status.ts:649-651` feeds that straight into `status.ts:1010-1012`, which prints `quarantined <identity> retry-bound 1 <R>` on every later `bots status`. So the operator keeps seeing the line that triggers the documented re-answer.
- User impact: a run that already completed is dispatched again for the same answer. The resumed prompt repeats the parked prompt and the answer, so the bot repeats its work, which for a merge, a comment, a deploy or a file write can duplicate an effect. The second dispatch also appends a second bot reply to the conversation and stamps the run a second time. Separately, `bots status` reports a quarantined request that is not quarantined, and the phantom row is what sends the operator back to the guide.
- Why the guard and the tests miss it: the guard infers "already ran" from a file with a different lifetime from the record it tests against. The four new cases in `tests/answer.vitest.ts:233-326` walk the quarantine, requeue, claimed and done steps, and one of them asserts that the quarantine copy is still there (`expect(entries(queueOf(world).quarantine)).toContain(name)`), but none of them prunes the done copy, and none asserts anything about the status rows. `tests/request-queue.vitest.ts:260-302` proves that `doneRequestsPastBound` deletes nothing by itself, and the retention case in `tests/status-index.vitest.ts:317-338` proves the deletion, so the two halves are each tested and the seam between them is not. The cycle log row `BOT-197` ("resume queued once, a later answer reports duplicate") passes today because it stops before an index build runs.
- Finding class: class-of-bug
- Scope proof: `requestAwaitingRequeue` has one caller (`answer.ts:532`), and `requestQuarantined` has that caller only. No other consumer reads `done/` to decide whether to send again, so the fix below covers every consumer of the predicate.
- Affected surface hints: [request queue, answer path, status quarantine rows, retention]
- riskScore: 6 (advisory only)
- Smallest change: make "finished" and "quarantined" exclusive in `finishRequest` (`request-queue.ts:617-621`). After the move to `done/` succeeds, remove `quarantine/<name>` and `reasonFile(folders, name)` with `rmSync(..., { force: true })`, two calls to helpers that already exist. That makes the quarantine folder's claim true again, so `bots status` stops reporting it, and the later answer finds nothing to requeue and returns `duplicate`. It also keeps the invariant `answer.ts:529-531` states in its own comment. A resume that is still quarantined is untouched, so the guide's recovery keeps working the first time.
- Rollback: revert the two lines. Nothing else reads those two files, so the revert restores the current behaviour exactly.
- Failing-first test: extend the case at `tests/answer.vitest.ts:278` ("answers as a duplicate once the fresh resume has finished") with `expect(entries(queueOf(world).quarantine)).toEqual([])` and with a second assertion after deleting `done/<R>.json` that a further answer still returns `duplicate`. Both fail on the current code.

### P2 - Suggestion

2. A killed standing-grant answer leaves an answered item with no resume, and no answer can re-open it
- Case: a run asks a question that a live standing grant answers. `answerByGrantLocked` writes the answered item first (`needs-you.ts:653`), then builds the resume request, then enqueues it (`needs-you.ts:658`), then writes `resumeRequestId` (`needs-you.ts:660-662`). A kill between the first write and the enqueue, from a launchd unload, a reboot or an out-of-memory kill, leaves an item answered with the grant's own word `approve`, `resumeRequestId` still null and nothing in the queue. `itemAwaitingResume` (`needs-you.ts:540-552`) then treats the item as waiting for a resume that will never exist, so every unattended request for that bot is refused with `awaiting-resume-hold` (`runner.ts:1375-1385`) and the drain defers each one until its 6 hour age bound quarantines it under `wait-bound`. The bot stops doing unattended work until the item expires, 7 days by default.
- File: `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:653`
- Evidence: `answerItem` cannot clear the state either. The item is answered, so `answer.ts:437-445` compares the text and scope it is given with the stored answer, and `answer.ts:443` refuses any text other than `approve` with `item-answered-differently`. The one input that recovers it is literally `bots answer <item> approve`, because `grantScopeFor('approve', 'once')` reproduces the stored scope, and no listing shows the operator that word: `status.ts:421-431` renders every unexpired item as a `needs-you` row without its answer text.
- Why the guard and the tests miss it: `tests/answer.vitest.ts` and `tests/needs-you.vitest.ts` cover the grant answer's success and refusal paths but never a death between its two writes. `tests/queued-run.vitest.ts` holds a bot for an item whose resume is queued, never for one whose resume was never written.
- Finding class: class-of-bug
- Scope proof: `answerByGrant` has one caller (`runner.ts:1932`), and `reopened` (`needs-you.ts:668`) covers only a refusal, not a death. So this write order is the only producer of the state.
- Affected surface hints: [standing grant answer, resume hold, needs-you item, runner park path]
- riskScore: 4 (advisory only)
- Smallest change: let the documented re-answer path cover a grant-stamped answer. In `answer.ts:437`, treat the item as re-answerable when `item.resumeRequestId === null` and the stored answer carries a `grantId`, which is the same state `answer.ts:532` already handles for an operator answer. One added condition, and the existing `forgetSeenMarker` guard at `answer.ts:552` already does the right thing because no marker exists in this window.
- Rollback: revert the condition. The state it admits is unreachable by any other path, so nothing else changes.
- Failing-first test: write the item answered with a `grantId`, a null `resumeRequestId` and no queue entries, then answer it with ordinary text and expect `enqueued`. Today that returns `item-answered-differently`.

## Observations (below the reporting bar)

- `dispatchEvidence` (`request-drain.ts:367-402`) returns "dispatched" on the first lease side file that does not parse, whatever request that file belongs to (line 384). One torn side file therefore quarantines every later orphaned claim as `claim-orphaned` instead of retrying it. The bias is toward never running a request twice, which is the stance ADR-008 in `004-continuous-improvement` accepted, so I am not raising it. A narrower reading, matching the file name against the request, would remove the cross-talk.
- A death between a move out of `claimed/` and `removeOwner` leaves `<name>.owner.json` behind in `claimed/` forever. Nothing sweeps it. It is harmless to `claimRequest`, which reclaims a sidecar whose pid is dead (`request-queue.ts:531-543`), so this is litter rather than a defect.
- With `drainLanes` above 1, two messages of one conversation that name two different bots land in different lanes (`laneOf`, `request-drain.ts:441-457`) and are dispatched concurrently. The `held` set (`request-drain.ts:670-674`) is filled only by a defer, a lost claim or a not-yet-due entry, so the header's "a later line never overtakes an earlier one" is not true for that shape and the two replies can be appended out of order. It needs a non-default lane count and two bots in one chat, so I did not promote it.
- `bots answer --no-resume` unlinks the queued copy from `inbox/` (`answer.ts:512-518`) but leaves the seen marker, so a later answer without the flag reports `duplicate` and nothing resumes. That reads as the option's intent rather than a defect, and I am naming it only because the dead end is not documented anywhere.
- The seen marker is written before the rename (`request-queue.ts:212-227`), so a death in that window makes a later answer report `duplicate` while nothing is queued. This is the at-most-once tradeoff ADR-008 accepted by name, so it is not a finding.

## Adversarial self-check

| Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
| --- | --- | --- | --- | --- |
| 1, a requeued resume runs again once its done copy is pruned | P0 | Not data loss and not a crash of the tool. The double dispatch needs an operator re-answer, an unexpired item and an index build inside the item's life. Is that reach, or a contrived chain? | Confirmed, downgraded one step: the recovery step is the documented one (`USER-GUIDE.md:2786`), the phantom status row keeps prompting it, and a lowered `doneRequestsPerIdentity` or a routine rebuild inside 7 days is ordinary. Mechanism proven by probe. | P1 |
| 2, a killed grant answer wedges the bot | P1 | The window is between two adjacent synchronous calls, and `bots answer <item> approve` does recover it. Does that meet the reach rule? | Dropped one step: recovery exists, so this is hardening with a real trap rather than a must-fix defect. | P2 |

## What holds up

- Every state change of a request is one `renameSync` between sibling folders, so a request is in exactly one folder and two consumers cannot both claim it. The claim writes its owner sidecar first and removes it only when a move succeeded, which is the right order for the orphan sweep that follows.
- The orphan sweep, the recovery stamps and the `CHILD_RUNNING_REASON` hold all reason from evidence rather than from a timer, and a lost race with a second pass is `continue` rather than an error, which is the cycle 06 fix and it still holds.
- The retry and defer arithmetic is monotone and bounded, and the age bound ends a wait that no attempt can end. `routeOutcome` keeps a provider outage and a busy bot out of the attempt count, which is what makes the retry bound mean what its comment says.
- `tmp/` staging for every write, `flag: 'wx'` for the seen marker and the owner sidecar, and the `ENOENT`-means-lost-race rule in `move` all hold up under the failure cases I traced.
- Answers are secret scanned before storage, review kinds precheck before the answer write, and a refused grant leaves the item open. The no-resume drop reads the inbox once, which is the right shape.

## Iteration plan

No safe removals. Both fixes are additions of a few lines each, and neither changes a contract the decision records settle: `doneRequestsPerIdentity` stays at 200 and the at-most-once marker rule stays as ADR-008 accepted it.

## Next steps

- Fix finding 1 first, with the failing test named above, because it is the one that breaks a stated invariant.
- Then decide finding 2, either the one-condition change or an explicit note in the item lock contract that a grant answer is not re-answerable after a death.
- Rerun the suites named under evidence, plus `tests/queued-run.vitest.ts` and `tests/status.vitest.ts`, because finding 1 touches the status rows.

## Evidence and commands

Baseline captured before the review, from `.skilled/skills/system-skilled-bots/runtime/`:

- `npx vitest run --no-coverage tests/request-queue.vitest.ts tests/status-index.vitest.ts` gives `Test Files 2 passed (2)`, `Tests 41 passed (41)`, exit 0.
- `npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` gives `Tests 2 passed | 57 skipped (59)`, exit 0.
- `npx tsx /tmp/probe-a.mts` drives the real `enqueueRequest`, `claimRequest`, `quarantineRequest`, `forgetSeenMarker`, `finishRequest`, `requestAwaitingRequeue`, `doneRequestsPastBound` and `quarantineByReason` against a state root under `/tmp`, and prints, in order: `1 awaiting after quarantine: true`, `2 requeue status: enqueued`, `3 awaiting while the new copy waits: false`, `4 awaiting once the resume finished: false`, `5 quarantine groups while done holds it: [{"reason":"retry-bound","count":1,...}]`, `6 retention would remove: ['rq-...json']`, `8 awaiting after the done copy is pruned: true`, `9 quarantine groups after the prune: [{"reason":"retry-bound","count":1,...}]`. Exit 0.

Not checked: `lib/runner.ts` outside lines 1300 to 1520 and 1860 to 2010, `lib/status-index.ts` above line 490, `lib/needs-you.ts` outside lines 430 to 730, `lib/status.ts` outside the index open path, the quarantine rows and the formatter, `lib/dispatch.ts` beyond the `executor-unavailable` origin, `tests/queued-run.vitest.ts` and `tests/race.vitest.ts` at grep level only, `tests/drain-lanes.vitest.ts`, `tests/orphan-*.vitest.ts` and `tests/resume.vitest.ts` not read, and no full-suite run, so the review speaks for the request lifecycle rather than the whole runtime.

Review status: REQUESTED_CHANGES
