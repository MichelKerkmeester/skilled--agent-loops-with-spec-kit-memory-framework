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
- Started: 2026-12-01T23:12:37.905Z
- Status: COMPLETE
- Iteration: 10 of 10
- Session ID: fanout-vibe-1796166678565-33euwm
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
| 1 | Frontier node F-1-001 (depth 1, scope .skilled/crates/bots-tui (src, tests, design, README.md), specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design, specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build (001-trust-gates, 003-screen-fixes, 009-screen-commands, 013-grants-and-skills), .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md, .skilled/skills/system-skilled-bots/USER-GUIDE.md): As built today, what does the bots-tui terminal app do for the prompt box and multiline input, the slash menu and its filtering, the question-mark help, approval prompts, the status line, spinners, transcript and tool-call rendering, markdown and code blocks, colours and no-colour, narrow terminals, scrollback, history, search, notifications, startup and resize, and which rows of the 004 interaction spec and key map did 018 children 001, 003, 009 and 013 build and which are still open? | as-built-inventory | 1.00 | 13 | complete |
| 2 | Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, specs/system-skilled-bots/context/OpenGhost-main, specs/system-skilled-bots/context/openhuman-main, specs/system-skilled-bots/context/buzz-main, specs/system-skilled-bots/context/hermes-muse-main): Which terminal or text UIs do OpenBot-main, OpenGhost-main, openhuman-main, buzz-main and hermes-muse-main ship, what does each do better than bots-tui, and which of them ship none? | context-repos | 1.00 | 11 | complete |
| 3 | Frontier node F-1-005 (depth 1, scope specs/system-skilled-bots/context/OpenMausBot-main, specs/system-skilled-bots/context/rakazo-main, specs/system-skilled-bots/context/tinychannels-main, specs/system-skilled-bots/context/turnstone-main): Which terminal or text UIs do OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main ship, what does each do better than bots-tui, and which of them ship none? | context-repos | 1.00 | 9 | complete |
| 4 | Frontier node F-1-001 (depth 1): which rows of the 004 interaction spec and key map did 018 children 001, 003, 009 and 013 build and which are still open? | parity-gap | 0.86 | 14 | complete |
| 5 | Claude Code's public documentation for the terminal surfaces the 004 spec mirrors, read to find what Claude Code does that neither the 004 spec nor the crate covers yet. | claude-code-parity | 1.00 | 14 | complete |
| 6 | The best-regarded open-source agent terminal UIs online, read for patterns worth taking and for the licence each pattern carries. | online-tui-survey | 1.00 | 14 | complete |
| 7 | Frontier node F-1-001 (depth 1): the non-agent terminal applications, lazygit, gitui, k9s, btop, yazi, helix and zellij, and ratatui, read for the layout, search, help and configuration patterns each is known for. | online-tui-survey | 1.00 | 14 | complete |
| 8 | Frontier node F-2-006 (depth 2): what does the chat transcript renderer do with a bot reply that carries markdown, a fenced code block or a diff, and where in panes.rs is each transcript line styled? | transcript-rendering | 1.00 | 16 | complete |
| 9 | Frontier node F-1-001 (depth 1): what the crate does for colours and no-colour, narrow terminals, resize, startup, notifications, scrollback, history and search, read against what the surveyed terminal UIs do. | terminal-behaviour | 1.00 | 17 | complete |
| 10 | The ranking pass: order the collected opportunities by value to the operator against effort, fix each row's licence and key-map consequence, and record the patterns that were considered and rejected. | ranking | 0.67 | 15 | insight |

- iterationsCompleted: 10
- keyFindings: 137
- openQuestions: 2
- resolvedQuestions: 3

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 3/5
- [x] As built today, what does the bots-tui terminal app do for the prompt box and multiline input, the slash menu and its filtering, the question-mark help, approval prompts, the status line, spinners, transcript and tool-call rendering, markdown and code blocks, colours and no-colour, narrow terminals, scrollback, history, search, notifications, startup and resize, and which rows of the 004 interaction spec and key map did 018 children 001, 003, 009 and 013 build and which are still open?
- [x] Which terminal or text UIs do OpenBot-main, OpenGhost-main, openhuman-main, buzz-main and hermes-muse-main ship, what does each do better than bots-tui, and which of them ship none?
- [x] Which terminal or text UIs do OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main ship, what does each do better than bots-tui, and which of them ship none?
- [ ] What does the chat transcript renderer do with a bot reply that carries markdown, a fenced code block or a diff, and where in panes.rs is each transcript line styled? [frontier]
- [ ] Which of the 004 interaction spec UI-01 to UI-32 rows are still unbuilt after 018 children 001, 003 and 009, and which of them does the unbuilt 013 child own? [frontier]

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 2
- [ ] What does the chat transcript renderer do with a bot reply that carries markdown, a fenced code block or a diff, and where in panes.rs is each transcript line styled?
- [ ] Which of the 004 interaction spec UI-01 to UI-32 rows are still unbuilt after 018 children 001, 003 and 009, and which of them does the unbuilt 013 child own?

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █████▇▅▆▇█████████▄▁
- score sparkline: █████▇▅▆▇█████████▄▁
- Last 3 ratios: 1.00 -> 1.00 -> 0.67
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.67
- coverageBySources: {"aider.chat":1,"code":79,"docs.claude.com":3,"github.com":11,"opencode.ai":1,"other":19,"ratatui.rs":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Reading the 004 interaction spec's UI rows as a build record. The spec is the approved target, not evidence of what exists; only the crate source and the 018 implementation summaries separate built from open, so the spec was used only to name the rows. (iteration 1)
- Searching `src/` for markdown, diff, code-block, syntax-highlight, spinner, search and notification terms returns only chat draft history and the alternate-screen comment, which confirms absence rather than a hidden implementation. No further grep on those terms is worth an iteration. (iteration 1)
- Treating the crate README's key table as the whole truth. The README is a copy of the table's intent; the `Context` enum and the row list in `keys.rs` are the authority, and the README omits the `Help` context's own row set. (iteration 1)
- Grepping for Python and JavaScript TUI frameworks with a `--include=*.py` glob, which the shell rejected as an unmatched pattern; the Rust manifest grep already found both real terminal clients, and the three remaining repos were classified from their manifests instead. (iteration 2)
- Searching `openhuman-tui` for markdown, fenced code block and syntax-highlight rendering returns only the `diff` command, the Markdown export and an unrelated `client_id` comment, so that crate renders no markdown either. A markdown-rendering peer has to come from the online survey, not the context repos. (iteration 2)
- Treating `buzz-cli` as a TUI peer. It is a clap command-line tool with no alternate screen and no key loop, so only its help-tree rendering is a transferable pattern. (iteration 2)
- `tinychannels-main` has no binary target and no TUI dependency in any of its five crate manifests, so no further reading of that repo can yield a terminal pattern. It is settled as shipping none. (iteration 3)
- Counting `turnstone-console` and `turnstone-admin` as separate terminal UIs. They are additional `project.scripts` entry points over the same Python package, and the terminal surface is the one `TerminalUI` in `cli.py`. (iteration 3)
- Counting the `openmausbot-companion` bin as a text UI. It is a server process with no drawing code, so it is recorded as a sidecar rather than a UI. (iteration 3)
- Reading the 018 children's `tasks.md` status markers as the built/open signal. The crate source is the authority, and the spec's child column plus a string grep settles each row faster than 32 task lists. (iteration 4)
- The 004 spec's section 7 is the only place the per-row child assignment exists; the key map carries keys rather than UI rows, so no second source can cross-check the assignment. The crate source is the cross-check instead. (iteration 4)
- Treating UI-31 as an open parity gap. The spec defers it explicitly and says no other row waits on it, so counting it as a gap would inflate the opportunity list. (iteration 4)
- Reading the third-party Claude Code cheatsheets that ranked above the official pages in search. The dispatch requires a public source per claim and the official documentation carries the same facts with a stable URL. (iteration 5)
- The slash-commands page now redirects to a skills page and no longer carries a flat command table, so it yields no per-command row to compare. The interactive-mode page's shortcut table is the usable source. (iteration 5)
- Treating every Claude Code key as a parity target. Several bind to surfaces bots-tui does not have and must not grow, such as background subagents, so only the interaction pattern is transferable. (iteration 5)
- Reading opencode's DeepWiki page as a source. It is a generated summary of the repository rather than the project's own documentation, and the official TUI page carries the same facts with a stable URL. (iteration 6)
- Taking opencode's tab model as a target. bots-tui already has four tabs and a second tab layer would duplicate the existing tab bar rather than improve it. (iteration 6)
- The aider documentation landing page carries no licence or UI detail; the repository page had to be fetched separately for both. (iteration 6)
- The Codex CLI repository page lists the TUI directory but not its file contents, so no per-file pattern can be cited from it. Only the paste-burst state machine is citable from the changelog line. (iteration 6)
- Taking btop's mouse support as a target. bots-tui's key map is keyboard-only by design and the 004 spec adds no pointer binding. (iteration 7)
- Taking helix's modal editing as a target. bots-tui's composer is a chat draft, and a modal layer would change every existing key's meaning, which the 004 key map forbids. (iteration 7)
- Taking zellij's WebAssembly plugin system as a target. It is a workspace host, not a single-screen app, and a plugin ABI is far outside a UI parity change. (iteration 7)
- The ratatui site documents its own API rather than a UI pattern, so it yields one composition fact and nothing about interaction. (iteration 7)
- The zellij and btop repository pages spend most of their bytes on GitHub navigation chrome, so only their licence and their headline feature are citable from them. No per-key detail can be taken from those two pages. (iteration 7)
- A full markdown parser as the target. turnstone's line-buffered pass covers headers, emphasis, inline code, fences and lists in one file, and that subset is what a chat reply actually uses. (iteration 8)
- openhuman-tui's diff overlay colours its lines somewhere other than the files grepped here, so the exact colour mapping is not citable from this pass and is left to a later one. (iteration 8)
- Rendering diffs from the model's own text. openhuman-tui's `git diff` route is the stronger pattern because the diff is then the working tree's, not a claim about it. (iteration 8)
- Searching the crate for any tool-call, diff, markdown, syntax or fence concept returns nothing outside the word "highlighted" in picker comments, so the absence is total rather than partial and no partial implementation can be extended. (iteration 8)
- Syntax highlighting as part of this node. It needs a grammar per language, which is a separate dependency decision, so it is recorded as a follow-on rather than folded into the markdown row. (iteration 8)
- A desktop notification as the target. It needs an OSC sequence the terminal may ignore, and the bell already covers the same signal at zero cost. (iteration 9)
- A user-editable skins directory as the target. It needs a file format, a loader and a validation path, which is a larger change than the palette gap justifies; a third and fourth built-in palette covers the same operator need first. (iteration 9)
- Persisting composer history to disk as part of this node. It crosses the crate's read-only-on-the-repo boundary, so it is recorded as a follow-on rather than folded in. (iteration 9)
- Searching `src` for `is_terminal`, `IsTerminal`, `isatty` and `tty` returns one test string in `cli.rs` and no production call, so the absence of a tty check is total rather than a missed branch. (iteration 9)
- The crate has no scrollback of its own beyond the alternate screen, so there is nothing to search for a scrollback implementation; the terminal's own scrollback is what the alternate screen deliberately gives up. (iteration 9)
- A cost estimate in hours. The crate has no build-time baseline in this packet, so cost stays S, M or L rather than a number. (iteration 10)
- A licence for the Claude Code patterns. Its documentation is public but its code is not, so every Claude Code row is `Licence: none` and mirrors the interaction only. (iteration 10)
- Ranking a full markdown parser. The line-buffered subset covers what a chat reply uses at a fraction of the cost. (iteration 10)
- Ranking a redraw or suspend row. Both keys are already bound, so the row would be a no-op. (iteration 10)
- Ranking UI-30 and UI-31 as rows. Both are blocked outside this crate, so ranking them would put an unbuildable row in front of a buildable one. (iteration 10)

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
- Frontier size: 5 nodes (2 open, 0 active, 0 answered, 3 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 3
- Budget depth1: 6 of 5 iterations spent
- Budget depth2: 1 of 3.5 iterations spent
- Budget depth3: 0 of 1.5 iterations spent

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
Frontier node F-2-007 (depth 2, scope specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md, specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build): Which of the 004 interaction spec UI-01 to UI-32 rows are still unbuilt after 018 children 001, 003 and 009, and which of them does the unbuilt 013 child own?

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
