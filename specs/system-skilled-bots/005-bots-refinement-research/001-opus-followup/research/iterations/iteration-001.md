# Iteration 1: Scheduled-start overlap before the lease, and quarantine recovery

## Focus
Prior open questions 1 and 2 (prior synthesis section 12). Question 1 is read narrowly as: can two starts of the same installed cron job, with no operator acting, both run the pre-lease steps of `runSeeded` at once and race on state those steps write. Question 2 is read as: which code or documented procedure takes a request out of `requests/quarantine/`. Deferred reading: overlap between a scheduled run and a queued run of the same bot, which touches different pre-lease state and is covered by the lease itself.

## Actions Taken
1. Read the prior synthesis sections 5, 11 (eliminated alternatives), 12 and 13.
2. Read `runSeeded` in `runner.ts` from the seed to the lease acquisition, and `recordScheduledFire` in `slot-accounting.ts`.
3. Read the launchd job render (`plist-render.ts`) and the systemd render keys, then the local `launchd.plist(5)`, `launchd(8)` and `launchctl(1)` man pages for single-instance wording.
4. Searched every `.quarantine` reference in `runtime/lib`, `.skilled/bin/bots.cjs`, `bot-check.cjs`, `USER-GUIDE.md` and `ARCHITECTURE.md`.
5. Searched the 001, 003 and 004 decision records for quarantine recovery and the routine-state lock hold.

## Findings
1. **The only state a scheduled run writes before its lease is the slot snapshot.** `runSeeded` checks approval, then for `request.kind === 'scheduled'` calls `recordScheduledFire` before the hold checks and before `acquireLoopLock` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1408-1428]. `recordScheduledFire` reads the snapshot, accounts the fire and replaces the file with `writeStateAtomic`, taking no lock [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:215-238]. The continuation check only reads routine state before the lease [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1366-1371]. A manual run approves the definition before the lease, but that is operator-started [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1269-1276].
2. **Only one process per bot can carry the scheduled kind without an operator.** The single producer of a `scheduled` request is the `--schedule-index` argument the job file passes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:220] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:184-197]. Each cron bot gets one job, index 0, whose schedule merges every cron start [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829], and `recordScheduledFire` refuses any index other than 0 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:218]. The job is a plain timer job with `RunAtLoad: false` and no `KeepAlive` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-396], and the systemd service is `Type=oneshot` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:224].
3. **Two starts of that one job overlap only if the host scheduler starts a job that is still running, which neither launchd nor systemd does.** [INFERENCE: launchd runs one process per job label and does not start a timer job whose process is still alive, and starting an active systemd oneshot unit merges into the running start job. Neither guarantee is stated in the local `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` pages, which only say missed calendar intervals coalesce into one event on wake (launchd.plist(5) lines 365-366). Confirming it needs a host test: a job whose run outlasts its interval, checked for a second pid.] The remaining overlaps need an operator: a terminal `bots run <bot> --schedule-index 0` or a `launchctl kickstart` while the job runs. This matches the 004 hold, which records that the routine-state race "needs an operator's `bots enable` to land inside that window" [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714] [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:727].
4. **A leftover child of a dead scheduled run does not create a pre-lease overlap either.** When the runner process dies, the host sees the job end and the next fire runs alone. Its slot-snapshot write has no concurrent writer, and the leftover child then refuses the run `lease-held` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1404-1407].
5. **No code moves a request out of quarantine.** The only write into `quarantine/` is `quarantineRequest`'s move from `claimed/` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:681-695]. The other references read it: `readQuarantineReasons` and `quarantineByReason` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:706-720], the `quarantined` status rows [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:991-992] and the advisory `workflow.quarantined-events` check [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:225-229]. `bots chat --reset` rewrites a quarantined chat request's prompt in place and moves nothing [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:967-988]. `.skilled/bin/bots.cjs` holds no quarantine or requeue verb (grep for `requeue|quarantine` returned no line).
6. **The recovery path is a hand procedure recorded only in a 001 decision record.** The retry-bound ADR's costs say "the operator can re-enqueue by hand", and for a `resume` request that a second `bots answer` or `bots enqueue --key` prints `duplicate`, "until a requeue verb exists", so the operator removes the seen marker by hand first [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/005-request-pipeline/decision-record.md:190-191]. The seen marker is written exclusively and kept on a crash so an event is lost rather than run twice [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:16-20] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:212-225].
7. **The operator-facing guide does not carry that procedure.** The drain-line table tells the operator to "read the reason, then fix the request or the bot" and names no way to resend [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:2782]. A grep of `USER-GUIDE.md` for quarantine beside recover, requeue, by hand, move or remove found no procedure. [INFERENCE: an operator who reads only the shipped guide cannot recover a quarantined keyed or resume request without the spec ADR.]

## Recommendation candidates against the five-part bar
- **No lock before the scheduled lease (question 1).** Fails part 1: no unattended failure exists, because the host serializes the one job (findings 2 and 3). The 004 ADR-008 hold stands and the prior run's elimination of a routine-state lock is confirmed, not challenged.
- **RQ1 (candidate). Put the quarantine resend procedure in the guide.** Failure: a `resume` request quarantined `retry-bound` or `claim-orphaned`, and the operator's `bots answer` again prints `duplicate`. Evidence: findings 5 to 7. Existing guard misses it: the guide row points at the reason and stops, and the procedure lives in a spec ADR. Smallest change: one paragraph under the drain-line table or the orphan section of `USER-GUIDE.md` naming the seen-marker path and the `grep -l <request id>` lookup the ADR already gives. History: 001/005 ADR-002 records this cost as accepted "until a requeue verb exists" and decides nothing against documenting it. A requeue verb itself is not recommended: the 001 D11 decision that paused requests are not replayed and the at-most-once marker rule stand.
- **Quarantine pruning stays ruled out.** The prior run gated it on a recovery path. That path exists only by hand, so a cap would delete the only copy of recoverable work.

## Ruled Out
- A web read of the launchd man page: the WebFetch tool is not available to this leaf and sub-agents are barred, so the single-instance guarantee stays marked as inference.

## Dead Ends
- Local man pages for single-instance wording: none of `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` states it.

## Edge Cases
- Ambiguous input: "unattended starts of the same scheduled service" read as the same installed cron job. Scheduled versus queued runs of one bot are deferred; the lease covers them and the queued kind writes no slot snapshot.
- Contradictory evidence: none.
- Missing dependencies: WebFetch unavailable; host behavior marked inference with a named host test.
- Partial success: none.

## Sources Consulted
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:220, 1238-1440
- .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:205-238
- .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:184-197, 370-399
- .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:224
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:815-832
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:16-20, 212-225, 672-720
- .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:960-990
- .skilled/skills/system-skilled-bots/runtime/lib/status.ts:991-992
- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:225-229
- .skilled/skills/system-skilled-bots/USER-GUIDE.md:2782
- specs/system-skilled-bots/001-headless-bots-first-build/005-request-pipeline/decision-record.md:186-191
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md:705-735
- local man pages launchd.plist(5), launchd(8), launchctl(1)

## Questions Answered
- Can two unattended starts of the same scheduled bot service overlap before the lease is taken, and what recovery path exists for a quarantined request? Answered: no unattended overlap of the one job is reachable in code, given host single-instance behavior (inference, host test named). Quarantine recovery is a hand re-enqueue, plus a hand seen-marker removal for keyed and resume requests, documented only in a 001 ADR.

## Questions Remaining
- The four remaining strategy questions (focus areas 2 to 5).

## Assessment
- New information ratio: 0.82
- Questions addressed: question 1
- Questions answered: question 1

## Reflection
- What worked and why: reading `runSeeded` top-down isolated the single pre-lease write, which turned an open race question into a producer-count question the job renderer answers.
- What did not work and why: the man pages document coalescing on wake but not single-instance behavior, so the host guarantee could not be grounded locally.
- What I would do differently: confirm the host guarantee by a recorded host test in a later build packet rather than more reading.

## Recommended Next Focus
Focus area 2: whether the `/bots:schedule` and `/bots:status` result paths keep the CLI output, compared with R3 for `/bots:run`.
