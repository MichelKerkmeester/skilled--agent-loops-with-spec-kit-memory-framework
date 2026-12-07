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
- Started: 2026-12-02T15:27:15.000Z
- Status: INITIALIZED
- Iteration: 6 of 10
- Session ID: fanout-swe-1796225077167-4ecsfd
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main, tinychannels-main): Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui? | context-repo-survey | 0.94 | 8 | complete |
| 2 | Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main, tinychannels-main): Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui? | context-repo-survey | 0.81 | 8 | complete |
| 3 | Frontier node F-2-004 (depth 2, scope specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar, needs-you, notifications): How do OpenBot's sidebar bots-panel, section-strip and needs-you rows compose per-bot status (orb, name, waiting dot, unread semibold) and which rows map to the bots-ui Inbox and Activity tabs? | openbot-sidebar-detail | 0.85 | 7 | complete |
| 4 | Frontier node F-2-005 (depth 2, scope specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs viewport.rs actions.rs cockpit): What do openhuman-tui's state, viewport, actions and cockpit modules add beyond render.rs (entry expansion, hit-test routing, overlays, command palette) that bots-tui's state.rs and overlay.rs lack? | openhuman-tui-detail | 0.83 | 6 | complete |
| 5 | Frontier node F-2-006 (depth 2, scope specs/system-skilled-bots/context/OpenGhost-main stream-view.js split-view.js side-panels.js settings-composer.js thread-window.js): How do OpenGhost's stream-view, split-view, side-panels and composer render chat, tool calls and approvals, and which patterns survive a character grid? | openghost-detail | 0.86 | 6 | complete |
| 6 | Frontier node F-2-007 (depth 2, scope specs/system-skilled-bots/context/rakazo-main buzz-main hermes-muse-main tinychannels-main turnstone-main/turnstone/console/static): What inbox, notification and routine surfaces do rakazo, buzz, hermes-muse, tinychannels and turnstone's console expose, and what do they place in wide empty layouts? | tail-repos-detail | 0.84 | 6 | complete |

- iterationsCompleted: 6
- keyFindings: 41
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui?
- [x] How do OpenBot's sidebar bots-panel, section-strip and needs-you rows compose per-bot status (orb, name, waiting dot, unread semibold) and which rows map to the bots-ui Inbox and Activity tabs?
- [x] What do openhuman-tui's state, viewport, actions and cockpit modules add beyond render.rs (entry expansion, hit-test routing, overlays, command palette) that bots-tui's state.rs and overlay.rs lack?
- [x] How do OpenGhost's stream-view, split-view, side-panels and composer render chat, tool calls and approvals, and which patterns survive a character grid?
- [x] What inbox, notification and routine surfaces do rakazo, buzz, hermes-muse, tinychannels and turnstone's console expose, and what do they place in wide empty layouts?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▆▄▂▁▂▂▃▃▃▂▂▂▃▃▄▃▃▃▃
- score sparkline: █▆▄▂▁▂▂▃▃▃▂▂▂▃▃▄▃▃▃▃
- Last 3 ratios: 0.83 -> 0.86 -> 0.84
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.84
- coverageBySources: {"code":29,"other":55}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- None yet; every repo checked exists on disk and carries at least one relevant surface. (iteration 1)
- Reading every context repo end-to-end this pass: nine repos × thousands of files cannot fit one 24-call iteration; the inventory pass chose the two densest surfaces (OpenBot needs-you/approvals, openhuman-tui render) for depth and deferred the rest to child nodes. (iteration 1)
- Reading hermes-muse's desktop folder: the dashboard dist + plugin API already show the whole surface; desktop is a separate shell, not a chat/inbox surface. (iteration 2)
- tinychannels-main has no UI at all — it is a typed client library; its only surface contribution is the in-chat approval pattern named in its README. (iteration 2)
- Treating turnstone's console as a terminal UI: it is a browser dashboard; only its snapshot/delta aggregation pattern transfers. (iteration 2)
- A vertical icon rail: the terminal already has a horizontal tab strip; a rail would burn a column for no gain at 80-100 chars. (iteration 3)
- Inline action buttons on terminal inbox rows: TUI rows are key-driven; the mapping keeps actions in the overlay, preserving BoardRow's "primary actions visible" intent through the footer key hints. (iteration 3)
- Adopting openhuman's 22-kind overlay catalog wholesale: bots-ui's surface set is smaller (answer overlay, palette, help, settings); the lesson is one shell, not the kind list. (iteration 4)
- Full mouse support as a redesign requirement: hit-testing is valuable (Entry/OverlayRow/Composer targets) but optional; record as stretch, not core — the terminal must stay keyboard-first per the approved key map. (iteration 4)
- Drag-resizable side panels: character grids snap to integer columns; the transferable part is the priority-collapse ORDER, not the drag. (iteration 5)
- Typewriter pacing (PACE/WAVE) as a feature: a terminal stream should lay text as it arrives; only the grapheme-safety and show-whole-when-unwatched rules transfer. (iteration 5)
- A standalone Notifications screen: no repo in scope has one; notifications are rows in inbox/feed surfaces (buzz feed, OpenBot board, rakazo inbox copies) or OS-level (OpenBot's BotsNavBadge-owned browser pings). (iteration 6)
- hermes-muse as a UI donor: one bundled status page; its contribution is the pattern "no inbox — follow-ups arrive in chat". (iteration 6)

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
- Revisits: 1
- Budget depth1: 2 of 5 iterations spent
- Budget depth2: 4 of 6.5 iterations spent
- Budget depth3: 0 of 4 iterations spent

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
