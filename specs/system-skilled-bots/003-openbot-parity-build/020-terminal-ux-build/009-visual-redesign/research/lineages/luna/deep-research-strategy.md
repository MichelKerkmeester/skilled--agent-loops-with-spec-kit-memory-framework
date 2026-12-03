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
Research a ranked visual and UX redesign for bots-tui by studying Orca desktop and mobile, agent terminal apps and current OpenBot behavior, under the user-provided compatibility, accessibility, licensing and scope constraints.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] What makes the Orca desktop app look the way it does: its dark and light colour tokens, type, spacing, density, borders, radii, sidebar and worktree list, tabs and panes, status dots, badges, agent states, empty states, command palette, dialogs and chat rendering, and how does each trait translate to a ratatui character grid with and without colour?
- [x] What do good terminal apps do with a large terminal and little data, such as 140 by 40 with ten rows, and which of those fill the empty space with useful content that our bots CLI reads already provide?
- [x] How do Orca's mobile list, session, reply and approval flows prioritize content and actions on narrow screens, and which of those patterns translate to a narrow ratatui view?
- [x] Can bots-tui combine status, activity, inbox, and routines in a read-only overview without overstating freshness when each CLI read succeeds, fails, or goes stale independently?
- [x] Which Orca mobile session and approval patterns still read clearly in a 24x8 ratatui frame with NO_COLOR, --ascii, and only the approved key map?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
This is research only. Do not edit bots-tui or the context repositories. Do not copy Orca branding, artwork, logos, or wording into OpenBot. Do not recommend a Cargo dependency, a key change outside the approved 020.001 map, or any UI that lets a bot start, queue, schedule, or answer another bot. Exclude the OpenBot desktop app, 002 research skip-list topics, and a browser computer per bot.

---

## 5. STOP CONDITIONS
Stop when legal convergence is reached or after 10 iterations. Keep unresolved evidence conflicts visible, and do not write outside this lineage.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- What makes the Orca desktop app look the way it does: its dark and light colour tokens, type, spacing, density, borders, radii, sidebar and worktree list, tabs and panes, status dots, badges, agent states, empty states, command palette, dialogs and chat rendering, and how does each trait translate to a ratatui character grid with and without colour?
- What do good terminal apps do with a large terminal and little data, such as 140 by 40 with ten rows, and which of those fill the empty space with useful content that our bots CLI reads already provide?
- How do Orca's mobile list, session, reply and approval flows prioritize content and actions on narrow screens, and which of those patterns translate to a narrow ratatui view?
- Can bots-tui combine status, activity, inbox, and routines in a read-only overview without overstating freshness when each CLI read succeeds, fails, or goes stale independently?
- Which Orca mobile session and approval patterns still read clearly in a 24x8 ratatui frame with NO_COLOR, --ascii, and only the approved key map?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the design rules alongside the renderer components connected abstract token roles to actual rows, states and interactions. (iteration 1)
- inspecting the payload structs alongside the renderer showed that the blank region can host an overview without adding CLI reads or dependencies. (iteration 2)
- reading the list, item-detail and approval components together exposed how Orca keeps the list, response context and decision in a narrow flow instead of shrinking a desktop split. (iteration 3)
- following the refresh path from surface selection through per-surface storage and errors showed exactly when a composite is current and when it is only showing a last-known snapshot. (iteration 4)
- computing the body from the existing band layout and then following the overlay's inner-room calculation exposed the specific approval failure at the minimum supported frame. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- none of the desktop source material addresses the required mobile list/session/reply/approval layouts; that dimension needs a dedicated pass. (iteration 1)
- the current checkout lacks the requested screenshot index, so only its sibling copy could confirm capture names and sizes; no screenshot appearance claim is made from the index. (iteration 2)
- the mobile app's tap/gesture affordances do not translate directly to keyboard navigation; only hierarchy, explicit state, scroll boundaries and staged confirmation are portable. (iteration 3)
- the pane-state enum calls a failed later read “stale” but does not by itself age a successful hidden-tab payload; timestamp age must remain separately visible in an overview. (iteration 4)
- the expected 020.001 `design/key-map.md` is absent, so that future delta cannot serve as current key evidence; its own spec identifies the still-approved 016.004 baseline. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A broad screen-to-screen port of mobile card radius, native touch targets or animations does not fit ratatui's character grid. [INFERENCE: based on specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:262-280 and the terminal limits in the dispatch] -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A broad screen-to-screen port of mobile card radius, native touch targets or animations does not fit ratatui's character grid. [INFERENCE: based on specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:262-280 and the terminal limits in the dispatch]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A broad screen-to-screen port of mobile card radius, native touch targets or animations does not fit ratatui's character grid. [INFERENCE: based on specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:262-280 and the terminal limits in the dispatch]

### A new overview tab with a new shortcut: this would change the approved key map. Prefer an overview inside the existing Activity layout. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A new overview tab with a new shortcut: this would change the approved key map. Prefer an overview inside the existing Activity layout.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new overview tab with a new shortcut: this would change the approved key map. Prefer an overview inside the existing Activity layout.

### Adding a new overview tab or shortcut; the existing Activity surface can host the read-only overview without changing the approved key map. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Adding a new overview tab or shortcut; the existing Activity surface can host the read-only overview without changing the approved key map.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a new overview tab or shortcut; the existing Activity surface can host the read-only overview without changing the approved key map.

### At 24x8, the current overlay's calculated inner height is zero, so adding content inside its present body rectangle cannot make the approval sequence legible without giving that rectangle more rows. [INFERENCE: based on .skilled/crates/bots-tui/src/view/mod.rs:80-110 and .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363] -- BLOCKED (iteration 5, 1 attempts)
- What was tried: At 24x8, the current overlay's calculated inner height is zero, so adding content inside its present body rectangle cannot make the approval sequence legible without giving that rectangle more rows. [INFERENCE: based on .skilled/crates/bots-tui/src/view/mod.rs:80-110 and .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: At 24x8, the current overlay's calculated inner height is zero, so adding content inside its present body rectangle cannot make the approval sequence legible without giving that rectangle more rows. [INFERENCE: based on .skilled/crates/bots-tui/src/view/mod.rs:80-110 and .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363]

### Btop-style time-series graphs: the current payload models do not expose sampled metric history. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Btop-style time-series graphs: the current payload models do not expose sampled metric history.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Btop-style time-series graphs: the current payload models do not expose sampled metric history.

### Changing the key map based on an assumed approved 020.001 artifact; its checked-in spec names 016.004 as the current approved baseline and reports the child map missing. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Changing the key map based on an assumed approved 020.001 artifact; its checked-in spec names 016.004 as the current approved baseline and reports the child map missing.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Changing the key map based on an assumed approved 020.001 artifact; its checked-in spec names 016.004 as the current approved baseline and reports the child map missing.

### Color-only status marks. The mobile source pairs status dots with words and the TUI must also survive NO_COLOR, --ascii and TERM=dumb. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Color-only status marks. The mobile source pairs status dots with words and the TUI must also survive NO_COLOR, --ascii and TERM=dumb.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Color-only status marks. The mobile source pairs status dots with words and the TUI must also survive NO_COLOR, --ascii and TERM=dumb.

### Copying Orca's name, logo, artwork, wording or pixel-specific glass/shadow treatment: these are outside the requested design transfer and the terminal has no direct equivalent. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Copying Orca's name, logo, artwork, wording or pixel-specific glass/shadow treatment: these are outside the requested design transfer and the terminal has no direct equivalent.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying Orca's name, logo, artwork, wording or pixel-specific glass/shadow treatment: these are outside the requested design transfer and the terminal has no direct equivalent.

### Keeping list, detail and reply in simultaneous columns at phone widths. Orca switches to a single content pane with the sidebar staged over it; a terminal should use its existing list/detail navigation at narrow widths. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Keeping list, detail and reply in simultaneous columns at phone widths. Orca switches to a single content pane with the sidebar staged over it; a terminal should use its existing list/detail navigation at narrow widths.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Keeping list, detail and reply in simultaneous columns at phone widths. Orca switches to a single content pane with the sidebar staged over it; a terminal should use its existing list/detail navigation at narrow widths.

### Keeping the mobile multi-part reply/approval dock inside the current 24x8 body; the single body row cannot hold its required reading order. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Keeping the mobile multi-part reply/approval dock inside the current 24x8 body; the single body row cannot hold its required reading order.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Keeping the mobile multi-part reply/approval dock inside the current 24x8 body; the single body row cannot hold its required reading order.

### Lifting Orca source code, copy or artwork. The transfer is limited to interaction and hierarchy patterns; no code is copied. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Lifting Orca source code, copy or artwork. The transfer is limited to interaction and hierarchy patterns; no code is copied.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Lifting Orca source code, copy or artwork. The transfer is limited to interaction and hierarchy patterns; no code is copied.

### None. The source docs and renderer components supplied direct evidence for the desktop visual system. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: None. The source docs and renderer components supplied direct evidence for the desktop visual system.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None. The source docs and renderer components supplied direct evidence for the desktop visual system.

### OpenHuman's transcript-first layout as a model for filling sparse Activity or Inbox screens: its README says wide screens keep the same compact header, transcript, composer, and status layout. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:34-36] -- BLOCKED (iteration 2, 1 attempts)
- What was tried: OpenHuman's transcript-first layout as a model for filling sparse Activity or Inbox screens: its README says wide screens keep the same compact header, transcript, composer, and status layout. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:34-36]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: OpenHuman's transcript-first layout as a model for filling sparse Activity or Inbox screens: its README says wide screens keep the same compact header, transcript, composer, and status layout. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:34-36]

### The current empty-pane copy cannot fill a 140×40 viewport by itself; adding more generic empty-state prose would still leave most of the body without useful bot state. [INFERENCE: based on .skilled/crates/bots-tui/src/view/panes.rs:93-112,569-585 and .skilled/crates/bots-tui/src/view/mod.rs:80-110] -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The current empty-pane copy cannot fill a 140×40 viewport by itself; adding more generic empty-state prose would still leave most of the body without useful bot state. [INFERENCE: based on .skilled/crates/bots-tui/src/view/panes.rs:93-112,569-585 and .skilled/crates/bots-tui/src/view/mod.rs:80-110]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The current empty-pane copy cannot fill a 140×40 viewport by itself; adding more generic empty-state prose would still leave most of the body without useful bot state. [INFERENCE: based on .skilled/crates/bots-tui/src/view/panes.rs:93-112,569-585 and .skilled/crates/bots-tui/src/view/mod.rs:80-110]

### The current polling policy does not poll every payload on each tick: hidden tab data can age while the visible tab refreshes. The overview must either add its existing Routines read while active or label the age accurately. [SOURCE: .skilled/crates/bots-tui/src/state.rs:959-997] -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The current polling policy does not poll every payload on each tick: hidden tab data can age while the visible tab refreshes. The overview must either add its existing Routines read while active or label the age accurately. [SOURCE: .skilled/crates/bots-tui/src/state.rs:959-997]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The current polling policy does not poll every payload on each tick: hidden tab data can age while the visible tab refreshes. The overview must either add its existing Routines read while active or label the age accurately. [SOURCE: .skilled/crates/bots-tui/src/state.rs:959-997]

### Treating an old payload as fresh merely because no recent error was recorded; age and error are distinct states. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Treating an old payload as fresh merely because no recent error was recorded; age and error are distinct states.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating an old payload as fresh merely because no recent error was recorded; age and error are distinct states.

### Treating hue-only dots as sufficient status labels under NO_COLOR, --ascii or TERM=dumb. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating hue-only dots as sufficient status labels under NO_COLOR, --ascii or TERM=dumb.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating hue-only dots as sufficient status labels under NO_COLOR, --ascii or TERM=dumb.

### Treating the four independent reads as one atomic snapshot or displaying one “updated” time for the whole overview; the stored success time and error belong to each surface. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Treating the four independent reads as one atomic snapshot or displaying one “updated” time for the whole overview; the stored success time and error belong to each surface.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the four independent reads as one atomic snapshot or displaying one “updated” time for the whole overview; the stored success time and error belong to each surface.

### Using colour or Unicode marks as the sole status signal; both NO_COLOR and --ascii are explicit terminal modes. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Using colour or Unicode marks as the sole status signal; both NO_COLOR and --ascii are explicit terminal modes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Using colour or Unicode marks as the sole status signal; both NO_COLOR and --ascii are explicit terminal modes.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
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
- Which independently refreshed payloads can be combined in an overview, and how should a stale or failed read be labeled without implying that all sections share one freshness time? (iteration 2)
- Which of these mobile session and approval patterns still read clearly in a 24×8 terminal with NO_COLOR, --ascii and the approved key map? (iteration 3)
- How should the final recommendations rank across layout, header, footer, colour, interaction and content while satisfying the visual spec and constraints? (iteration 4)
- Which Orca mobile session and approval patterns still read clearly in a 24×8 terminal with NO_COLOR, --ascii and the approved key map? (iteration 4)
- Which context-repository and online agent terminal apps offer the strongest transferable patterns and licence evidence? (iteration 4)
- Which terminal agent/chat/inbox/dashboard apps offer independently evidenced patterns and useful licence/source detail? (iteration 5)
- Which current redesign frames, VR rows, child specs 001-007 and prior TX rows are covered already, and which unlisted changes best rank against the operator's complaints? (iteration 5)
- How should the final Orca Look, app survey, ranked recommendations and 100-column frames be assembled from the remaining evidence? (iteration 5)

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Current behavior is authoritative: inspect .skilled/crates/bots-tui before treating design plans as implemented. Compare the before-capture index, current VR visual spec and frames, children 001-007, and prior terminal UX research 006. Orca source is pinned by the dispatch. Web app licenses and sources must be cited.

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
- Started: 2026-12-02T15:31:17Z
