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
- Topic: Research how the bots-ui terminal app (the bots-tui crate that the bots ui verb opens) should look and behave, and rank the changes, in two parts. Part one: the Orca app (stablyai/orca, MIT), both the desktop app and the mobile app, whose source is at specs/system-skilled-bots/context/orca-main (read-only, pinned at commit 5c723d9c7a6fa450a5903b1e208f5f2cf89199fe). The operator wants the terminal app to look more like Orca. Describe from the source what makes Orca look and feel the way it does: the colour tokens for dark and light, type, spacing, density, borders, radii, the sidebar and worktree list, tabs and panes, status dots and badges, agent state display, empty states, command palette, notifications and unread marks, dialogs and approvals, chat and tool-call rendering, and on mobile the list, session, reply and approval screens and how they work in a narrow space. Read docs/STYLEGUIDE.md, docs/styleguide, docs/reference/plugin-theme-tokens.md, the renderer styles under src/renderer and mobile/src/theme first. Then say how each trait translates to a character grid drawn by ratatui, which do not translate, and what stays readable with no colour. Part two: find further UI and UX improvements from other terminal apps, preferring OpenBot-style ones, meaning terminal apps that run, watch, answer or chat with agents or bots. Study the context repos under specs/system-skilled-bots/context (OpenBot-main above all, then OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main) for any terminal interface, chat surface or approval surface, then terminal apps online, such as coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look. Name each by source and licence and say what it does better than ours. Our side: start from what is built today, not from what was planned. Read the crate at .skilled/crates/bots-tui (src/view, src/theme.rs, src/state.rs, src/keys.rs, tests, design and README.md), the before screenshots index at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md, the current redesign at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md with design/mockups/frames.md and the VR rows in its spec.md, and the sibling children 001 to 007 of 020-terminal-ux-build. The earlier survey at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md already ranks the TX rows: build on it, cite a TX id when a finding repeats it and do not list that row again. Operator complaints that the result must answer: layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing. On a large terminal with little data the current redesign leaves most of the screen empty, so look hard for what good apps put there. Hard limits for every recommendation: no new dependency in Cargo.toml, no key change outside the approved key map of 020.001 (a needed key change is named as one for that child), NO_COLOR and --ascii and TERM=dumb stay readable, widths 24, 100 and 140 and the 24x8 floor still draw, contrast at least 3 to 1 on dark and light for any coloured word, no Orca name, logo, artwork or wording is copied, code or text lifted from an MIT or Apache-2.0 source is named with its path, and the desktop app, the research skip list of 002 and a browser computer per bot stay out of scope. No recommendation may let a bot start, queue, schedule or answer another bot. The research is read only: write only in your lineage folder, use no sub-agents and no other CLI. In research.md give a section Orca Look with one table whose header row is exactly | Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |. Give a section Terminal App Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence |, one row per app studied. In Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |, with ids OX-01 upward in rank order of value to the operator against effort, Area one of layout, header, footer, colour, interaction, content, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Orca desktop, Orca mobile, the context repo or the online app and a full stop, then holds Ours: and Target: in that order. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Redesign: followed by the VR id it changes or new and a full stop, then Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, then Files: and the files the change touches, then its first acceptance check. End research.md with a section Orca Direction that sketches, in plain text frames of 100 columns, the Activity, Inbox and Chat screens in the proposed look, then a section Top 12 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 12, each naming one OX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |.
- Started: 2026-12-02T15:25:23.000Z
- Status: COMPLETE
- Iteration: 8 of 10
- Session ID: fanout-opus-1796225077167-4ecsfd
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: converged

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Frontier node F-1-004 (depth 1, scope online terminal apps: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, dashboard terminal apps): Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence? | - | 0.85 | 13 | complete |
| 2 | Frontier node F-1-004 (depth 1, scope online terminal apps: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, dashboard terminal apps): Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence? | - | 0.70 | 12 | complete |
| 3 | Frontier node F-2-005 (depth 2, scope online terminal apps: dashboards, mail and chat clients): What do terminal dashboards and inboxes put in the space below a short list, such as summary strips, upcoming timers, recent history and a preview of the selected item, and at which heights and widths do they drop it? | - | 0.55 | 11 | complete |
| 4 | Frontier node F-2-006 (depth 2, scope specs/system-skilled-bots/context/orca-main): Which Orca desktop and mobile traits from source, tokens, row anatomy, agent states, attention order, composer and approval cards, survive translation to a character grid beside these terminal apps? | - | 0.70 | 13 | complete |
| 5 | Frontier node F-2-007 (depth 2, scope specs/system-skilled-bots/context): Which chat, approval and tool-call surfaces in OpenBot and the other context repos beat the terminal apps for answering an agent? | - | 0.50 | 9 | complete |
| 6 | Frontier node F-2-008 (depth 2, scope .skilled/crates/bots-tui): Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with? | - | 0.55 | 15 | complete |
| 7 | Frontier node F-2-008 (depth 2, scope .skilled/crates/bots-tui): Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with? | - | 0.40 | 11 | complete |
| 8 | [All tracked questions are resolved] | - | 0.30 | 5 | complete |

- iterationsCompleted: 8
- keyFindings: 89
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence?
- [x] What do terminal dashboards and inboxes put in the space below a short list, such as summary strips, upcoming timers, recent history and a preview of the selected item, and at which heights and widths do they drop it?
- [x] Which Orca desktop and mobile traits from source, tokens, row anatomy, agent states, attention order, composer and approval cards, survive translation to a character grid beside these terminal apps?
- [x] Which chat, approval and tool-call surfaces in OpenBot and the other context repos beat the terminal apps for answering an agent?
- [x] Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▇▇▆▅▄▅▅▆▅▄▄▄▄▄▃▂▂▁▁
- score sparkline: █▇▇▆▅▄▅▅▆▅▄▄▄▄▄▃▂▂▁▁
- Last 3 ratios: 0.55 -> 0.40 -> 0.30
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.30
- coverageBySources: {"code":135,"git.sr.ht":3,"github.com":43,"other":55}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A per-project theme file loader as in agent-of-empires: no requirement, and 005 owns themes (iteration 1)
- crush is FSL-1.1-MIT, not MIT, so its text and code are not liftable (iteration 1)
- Live pane capture as the preview source: bots-ui reads JSON verbs only and captures no terminal (iteration 1)
- toad is AGPL-3.0, pattern only (iteration 1)
- A logo block in the header: k9s and opencode use one, but it costs five rows and the packet forbids Orca artwork and Anthropic branding (iteration 2)
- Charts in the k9s pulse view: our reads carry no time series to chart (iteration 2)
- gemini-cli component names were listed but its text was not read, so no claim rests on it (iteration 2)
- A new poll to fill the space: every filler named here uses an already-held read, so a second read adds load for no requirement (iteration 3)
- A random tip line: content unrelated to state, and the approved footer already names ? help (iteration 3)
- None. (iteration 3)
- Orca's raised surface fills: a terminal has no reliable lightness step on an unknown palette, so a border or a blank row replaces them (iteration 4)
- src/shared is not in the pinned copy, so the row-order logic behind Needs you was read only from its renderer comments (iteration 4)
- Swipe row actions, haptics and floating create buttons: no terminal equivalent and the create path is a command in our app (iteration 5)
- Copying OpenBot's choice descriptions: MIT text may be lifted, but the choices differ from our grant model, so the pattern is taken and the words stay ours (iteration 6)
- OpenBot-main's terminal code is one readline setup script, so its app screens are the source (iteration 6)
- rakazo, OpenGhost, hermes-muse and tinychannels hold no terminal UI (iteration 6)
- A 256 colour selection fill: the default palette cannot name a lightness step that holds on both backgrounds (iteration 7)
- A per-bot run state off the Activity tab without a model field (iteration 7)
- A tab count on Routines or Chat: neither is polled off its tab (iteration 7)
- Recording the earlier findings again as new FINDING rows: the CITES links attach to the existing ids instead (iteration 8)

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
- Revisits: 2
- Budget depth1: 2 of 5 iterations spent
- Budget depth2: 5 of 6.5 iterations spent
- Budget depth3: 0 of 3 iterations spent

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
### Iteration 8 — blocked by [sourceDiversity]
- Recovery: Clear the failed quality guards before stopping: sourceDiversity (frontier-F-1-004; frontier-F-2-005; frontier-F-2-006; frontier-F-2-007; frontier-F-2-008).
- Gate results: none recorded
- Timestamp: 2026-12-02T15:37:15.404Z

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
