I'll review the bots runtime logic for failure-correctness defects. Let me start by reading all the target files.

Read-only review; no writes, so Gate 3 doesn't fire. Reading the core state/locking files first.

Core queue mechanics noted. Now the drain, record and answer files.

Now answer.ts and the routine/schedule files.

Now chain.ts, activity.ts, run-history.ts, plus slot-lister.ts for the slot enumeration semantics.

Now activity.ts and run-history.ts.

Now bots.cjs — the big file. Let me scan its structure first, then read in chunks.

Now the lock and append paths in the dependencies: needs-you item lock, conversation append, switches.

Let me check status-index's readRecords (run-history's source), memory.ts appends, and how the runner takes a lease vs the claimed request.

Let me check how the runner orders the failure notice vs fatigue evaluation, and the lease acquisition path relative to the claim.

Let me check workflow.ts's parse (for chain semantics) and the parts of bots.cjs around chat sendMessage + the remaining tail.

Let me scan the tail of bots.cjs (enable/disable/refresh/main) and the runVerb/scheduleVerb parts.

Let me verify the writeBotCursor call site and the answer.ts no-resume path once more.

Let me do a final targeted pass on a few skipped regions of bots.cjs and verify the remaining candidate defects.

Let me verify the remaining candidates: `writeOwner` exclusivity and the list filters in request-queue.ts.

`writeOwner` confirmed: `wx` create, on EEXIST reads pid → if alive `claim-lost`, else `rmSync` and retry. And `claimRequest` line 419 unconditionally `rmSync(owner.value)` on a lost rename — that's the shared sidecar path, which by then may hold the *winner's* live pid. Let me verify the remaining candidates.

Now cron-translator's merge path, the answer.ts regions, and routine-state's notice.

Confirmed: `translateCronStarts` drops non-calendar kinds at line 409, and `orphanedClaimDetail` uses the claimed file's mtime — which is the tmp-write (enqueue) time, not the claim time, since rename preserves mtime. Now let me check `translateCron`'s `special` kind, the needs-you item-id minting, and who else writes run records.

`special` is refused properly at line 277 — that candidate is dead. Record writers confirmed: `runner.ts:423`, `request-drain.ts:420` (setRunWorkflow), `answer.ts:578` (stampAnsweredBy), `channel-queue.ts:500`, `delivery.ts:361` — all unlocked read-modify-writes on the same record file. Now the needs-you item-id minting and routine-state's notice.

`runner.ts:1656` shows parked items use `itemId: runId` — same id family as `raiseFailureNotice`'s item id, but a failed run and a parked item can't share a runId, so no collision. Candidate dead. Now slot-lister.ts and a quick grep of bots.cjs fs ops.

slot-lister's DST handling is explicit and correct (nonexistent times dropped, repeated times pinned to first occurrence). bots.cjs does no direct state writes. Now let me re-verify exact lines in state-root.ts and request-drain.ts for the findings.

The 'done' route calls `followChain` *before* `finishRequest` (lines 452-453) — deliberate, so the chain-stall candidate is dead. `appendReply` after the move (455) remains a gap. Let me verify the last two candidates' exact lines in routine-state.ts and slot-accounting.ts.

All candidates verified. Let me confirm the `recordEnable`/`recordLastRun` write pattern in routine-state.ts and check delivery.ts's record append for the record-RMW finding.

Let me verify the `queueReadySteps`/`followChain` progress-write ordering for exact lines.

Let me check `makeTempPath`'s naming for collision safety in the shared atomic writer.

Let me check `writeBotCursor` in state-root.ts — two concurrent runs of one bot under different leases could regress the cursor.

Let me skim the drain/answer verb bodies in bots.cjs to be complete.

All verification complete. Writing up the findings.

```
FINDING 1
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:538
evidence: `writeRoutineState(stateRoot, identity, botId, { ...state, fatiguedAt: now.toISOString(), fatigueItemId: itemId })` — `state` was read at line 495, then `listNeedsYouItems` plus an item write happen before this write; `setSwitch(..., 'disabled')` follows at 542. The same unlocked read-modify-write pattern is in `recordEnable` (231) and `recordLastRun` (265). Sequence: a bot's 10th failed run reaches `evaluateFatigue` and reads state (enabledAt=T0, fatiguedAt=null); while it is still between the read and line 542, the operator runs `bots enable` (bots.cjs:3499-3524: answerItem → recordEnable → clearSwitch('disabled')) — recordEnable writes enabledAt=T1, fatiguedAt=null, then clears the switch; evaluateFatigue resumes, writes `{...stale-state}` clobbering enabledAt back to T0 and fatigueItemId, then re-sets the disabled switch.
claim: the operator's enable is silently reverted — the bot stays disabled and enabledAt rolls back, so the next failure counts pre-enable failures and re-fatigues immediately.
fix: serialize routine-state writes under a small lock (e.g. reuse the item lock or a per-bot state lock), or at minimum re-read `readRoutineState` and merge fields inside the write path of evaluateFatigue/recordEnable/recordLastRun/recordUntilOutcome.

FINDING 2
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:419
evidence: `if (!claimed.ok) rmSync(owner.value, { force: true })` unconditionally deletes the shared sidecar path. Combined with `writeOwner`'s check-then-act reclaim at line 397 (`rmSync(path)` after reading a dead/torn pid): drain D leaves a stale sidecar (died between writeOwner and rename); drains B and C both enter writeOwner — B removes D's stale file and writes pid B; C reads the file while it is absent or still stale, removes B's fresh sidecar, and writes pid C. Both return ok; C wins `move(inbox→claimed)`; B's `claim-lost` branch deletes the sidecar — C's live owner. The claimed request now has no owner file, and `orphanedClaimDetail` (line 433) falls back to `statSync(claimed file).mtimeMs`, which rename preserves from the tmp write — i.e. the ENQUEUE time, not the claim time. A request enqueued >CLAIM_GRACE_MS ago is reported 'no owner' instantly.
claim: a live claim loses its owner sidecar; the next pass-start orphan sweep quarantines the request mid-run, the running drain's finishRequest/retryRequest returns 'request-vanished' and aborts the whole pass, and the request is marked orphaned although it ran.
fix: in claimRequest only remove the sidecar when `ownerPid(owner.value) === process.pid`; in writeOwner re-verify the dead pid after rm (or rename-aside like needs-you's lock) before rewriting.

FINDING 3
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:577
evidence: `setRunWorkflow` reads the record JSON and rewrites it whole with no lock; `stampAnsweredBy` (answer.ts:578), delivery persist (delivery.ts:361) and channel-queue (channel-queue.ts:500) do the same on the same `records/<runId>.json`. Sequence: the drain calls setRunWorkflow for a chain-linked run (request-drain.ts:420) while a channel delivery appends a delivery entry to the same record — whichever writer reads first and writes last wins; the other's field is lost.
claim: a lost `workflow` group, `answeredBy`, or delivery entry; a lost delivery entry makes the ledger think the send never happened and the channel re-sends the result to the operator.
fix: route record updates through one compare-and-swap/lock, or write a merge patch under the same lock the item/queue code uses.

FINDING 4
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:698
evidence: `writeGenerationStamp` reads `previous` then writes `previous + 1` via writeStateAtomic with no serialization. Two writers (e.g. the drain's setRunWorkflow and a `bots answer`) both read N and both write N+1.
claim: one increment is lost; a status index keyed on the stamp considers itself current at N+1 while the second change was never indexed — stale status until the next bump, permanently if that was the last change.
fix: take the same lock used for the state write around the read+write, or derive the stamp from a monotonic source (e.g. content hash or max file version in the records dir).

FINDING 5
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:769
evidence: `registerRoot` does readRootsFile → mutate → writeStateAtomic with no lock; `retireIdentityRoots` (line 747) does the same on the same file. Two checkouts of one identity registering concurrently, or a retire racing a register, each read a pre-mutation copy.
claim: a registered root is dropped (that checkout never shows in status) or a retirement is lost (a retired identity reappears).
fix: serialize the read-modify-write of registered-roots under a lock file.

FINDING 6
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:439
evidence: `if (state === 'answered' && item.answer !== null && !noResume)` skips the answered-differently check when the caller passed --no-resume. Sequence: item already answered "approve"; `bots answer <id> --no-resume "deny"` — check skipped, state !== 'open' so nothing is written at 463-481, then the noResume block returns `status: 'reviewed'`.
claim: the different answer is silently dropped while the CLI reports success; the stored answer stays "approve".
fix: apply the stored.text/stored.scope comparison regardless of noResume.

FINDING 7
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:510
evidence: `if (listInbox(folders).includes(queued)) { unlinkSync(join(folders.inbox, queued)); }` — a check-then-act gap. A drain can claim the resume request between the `listInbox` and the `unlinkSync`; the unlink then throws ENOENT, which is swallowed.
claim: the already-claimed resume still dispatches, so --no-resume silently fails to stop the run it exists to stop.
fix: on ENOENT also attempt `unlinkSync(join(folders.claimed, queued))` plus the owner sidecar, or report 'already-claimed' instead of 'reviewed' when the unlink loses the race.

FINDING 8
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:455
evidence: `finishRequest` at 453 (and `quarantineRequest` at 465, 438) moves the request out of `claimed/` before `appendReply` writes the reply into the conversation. A crash between the two leaves the chat request in done/ or quarantine/ with no bot line ever appended.
claim: the human's message is permanently unanswered — `unansweredIds` reports it but nothing retries the append.
fix: append the reply before the queue move (the reply derives only from `outcome`), or make the next pass detect a done chat request with no reply and write it.

FINDING 9
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:292
evidence: in the CHAIN_SOURCE path, `progress.completed.push(link.stepId)` (line 315) is only persisted by the `writeChainProgress` at the END of `queueReadySteps`, after the enqueue loop (277-291). A crash between an enqueue and the write loses the completed mark on disk. Later, when another step T completes, a step with needs=[S,T] fails `completed.has(S)` and is never planned.
claim: silent permanent chain stall — queued steps run, but the needs-gated dependents of the lost mark never fire.
fix: persist progress right after the completed push (before the enqueue loop), then write again after the enqueues — a crash then loses only `started` marks, which the seen-marker dedup already repairs.

FINDING 10
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:528
evidence: `readQuarantineReasons` maps every `*.reason.json` through raw `JSON.parse(readFileSync(...))` — one damaged reason file throws the whole listing, whereas `quarantineByReason` (line 534) tolerates the same damage as `reason-unreadable`.
claim: a single corrupt reason file makes the entire quarantine listing throw, dropping every row for any status reader that uses it.
fix: wrap the parse per file like quarantineByReason does and count unreadable ones under UNREADABLE_REASON.

FINDING 11
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:233
evidence: `recordScheduledFire` reads the snapshot (223), computes the account, then unconditionally `writeStateAtomic`s the new snapshot — no lock. Two clones of one repository share one identity (state-root.ts doc), so two installed jobs for the same bot can fire concurrently; both read the same snapshot, and if the earlier fire's write lands last the snapshot regresses to its earlier scheduledAt/runId.
claim: the next fire's `previous` rolls back, so an already-consumed slot is counted skipped a second time, and `snapshot.runId` points at the older run so `readLastFire` reports lateness of the wrong run.
fix: serialize recordScheduledFire per (identity, botId) — e.g. write the snapshot inside the same loop-lease the run takes — or refuse to write when the stored snapshot is already newer.

FINDING 12
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:226
evidence: `usable` requires `previous.getTime() <= input.firedAt.getTime()`; when the clock moved backwards after a recorded fire (or a snapshot is future-dated), `usable` becomes null and `accountFire` takes the first-fire path — `slots.slice(-1)` at line 160 keeps only the latest slot.
claim: a real catch-up fire under a backwards-corrected clock silently drops every genuinely missed slot from the skipped summary — it reports zero missed slots.
fix: on a future `previous`, clamp the listing window to `previous` (or record the anomaly in the account) rather than taking the first-fire slice.

FINDING 13
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:645
evidence: `writeBotCursor` writes the cursor unconditionally — unlike `recordLastRun` (routine-state.ts:262), which refuses an out-of-order record by dispatchedAt. Two concurrent runs of one bot under different leases (the lease keys on specFolder) finish out of order: the earlier-dispatched run completing last overwrites the newer run's cursor.
claim: the stored cursor regresses; the bot's next run re-reads and re-acts on events it already processed.
fix: read the stored record and skip the write when its `runId`'s record has a later dispatchedAt (same guard recordLastRun uses).

FINDING 14
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:160
evidence: `writeFileSync(temp, ...)` sits outside the try that wraps the marker write (162-170): an fs error on the temp write (ENOSPC, EACCES, EROFS) escapes as a thrown exception while every other fallible step returns a named refusal under the `Result<EnqueueResult>` contract.
claim: callers get an uncaught throw where they expect a Result — in `queueReadySteps` it aborts the chain callback before the completed mark is written (compounds finding 9), in `answerLocked` it propagates past the lock's finally as a raw error.
fix: wrap the temp write in the same try style and return `{ ok:false, reason:'enqueue-write-failed', detail }`.

TOTAL 14
```
