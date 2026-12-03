# Iteration 5: OpenGhost stream/split/side-panels/composer → character-grid survivors

## Focus
Frontier node F-2-006 (depth 2, scope specs/system-skilled-bots/context/OpenGhost-main stream-view.js split-view.js side-panels.js settings-composer.js thread-window.js): How do OpenGhost's stream-view, split-view, side-panels and composer render chat, tool calls and approvals, and which patterns survive a character grid?

## Findings
1. thread-window.js is message virtualization with a hand-held scroll anchor: only messages within a screen above/below the view are live, parked ones stand as intrinsic-height blocks; the anchor tracks the FIRST VISIBLE BLOCK (a paragraph, not a whole message — a message can be many screens tall) plus its depth, and re-seats the scroll by exactly the measured shift. Bottom-follower keeps the end pinned unless the user scrolled. "A chat of a thousand messages costs a frame what a chat of a few does." Second repo (with openhuman's ViewportCache/Fenwick) where virtualization+anchoring is a dedicated module — strong cross-repo signal. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/thread-window.js:2-60]
2. stream-view.js streams markdown with deliberate pacing (PACE lag/drain 40-2400ms window, WAVE highlight spread 220ms) over an Intl.Segmenter grapheme walk (surrogate-safe); the NO_FRAME=300ms rule lays the whole reply down at once when no frame is drawing — "the writing out is for one who watches"; prefers-reduced-motion is honored and per-message tone shuffle is SEEDED by the source so the same reply always colors the same. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/stream-view.js:1-106]
3. split-view.js's SplitPane clones the chat template, strips plan-island/update-pill/lock-screen/thread-wait, and shares the same conversations — "never a second copy of their messages or running agents"; the empty pane reuses the main chat's welcome ghost; close is a dedicated button; MiniChat reachable from a mini-toggle in the pane's top tools. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/split-view.js:3-45]
4. side-panels.js collapses chrome in priority order as width shrinks — sidebar steps out first, then the browser panel narrows to its least and steps out — while the chat keeps CHAT.least=440px always. A stepped-out panel still opens as a PEEK overlay below the chat's top bar leaving 96px of chat visible; panels auto-return once room exists UNLESS the user dismissed them — "the user's own wish for the sidebar, kept apart from whether the window has room for it" (`wanted` vs `docked`). Drag the edge past 100px and it snaps shut like Finder; width persists to localStorage. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/side-panels.js:3-50]
5. settings-composer.js: a settings page shows the feature working instead of explaining it — one switch plus a small looping demo where ghost words arrive and Tab writes them; switched off, the demo field stands empty. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/settings-composer.js:1-49]
6. Character-grid survivors: (a) virtualized transcript + first-block anchor + bottom-follower — same shape as openhuman's ViewportCache, adoptable as CachedBlock+Fenwick; (b) NO_FRAME-style rule → TUI: when a frame is skipped the reply lands whole (never animate under --ascii/NO_COLOR or a starved frame budget); (c) wanted-vs-room split → bots-tui's detail column should fold under the body at narrow widths and return only if not user-dismissed; (d) peek-overlay keeps 96px context → bots-tui overlays already float over the body; (e) settings toggles get a one-line live preview, not prose; (f) seeded deterministic decoration → any decorative accent derives from content hash, stable across redraws. Does NOT survive: WAVE highlight animation, drag-resize gestures (keyboard width keys instead), MiniChat pop-out. [INFERENCE: synthesis of findings 1-5 against bots-tui's panes.rs/overlay.rs]

## Ruled Out
- Typewriter pacing (PACE/WAVE) as a feature: a terminal stream should lay text as it arrives; only the grapheme-safety and show-whole-when-unwatched rules transfer.
- Drag-resizable side panels: character grids snap to integer columns; the transferable part is the priority-collapse ORDER, not the drag.

## Edge Cases
- Width collapse order: sidebar → detail → chat-keeps-least is the OpenGhost order; bots-tui analog = detail column folds first, banner compresses second, body never narrower than its floor (24x8).
- Unwatched stream: NO_FRAME rule maps to a TUI's missed-frame or backgrounded-tmux case — state must advance even with no draw.

## Sources Consulted
- specs/system-skilled-bots/context/OpenGhost-main/thread-window.js:1-60
- specs/system-skilled-bots/context/OpenGhost-main/stream-view.js:1-110
- specs/system-skilled-bots/context/OpenGhost-main/split-view.js:1-80
- specs/system-skilled-bots/context/OpenGhost-main/side-panels.js:1-70
- specs/system-skilled-bots/context/OpenGhost-main/settings-composer.js (whole file)

## Assessment
- New information ratio: 0.86
- Questions addressed: F-2-006 (all five modules read; survivors list produced)
- Questions answered: How do OpenGhost's stream-view, split-view, side-panels and composer render chat, tool calls and approvals, and which patterns survive a character grid?

## Reflection
- What worked: OpenGhost's header comments state UX law verbatim ("the writing out is for one who watches") — citation-grade for the design doc.
- What did not work: 647-line split-view.js — the first 80 lines carry the model; the rest is wiring.
- Recommended next focus: F-2-007 (remaining repos' inbox surfaces — rakazo/buzz/hermes-muse/tinychannels/turnstone-console).
