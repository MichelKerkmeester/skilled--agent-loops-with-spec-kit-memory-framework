# Review Iteration 001

## Dispatcher

- Run: `fanout-luna-1796360398699-g6nv7a`; executor metadata identifies `cli-codex` / `gpt-6-luna`.
- Route: `mode=review`, target agent `deep-review`; the dispatcher resolved the executor-dispatch step as satisfied for this inline lineage, so no nested executor was started.
- Scope: the 15 paths listed in `specs/system-skilled-bots/004-continuous-improvement/review/cycle-06/lineages/luna/review-scope-files.txt`.
- Iteration: 1 of 1; stop policy `max-iterations`.

## Dimension

**Correctness.** I reviewed the operator's failure focus across enqueue publication, drain claim recovery, answer idempotency, routine last-run ordering, run-record writing, and schedule-facing code. The pass found two queue crash windows that can strand accepted work and one clock rollback case that leaves routine last-run state stale. State-root lock interactions, result-ledger recovery, and DST slot generation remain unresolved; the one-iteration cap and pre-bound file list limit this pass.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:155` — temp, seen-marker, and inbox publication; claim ownership and orphan detection.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:357` — orphan-claim handling and dispatch ordering.
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:371` — per-item lock, duplicate-answer handling, and resume enqueue.
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:688` — generation read-modify-write path.
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:503` — run-record write delegation.
- `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:140` — result-ledger initialization and authorization setup.
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:257` — routine last-run ordering guard.
- `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:327` — local-zone preview and next-slot delegation.
- `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:152` — fired-slot accounting and previous-fire ordering.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **A seen marker can permanently suppress an unpublished enqueue** -- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162-177` -- The function creates the exclusive seen marker before renaming the complete temp request into the inbox. If the process dies in that interval, a retry with the same key sees `EEXIST`, returns `duplicate`, and does not restore an inbox request. The comment at line 175 confirms the marker is intentionally retained after rename failure, so this is not only a theoretical torn write.
Finding class: reliability
Scope proof: `request-queue.ts` is in the pre-bound review-scope file list.
Affected surface hints: enqueue idempotency; answer resume enqueue; request inbox.
Case: An event is written to the temp folder, its seen marker is created, and the process is killed before the temp-to-inbox rename; the producer retries the same key and receives `duplicate` while the inbox still has no request.
Claim adjudication: {"type":"crash-consistency","claim":"A process stop after exclusive seen-marker creation but before inbox publication makes a retry with the same idempotency key return duplicate without a runnable inbox request.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162-177"],"counterevidenceSought":["The request body is complete before the marker is created.","The exclusive marker prevents concurrent same-key duplicates."],"alternativeExplanation":"The ordering deliberately prefers at-most-once behavior; however, no recovery in this enqueue path reconciles the durable marker with the unpublished temp request.","finalSeverity":"P1","confidence":0.96,"downgradeTrigger":"Downgrade if an in-scope recovery path reconstructs the inbox request from the temp file and marker before a retry is classified as duplicate."}

2. **A dead drain quarantines a request claimed just before dispatch** -- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:357-368` -- The next drain quarantines every orphaned claim before reading the inbox. A process killed after `claimRequest` moves the request into `claimed/` but before the `run(...)` call leaves no run dispatch; recovery still quarantines it and never retries it from the inbox.
Finding class: reliability
Scope proof: `request-drain.ts` and `request-queue.ts` are in the pre-bound review-scope file list.
Affected surface hints: request claim recovery; queued run dispatch; quarantine recovery.
Case: A drain writes the owner sidecar and moves the request from inbox to claimed, then is killed before `run(...)` at lines 397-410; the next drain sees the dead PID and moves the request to quarantine at lines 357-368 without executing it.
Claim adjudication: {"type":"crash-recovery","claim":"An orphaned claim is quarantined without checking whether dispatch began, so a crash after claim and before run invocation loses automatic execution of an accepted request.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:415-420",".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:357-368",".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:397-410"],"counterevidenceSought":["Quarantine avoids replay when the prior drain may already have dispatched.","A live owner PID prevents another drain from taking an in-flight claim."],"alternativeExplanation":"The policy favors at-most-once dispatch to avoid duplicate runs, but it also quarantines the provable pre-dispatch crash window and offers no automatic reconciliation with run records.","finalSeverity":"P1","confidence":0.91,"downgradeTrigger":"Downgrade if recovery checks the run record for the request and requeues an orphan when no dispatch record exists."}

### P2 Findings

3. **Clock rollback can leave the routine's last-run state stale** -- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:262-270` -- A later run is discarded from routine state whenever its wall-clock `dispatchedAt` parses earlier than the previous `lastRunAt`. If the system clock moves backward between runs, the real later run is ignored and the previous run remains the reported last run until a later timestamp passes the old value.
Finding class: correctness
Scope proof: `routine-state.ts` is in the pre-bound review-scope file list.
Affected surface hints: routine last-run metadata; bot status.
Case: Run A records `lastRunAt=10:05`; the host clock moves back to 09:55; run B dispatches and finishes at 09:56; `recordLastRun` returns without writing B because 09:56 is less than 10:05.

## Traceability Checks

- `spec_code`: blocked / not applicable to this pass. The declared review scope contains runtime code paths only, so no spec-to-code pair was read and no alignment claim is made.
- `checklist_evidence`: blocked / not applicable to this pass. No acceptance checklist was in the pre-bound review scope.

## Integration Evidence

- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:397-410` passes the claimed request to the injected run function only after claim, parse, and identity checks; this is the dispatch boundary behind finding 2.
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:371-377` serializes answer handling per item, and lines 527-555 reuse the item's stored resume request ID; this supports ruling out concurrent duplicate application for the same item in this pass.
- `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:13` delegates slot enumeration to `./slot-lister.js`, which is not in the pre-bound target file list; DST gap/repeat behavior is therefore not adjudicated here.
- `.skilled/commands/deep/assets/deep-review.yaml` is the workflow surface used for inline iteration, terminal-gate recording, reduction, and synthesis. Its executor-dispatch branch was treated as satisfied per the dispatcher instruction.

## Edge Cases

- The run is capped at one iteration while four dimensions are configured. Security, traceability, and maintainability remain uncovered; the required terminal coverage gate is expected to record that gap rather than silently pass it.
- The review-discipline persona marks reports/configuration read-only, while the dispatcher explicitly requires `phase_synthesis` and names the lineage as the complete write surface. I record this conflict and follow the dispatched workflow within the lineage boundary; source files and files outside the lineage remain untouched.
- An exploratory read of `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` was outside the pre-bound 15-file list and was used only to challenge a generation-stamp race hypothesis. No finding or conclusion relies on that file; this is recorded as a scope-discipline deviation.
- The implementation of cron slot enumeration is outside the pre-bound file list, so schedule DST behavior remains blocked rather than treated as clean.

## Confirmed-Clean Surfaces

- Same-item answers acquire an item lock before rereading and mutating the item (`answer.ts:371-377`, `418-445`). A repeated answer with an existing resume ID returns that ID instead of enqueuing a second resume (`answer.ts:527-555`).
- The run-record writer validates the record and delegates publication to `writeStateAtomic` (`run-record.ts:503-509`); the imported helper's implementation was outside this pass's source scope.
- `recordLastRun` prevents an older dispatched timestamp from overwriting a newer one (`routine-state.ts:257-270`); the guard itself causes finding 3 under host clock rollback.

## Ruled Out

- Concurrent duplicate enqueue with a healthy process: the exclusive seen-marker creation allows one same-key enqueue to win (`request-queue.ts:161-169`). The crash gap after that marker is covered by finding 1.
- Concurrent duplicate answer to one needs-you item: the per-item lock wraps the locked read/update (`answer.ts:371-377`, `418-445`).
- Cycle-01 exclusions supplied by the dispatcher were not reopened.

## Next Focus

- Dimension: security
- Focus area: trust boundaries and authorization in the same pre-bound runtime files
- Reason: correctness was reviewed in this iteration; the configured one-iteration cap is reached
- Rotation status: remaining
- Blocked/productive carry-forward: queue state-transition tracing was productive; cron slot enumeration and result-ledger crash recovery remain blocked by scope and pass budget
- Required evidence: authorization checks, input validation boundaries, and caller-to-runtime paths in the listed files

Review verdict: CONDITIONAL
