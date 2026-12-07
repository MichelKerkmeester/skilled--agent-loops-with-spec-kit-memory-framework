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
- Started: 2026-11-30T05:42:18.172Z
- Status: COMPLETE
- Iteration: 3 of 3
- Session ID: fanout-devin-1796017295392-2kfdg6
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
| 1 | Frontier node F-1-002 (depth 1, scope specs/system-skilled-bots/context/openhuman-main, specs/system-skilled-bots/context/openhuman-full): What memory do openhuman-main and openhuman-full keep, including memory v2, embeddings and the vendored tinymemory, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy? | memory-architecture | 1.00 | 13 | complete |
| 2 | Frontier node F-1-004 (depth 1, scope specs/system-skilled-bots/context/rakazo-main, specs/system-skilled-bots/context/buzz-main): What memory do rakazo-main and buzz-main keep, including bot memory notes and persona memory entries, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy? | memory-architecture | 1.00 | 15 | complete |
| 3 | Frontier node F-1-006 (depth 1, scope specs/system-skilled-bots/context/OpenMausBot-main, specs/system-skilled-bots/context/tinychannels-main): What memory do OpenMausBot-main and tinychannels-main keep, including team memory, the memory doc and soul changes, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, and if tinychannels-main keeps no memory what shows that? | memory-architecture | 1.00 | 15 | complete |

- iterationsCompleted: 3
- keyFindings: 43
- openQuestions: 0
- resolvedQuestions: 3

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 3/3
- [x] What memory do openhuman-main and openhuman-full keep, including memory v2, embeddings and the vendored tinymemory, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?
- [x] What memory do rakazo-main and buzz-main keep, including bot memory notes and persona memory entries, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?
- [x] What memory do OpenMausBot-main and tinychannels-main keep, including team memory, the memory doc and soul changes, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, and if tinychannels-main keeps no memory what shows that?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- score sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- Last 3 ratios: 1.00 -> 1.00 -> 1.00
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 1.00
- coverageBySources: {"other":27}
- WARNING event: novelty_signal_inert metric=newInfoRatio run=3 window=3 sparkline=▄▄▄ — newInfoRatio held flat at 1 across 3 iterations — the novelty signal is uninformative, so convergence and "not exhausted" claims derived from it are untrustworthy.
- Advisory event: trend_flatline metric=score run=3 window=3 sparkline=▄▄▄

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Nothing in this iteration was eliminated outright; openhuman's engine choice (hosted TinyHumans vs a CortexDB key) is a deployment fact rather than a memory-design choice, so it is recorded as context, not as a direction. (iteration 1)
- Reading `openhuman-main/vendor/tinymemory` for the engine contract: the mount is empty. The contract was read from `openhuman-full/vendor/tinymemory` instead, which is exactly the pairing the topic names. (iteration 1)
- Treating openhuman's turn logging as a "memory write the agent makes": the hook logs both sides of every turn automatically, so the writer is the host on the user's behalf, not the model. (iteration 1)
- Reading buzz's persona packs as its memory: `PERSONA_PACK_SPEC.md` contains no memory contract; buzz's memory is the NIP-AE engram, and the persona pack only names the agent's identity. (iteration 2)
- Searching buzz for a memory crate or a memory docs page: there is none; the engram primitives in `buzz-core` plus the `buzz mem` CLI and the `buzz-acp` injection are the whole memory surface. (iteration 2)
- Treating rakazo's provider list as one design: the five providers differ on forget-by-id, shared banks, and whether summaries stay in Rakazo, so they are recorded as options rather than as one recall model. (iteration 2)
- Reading tinychannels as a memory implementation because it carries `MemoryActivity` and `clear_memory`: both are host-side memory signals crossing the channel boundary, and the crate declares no memory store. (iteration 3)
- Searching OpenMausBot for a per-conversation memory store: conversation notes are files under `memory/threads/` with a deliberately narrow lifecycle (no index, no journal, no archive, no upkeep), so they are a bounded variant of the same file store rather than a separate design. (iteration 3)
- Treating OpenMausBot's `SOUL.md` as memory: the docs keep it as standing instructions with its own 24,000-byte cap and its own change report. (iteration 3)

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
