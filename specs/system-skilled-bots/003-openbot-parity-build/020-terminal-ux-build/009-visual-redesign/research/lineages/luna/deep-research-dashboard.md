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
- Topic: Research a ranked visual and UX redesign for bots-tui by studying Orca desktop and mobile, agent terminal apps and current OpenBot behavior, under the user-provided compatibility, accessibility, licensing and scope constraints.
- Started: 2026-12-02T15:31:17Z
- Status: COMPLETE
- Iteration: 5 of 10
- Session ID: fanout-luna-1796225077167-4ecsfd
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
| 1 | Frontier node F-1-001 (depth 1, scope specs/system-skilled-bots/context/orca-main/docs, specs/system-skilled-bots/context/orca-main/src/renderer): What makes the Orca desktop app look the way it does: its dark and light colour tokens, type, spacing, density, borders, radii, sidebar and worktree list, tabs and panes, status dots, badges, agent states, empty states, command palette, dialogs and chat rendering, and how does each trait translate to a ratatui character grid with and without colour? | visual-language | 1.00 | 9 | complete |
| 2 | Frontier node F-1-005 (depth 1, scope .skilled/crates/bots-tui/src/view and the bots CLI JSON reads, against the sources above): What do good terminal apps do with a large terminal and little data, such as 140 by 40 with ten rows, and which of those fill the empty space with useful content that our bots CLI reads already provide? | layout-density | 0.75 | 4 | complete |
| 3 | Frontier node F-2-006 (depth 2, scope specs/system-skilled-bots/context/orca-main/mobile/src/theme, mobile/src/session and mobile/src/bots): How do Orca's mobile list, session, reply and approval flows prioritize content and actions on narrow screens, and which of those patterns translate to a narrow ratatui view? | mobile-interaction | 1.00 | 6 | complete |
| 4 | Frontier node F-2-007 (depth 2, scope .skilled/crates/bots-tui/src/state.rs and src/app.rs): Can bots-tui combine status, activity, inbox, and routines in a read-only overview without overstating freshness when each CLI read succeeds, fails, or goes stale independently? | overview-freshness | 0.80 | 5 | complete |
| 5 | Frontier node F-3-008 (depth 3, scope .skilled/crates/bots-tui/src/view/panes.rs and src/view/overlay.rs): Which Orca mobile session and approval patterns still read clearly in a 24x8 ratatui frame with NO_COLOR, --ascii, and only the approved key map? | minimum-terminal-ux | 0.90 | 5 | complete |

- iterationsCompleted: 5
- keyFindings: 29
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] What makes the Orca desktop app look the way it does: its dark and light colour tokens, type, spacing, density, borders, radii, sidebar and worktree list, tabs and panes, status dots, badges, agent states, empty states, command palette, dialogs and chat rendering, and how does each trait translate to a ratatui character grid with and without colour?
- [x] What do good terminal apps do with a large terminal and little data, such as 140 by 40 with ten rows, and which of those fill the empty space with useful content that our bots CLI reads already provide?
- [x] How do Orca's mobile list, session, reply and approval flows prioritize content and actions on narrow screens, and which of those patterns translate to a narrow ratatui view?
- [x] Can bots-tui combine status, activity, inbox, and routines in a read-only overview without overstating freshness when each CLI read succeeds, fails, or goes stale independently?
- [x] Which Orca mobile session and approval patterns still read clearly in a 24x8 ratatui frame with NO_COLOR, --ascii, and only the approved key map?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▇▅▄▂▁▃▄▆▇▇▆▅▄▃▃▃▄▅▅
- score sparkline: █▇▅▄▂▁▃▄▆▇▇▆▅▄▃▃▃▄▅▅
- Last 3 ratios: 1.00 -> 0.80 -> 0.90
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.90
- coverageBySources: {"code":55,"github.com":4,"other":3}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Copying Orca's name, logo, artwork, wording or pixel-specific glass/shadow treatment: these are outside the requested design transfer and the terminal has no direct equivalent. (iteration 1)
- None. The source docs and renderer components supplied direct evidence for the desktop visual system. (iteration 1)
- Treating hue-only dots as sufficient status labels under NO_COLOR, --ascii or TERM=dumb. (iteration 1)
- A new overview tab with a new shortcut: this would change the approved key map. Prefer an overview inside the existing Activity layout. (iteration 2)
- Btop-style time-series graphs: the current payload models do not expose sampled metric history. (iteration 2)
- OpenHuman's transcript-first layout as a model for filling sparse Activity or Inbox screens: its README says wide screens keep the same compact header, transcript, composer, and status layout. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:34-36] (iteration 2)
- The current empty-pane copy cannot fill a 140×40 viewport by itself; adding more generic empty-state prose would still leave most of the body without useful bot state. [INFERENCE: based on .skilled/crates/bots-tui/src/view/panes.rs:93-112,569-585 and .skilled/crates/bots-tui/src/view/mod.rs:80-110] (iteration 2)
- A broad screen-to-screen port of mobile card radius, native touch targets or animations does not fit ratatui's character grid. [INFERENCE: based on specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:262-280 and the terminal limits in the dispatch] (iteration 3)
- Color-only status marks. The mobile source pairs status dots with words and the TUI must also survive NO_COLOR, --ascii and TERM=dumb. (iteration 3)
- Keeping list, detail and reply in simultaneous columns at phone widths. Orca switches to a single content pane with the sidebar staged over it; a terminal should use its existing list/detail navigation at narrow widths. (iteration 3)
- Lifting Orca source code, copy or artwork. The transfer is limited to interaction and hierarchy patterns; no code is copied. (iteration 3)
- Adding a new overview tab or shortcut; the existing Activity surface can host the read-only overview without changing the approved key map. (iteration 4)
- The current polling policy does not poll every payload on each tick: hidden tab data can age while the visible tab refreshes. The overview must either add its existing Routines read while active or label the age accurately. [SOURCE: .skilled/crates/bots-tui/src/state.rs:959-997] (iteration 4)
- Treating an old payload as fresh merely because no recent error was recorded; age and error are distinct states. (iteration 4)
- Treating the four independent reads as one atomic snapshot or displaying one “updated” time for the whole overview; the stored success time and error belong to each surface. (iteration 4)
- At 24x8, the current overlay's calculated inner height is zero, so adding content inside its present body rectangle cannot make the approval sequence legible without giving that rectangle more rows. [INFERENCE: based on .skilled/crates/bots-tui/src/view/mod.rs:80-110 and .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363] (iteration 5)
- Changing the key map based on an assumed approved 020.001 artifact; its checked-in spec names 016.004 as the current approved baseline and reports the child map missing. (iteration 5)
- Keeping the mobile multi-part reply/approval dock inside the current 24x8 body; the single body row cannot hold its required reading order. (iteration 5)
- Using colour or Unicode marks as the sole status signal; both NO_COLOR and --ascii are explicit terminal modes. (iteration 5)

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
- Frontier size: 6 nodes (0 open, 0 active, 5 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 1
- Revisits: 0
- Budget depth1: 2 of 5 iterations spent
- Budget depth2: 2 of 6.5 iterations spent
- Budget depth3: 1 of 6 iterations spent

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
