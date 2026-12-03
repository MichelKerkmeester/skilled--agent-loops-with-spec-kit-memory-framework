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
- Started: 2025-12-02T16:25:00.000Z
- Status: INITIALIZED
- Iteration: 9 of 10
- Session ID: fanout-vibe-1796225077167-4ecsfd
- Parent Session: 2026-12-02T15:24:33.421Z
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Frontier node F-1-002 (depth 1, scope specs/system-skilled-bots/context/orca-main/mobile): How does the Orca mobile app show agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal? | orca-mobile | 1.00 | 17 | complete |
| 2 | Frontier node F-1-006 (depth 1, scope .skilled/crates/bots-tui, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build): Against the bots-tui crate as built, the current VR rows and the sibling children 001 to 007, which Orca and terminal-app traits can be adopted with no new dependency and no key change, which need a change to a VR row and which collide with a sibling row? | crate-and-vr-rows | 0.89 | 18 | complete |
| 3 | Frontier node F-1-002 (depth 1, scope specs/system-skilled-bots/context/orca-main/mobile): How does the Orca mobile app show agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal? | orca-desktop-and-mobile | 0.91 | 23 | complete |
| 4 | Frontier node F-2-007 (depth 2, scope .skilled/crates/bots-tui/src/view, .skilled/crates/bots-tui/src/theme.rs): Which single-character state glyph set can carry Orca's eleven agent states at 24 columns without colour, and what does each glyph read as under --ascii and TERM=dumb? | crate-glyphs-and-budget | 0.86 | 14 | complete |
| 5 | Frontier node F-2-008 (depth 2, scope .skilled/crates/bots-tui/src/view, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md): How should the one-card-for-every-question pattern map onto the crate's existing approval surface, and which VR row owns that card? | crate-approval-card | 0.86 | 14 | complete |
| 6 | The terminal app survey over the context repos: which terminal interface, chat surface or approval surface in OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main does something better than the bots-tui crate, and under which licence. | terminal-survey | 0.94 | 32 | complete |
| 7 | The online terminal-app survey: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look, each named by source and licence with what it does better than the crate. | terminal-survey | 0.91 | 27 | complete |
| 8 | Turn the Orca traits from iterations 1 to 5 and the survey patterns from iterations 6 and 7 into ranked OX rows with an area, a value, a cost, a VR row, a key-map verdict, a licence verdict, the files each touches and its first acceptance check, then pick the top twelve and record the rejected patterns with their reasons. | recommendations | 0.75 | 15 | complete |
| 9 | The Orca Look table and the direction frames: one row per trait with its desktop and mobile source, its terminal translation and whether it keeps without colour, then the Activity, Inbox and Chat screens drawn at 100 columns in the proposed look. | orca-look | 0.72 | 25 | complete |

- iterationsCompleted: 9
- keyFindings: 185
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] How does the Orca mobile app show agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal?
- [x] Against the bots-tui crate as built, the current VR rows and the sibling children 001 to 007, which Orca and terminal-app traits can be adopted with no new dependency and no key change, which need a change to a VR row and which collide with a sibling row?
- [x] Which single-character state glyph set can carry Orca's eleven agent states at 24 columns without colour, and what does each glyph read as under --ascii and TERM=dumb?
- [x] How should the one-card-for-every-question pattern map onto the crate's existing approval surface, and which VR row owns that card?
- [x] What replaces Orca's 16 pt screen inset and 12 pt control radius on a character grid so the 24-column floor still reads as inset rather than as a flush edge?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▇▆▅▆▆▅▅▅▅▅▆▆▆▆▄▃▂▁▁
- score sparkline: █▇▆▅▆▆▅▅▅▅▅▆▆▆▆▄▃▂▁▁
- Last 3 ratios: 0.91 -> 0.75 -> 0.72
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.72
- coverageBySources: {"code":146,"github.com":10,"opencode.ai":1,"other":26}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Orca's `radii` and `concentricRadius` as a source of terminal geometry: definitively eliminated, a character cell has no corner radius. Recorded so no later iteration re-opens it. (iteration 1)
- Orca's three-step background ladder as a terminal fill: eliminated for the same reason, a cell has no background attribute in the colour-free path. (iteration 1)
- Reading `mobile/src/home/` list styles: the agent row already carries the list's visual grammar, and the home screen adds no new row type. (iteration 1)
- Reading the mobile notification delivery pipeline (`mobile/src/notifications/`) for visual patterns: it is push registration, delivery policy and dismissal, with no rendered surface, so it cannot inform a character grid. Deferred to a later iteration only if an unread-mark question needs it. (iteration 1)
- Proposing a footer label change: it collides with 001's key map and VR-05 (finding 15). (iteration 2)
- Proposing a new colour role for the crate: it collides with 005's field-by-field `--theme` override contract (finding 14), so any colour work must reuse the seven pinned roles. (iteration 2)
- Reading `src/state.rs` end to end (6400 lines): the frame geometry, the header, the tabs and the footer already answer the node's question, and `body_rows` is cited from the redesign's own target rather than re-derived. (iteration 2)
- The before-captures index at `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md` does not exist: child 008 is not built. The visual-spec's `### Current` sections cite the same before shots by number, so they were used as the fallback evidence. Recorded so no later iteration re-opens the path. (iteration 2)
- Treating the seven-band split as a styling problem: it is a row-budget problem, and VR-02 already owns the fix. (iteration 2)
- Orca's hover state as a terminal state: eliminated, a character grid has no pointer, so the three row states are two. (iteration 3)
- Orca's radius scale as a terminal geometry source: eliminated in iteration 1 and confirmed here, the scale is one base multiplied out and a cell has no corner. (iteration 3)
- Reading the desktop dialog and approval components: the mobile ask card already gave the one-card-for-every-question pattern, and the desktop dialog is a Radix modal whose focus trap has no character-grid analogue. (iteration 3)
- Reading the desktop notification surface: it is a `sonner` toast, which is a transient overlay with no terminal equivalent beyond the status row the redesign already owns. (iteration 3)
- Adding three glyphs for Orca's monitoring, permission and interrupted states: the crate's `RunState` is the closed vocabulary the runtime reports into, so a new glyph would have no state to attach to. (iteration 4)
- Shortening the state word to fit 24 columns: the word is the runtime's own string and the crate cannot rewrite it, so the fix has to be column order. (iteration 4)
- Treating the 24-column row as a glyph-count problem: eliminated, the glyph table is already one column per state and the clipping happens in the columns span. (iteration 4)
- Treating the inset as a separate design decision from the glyph: eliminated, both spend the same 24 columns. (iteration 4)
- Copying Orca's floating-card geometry: a character grid has no float, and the redesign's dock-to-bottom rule is the terminal form of the same idea. (iteration 5)
- Orca's "Not now" button as a new key: eliminated, it would be a key change and D2 forbids one. (iteration 5)
- Orca's `radii.floating` as the card's corner: eliminated in iteration 1, a cell has no radius; the redesign's rounded box-drawing corners are the substitute. (iteration 5)
- Proposing a new VR row for the approval card: VR-10 already owns it, and a second row would split one change across two commits against D6. (iteration 5)
- `buzz`'s admin web app: a browser surface, out of scope by the brief's desktop-app exclusion. (iteration 6)
- `hermes-muse`'s dashboard: a plugin manifest and a built bundle, no source surface to read. (iteration 6)
- `OpenMausBot`'s ask preview: a 12-line HTML shell that mounts a React page, so the surface is in the app, not in the preview. (iteration 6)
- `tinychannels`' console channel: a channel adapter with no rendered surface, so it cannot inform a character grid. (iteration 6)
- Proposing `openhuman-tui`'s four-theme model as a new crate feature: the crate already has a `--theme` override contract owned by child 005, and a fourth theme would collide with it. (iteration 6)
- Reading `buzz-main`, `hermes-muse-main`, `rakazo-main`'s app code and `OpenMausBot-main`'s React surfaces for terminal patterns: none of the four ships a terminal renderer, so their contribution is the approval contract in `rakazo`'s docs and nothing more. (iteration 6)
- Treating `openhuman-tui` as a source of code: it is GPL-3.0, so only its patterns are usable and any lifted line would contaminate the crate's licence. (iteration 6)
- `agent-inbox`: a file-protocol inbox with a web view, so its contribution is the "clear next steps" wording rather than a terminal pattern. (iteration 7)
- `k9s`'s `:` command mode: the crate already has `/` for the palette and `?` for help, and a second command entry would be a key change. (iteration 7)
- `tenere`: a chat surface with no agent supervision, so it adds nothing the crate's chat tab does not already have. (iteration 7)
- Recommending `btop`'s braille graphs: no measured series exists in the crate and braille does not survive `--ascii`. (iteration 7)
- Recommending `crush`'s markdown renderer as a dependency: it is FSL-1.1-MIT and not OSI-approved, so neither its code nor its `glamour` dependency may enter the crate. (iteration 7)
- Recommending `tapin`'s `Enter` jump to a tmux pane: it is a new key and a new integration, and D2 forbids the key. (iteration 7)
- Recommending `thurbox`'s Lua-defined panes: a scripting layer is a new dependency and a new configuration surface, both outside the brief. (iteration 7)
- `OpenBot`'s nine-word outcome vocabulary: the crate has no tool-call block, so there is no surface for the words. (iteration 8)
- `openhuman-tui`'s composer context bar: the crate has no model selector, so the bar would carry one field and read as a label. (iteration 8)
- `tapin`'s per-agent identity glyph: the crate's status read carries no bot type, so a per-agent mark would need a new field. (iteration 8)
- Proposing a footer label change: it collides with 001's key map and VR-05. (iteration 8)
- Proposing a new colour role: it collides with 005's field-by-field `--theme` override contract, so every colour row reuses the seven pinned roles. (iteration 8)
- Copying Orca's eleven agent states as eleven markers: at 24 columns there is no room, and six markers plus the group heading carry the same information. (iteration 9)
- Copying Orca's three-surface ladder as three background fills: a character cell has no fill, so the third step has nowhere to go and the dim attribute plus a rule is the honest translation. (iteration 9)
- Copying the `color-mix` palette selection: it is a background wash, and the crate's selection must survive `NO_COLOR`, so `❯` plus bold replaces it. (iteration 9)
- Copying the 44 pt row minimum as a two-row item: it doubles the list height for no gain on a grid, and the crate's four-line routine row is already the outlier. (iteration 9)
- Drawing a pill badge: a pill is a filled rounded rectangle, and a grid has neither fill nor curve, so a bracketed word is the only form that survives `--ascii`. (iteration 9)
- Orca's `shadow-floating` elevation: a terminal has no shadow, and the crate's docked card already separates itself with a border and by muting the body behind it. (iteration 9)
- The desktop `--editor-surface` token: it exists because Monaco needs a darker pane, and the crate has no editor pane, so it has no terminal counterpart. (iteration 9)
- The mobile `concentricRadius` helper: it keeps a nested shape's curve parallel to its parent, and a grid has one corner glyph, so there is nothing to keep parallel. (iteration 9)
- The mobile sheet order inversion: it is an iOS convention for grouped settings pages, and the crate has no settings page. (iteration 9)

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
