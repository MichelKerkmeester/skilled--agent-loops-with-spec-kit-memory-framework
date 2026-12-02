---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Research how the bots-ui terminal app (the bots-tui crate that the bots ui verb opens) should look and behave, and rank the changes, in two parts. Part one: the Orca app (stablyai/orca, MIT), both the desktop app and the mobile app, whose source is at specs/system-skilled-bots/context/orca-main (read-only, pinned at commit 5c723d9c7a6fa450a5903b1e208f5f2cf89199fe). The operator wants the terminal app to look more like Orca. Describe from the source what makes Orca look and feel the way it does: the colour tokens for dark and light, type, spacing, density, borders, radii, the sidebar and worktree list, tabs and panes, status dots and badges, agent state display, empty states, command palette, notifications and unread marks, dialogs and approvals, chat and tool-call rendering, and on mobile the list, session, reply and approval screens and how they work in a narrow space. Read docs/STYLEGUIDE.md, docs/styleguide, docs/reference/plugin-theme-tokens.md, the renderer styles under src/renderer and mobile/src/theme first. Then say how each trait translates to a character grid drawn by ratatui, which do not translate, and what stays readable with no colour. Part two: find further UI and UX improvements from other terminal apps, preferring OpenBot-style ones, meaning terminal apps that run, watch, answer or chat with agents or bots. Study the context repos under specs/system-skilled-bots/context (OpenBot-main above all, then OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main) for any terminal interface, chat surface or approval surface, then terminal apps online, such as coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look. Name each by source and licence and say what it does better than ours. Our side: start from what is built today, not from what was planned. Read the crate at .skilled/crates/bots-tui (src/view, src/theme.rs, src/state.rs, src/keys.rs, tests, design and README.md), the before screenshots index at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md, the current redesign at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md with design/mockups/frames.md and the VR rows in its spec.md, and the sibling children 001 to 007 of 020-terminal-ux-build. The earlier survey at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md already ranks the TX rows: build on it, cite a TX id when a finding repeats it and do not list that row again. Operator complaints that the result must answer: layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing. On a large terminal with little data the current redesign leaves most of the screen empty, so look hard for what good apps put there. Hard limits for every recommendation: no new dependency in Cargo.toml, no key change outside the approved key map of 020.001 (a needed key change is named as one for that child), NO_COLOR and --ascii and TERM=dumb stay readable, widths 24, 100 and 140 and the 24x8 floor still draw, contrast at least 3 to 1 on dark and light for any coloured word, no Orca name, logo, artwork or wording is copied, code or text lifted from an MIT or Apache-2.0 source is named with its path, and the desktop app, the research skip list of 002 and a browser computer per bot stay out of scope. No recommendation may let a bot start, queue, schedule or answer another bot. The research is read only: write only in your lineage folder, use no sub-agents and no other CLI. In research.md give a section Orca Look with one table whose header row is exactly | Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |. Give a section Terminal App Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence |, one row per app studied. In Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |, with ids OX-01 upward in rank order of value to the operator against effort, Area one of layout, header, footer, colour, interaction, content, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Orca desktop, Orca mobile, the context repo or the online app and a full stop, then holds Ours: and Target: in that order. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Redesign: followed by the VR id it changes or new and a full stop, then Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, then Files: and the files the change touches, then its first acceptance check. End research.md with a section Orca Direction that sketches, in plain text frames of 100 columns, the Activity, Inbox and Chat screens in the proposed look, then a section Top 12 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 12, each naming one OX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui?
- [x] How do OpenBot's sidebar bots-panel, section-strip and needs-you rows compose per-bot status (orb, name, waiting dot, unread semibold) and which rows map to the bots-ui Inbox and Activity tabs?
- [x] What do openhuman-tui's state, viewport, actions and cockpit modules add beyond render.rs (entry expansion, hit-test routing, overlays, command palette) that bots-tui's state.rs and overlay.rs lack?
- [x] How do OpenGhost's stream-view, split-view, side-panels and composer render chat, tool calls and approvals, and which patterns survive a character grid?
- [x] What inbox, notification and routine surfaces do rakazo, buzz, hermes-muse, tinychannels and turnstone's console expose, and what do they place in wide empty layouts?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Implementing any change, editing the crate, or editing the visual spec.
- Reopening the TX survey rows; they are cited by id.
- A desktop app, the 002 research skip list, a browser computer per bot, or any bot-starts-bot feature.
- The Orca desktop and mobile deep-dives and the online-app survey; sibling lineages own those frontier nodes.

---

## 5. STOP CONDITIONS
- 10 iterations, 120 minutes, or the frontier share drained after 3 iterations.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui?
- How do OpenBot's sidebar bots-panel, section-strip and needs-you rows compose per-bot status (orb, name, waiting dot, unread semibold) and which rows map to the bots-ui Inbox and Activity tabs?
- What do openhuman-tui's state, viewport, actions and cockpit modules add beyond render.rs (entry expansion, hit-test routing, overlays, command palette) that bots-tui's state.rs and overlay.rs lack?
- How do OpenGhost's stream-view, split-view, side-panels and composer render chat, tool calls and approvals, and which patterns survive a character grid?
- What inbox, notification and routine surfaces do rakazo, buzz, hermes-muse, tinychannels and turnstone's console expose, and what do they place in wide empty layouts?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- seeding the comparison from bots-tui's own band/palette constants first made every "better than ours" claim concrete; doc-comment headers in the context repos (board.tsx, ask-cards.ts) carry the design rationale verbatim, so a few targeted reads returned citable intent, not just shapes. (iteration 1)
- reading each repo's approval/chat DRIVER (server-side ask-cards, chat-tool-approval, approval-ask) instead of its frontend — the model-level comments state the UX contract verbatim. (iteration 2)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- broad `ls` sweeps over 9 repos burned calls on repos (turnstone console, OpenMausBot apps) whose relevant surfaces need a narrower second pass. (iteration 1)
- hermes-muse and tinychannels have almost no visual surface; spending reads there confirmed absence cheaply but yields little for the design. (iteration 2)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A standalone Notifications screen: no repo in scope has one; notifications are rows in inbox/feed surfaces (buzz feed, OpenBot board, rakazo inbox copies) or OS-level (OpenBot's BotsNavBadge-owned browser pings). -- BLOCKED (iteration 6, 1 attempts)
- What was tried: A standalone Notifications screen: no repo in scope has one; notifications are rows in inbox/feed surfaces (buzz feed, OpenBot board, rakazo inbox copies) or OS-level (OpenBot's BotsNavBadge-owned browser pings).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A standalone Notifications screen: no repo in scope has one; notifications are rows in inbox/feed surfaces (buzz feed, OpenBot board, rakazo inbox copies) or OS-level (OpenBot's BotsNavBadge-owned browser pings).

### A vertical icon rail: the terminal already has a horizontal tab strip; a rail would burn a column for no gain at 80-100 chars. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A vertical icon rail: the terminal already has a horizontal tab strip; a rail would burn a column for no gain at 80-100 chars.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A vertical icon rail: the terminal already has a horizontal tab strip; a rail would burn a column for no gain at 80-100 chars.

### Adopting openhuman's 22-kind overlay catalog wholesale: bots-ui's surface set is smaller (answer overlay, palette, help, settings); the lesson is one shell, not the kind list. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Adopting openhuman's 22-kind overlay catalog wholesale: bots-ui's surface set is smaller (answer overlay, palette, help, settings); the lesson is one shell, not the kind list.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adopting openhuman's 22-kind overlay catalog wholesale: bots-ui's surface set is smaller (answer overlay, palette, help, settings); the lesson is one shell, not the kind list.

### Drag-resizable side panels: character grids snap to integer columns; the transferable part is the priority-collapse ORDER, not the drag. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Drag-resizable side panels: character grids snap to integer columns; the transferable part is the priority-collapse ORDER, not the drag.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Drag-resizable side panels: character grids snap to integer columns; the transferable part is the priority-collapse ORDER, not the drag.

### Full mouse support as a redesign requirement: hit-testing is valuable (Entry/OverlayRow/Composer targets) but optional; record as stretch, not core — the terminal must stay keyboard-first per the approved key map. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Full mouse support as a redesign requirement: hit-testing is valuable (Entry/OverlayRow/Composer targets) but optional; record as stretch, not core — the terminal must stay keyboard-first per the approved key map.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Full mouse support as a redesign requirement: hit-testing is valuable (Entry/OverlayRow/Composer targets) but optional; record as stretch, not core — the terminal must stay keyboard-first per the approved key map.

### hermes-muse as a UI donor: one bundled status page; its contribution is the pattern "no inbox — follow-ups arrive in chat". -- BLOCKED (iteration 6, 1 attempts)
- What was tried: hermes-muse as a UI donor: one bundled status page; its contribution is the pattern "no inbox — follow-ups arrive in chat".
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: hermes-muse as a UI donor: one bundled status page; its contribution is the pattern "no inbox — follow-ups arrive in chat".

### Inline action buttons on terminal inbox rows: TUI rows are key-driven; the mapping keeps actions in the overlay, preserving BoardRow's "primary actions visible" intent through the footer key hints. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Inline action buttons on terminal inbox rows: TUI rows are key-driven; the mapping keeps actions in the overlay, preserving BoardRow's "primary actions visible" intent through the footer key hints.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Inline action buttons on terminal inbox rows: TUI rows are key-driven; the mapping keeps actions in the overlay, preserving BoardRow's "primary actions visible" intent through the footer key hints.

### None yet; every repo checked exists on disk and carries at least one relevant surface. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: None yet; every repo checked exists on disk and carries at least one relevant surface.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None yet; every repo checked exists on disk and carries at least one relevant surface.

### Reading every context repo end-to-end this pass: nine repos × thousands of files cannot fit one 24-call iteration; the inventory pass chose the two densest surfaces (OpenBot needs-you/approvals, openhuman-tui render) for depth and deferred the rest to child nodes. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading every context repo end-to-end this pass: nine repos × thousands of files cannot fit one 24-call iteration; the inventory pass chose the two densest surfaces (OpenBot needs-you/approvals, openhuman-tui render) for depth and deferred the rest to child nodes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading every context repo end-to-end this pass: nine repos × thousands of files cannot fit one 24-call iteration; the inventory pass chose the two densest surfaces (OpenBot needs-you/approvals, openhuman-tui render) for depth and deferred the rest to child nodes.

### Reading hermes-muse's desktop folder: the dashboard dist + plugin API already show the whole surface; desktop is a separate shell, not a chat/inbox surface. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reading hermes-muse's desktop folder: the dashboard dist + plugin API already show the whole surface; desktop is a separate shell, not a chat/inbox surface.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading hermes-muse's desktop folder: the dashboard dist + plugin API already show the whole surface; desktop is a separate shell, not a chat/inbox surface.

### tinychannels-main has no UI at all — it is a typed client library; its only surface contribution is the in-chat approval pattern named in its README. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: tinychannels-main has no UI at all — it is a typed client library; its only surface contribution is the in-chat approval pattern named in its README.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: tinychannels-main has no UI at all — it is a typed client library; its only surface contribution is the in-chat approval pattern named in its README.

### Treating turnstone's console as a terminal UI: it is a browser dashboard; only its snapshot/delta aggregation pattern transfers. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating turnstone's console as a terminal UI: it is a browser dashboard; only its snapshot/delta aggregation pattern transfers.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating turnstone's console as a terminal UI: it is a browser dashboard; only its snapshot/delta aggregation pattern transfers.

### Typewriter pacing (PACE/WAVE) as a feature: a terminal stream should lay text as it arrives; only the grapheme-safety and show-whole-when-unwatched rules transfer. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Typewriter pacing (PACE/WAVE) as a feature: a terminal stream should lay text as it arrives; only the grapheme-safety and show-whole-when-unwatched rules transfer.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Typewriter pacing (PACE/WAVE) as a feature: a terminal stream should lay text as it arrives; only the grapheme-safety and show-whole-when-unwatched rules transfer.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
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

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
- resource-map.md not present; skipping coverage gate.
- Prior survey: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md (TX rows).
- Redesign in draft: design/visual-spec.md, design/mockups/frames.md and the VR rows of spec.md in this packet.
- Our crate: .skilled/crates/bots-tui (src/view, src/theme.rs, src/state.rs, src/keys.rs).
- Context repos: specs/system-skilled-bots/context (OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main, tinychannels-main, orca-main).

### Bounded Context Snapshot

- Source pointers: context-repo terminal, chat, inbox and approval surfaces under specs/system-skilled-bots/context; the bots-tui view/theme/state/keys files for the "ours" baseline.
- Reuse candidates: patterns the context repos already render in a terminal or chat surface that bots-tui lacks.
- Integration points: .skilled/crates/bots-tui view modules and the VR rows the OX recommendations will seed.
- Constraints and risks: read-only context checkouts; no new dependency, no key-map change outside 020.001, NO_COLOR/--ascii/TERM=dumb readability, 24x8 floor.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-02T15:27:15.000Z
