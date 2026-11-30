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
- Topic: Research how skilled bots could gain living memory, and compare every repo in specs/system-skilled-bots/context with what the memory phase built. The repos are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main read together with openhuman-full, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. For each repo find what memory it keeps, who writes it (the agent itself, the operator, or both with a confirmation step), how it is bounded and tidied (consolidation, summarising, forgetting), how it is recalled (whole-file injection, search over past sessions or runs, ranked recall or embeddings), what user modelling it does, and how it guards secrets and privacy. A repo that keeps no memory says so with the evidence that shows it. Our side is the memory phase at specs/system-skilled-bots/003-openbot-parity-build/005-memory and its design folder, and the product code it built: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts, buildBotPrompt and the REMEMBER marker parse in .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts, the proposal write in .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, the confirm and reject settle in .skilled/skills/system-skilled-bots/runtime/lib/answer.ts and .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts, and the remember verb in .skilled/bin/bots.cjs. Today a bot reads two bounded files, the shared file and its own, each at most 60 entries and 3,600 bytes, injected whole into its prompt inside a labelled untrusted block. The operator adds and forgets facts with bots remember, and a bot proposes at most one fact per clean run with a [REMEMBER] line that becomes a memory-proposal item the operator confirms or rejects with bots answer. The remember write forms are refused inside a bot child run, so a bot never writes its own memory unconfirmed. The memory phase left out three things on purpose, and its spec.md lines 100, 101 and 103 give the reasons: the tidy rewrite, because it needs a model call inside a verb; a memory service, embeddings or ranked recall, because a small team reads two files; and a per-person file, because the state root is already per OS user. Any row that brings one of these back must answer that reason. The planned build children are under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build, so name the one a row extends or say it needs a new child. Then recommend what living memory should mean for skilled bots. Cite every repo claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and every product claim as [SOURCE: path:line] with a path under .skilled. Change no product file. Do not reopen the frozen decisions D1 to D6: D4 keeps the state root owner-only and D6 keeps out the desktop app, the research skip list and a browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. A bot's own memory write must never become a way around operator confirmation unless the row names an explicit new decision row for it. In research.md give a section Repo Comparison with one table whose header row is exactly | Repo | Memory kept | Writer | Bounding and tidying | Recall | User modelling | Secrets and privacy | and one row per repo named above, openhuman-main and openhuman-full sharing one row. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids LM-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Repo: then the source repo and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under specs/system-skilled-bots/context for the repo pattern and at least one SOURCE citation of a file and line under .skilled for our current behaviour. Every Plan seed cell starts with 018: followed by exactly new child or extends and a three-digit 018 child number, and a full stop, then Frozen: followed by none or the D number it touches and a full stop, then Confirmation: followed by kept or needs decision row and a full stop, then the phase scope, the files it touches and its first acceptance check.
- Started: 2026-11-30T05:42:19.062Z
- Status: COMPLETE
- Iteration: 3 of 3
- Session ID: fanout-fable-1796017295392-2kfdg6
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
| 1 | Frontier node F-1-001 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, specs/system-skilled-bots/context/OpenGhost-main): What memory do OpenBot-main and OpenGhost-main keep, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, measured against the two bounded files the memory phase built from them? | repo-comparison | 1.00 | 15 | complete |
| 2 | Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/turnstone-main, specs/system-skilled-bots/context/hermes-muse-main): What memory do turnstone-main and hermes-muse-main keep, including structured memory, the recall tool and relevance ranking, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets? | repo-comparison | 0.95 | 20 | complete |
| 3 | Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib, .skilled/bin/bots.cjs, specs/system-skilled-bots/003-openbot-parity-build/005-memory, specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build): What should living memory mean for skilled bots within the frozen decisions D1 to D6 and the child-write bar: what do the memory phase and its product code do today, which of its three deliberate exclusions could come back and on what answer to its stated reason, and which 018 build child would each change extend? | recommendation | 0.79 | 14 | complete |

- iterationsCompleted: 3
- keyFindings: 49
- openQuestions: 0
- resolvedQuestions: 3

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 3/3
- [x] What memory do OpenBot-main and OpenGhost-main keep, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, measured against the two bounded files the memory phase built from them?
- [x] What memory do turnstone-main and hermes-muse-main keep, including structured memory, the recall tool and relevance ranking, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets?
- [x] What should living memory mean for skilled bots within the frozen decisions D1 to D6 and the child-write bar: what do the memory phase and its product code do today, which of its three deliberate exclusions could come back and on what answer to its stated reason, and which 018 build child would each change extend?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ███▇▇▇▇▇▇▆▆▅▅▄▄▃▃▂▂▁
- score sparkline: ███▇▇▇▇▇▇▆▆▅▅▄▄▃▃▂▂▁
- Last 3 ratios: 1.00 -> 0.95 -> 0.79
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.79
- coverageBySources: {"code":71,"other":62}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Looking for embeddings in OpenGhost: the memory module is a 60-record list with whole injection and holds none. (iteration 1)
- OpenBot server-side memory code in this snapshot (not present). (iteration 1)
- Reading OpenBot's server memory implementation: the snapshot holds the API contract, the web and mobile clients and the docs, and no server source for memory, so recall ranking and any server-side consolidation can be cited only from the docs. (iteration 1)
- A hermes-muse memory store of its own: the design puts long-term memory out of scope and delegates to the host's native memory. (iteration 2)
- A tinychannels memory implementation: only an optional host hook exists. (iteration 2)
- A turnstone embedding or vector recall path for memory: the relevance module is BM25 over metadata only. (iteration 2)
- Looking for a secret scan on turnstone memory bodies in its memory doc (none described). (iteration 2)
- A memory pane in the terminal screen as a living-memory row: it is display of what `--list` prints, and no repo pattern beyond a settings page supports ranking it here. (iteration 3)
- Looking for an existing 018 child that owns memory behaviour beyond provenance (none exists). (iteration 3)
- Recommending a per-person file: D4 and the phase's reason both hold. (iteration 3)
- Recommending an unconfirmed bot write of any kind: no finding supports it and the topic bars it without a new decision row. (iteration 3)
- Recommending embeddings or a memory service over the two files: the phase's reason still holds. (iteration 3)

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
- Budget depth1: 3 of 1.5 iterations spent
- Budget depth2: 0 of 1.05 iterations spent
- Budget depth3: 0 of 1.5 iterations spent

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
