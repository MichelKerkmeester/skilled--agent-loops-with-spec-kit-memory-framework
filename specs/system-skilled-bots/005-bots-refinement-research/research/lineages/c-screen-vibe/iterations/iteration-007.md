# Iteration 7: F-2-008 the key that answers a parked turn

## Focus

Frontier node F-2-008 (depth 2): after a chat turn parks, which screen-side key reaches the answer flow, and does the drawn notice name it? Iterations 1 and 6 established that the CLI's parked sentence names a shell verb and that the notice row offers a resend key that does nothing; this iteration asked what the screen actually offers instead.

## Findings

1. The screen's answer key exists but the parked notice never names it. `Alt+N` is bound in the Chat context to `Action::NextNeedsYou` with the label "Alt+N next waiting" and the description "Open the next question waiting on you", and it is drawn only on the help footer line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:526-534]. The action opens the next waiting item from any tab [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029]. The line the operator actually reads after a park is the CLI's `bots: answer it with: bots answer <itemId> <text>` [SOURCE: .skilled/bin/bots.cjs:1584], copied into the notice row through the `ChatSend` branch, which offers the resend key instead [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:176-185]. So the one surface that knows an answer is wanted points at a shell verb, while the key that does it lives one footer line away and is never named at the moment it matters. The smallest change is to attach `Action::NextNeedsYou` to the parked notice as its key, which needs no new action and puts the key in the reader's eye.

2. The answer landing moves the operator off the chat and nothing records where they came from. Opening a waiting item sets the active tab to Inbox unconditionally [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:331-350], and no state field records the originating tab, so a chat answer ends the conversation view and the operator has to navigate back by hand. The smallest change is to record the tab an answer was opened from beside the item id and restore it when the answer lands, which is one optional field on the overlay state.

## Ruled Out

- A missing answer path in the screen: it is complete, from the key through the overlay's approve, deny and grant actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The gap is discovery and return, not capability.
- Reading the help footer as an adequate notice: it is drawn on the help line, not the standing footer, so it is visible only while the help line shows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:533].

## Dead Ends

- Looking for a per-item answer key inside the transcript: the chat transcript is text, and no row carries an action. Every answer starts from the Inbox or from `Alt+N`.

## Edge Cases

- Ambiguous input: the node asks both which key reaches the flow and whether the notice names it. Both were answered, and the second produced the finding.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:520-535`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs:310-320`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1020-1035`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:305-360`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:165-190`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:1-12`
- `.skilled/bin/bots.cjs:1580-1590`

## Assessment

- New information ratio: 1.0
- Questions addressed: F-2-008, the key and the notice
- Questions answered: the node's question; the key is `Alt+N`, the notice names neither it nor a return path

## Reflection

- What worked and why: reading the key table rather than the notice code found the answer, because the capability and the discovery of it live in different files and only the key table shows both label and footer line.
- What did not work and why: an initial search for a per-item answer key in the transcript assumed an action-bearing row and found none; the transcript really is text.
- What I would do differently: read the key table before the notice layout for any question about discoverability, since the footer line placement is the whole answer.

## Recommended Next Focus

Close out the frontier on the remaining depth-2 question or widen to the chat REPL's own rules that the screen cannot reach. Do not re-check the answer overlay or the Alt+N binding.
