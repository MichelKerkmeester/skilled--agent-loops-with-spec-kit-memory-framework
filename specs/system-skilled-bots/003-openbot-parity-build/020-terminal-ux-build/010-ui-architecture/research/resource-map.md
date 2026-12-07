---
title: "Resource Map — Research how to make the bots-ui terminal app (the Rust ratatui 0.30 crate at .skilled/crates/bots-tui) as easy to style as a web page with CSS, how to give it a proper library of named visual components with a gallery, and how to give it clear file names, folders and one direction of dependency between state, logic and drawing. The operator's words are: we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app. If html / css is not literally relevant still create dedicated phase that researches and optimizes that as much as possible also really clear file names, folder structure and component / logic architecture. There is no HTML or CSS in the app, so the same ease is what counts. Answer six questions. RQ1: the app's full component inventory. Read every file of .skilled/crates/bots-tui/src (lib.rs, main.rs, app.rs, event.rs, keys.rs, state.rs, model.rs, data.rs, cli.rs, terminal.rs, theme.rs and view/mod.rs, header.rs, tabs.rs, banner.rs, footer.rs, panes.rs, overlay.rs), its README.md, src/README.md, src/view/README.md and design documents, and the tests folder. List every visual part that is drawn (tabs, sidebar row, tile, status mark, list row, section heading, detail block, chat turn, composer, approval panel, command menu, toast, footer hint, empty state, banner and everything else you find), with the function and file and line where it is drawn today, its inputs, its states and every style decision (colour, weight, reverse, glyph, border, padding, width, truncation) with the file and line of each decision. A part that the app does not draw today is said to be absent. Also count where a style or layout number is decided outside theme.rs, and say which modules import which (state.rs, keys.rs and view import each other how, with lines). RQ2: how others organise styling, components, galleries and folders. Read in specs/system-skilled-bots/context (read only): openhuman-main/crates/openhuman-tui (a ratatui app), orca-main (docs/STYLEGUIDE.md, docs/styleguide, docs/reference/plugin-theme-tokens.md, components.json, src/renderer), OpenBot-main, OpenGhost-main, turnstone-main, hermes-muse-main, rakazo-main, buzz-main, OpenMausBot-main and tinychannels-main, and say which of them has a terminal part and where. Then online: Claude Code (only what is public about its interface and its theme and output-style settings), Textual and its TCSS, Ink, Lip Gloss and Bubbles, ratatui's own widget, component and theme guidance and its template repositories, helix, gitui, yazi, zellij, lazygit, bottom, atuin, television, and any storybook or gallery for terminal components (tui-scrollview, ratatui examples, textual dev console, Charm VHS, insta snapshots). RQ3: what carries over to ratatui 0.30 with no new dependency (the crate's Cargo.toml dependencies are fixed, the ratatui 0.30.2 source is under ~/.cargo/registry/src). Look at what ratatui and std already offer for style patching, Stylize, Style and Modifier, Block, symbol sets, Widget and StatefulWidget, TestBackend and Buffer assertions, and at which of the crate's existing dependencies already parse something (for a style file without a new parser). RQ4: ranked options for styling, each with cost, risk and what it needs from the crate: tokens in Rust only, a small style file the app reads, a per-user override file, live reload, per-component style blocks, and any combination you find better. Weigh each against the state-root rule that a file the app owns there is owner only, against child 020.005 whose TX-17 owns --theme and the four palettes system, dark, light and mono (specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md and the PD-4, PD-5 and PD-18 rows of the 020 spec.md), and against NO_COLOR, --ascii, TERM=dumb and the 16, 256 and truecolor tiers. RQ5: ranked options for the component library and a gallery that draws every component in every state from fixtures, with PNG captures in the skill folder (.skilled/skills/system-skilled-bots/assets/screenshots/components/), and a short component reference document, each with cost, risk and test strategy. Read specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures for the existing capture harness. RQ6: ranked options for the folder layout and the module graph (for example src/components, src/style, src/screens, src/state, though another layout may be better), what each module may import, a check that fails when a module breaks it, how to split src/state.rs (6400 lines), src/keys.rs (2264), src/view/panes.rs (2051) and src/cli.rs (1497) with their risks, how the files move without changing a drawn byte or a key, and which tests prove that (tests, the frame tests and pty tests of the crate, and the captured frames of child 008). Hard limits: no new dependency in Cargo.toml, no drawn byte and no key may change in the restructure, the new look belongs to 020.009 and the keys to 020.001, no option, trait or layer without a user that exists today, no Anthropic or Orca branding is copied, and nothing lets a bot start, queue, schedule or answer another bot. The research is read only: write only in your lineage folder, use no sub-agents and no other CLI, change no file under .skilled and copy no code into the crate. Web pages may be read (use curl when no fetch tool exists) and a licence is named for anything quoted or reused. Give every claim about our crate a SOURCE citation of a file and line under .skilled that you opened, every claim about a context repo a SOURCE citation of a file and line under specs/system-skilled-bots/context, and every claim about an outside project a URL that starts with https:// that you fetched. Say UNKNOWN where you could not check. In research.md give, in this order: a section Component inventory holding one table whose header row is exactly | Component | Drawn at | Inputs | States | Style decisions and where they sit | , a section Module imports today, a section How others do it holding one table whose header row is exactly | Project | Licence | Styling | Components and gallery | Folders | Evidence | , a section What ratatui 0.30 gives without a dependency, three sections Styling options, Component library options and Layout options, each holding one table whose header row is exactly | Rank | Option | Cost | Risk | Evidence | and one paragraph saying why rank 1 wins, a section Splitting state.rs, a section Test strategy, and a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected | . Use no pipe character inside any cell."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 76
- **By category**: READMEs=6, Documents=32, Commands=0, Agents=0, Skills=2, Specs=25, Scripts=0, Tests=7, Config=3, Meta=1
- **Missing on disk**: 0
- **Scope**: research convergence output for 010-ui-architecture
- **Generated**: 2026-12-02T22:49:35.315Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 1. READMEs

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/design/README.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/README.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/README.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/README.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/tests/fixtures/payloads/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/README.md | Cited | OK | Citations=1; Iterations=1 |

---

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/src/app.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/cli.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/event.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/keys.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/lib.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/main.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/model.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/state.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/theme.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/view/banner.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/view/footer.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/view/header.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/view/mod.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/view/overlay.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/panes.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/view/tabs.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/prelude.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs | Cited | OK | Citations=3; Iterations=3 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/buffer/buffer.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/layout/constraint.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/layout/layout.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/stylize.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/block.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/border.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs | Cited | OK | Citations=3; Iterations=3 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/block.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/scrollbar.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/tabs.rs | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/inventory.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/fanout-research-topic.txt | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/package.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/approval-card.js | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/components.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/config/scripts/component-fixtures/fixtures-shot.mjs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/package.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/index.html | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-registry.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/pyproject.toml | Cited | OK | Citations=1; Iterations=1 |

---

## 8. Tests

> Test files, fixtures, and snapshots. Tests take precedence over `Scripts`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/tests/chat/snapshot.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/common/frames.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/end_to_end.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/panes/snapshot.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/panes/support.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/pty_smoke.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/render_keys.rs | Cited | OK | Citations=1; Iterations=1 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/Cargo.toml | Cited | OK | Citations=4; Iterations=4 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |

---

## 10. Meta

> Repository-wide governance artifacts such as `AGENTS.md`, `CLAUDE.md`, `LICENSE`, and root `README.md`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/context/orca-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |

---

---

## Lineage Delta Sources

| Lineage | Delta |
|---------|-------|
| pi | lineages/pi/deltas/iter-001.jsonl |
| pi | lineages/pi/deltas/iter-002.jsonl |
| pi | lineages/pi/deltas/iter-003.jsonl |
| pi | lineages/pi/deltas/iter-004.jsonl |
| pi | lineages/pi/deltas/iter-005.jsonl |
| vibe | lineages/vibe/deltas/iter-001.jsonl |
| vibe | lineages/vibe/deltas/iter-002.jsonl |
| vibe | lineages/vibe/deltas/iter-003.jsonl |
| vibe | lineages/vibe/deltas/iter-004.jsonl |
| vibe | lineages/vibe/deltas/iter-005.jsonl |
