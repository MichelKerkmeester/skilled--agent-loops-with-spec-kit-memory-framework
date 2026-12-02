# Iteration 3: Jobs surface — the job inventory and what each shape costs at idle

## Focus
The jobs surface's shape: which launchd jobs the installer renders, which of them stay up, and what each shape costs at idle. Baseline rows read: `soak-intake-idle` (0 % cpu, 93.2 MB, rss-slope -156.27 with first 105.9 MB and last 92.1 MB at 75 s warm-up, 0.27 wake-ups/s, 60 ms cpu-time), `soak-listener-idle` (0 %, 102.4 MB, slope 2.68 with first 116.4 MB and last 102.7 MB, 1.38/s, 150 ms), `soak-listener-slack` (0 %, 102.3 MB, slope -7.58 with first 116.8 MB and last 102.2 MB, 1.31/s, 170 ms), `soak-listener-whatsapp` (0 %, 94.1 MB, slope 8.14 with first 107.3 MB and last 94.3 MB, 0.14/s, 60 ms).

## Actions Taken
1. Read `plist-render.ts` for every job renderer and the launchd keys each one sets.
2. Read `installer.ts` for the throttle constants and which renderer each job kind uses.
3. Read `event-intake.ts` for the intake server shape and `channel-telegram.ts` for the listener poll shape.
4. Read `channel.ts` for the state-lock poll interval.
5. Read the four jobs baseline rows with their first and last RSS and warm-up beside each slope.

## Findings
1. The installer renders six job shapes: a cron job with `RunAtLoad: false` and a `StartInterval` or `StartCalendarInterval`, the drain job with `QueueDirectories` on the inbox and `RunAtLoad: false`, and four kept-alive shapes (listen, intake, daemon, tunnel) that all set `RunAtLoad: true` and `KeepAlive: true`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:383] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:422] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:501] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:538] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:578]
2. Every kept-alive job is a separate Node process that loads the whole runtime, so each one carries the RSS the baseline measures: 93.2 MB for the intake, 102.4 MB for the telegram listener, 102.3 MB for the slack listener and 94.1 MB for the whatsapp listener. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462] (baseline cases `soak-intake-idle`, `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`) Four kept-alive jobs therefore hold about 392 MB resident before any bot runs.
3. The drain job is the cheapest shape in the set: `QueueDirectories` makes launchd start it when a file lands in the inbox, and `RunAtLoad: false` means it costs nothing at login, so it has no idle cost at all. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:422] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:427] Its `ThrottleInterval` of 60 s is the only bound on how often a burst of requests can start it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:203]
4. Idle wake-ups split by transport, not by job count: the intake is an HTTP server with no timer of its own, so it wakes 0.27/s, while the channel listeners long-poll with a 30 s timeout, so they wake 1.38/s. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:337] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:58] (baseline cases `soak-intake-idle`, `soak-listener-idle`) The 1.38/s figure is about five times the intake's, and it is the poll loop, not the job.
5. The Signal daemon and the WhatsApp tunnel are not Node processes at all: the daemon runs `signal-cli daemon --http` and the tunnel runs the tunnel tool, so their idle cost sits outside the Node RSS the baseline measures and no baseline case covers either one. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:250] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:260] That is a coverage gap in the baseline, not a measured zero.

## Ruled Out
- Treating the four kept-alive jobs as one cost: each is its own process with its own RSS, so the total is a sum, not a shared figure.
- Reading the negative `rss-slope` rows as a leak: `soak-intake-idle` falls from 105.9 MB to 92.1 MB and `soak-listener-slack` from 116.8 MB to 102.2 MB, so both shrink after warm-up and the slope is a settling curve, not growth.

## Dead Ends
- No baseline case covers the Signal daemon or the tunnel, and this lineage may not measure, so their idle cost stays unquantified rather than zero.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: the daemon and tunnel have no baseline row; recorded as a coverage gap rather than a finding of zero cost.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:250`, `:260`, `:383`, `:422`, `:427`, `:462`, `:501`, `:538`, `:578`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:203`
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:337`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:58`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:377`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `soak-intake-idle`, `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`)

## Assessment
- New information ratio: 0.90
- Questions addressed: Which long-lived launchd jobs, listeners and Signal daemon and tunnel jobs burn idle CPU, wake-ups or memory, and where do they leak?
- Questions answered: none fully; the inventory and the idle split are answered, the leak question is not.

## Reflection
- What worked and why: reading the renderers rather than the installer's call sites gave the launchd keys directly, which turns the job inventory into a cost model without a measurement.
- What did not work and why: looking for a leak in the four soak rows found the opposite, because every slope is negative or small once the first and last RSS are read beside the warm-up.
- What I would do differently: read the daemon and tunnel argument builders before the Node job renderers, because they are the two jobs the baseline cannot see and they change what the inventory means.

## Recommended Next Focus
The leak question on the jobs surface: what the listeners and the intake hold in memory over a long idle window, whether the 15 s heartbeat or the 25 ms channel lock poll leaves a timer behind, and whether the drain job's `--scheduled` backoff path writes state a later pass re-reads.
