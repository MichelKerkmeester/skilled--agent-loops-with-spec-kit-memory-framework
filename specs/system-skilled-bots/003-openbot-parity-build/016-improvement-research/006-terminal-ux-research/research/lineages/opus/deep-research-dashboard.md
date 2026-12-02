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
- Topic: Research how to bring the skilled bots terminal app, the bots-tui crate that the bots ui verb opens, closer in UI and UX to the terminal UI of Claude Code and to the best terminal UIs in the context repos and online, and rank the changes. Start from what is built today, not from what was planned. Our side is the crate at .skilled/crates/bots-tui with its src, tests, design and README.md, the approved interaction spec and key map at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md and design/key-map.md, which of their rows the 018 build children 001-trust-gates, 003-screen-fixes, 009-screen-commands and 013-grants-and-skills under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build already built, read from each child's implementation-summary.md, the reference .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md and the terminal app section of .skilled/skills/system-skilled-bots/USER-GUIDE.md. For Claude Code, find what still differs after that work: the prompt box and multiline input, the slash menu and its filtering, the question-mark help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, colour themes, no-colour and narrow-terminal behaviour, scrollback, history and search, notifications, startup time and resize behaviour. Use public sources only and give a URL for every web claim. The context repos under specs/system-skilled-bots/context are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. Find every terminal or text UI each one ships and what it does better than ours, cite each claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and when a repo ships none say so with the evidence that shows it. Online, study the best-regarded open-source terminal UIs, for example Codex CLI, opencode, crush, gemini-cli, aider, lazygit, gitui, k9s, btop, yazi, helix, zellij and ratatui or Textual showcase apps, and for each pattern worth taking give the URL, the licence and how it maps to a ratatui crate. Cite every claim about our code as [SOURCE: path:line] with a path under .skilled. Change no product file. Mirror interaction patterns only and copy no Anthropic branding, logos or wording. Code or text may be lifted only from an MIT or Apache-2.0 source, with its notice. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md give a section TUI Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence | with one row per context repo named above, each row starting with the repo name, and one row per online terminal UI studied. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids TX-01 upward in rank order of value to the operator against effort, Value as High, Medium or Low, Cost as S, M or L for the effort, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Claude Code, the context repo or the online terminal UI and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, where none means no code or text is lifted, then Files: and the files the change touches, then its first acceptance check, and a row whose key map changes names the keys in its Target. End research.md with a section Top 15 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 15, each naming one TX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |.
- Started: 2026-12-01T23:12:01.195Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: fanout-opus-1796166678565-33euwm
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
| 1 | Frontier node F-1-002 (depth 1, scope web search on the public Claude Code documentation and changelog): From public sources only, how does the Claude Code terminal UI handle the prompt box and multiline input, the slash menu and filtering, help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, themes, no-colour and narrow terminals, scrollback, history and search, notifications, startup and resize, and which of these still differ from bots-tui after the 004 work, with a URL for every claim? | claude-code | 0.83 | 18 | complete |
| 2 | Frontier node F-1-004 (depth 1, scope web search on the Codex CLI, opencode, crush, gemini-cli and aider repositories and docs): Which interaction patterns of the open-source agent terminal UIs Codex CLI, opencode, crush, gemini-cli and aider are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate? | agent-tuis | 0.82 | 14 | complete |
| 3 | Frontier node F-1-006 (depth 1, scope web search on the lazygit, gitui, k9s, btop, yazi, helix and zellij repositories and the ratatui and Textual showcases): Which navigation, discoverability, help, theming, layout, scrollback and resize patterns of lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcase apps are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate? | non-agent-tuis | 0.73 | 13 | complete |
| 4 | Context repo survey: every terminal or text UI the nine context repos ship, what each does better than bots-tui, and the evidence for each repo that ships none | context-repos | 0.67 | 15 | complete |
| 5 | Ranking: turn the gaps of iterations 1 to 4 into a ranked list against operator value and effort, re-check each current-behaviour citation and the topic guards | ranking | 0.45 | 10 | insight |

- iterationsCompleted: 5
- keyFindings: 70
- openQuestions: 0
- resolvedQuestions: 3

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 3/3
- [x] From public sources only, how does the Claude Code terminal UI handle the prompt box and multiline input, the slash menu and filtering, help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, themes, no-colour and narrow terminals, scrollback, history and search, notifications, startup and resize, and which of these still differ from bots-tui after the 004 work, with a URL for every claim?
- [x] Which interaction patterns of the open-source agent terminal UIs Codex CLI, opencode, crush, gemini-cli and aider are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate?
- [x] Which navigation, discoverability, help, theming, layout, scrollback and resize patterns of lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcase apps are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ██████▇▇▇▆▆▆▆▅▅▄▄▃▂▁
- score sparkline: ██████▇▇▇▆▆▆▆▅▅▄▄▃▂▁
- Last 3 ratios: 0.73 -> 0.67 -> 0.45
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.45
- coverageBySources: {"aider.chat":2,"code.claude.com":6,"crates.io":1,"github.com":13,"opencode.ai":1,"other":31,"raw.githubusercontent.com":11,"zellij.dev":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A user status-line command and a keybinding file: both need bots-ui to run or read a person's file, against the crate's "opens no state file" rule. (iteration 1)
- None this iteration. (iteration 1)
- GitHub code search needs authentication; module listings and raw files were read instead. (iteration 2)
- Lifting code from crush: FSL-1.1-MIT is not MIT or Apache-2.0 today. (iteration 2)
- Lifting code from opencode, gemini-cli or aider into Rust: licences allow it but the languages differ, so only the patterns carry. (iteration 2)
- Fuzzy subsequence matching in the command menu: reopens the UI-17 typo rule. (iteration 3)
- Lifting code from helix (MPL-2.0) or throbber-widgets-tui (Zlib). (iteration 3)
- Skin or theme files read from a config directory, as k9s and btop do: the crate reads no state file of its own. (iteration 3)
- Textual's `guide/themes.md` path does not exist; the themes page is `guide/design.md`. (iteration 3)
- buzz's emulator fences and damage tracking: ratatui diffs frames already and our screen masks control characters. (iteration 4)
- Lifting from openhuman-tui or tinychannels: GPL-3.0. (iteration 4)
- Manifest search alone missed turnstone, whose TUI uses only the standard library readline; the source-marker search found it. (iteration 4)
- rakazo's per-bot PTY terminal: frozen decision, no browser computer per bot. (iteration 4)
- Diff rendering, status-line commands, keybinding and theme files, persistent history files, fuzzy menu matching, shell mode, permission-mode cycling and turn steering, for the reasons in finding 7 and 8. (iteration 5)
- None. (iteration 5)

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
<!-- ANCHOR:frontier -->
## 6B. FRONTIER
- Frontier size: 3 nodes (0 open, 0 active, 3 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 0
- Budget depth1: 3 of 2.5 iterations spent
- Budget depth2: 0 of 1.75 iterations spent
- Budget depth3: 0 of 2.5 iterations spent

<!-- /ANCHOR:frontier -->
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
