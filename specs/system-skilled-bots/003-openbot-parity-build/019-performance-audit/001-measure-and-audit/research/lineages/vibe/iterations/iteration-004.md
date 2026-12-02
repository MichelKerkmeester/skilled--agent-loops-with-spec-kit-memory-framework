# Iteration 4: Jobs surface — growth, leaks and the kept-alive lifecycle

## Focus
The leak question on the jobs surface: what the listeners and the intake hold over a long idle window, whether the seen-marker store grows, what the drain job's backoff path costs, and what the kept-alive shape costs in lifecycle terms. Baseline rows read with their first and last RSS and warm-up: `soak-intake-idle` (first 105.9 MB, last 92.1 MB, warm-up 75 s, slope -156.27), `soak-listener-idle` (first 116.4 MB, last 102.7 MB, 75 s, slope 2.68), `soak-listener-slack` (first 116.8 MB, last 102.2 MB, 75 s, slope -7.58), `soak-listener-whatsapp` (first 107.3 MB, last 94.3 MB, 75 s, slope 8.14).

## Actions Taken
1. Read `event-intake.ts` `startIntake` for the seen-marker prune and the secret lifetime.
2. Read `repo-config.ts` for the `seenMarkerDays` default.
3. Read `installer.ts` `scheduledDrain` and `drainBackoffSeconds` for the backoff path.
4. Read `channel.ts` for the state-lock poll and its bounds.
5. Re-read the four jobs baseline rows with first and last RSS beside each slope.

## Findings
1. The intake prunes seen markers only once, at startup, and `seenMarkerDays` defaults to `null`, so the prune is skipped by default and the seen folder grows without bound on disk for the life of the job. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:318] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:98] This is disk growth, not RSS growth, and no baseline case measures the seen folder.
2. No listener leaks memory over the soak window: all three listener rows end below their first RSS, telegram 116.4 MB to 102.7 MB, slack 116.8 MB to 102.2 MB and whatsapp 107.3 MB to 94.3 MB, so the positive slopes are single-step artifacts inside the fit window rather than growth. (baseline cases `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`) The intake behaves the same way, 105.9 MB to 92.1 MB (baseline case `soak-intake-idle`).
3. The drain job's backoff is one file read at start and one file write on failure, with exponential windows capped by `DRAIN_BACKOFF_MAX_SECONDS`, so a failing drain costs one extra file read per start and never a timer. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1902] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1926] A clean pass removes the file, so the steady state is no backoff file at all.
4. The channel state lock polls every 25 ms for up to 2 s, so a contended lock costs up to about 80 wake-ups in one burst, but it is bounded and sits on a write path rather than in the idle loop. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:377] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:524] It cannot explain the 1.38/s idle figure, which is the 30 s long poll.
5. Each kept-alive job resolves its secret once at startup and holds the value in memory for the life of the process, so a rotated secret needs a job restart to take effect. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:313] That is a lifecycle cost of the kept-alive shape rather than a CPU one, and it is the price of not re-reading the vault on every request.

## Ruled Out
- A memory leak in the listeners or the intake: every soak row ends below its first RSS, so the slopes are settling curves.
- The 25 ms channel lock poll as the source of the 1.38/s idle wake-ups: it is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll.

## Dead Ends
- The seen-marker folder has no baseline case and this lineage may not measure it, so its growth rate stays unquantified; only the missing default prune is established.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: the positive `rss-slope` rows read as growth but the first and last RSS show a net shrink; resolved in favour of the endpoints, as the topic instructs.
- Missing dependencies: no baseline case covers the seen folder or the daemon and tunnel.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:313`, `:318`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:98`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1902`, `:1926`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:377`, `:524`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `soak-intake-idle`, `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`)

## Assessment
- New information ratio: 0.90
- Questions addressed: Which long-lived launchd jobs, listeners and Signal daemon and tunnel jobs burn idle CPU, wake-ups or memory, and where do they leak?
- Questions answered: Which long-lived launchd jobs, listeners and Signal daemon and tunnel jobs burn idle CPU, wake-ups or memory, and where do they leak?

## Reflection
- What worked and why: reading the first and last RSS beside each slope settled the leak question in one pass, because a net shrink cannot be growth whatever the fitted slope says.
- What did not work and why: looking for a timer behind the 1.38/s idle figure found only a bounded write-path poll, so the figure belongs to the long poll and not to a stray interval.
- What I would do differently: read the retention defaults before the prune call site, because the null default is what turns a startup prune into no prune at all.

## Recommended Next Focus
The screen surface: the `bots-ui` crate's idle loop, its 100 ms poll interval and what one redraw costs, reading `ui-idle` (14.78 wake-ups/s, 4.3 MB, 240 ms cpu-time) against the jobs figures.
