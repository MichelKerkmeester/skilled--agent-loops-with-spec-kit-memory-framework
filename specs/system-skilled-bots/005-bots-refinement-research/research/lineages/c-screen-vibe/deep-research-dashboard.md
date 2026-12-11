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
- Topic: Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering.
- Started: 2026-12-09T21:41:01Z
- Status: COMPLETE
- Iteration: 9 of 9
- Session ID: fanout-c-screen-vibe-1796852386393-t3stxt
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
| 1 | Frontier node F-1-003 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src, .skilled/bin/bots.cjs chat, runtime/lib/conversation.ts): Which chat-turn outcomes and screen-CLI contract cases (version skew, failed reads, daily tasks) does the Rust screen show wrongly, not at all, or force to the shell? Covers plan Q4, Q11 and Q12. | chat-outcomes | 0.88 | 4 | complete |
| 2 | Frontier node F-1-006 (depth 1, scope .skilled/bin/bots.cjs, runtime/lib/channel-*.ts, runtime/lib/dispatch.ts, runtime/tests/import-closure.vitest.ts): Do module boundaries still hold: is the CLI thin, have the four channel transports drifted, and which deep-loop imports could break bots with no failing bots test? Covers plan Q5, Q13 and Q14. | module-boundaries | 0.75 | 2 | complete |
| 3 | Frontier node F-1-003 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src, .skilled/bin/bots.cjs chat, runtime/lib/conversation.ts): Which chat-turn outcomes and screen-CLI contract cases (version skew, failed reads, daily tasks) does the Rust screen show wrongly, not at all, or force to the shell? Covers plan Q4, Q11 and Q12. | screen-cli-contract | 1.00 | 2 | complete |
| 4 | Frontier node F-1-006 (depth 1, scope .skilled/bin/bots.cjs, runtime/lib/channel-*.ts, runtime/lib/dispatch.ts, runtime/tests/import-closure.vitest.ts): Do module boundaries still hold: is the CLI thin, have the four channel transports drifted, and which deep-loop imports could break bots with no failing bots test? Covers plan Q5, Q13 and Q14. | channel-transports | 0.90 | 3 | complete |
| 5 | Frontier node F-1-003 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src, .skilled/bin/bots.cjs chat, runtime/lib/conversation.ts): Which chat-turn outcomes and screen-CLI contract cases (version skew, failed reads, daily tasks) does the Rust screen show wrongly, not at all, or force to the shell? Covers plan Q4, Q11 and Q12. | chat-outcomes | 1.00 | 2 | complete |
| 6 | Frontier node F-2-007 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs, .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs, .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts): Does each drain outcome reach exactly one drawn screen state, and which of those states does a test pin? | chat-outcomes | 1.00 | 2 | complete |
| 7 | Frontier node F-2-008 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs, .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs, .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs): After a chat turn parks, which screen-side key reaches the answer flow and does the drawn notice name it? | chat-outcomes | 1.00 | 2 | insight |
| 8 | Frontier node F-2-007 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs, .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs, .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts): Does each drain outcome reach exactly one drawn screen state, and which of those states does a test pin? | chat-outcomes | 0.63 | 4 | complete |
| 9 | Frontier node F-2-008 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs, .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs, .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs): After a chat turn parks, which screen-side key reaches the answer flow and does the drawn notice name it? | chat-outcomes | 0.75 | 4 | complete |

- iterationsCompleted: 9
- keyFindings: 25
- openQuestions: 0
- resolvedQuestions: 4

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 4/4
- [x] Which chat-turn outcomes and screen-CLI contract cases (version skew, failed reads, daily tasks) does the Rust screen show wrongly, not at all, or force to the shell? Covers plan Q4, Q11 and Q12.
- [x] Do module boundaries still hold: is the CLI thin, have the four channel transports drifted, and which deep-loop imports could break bots with no failing bots test? Covers plan Q5, Q13 and Q14.
- [x] Does each drain outcome reach exactly one drawn screen state, and which of those states does a test pin?
- [x] After a chat turn parks, which screen-side key reaches the answer flow and does the drawn notice name it?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▆▅▄▅▇█▇▆▇██████▆▃▁▂▃
- score sparkline: ▆▅▄▅▇█▇▆▇██████▆▃▁▂▃
- Last 3 ratios: 1.00 -> 0.63 -> 0.75
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.75
- coverageBySources: {"code":122,"other":12}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- None definitively eliminated this iteration; the exit-code taxonomy is unfinished, not disproved. (iteration 1)
- Reading `screens/chat.rs` first: it draws rows from the state the reducer builds, so the outcome taxonomy had to be settled before drawing behaviour could be judged. Deferred. (iteration 1)
- Treating every non-zero exit as correct-by-design: the `deferred` branch proves the CLI already distinguishes "saved and queued" from "failed", so the conflated outcomes are a gap rather than a design position. (iteration 1)
- Looking for a second copy of the echo-off secret prompt: the CLI's raw-mode reader is injected into `channel-setup.ts` through its `promptSecret` seam, so one implementation serves both paths [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88] [SOURCE: .skilled/bin/bots.cjs:2853-2854]. No finding. (iteration 2)
- Q14's premise that a deep-loop change reaches main without the bots suite: it does not. The workflow comment names the imports and the path filters cover the deep-loop runtime libraries the bots runtime imports [SOURCE: .github/workflows/bots-runtime.yml:1-13] [SOURCE: .github/workflows/bots-runtime.yml:20-24]. Reported here as a negative so a later iteration does not re-open it. (iteration 2)
- Searching for a shared fixture for the progress line: none exists under the runtime test tree. (iteration 2)
- The `deferredNotice` sentences as a boundary defect: the screen keys its waiting state on exit code 6, not on the sentence, so a reworded sentence cannot flip the drawn state [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-996]. Good as it stands. (iteration 2)
- A missing payload version on the CLI side: every payload carries `version: 1` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:642]. (iteration 3)
- Searching for a screen-side skew test that pairs a synthesized old payload with a new contract: none exists; the version tests cover the too-new direction only. (iteration 3)
- The hypothesis that the screen has no version handshake at all: it does. A payload version above the build's contract is refused with the two numbers, on every JSON surface [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57]. Recorded as a negative so a later iteration does not re-open it. (iteration 3)
- Tuning the bound to a larger constant as a fix: that moves the failure without giving the operator a second attempt, so it is not the smallest change. (iteration 3)
- A loopback-port collision across identities as a defect: the WhatsApp listener port is one fixed constant [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52], and the installer already treats that port as a host-wide resource it must hold [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131]. Single-listener-per-host is the design, not a gap. (iteration 4)
- Looking for a per-transport retry loop to compare: there is none to compare, which is why the drift audit came back clean. (iteration 4)
- Reading a zero-delay retry into the back-off table: the first row is zero, but attempts are incremented before the send [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:810-812], so the first failure reads the 5,000 ms row and the zero row is unreachable. (iteration 4)
- Transport drift on dedupe: none. All four use the seen record keyed by the platform message id. (iteration 4)
- Transport drift on retry: none. The queue is the only retry policy. (iteration 4)
- Looking for a screen-side address rule: the screen has none, and it never parses the draft beyond hidden characters and file mentions. All addressing happens in the CLI. (iteration 5)
- Reading slash-starting lines as a screen defect: the screen always sends `--message`, so a line starting with `/` reaches the bot as text, which is the behaviour the CLI's own help tells the operator to get with `--message` [SOURCE: .skilled/bin/bots.cjs:1341-1346]. The screen is already correct here. (iteration 5)
- Treating the screen's `@` picker as a duplication of the CLI's addressing rule: the picker consumes its `@`, so the picked text cannot also be an address. It is a different meaning for the same sigil, not a second implementation, and finding 1 is the place to settle it. (iteration 5)
- A duplicate-turn risk from the resend key on a parked notice: the key only presses Enter, and an empty draft sends nothing, so it is inert rather than harmful [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1688-1700]. The defect is a misleading key, not a second send. (iteration 6)
- Looking for a `ChatParked` source or an equivalent parked mark: there is none, which is why the parked outcome falls through the failure branch. (iteration 6)
- Reading the failed-turn row as untested: it is pinned twice, in the reducer and in the drawing tests [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:960-1034]. (iteration 6)
- A missing answer path in the screen: it is complete, from the key through the overlay's approve, deny and grant actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The gap is discovery and return, not capability. (iteration 7)
- Looking for a per-item answer key inside the transcript: the chat transcript is text, and no row carries an action. Every answer starts from the Inbox or from `Alt+N`. (iteration 7)
- Reading the help footer as an adequate notice: it is drawn on the help line, not the standing footer, so it is visible only while the help line shows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:533]. (iteration 7)
- Reading `tests/fixtures/payloads/README.md` as evidence of a non-success send path. It documents the payload knobs and the frames that consume them, and lists no exit-code coverage [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35]. (iteration 8)
- Searching `tests/chat.rs` for an outcome-driven parked case. The file builds `Err(ChatError…)` only, so it pins error paths and never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608]. (iteration 8)
- The pty layer as the cheapest place to close the gap: a case would need shim plumbing for the scenario plus a wait for a non-ok fixture, which is more machinery than the reducer test table in the next item. (iteration 8)
- Treating the golden frames as sufficient coverage of failure wording. They pin rendering, not the reducer's composition, and finding 3 shows the wording is a free-floating literal. (iteration 8)
- A screen-side gap in the answer routing itself. The key is bound, the action dispatches and the prompt opens [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029]. (iteration 9)
- Reopening 001 ADR-001's answer-by-CLI design. The sentence the screen copies is that decision's own wording, so only the screen-side naming is in scope. (iteration 9)
- Treating the shared Inbox landing as a defect. The doc comment names the shared landing as the goal, so proposing a chat-local answer prompt is redesign, not a refinement. (iteration 9)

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
- Frontier size: 5 nodes (0 open, 0 active, 1 answered, 3 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 1
- Revisits: 5
- Budget depth1: 5 of 4.5 iterations spent
- Budget depth2: 4 of 3.15 iterations spent
- Budget depth3: 0 of 1.35 iterations spent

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
