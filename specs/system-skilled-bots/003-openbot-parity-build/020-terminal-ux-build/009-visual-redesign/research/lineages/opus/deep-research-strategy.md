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
- [x] Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence?
- [x] What do terminal dashboards and inboxes put in the space below a short list, such as summary strips, upcoming timers, recent history and a preview of the selected item, and at which heights and widths do they drop it?
- [x] Which Orca desktop and mobile traits from source, tokens, row anatomy, agent states, attention order, composer and approval cards, survive translation to a character grid beside these terminal apps?
- [x] Which chat, approval and tool-call surfaces in OpenBot and the other context repos beat the terminal apps for answering an agent?
- [x] Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Implementing any change, editing the crate, or editing the visual spec.
- Reopening the TX survey rows; they are cited by id.
- A desktop app, the 002 research skip list, a browser computer per bot, or any bot-starts-bot feature.

---

## 5. STOP CONDITIONS
- 10 iterations, 120 minutes, or the frontier share drained after 3 iterations.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence?
- What do terminal dashboards and inboxes put in the space below a short list, such as summary strips, upcoming timers, recent history and a preview of the selected item, and at which heights and widths do they drop it?
- Which Orca desktop and mobile traits from source, tokens, row anatomy, agent states, attention order, composer and approval cards, survive translation to a character grid beside these terminal apps?
- Which chat, approval and tool-call surfaces in OpenBot and the other context repos beat the terminal apps for answering an agent?
- Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
[None yet]

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
[None yet]

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A 256 colour selection fill: the default palette cannot name a lightness step that holds on both backgrounds -- BLOCKED (iteration 7, 1 attempts)
- What was tried: A 256 colour selection fill: the default palette cannot name a lightness step that holds on both backgrounds
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A 256 colour selection fill: the default palette cannot name a lightness step that holds on both backgrounds

### A logo block in the header: k9s and opencode use one, but it costs five rows and the packet forbids Orca artwork and Anthropic branding -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A logo block in the header: k9s and opencode use one, but it costs five rows and the packet forbids Orca artwork and Anthropic branding
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A logo block in the header: k9s and opencode use one, but it costs five rows and the packet forbids Orca artwork and Anthropic branding

### A new poll to fill the space: every filler named here uses an already-held read, so a second read adds load for no requirement -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A new poll to fill the space: every filler named here uses an already-held read, so a second read adds load for no requirement
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new poll to fill the space: every filler named here uses an already-held read, so a second read adds load for no requirement

### A per-bot run state off the Activity tab without a model field -- BLOCKED (iteration 7, 1 attempts)
- What was tried: A per-bot run state off the Activity tab without a model field
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A per-bot run state off the Activity tab without a model field

### A per-project theme file loader as in agent-of-empires: no requirement, and 005 owns themes -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A per-project theme file loader as in agent-of-empires: no requirement, and 005 owns themes
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A per-project theme file loader as in agent-of-empires: no requirement, and 005 owns themes

### A random tip line: content unrelated to state, and the approved footer already names ? help -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A random tip line: content unrelated to state, and the approved footer already names ? help
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A random tip line: content unrelated to state, and the approved footer already names ? help

### A tab count on Routines or Chat: neither is polled off its tab -- BLOCKED (iteration 7, 1 attempts)
- What was tried: A tab count on Routines or Chat: neither is polled off its tab
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A tab count on Routines or Chat: neither is polled off its tab

### Charts in the k9s pulse view: our reads carry no time series to chart -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Charts in the k9s pulse view: our reads carry no time series to chart
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Charts in the k9s pulse view: our reads carry no time series to chart

### Copying OpenBot's choice descriptions: MIT text may be lifted, but the choices differ from our grant model, so the pattern is taken and the words stay ours -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Copying OpenBot's choice descriptions: MIT text may be lifted, but the choices differ from our grant model, so the pattern is taken and the words stay ours
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying OpenBot's choice descriptions: MIT text may be lifted, but the choices differ from our grant model, so the pattern is taken and the words stay ours

### crush is FSL-1.1-MIT, not MIT, so its text and code are not liftable -- BLOCKED (iteration 1, 1 attempts)
- What was tried: crush is FSL-1.1-MIT, not MIT, so its text and code are not liftable
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: crush is FSL-1.1-MIT, not MIT, so its text and code are not liftable

### gemini-cli component names were listed but its text was not read, so no claim rests on it -- BLOCKED (iteration 2, 1 attempts)
- What was tried: gemini-cli component names were listed but its text was not read, so no claim rests on it
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: gemini-cli component names were listed but its text was not read, so no claim rests on it

### Live pane capture as the preview source: bots-ui reads JSON verbs only and captures no terminal -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Live pane capture as the preview source: bots-ui reads JSON verbs only and captures no terminal
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Live pane capture as the preview source: bots-ui reads JSON verbs only and captures no terminal

### None. -- BLOCKED (iteration 8, 3 attempts)
- What was tried: None.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None.

### OpenBot-main's terminal code is one readline setup script, so its app screens are the source -- BLOCKED (iteration 6, 1 attempts)
- What was tried: OpenBot-main's terminal code is one readline setup script, so its app screens are the source
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: OpenBot-main's terminal code is one readline setup script, so its app screens are the source

### Orca's raised surface fills: a terminal has no reliable lightness step on an unknown palette, so a border or a blank row replaces them -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Orca's raised surface fills: a terminal has no reliable lightness step on an unknown palette, so a border or a blank row replaces them
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's raised surface fills: a terminal has no reliable lightness step on an unknown palette, so a border or a blank row replaces them

### rakazo, OpenGhost, hermes-muse and tinychannels hold no terminal UI -- BLOCKED (iteration 6, 1 attempts)
- What was tried: rakazo, OpenGhost, hermes-muse and tinychannels hold no terminal UI
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: rakazo, OpenGhost, hermes-muse and tinychannels hold no terminal UI

### Recording the earlier findings again as new FINDING rows: the CITES links attach to the existing ids instead -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Recording the earlier findings again as new FINDING rows: the CITES links attach to the existing ids instead
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recording the earlier findings again as new FINDING rows: the CITES links attach to the existing ids instead

### src/shared is not in the pinned copy, so the row-order logic behind Needs you was read only from its renderer comments -- BLOCKED (iteration 4, 1 attempts)
- What was tried: src/shared is not in the pinned copy, so the row-order logic behind Needs you was read only from its renderer comments
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: src/shared is not in the pinned copy, so the row-order logic behind Needs you was read only from its renderer comments

### Swipe row actions, haptics and floating create buttons: no terminal equivalent and the create path is a command in our app -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Swipe row actions, haptics and floating create buttons: no terminal equivalent and the create path is a command in our app
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Swipe row actions, haptics and floating create buttons: no terminal equivalent and the create path is a command in our app

### toad is AGPL-3.0, pattern only -- BLOCKED (iteration 1, 1 attempts)
- What was tried: toad is AGPL-3.0, pattern only
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: toad is AGPL-3.0, pattern only

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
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
- Orca source: specs/system-skilled-bots/context/orca-main.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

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
- Started: 2026-12-02T15:25:23.000Z
