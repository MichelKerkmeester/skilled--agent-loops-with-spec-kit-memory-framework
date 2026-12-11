# Iteration 4: O1 (no intake health row in `bots status`) and O2 (the inbox omits the notice delivery state)

## Focus

Focus area 4. Check observation O1 and observation O2 of the prior synthesis in code, and judge each against the five-part bar. R-F1 is carried to focus 5 as the strategy says, because it sits beside O2. Interpretation taken: "notice delivery state" means the channel outcome of the notice that announces a needs-you item, which the channel queue writes back onto the originating run's record.

## Actions Taken

1. Read the status report builder, its job filter and the listener row source (`runtime/lib/status.ts`, `runtime/lib/channel.ts`).
2. Read the intake listener's bind and health paths and the installer's intake id rules (`runtime/lib/event-intake.ts`, `runtime/lib/installer.ts`).
3. Read the inbox render in `.skilled/bin/bots.cjs` and the needs-you status row.
4. Traced the notice outcome from the channel queue's write-back through the status index into the bot row, and read the hold refusal that follows an open item (`channel-queue.ts`, `status-index.ts`, `runner.ts`, `delivery.ts`).
5. Searched the 001, 003 and 004 decision records for an intake status or notice-state display decision.

## Findings

1. **O1 is true in code.** The status report draws rows only for ids that pass `isBotId` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:615-616], and `isBotId` rejects any `intake:` id [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:164]. The only non-bot health rows are channel listeners, and they come from a listen lease per configured channel [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:621-629] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:764-768]. The intake writes no lease or health file. It only logs, and its bind failure resolves as `intake-listen-failed` into the job log [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:392-396]. The intake's `needs-reinstall` check result is dropped by the same filter, so a drifted intake job is invisible too [INFERENCE: based on status.ts:404 reading `check` only inside `botRow` and status.ts:616 never building a row for an intake id].
2. **The concrete O1 failure is a foreign process on the intake port.** The installer refuses a port another installed intake or a reserved Skilled port holds [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:119-137], but it cannot see an unrelated process. The intake is kept alive [SOURCE: .skilled/bin/bots.cjs:64], so it restarts and refuses every cycle, and webhooks are lost while `bots status` prints nothing about it. The installer's own comment names this restart loop for the reserved case [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:127]. **Candidate R-F3:** in `buildStatus`, push one `notes` line per installed intake check whose status is not `ok`, or one `intake <provider> installed` row, from `installed.checks` already in hand at status.ts:615. Liveness needs a lease the intake does not write, so the smallest change reports install state only and says so. A full up/down row would mean a new lease writer in `event-intake.ts`, which this bar does not earn yet. History check: no 001, 003 or 004 decision covers intake status. The 003 hits concern the poll reconcile key only [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:1238].
3. **O2 is true for the inbox and the needs-you row, and partly refuted for the bot row.** The channel queue writes the notice's terminal state (`delivered`, `failed`, `unknown`) back onto the originating run's delivery entry [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:517-539]. The status index mirrors each run's delivery entries, channel and state only [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:345-348], and the bot row prints `delivery channel:state` for the last run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:329-331] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:977]. So a failed notice is visible in `bots status` while its run is the bot's last run. The inbox payload and text carry no delivery field [SOURCE: .skilled/bin/bots.cjs:3098-3124], and the needs-you status row carries only item, run and expiry [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:411-423] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:971].
4. **The bot-row view lasts only until the next scheduled fire.** An open item makes the next fire write an `awaiting-decision-hold` refusal record [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1326-1339], and that record becomes the bot's last run, so the notice state drops out of the bot row at exactly the moment the operator most needs it [INFERENCE: based on status.ts:319-331 reading only the last run and runner.ts:1332 writing a new record per held fire]. The index drops the `itemId` and the target, so no reader can join a notice to its item today except by `runId` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:346-347].
5. **Candidate R-F4.** The needs-you row already holds `runId`, and the snapshot already holds every run's delivery rows. Add `delivery` to `ItemStatusRow` from `snapshot.deliveries` filtered by `identityKey` and `item.runId`, and print it on the status.ts:971 line. Copy the same join into the inbox payload only if the inbox should not need `bots status` alongside. That would need the index opened in `bots.cjs`, so it is the larger step and is not recommended first. History check: the 001 contracts record fixes the delivery-state vocabulary and adds no display rule [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/001-contracts-and-state-root/decision-record.md:453]. No 003 or 004 entry was found under notice or inbox wording.

## Ruled Out

- A health lease written by the intake: none exists, and `/healthz` answers only a live listener, so it cannot report a bind failure.
- The bots-tui as an O2 counterexample: its `deliver` hits are message passing in `update/reads.rs`, not delivery state.

## Dead Ends

- Reading the intake's `/healthz` as a status source: it needs a bound port, which the failure case lacks.

## Edge Cases

- Ambiguous input: "notice delivery state" read as the channel outcome of a needs-you notice. The run's own result delivery is a different entry and was not the subject.
- Contradictory evidence: the prior synthesis says the needs-you row shows none of the notice state, but the bot row does show it while the run is last. Both cited; O2 stands for the item surfaces.
- Missing dependencies: no live bot, intake or host scheduler was run. Finding 2's restart loop and finding 4's displacement are read from code.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:310-331,355-430,595-660,940-977`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:764-768`
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:176-195,380-410`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:116-175`
- `.skilled/bin/bots.cjs:64,3090-3130`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:512-545`
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:338-350`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90-98,260-276`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1322-1360`
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:344-360`
- 001, 003 and 004 `decision-record.md` files (grep)

## Assessment

- New information ratio: 0.90
- Questions addressed: Are observations O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) true in code?
- Questions answered: the same question. O1 true. O2 true for the inbox and the needs-you row, partly refuted for the bot row.

## Questions Answered

- O1: true. Intake ids are filtered out of rows, and no intake lease exists to read.
- O2: true for the item surfaces. The bot row shows the notice state only until the next held fire replaces the last run.

## Questions Remaining

- O6, O7 and the R1 to R5 refutation pass, plus R-F1 (focus area 5).

## Reflection

- What worked and why: following the notice outcome from its writer to every reader found the one surface that does show it, which the prior synthesis missed, and the hold refusal path showed why that surface fails in practice.
- What did not work and why: the history grep is vocabulary-bound, so "no decision found" is weak evidence, as in iteration 3.
- What I would do differently: open `status.vitest.ts` to see whether a test pins the needs-you row's fields, which would tell whether R-F4 breaks a contract.

## Recommended Next Focus

Focus area 5: check O6 (`/bots:run` chat and remember model one form each) and O7 (the scheduling mode declared `mutatesWorkspace:false` while it installs launchd agents) in code, then try to refute R1 to R5 and R-F1 by finding a guard the prior run missed.
