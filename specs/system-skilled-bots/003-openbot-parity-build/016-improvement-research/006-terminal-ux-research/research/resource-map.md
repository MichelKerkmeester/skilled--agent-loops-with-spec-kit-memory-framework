---
title: "Resource Map — Research how to bring the skilled bots terminal app, the bots-tui crate that the bots ui verb opens, closer in UI and UX to the terminal UI of Claude Code and to the best terminal UIs in the context repos and online, and rank the changes. Start from what is built today, not from what was planned. Our side is the crate at .skilled/crates/bots-tui with its src, tests, design and README.md, the approved interaction spec and key map at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md and design/key-map.md, which of their rows the 018 build children 001-trust-gates, 003-screen-fixes, 009-screen-commands and 013-grants-and-skills under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build already built, read from each child's implementation-summary.md, the reference .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md and the terminal app section of .skilled/skills/system-skilled-bots/USER-GUIDE.md. For Claude Code, find what still differs after that work: the prompt box and multiline input, the slash menu and its filtering, the question-mark help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, colour themes, no-colour and narrow-terminal behaviour, scrollback, history and search, notifications, startup time and resize behaviour. Use public sources only and give a URL for every web claim. The context repos under specs/system-skilled-bots/context are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. Find every terminal or text UI each one ships and what it does better than ours, cite each claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and when a repo ships none say so with the evidence that shows it. Online, study the best-regarded open-source terminal UIs, for example Codex CLI, opencode, crush, gemini-cli, aider, lazygit, gitui, k9s, btop, yazi, helix, zellij and ratatui or Textual showcase apps, and for each pattern worth taking give the URL, the licence and how it maps to a ratatui crate. Cite every claim about our code as [SOURCE: path:line] with a path under .skilled. Change no product file. Mirror interaction patterns only and copy no Anthropic branding, logos or wording. Code or text may be lifted only from an MIT or Apache-2.0 source, with its notice. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md give a section TUI Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence | with one row per context repo named above, each row starting with the repo name, and one row per online terminal UI studied. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids TX-01 upward in rank order of value to the operator against effort, Value as High, Medium or Low, Cost as S, M or L for the effort, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Claude Code, the context repo or the online terminal UI and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, where none means no code or text is lifted, then Files: and the files the change touches, then its first acceptance check, and a row whose key map changes names the keys in its Target. End research.md with a section Top 15 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 15, each naming one TX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 75
- **By category**: READMEs=2, Documents=29, Commands=0, Agents=0, Skills=2, Specs=33, Scripts=0, Tests=0, Config=1, Meta=8
- **Missing on disk**: 17
- **Scope**: research convergence output for 006-terminal-ux-research
- **Generated**: 2026-12-01T23:40:31.091Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 1. READMEs

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/README.md | Cited | OK | Citations=6; Iterations=6 |
| .skilled/crates/bots-tui/src/README.md | Cited | OK | Citations=1; Iterations=1 |

---

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/src/app.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/crates/bots-tui/src/event.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/keys.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/lib.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/model.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/state.rs | Cited | OK | Citations=7; Iterations=7 |
| .skilled/crates/bots-tui/src/terminal.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/theme.rs | Cited | OK | Citations=5; Iterations=5 |
| .skilled/crates/bots-tui/src/view/footer.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/mod.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/crates/bots-tui/src/view/overlay.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/crates/bots-tui/src/view/panes.rs | Cited | OK | Citations=6; Iterations=6 |
| sources/claude-code-im.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/claude-code-slash.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/claude-code-status.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-aider-gh.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-aider.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-btop.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-codex.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-crush.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-gemini-cli.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-gitui.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-helix.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-k9s.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-lazygit.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-opencode-tui.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-ratatui.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-yazi.txt | Cited | MISSING | Citations=1; Iterations=1 |
| sources/online-zellij.txt | Cited | MISSING | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/implementation-summary.md | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/help_tree.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/desktop/src-tauri/crates/buzz-terminal/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/hermes_muse/entry.py | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/README.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/package.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/scripts/setup-learning.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/package.json | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/companion/package.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/cli-prompts.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/package.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/packages/core/src/node/terminal-server.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/Cargo.toml | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/tinychannels-main/README.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/pyproject.toml | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/ui/spinner.py | Cited | OK | Citations=2; Iterations=2 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/Cargo.toml | Cited | OK | Citations=3; Iterations=3 |

---

## 10. Meta

> Repository-wide governance artifacts such as `AGENTS.md`, `CLAUDE.md`, `LICENSE`, and root `README.md`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/context/buzz-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/LICENSE | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/context/OpenMausBot-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/LICENSE | Cited | OK | Citations=1; Iterations=1 |

---

---

## Lineage Delta Sources

| Lineage | Delta |
|---------|-------|
| opus | lineages/opus/deltas/iter-001.jsonl |
| opus | lineages/opus/deltas/iter-002.jsonl |
| opus | lineages/opus/deltas/iter-003.jsonl |
| opus | lineages/opus/deltas/iter-004.jsonl |
| opus | lineages/opus/deltas/iter-005.jsonl |
| vibe | lineages/vibe/deltas/iter-001.jsonl |
| vibe | lineages/vibe/deltas/iter-002.jsonl |
| vibe | lineages/vibe/deltas/iter-003.jsonl |
| vibe | lineages/vibe/deltas/iter-004.jsonl |
| vibe | lineages/vibe/deltas/iter-005.jsonl |
| vibe | lineages/vibe/deltas/iter-006.jsonl |
| vibe | lineages/vibe/deltas/iter-007.jsonl |
| vibe | lineages/vibe/deltas/iter-008.jsonl |
| vibe | lineages/vibe/deltas/iter-009.jsonl |
| vibe | lineages/vibe/deltas/iter-010.jsonl |
