# Iteration 2: routine logic against OpenBot routines and comparable schedulers

## Focus

Frontier node F-1-003 (depth 1). Read OpenBot's `docs/routines.md` and the runtime's routine, routine-state, slot-accounting and cron-translator modules, then compare schedule authoring, run history, retries, pause and resume and missed-run catch-up with Temporal Schedules and Kubernetes CronJobs. Selected interpretation: a "gap" is something an operator of a file-defined bot would feel, not every OpenBot server feature. Goals, event subscriptions and "ask a Bot to create a routine" are left out, because a routine written by a bot would let a bot schedule work, which the charter forbids.

## Actions Taken

1. Read `specs/system-skilled-bots/context/OpenBot-main/docs/routines.md` in full.
2. Read the headers, exports and key rules of `routine.ts`, `routine-state.ts`, `slot-accounting.ts` and `cron-translator.ts`.
3. Read the bots CLI usage text and the TUI's `Routine` payload struct.
4. Checked the 015 fix ledger for the floor-refusal defect of BOT-036 and BOT-038, and the 002 spec for the 20-enabled cap decision.
5. Web search on Temporal Schedules, Kubernetes CronJob and systemd timers.

## Findings

1. The Routines payload says nothing about time. A routine row carries `what`, `starts`, `does`, `until`, `untilMetAt`, `failureStreak` and `switch` [SOURCE: .skilled/crates/bots-tui/src/model.rs:157], so the Routines tab cannot show when a routine fires next, when it last ran, how that run ended or whether the last fire stood in for missed slots. The runtime already knows all three: the status module computes a next fire for scheduled rows [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:700], it holds a `lastRun` per bot [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:120], and slot accounting names each fire's slot, its lateness and the slots it stood in for [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:5]. Temporal's schedule CLI has `describe` and `list` beside `pause` and `trigger` (https://docs.temporal.io/cli/schedule/), and a Kubernetes CronJob keeps a history of finished Jobs per schedule (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/). Joining data the runtime already has into the routines payload is the cheapest high-value routine change.
2. A routine has one start. `starts` is a list, but more than one cron start is refused as `routine-starts-multiple-cron` and the detail says "one start is supported" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:95], and only the first start renders into the trigger the installer and status read [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155]. OpenBot's New routine screen offers "On a schedule, When something happens, or Now, once" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:38]. "Weekdays at nine and Fridays at four" therefore needs two bot folders with the same body. The cron translator already emits several calendar dictionaries for one expression [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:18], so several cron starts for one bot is an extension of an existing shape, not a new scheduler.
3. Missed slots are skipped, never replayed, and that matches OpenBot on purpose. OpenBot: "A routine's next run is a stamp, not a queue" and a backlog is drained "without firing anything for it" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:134]. Skilled bots: "Missed slots are summarized and never run: a backfill would turn one wake-up into a burst of unattended runs" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:10], with a grace window capped at 7,200 seconds [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:45]. Temporal offers a catchup window and an operator `backfill` (https://docs.temporal.io/evaluate/features/schedules), and Kubernetes has `startingDeadlineSeconds` (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/). No automatic backfill should be added. The operator gap is only visibility: the summary of missed slots exists in the fire record but not on the screen (finding 1), and `bots run <id>` is already the manual catch-up.
4. Failure is quiet until the tenth in a row. OpenBot posts "exactly one message" on "the first failure after a success" and a second when ten failures switch the routine off [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120]. The routine state module defines only the threshold of ten and the one fatigue question [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:41]; between failure one and failure ten the operator's only signal is the `failureStreak` number on a row [SOURCE: .skilled/crates/bots-tui/src/model.rs:171]. [INFERENCE: based on routine-state.ts holding no first-failure notice and a grep of the runtime lib for "first failure" returning nothing; a run's own delivery may still report a failed run for a bot that declares a delivery channel, which this iteration did not trace.] A one-time "this routine started failing" notice on the first failure after a success is an OpenBot rule the build left out.
5. There is no retry policy, and none is needed. A grep of `dispatch.ts`, `runner.ts` and `request-drain.ts` finds no retry count; the drain treats `lease-held` and `awaiting-resume-hold` as transient causes and tries the request again later [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:120]. OpenBot states that the fatigue rule "is deliberately not a retry policy" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:125]. Ruled out as a recommendation.
6. Schedule authoring has no preview. An author writes cron in BOT.md; the translator turns it into launchd dictionaries or refuses it by invariant id [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:5], and `describeStart` returns null for a cron expression it cannot phrase [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:167]. The CLI's schedule verb is `install` and `uninstall` only [SOURCE: .skilled/bin/bots.cjs:55]. Nothing prints "this will fire at these five times" before the schedule is live, and phrases are in the machine's local time with no zone named [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:167]. Kubernetes lets a CronJob name its zone with `.spec.timeZone` (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/). A read-only `bots schedule preview <id>` over the existing slot lister, printing the phrase, the zone and the next five slots, removes the "did I write the cron right" loop.
7. Overlap is handled and at parity. A fire that finds the bot's lease held is skipped and not counted as a failure [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:159], which is Temporal's default Skip overlap policy (https://docs.temporal.io/evaluate/features/schedules) and Kubernetes' `Forbid` (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/). No gap.
8. The one routine defect the manual run found is fixed, and it names a friction class. BOT-036 and BOT-038 saw the floor refusal surface as `checker-failed` instead of `routine-floor-15-minutes` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9]; the 015 fix pass made the installer preflight return the floor refusal by its own name [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:7]. The class is "a specific refusal hidden behind a generic wrapper name": the same first-pass run also met `skilled-tree-refused: skilled-tree-is-worktree` and `runner-unresolved` when installing from a worktree [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:28]. OpenBot's 20-enabled cap was left out by a recorded decision and is not reopened [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:115].

## Questions Answered

- How do OpenBot routines and comparable agent schedulers and job runners handle schedule authoring, run history, retries, pause and resume and missed-run catch-up, and what routine logic improvements does skilled bots still lack? Answered: time and history on the routines payload, a first-failure notice, a schedule preview and several cron starts per bot are the open gaps; retries, overlap, catch-up and pause are at parity or deliberately different.

## Questions Remaining

- F-1-005 (conversations and channels).
- Whether a failed run's delivery already tells the operator on failure one (finding 4's inference) needs one read of `delivery.ts` and the runner's failure path.

## Ruled Out

- A retry policy for routine runs: OpenBot rejects it by design and the drain already re-tries transient causes.
- Automatic backfill of missed slots: contradicts both products' stated rule.
- Bot-authored routines (`create_routine` from chat) and goals with event subscriptions: a bot would schedule or wake work, which the charter forbids.
- The 20-enabled cap: left out by a recorded 002 decision.

## Dead Ends

- systemd `list-timers` column semantics could not be confirmed from a primary page in one search; the comparison was made with Temporal and Kubernetes instead.

## Edge Cases

- Ambiguous input: "run history" could mean the Activity tab or a per-routine history; taken as per-routine, since Activity already lists runs.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:38, :107-145
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:95-99, :155-168
- .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38-41, :229
- .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:5-12, :45
- .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:5-10, :18
- .skilled/skills/system-skilled-bots/runtime/lib/status.ts:120, :700
- .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:120
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:159
- .skilled/bin/bots.cjs:29-110
- .skilled/crates/bots-tui/src/model.rs:157-174
- specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9, :28
- specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:7
- specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:115
- https://docs.temporal.io/evaluate/features/schedules
- https://docs.temporal.io/cli/schedule/
- https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/

## Assessment

- New information ratio: 0.75
- Questions addressed: F-1-003
- Questions answered: F-1-003

## Reflection

- What worked and why: reading OpenBot's routines doc before the runtime code. The doc states each rule with its reason, so each runtime module could be checked against one named rule and parity became a yes or no.
- What did not work and why: the systemd search returned man-page mirrors without the table I wanted, so that comparison was dropped.
- What I would do differently: trace the failed-run delivery path in the same pass, to close finding 4's inference.

## Recommended Next Focus

Frontier node F-1-005: conversations and channels. Read `conversation.ts`, `channel.ts`, `channel-queue.ts` and the three transports, OpenBot's channel handling, and compare threading, receipts, rate limits and offline replies with Slack, Telegram and WhatsApp platform rules.
