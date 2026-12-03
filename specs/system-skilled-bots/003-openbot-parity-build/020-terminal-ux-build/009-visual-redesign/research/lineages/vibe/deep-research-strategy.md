---
title: Deep Research Strategy - bots-ui visual redesign (Orca parity)
description: Runtime strategy for the vibe fan-out lineage of 020.009 visual-redesign.
trigger_phrases:
  - "deep research strategy"
  - "orca look terminal"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking

## 1. OVERVIEW

### Purpose

Persistent brain for this lineage. Records what to investigate, what worked, what failed, and where to focus next. Read at every iteration; machine-owned sections are rewritten by the reducer.

### Usage

- **Init:** populated from config and the frontier seed dealt to this lineage.
- **Per iteration:** the leaf reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** analyst-owned sections stay stable; machine-owned sections are rewritten by the reducer after each iteration.

### Question Injection Surface

`research/lineages/vibe/inbox.jsonl` carries the frontier rows dealt to this lineage. Each line is one JSON object with `id`, `text`, `source`, `origin`, `injectedAtIteration`, `promotedQuestionId`.

---

## 2. TOPIC

Research how the bots-ui terminal app (the bots-tui crate that the bots ui verb opens) should look and behave, and rank the changes. Part one: the Orca app (stablyai/orca, MIT), desktop and mobile, source at specs/system-skilled-bots/context/orca-main (pinned at 5c723d9c7a6fa450a5903b1e208f5f2cf89199fe): colour tokens dark and light, type, spacing, density, borders, radii, sidebar and worktree list, tabs and panes, status dots and badges, agent state display, empty states, command palette, notifications and unread marks, dialogs and approvals, chat and tool-call rendering, and the mobile list, session, reply and approval screens in a narrow space; then how each trait translates to a ratatui character grid, which do not translate, and what stays readable with no colour. Part two: further UI and UX improvements from other terminal apps, preferring OpenBot-style ones (terminal apps that run, watch, answer or chat with agents or bots), from the context repos and from terminal apps online, each named by source and licence with what it does better than ours. Our side: the crate as built at .skilled/crates/bots-tui, the before captures index, the current redesign at design/visual-spec.md with design/mockups/frames.md and the VR rows, and sibling children 001 to 007. Build on the earlier TX survey at 016-improvement-research/006-terminal-ux-research/research/research.md, citing a TX id when a finding repeats it. Operator complaints to answer: layout and empty space, header and tab bar, footer and key hints, colour, borders and framing. Hard limits: no new Cargo.toml dependency, no key change outside the 020.001 approved key map, NO_COLOR and --ascii and TERM=dumb stay readable, widths 24, 100 and 140 and the 24x8 floor still draw, contrast at least 3 to 1 on dark and light, no Orca name, logo, artwork or wording copied, lifted MIT or Apache-2.0 code or text named with its path, desktop app and the 002 skip list and a browser computer per bot out of scope, and no recommendation may let a bot start, queue, schedule or answer another bot.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] How does the Orca mobile app show agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal?
- [x] Against the bots-tui crate as built, the current VR rows and the sibling children 001 to 007, which Orca and terminal-app traits can be adopted with no new dependency and no key change, which need a change to a VR row and which collide with a sibling row?
- [x] Which single-character state glyph set can carry Orca's eleven agent states at 24 columns without colour, and what does each glyph read as under --ascii and TERM=dumb?
- [x] How should the one-card-for-every-question pattern map onto the crate's existing approval surface, and which VR row owns that card?
- [x] What replaces Orca's 16 pt screen inset and 12 pt control radius on a character grid so the 24-column floor still reads as inset rather than as a flush edge?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- The Orca desktop app itself, its Electron shell, its build, and any change to it.
- The research skip list recorded by child 002 of 020-terminal-ux-build.
- A browser computer per bot, and any desktop-app surface.
- Any behaviour that lets a bot start, queue, schedule or answer another bot.
- Any new dependency in `.skilled/crates/bots-tui/Cargo.toml`.
- Any key change outside the approved key map of 020.001.
- Copying the Orca name, logo, artwork or wording into the product.

---

## 5. STOP CONDITIONS

- Convergence at `convergenceThreshold` 0.05 on newInfoRatio, after `minIterations` 3.
- `maxIterations` 10 reached.
- The frontier dealt to this lineage drains (every node answered, none open or active).
- Three consecutive failed iterations.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- How does the Orca mobile app show agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal?
- Against the bots-tui crate as built, the current VR rows and the sibling children 001 to 007, which Orca and terminal-app traits can be adopted with no new dependency and no key change, which need a change to a VR row and which collide with a sibling row?
- Which single-character state glyph set can carry Orca's eleven agent states at 24 columns without colour, and what does each glyph read as under --ascii and TERM=dumb?
- How should the one-card-for-every-question pattern map onto the crate's existing approval surface, and which VR row owns that card?
- What replaces Orca's 16 pt screen inset and 12 pt control radius on a character grid so the 24-column floor still reads as inset rather than as a flush edge?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the theme layer before any screen meant every later screen read was a delta against a known scale, so the eleven state words and the two-line row could be compared to the 24-column floor immediately rather than after a survey. (iteration 1)
- reading the crate's frame split before the redesign meant the empty-space complaint resolved to a row budget (`h - 7`) rather than to a taste question, which is why finding 17 could be stated as arithmetic instead of opinion. (iteration 2)
- reading the desktop token blocks as the parent of the mobile theme rather than as a separate topic made the two halves one read, and it is why finding 19 could state that the redesign's top bar is already the terminal form of Orca's tab bar instead of proposing a new one. (iteration 3)
- doing the arithmetic instead of judging the design turned the glyph question into a column-budget question, which is why finding 12 could name the column order as the defect rather than proposing a shorter word. (iteration 4)
- reading the content order before the geometry showed that the pattern is already present and only the sizing is wrong, which turned a "new card" proposal into a two-line amendment to VR-10. (iteration 5)
- searching the nine repos for a TUI toolkit before reading any of them turned a nine-repo survey into one real terminal app plus eight surfaces, which is why the iteration could spend its budget on `openhuman-tui`'s renderer instead of skimming nine READMEs. The licence check came first for the same reason: it decided in advance that `openhuman-tui` and `tinychannels` are pattern-only. (iteration 6)
- searching the two curated TUI indexes first turned an open-ended web survey into a named list, which is why nine apps could be licence-checked inside the budget instead of reading one app's README at length. Reading the crate's `bands()` before judging any app is what let finding 23 state the empty-space complaint as an ordering defect rather than as a taste question. (iteration 7)
- reading the VR rows before proposing anything turned the exercise from a wish list into a gap analysis, which is why twelve rows came out instead of thirty and why each one names the row it changes. Reading `body_rows()` and `wide()` made the empty-space complaint arithmetic — 31 rows of body against three rows of list — so OX-01 could be stated as a fill rule rather than as a taste. (iteration 8)
- reading the token block before the role table meant every row could cite a value and a rule, so the table states what Orca does rather than what it says about itself. Reading `keys.rs` before drawing the frames kept the footer honest — the labels in the frames are the approved ones, not invented ones. (iteration 9)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the notification directory was a dead read for visual purposes; it holds delivery policy, not a surface. The node's word "notifications" pulled toward it and the evidence did not support it. (iteration 1)
- the before-captures index was assumed present because the brief names it; child 008 is not built, so the path is a missing dependency. The visual-spec's `### Current` sections were the right fallback but the assumption cost a call. (iteration 2)
- the desktop dialog and toast reads were opened and closed without value, because both are modal or transient surfaces whose defining behaviour is a focus trap or a timeout, neither of which a character grid has. (iteration 3)
- nothing failed, but reading `Theme`'s methods last meant the absence of `muted()` and `state_style()` was a surprise rather than a known gap; it should have been the first read. (iteration 4)
- nothing failed, but the `↑N`/`↓N` counters were nearly missed because they are set in the border titles rather than in the content; they are the one trait the crate has that Orca does not. (iteration 5)
- opening `buzz`, `hermes-muse` and `OpenMausBot`'s preview page cost three calls and returned no surface, because the brief's list mixes terminal apps with web apps and the search could not tell them apart before the read. (iteration 6)
- opening `agent-inbox`'s repository cost a call and returned a web inbox rather than a terminal pattern, because the name promised a TUI and the repository is a file protocol with a browser view. (iteration 7)
- the first pass proposed a composer context bar and a per-agent identity glyph, both of which died on inspection because the crate has no model selector and no bot type; the survey patterns that need a field the crate does not carry are the ones that fail. (iteration 8)
- the first draft of the Activity frame put the summary block directly under the list, which left 15 blank rows below it and reproduced the complaint the frame was meant to answer. Anchoring the summary to the base of the body fixed it, and that is why finding 25 exists. (iteration 9)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### `agent-inbox`: a file-protocol inbox with a web view, so its contribution is the "clear next steps" wording rather than a terminal pattern. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: `agent-inbox`: a file-protocol inbox with a web view, so its contribution is the "clear next steps" wording rather than a terminal pattern.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `agent-inbox`: a file-protocol inbox with a web view, so its contribution is the "clear next steps" wording rather than a terminal pattern.

### `buzz`'s admin web app: a browser surface, out of scope by the brief's desktop-app exclusion. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: `buzz`'s admin web app: a browser surface, out of scope by the brief's desktop-app exclusion.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `buzz`'s admin web app: a browser surface, out of scope by the brief's desktop-app exclusion.

### `hermes-muse`'s dashboard: a plugin manifest and a built bundle, no source surface to read. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: `hermes-muse`'s dashboard: a plugin manifest and a built bundle, no source surface to read.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `hermes-muse`'s dashboard: a plugin manifest and a built bundle, no source surface to read.

### `k9s`'s `:` command mode: the crate already has `/` for the palette and `?` for help, and a second command entry would be a key change. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: `k9s`'s `:` command mode: the crate already has `/` for the palette and `?` for help, and a second command entry would be a key change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `k9s`'s `:` command mode: the crate already has `/` for the palette and `?` for help, and a second command entry would be a key change.

### `OpenBot`'s nine-word outcome vocabulary: the crate has no tool-call block, so there is no surface for the words. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: `OpenBot`'s nine-word outcome vocabulary: the crate has no tool-call block, so there is no surface for the words.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `OpenBot`'s nine-word outcome vocabulary: the crate has no tool-call block, so there is no surface for the words.

### `openhuman-tui`'s composer context bar: the crate has no model selector, so the bar would carry one field and read as a label. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: `openhuman-tui`'s composer context bar: the crate has no model selector, so the bar would carry one field and read as a label.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `openhuman-tui`'s composer context bar: the crate has no model selector, so the bar would carry one field and read as a label.

### `OpenMausBot`'s ask preview: a 12-line HTML shell that mounts a React page, so the surface is in the app, not in the preview. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: `OpenMausBot`'s ask preview: a 12-line HTML shell that mounts a React page, so the surface is in the app, not in the preview.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `OpenMausBot`'s ask preview: a 12-line HTML shell that mounts a React page, so the surface is in the app, not in the preview.

### `tapin`'s per-agent identity glyph: the crate's status read carries no bot type, so a per-agent mark would need a new field. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: `tapin`'s per-agent identity glyph: the crate's status read carries no bot type, so a per-agent mark would need a new field.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `tapin`'s per-agent identity glyph: the crate's status read carries no bot type, so a per-agent mark would need a new field.

### `tenere`: a chat surface with no agent supervision, so it adds nothing the crate's chat tab does not already have. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: `tenere`: a chat surface with no agent supervision, so it adds nothing the crate's chat tab does not already have.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `tenere`: a chat surface with no agent supervision, so it adds nothing the crate's chat tab does not already have.

### `tinychannels`' console channel: a channel adapter with no rendered surface, so it cannot inform a character grid. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: `tinychannels`' console channel: a channel adapter with no rendered surface, so it cannot inform a character grid.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `tinychannels`' console channel: a channel adapter with no rendered surface, so it cannot inform a character grid.

### Adding three glyphs for Orca's monitoring, permission and interrupted states: the crate's `RunState` is the closed vocabulary the runtime reports into, so a new glyph would have no state to attach to. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Adding three glyphs for Orca's monitoring, permission and interrupted states: the crate's `RunState` is the closed vocabulary the runtime reports into, so a new glyph would have no state to attach to.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding three glyphs for Orca's monitoring, permission and interrupted states: the crate's `RunState` is the closed vocabulary the runtime reports into, so a new glyph would have no state to attach to.

### Copying Orca's eleven agent states as eleven markers: at 24 columns there is no room, and six markers plus the group heading carry the same information. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Copying Orca's eleven agent states as eleven markers: at 24 columns there is no room, and six markers plus the group heading carry the same information.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying Orca's eleven agent states as eleven markers: at 24 columns there is no room, and six markers plus the group heading carry the same information.

### Copying Orca's floating-card geometry: a character grid has no float, and the redesign's dock-to-bottom rule is the terminal form of the same idea. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Copying Orca's floating-card geometry: a character grid has no float, and the redesign's dock-to-bottom rule is the terminal form of the same idea.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying Orca's floating-card geometry: a character grid has no float, and the redesign's dock-to-bottom rule is the terminal form of the same idea.

### Copying Orca's three-surface ladder as three background fills: a character cell has no fill, so the third step has nowhere to go and the dim attribute plus a rule is the honest translation. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Copying Orca's three-surface ladder as three background fills: a character cell has no fill, so the third step has nowhere to go and the dim attribute plus a rule is the honest translation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying Orca's three-surface ladder as three background fills: a character cell has no fill, so the third step has nowhere to go and the dim attribute plus a rule is the honest translation.

### Copying the `color-mix` palette selection: it is a background wash, and the crate's selection must survive `NO_COLOR`, so `❯` plus bold replaces it. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Copying the `color-mix` palette selection: it is a background wash, and the crate's selection must survive `NO_COLOR`, so `❯` plus bold replaces it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying the `color-mix` palette selection: it is a background wash, and the crate's selection must survive `NO_COLOR`, so `❯` plus bold replaces it.

### Copying the 44 pt row minimum as a two-row item: it doubles the list height for no gain on a grid, and the crate's four-line routine row is already the outlier. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Copying the 44 pt row minimum as a two-row item: it doubles the list height for no gain on a grid, and the crate's four-line routine row is already the outlier.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying the 44 pt row minimum as a two-row item: it doubles the list height for no gain on a grid, and the crate's four-line routine row is already the outlier.

### Drawing a pill badge: a pill is a filled rounded rectangle, and a grid has neither fill nor curve, so a bracketed word is the only form that survives `--ascii`. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Drawing a pill badge: a pill is a filled rounded rectangle, and a grid has neither fill nor curve, so a bracketed word is the only form that survives `--ascii`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Drawing a pill badge: a pill is a filled rounded rectangle, and a grid has neither fill nor curve, so a bracketed word is the only form that survives `--ascii`.

### Orca's "Not now" button as a new key: eliminated, it would be a key change and D2 forbids one. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Orca's "Not now" button as a new key: eliminated, it would be a key change and D2 forbids one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's "Not now" button as a new key: eliminated, it would be a key change and D2 forbids one.

### Orca's `radii.floating` as the card's corner: eliminated in iteration 1, a cell has no radius; the redesign's rounded box-drawing corners are the substitute. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Orca's `radii.floating` as the card's corner: eliminated in iteration 1, a cell has no radius; the redesign's rounded box-drawing corners are the substitute.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's `radii.floating` as the card's corner: eliminated in iteration 1, a cell has no radius; the redesign's rounded box-drawing corners are the substitute.

### Orca's `radii` and `concentricRadius` as a source of terminal geometry: definitively eliminated, a character cell has no corner radius. Recorded so no later iteration re-opens it. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Orca's `radii` and `concentricRadius` as a source of terminal geometry: definitively eliminated, a character cell has no corner radius. Recorded so no later iteration re-opens it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's `radii` and `concentricRadius` as a source of terminal geometry: definitively eliminated, a character cell has no corner radius. Recorded so no later iteration re-opens it.

### Orca's `shadow-floating` elevation: a terminal has no shadow, and the crate's docked card already separates itself with a border and by muting the body behind it. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Orca's `shadow-floating` elevation: a terminal has no shadow, and the crate's docked card already separates itself with a border and by muting the body behind it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's `shadow-floating` elevation: a terminal has no shadow, and the crate's docked card already separates itself with a border and by muting the body behind it.

### Orca's hover state as a terminal state: eliminated, a character grid has no pointer, so the three row states are two. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Orca's hover state as a terminal state: eliminated, a character grid has no pointer, so the three row states are two.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's hover state as a terminal state: eliminated, a character grid has no pointer, so the three row states are two.

### Orca's radius scale as a terminal geometry source: eliminated in iteration 1 and confirmed here, the scale is one base multiplied out and a cell has no corner. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Orca's radius scale as a terminal geometry source: eliminated in iteration 1 and confirmed here, the scale is one base multiplied out and a cell has no corner.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's radius scale as a terminal geometry source: eliminated in iteration 1 and confirmed here, the scale is one base multiplied out and a cell has no corner.

### Orca's three-step background ladder as a terminal fill: eliminated for the same reason, a cell has no background attribute in the colour-free path. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Orca's three-step background ladder as a terminal fill: eliminated for the same reason, a cell has no background attribute in the colour-free path.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Orca's three-step background ladder as a terminal fill: eliminated for the same reason, a cell has no background attribute in the colour-free path.

### Proposing `openhuman-tui`'s four-theme model as a new crate feature: the crate already has a `--theme` override contract owned by child 005, and a fourth theme would collide with it. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Proposing `openhuman-tui`'s four-theme model as a new crate feature: the crate already has a `--theme` override contract owned by child 005, and a fourth theme would collide with it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing `openhuman-tui`'s four-theme model as a new crate feature: the crate already has a `--theme` override contract owned by child 005, and a fourth theme would collide with it.

### Proposing a footer label change: it collides with 001's key map and VR-05 (finding 15). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Proposing a footer label change: it collides with 001's key map and VR-05 (finding 15).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing a footer label change: it collides with 001's key map and VR-05 (finding 15).

### Proposing a footer label change: it collides with 001's key map and VR-05. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Proposing a footer label change: it collides with 001's key map and VR-05.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing a footer label change: it collides with 001's key map and VR-05.

### Proposing a new colour role for the crate: it collides with 005's field-by-field `--theme` override contract (finding 14), so any colour work must reuse the seven pinned roles. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Proposing a new colour role for the crate: it collides with 005's field-by-field `--theme` override contract (finding 14), so any colour work must reuse the seven pinned roles.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing a new colour role for the crate: it collides with 005's field-by-field `--theme` override contract (finding 14), so any colour work must reuse the seven pinned roles.

### Proposing a new colour role: it collides with 005's field-by-field `--theme` override contract, so every colour row reuses the seven pinned roles. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Proposing a new colour role: it collides with 005's field-by-field `--theme` override contract, so every colour row reuses the seven pinned roles.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing a new colour role: it collides with 005's field-by-field `--theme` override contract, so every colour row reuses the seven pinned roles.

### Proposing a new VR row for the approval card: VR-10 already owns it, and a second row would split one change across two commits against D6. -- BLOCKED (iteration 8, 2 attempts)
- What was tried: Proposing a new VR row for the approval card: VR-10 already owns it, and a second row would split one change across two commits against D6.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing a new VR row for the approval card: VR-10 already owns it, and a second row would split one change across two commits against D6.

### Reading `buzz-main`, `hermes-muse-main`, `rakazo-main`'s app code and `OpenMausBot-main`'s React surfaces for terminal patterns: none of the four ships a terminal renderer, so their contribution is the approval contract in `rakazo`'s docs and nothing more. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Reading `buzz-main`, `hermes-muse-main`, `rakazo-main`'s app code and `OpenMausBot-main`'s React surfaces for terminal patterns: none of the four ships a terminal renderer, so their contribution is the approval contract in `rakazo`'s docs and nothing more.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `buzz-main`, `hermes-muse-main`, `rakazo-main`'s app code and `OpenMausBot-main`'s React surfaces for terminal patterns: none of the four ships a terminal renderer, so their contribution is the approval contract in `rakazo`'s docs and nothing more.

### Reading `mobile/src/home/` list styles: the agent row already carries the list's visual grammar, and the home screen adds no new row type. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading `mobile/src/home/` list styles: the agent row already carries the list's visual grammar, and the home screen adds no new row type.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `mobile/src/home/` list styles: the agent row already carries the list's visual grammar, and the home screen adds no new row type.

### Reading `src/state.rs` end to end (6400 lines): the frame geometry, the header, the tabs and the footer already answer the node's question, and `body_rows` is cited from the redesign's own target rather than re-derived. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reading `src/state.rs` end to end (6400 lines): the frame geometry, the header, the tabs and the footer already answer the node's question, and `body_rows` is cited from the redesign's own target rather than re-derived.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `src/state.rs` end to end (6400 lines): the frame geometry, the header, the tabs and the footer already answer the node's question, and `body_rows` is cited from the redesign's own target rather than re-derived.

### Reading the desktop dialog and approval components: the mobile ask card already gave the one-card-for-every-question pattern, and the desktop dialog is a Radix modal whose focus trap has no character-grid analogue. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading the desktop dialog and approval components: the mobile ask card already gave the one-card-for-every-question pattern, and the desktop dialog is a Radix modal whose focus trap has no character-grid analogue.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the desktop dialog and approval components: the mobile ask card already gave the one-card-for-every-question pattern, and the desktop dialog is a Radix modal whose focus trap has no character-grid analogue.

### Reading the desktop notification surface: it is a `sonner` toast, which is a transient overlay with no terminal equivalent beyond the status row the redesign already owns. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading the desktop notification surface: it is a `sonner` toast, which is a transient overlay with no terminal equivalent beyond the status row the redesign already owns.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the desktop notification surface: it is a `sonner` toast, which is a transient overlay with no terminal equivalent beyond the status row the redesign already owns.

### Reading the mobile notification delivery pipeline (`mobile/src/notifications/`) for visual patterns: it is push registration, delivery policy and dismissal, with no rendered surface, so it cannot inform a character grid. Deferred to a later iteration only if an unread-mark question needs it. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading the mobile notification delivery pipeline (`mobile/src/notifications/`) for visual patterns: it is push registration, delivery policy and dismissal, with no rendered surface, so it cannot inform a character grid. Deferred to a later iteration only if an unread-mark question needs it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the mobile notification delivery pipeline (`mobile/src/notifications/`) for visual patterns: it is push registration, delivery policy and dismissal, with no rendered surface, so it cannot inform a character grid. Deferred to a later iteration only if an unread-mark question needs it.

### Recommending `btop`'s braille graphs: no measured series exists in the crate and braille does not survive `--ascii`. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Recommending `btop`'s braille graphs: no measured series exists in the crate and braille does not survive `--ascii`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending `btop`'s braille graphs: no measured series exists in the crate and braille does not survive `--ascii`.

### Recommending `crush`'s markdown renderer as a dependency: it is FSL-1.1-MIT and not OSI-approved, so neither its code nor its `glamour` dependency may enter the crate. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Recommending `crush`'s markdown renderer as a dependency: it is FSL-1.1-MIT and not OSI-approved, so neither its code nor its `glamour` dependency may enter the crate.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending `crush`'s markdown renderer as a dependency: it is FSL-1.1-MIT and not OSI-approved, so neither its code nor its `glamour` dependency may enter the crate.

### Recommending `tapin`'s `Enter` jump to a tmux pane: it is a new key and a new integration, and D2 forbids the key. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Recommending `tapin`'s `Enter` jump to a tmux pane: it is a new key and a new integration, and D2 forbids the key.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending `tapin`'s `Enter` jump to a tmux pane: it is a new key and a new integration, and D2 forbids the key.

### Recommending `thurbox`'s Lua-defined panes: a scripting layer is a new dependency and a new configuration surface, both outside the brief. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Recommending `thurbox`'s Lua-defined panes: a scripting layer is a new dependency and a new configuration surface, both outside the brief.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending `thurbox`'s Lua-defined panes: a scripting layer is a new dependency and a new configuration surface, both outside the brief.

### Shortening the state word to fit 24 columns: the word is the runtime's own string and the crate cannot rewrite it, so the fix has to be column order. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Shortening the state word to fit 24 columns: the word is the runtime's own string and the crate cannot rewrite it, so the fix has to be column order.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Shortening the state word to fit 24 columns: the word is the runtime's own string and the crate cannot rewrite it, so the fix has to be column order.

### The before-captures index at `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md` does not exist: child 008 is not built. The visual-spec's `### Current` sections cite the same before shots by number, so they were used as the fallback evidence. Recorded so no later iteration re-opens the path. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The before-captures index at `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md` does not exist: child 008 is not built. The visual-spec's `### Current` sections cite the same before shots by number, so they were used as the fallback evidence. Recorded so no later iteration re-opens the path.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The before-captures index at `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md` does not exist: child 008 is not built. The visual-spec's `### Current` sections cite the same before shots by number, so they were used as the fallback evidence. Recorded so no later iteration re-opens the path.

### The desktop `--editor-surface` token: it exists because Monaco needs a darker pane, and the crate has no editor pane, so it has no terminal counterpart. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The desktop `--editor-surface` token: it exists because Monaco needs a darker pane, and the crate has no editor pane, so it has no terminal counterpart.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The desktop `--editor-surface` token: it exists because Monaco needs a darker pane, and the crate has no editor pane, so it has no terminal counterpart.

### The mobile `concentricRadius` helper: it keeps a nested shape's curve parallel to its parent, and a grid has one corner glyph, so there is nothing to keep parallel. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The mobile `concentricRadius` helper: it keeps a nested shape's curve parallel to its parent, and a grid has one corner glyph, so there is nothing to keep parallel.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The mobile `concentricRadius` helper: it keeps a nested shape's curve parallel to its parent, and a grid has one corner glyph, so there is nothing to keep parallel.

### The mobile sheet order inversion: it is an iOS convention for grouped settings pages, and the crate has no settings page. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The mobile sheet order inversion: it is an iOS convention for grouped settings pages, and the crate has no settings page.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The mobile sheet order inversion: it is an iOS convention for grouped settings pages, and the crate has no settings page.

### Treating `openhuman-tui` as a source of code: it is GPL-3.0, so only its patterns are usable and any lifted line would contaminate the crate's licence. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Treating `openhuman-tui` as a source of code: it is GPL-3.0, so only its patterns are usable and any lifted line would contaminate the crate's licence.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `openhuman-tui` as a source of code: it is GPL-3.0, so only its patterns are usable and any lifted line would contaminate the crate's licence.

### Treating the 24-column row as a glyph-count problem: eliminated, the glyph table is already one column per state and the clipping happens in the columns span. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Treating the 24-column row as a glyph-count problem: eliminated, the glyph table is already one column per state and the clipping happens in the columns span.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the 24-column row as a glyph-count problem: eliminated, the glyph table is already one column per state and the clipping happens in the columns span.

### Treating the inset as a separate design decision from the glyph: eliminated, both spend the same 24 columns. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Treating the inset as a separate design decision from the glyph: eliminated, both spend the same 24 columns.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the inset as a separate design decision from the glyph: eliminated, both spend the same 24 columns.

### Treating the seven-band split as a styling problem: it is a row-budget problem, and VR-02 already owns the fix. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating the seven-band split as a styling problem: it is a row-budget problem, and VR-02 already owns the fix.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the seven-band split as a styling problem: it is a row-budget problem, and VR-02 already owns the fix.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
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

### Bounded Context Snapshot

- Source pointers: `specs/system-skilled-bots/context/orca-main` (docs/STYLEGUIDE.md, docs/styleguide, docs/reference/plugin-theme-tokens.md, src/renderer styles, mobile/src/theme); `.skilled/crates/bots-tui` (src/view, src/theme.rs, src/state.rs, src/keys.rs, tests, design, README.md); `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md`, `design/mockups/frames.md`, `spec.md`; `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md`; `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`.
- Reuse candidates: the existing VR-01..VR-10 rows and their `vr_NN_` tests; the existing theme token table in `src/theme.rs`; the existing footer hint renderer.
- Integration points: `design/visual-spec.md` rows, `design/mockups/frames.md` frames, the crate's view modules and tests.
- Constraints and risks: no new dependency, no key change, NO_COLOR/--ascii/TERM=dumb readability, 24/100/140 widths and the 24x8 floor, 3:1 contrast, no Orca name or artwork, no bot-to-bot action.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue`
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/lineages/vibe/inbox.jsonl`
- Canonical pause sentinel: `research/.deep-research-pause`
- Current generation: 1
- Started: 2025-12-02T16:25:00.000Z
