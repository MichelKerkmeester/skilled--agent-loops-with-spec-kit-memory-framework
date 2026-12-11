# Iteration 11: Rust inbox state while an answer is in flight

Timestamp: 2026-12-09 22:47:59 UTC

## Focus
Frontier node F-1-004 (depth 1, scope runtime/lib (installer, systemd-seams, systemd-render, plist-render, event-intake, event-adapters, routine, delivery, status)): Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.

The strategy's Next Focus F-2-008 would repeat an exhausted recovery/prune-API search. The latest parent recommendation instead points to the Rust inbox/chat attention state. I narrowed the parent question to how the inbox represents an answer already submitted but not yet acknowledged.

## Findings
1. **Recommendation — distinguish a pending answer from an unanswered request in the Rust inbox.** When a submission is in flight, `pending_answers` records the item, and the attention counter excludes it, but inbox grouping and row rendering still treat every open, unmarked item as waiting for the operator and draw the needs-you mark (`runtime/bots-tui/src/update/overlay.rs:254-263`, `runtime/bots-tui/src/state/attention.rs:41-63`, `runtime/bots-tui/src/screens/inbox.rs:168-181`, `runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111`). This can tell the operator “Waiting for you” while the same answer is being sent and the overlay is in its Sending phase. The current design is insufficient because the row's `is_open` predicate omits the pending-answer state that the attention counter already handles. The smallest change is to render pending answers as a distinct sending state in the inbox grouping and row, suppressing the needs-you mark until the reply resolves; on failure, return the item to the answerable state. This is a presentation refinement and does not reopen the 001, 003 or 004 decisions or change the shipped answer flow. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:254-263; .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:41-63; .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs:168-181; .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111]

## Ruled Out
- Repeating the strategy's recovery/prune-API search, which is listed as exhausted.
- Treating the matching needs-you counts in the Chat status line and inbox row as proof that both surfaces use the same pending-answer predicate; `waiting_items` and `is_open` are separate implementations.

## Dead Ends
- A broad search across guessed `runtime/lib/chat.ts` and `runtime/lib/conversation*.ts` paths failed because those files do not exist. Narrowing to the Rust inbox and attention modules exposed the relevant predicate split. No further search on the guessed paths is recommended.

## Edge Cases
- Ambiguous input: F-1-004 is an exhausted parent frontier, but the run is required to continue to the max-iteration cap. I chose a narrower TUI sub-angle, as iteration 10 recommended, without proposing children because the frontier block provided no child slots.
- Contradictory evidence: The inbox row/group and the attention counter intentionally consume different predicates. This is an observable surface mismatch, not evidence that the underlying answer write failed.
- Missing dependencies: None.
- Partial success: None; the finding is based on local code and does not claim runtime-host observation.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:92-95,254-263`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:41-63`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs:168-181`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs:23-66`

## Assessment
- New information ratio: 0.5
- Questions addressed: Can the Rust inbox distinguish an unanswered request from one whose answer is being submitted?
- Questions answered: Yes. Pending answers are excluded from the attention count, but remain in the inbox's waiting group with the needs-you mark until an answer reply updates the item state.

## Reflection
- What worked and why: Reading the predicate used for the chat attention count beside the inbox row predicate surfaced a concrete state mismatch that a broad symbol search obscured.
- What did not work and why: The first search over guessed TypeScript chat paths failed because the proposed filenames were absent; the initial Rust search was also too broad and its output was truncated.
- What I would do differently: Start with the Rust screen's state predicate and trace only its producer and the parallel attention predicate.

## Recommended Next Focus
Inspect a `/bots` command's result path through its CLI entry point and the Rust chat surface, looking for a concrete operator-visible mismatch not covered by the queue, intake, delivery or scheduling findings.
