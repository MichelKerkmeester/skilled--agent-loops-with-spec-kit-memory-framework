# Iteration 9 - Frontier node F-2-009: correctness

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-2-009, depth 2, the five chat adapters (terminal, telegram, slack, signal, whatsapp)
- Dimension this iteration: correctness
- Operator review focus: the roster is only worth anything if every channel reaches it with a real actor and resolves a reply against the prompt the person actually received, so this pass followed one typed reply and one button press from each adapter into the approval index and the answer seam. Addressed by reading the answer call site in all five adapters, then the shared `answerFromChat` grammar and its selection rule.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts:205-245`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:480-530`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:485-535`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:280-300,329-370`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:375-455`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:460-680`

## Findings - New

### P0 Findings

None.

### P1 Findings

None. The one candidate that looked like a wrong-item answer was refuted by the reply grammar before it could be reported, and the refutation is recorded below.

### P2 Findings

None this iteration.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the grammar's contract holds: "Only a bare number or a bare yes or no is a reply, so a line that carries punctuation stays a chat message and never answers a prompt by accident" (`channel-approval.ts:649-650`) matches `parseReply`, which returns only `number`, `yes`, `no` or `chat` (`:654-663`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:654]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers the channel adapters.

## Integration Evidence

- Every adapter answers with the actor its link recorded: terminal passes the local OS user (`channel-terminal.ts:229`), telegram and slack pass `link.value.actor` (`channel-telegram.ts:490-516`, `channel-slack.ts:493-520`), signal and whatsapp do the same (`channel-signal.ts:346-350`, `channel-whatsapp.ts:425-449`). All five pass `surface: 'channel'`, so the roster gate in `answer.ts:287-290` sees the same surface on every channel.
- The answer call resolves against the delivered prompt, not the item as it reads now: candidates are prompts for this channel and conversation whose queue entry is `delivered` and which take a typed reply (`channel-approval.ts:541-556`), and a press resolves through the item id carried in the action (`:602-615`).

## Edge Cases

- On a buttons channel a typed reply is never accepted (`takesTypedReply` returns true only for a text-form prompt, `channel-approval.ts:508-511`), so a typed "yes" on telegram becomes a chat message rather than an answer. Recorded as intended: the prompt is drawn with buttons, and the same function is what lets a Slack prompt over the label cap fall back to text.
- A group chat refuses the typed-reply path outright (`channel-approval.ts:545`), so the link actor's reach is direct chats only.

## Confirmed-Clean Surfaces

- `parseReply` has no choice-word branch, so a line like "confirm" can never select a prompt; only a bare number, `yes`/`y` or `no`/`n` can, and two or more open prompts make a bare reply ambiguous by design (`channel-approval.ts:560-562,673-679`).
- `settle` maps each answer refusal to one reply and removes the prompt on the outcomes that end it (success, expiry, a different answer), so the index cannot keep a prompt the item no longer holds (`channel-approval.ts:470-503`).
- The yes/no mapping sends `yes`/`no` so the answer seam records the scope, and the channel passes no scope of its own (`channel-approval.ts:591-596`).

## Ruled Out

- "A typed choice word answers the newest prompt when two are open": refuted. `parseReply` returns `chat` for any line that is not a bare number or yes/no (`channel-approval.ts:654-663`), so the line never reaches the answer call.
- "A prompt that was never delivered can be answered": refuted, the candidate filter requires the queue entry to be `delivered` (`channel-approval.ts:548`).
- "A redelivered chat message answers twice": refuted at the adapter seam, which marks the platform message id seen before it answers, and the answer seam treats the second identical answer as a duplicate (telegram and slack at `:485-486`, `answer.ts:333-339`).

## Next Focus

- Dimension: security
- Focus area: frontier node F-2-009, second pass (who a link speaks for, spoofing a sender, the refusal counter, the group path)
- Reason: correctness is covered for this node
- Rotation status: correctness complete for F-2-009
- Required evidence: `channel-link.ts` one-time code and link record, `link.value.actor` binding, `countRefusal` fatigue behaviour, the group refusal
- Recovery note: none

Review verdict: PASS
