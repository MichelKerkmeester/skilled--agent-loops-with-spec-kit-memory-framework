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
- Topic: Find further app UI, UX and general skilled-bots logic improvement opportunities after the OpenBot parity build, covering the bots-tui terminal screen, the bots CLI surface, the runtime's bot logic, routines, approvals, memory, skills, conversations and messaging channels. Read three sources. First, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main, for gaps still open after the build. Second, web search on comparable bot, agent-scheduler and terminal UI tools. Third, the run results in specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch and the review findings in specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review, for friction the operator met. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids IO-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.
- Started: 2026-11-29T16:23:21.568Z
- Status: COMPLETE
- Iteration: 10 of 10
- Session ID: fanout-vibe-1795969351716-hwidy5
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
| 1 | Frontier node F-1-002 (depth 1, scope .skilled/bin/bots.cjs, specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch, specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review): Which bots CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what is the smallest change that removes each friction point? | cli-surface | 0.93 | 7 | complete |
| 2 | Frontier node F-1-004 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib/approval.ts, .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts, .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts, .skilled/skills/system-skilled-bots/runtime/lib/activity.ts, specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md): Where do the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer? | approvals | 0.94 | 8 | complete |
| 3 | Frontier node F-1-006 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib/memory.ts, .skilled/skills/system-skilled-bots/runtime/lib/skills.ts, .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts, specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md): Which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first? | memory-and-skills | 0.94 | 8 | complete |
| 4 | Frontier node F-2-007 (depth 2, scope .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib/runner.ts): What single machine-readable error envelope should every bots verb emit under --json, and which exit code should each refusal reason map to so a script can branch without parsing prose? | cli-surface | 0.88 | 8 | complete |
| 5 | Frontier node F-2-008 (depth 2, scope .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib/installer.ts): How should the CLI persist --skilled-tree and --repo defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom? | cli-surface | 0.94 | 8 | complete |
| 6 | Broadened angle: the bots ui verb and the terminal screen data contract, covering what the TUI reads from the CLI, how the binary is discovered and built, and where the contract between the two is thin. | terminal-screen | 0.95 | 10 | complete |
| 7 | Broadened angle: the routine surface as the operator sees it through bots routines and bots activity, covering missed-run catch-up, fatigue visibility and what the routine state file records. | routines | 0.95 | 10 | complete |
| 8 | Broadened angle: answering an approval from a chat, covering the channel-approval path, the roster check and what an answer from a chat records compared with an answer from the terminal. | channels | 0.95 | 13 | complete |
| 9 | Broadened angle: the run record as the operator audit surface, covering what a run record carries, what it omits, and whether the operator can reconstruct a day of work from the records alone. | records | 0.92 | 13 | complete |
| 10 | Broadened angle: the operator day-one journey across the CLI, the terminal screen and the approvals surface, with a web search on agent-console onboarding, to feed the ranked opportunity table. | onboarding | 0.95 | 13 | complete |

- iterationsCompleted: 10
- keyFindings: 98
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] Which bots CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what is the smallest change that removes each friction point?
- [x] Where do the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer?
- [x] Which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first?
- [x] What single machine-readable error envelope should every bots verb emit under --json, and which exit code should each refusal reason map to so a script can branch without parsing prose?
- [x] How should the CLI persist --skilled-tree and --repo defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▆▆▇▇▇▅▂▃▆▇██████▆▅▇█
- score sparkline: ▆▆▇▇▇▅▂▃▆▇██████▆▅▇█
- Last 3 ratios: 0.95 -> 0.92 -> 0.95
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.95
- coverageBySources: {"cli.github.com":2,"code":215,"deepwiki.com":1,"github.com":7,"hivebook.wiki":1,"oclif.io":1,"pushary.com":1,"raw.githubusercontent.com":1,"www.72technologies.com":1,"www.carbondesignsystem.com":1,"www.nngroup.com":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Reading the 015 review report for CLI friction as a primary source: the report's CLI mentions are P2 notes on already-fixed rows, so the fix ledger and the 013 transcripts carried the evidence instead. (iteration 1)
- Searching the 015 registry for a CLI-specific finding class: the registry stores `file` and `severity` but no claim text for the P2 rows, so it cannot be used to rank CLI friction on its own. (iteration 1)
- Treating the `checker-failed` naming mismatch as an open opportunity: the fix ledger shows it landed, so it was demoted to a confirmation finding. (iteration 1)
- Reading the activity feed as a triage surface: it groups by state only, so it cannot rank by staleness without a new field. (iteration 2)
- Searching `needs-you.ts` for an expiry notification path: none exists, so the silent-expiry finding stands on the absence of a writer rather than on a specific line. (iteration 2)
- Treating the missing rungs 2 to 4 as a defect: the module's own header states they are unimplemented because no store supplies them, so the opportunity is to add the store, not to fix a bug. (iteration 2)
- Looking for a cross-run analysis entry point in `skill-proposal.ts`: every exported function takes one `runId`, so no cross-run path exists to extend. (iteration 3)
- Reading the memory block label as a gap: the block is explicitly labelled untrusted data that cannot change a run's posture, which is stronger than OpenBot's equivalent and is a strength to keep. (iteration 3)
- Treating the memory cap as a defect: the module states the refusal is deliberate, so the opportunity is an eviction or promotion policy, not a larger cap. (iteration 3)
- Emitting the envelope on stdout for failures: the comparable contract keeps results on stdout and errors on stderr, which preserves the current read-path contract. (iteration 4)
- Inventing a new exit-code vocabulary: the runtime's existing `class` field already separates author, operator and environment faults, so the smallest change is to map the existing classes onto the existing codes rather than to add codes. (iteration 4)
- Looking for an existing error-envelope helper in the CLI: no shared constructor exists, so the 67 sites would each have to move to one. (iteration 4)
- Adding a new top-level config file for the CLI: `bots/config.json` already holds every other default, so a second file would split the precedence order. (iteration 5)
- Looking for an existing `bots config` verb: the verb table has nineteen verbs and none of them writes configuration. (iteration 5)
- Making the flag optional by guessing the tree from the working directory: `detectSkilledTree` already refuses a linked worktree deliberately, so a guess would defeat that guard. (iteration 5)
- Looking for a cache or debounce in `data.rs`: the worker runs one job per read with no coalescing, so the refresh cost is unbounded by design. (iteration 6)
- Replacing the shell-out with a direct library call: the crate is Rust and the runtime is TypeScript, so the child-process boundary is the only shared surface without a new binding. (iteration 6)
- Treating the missing binary as a packaging defect: the verb's own message says the screen ships only in a source checkout, so the opportunity is a distribution decision, not a bug fix. (iteration 6)
- Adding a missed-run catch-up that fires the skipped runs: that would let a bot start work on its own schedule, which the parent goal's frozen decision forbids, so the opportunity is to report the miss rather than to replay it. (iteration 7)
- Looking for a last-run field in the routine state: the state file has no time field other than the three event stamps, so the last-run time has to come from the run records. (iteration 7)
- Reading the fatigue threshold as a defect: the 013 run confirms it fires as designed, so the opportunity is configurability and a better question, not a fix. (iteration 7)
- Looking for a verb that lists held prompts: the `channel` group has link, unlink, roster, list, send, drain and listen, and none of them reads the approvals index. (iteration 8)
- Reading the group-chat refusal as a defect: refusing an approval in a group is the right call, so the opportunity is to warn at link time rather than to allow it. (iteration 8)
- Reading the hardcoded terminal surface as a security hole: the roster check still runs on both surfaces and a channel answer without a roster is refused, so the gap is auditability, not authorisation. (iteration 8)
- Looking for a verb that lists run records: the USAGE block has no such verb, and `status` and `activity` both read the derived index rather than the records folder. (iteration 9)
- Reading `--unregister` as a delete: the printed line is explicit that nothing was deleted, so the opportunity is a count of hidden rows, not a change to the verb. (iteration 9)
- Reading the absent `endedAt` as a data-loss bug: `dispatchedAt` plus `elapsedMinutes` reconstructs the end well enough for a single run, so the opportunity is a printed duration rather than a new stored field. (iteration 9)
- Looking for a CLI equivalent of the screen's empty-state teaching: no verb prints a second explanatory line, so the gap is uniform across the CLI rather than local to one verb. (iteration 10)
- Reading the `ui-not-built` refusal as a defect: shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command and a fallback, not a bundled binary. (iteration 10)
- Reading the banner's hand-rolled pluralisation as a bug: two cases plus an early return is correct for a count that is never negative, so it is recorded as a shape note rather than an opportunity. (iteration 10)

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
<!-- ANCHOR:frontier -->
## 6B. FRONTIER
- Frontier size: 5 nodes (0 open, 0 active, 5 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 0
- Budget depth1: 3 of 5 iterations spent
- Budget depth2: 2 of 5.5 iterations spent
- Budget depth3: 0 of 5 iterations spent

<!-- /ANCHOR:frontier -->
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
