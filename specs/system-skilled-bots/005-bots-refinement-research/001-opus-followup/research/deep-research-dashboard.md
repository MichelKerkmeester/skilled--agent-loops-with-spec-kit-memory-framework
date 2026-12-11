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
- Topic: Follow-up to the 30-iteration bots refinement research. Read specs/system-skilled-bots/005-bots-refinement-research/research/research.md first as prior state; do not re-derive its R1-R13 except to challenge them. Scope: the system-skilled-bots skill, its /bots:* commands and the bots-tui Rust screen, read only. Five focus areas, one per iteration: (1) open question 1, whether two unattended starts of the same scheduled service can overlap before the lease, and open question 2, what recovery path exists for a quarantined request; (2) open question 3, whether the /bots:schedule and /bots:status result paths keep the CLI output, compared with R3 for /bots:run; (3) open question 4, whether a pty case can override a shim's hard-coded --fixture-scenario ok, and open question 5, whether a fatigue needs-you item reaches a configured channel or only the local inbox; (4) check observation O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) in code; (5) check O6 (/bots:run chat and remember model one form each) and O7 (the scheduling mode declared mutatesWorkspace:false while it installs launchd agents), then try to refute R1 to R5 by finding a guard the prior run missed. Every recommendation must pass the five-part no-overengineering bar: a concrete failure, path:line evidence, why the existing guard misses it, the smallest change, and a history check against the 001, 003 and 004 decision records. Change no bots code.
- Started: 2026-12-10T04:43:38.000Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: 2026-12-10T04:43:38.000Z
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
| 1 | Focus area 1: open question 1 (can two unattended starts of the same scheduled bot service overlap before the lease is taken) and open question 2 (what recovery path exists for a quarantined request). | queue-and-scheduling | 0.82 | 7 | complete |
| 2 | Focus area 2: whether the `/bots:schedule` and `/bots:status` result paths keep the CLI output, compared with R3 for `/bots:run`. | command-result-paths | 0.79 | 6 | complete |
| 3 | Focus area 3: whether a pty case can override a shim's hard-coded `--fixture-scenario ok` (open question 4), and whether a fatigue needs-you item reaches a configured channel or only the local inbox (open question 5). | - | 0.83 | 6 | complete |
| 4 | Focus area 4: check observation O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) in code | observability | 0.90 | 5 | complete |
| 5 | Focus area 5: check O6 (`/bots:run` chat and remember model one form each) and O7 (the scheduling mode declared `mutatesWorkspace:false` while it installs launchd agents) in code, then try to refute R1 to R5 | commands | 0.81 | 7 | complete |

- iterationsCompleted: 5
- keyFindings: 41
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] Can two unattended starts of the same scheduled bot service overlap before the lease is taken, and what recovery path exists for a quarantined request?
- [x] Do the /bots:schedule and /bots:status result paths keep the CLI output, the way R3 says /bots:run's success template does not?
- [x] Can a pty test case override a shim's hard-coded --fixture-scenario ok, and does a fatigue needs-you item reach a configured channel or only the local inbox?
- [x] Are observations O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) true in code?
- [x] Are O6 (/bots:run chat and remember model one form each) and O7 (scheduling mode declared mutatesWorkspace:false while installing launchd agents) true in code, and does any guard the prior run missed refute R1 to R5?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▃▃▂▂▁▁▂▂▃▃▄▅▆▇█▇▆▅▃▂
- score sparkline: ▃▃▂▂▁▁▂▂▃▃▄▅▆▇█▇▆▅▃▂
- Last 3 ratios: 0.83 -> 0.90 -> 0.81
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.81
- coverageBySources: {"code":98,"other":3}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A web read of the launchd man page: the WebFetch tool is not available to this leaf and sub-agents are barred, so the single-instance guarantee stays marked as inference. (iteration 1)
- Local man pages for single-instance wording: none of `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` states it. (iteration 1)
- An auto versus confirm drift in either route. The diffs show only the checkpoint and the CANCELLED outcome. (iteration 2)
- None this iteration. (iteration 2)
- Treating the status row as an equivalent of the preview output. The status next fire covers installed, unheld schedules only (`status.ts:815`). (iteration 2)
- A background sweeper that tells open needs-you items. None exists among the `listNeedsYouItems` callers. (iteration 3)
- A scenario passed by environment. The fixture reads none, and the shim reads none either. (iteration 3)
- An argument-level override after the verb. The fixture loop stops at the verb by design (`fixtures/README.md:40`). (iteration 3)
- Looking for a decision-record entry that chose inbox-only for fatigue. None was found under fatigue wording. A search under other words such as "streak" or "switch off" would be the next narrow check. (iteration 3)
- A health lease written by the intake: none exists, and `/healthz` answers only a live listener, so it cannot report a bind failure. (iteration 4)
- Reading the intake's `/healthz` as a status source: it needs a bound port, which the failure case lacks. (iteration 4)
- The bots-tui as an O2 counterexample: its `deliver` hits are message passing in `update/reads.rs`, not delivery state. (iteration 4)
- A grep for an O6 refusal step in either run YAML found none, so it is not worth retrying. (iteration 5)
- Refuting R1 through a new screen exit-code guard: `chat.rs:980` is unchanged. (iteration 5)
- Refuting R2 through a drain case in the run YAMLs: the exit step is the only mention of code 1. (iteration 5)
- Treating the `VERB_SPECS` comparator as covering O6: it checks declared flags exist, not that the CLI's forms are reachable. (iteration 5)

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
[All tracked questions are resolved]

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
