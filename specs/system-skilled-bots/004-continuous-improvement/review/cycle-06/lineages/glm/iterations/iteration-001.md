# Review Iteration 001 — Lineage glm (fanout-glm-1796360398699-g6nv7a)

**Dimension:** correctness
**Operator review focus (how this iteration addressed it):** the focus binds correctness-under-failure only — state-root lock races, crash recovery, enqueue/drain/answer idempotency, schedule clock edges. Every action this pass took was aimed at those four classes over the 15 scope files; the reported findings are all read-modify-write races between processes (focus class 1) plus crash residue (focus class 2). The already-fixed cycle-01 classes (producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout) were excluded by name, and the Rust crate was not opened.

## Dispatcher

- Run: fanout-glm-1796360398699-g6nv7a, generation 1, lineageMode new, iteration 1 of 1 (stop policy max-iterations).
- Review target: system-skilled-bots runtime logic under failure (state-root locking and atomic writes, request queue, drain and answer paths, run and result records, routines and the cron translator) in `.skilled/skills/system-skilled-bots/runtime/lib` and `.skilled/bin/bots.cjs`.
- Scope source: pre-bound `review-scope-files.txt` (15 files), read in order.
- steer.md: absent at iteration start (checked before init); no lead rulings to carry.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` (full, 869 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` (full, 557 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` (full, 468 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` (full, 392 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` (full, 580 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` (full, 586 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts` (full, 273 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` (full, 309 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` (full, 622 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts` (full, 454 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts` (full, 291 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` (full, 384 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts` (full, 264 lines)
- `.skilled/skills/system-skilled-bots/runtime/lib/run-history.ts` (full, 108 lines)
- `.skilled/bin/bots.cjs` (targeted: command surface map lines 302-3575 region scan; enable flow 3480-3575)
- Caller-context reads (traceability evidence only, not findings scope): `runtime/lib/runner.ts` (1055-1080, 420-428), `runtime/lib/installer.ts` (call sites of registerRoot), `runtime/lib/status.ts:858`.

## Findings by Severity

### P0 Findings

None.

### P1 Findings

1. **Concurrent routine-state writers lose the operator's enable (unlocked read-modify-write on routine-state.json)** — .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229
   `recordEnable` (routine-state.ts:229-232), `recordLastRun` (routine-state.ts:257-271), `recordUntilOutcome` (routine-state.ts:212-216) and `evaluateFatigue` (routine-state.ts:489-546) each read the whole state file, merge their fields, and write the whole object back with `writeStateAtomic` — with no shared lock across processes. The enable flow in `.skilled/bin/bots.cjs:3499-3525` calls `recordEnable` from the operator's process and then clears the `disabled` switch; a run that is closing calls `recordLastRun` from its own process (caller evidence: runtime/lib/runner.ts:1074, no lock taken). The write is atomic, but the read-modify-write is not: the second writer's full-object write is built from its earlier read and restores the first writer's cleared fields.
   The module's own contract says the opposite: routine-state.ts:59 (`enabledAt` — "Only runs dispatched later count toward the streak") and routine-state.ts:223-225 ("Writing `enabledAt` before the switches clears means a failed run that started before the enable is never counted after it").
   Case: (1) a bot fatigues; the `disabled` switch is set and `fatiguedAt`/`fatigueItemId` are written. (2) A run of that bot dispatched earlier is still finishing; at close it calls `recordLastRun`, which reads state S0 (fatiguedAt set). (3) Before that run's write lands, the operator runs `bots enable <bot>`: `recordEnable` reads S0 and writes S1 (enabledAt set, fatiguedAt null, fatigueItemId null). (4) The closing run's `recordLastRun` now writes S0+{lastRun*} — enabledAt is lost and fatiguedAt/fatigueItemId are restored. (5) The switch clears. `streakRunsByBot` (routine-state.ts:334-339) finds `enabledAt === null`, so its cutoff is gone and the ten pre-enable failures count again: the next single failure re-fatigues the bot the operator just enabled, instead of requiring ten fresh failures.
   Finding class: correctness (state transition race breaking a stated invariant)
   Scope proof: the defect is the in-scope module's own write path; caller evidence (runner.ts:1074, bots.cjs:3499-3525) is cited as context only.
   Affected surface hints: routine-state writers (enable/until/last-run/fatigue), the enable CLI verb, the routines view and the fatigue re-disable path.
   Case: the interleaving in the paragraph above; a run closing while the operator enables the same bot.
   ```json
   {"type":"claim","findingId":"R1-P1-001","claim":"recordEnable's field effects can be undone by a concurrent recordLastRun/evaluateFatigue/recordUntilOutcome full-object write because no lock serializes routine-state.json writers, breaking the stated enabledAt streak-cutoff invariant","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229",".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:257",".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:212",".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:495",".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:59",".skilled/bin/bots.cjs:3499",".skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1074"],"counterevidenceSought":"a lock file or single-writer discipline serializing all routine-state writers across processes; an ordering rule that makes the run-close write land before any enable can start","alternativeExplanation":"the two writes cannot interleave because the disabled switch prevents any run from closing after fatigue — rejected: the fatiguing run itself and any already-dispatched run close after the switch is set, and recordLastRun is called at exactly that close (runner.ts:1074)","finalSeverity":"P1","confidence":0.75,"downgradeTrigger":"if a caller-level lock outside the declared scope is proven to serialize enable against run close, or if recordLastRun is proven unable to overlap recordEnable in every real surface, downgrade to P2 (stale view only)"}
   ```
   Skeptic/Referee (compact, gate-relevant P1): skeptic pass searched for a serializing lock on the three writer paths and found none (enable verb takes no bot-level lock; the run process takes none at close); the write atomicity protects file integrity, not field effects. Referee verdict: keep P1 — the losing field is the one the module's own doc comment promises is decisive (routine-state.ts:223-225), and the effect is operator-visible (an enable silently reverted). Confidence held below P0 because the window needs a run closing exactly while the enable runs, and the failure direction is fail-safe (a bot stays off; it never runs when the operator forbade it).

### P2 Findings

2. **registered-roots file read-modify-write loses concurrent registrations and retirements** — .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:758
   `registerRoot` (state-root.ts:758-772) and `retireIdentityRoots` (state-root.ts:739-750) read the registered-roots file, mutate one map, and write the whole file back with no lock and no merge. Two checkouts registering concurrently (installer.ts:1214, installer.ts:1455) each write a list holding only their own path; an unregister running beside an install (status.ts:858) can write back a `retired` map without the other's entry or a `roots` map without the other's path.
   Finding class: correctness (lost update on shared state file)
   Scope proof: defect lives in the in-scope write paths; callers cited as reach evidence.
   Affected surface hints: `bots status` listing (a registered checkout vanishes or a retired identity reappears), installer preflight.
   Case: two `bots schedule` invocations for the same identity from two checkouts racing: each readRootsFile sees the other's path absent, each writes its own — one checkout disappears from every later status read until it re-registers.

3. **writeGenerationStamp read-modify-write drops increments under concurrent writers** — .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:688
   `writeGenerationStamp` (state-root.ts:688-701) reads `generation.json`, increments, and writes atomically. Its callers are many unrelated processes and locks: answer.ts:497/523/529/554 (item lock), runner.ts:424/1059/1636/1756/1788/1830/1845 (run process), needs-you.ts:652, channel-queue.ts:870/977, delivery.ts:483, skill-proposal.ts:476, run-record.ts:579. Two concurrent writers both read generation N and both write N+1; the state change one of them made is then covered by a stamp a status reader already counts as seen, so a derived status index can present stale data as fresh until the next unrelated write.
   Finding class: correctness (lost update; self-healing on next write)
   Scope proof: defect is the in-scope stamp function; callers cited as reach evidence.
   Affected surface hints: status index freshness only (the index is derived and rebuildable — state-root.ts:666-673).
   Case: `bots answer` on item A and a run closing write within the same instant: both advance the stamp 4→5, one change is masked; a status reader that cached 5 skips the rebuild that would have included the masked change.

4. **Run record full-overwrite RMW: setRunWorkflow and stampAnsweredBy can drop each other's field** — .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:560
   `setRunWorkflow` (run-record.ts:560-581, called by the drain at request-drain.ts:415-422 right after a chain run returns) reads the record, rewrites it with the workflow group, and bumps the stamp; `stampAnsweredBy` (answer.ts:573-580, called under the item lock only) reads the same record and rewrites it with `answeredBy`. Neither takes a record-level lock, and each write replaces the whole file built from its own read: an answer landing while the drain finalizes a chain-run record leaves one of the two optional fields lost in the on-disk record.
   Finding class: correctness (lost update on record fields)
   Scope proof: both write paths are in-scope modules; the interleaving window is narrow.
   Affected surface hints: chain run records (workflow group) and parked-run records (answeredBy) — metadata loss only; both fields are optional and read as null when absent (run-record.ts:538-546).
   Case: a chain step parks on a question; the drain writes the workflow group while a channel answer for the item stamps answeredBy; whichever writes second is built from the pre-write read and erases the first field.

5. **Crash between a claimed request's move and removeOwner leaks its owner sidecar forever** — .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:461
   `finishRequest` (request-queue.ts:461-465), `releaseClaim` (468-472), `retryRequest` (479-489) and `quarantineRequest` (500-517) remove the owner sidecar only after their rename succeeds. A kill between the two leaves `claimed/<name>.owner.json` with no claimed file; `listClaimed` filters sidecars out (request-queue.ts:350) and the orphan scan iterates only claimed request names (request-drain.ts:357-367), so no path ever revisits a sidecar whose request has left the folder. Each crashed finalize leaks one file, unbounded over time.
   Finding class: correctness (crash residue accumulates; no reader is blocked)
   Scope proof: in-scope module paths; no correctness effect on live requests.
   Affected surface hints: claimed/ folder hygiene; status readers that list the claimed folder count stale sidecars only through the filtered list (no effect).
   Case: drain claims a request, moves it to done/ and is killed before removeOwner: the sidecar stays in claimed/ permanently and repeats once per such crash.

## Traceability Checks

- **spec_code (core)** — status: partial. Ran the module-header contract against the implementation for all 15 files. Aligned examples: request-queue.ts:5-18 (one-rename claim, tmp/ staging, marker-then-rename loss semantics) matches enqueueRequest/claimRequest (request-queue.ts:155-180, 415-421); answer.ts:5-19 (answer-before-enqueue, key-on-item-id, re-send stores once) matches answerLocked (answer.ts:528-555) and request-record.ts:230-232; result-ledger.ts:5-13 (idempotent replay through the gateway) matches sendResultEvent (result-ledger.ts:256-273); slot-accounting.ts:14-17 (snapshot before dispatch, skipped slots never run) matches recordScheduledFire (slot-accounting.ts:215-239) and accountFire's backwards-clock defense (slot-accounting.ts:226, 160). Drift found: the routine-state invariant at routine-state.ts:59 and 223-225 is not upheld under concurrent writers (R1-P1-001). Evidence: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229.
- **checklist_evidence (core)** — status: notApplicable, applicable: false. The review target is runtime code files with no checklist artifact; no [x] items exist to verify. Evidence: target type is `files` (config reviewScopeFiles; no checklist.md governs these paths).

## Integration Evidence

- The drain's chain follow runs under `withChainLock` (request-drain.ts:310-317, 325; chain.ts:347-383) — the exact integration surface checked: the chain lock file `chains/<workflowId>/<chainRunId>.json.lock`, ESRCH dead-holder takeover at chain.ts:312-332, bounded 10 s wait with fallback at chain.ts:376. Review target files and reducer-owned surfaces were not modified.

## Edge Cases

- Ambiguity: the reach of R1-P1-001 depends on runner.ts (outside the declared target) never taking a lock around recordLastRun; verified the call site at runner.ts:1074 takes none, kept confidence at 0.75 with a downgradeTrigger rather than inflating to P0.
- Partial-success limit: `.skilled/bin/bots.cjs` (3575 lines) was read by structure scan plus the enable flow region, not line-by-line; queue/lock logic it exercises was reviewed through the lib modules. Any bots.cjs-only defect outside the scanned regions is unreviewed this iteration.
- Contradiction resolved: enqueue's marker-before-rename order loses an event on a crash between the two (request-queue.ts:162-178). Cited both sides: the header comment documents the tradeoff deliberately (request-queue.ts:15-16), so it is adjudicated as designed behavior, not a defect.

## Confirmed-Clean Surfaces

- Atomic write discipline: every in-scope state write uses temp-then-rename (`writeStateFile` state-root.ts:271-282, `writeThroughTmp` request-queue.ts:116-125, `writeStateAtomic` in run-record.ts:508, routine-state.ts:183, slot-accounting.ts:233) with temp cleanup on the error path.
- Item-lock exception safety: the answer path releases its lock in `finally` on every path (answer.ts:371-377); the chain lock removes in `finally` (chain.ts:381-383).
- Enqueue/drain/answer idempotency: seen-marker exclusive create dedupes re-sent events (request-queue.ts:162-168); resume requests key on the item id so a re-sent answer reports duplicate instead of queueing twice (answer.ts:528-531, request-record.ts:230-232); result events replay idempotently through the gateway with `IDEMPOTENCY_CONFLICT` short-circuit (result-ledger.ts:256-273).
- Claim race: two drains cannot both claim — the owner sidecar is created exclusively and the inbox→claimed rename is the single winner (request-queue.ts:385-421); a lost claim removes its sidecar (request-queue.ts:419).
- Kill-between-claim-and-run: the orphan pass quarantines dead-drain claims and never re-runs them (request-drain.ts:359-367), documented at request-drain.ts:122-126.
- Clock edges in schedules: a backwards clock makes the previous snapshot unusable and the fire is accounted as a first fire instead of mis-counting skips (slot-accounting.ts:226); skipped slots are summarized, never run (slot-accounting.ts:8-12, 168-175); the translator refuses the cron AND-day case it cannot express and emits the verified single-day-field rule (cron-translator.ts:234-262); an unreadable slot snapshot reads as null, never as a fire time (slot-accounting.ts:193-203).

## Ruled Out

- Torn last JSONL line breaking a reader: no in-scope module reads an append-only JSONL log; records are one-JSON-per-file written by rename (state-root.ts:271-282), and readers parse whole files with explicit refusal results (run-record.ts:518-549, request-queue.ts:441-458). Not applicable to this target.
- Same key enqueued twice running twice: prevented by the exclusive seen marker (request-queue.ts:162-168); the only bypass is a replay after `pruneSeenMarkers` removed the marker (request-queue.ts:294-328), which the header documents as the signed-source tradeoff (request-queue.ts:17-18).
- An answer applied twice: the stored text+scope comparison (answer.ts:439-445), the `resumeRequestId` short-circuit (answer.ts:528-531) and the derived request id (request-record.ts:140-142, validated at request-record.ts:293) close both double-apply paths; the no-resume drop only unlinking from the inbox (answer.ts:508-517) can miss an already-claimed resume, which is inherent to "still queued" and matches the doc at answer.ts:14-15.
- Stale lock blocking forever / stolen from a live owner: the chain lock's ESRCH rule plus unique rename takeover bounds every wait at 10 s with a fallback (chain.ts:312-383); the claim sidecar's recycled-pid case is the cycle-01 fixed class and was not re-opened.
- Half-written request or record reaching a reader: all writers stage in tmp/ (outside the watched inbox) and rename (request-queue.ts:116-125, 155-180); a crash mid-write leaves at most residue in tmp/, which no module reads.
- Cron that never fires or fires twice: launchd dictionary emission keeps one dictionary per slot tuple (cron-translator.ts:305-310), merges starts with exact-key dedupe (cron-translator.ts:406-416), and refuses the day-field AND case rather than mis-translating (cron-translator.ts:243-248); DST gap/repeat behavior belongs to launchd and slot accounting never backfills missed slots.

## Next Focus

- dimension: security
- focus area: trust boundaries across the queue and state files (untrusted request fields reaching prompts, roster and grant checks, secret handling in answers)
- reason: the loop's one iteration covered correctness under the operator focus; security is the next canonical dimension for a follow-up run (maxIterations=1 stops this lineage here)
- rotation status: correctness covered (1 pass); security, traceability, maintainability uncovered by this lineage
- blocked/productive carry-forward: productive — the RMW-race lens (read writers, check for a shared lock, reconstruct the interleaving) surfaced all five findings; prefer it for the remaining state files
- required evidence: file:line plus failing sequence for any reported defect

Review verdict: CONDITIONAL
