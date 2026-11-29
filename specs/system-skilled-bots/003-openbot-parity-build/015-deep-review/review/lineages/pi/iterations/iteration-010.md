# Iteration 10 - Frontier node F-2-009: security

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-2-009, depth 2, the five chat adapters
- Dimension this iteration: security
- Operator review focus: a chat is an unauthenticated input surface until a link says who it speaks for, so this pass asked how a chat becomes linked, what a stolen or leaked code would buy, and whether a group can speak for a person. Addressed by reading the pairing code's generation, storage, failure counter and lockout, then the group refusal in the answer path.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:90-110,200-340,360-470,505-640`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:520-575`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:267-300` (the roster gate the link feeds)
- Context read: `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:484-520`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:490-525`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

None this iteration.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the pairing section's claims hold: an unlinked chat is denied, the lockout lives in `links.json` so a restart neither clears it nor revives an expired code (`channel-link.ts:548-553` against `:321-332,411-418,615-632`), and only a roster approver may start a link (`:367-379`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:367]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers the channel adapters.

## Integration Evidence

- The link is the only way a chat reaches the roster gate: `startLink` refuses `channel-roster-missing` and `answer-not-approver` before it writes a code (`channel-link.ts:368-378`), the code is a six-digit value with a TTL (`:412-413`), and every wrong code against the channel's pending code increments both the pending counter and the channel lockout counter (`:615-632`).
- The answer path refuses the typed-reply form in a group before it resolves any prompt (`channel-approval.ts:545`), so a group participant cannot answer through the linked actor.

## Edge Cases

- A leaked code buys the first chat that sends it: the pending code is per channel, so whoever pairs first binds their chat to the approver's actor. Recorded as inherent to a pairing code rather than a defect; the lockout bounds guessing, not leaking, and the operator can re-link.
- Six digits with a five-attempt lockout and a five-minute lock (`channel-link.ts:412,518,625-628`) leaves a brute-force window of about five guesses per lockout period, which is far below the space. Recorded as verified, not raised.

## Confirmed-Clean Surfaces

- A code is stored owner-only through the channel folder's single writer (`channel-link.ts:335-339`), validated on read (`:312-318`), and expires on its own TTL.
- A damaged `links.json` entry is skipped rather than read as a link (`channel-link.ts:309-330`), so a hand-edited file cannot promote a chat.
- The group path refuses both the press and the typed reply (`channel-approval.ts:545,601`).

## Ruled Out

- "A group participant can answer as the linked actor": refuted, groups are refused before the prompt is resolved.
- "A restarted bot forgets a lockout and lets a guessing chat continue": refuted, lockouts are read back from the same file the writer maintains.
- "A non-approver can start a link and answer as themselves": refuted, `startLink` refuses a non-approver before writing a code.

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-2-009, third pass (do the channel docs name every adapter, verb and surface the code has; is the terminal adapter a configured channel)
- Reason: security is covered for this node
- Rotation status: correctness and security complete for F-2-009
- Required evidence: `CONFIGURED_CHANNELS` in the runtime channel module, the CLI's `CHANNEL_NAMES`, `feature-catalog` channel entries, `bots-run/references/messaging-channels.md`
- Recovery note: none

Review verdict: PASS
