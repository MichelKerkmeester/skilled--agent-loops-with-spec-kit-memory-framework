---
title: "Resource Map — Review every current design surface of the skilled bots terminal app and research how to bring its UI and UX as close as possible to Claude Code's terminal UI, mirroring its interaction patterns. Read three sources. First, our screen as built: the bots-tui crate at .skilled/crates/bots-tui, its src and tests folders, design/mockups.md, design/chat-mockups.md and README.md. Second, our screen as designed and planned: the packet design docs under specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen and specs/system-skilled-bots/003-openbot-parity-build/010-conversations, .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md, section 6 THE TERMINAL APP of .skilled/skills/system-skilled-bots/USER-GUIDE.md, and the planned screen children of phase 018 in sections 2.1, 2.3, 2.9 and 2.13 of /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md, read only. Those 018 children are planned and not built: 001 trust gates wraps and scrolls the approval overlay and adds no key, 003 screen fixes adds no key, 009 screen commands plans a key-map delta for /, r, j, k, ? and Enter on Activity and Routines that is not yet approved, and 013 grants and skills adds a standing-grant overlay key only if the operator says yes to grants. Today's approved key map is specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md together with specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md, and that pair is the baseline for every key-map judgement. Third, Claude Code's terminal UI from its public docs and other public material, with a URL for every web claim. Cover its interaction model: permission and AskUserQuestion prompts with a numbered option list, a cursor moved by the arrow keys, Enter to pick, a number key to pick directly, Esc to cancel and a free-text other answer, where options of the yes and do not ask again kind map to our standing grants. The bordered prompt box at the bottom with multiline input. Slash commands with a filtering menu, and ? for the shortcuts help. Esc to interrupt, Ctrl+C twice to exit and the history keys. The status line, spinners and progress text, the transcript and the tool-call rendering, colours and themes, and how it behaves in a narrow terminal or one without colour. Cite every product claim as [SOURCE: path:line]. Change no product file. Do not copy Anthropic branding, logos or wording verbatim, and mirror the interaction patterns only. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids UI-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Claude Code: and then holds Ours: and Target: in that order, naming the Claude Code pattern, our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled/crates/bots-tui for our current behaviour and at least one https URL for the Claude Code pattern. Every Plan seed cell starts with 018 child: followed by exactly one of 001, 003, 009, 013 or new crate task and a full stop, then Key map: followed by changes or unchanged against today's approved key map and a full stop, then the phase scope, the files it touches and its first acceptance check."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 25
- **By category**: READMEs=1, Documents=18, Commands=0, Agents=0, Skills=1, Specs=4, Scripts=1, Tests=0, Config=0, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 004-claude-code-ui-parity
- **Generated**: 2026-11-29T21:49:12.831Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 1. READMEs

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/README.md | Cited | OK | Citations=1; Iterations=1 |

---

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/design/chat-mockups.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/app.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/cli.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/event.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/keys.rs | Cited | OK | Citations=6; Iterations=6 |
| .skilled/crates/bots-tui/src/lib.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/model.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/crates/bots-tui/src/state.rs | Cited | OK | Citations=7; Iterations=7 |
| .skilled/crates/bots-tui/src/terminal.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/theme.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/banner.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/footer.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/view/header.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/view/mod.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/view/overlay.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/crates/bots-tui/src/view/panes.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/crates/bots-tui/src/view/tabs.rs | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md | Cited | OK | Citations=5; Iterations=5 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md | Cited | OK | Citations=4; Iterations=4 |
| specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md | Cited | OK | Citations=4; Iterations=4 |
| specs/system-skilled-bots/003-openbot-parity-build/010-conversations/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=2; Iterations=2 |

---
