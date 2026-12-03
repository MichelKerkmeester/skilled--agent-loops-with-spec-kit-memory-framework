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
- Started: 2026-12-02T22:31:50.000Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-vibe-1796250711087-ks73d0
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
| 1 | RQ1: the app's full component inventory, style-decision sites outside theme.rs, and the module import graph | architecture | 1.00 | 16 | complete |
| 2 | RQ2: how the context repos and the named outside projects organise styling, named components, component galleries and folder layout | architecture | 1.00 | 18 | complete |
| 3 | RQ3: what ratatui 0.30 plus std and the crate's existing dependencies already give, with no new dependency | architecture | 1.00 | 16 | complete |
| 4 | RQ4 and RQ5: ranked styling options and ranked component-library and gallery options, weighed against the frozen PD-4 PD-5 PD-18 rows, the state-root owner-only rule and the 008 capture harness | architecture | 0.85 | 16 | complete |
| 5 | RQ6: folder layout, module graph, the import allow-list, the four file splits and the test strategy that proves no drawn byte and no key changed | architecture | 0.90 | 16 | complete |

- iterationsCompleted: 5
- keyFindings: 82
- openQuestions: 0
- resolvedQuestions: 6

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 6/6
- [x] What is the app's full component inventory, with the draw site, inputs, states and every style decision located by file and line, and which modules import which today
- [x] How do the context repos and the named outside projects organise styling, named components, component galleries and folder layout, and which of them has a terminal part
- [x] What does ratatui 0.30 plus std and the crate's existing dependencies already give for style patching, symbol sets, widgets and buffer assertions, with no new dependency
- [x] Which styling option ranks first once cost, risk, the state-root owner-only rule, 020.005 TX-17 palettes and the NO_COLOR, --ascii, TERM=dumb and colour-tier constraints are weighed
- [x] Which component-library and gallery option ranks first once cost, risk and test strategy are weighed against the 008 capture harness
- [x] Which folder layout and module graph ranks first, how the four large files split, and which tests prove no drawn byte and no key changed

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ██████████▇▆▄▃▁▁▂▂▃▃
- score sparkline: ██████████▇▆▄▃▁▁▂▂▃▃
- Last 3 ratios: 1.00 -> 0.85 -> 0.90
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.90
- coverageBySources: {"code":126,"docs.claude.com":1,"github.com":7,"ratatui.rs":2,"textual.textualize.io":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Looking for a single layout-constant module: the 13 named constants are spread over five modules, so there is no one place to extend. (iteration 1)
- Looking for an existing component abstraction to extend: there is none. No trait, no `Component` type, no registry, no builder. Any component library is new construction, not a refactor of an existing seam. (iteration 1)
- Reading whole source files with `cat` to build the inventory: the files are up to 6400 lines and the output was truncated twice, so the inventory was built from `grep -n` line maps plus targeted `sed` ranges instead. This worked and is the approach later iterations should reuse. (iteration 1)
- Treating `theme.rs` as the style home: it holds colours and glyphs only, so a "move the style numbers into theme.rs" framing would have missed 46 decision sites in seven other files. (iteration 1)
- `https://docs.claude.com/en/docs/claude-code/settings` yields no theme text, so Claude Code's theme settings are UNKNOWN. (iteration 2)
- `https://raw.githubusercontent.com/gitui-org/gitui/master/assets/theme.ron` and two other guessed paths all return 404, so gitui's theme file path is UNKNOWN from a plain fetch. (iteration 2)
- `https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/themes/default.yaml` returns 404, so zellij's theme asset path is UNKNOWN from a plain fetch. (iteration 2)
- Fetching `https://ratatui.rs/recipes/layout/styling/` and `https://ratatui.rs/concepts/style/`: both return 404, so the styling vocabulary was taken from `docs.rs/ratatui/0.30.0` and the concept pages that do resolve. (iteration 2)
- Reading `orca-main`'s `components.json` as a terminal component registry: it is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components. (iteration 2)
- Treating the six context repos without `ratatui`/`crossterm` as terminal references: they declare neither dependency, so they cannot show a terminal styling pattern. (iteration 2)
- `ratatui::style::Style` has no string parser, so a "CSS-like text file parsed by ratatui" option does not exist. Any text format needs the crate's own parser. (iteration 3)
- `symbols` does not carry the crate's own state markers (`·`, `✓`, `✗`, `!`, `–`, `○`, `↻`, `?`), so the `GLYPHS` table at `src/theme.rs:55` cannot be replaced by a ratatui constant. (iteration 3)
- Reading `ratatui-0.30.2/src/style/` directly: the directory does not exist, because 0.30 split `style` into `ratatui-core`. The first two greps failed on that path before the facade re-export at `src/lib.rs:517` explained where the module lives. (iteration 3)
- Relying on `Color`'s serde impls for a JSON style file: they are behind a non-default `serde` feature, so using them would mean changing the crate's feature set, which the hard limits forbid. (iteration 3)
- Using `Style::from_str` or `Modifier::from_str`: neither impl exists, so a style file cannot lean on ratatui to parse its structure. (iteration 3)
- A `Component` trait with event handlers: it moves key handling into components, which is 020.001's surface and breaks B2. (iteration 4)
- A CSS-like text format parsed by ratatui: `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser. (iteration 4)
- A gallery binary or a `--gallery` product flag: both produce the same output as a test-based gallery with strictly more surface. (iteration 4)
- A per-user override file: the state root is owner-only, so the second file has no distinct user and fails B8. (iteration 4)
- Live reload: no present user, and with no new dependency it needs a poll loop plus a reload path through `State`. (iteration 4)
- Looking for a ratatui-provided component registry or gallery: there is none. The Component Architecture page describes a pattern, not a shipped type. (iteration 4)
- Looking for a ratatui-provided style-file parser: there is none. `Color::from_str` is the only string parser in the style module. (iteration 4)
- A new test type for the restructure: the frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user. (iteration 5)
- Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle: it is seven call sites in `state` against one definition, so moving the definition is the smaller change. (iteration 5)
- Looking for a `pub use` facade that already hides the module layout: `src/lib.rs` declares the ten modules directly with no re-export layer, so a folder split does change those ten lines. (iteration 5)
- Looking for an existing module-boundary check in the crate: there is none. `tests/` holds behaviour tests only, so the allow-list test is new construction. (iteration 5)
- Moving `Tab` into `keys`: `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type. (iteration 5)
- Splitting `src/state.rs` by line count alone: the file's own five-section banners already mark the seams, and a line-count cut would split a function. (iteration 5)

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
