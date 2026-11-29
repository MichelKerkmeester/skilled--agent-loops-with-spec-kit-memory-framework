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
- Topic: Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas. First, external event triggers: webhook intake, polling and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window. Second, how an event becomes a queued run. Third, a create-workflow command or an extension of /bots:author, with guided prompts and templates. Fourth, workflow templates and a recipe gallery. Fifth, multi-bot composition that never lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. Sixth, how the system-skilled-bots hub, its modes and the skill advisor should route make-a-workflow requests. Seventh, what /doctor:bots should check for workflows. Read three kinds of source. First, the runtime: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib, the BOT.md template at .skilled/skills/system-skilled-bots/assets/bot-template.txt and the hub registry at .skilled/skills/system-skilled-bots/mode-registry.json. Second, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main. Third, the web for comparable tools: n8n, Zapier, GitHub Actions, Temporal, agent schedulers and the ClickUp webhook docs. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids WF-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.
- Started: 2026-11-29T16:23:22.383Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-fable-1795969355802-xq63ou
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
| 1 | Frontier node F-1-002 (depth 1, scope web search on the ClickUp, GitHub and Linear webhook docs, specs/system-skilled-bots/context/OpenBot-main/docs/routines.md): How do the ClickUp, GitHub and Linear webhook models deliver events, and how do they sign payloads, deduplicate deliveries and bound the replay window, so that a ClickUp task moving to a code review status can start a skilled bots run safely? | event-triggers | 1.00 | 11 | complete |
| 2 | Frontier node F-1-004 (depth 1, scope web search on n8n, Zapier and GitHub Actions templates, .skilled/skills/system-skilled-bots/assets/bot-template.txt): What workflow templates and recipe galleries do n8n, Zapier and GitHub Actions ship, how are they discovered, parameterised and versioned, and what would a skilled bots recipe gallery hold for its first release? | templates-and-gallery | 0.95 | 10 | complete |
| 3 | Frontier node F-1-006 (depth 1, scope web search on Temporal workflows, GitHub Actions job dependencies and agent schedulers, .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts, specs/system-skilled-bots/context/OpenBot-main/docs/how-openbot-works.md): How do Temporal, GitHub Actions and agent schedulers compose several steps or agents into one workflow, and how can skilled bots compose several bots into one loop while the child-write bar stays, so that the user or the runtime sequences the steps and a bot never starts, queues, schedules or answers another bot? | multi-bot-composition | 0.83 | 9 | complete |
| 4 | Verification pass inside frontier node F-1-002: the ClickUp code review case traced from webhook registration and payload filter through the polling leg to a queued run, with the precheck secret and paused-bot claims checked against code | event-triggers | 0.81 | 8 | complete |
| 5 | Second angle on frontier nodes F-1-004 and F-1-006: recipe shapes checked against the definition checker and the hub registry, and how a chain step hands a result to the next step without a bot answering a bot | recipes-and-chains | 0.83 | 9 | complete |

- iterationsCompleted: 5
- keyFindings: 47
- openQuestions: 0
- resolvedQuestions: 3

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 3/3
- [x] How do the ClickUp, GitHub and Linear webhook models deliver events, and how do they sign payloads, deduplicate deliveries and bound the replay window, so that a ClickUp task moving to a code review status can start a skilled bots run safely?
- [x] What workflow templates and recipe galleries do n8n, Zapier and GitHub Actions ship, how are they discovered, parameterised and versioned, and what would a skilled bots recipe gallery hold for its first release?
- [x] How do Temporal, GitHub Actions and agent schedulers compose several steps or agents into one workflow, and how can skilled bots compose several bots into one loop while the child-write bar stays, so that the user or the runtime sequences the steps and a bot never starts, queues, schedules or answers another bot?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ██▇▇▆▆▅▄▃▂▂▂▁▁▁▁▁▁▂▂
- score sparkline: ██▇▇▆▆▅▄▃▂▂▂▁▁▁▁▁▁▂▂
- Last 3 ratios: 0.83 -> 0.81 -> 0.83
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.83
- coverageBySources: {"code":32,"code.claude.com":1,"developer.clickup.com":7,"docs.crewai.com":1,"docs.github.com":9,"docs.n8n.io":2,"docs.temporal.io":3,"docs.zapier.com":1,"help.zapier.com":1,"linear.app":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A poller bot that enqueues the reviewer bot: the child-write bar refuses `enqueue` inside a bot run. (iteration 1)
- A replay window by timestamp as the only replay defence: ClickUp and GitHub put no signed timestamp in the delivery, so only Linear supports it. (iteration 1)
- None promoted. The OpenBot server source for trigger intake (`server/src/responsibilities`) is named by a comment but is not in the checked-in tree, so the signature and dedup code of OpenBot itself could not be read. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22] (iteration 1)
- A hosted recipe library with a search API, as n8n's `N8N_TEMPLATES_HOST`: a file-defined product with six recipes needs a folder listing, not a service. (iteration 2)
- A pinned-reference recipe model (a BOT.md that points at a recipe ref): an unattended run only runs an approved definition hash, so a reference that moves would break approval, and the parser has no include mechanism. (iteration 2)
- None. (iteration 2)
- "Agent schedulers" as a web source: no single product doc was fetched for it this iteration; OpenBot's handoff design in the context tree stood in as the agent-scheduler comparison. (iteration 3)
- A chain file a bot can edit without re-approval: it would let a bot pick its successor. (iteration 3)
- Bot-to-bot messaging with depth caps, as OpenBot's `message_bot`: it is the thing the child-write bar forbids, and OpenBot's own doc names its cost. (iteration 3)
- Chaining through a bot's commit and the post-commit hook: the hook's `enqueue` is refused inside a run. (iteration 3)
- A precheck that calls ClickUp with a vault secret: the precheck environment holds no secret. (iteration 4)
- Source IP allowlisting for ClickUp deliveries: ClickUp has no dedicated webhook address. (iteration 4)
- The zero-code polling recipe as first described in iteration 2. It stays possible only with a token outside the vault or with the query inside the bot's run. (iteration 4)
- Carrying a prior step's full answer in the request prompt: the 32,000 character composed-prompt cap and the secret scan make a reference the safe hand-off. (iteration 5)
- Checking recipes with `/doctor:bots` as it is: it scans only the repository's `bots/` folder. (iteration 5)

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
