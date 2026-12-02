# Iteration 12: Cross-surface ranking — value against cost

## Focus
The four surfaces read against each other, so the synthesis can rank opportunities by value against cost rather than by surface. Every anchor cited here was re-read this iteration before it entered a ranking.

## Actions Taken
1. Re-read the twelve runtime, jobs and screen baseline rows and the three suite rows for the exact medians.
2. Re-read the eager runtime load and its call site to confirm the lever's shape.
3. Re-read the screen's poll interval, its poll call and the per-frame open-count scan.
4. Re-read the seen-marker prune and its null default.
5. Re-read the vault read and the pty test's poll constant.

## Findings
1. The runtime surface holds the largest interactive-latency lever: `cli-status-json` costs 268.2 ms against `cli-help`'s 31.5 ms, an 8.5× gap that is the eager `Promise.all` of sixteen modules, so a per-verb load is worth more than any other runtime row. (baseline cases `cli-help`, `cli-status-json`) [SOURCE: .skilled/bin/bots.cjs:629] [SOURCE: .skilled/bin/bots.cjs:635]
2. The screen holds the largest single CPU number in the baseline: `ui-dead-tty` burns 29980 ms of CPU after the terminal closes, about one core for the whole 30 s window, against 240 ms of CPU across the entire `ui-idle` soak, so the hang-up path outranks every idle-cost item on every surface. (baseline cases `ui-dead-tty`, `ui-idle`) [SOURCE: .skilled/crates/bots-tui/src/event.rs:103]
3. The suites surface has exactly one lever: `npm-suite`'s wall is 1.03× its slowest file, so worker count cannot help, and the ten slowest files are 59.1 % of the 2697.46 s test-sum, so the lever is per-file cost and its acceptance check is a wall figure. (baseline case `npm-suite`)
4. The jobs surface has no CPU lever: every soak row reports 0 % CPU and every RSS slope settles below its first reading, so the only real jobs levers are unbounded state growth and the two unmeasured jobs. (baseline cases `soak-intake-idle`, `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`) [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:318] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:98]
5. Value against cost sorts the candidates into two bands: the cheap high-value rows are the ones whose fix is a default or a guard (the seen-marker default, the hang-up exit path, the per-frame scan), while the expensive rows are the ones that need a restructure or a measurement first (per-verb lazy loading, suite splitting, the vault read). [INFERENCE: based on the four surfaces' measured spreads and the blast radius of each fix] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:858] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1404]

## Ruled Out
- Ranking by surface order rather than by measured spread: the jobs surface would rank first on process count and last on every measured cost.
- Ranking by absolute milliseconds alone: it would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait and the screen is a user-visible spin.

## Dead Ends
- A single scalar score across surfaces: the baseline's units differ (wall, CPU, RSS, wake-ups), so the ranking stays a value-against-cost ordering with the unit named in each row rather than a summed index.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none; the four surfaces' spreads are consistent with the per-surface iterations.
- Missing dependencies: the Signal daemon and the tunnel have no baseline case, so they rank on absence of evidence and are marked as such.
- Partial success: none.

## Sources Consulted
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `cli-help`, `cli-status-json`, `ui-idle`, `ui-dead-tty`, `npm-suite`, `cargo-suite`, the four soak rows)
- `.skilled/bin/bots.cjs:629`, `:635`
- `.skilled/crates/bots-tui/src/event.rs:24`, `:103`
- `.skilled/crates/bots-tui/src/view/panes.rs:858`
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:318`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:98`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1404`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:720`
- `.skilled/crates/bots-tui/tests/pty_smoke.rs:28`

## Assessment
- New information ratio: 0.90
- Questions addressed: Which of the four surfaces' measured costs is worth a phase, and in what order?
- Questions answered: the ranking question, as a value-against-cost ordering with the unit named per row.

## Reflection
- What worked and why: re-reading each anchor before it entered a ranking caught nothing wrong and cost one call, which is the right trade for a table the phase will act on.
- What did not work and why: trying to build one scalar score failed because the baseline's units are not commensurable.
- What I would do differently: rank by unit-normalised spread from the first iteration rather than accumulating per-surface numbers and sorting them at the end.

## Recommended Next Focus
Synthesis: write the Recommendations table with PF ids in rank order, each row carrying its area token, value, cost, a citation and a phase-shaped plan seed naming the baseline case that proves it.
