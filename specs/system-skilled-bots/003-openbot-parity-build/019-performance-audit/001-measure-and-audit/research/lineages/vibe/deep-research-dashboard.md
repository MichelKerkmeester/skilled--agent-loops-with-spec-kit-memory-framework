---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: Audit RAM and CPU use across four surfaces of skilled bots and rank improvement opportunities. Surface runtime: the bots CLI startup in .skilled/bin/bots.cjs and the drain, the runner, status and the request queue in .skilled/skills/system-skilled-bots/runtime/lib, for cold-start time, peak RSS and CPU per command and per bot run. Surface jobs: the launchd jobs that stay up, the drain job, the event intake listener, the channel listeners and the Signal daemon and tunnel jobs the installer renders, for idle CPU, wake-ups, memory growth and leaks. Surface screen: the bots-ui crate in .skilled/crates/bots-tui, for idle CPU, the 100 ms poll interval, redraw cost, memory with large inboxes and hang-up and orphan behaviour. Surface suites: the runtime npm suite and the crate cargo suite, for per-file cost, parallelism and the timeouts load causes. Give each of the four surfaces at least two iterations. The two-drain chain case in chain.vitest.ts is a known test defect under its own fix, so treat its baseline row as a re-measure and do not research its cause. In the baseline a single RSS step inside the fit window dominates rss-slope, so read each rss-slope row with the first and last RSS and the warm-up printed beside its median. Read the measured baseline in specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md and the code, and use web search for the known costs of crossterm, ratatui, tsx, vitest and better-sqlite3. Run no full test suite, no soak and no measurement. Call no launchctl, brew or keychain, start no listener and call no provider API. Web search is allowed and expected. Change no product file. Cite every product claim as [SOURCE: path:line], every web claim with its URL and every number with its baseline case id. No recommendation may let a bot start, queue, schedule or answer another bot, and none may add a desktop app, a research skip list or a browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids PF-01 upward in rank order of value against cost, Area as exactly one of the tokens runtime, jobs, screen or suites, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the scope, the files it touches, the baseline case that proves it and its first acceptance check.
- Started: 2026-12-02T03:09:05.274Z
- Status: COMPLETE
- Iteration: 12 of 12
- Session ID: fanout-vibe-1796180863001-988ws8
- Parent Session: 2026-12-02T03:07:37.299Z
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Runtime cold-start path: CLI startup and module load | runtime | 0.90 | 5 | complete |
| 2 | Runtime per-command cost: the run and the drain | runtime | 0.90 | 5 | complete |
| 3 | Jobs surface: the job inventory and what each shape costs at idle | jobs | 0.90 | 5 | complete |
| 4 | Jobs surface: growth, leaks and the kept-alive lifecycle | jobs | 0.90 | 5 | complete |
| 5 | Screen surface: the idle loop and the 100 ms poll | screen | 0.90 | 5 | complete |
| 6 | Screen surface: redraw cost and the large inbox | screen | 0.90 | 5 | complete |
| 7 | Screen surface: hang-up and orphan behaviour | screen | 0.90 | 5 | complete |
| 8 | Suites surface: where the npm suite's wall time goes | suites | 0.90 | 5 | complete |
| 9 | Suites surface: the cargo suite | suites | 0.90 | 5 | complete |
| 10 | Suites surface: timeouts, load and the chain re-measure | suites | 0.90 | 5 | complete |
| 11 | Screen surface: the hang-up contradiction between the crate test and the ui-dead-tty baseline row | screen | 0.90 | 5 | insight |
| 12 | Cross-surface ranking: the four surfaces read against each other by value against cost | ranking | 0.90 | 5 | insight |

- iterationsCompleted: 12
- keyFindings: 60
- openQuestions: 1
- resolvedQuestions: 4

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 4/5
- [x] Which runtime startup and per-command costs dominate cold-start wall time, peak RSS and CPU in the bots CLI and its drain, runner, status and request-queue paths?
- [x] Which long-lived launchd jobs, listeners and Signal daemon and tunnel jobs burn idle CPU, wake-ups or memory, and where do they leak?
- [x] What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- [x] Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?
- [ ] Which improvements rank highest by value against cost across the four surfaces, and what plan seed proves each one? [legacy-import]

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 1
- [ ] Which improvements rank highest by value against cost across the four surfaces, and what plan seed proves each one?

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- score sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- Last 3 ratios: 0.90 -> 0.90 -> 0.90
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.90
- coverageBySources: {"code":121,"github.com":1,"other":20,"ratatui.rs":1,"vitest.dev":2,"www.pkgpulse.com":1}
- WARNING event: novelty_signal_inert metric=newInfoRatio run=12 window=3 sparkline=▄▄▄ — newInfoRatio held flat at 0.9 across 3 iterations — the novelty signal is uninformative, so convergence and "not exhausted" claims derived from it are untrustworthy.
- Advisory event: trend_flatline metric=score run=12 window=3 sparkline=▄▄▄

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Attributing the status-to-help gap to `better-sqlite3`: the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the SQLite binding from the other fifteen modules without a measurement this lineage may not run. (iteration 1)
- No published per-module import cost exists for this runtime, and this lineage may not measure, so the split inside the 237 ms gap stays an inference from the import graph rather than a measured decomposition. (iteration 1)
- Treating `cli-help`'s 31.5 ms as the CLI's startup cost: it is the floor, not the cost, because the help path never loads the runtime. (iteration 1)
- A per-run heartbeat tail: the interval is unref'd, so it cannot hold the process open. (iteration 2)
- No published figure covers this runtime's per-run bookkeeping, and this lineage may not measure, so the split between the child launch and the file writes inside the ~721 ms stays an inference from the call graph. (iteration 2)
- Treating `queue-drain-10`'s 7209.7 ms as one batched pass: the drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds. (iteration 2)
- No baseline case covers the Signal daemon or the tunnel, and this lineage may not measure, so their idle cost stays unquantified rather than zero. (iteration 3)
- Reading the negative `rss-slope` rows as a leak: `soak-intake-idle` falls from 105.9 MB to 92.1 MB and `soak-listener-slack` from 116.8 MB to 102.2 MB, so both shrink after warm-up and the slope is a settling curve, not growth. (iteration 3)
- Treating the four kept-alive jobs as one cost: each is its own process with its own RSS, so the total is a sum, not a shared figure. (iteration 3)
- A memory leak in the listeners or the intake: every soak row ends below its first RSS, so the slopes are settling curves. (iteration 4)
- The 25 ms channel lock poll as the source of the 1.38/s idle wake-ups: it is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll. (iteration 4)
- The seen-marker folder has no baseline case and this lineage may not measure it, so its growth rate stays unquantified; only the missing default prune is established. (iteration 4)
- A memory problem on the screen: 4.3 MB with a flat slope is the smallest footprint of the four surfaces. (iteration 5)
- The real per-tick child cost cannot be derived from the baseline, because the shim is what the screen talks to; it stays an inference from `cli-status-json`'s 268.2 ms. (iteration 5)
- Treating `ui-idle`'s 0 % CPU as the screen's whole cost: the shim replaces the CLI, so the child cost is outside the measurement. (iteration 5)
- A leak behind `ui-inbox-large`'s 13.8 MB: the figure is the 5000-item payload, and the pane draws a window of it. (iteration 6)
- The 90 ms first frame cannot be split between JSON parse and model build from the baseline, because the harness records only the first frame's arrival. (iteration 6)
- The draw as the screen's cost centre: a no-change diff is about 2.3 microseconds and `ui-redraw` is 0.5 ms per key. (iteration 6)
- A slow but eventual exit: the row is censored at 30 s with `exited` 0, so no exit was observed inside the window. (iteration 7)
- The exact event crossterm reports on a closed pty cannot be established from the code alone, and this lineage may not run the case, so the trigger stays a named gap rather than a confirmed event kind. (iteration 7)
- The main loop as the source of the 29980 ms: it wakes four times a second and does not draw on a timeout. (iteration 7)
- A CPU-bound suite: 2.38 average cores against thirteen files in flight means the suite waits. (iteration 8)
- Raising the worker count as a fix: the wall is 1.03× the slowest file, so more workers cannot shorten it. (iteration 8)
- What the files wait on cannot be split from the baseline, because the reporter records durations and not the child processes or timers inside them. (iteration 8)
- A CPU-bound cargo suite: 0.19 cores across the wall means the suite waits. (iteration 9)
- The 58 render tests as the cost: they draw into a test backend and hold no child. (iteration 9)
- The split between cargo's freshness check and the test binaries cannot be derived from the baseline, because the case records one wall figure for the whole invocation. (iteration 9)
- A load-induced timeout in the baseline: `timeouts` is 0 across three runs, so no test hit the bound. (iteration 10)
- Researching the two-drain cause: the topic excludes it and the head already holds the fix. (iteration 10)
- The hook's own duration is not recorded, because vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time; the baseline's own note says the same. (iteration 10)
- A contradiction between the test and the baseline: they measure different terminal relationships, and the harness says so in its own docstring. (iteration 11)
- The exact crossterm return on a closed non-controlling pty cannot be established from the code, because the enabled modes leave no event kind for `map_event` to drop and no branch that would spin. The smallest next evidence is a probe that logs the `poll` and `read` results on a closed non-controlling pty; until then the 29980 ms is a measured fact with an unproven mechanism. (iteration 11)
- The worker thread as the spinner: it blocks on a channel receive. (iteration 11)
- A single scalar score across surfaces: the baseline's units differ (wall, CPU, RSS, wake-ups), so the ranking stays a value-against-cost ordering with the unit named in each row rather than a summed index. (iteration 12)
- Ranking by absolute milliseconds alone: it would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait and the screen is a user-visible spin. (iteration 12)
- Ranking by surface order rather than by measured spread: the jobs surface would rank first on process count and last on every measured cost. (iteration 12)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
Synthesis: write the Recommendations table with PF ids in rank order, each row carrying its area token, value, cost, a citation and a phase-shaped plan seed naming the baseline case that proves it.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
