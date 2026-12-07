# Review Iteration 001

## Dispatcher

- Loop: `/deep:review` (`.skilled/commands/deep/assets/deep-review.yaml`), fan-out lineage `deepseek` of cycle 06.
- Session: `fanout-deepseek-1796360398699-g6nv7a`, generation 1, lineage mode `new`.
- Executor: `cli-pi` model `deepseek-v4.1-flash-1017`, reasoning effort max.
- Iteration 1 of 1. Stop policy `max-iterations`; convergence is telemetry only in this run.
- Operator focus: correctness under failure only, defect-only reporting, no repeat of the six cycle-01 fixes.

## Files Reviewed

| File | Evidence |
|------|----------|
| `.skilled/bin/bots.cjs` | full read, enable/answer/drain verbs re-read |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` | full read |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-history.ts` | full read |

Context reads outside the write surface but inside traceability scope: `status.ts` (the generation-stamp consumer), `installer.ts` (the scheduled drain's backoff), `needs-you.ts` and `runner.ts` call sites only, the packet `spec.md`, and the directory listing that shows no `checklist.md`.

## Findings - New

Operator focus addressed: every finding below is a correctness-under-failure defect reached by a crash, a concurrent process or a second dispatch. The six cycle-01 fixes were treated as excluded and are not restated.

### P0 Findings

None. No destructive data loss, auth bypass or exploitable path was found in the reviewed files.

### P1 Findings

1. **Chain progress is not crash-consistent, so a killed drain leaves the remaining steps never queued** -- request-drain.ts:446-450 -- A completed step is moved to `done/` and only then does `followChain` mark it complete and queue the steps now ready. A kill between the two leaves a durable `done/` request, a chain progress file that never records the completion, and no reader that ever looks at `done/` again. The second window is inside `queueReadySteps`: each ready step is enqueued at request-drain.ts:286 and the progress file is written once at request-drain.ts:292, so a kill after an enqueue and before that write leaves the queued step's later completion ignored: `followChain` refuses to mark a step the progress never recorded as started (request-drain.ts:314). The same stall results when `withChainLock` returns its fallback after a ten-second wait, because no caller retries a missed follow.

Case: start a workflow whose step A completes and queues step B. `kill -9` the drain process after `finishRequest(folders, name)` returns at request-drain.ts:446 and before `followChain(...)` runs at request-drain.ts:450. The next pass lists `claimed/` and `inbox/` only; both are empty for that request. Step A stays `started` and never `completed` in `chains/<workflow>/<runId>.json`, so step B and every later step is never planned. No error is written and `bots status` shows the run as completed.

Finding class: crash-consistency gap in a durable handoff.
Scope proof: both windows are in `request-drain.ts`, a review-scope file; the chain reader is `chain.ts` (also in scope); no path outside the scope files re-drives a chain (verified: `planChain` and `readChainProgress` are called only from `followChain`, which is called only at request-drain.ts:450).
Affected surface hints: `bots drain` and the launchd drain job, the workflow chain files under `<state root>/<identity>/chains/`, and the run records whose `workflow` group the drain writes before routing.

```json
{
  "type": "crash_consistency",
  "claim": "A completed chain step's completion can be lost between the durable queue move and the durable chain-progress write, leaving the remaining steps never queued with no error and no recovery path.",
  "evidenceRefs": ["request-drain.ts:446", "request-drain.ts:450", "request-drain.ts:286", "request-drain.ts:292", "request-drain.ts:314", "chain.ts:258", "chain.ts:278"],
  "counterevidenceSought": "Searched every caller of planChain, readChainProgress and followChain across .skilled (excluding tests): followChain is the only reader and request-drain.ts:450 its only caller. Checked the drain's start-of-pass reconciliation at request-drain.ts:360-366: it scans only claimed/, never done/. Checked installer.scheduledDrain and bots.cjs drainVerb for a recovery sweep: neither reads done/ or chain progress.",
  "alternativeExplanation": "The authors may treat a killed pass as outside the chain contract, because a chain is only followed on a completed run and the run record still proves the step ran. That does not restore the missing continuation: nothing re-derives readiness from the run record.",
  "finalSeverity": "P1",
  "confidence": 0.78,
  "downgradeTrigger": "If the drain is only ever stopped between passes by its supervisor, or a recovery sweep outside the reviewed files re-drives a chain from completed run records, downgrade to P2."
}
```

### P2 Findings

1. **The generation stamp is not atomic with the change it announces, so a lost increment or a kill between the two writes leaves `bots status` reporting `stale: false` while missing a run** -- state-root.ts:688-700 -- `writeGenerationStamp` reads the stamp, adds one, and writes it with no lock and no compare-and-swap. Two writers of the same identity can both read N and both write N+1; the late writer can even write N+1 after another writer reached N+2, moving the stamp backwards. The status reader treats the index as current only while `generation > consumed` (status.ts:405-412), and it records the stamp it read before reading records (status.ts:426-440). A lost increment therefore defeats that ordering: a change that lands after the refresh is never announced. The same contract breaks without any concurrency when a writer dies between its record write and its stamp write, because `writeRunRecord` (run-record.ts:503-509) writes no stamp and relies on its caller to do it.

Case: process A (a run finalizer) writes run record R and is killed before calling `writeGenerationStamp`. `bots status` later reads the unchanged stamp, records `stale: false`, and omits R from the index. A second variant: A writes R and stamps N+1; a status refresh reads N+1 and indexes R; process B, which read N before A's write, then writes record S and stamps N+1. The index is now missing S, and `staleKeys` sees `generation === consumed`, so no refresh happens until some later write advances the stamp past N+1.

Finding class: read-modify-write race plus an unannounced state change.
Scope proof: the stamp reader/writer, the record write and the status consumer are all in scope except `status.ts`, which is cited only as the consumer contract. The sequence uses only public functions of the reviewed files.
Affected surface hints: `bots status` and its `stale`/`staleIdentities` line, `bots runs` (which reads records directly and is unaffected), every caller of `writeGenerationStamp` that writes a record separately, and the generation file under the identity folder.

2. **Concurrent routine-state rewrites are last-writer-wins, so an operator's `bots enable` can be undone by a run that was finalizing at the same time, letting pre-enable failures count toward the fatigue stop** -- routine-state.ts:229-232 -- `recordEnable` reads the whole file, changes `enabledAt`, `fatiguedAt` and `fatigueItemId`, and writes the whole file. `recordLastRun` (routine-state.ts:257-271), `recordUntilOutcome` (routine-state.ts:212-216) and `evaluateFatigue` (routine-state.ts:489-540) do the same read-modify-write on the same file with no lock, no version and no merge. The streak contract says only runs dispatched after `enabledAt` count (routine-state.ts:295-298), so losing `enabledAt` directly changes when the bot is switched off.

Case: the last failed run of a bot is finalizing in the runner. The operator runs `bots enable`, which answers the fatigue item and calls `recordEnable` at bots.cjs:3517 with state read as `{enabledAt: null, ...}`. Before that write lands, the run's `recordLastRun` writes the record it read earlier, whose state still has `enabledAt: null`. The enable's `enabledAt` is gone while the `disabled` switch is cleared, so the next `failureStreak` counts failures from before the enable and can reach the threshold one run early, switching the bot off again.

Finding class: lost update across two processes.
Scope proof: the reader/writer pair and the enable call site are in scope; `runner.ts` is cited only as the process that calls `recordLastRun`. The file is outside any lock the reviewer could see, and no compare-and-swap exists.
Affected surface hints: `bots routines` (`failureStreak`, `untilMetAt`, `lastRun`), `bots enable`, the fatigue stop, and the routine state file under `<state root>/<identity>/routines/`.

3. **A retry after a failed inbox rename reports `duplicate` for an event that never entered the queue, so the producer cannot tell a lost event from a sent one** -- request-queue.ts:162-178 -- The exclusive seen marker is written before the request is renamed into `inbox/`. If the rename fails, the temp file is removed, the marker is left behind, and the call returns `enqueue-rename-failed`. The documented outcome (request-queue.ts:174-175) is that the event is lost rather than run twice, which is a defensible choice by itself. The defect is the retry contract: the next call with the same key finds the marker, returns `{status: 'duplicate', path: null}` (request-queue.ts:168), and the `EnqueueResult` contract says `duplicate` names "the request already sent" (request-queue.ts:65-71, 148-154). Nothing reached the queue and nothing will.

Case: `enqueueRequest` writes the marker, then `renameSync(temp, inbox/<id>.json)` fails with `EACCES` (an inbox folder whose mode was changed) or `ENOSPC`. The producer logs the failure and retries after the operator frees space. The retry returns `duplicate` with the request id, the producer records the event as already delivered, and the bot never runs it.

Finding class: idempotency-state mismatch on a failure path.
Scope proof: the marker write, the rename and the retry branch are all in `enqueueRequest`; the failing call path is its public signature and the documented result.
Affected surface hints: every producer (git hook, event intake, channel listener), the `enqueue` CLI line printer, and the seen-marker folder under `<state root>/<identity>/requests/seen/`.

4. **Two drains can quarantine the same orphaned claim; the loser aborts its whole pass with `request-vanished`, and the scheduled drain records a backoff that delays every other queued request** -- request-drain.ts:360-366 -- At the start of a pass every claimed entry is checked and, when orphaned, quarantined. Two concurrent passes (the launchd drain and a hand-run `bots drain`, or two launchd instances) list the same orphan. The winner moves it to `quarantine/`; the loser's `quarantineRequest` calls `move`, gets `ENOENT`, and returns `request-vanished` (request-queue.ts:514-516). `drainQueue` returns that refusal immediately at request-drain.ts:365, before it processes a single entry in the watched folder. The CLI then exits as a run failure, and the scheduled path records a backoff for the next pass (installer.ts:1981-1990).

Case: the previous drain was killed with a request in `claimed/`. `bots drain` and the launchd drain start in the same second. Both see the orphan. The launchd drain quarantines it; the hand-run drain returns `request-vanished`, exits 24, and leaves the two new requests in `inbox/` for a later pass; the next scheduled pass backs off before draining them.

Finding class: check-then-act race between two consumers.
Scope proof: the reconciliation loop, the refusal and the queue move are in scope; `installer.ts` is cited only for the backoff consequence.
Affected surface hints: the drain CLI exit code, the drain backoff file, the quarantine reason files, and every request already waiting in `inbox/`.

5. **Whole-record rewrites of one run record by the drain and by `bots answer` are last-writer-wins, so an audit field or the workflow group can be dropped** -- run-record.ts:560-580 -- `setRunWorkflow` reads the record, adds `workflow`, and writes the whole record back. `stampAnsweredBy` in answer.ts:573-579 reads the same record, adds `answeredBy`, and writes the whole record back. Both are legitimate writers in different processes and neither takes a record lock. The later writer spreads the record it read, so the earlier writer's field disappears.

Case: a chain run parks on a question; the drain receives `awaiting-decision`, writes the workflow group at request-drain.ts:418, and the operator answers the item in the same window. `stampAnsweredBy` reads the record before the workflow write and writes it back after, dropping `workflow`; or the reverse drops `answeredBy`. The run's grouping or its answerer is then missing from `bots runs` and from the status summary built from the record.

Finding class: lost update on a shared record.
Scope proof: both writers are in scope; the only concurrency assumption is that two commands can run at once, which the CLI and the launchd drain already do.
Affected surface hints: `bots runs`, the status index's run summary, the record file under `<state root>/<identity>/records/`, and the audit question "who answered this run".

## Traceability Checks

| Protocol | Status | Applicable | Evidence | Note |
|----------|--------|------------|----------|------|
| `spec_code` | notApplicable | false | `specs/system-skilled-bots/004-continuous-improvement/spec.md:25` | The packet's spec describes the continuous-improvement loop and its measured baseline, not the reviewed runtime modules. No claim in it maps onto a line of the reviewed code. |
| `checklist_evidence` | notApplicable | false | none | The packet has `acceptance-criteria.md` but no `checklist.md`, so there is no `[x]` evidence set to reconcile. |
| `skill_agent` | not run | - | - | No agent definition is in the review target. |
| `agent_cross_runtime` | not run | - | - | No runtime mirror is in the review target. |
| `feature_catalog_code` | not run | - | - | Not run in this correctness pass. |
| `playbook_capability` | not run | - | - | Not run in this correctness pass. |

## Integration Evidence

- `bots drain` → `drainQueue` → `claimRequest` → `runBot` → `finishRequest` → `followChain`: the claimed-at-start reconciliation (request-drain.ts:360) and the done branch (request-drain.ts:446-450) were read end to end. The CLI's non-scheduled path is bots.cjs:869-895; the scheduled path is bots.cjs:869 with `installer.scheduledDrain`.
- `bots answer` → `answerItem` → item lock → `enqueueRequest` → `writeGenerationStamp`: answer.ts:332-378 and answerLocked 418-556 read end to end. The item lock is in `needs-you.ts` (out of scope) and is released in a `finally` at answer.ts:375-377.
- Run finalization → `writeRunRecord` → `writeGenerationStamp` → status index: run-record.ts:503-509 and state-root.ts:688-700; the consumer's staleness rule is status.ts:405-412 and its refresh 426-440.
- Cron → launchd: `translateCron`/`translateCronStarts` (cron-translator.ts:274-311, 386-422) feed `nextSlots` and `recordScheduledFire` (slot-accounting.ts:215-239). The slot snapshot is written before dispatch, so a held or refused fire is still counted once.

## Edge Cases

- **Scope boundary on locks.** The per-bot lease (`runner.ts`) and the needs-you item lock (`needs-you.ts`) are outside the review target. Findings 3 and 5 are stated only where the in-scope writer's read-modify-write is visible; if the out-of-scope lock serializes those callers, the severity drops. This is recorded rather than assumed away.
- **Kill window width.** Finding 1 needs a signal or host failure between two synchronous statements (or two filesystem writes for the wider variant). It is a legal daemon event, not an input, and the failure is silent and permanent. The probability is low; the consequence is a stalled workflow.
- **Two P1 candidates were downgraded.** The `--no-resume` option only promises to drop a resume still in `inbox/` (answer.ts:504-517); a resume already in `claimed/` is outside that promise, so the inability to cancel it is not reported. `readQuarantineReasons` (request-queue.ts:525-529) throws on a torn reason file, but no production caller uses it; `status` uses `quarantineByReason`, which is torn-safe, so this was not reported as a defect.
- **`enqueueRequest` throws on a failed temp write.** The function's declared result is a `Result`, but the temp write at request-queue.ts:160 is unguarded. A disk-full condition surfaces as an uncaught exception, not a named refusal. Recorded as an observation; it was not promoted to a finding because the failure is loud and writes nothing.
- **Ambiguity resolved by the lower severity.** Finding 2's stamp race has no data loss and self-heals on a later write; it stays P2. The routine-state race needs an operator action and a finalizing run in the same window; it stays P2.

## Confirmed-Clean Surfaces

- **Claim and at-most-once dispatch.** Owner sidecar written exclusively before the rename (request-queue.ts:385-421), `claim-lost` on a vanished source, and an orphan quarantined rather than re-run (request-queue.ts:428-438, request-drain.ts:360-366). No double dispatch was found on the supported paths.
- **Answer idempotency.** The item lock plus the stored-answer comparison makes a re-sent answer a `duplicate`, and a crash between the answer write and the enqueue is repaired by re-sending the same answer, because the resume key is the item id (request-record.ts:218-252, answer.ts:527-555).
- **Torn-file reads.** Queue records, run records, chain progress and routine state all catch a parse failure and return a refusal or an all-null state rather than throwing (request-queue.ts:441-458, run-record.ts:518-549, chain.ts:230-249, routine-state.ts:116-169). No reader in this set throws on a half-written JSON file.
- **Atomic writes.** `writeStateFile`, `writeThroughTmp` and `writeStateAtomic` all write a temp file and rename on one filesystem (state-root.ts:271-282, request-queue.ts:116-125, atomic-state.ts:624-642). No write in the reviewed set truncates a live file in place.
- **Cron translation.** Every branch either produces launchd dictionaries whose fire set matches cron (both day fields restricted without a star: either-match; one restricted: lone key; both `*`: omitted) or refuses with a named id (cron-translator.ts:234-262, 274-311). The 128-dictionary cap and the every-minute interval shortcut were checked against the merge path (cron-translator.ts:386-422).
- **Clock and DST accounting.** A fire is accounted against the previous slot snapshot; a backwards clock yields `previous = null` and first-fire semantics (slot-accounting.ts:215-228), so it re-accounts one slot and never re-dispatches. A DST gap day is counted as skipped slots and is never backfilled (slot-accounting.ts:152-185). No fire-twice path was found in the reviewed accounting code.

## Ruled Out

- **A stale owner sidecar stealing a live claim / a dead claim blocking forever.** `writeOwner` refuses when the recorded pid is alive and re-creates the sidecar when it is not (request-queue.ts:385-400); the recycled-pid variant is the cycle-01 item and was not re-reviewed.
- **A chain lock left by an exception.** `withChainLock` removes the lock in a `finally` and takes over a lock whose holder is gone by ESRCH or by an unreadable lock older than the wait (chain.ts:312-383); the timeout variant is the documented fallback and was not re-reported as the cycle-01 item.
- **A torn last JSONL line in the queue or state.** The queue is one file per request, not a JSONL log; every reader of a per-request file catches the parse failure. No JSONL queue reader exists in the reviewed files.
- **A cron expression that fires twice because of the lone-weekday rule.** The rule is `emit`, and the emitted set is a subset only when the author wrote an inconsistent day pair; that case is refused (`cron-day-fields-and`) rather than mistranslated (cron-translator.ts:234-262).
- **An answer applied twice.** Covered under Confirmed-Clean Surfaces; the lock, the stored-answer comparison and the key derivation together make the second application a duplicate.
- **A result event stored twice.** `resultEventKey(runId)` is the idempotency key and `sendResultEvent` re-sends the same prepared event on a failed write (result-ledger.ts:127-129, 256-272); the gateway stores a replayed event once.

## Next Focus

- Dimension: correctness (the only dimension this run reviews), with the remaining dimensions named but not covered.
- Focus area: no further iteration is dispatched under the cap. The next review run should take the security, traceability and maintainability dimensions, and should re-enter finding 1's chain windows with a live kill test.
- Reason: `maxIterations` is 1, so the loop stops here. The coverage gate will report the three unreviewed dimensions, which is the honest state of this focused pass.
- Rotation status: correctness reviewed; security, traceability and maintainability not started.
- Blocked/productive carry-forward: productive areas were the drain/chain handoff, the shared-state writers (`generation`, routine state, run record) and the queue's failure branches. Blocked: none.
- Required evidence for the next run: a kill test for the chain handoff, a two-process test for the generation stamp, and a torn-reason-file test for the status reader.

Review verdict: CONDITIONAL
