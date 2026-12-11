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
- Topic: Terminal app and general UI/UX research for the bots screen at .skilled/skills/system-skilled-bots/runtime/bots-tui (src/, design/mockups.md, design/chat-mockups.md, tests/golden and tests/gallery). Read specs/system-skilled-bots/005-bots-refinement-research/research/research.md and 001-opus-followup/research/research.md first as prior state; do not re-derive their findings, only challenge or extend their screen-side items (R1, R7, R12, R13, O3, O9, O11). Read only. Five focus areas, one per iteration: (1) navigation and discoverability: key maps in src/keys, the help panel, the palette and footer key hints, conflicting or undiscoverable bindings, consistency of the same action across screens; (2) the chat screen: composer, sending and waiting states, errors and resend, scrolling and long messages, conversation switching, paste and external editor, and whether a user can always tell what happened to a line they sent; (3) the inbox and answer flow and the activity and routines screens: attention cues, empty states, draft keeping, what a user must remember between screens; (4) layout robustness: narrow and short terminals, resize, no-colour and ASCII fallbacks (style/ascii.rs), wide and combining characters, truncation that hides the part a user needs; (5) feedback and first run: loading, stale data, CLI failure and timeout states, first-run and health pages, and whether the screen's wording matches the CLI's and the user guide's. Every recommendation must pass the five-part no-overengineering bar: a concrete failure a user hits (not a taste preference), path:line evidence, why the existing guard or test misses it, the smallest change, and a history check against the 004 chat UX redesign and the 001, 003 and 004 decision records. Change no code.
- Started: 2026-12-10T05:58:52.000Z
- Status: COMPLETE
- Iteration: 5 of 5
- Session ID: 2026-12-10T05:58:52.000Z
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
| 1 | Focus area 1, navigation and discoverability: key maps in src/keys (shell, lists, chat, overlay, health, theme), the help panel, the palette and footer key hints; find undiscoverable or conflicting bindings and the same action bound differently across screens. | navigation | 0.80 | 5 | complete |
| 2 | Focus area 2, the chat screen: composer, sending and waiting states, errors and resend, scrolling and long messages, conversation switching, paste and external editor; can a user always tell what happened to a line they sent (extend or challenge R1 and R13). | chat | 0.75 | 4 | complete |
| 3 | Focus area 3, the inbox and answer flow and the activity and routines screens: attention cues, empty states, draft keeping, and what a user must remember between screens (extend or challenge R7 and R12). | answer-flow | 0.70 | 5 | complete |
| 4 | Focus area 4, layout robustness: narrow and short terminals, resize, no-colour and ASCII fallbacks in style/ascii.rs, wide and combining characters, and truncation that hides the part a user needs. | layout | 0.60 | 7 | complete |
| 5 | Focus area 5, feedback and first run: loading, stale data, CLI failure and timeout states, the first-run and health pages, and whether the screen's wording matches the CLI's and the user guide's (extend O3, O9, O11). | - | 0.55 | 6 | complete |

- iterationsCompleted: 5
- keyFindings: 37
- openQuestions: 0
- resolvedQuestions: 5

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 5/5
- [x] Navigation and discoverability: across the key maps in src/keys, the help panel, the palette and footer hints, which bindings are undiscoverable, conflicting or inconsistent for the same action across screens?
- [x] Chat screen: across composer, sending and waiting states, errors and resend, scrolling, conversation switching, paste and external editor, can a user always tell what happened to a line they sent?
- [x] Inbox, answer flow, activity and routines screens: where do attention cues, empty states or draft keeping fail, and what must a user remember between screens?
- [x] Layout robustness: under narrow and short terminals, resize, no-colour and ASCII fallbacks, and wide or combining characters, where does truncation or layout hide what a user needs?
- [x] Feedback and first run: do loading, stale data, CLI failure and timeout states, and the first-run and health pages give actionable feedback, and does the screen's wording match the CLI and user guide?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ██▇▇▇▇▆▆▆▅▅▄▄▃▃▂▂▂▁▁
- score sparkline: ██▇▇▇▇▆▆▆▅▅▄▄▃▃▂▂▂▁▁
- Last 3 ratios: 0.70 -> 0.60 -> 0.55
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.55
- coverageBySources: {"code":48,"other":23}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- `?` opening help only from an empty draft. Q125 settled the one-line typing footer with `? every key`, and Esc then `?` works. (iteration 1)
- None this iteration. (iteration 1)
- The `t` collision (rename on Chat at rest, type in the answer panel) and `d` (detail on Chat, detail on a list without a column). They sit in different contexts with different labels drawn, so no user presses one meaning the other. (iteration 1)
- The Activity list's `Enter open` sitting on the help line. The `Enter answer` row covers the waiting row, which is the case that matters. (iteration 1)
- A queued line going out after a failed first send: it is put back, never sent out of order [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1036-1039]. (iteration 2)
- A second send racing the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:756-761]. (iteration 2)
- None. (iteration 2)
- Decision-record grep for "typed answer", "in flight", "inbox count" and "Esc close" in the 001, 003 and 004 records found no ruling on answer drafts or on which predicate the counts use. Q186 is the only hit and it only names the needs-you count on the chat status line. As in iteration 2, a lexical miss is weak evidence of absence. (iteration 3)
- Empty-state wording on Inbox, Activity and Routines: covered, including filter misses and failed reads (finding 4). (iteration 3)
- The answer error being invisible when the panel is closed: it is not, because `last_error` takes the line on every tab and the status bar appends the re-run command when it fits [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:86-98]. Only the typed text is lost (finding 2). (iteration 3)
- A resize mid-answer leaving approve gated wrongly (finding 5). (iteration 4)
- The ASCII needs-you and reply marks colliding (finding 7). (iteration 4)
- Wide and combining characters breaking the clip, the wrap or the caret (finding 6). (iteration 4)
- First-run wording mismatch with the user guide (finding 5). (iteration 5)
- The lexical decision-record grep for the read label returned nothing, which settles nothing on its own. (iteration 5)
- The stale flag misreporting (finding 6). (iteration 5)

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
