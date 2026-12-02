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
- Started: 2026-12-02T03:09:00.918Z
- Status: COMPLETE
- Iteration: 1 of 1
- Session ID: fanout-fable-1796180863001-988ws8
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Cross-surface trace of the baseline outliers across runtime, jobs, screen and suites | cross-surface | 0.93 | 15 | complete |

- iterationsCompleted: 1
- keyFindings: 15
- openQuestions: 1
- resolvedQuestions: 4

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 4/5
- [x] Where do the cold-start time, peak RSS and CPU of the bots CLI commands and of one bot run come from, and what removes them?
- [x] What does the bots-ui event loop cost while idle and on redraw, and why does it keep running after the terminal hangs up?
- [x] Which files and patterns dominate the npm and cargo suite cost, and how does parallelism cause the timeouts seen under load?
- [x] Which opportunities rank highest by value against cost across the four surfaces?
- [ ] What do the long-lived launchd jobs cost while idle, and where do their wake-ups, memory growth or leaks originate? [legacy-import]

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 1
- [ ] What do the long-lived launchd jobs cost while idle, and where do their wake-ups, memory growth or leaks originate?

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- score sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- Last 3 ratios: 0.93
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.93
- coverageBySources: {"betterstack.com":1,"code":1,"docs.rs":1,"github.com":1,"main.vitest.dev":2,"nodejs.org":1,"other":19,"raw.githubusercontent.com":1,"vitest.dev":1,"www.sqlite.org":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A flag-only switch to Node type stripping: the lib's 357 `.js` specifiers block it. (iteration 1)
- A published benchmark of tsx against native type stripping: one search found none. (iteration 1)
- An upstream crossterm issue for the closed-terminal spin: one search found none. The vendored source is the evidence. (iteration 1)
- Inbox size as a memory problem: `ui-inbox-large` 13.8 MB at 5000 items. (iteration 1)
- Queue length as a drain memory cost: `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB. (iteration 1)
- Redraw cost as a screen opportunity: `ui-redraw` 0.5 ms per key leaves nothing to rank. (iteration 1)
- The native SQLite binding as the status memory cost: 7.1 MB above an empty drain (`cli-status-json` against `cli-drain-empty`). (iteration 1)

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
Jobs over hours: a soak long enough to show growth, plus a baseline case each for the Signal daemon and the tunnel. Then a per-child timing split of one bot run, to attribute the 686 ms per request in `queue-drain-10`...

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
