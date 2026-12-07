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
- Topic: Review every current design surface of the skilled bots terminal app and research how to bring its UI and UX as close as possible to Claude Code's terminal UI, mirroring its interaction patterns. Read three sources. First, our screen as built: the bots-tui crate at .skilled/crates/bots-tui, its src and tests folders, design/mockups.md, design/chat-mockups.md and README.md. Second, our screen as designed and planned: the packet design docs under specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen and specs/system-skilled-bots/003-openbot-parity-build/010-conversations, .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md, section 6 THE TERMINAL APP of .skilled/skills/system-skilled-bots/USER-GUIDE.md, and the planned screen children of phase 018 in sections 2.1, 2.3, 2.9 and 2.13 of /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md, read only. Those 018 children are planned and not built: 001 trust gates wraps and scrolls the approval overlay and adds no key, 003 screen fixes adds no key, 009 screen commands plans a key-map delta for /, r, j, k, ? and Enter on Activity and Routines that is not yet approved, and 013 grants and skills adds a standing-grant overlay key only if the operator says yes to grants. Today's approved key map is specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md together with specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md, and that pair is the baseline for every key-map judgement. Third, Claude Code's terminal UI from its public docs and other public material, with a URL for every web claim. Cover its interaction model: permission and AskUserQuestion prompts with a numbered option list, a cursor moved by the arrow keys, Enter to pick, a number key to pick directly, Esc to cancel and a free-text other answer, where options of the yes and do not ask again kind map to our standing grants. The bordered prompt box at the bottom with multiline input. Slash commands with a filtering menu, and ? for the shortcuts help. Esc to interrupt, Ctrl+C twice to exit and the history keys. The status line, spinners and progress text, the transcript and the tool-call rendering, colours and themes, and how it behaves in a narrow terminal or one without colour. Cite every product claim as [SOURCE: path:line]. Change no product file. Do not copy Anthropic branding, logos or wording verbatim, and mirror the interaction patterns only. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids UI-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Claude Code: and then holds Ours: and Target: in that order, naming the Claude Code pattern, our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled/crates/bots-tui for our current behaviour and at least one https URL for the Claude Code pattern. Every Plan seed cell starts with 018 child: followed by exactly one of 001, 003, 009, 013 or new crate task and a full stop, then Key map: followed by changes or unchanged against today's approved key map and a full stop, then the phase scope, the files it touches and its first acceptance check.
- Started: 2026-11-29T21:17:11.317Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: 2026-11-29T21:17:11.317Z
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
| 1 | Frontier node F-1-001 (depth 1, scope .skilled/crates/bots-tui/src/view/overlay.rs, .skilled/crates/bots-tui/src/keys.rs): How do Claude Code's permission and AskUserQuestion prompts (a numbered option list, a cursor moved by the arrows, Enter to pick, a digit to pick directly, Esc to cancel and a free-text other answer) compare with our decision and choice overlay, and how should its do-not-ask-again options map to our standing grants? | prompts-and-grants | 0.96 | 27 | complete |
| 2 | Frontier node F-1-002 (depth 1, scope .skilled/crates/bots-tui/src/view/panes.rs, .skilled/crates/bots-tui/src/state.rs): How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be? | prompt-box-and-input | 0.93 | 36 | complete |
| 3 | Frontier node F-1-003 (depth 1, scope .skilled/crates/bots-tui/src/keys.rs, .skilled/crates/bots-tui/src/view/footer.rs): How do Claude Code's slash commands with a filtering menu and its ? shortcuts help compare with our Ctrl+P and ? command palette and the two-line footer, and how do they fit the key-map delta 018 child 009 plans? | commands-and-help | 0.91 | 35 | complete |
| 4 | Exit, cancel and history keys (question 4) and colours, themes, narrow and no-colour terminals (question 6), the two unworked questions with the smallest file sets; question 5 deferred | keys-and-theme | 0.89 | 28 | complete |
| 5 | Status line, spinners and progress text, transcript and tool-call rendering (question 5), the one question no earlier iteration worked, then the final ranking of the recommendations table | status-and-transcript | 0.86 | 11 | complete |

- iterationsCompleted: 5
- keyFindings: 149
- openQuestions: 0
- resolvedQuestions: 6

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 6/6
- [x] How do Claude Code's permission and AskUserQuestion prompts (a numbered option list, a cursor moved by the arrows, Enter to pick, a digit to pick directly, Esc to cancel and a free-text other answer) compare with our decision and choice overlay, and how should its do-not-ask-again options map to our standing grants?
- [x] How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be?
- [x] How do Claude Code's slash commands with a filtering menu and its ? shortcuts help compare with our Ctrl+P and ? command palette and the two-line footer, and how do they fit the key-map delta 018 child 009 plans?
- [x] How do Claude Code's Esc to interrupt, Ctrl+C twice to exit and history keys compare with our Esc, Ctrl+C and Ctrl+D rules in each context?
- [x] How do Claude Code's status line, spinners and progress text, transcript and tool-call rendering compare with our header, tabs, banner and activity and chat panes?
- [x] How do Claude Code's colours, themes and behaviour in a narrow terminal or one without colour compare with our theme, the mono and ascii flags and the 24 by 8 too-small rule?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ██▇▇▆▆▆▅▅▅▄▄▄▃▃▃▂▂▁▁
- score sparkline: ██▇▇▆▆▆▅▅▅▄▄▄▃▃▃▂▂▁▁
- Last 3 ratios: 0.91 -> 0.89 -> 0.86
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.86
- coverageBySources: {"code":75,"code.claude.com":12,"other":11,"platform.claude.com":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- **A default-selected row.** Rejected in finding 21. (iteration 1)
- **A permanent or repository-wide grant.** Claude Code has one, but 013 D2 already rules that width out for us. (iteration 1)
- **An idle timeout that answers a question.** Claude Code offers one for questions. Ours are queued items with their own expiry, and an auto-answer would be an answer the operator did not give. (iteration 1)
- **Esc as deny.** Rejected in finding 23. (iteration 1)
- The five doc pages do not confirm digit-to-pick. Further grepping of the same pages will not change that. A changelog or a screenshot source is the next place to look. (iteration 1)
- **A history file on disk.** The transcript already holds the human messages (finding 30). (iteration 2)
- **A message queue while a send is out.** It collides with the refused-send rule and the one-send rule of the approved delta (finding 35). (iteration 2)
- **An always-live composer with no Enter to type.** It would take the main context's single-key commands (finding 34). (iteration 2)
- **An external editor key, a vim mode, image paste and spell-check.** None is a prompt-box basic, each adds a context or a child process, and image paste has no receiver in a bot chat (finding 24). (iteration 2)
- **Model-written prompt suggestions.** They cost a model request per turn, and a bot run here has its own budget (finding 23). (iteration 2)
- **Shift+Enter as the only newline key.** It depends on the terminal and on tmux, and Claude Code itself documents Ctrl+J as the route that works everywhere (finding 15). (iteration 2)
- The docs do not describe the border's shape (rounded, full or top and bottom only). They name its colour tokens only. More grepping of the same five pages will not settle it, and the pattern does not depend on it. (iteration 2)
- A bare `r` that starts a run with no confirm line. (iteration 3)
- Completing a command in the middle of a chat message. A chat draft is a message to a bot, not a command line, and the composer has no completion list. (iteration 3)
- Mouse hover and click on the menu. The screen reads no mouse event today. (iteration 3)
- Rebinding `Ctrl+P` to previous. The main context has nothing to step back through. (iteration 3)
- Removing the two-line footer to look like Claude Code. It is a recorded requirement and the screen's keys change per tab. (iteration 3)
- Tab to accept a menu row. Enter already accepts and the screen binds no Tab. (iteration 3)
- The Claude Code pages read do not show the layout of the `?` panel or the look of a menu row, so no claim is made about either. A frame-level comparison would need a screenshot source. (iteration 3)
- A double Esc that clears the draft. Our first Esc already leaves typing (finding 9). (iteration 4)
- A key that interrupts or cancels a send. The approved delta rejects it and the reason still holds (finding 8). (iteration 4)
- A linear screen reader mode inside the screen. The status verb already prints plain text (finding 27). (iteration 4)
- A reverse history search on Ctrl+R. The history is one session long (finding 12). (iteration 4)
- Ctrl+D as delete-forward when the draft has text. It needs the caret of UI-11 first, and the two-press exit of UI-21 already protects the draft. (iteration 4)
- Custom themes and a colour-blind preset. The colours are the terminal's own and no meaning rests on colour alone (finding 18). (iteration 4)
- The Claude Code pages read do not say whether it honours `NO_COLOR`. More grepping of the env-vars page will not change that. (iteration 4)
- The pages read describe no too-small screen and no width rule for a side column, so the 24 by 8 floor and the 120-column detail rule have nothing to be compared with. (iteration 4)
- A separate transcript viewer with search and jump-to-prompt keys. The conversation is a file the detail column already names, and the viewer would add a context and at least six keys. (iteration 5)
- A status line script the user configures. It runs a shell command on each refresh, and the header has one job. (iteration 5)
- A tip line under the working line. The two footer lines already teach the keys. (iteration 5)
- An animated spinner or a shimmer. Nothing on the screen moves today, and a count shows liveness under every flag. (iteration 5)
- Click to expand a folded line. The screen reads no mouse event. (iteration 5)
- The pages read describe no tab bar and no fixed header, so our tabs and header title have nothing to be compared with. (iteration 5)
- The pages read do not say whether the spinner line carries elapsed time or a token count. More grepping of the same six pages will not settle it. (iteration 5)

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
- Frontier size: 6 nodes (0 open, 0 active, 6 answered, 0 exhausted, 0 blocked, 0 abstained)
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
