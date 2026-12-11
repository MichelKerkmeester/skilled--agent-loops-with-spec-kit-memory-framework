# Iteration 9: After a chat turn parks, which screen-side key reaches the answer flow and does the drawn notice name it?

## Focus
Frontier node F-2-008, second visit, and the last iteration of the run. Iteration 7 answered which key
reaches the answer flow (Alt+N) and found the notice does not name it. This visit asks the depth-2
question: what happens to text typed into that flow, and does any decision record already rule on the
notice wording, which would make iteration 7's candidate a decision to respect rather than a gap to
report. Scope read: `keys/mod.rs`, `update/overlay.rs`, `screens/chat.rs` through the reducer path
`update/mod.rs:1029` and `update/lists.rs`.

## Findings
1. Esc throws away a typed answer. The overlay close action clears the overlay and its buffer outright [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:82-87], and `answer_drafts` is written in one place only, `open_waiting`, when a non-empty buffer is carried from one item to the next [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:333-341]. The restore path already exists: opening an item in the idle phase pops its draft and reopens as typing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:57-63]. Smallest change: in the close action, push a non-empty typing buffer into `answer_drafts` for that item, the same retention the walk does.
2. The close behaviour is pinned for the sending phase only. The one close test types, sends, then closes, and asserts the in-flight answer still lands [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:979-1015]. No test closes while typing with a buffer, so the loss in finding 1 passes today.
3. Cross-check against the decision records: nothing rules on the notice naming a screen key. The `bots answer <item>` sentence comes from 001 ADR-001, where an item is answered later and `bots answer` is the queue producer [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:72-75]. A search of the 001, 003, 004 and 004-chat-ux-redesign records for the notice, needs-you, parked and answer wording found no row about the screen naming its own key [SOURCE: specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md:44-58]. So iteration 7's finding survives, and the fix belongs on the screen, not in the CLI sentence.
4. The answer flow is one shared landing on the Inbox tab, and the code says so on purpose. Alt+N routes to `open_next_waiting`, which opens the item's prompt through `open_waiting`, documented as the landing the next-waiting key and the command menu's answer entries share [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:312-333][SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029]. Iteration 7's second finding therefore describes intended design, and only its cost stands: the operator leaves the conversation to answer, and no field records where they came from.

## Ruled Out
- A screen-side gap in the answer routing itself. The key is bound, the action dispatches and the prompt opens [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029].
- Reopening 001 ADR-001's answer-by-CLI design. The sentence the screen copies is that decision's own wording, so only the screen-side naming is in scope.

## Dead Ends
- Treating the shared Inbox landing as a defect. The doc comment names the shared landing as the goal, so proposing a chat-local answer prompt is redesign, not a refinement.

## Edge Cases
- Ambiguous input: none. The node asks two things, and both were answered with file evidence.
- Contradictory evidence: none. The decision records are silent on the notice, which leaves iteration 7's finding standing rather than contested.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:40-95,979-1015
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:312-341
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs:311,414
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs:243,318,715
- specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:72-75
- specs/system-skilled-bots/003-openbot-parity-build/decision-record.md (searched for notice, needs-you, answer)
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md (searched, no matching rows)
- specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/decision-record.md (searched, no matching rows)
- specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md:44-58
- specs/system-skilled-bots/005-bots-refinement-research/research/lineages/c-screen-vibe/steer.md (absent; no ruling to apply)

## Assessment
- New information ratio: 0.75
- Questions addressed: after a chat turn parks, which screen-side key reaches the answer flow, and does the drawn notice name it
- Questions answered: the key is Alt+N and it reaches a shared Inbox landing, the notice names the CLI's sentence rather than the screen key, and a typed answer is lost on Esc

## Reflection
- What worked and why: grepping for the one field that carries text between visits (`answer_drafts`) showed every writer at once, and two writers where four flows exist is what exposed the Esc loss. That is the same move as iteration 4's search for a flag's consumer.
- What did not work and why: the first pass expected the decision records to hold a row about the notice and found none, which briefly read as a failed search. Reading the silence as evidence, then checking ADR-001 for the sentence's origin, turned it into finding 3 instead.
- What I would do differently: read the close branch before the open branch, because the close branch is where the state is dropped and it is four lines.

## Recommended Next Focus
The run is at its iteration cap, so this closes the lineage. The residual candidates the nine iterations leave, strongest first: the Esc draft loss in finding 1 of this iteration, the reducer test table over every chat-send outcome from iteration 8, the missing shared fixture for the progress line and the outcome map from iteration 2, and the parked notice naming its own key from iteration 7. The parked notice should carry the iteration 9 caveat that the shared Inbox landing is intended design, so the change is the notice text alone.
