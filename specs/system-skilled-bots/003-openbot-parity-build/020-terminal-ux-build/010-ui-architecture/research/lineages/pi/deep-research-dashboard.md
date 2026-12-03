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
- Topic: Research how to make the bots-ui terminal app (the Rust ratatui 0.30 crate at .skilled/crates/bots-tui) as easy to style as a web page with CSS, how to give it a proper library of named visual components with a gallery, and how to give it clear file names, folders and one direction of dependency between state, logic and drawing. The operator's words are: we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app. If html / css is not literally relevant still create dedicated phase that researches and optimizes that as much as possible also really clear file names, folder structure and component / logic architecture. There is no HTML or CSS in the app, so the same ease is what counts. Answer six questions. RQ1: the app's full component inventory. Read every file of .skilled/crates/bots-tui/src (lib.rs, main.rs, app.rs, event.rs, keys.rs, state.rs, model.rs, data.rs, cli.rs, terminal.rs, theme.rs and view/mod.rs, header.rs, tabs.rs, banner.rs, footer.rs, panes.rs, overlay.rs), its README.md, src/README.md, src/view/README.md and design documents, and the tests folder. List every visual part that is drawn (tabs, sidebar row, tile, status mark, list row, section heading, detail block, chat turn, composer, approval panel, command menu, toast, footer hint, empty state, banner and everything else you find), with the function and file and line where it is drawn today, its inputs, its states and every style decision (colour, weight, reverse, glyph, border, padding, width, truncation) with the file and line of each decision. A part that the app does not draw today is said to be absent. Also count where a style or layout number is decided outside theme.rs, and say which modules import which (state.rs, keys.rs and view import each other how, with lines). RQ2: how others organise styling, components, galleries and folders. Read in specs/system-skilled-bots/context (read only): openhuman-main/crates/openhuman-tui (a ratatui app), orca-main (docs/STYLEGUIDE.md, docs/styleguide, docs/reference/plugin-theme-tokens.md, components.json, src/renderer), OpenBot-main, OpenGhost-main, turnstone-main, hermes-muse-main, rakazo-main, buzz-main, OpenMausBot-main and tinychannels-main, and say which of them has a terminal part and where. Then online: Claude Code (only what is public about its interface and its theme and output-style settings), Textual and its TCSS, Ink, Lip Gloss and Bubbles, ratatui's own widget, component and theme guidance and its template repositories, helix, gitui, yazi, zellij, lazygit, bottom, atuin, television, and any storybook or gallery for terminal components (tui-scrollview, ratatui examples, textual dev console, Charm VHS, insta snapshots). RQ3: what carries over to ratatui 0.30 with no new dependency (the crate's Cargo.toml dependencies are fixed, the ratatui 0.30.2 source is under ~/.cargo/registry/src). Look at what ratatui and std already offer for style patching, Stylize, Style and Modifier, Block, symbol sets, Widget and StatefulWidget, TestBackend and Buffer assertions, and at which of the crate's existing dependencies already parse something (for a style file without a new parser). RQ4: ranked options for styling, each with cost, risk and what it needs from the crate: tokens in Rust only, a small style file the app reads, a per-user override file, live reload, per-component style blocks, and any combination you find better. Weigh each against the state-root rule that a file the app owns there is owner only, against child 020.005 whose TX-17 owns --theme and the four palettes system, dark, light and mono (specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md and the PD-4, PD-5 and PD-18 rows of the 020 spec.md), and against NO_COLOR, --ascii, TERM=dumb and the 16, 256 and truecolor tiers. RQ5: ranked options for the component library and a gallery that draws every component in every state from fixtures, with PNG captures in the skill folder (.skilled/skills/system-skilled-bots/assets/screenshots/components/), and a short component reference document, each with cost, risk and test strategy. Read specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures for the existing capture harness. RQ6: ranked options for the folder layout and the module graph (for example src/components, src/style, src/screens, src/state, though another layout may be better), what each module may import, a check that fails when a module breaks it, how to split src/state.rs (6400 lines), src/keys.rs (2264), src/view/panes.rs (2051) and src/cli.rs (1497) with their risks, how the files move without changing a drawn byte or a key, and which tests prove that (tests, the frame tests and pty tests of the crate, and the captured frames of child 008). Hard limits: no new dependency in Cargo.toml, no drawn byte and no key may change in the restructure, the new look belongs to 020.009 and the keys to 020.001, no option, trait or layer without a user that exists today, no Anthropic or Orca branding is copied, and nothing lets a bot start, queue, schedule or answer another bot. The research is read only: write only in your lineage folder, use no sub-agents and no other CLI, change no file under .skilled and copy no code into the crate. Web pages may be read (use curl when no fetch tool exists) and a licence is named for anything quoted or reused. Give every claim about our crate a SOURCE citation of a file and line under .skilled that you opened, every claim about a context repo a SOURCE citation of a file and line under specs/system-skilled-bots/context, and every claim about an outside project a URL that starts with https:// that you fetched. Say UNKNOWN where you could not check. In research.md give, in this order: a section Component inventory holding one table whose header row is exactly | Component | Drawn at | Inputs | States | Style decisions and where they sit | , a section Module imports today, a section How others do it holding one table whose header row is exactly | Project | Licence | Styling | Components and gallery | Folders | Evidence | , a section What ratatui 0.30 gives without a dependency, three sections Styling options, Component library options and Layout options, each holding one table whose header row is exactly | Rank | Option | Cost | Risk | Evidence | and one paragraph saying why rank 1 wins, a section Splitting state.rs, a section Test strategy, and a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected | . Use no pipe character inside any cell.
- Started: 2026-12-02T22:32:40.633Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-pi-1796250711087-ks73d0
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
| 1 | RQ1 component inventory of the bots-tui crate | component-inventory | 0.95 | 17 | complete |
| 2 | RQ2 how others organise styling, components, galleries and folders | prior-art | 0.95 | 16 | complete |
| 3 | RQ3 what ratatui 0.30 and the existing dependencies give without a new dependency | platform-capability | 0.95 | 14 | complete |
| 4 | RQ4 ranked styling options against the theme ownership and the environment rules | styling-options | 0.85 | 12 | complete |
| 5 | RQ5 component library and gallery, RQ6 folder layout and module graph | component-library-and-layout | 0.80 | 14 | complete |

- iterationsCompleted: 5
- keyFindings: 73
- openQuestions: 0
- resolvedQuestions: 6

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 6/6
- [x] RQ1 component inventory: every visual part the bots-tui crate draws with its drawing function, file and line, inputs, states and every style decision with its file and line
- [x] RQ2 how others organise styling, components, galleries and folders: context repos with a terminal part and outside projects such as Textual TCSS, Lip Gloss, Bubbles, ratatui templates, helix, gitui, yazi, zellij, lazygit
- [x] RQ3 what ratatui 0.30 and the crate's existing dependencies give without a new dependency for style patching, widgets, symbol sets and buffer assertions
- [x] RQ4 ranked styling options with cost, risk and crate needs, weighed against the state-root rule, child 020.005 theme ownership and NO_COLOR, --ascii, TERM=dumb and colour tiers
- [x] RQ5 ranked component library and gallery options that draw every component in every state from fixtures into PNG captures, plus a component reference document
- [x] RQ6 ranked layout and module-graph options with an enforced import direction, a split plan for state.rs, keys.rs, view/panes.rs and cli.rs, and the tests that prove no drawn byte or key changes

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ███████████▇▆▅▄▃▂▂▁▁
- score sparkline: ███████████▇▆▅▄▃▂▂▁▁
- Last 3 ratios: 0.95 -> 0.85 -> 0.80
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.80
- coverageBySources: {"code":19,"code.claude.com":1,"other":95,"raw.githubusercontent.com":9}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Looking for a hidden component layer (a `components/`, `widgets/` or `style/` module): `src/` holds only `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs`, `terminal.rs`, `theme.rs` and `view/`, so the "library of named visual components" the operator asked for does not exist as a module boundary; the nearest thing is the private `Body`/`Pane`/`Geometry`/`Composer` structs inside `view/panes.rs`. (iteration 1)
- Reading `src/state.rs` in full (6400 lines) to find drawing code: the `use crate::` grep and the zero counts for `Style::default`/`render_widget` in every non-view module already prove drawing does not happen there, so a full read would spend the budget without changing the inventory. (iteration 1)
- Treating `theme.rs` as the style registry for widths: the search for width and padding literals returned no hits in `theme.rs`, so the file cannot be the width owner today. (iteration 1)
- `openhuman-tui/src/views/` could not be listed: `render.rs` declares `mod views;` but no `src/views` directory appeared under a shallow listing, so the split inside `views` is UNKNOWN. What is confirmed is the declaration and the two region functions in `render.rs`. (iteration 2)
- Hunting for a terminal part in `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main`, `buzz-main`, `OpenMausBot-main` and `tinychannels-main` beyond the manifest and directory greps: none declares `ratatui` or `ink`, and the topic only asks which of them has a terminal part and where, so a deeper read would cost budget with no answer to change. (iteration 2)
- The theme mechanism for zellij, atuin and television could not be confirmed from the pages fetched: zellij's README only links a configuration page, atuin's README does not mention themes, and television's README shows per-channel `cable/*.toml` config. Those three are UNKNOWN here rather than inferred. (iteration 2)
- Treating GitHub HTML pages as the evidence source: the rendered HTML is mostly navigation; raw `README`/book files carried the mechanism in a few kilobytes, so each claim cites the raw document where one existed. (iteration 2)
- `Style::from_str` does not exist; only `Color` implements `FromStr`. So a style file cannot hand a whole `Style` string to ratatui, but it can hand each colour string to `Color::from_str` and each modifier name to a lookup over the nine `Modifier` flags. (iteration 3)
- Assuming `ratatui` has a `Style` deserializer available by default: the `serde` feature is off and the crate's `Cargo.toml` does not enable it, so the deserialization claim would have been wrong without the feature check. (iteration 3)
- Reading every ratatui widget source: the widget directory listing plus `tabs.rs` and `block.rs` already answer "what exists and what it costs", and reading `list.rs`/`table.rs` would only matter once a component is chosen for them. (iteration 3)
- A CSS-like selector engine with specificity and a cascade: TCSS gets that from a widget DOM with classes and ids, and this crate has no widget tree to select into; the nearest honest equivalent is a component id keyed style table. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md] (iteration 4)
- A per-user file with no app-owned file (rank 4 alone): it cannot be tested through the crate's frame tests without injecting a home path, and it makes the app's own defaults invisible; the evidence from gitui and lazygit shows the pattern works only when the default is complete and the user file is override-only. (iteration 4)
- Absolute colours in the style file as the first version: they break PD-18's Mono-first rule and cannot be verified against the four palettes. (iteration 4)
- Enabling `ratatui/serde` to store `Style` directly: it would deserialize `Style` but still leave the closed-key validation and the Mono-first rule to hand-written code, so it does not remove the loader, only its field mapping. (iteration 4)
- Live reload as a first version: no watcher dependency exists, and a restart already re-reads argv, so the ease it adds does not pay for the failure mode. (iteration 4)
- `insta` as the snapshot library: it is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job without a crate. (iteration 5)
- A component reference generated from the code: the code carries no doc comments per drawn part today, so generation would invent a structure before the components exist; a short hand-written reference that names each element and its states is the smaller first step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:168] (iteration 5)
- A module-privacy enforcement of the import direction was tested against Rust semantics and rejected: sibling modules in one crate can name each other through `crate::`, so privacy cannot express "state may not import components"; only `pub(in crate::…)` re-export tricks could, at the cost of contorting the tree for the compiler's benefit rather than the reader's. (iteration 5)
- A storybook-style web gallery: it needs a browser, a server and a templating layer, and Orca's fixture explorer is a web app; the terminal equivalent is a binary that draws into a terminal or a buffer, which `TestBackend` already gives. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1] (iteration 5)
- A workspace split into `bots-tui-core` and `bots-tui-view`: it changes the manifest and the build for a layering rule that a source-reading test can enforce for free. (iteration 5)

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
