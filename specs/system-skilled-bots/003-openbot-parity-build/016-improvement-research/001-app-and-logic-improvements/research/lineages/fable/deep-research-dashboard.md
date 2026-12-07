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
- Started: 2026-11-29T16:23:19.998Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-fable-1795969351716-hwidy5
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
| 1 | Frontier node F-1-001 (depth 1, scope .skilled/crates/bots-tui, web search on comparable terminal UI tools): How do comparable terminal UI tools and agent consoles (lazygit, k9s, gitui, btop, Textual and Ratatui apps, agent TUIs) handle navigation, discoverability, live status and inline approval, and which of those patterns would most improve the bots-tui terminal screen after the parity build? | terminal-screen | 0.93 | 7 | complete |
| 2 | Frontier node F-1-003 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib/routine.ts, .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts, specs/system-skilled-bots/context/OpenBot-main/docs/routines.md, web search on agent schedulers): How do OpenBot routines and comparable agent schedulers and job runners handle schedule authoring, run history, retries, pause and resume and missed-run catch-up, and what routine logic improvements does skilled bots still lack? | routines | 0.75 | 8 | complete |
| 3 | Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts, .skilled/skills/system-skilled-bots/runtime/lib/channel.ts, .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts, .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts, .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts, web search on chat bot frameworks): How do OpenBot conversations and comparable chat bot frameworks for Slack, Telegram and WhatsApp handle threading, delivery receipts, rate limits, linking and offline replies, and which conversation and messaging channel improvements matter most for skilled bots? | channels | 0.78 | 9 | complete |
| 4 | Deepening the answered frontier share (F-1-001 terminal screen, F-1-003 routines, F-1-005 conversations and channels) with the third source: the deferred 015 review advisories and the 013 verdict rows that touch the bots-tui crate, the routine modules and the channel modules. | recorded-friction | 0.55 | 9 | complete |
| 5 | Settling the open inferences inside the answered frontier share (F-1-003 failure notification path, F-1-005 WhatsApp send wiring and listener downtime) with narrow source reads, then ranking every opportunity from iterations 1 to 4 by value against cost. | inference-closure | 0.60 | 5 | complete |

- iterationsCompleted: 5
- keyFindings: 38
- openQuestions: 0
- resolvedQuestions: 3

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 3/3
- [x] How do comparable terminal UI tools and agent consoles (lazygit, k9s, gitui, btop, Textual and Ratatui apps, agent TUIs) handle navigation, discoverability, live status and inline approval, and which of those patterns would most improve the bots-tui terminal screen after the parity build?
- [x] How do OpenBot routines and comparable agent schedulers and job runners handle schedule authoring, run history, retries, pause and resume and missed-run catch-up, and what routine logic improvements does skilled bots still lack?
- [x] How do OpenBot conversations and comparable chat bot frameworks for Slack, Telegram and WhatsApp handle threading, delivery receipts, rate limits, linking and offline replies, and which conversation and messaging channel improvements matter most for skilled bots?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▇▇▆▅▅▅▅▅▅▅▄▃▂▁▁▁▂▂▂
- score sparkline: █▇▇▆▅▅▅▅▅▅▅▄▃▂▁▁▁▂▂▂
- Last 3 ratios: 0.78 -> 0.55 -> 0.60
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.60
- coverageBySources: {"code":48,"core.telegram.org":1,"developers.openai.com":1,"developers.secure.facebook.com":1,"docs.bird.com":1,"docs.slack.dev":3,"docs.temporal.io":2,"k9scli.io":1,"kiwix.lema.org":1,"kubernetes.io":1,"manpages.debian.org":1,"other":35,"sources.debian.org":1,"textual.textualize.io":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A separate graphical or desktop surface for discoverability: outside the frozen decisions, not considered. (iteration 1)
- Mouse support as a discoverability answer: none of the compared tools lean on it for their core flows, and the crate turns on no mouse mode in `terminal.rs`; not pursued. (iteration 1)
- The Codex approval-prompt option list ("don't ask again") could not be confirmed from a primary page in one search; the claim was narrowed to "approval is a policy" which the official page supports. (iteration 1)
- A retry policy for routine runs: OpenBot rejects it by design and the drain already re-tries transient causes. (iteration 2)
- Automatic backfill of missed slots: contradicts both products' stated rule. (iteration 2)
- Bot-authored routines (`create_routine` from chat) and goals with event subscriptions: a bot would schedule or wake work, which the charter forbids. (iteration 2)
- systemd `list-timers` column semantics could not be confirmed from a primary page in one search; the comparison was made with Temporal and Kubernetes instead. (iteration 2)
- The 20-enabled cap: left out by a recorded 002 decision. (iteration 2)
- File and image sending as a near-term gap: no friction evidence in the 013 run or the 015 review. (iteration 3)
- Group-chat approvals and bots posting to shared channels: refused by design (M16) and outside the charter where another bot would be the reader. (iteration 3)
- OpenBot's `docs/` hold no channel threading or acknowledgement rule to compare with; its chat surface is its own web app, so the platform docs were the comparison source. (iteration 3)
- The Telegram half of one combined web search returned nothing; Telegram claims in this iteration rest on the product source only. (iteration 3)
- Re-ranking advisories outside this lineage's share (CLI, approvals logic, memory, skills). (iteration 4)
- The fix ledger carries no finding text, only the file and class; titles had to be read from the registry JSON. (iteration 4)
- The Rust style advisories F125 to F136 as improvement opportunities: they change no operator outcome. (iteration 4)
- "Failures are silent until fatigue" as stated in iteration 2: replaced by finding 1. (iteration 5)
- A new store for listener health: the lease file already exists. (iteration 5)
- None this iteration. (iteration 5)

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
- Frontier size: 3 nodes (0 open, 0 active, 3 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 0
- Budget depth1: 3 of 2.5 iterations spent
- Budget depth2: 0 of 1.75 iterations spent
- Budget depth3: 0 of 2.5 iterations spent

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
