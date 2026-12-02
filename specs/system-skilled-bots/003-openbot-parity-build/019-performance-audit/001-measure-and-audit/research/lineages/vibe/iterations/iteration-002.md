# Iteration 2: Runtime per-command cost — the run and the drain

## Focus
The per-command half of the runtime surface: what one bot run costs inside `runner.ts`, what one queued request costs inside `request-drain.ts`, and why `queue-drain-10`'s 7209.7 ms over ten requests is cheaper per request than `bot-run-stub`'s single 1170.9 ms. Baseline rows read: `bot-run-stub` (1170.9 ms, 169.4 MB, 790 ms cpu), `queue-drain-10` (7209.7 ms, 138.5 MB, 1970 ms cpu), `cli-status-json` (268.2 ms) as the startup proxy.

## Actions Taken
1. Read `runner.ts` `runBot` and `runSeeded` for the per-run sequence: context, definition read, seed, lease, precheck, posture, secrets, skills, memory, dispatch, record, delivery.
2. Read `request-drain.ts` `drainQueue` for the per-request sequence and its loop shape.
3. Read `dispatch.ts` `dispatchHeadless` and `collectAllKnownSecrets`, and `secrets.ts` `knownSecretValues` and the keychain backend.
4. Read `loop-lock.ts` `startHeartbeat` for the per-run timer.
5. Read `scratch/harness/measure.mjs` `setupWorldQueue10` and the stub executor fixture.

## Findings
1. `bot-run-stub`'s 1170.9 ms minus the ~268 ms CLI startup leaves about 900 ms for one manual run, while `queue-drain-10`'s 7209.7 ms over ten requests is about 721 ms per request, so a queued run is cheaper than a manual one because the manual path also writes the definition approval before the lease. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1183] (baseline cases `bot-run-stub`, `queue-drain-10`, `cli-status-json`)
2. The drain processes requests strictly serially in a `for` loop over `listInbox(folders)` with `await run(...)` inside it, so ten queued requests cost ten times one run and two requests never overlap. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:379] That is the whole shape of `queue-drain-10`'s 7209.7 ms: ten sequential runs, not one batched pass (baseline case `queue-drain-10`).
3. Every run calls `collectAllKnownSecrets`, which reads every stored secret from the vault, and a keychain-backed entry costs one `security find-generic-password` subprocess per secret. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1404] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:720] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:645] Per-run cost therefore grows with the number of stored secrets, not with the number the bot declares, because the map deliberately holds every value any bot could read.
4. Each run spawns exactly one executor child, and the stub executor is itself a Node script, so every run pays a second Node launch on top of the CLI's own. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:757] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/vibe-stub.cjs:1] That second launch is the floor under the ~721 ms per-request figure in `queue-drain-10`.
5. The lease heartbeat is a 15 s interval that is `unref`'d, so it never holds the process open and never extends a run's wall time. [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts:63] [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts:806] This rules out a suspected per-run tail; the run's cost is the child, not the timer.

## Ruled Out
- A per-run heartbeat tail: the interval is unref'd, so it cannot hold the process open.
- Treating `queue-drain-10`'s 7209.7 ms as one batched pass: the drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds.

## Dead Ends
- No published figure covers this runtime's per-run bookkeeping, and this lineage may not measure, so the split between the child launch and the file writes inside the ~721 ms stays an inference from the call graph.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1183`, `:1404`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:379`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:757`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:645`, `:720`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts:63`, `:806`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/vibe-stub.cjs:1`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` (`setupWorldQueue10`)
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `bot-run-stub`, `queue-drain-10`, `cli-status-json`)

## Assessment
- New information ratio: 0.90
- Questions addressed: Which runtime startup and per-command costs dominate cold-start wall time, peak RSS and CPU in the bots CLI and its drain, runner, status and request-queue paths?
- Questions answered: Which runtime startup and per-command costs dominate cold-start wall time, peak RSS and CPU in the bots CLI and its drain, runner, status and request-queue paths?

## Reflection
- What worked and why: reading the drain loop and the run sequence side by side turned two baseline rows into a per-request decomposition, because the loop shape explains the total without any measurement.
- What did not work and why: trying to attribute the ~721 ms between the child launch and the bookkeeping has no evidence path, since the harness records only the total.
- What I would do differently: read the secret path before the run sequence next time, because the vault read is the one per-run cost that scales with operator data rather than with the bot.

## Recommended Next Focus
The jobs surface: which of the launchd jobs the installer renders stay up, what each one's idle cost is, and whether the drain job's `--scheduled` backoff path adds a wake-up the plain drain does not.
