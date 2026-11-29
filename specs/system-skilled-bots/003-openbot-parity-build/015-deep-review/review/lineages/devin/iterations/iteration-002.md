# Review Iteration 002

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `devin`)
- Session: fanout-devin-1795942815799-kltu0c, generation 1, lineageMode new
- Iteration: 2 of 24
- Frontier node: F-1-004 (depth 1), the nine channel modules
- Dimension: security
- Operator review focus: the built parity code and docs as one artifact, with every seeded row confirmed or refuted by file:line and cited by its F id.
- Sources read this iteration: `channel-terminal.ts` (header, answer path), `channel-link.ts` (header, `resolveLink`), `answer.ts` (roster gate), `state-root.ts` (path guards, file modes), `identity.ts` (`identityKey`), the redaction sites in `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `channel-signal.ts`, `011-messaging-channels/spec.md` and `goal.md`, `runtime/tests/channel-transports.vitest.ts` (terminal roster expectation).

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts:1-60, 200-310`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:1-20, 494-508`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:270-300`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:100-275`
- `.skilled/skills/system-skilled-bots/runtime/lib/identity.ts:100-110`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:285, 359-364, 672`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:309, 692, 724, 805`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:917`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:231-239, 560-569, 643`
- `specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/spec.md:226, 296`
- `specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/goal.md:47`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:1011-1016`

## Findings - New

### P0 Findings

None. No auth bypass, secret exposure or path escape was found on the channel trust boundary.

### P1 Findings

1. **The terminal transport's roster contract is stated three ways, and the goal statement contradicts the code** -- `specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/goal.md:47` -- D3 reads "A terminal answer needs no roster", while `channel-link.ts:8-9` repeats it ("the terminal is the host's own authority and needs no roster"). The code does the opposite: `channel-terminal.ts:230` passes `surface: 'channel'`, and `answer.ts:289` refuses `channel-roster-missing` on that surface, so a host with no roster cannot answer a prompt from the terminal. The phase spec settles the question against the goal: `011-messaging-channels/spec.md:226` and `:296` record the decision that the terminal answers on the `channel` surface "so the roster must name that user", and `tests/channel-transports.vitest.ts:1015-1016` asserts exactly that.
   Finding class: cross-consumer
   Scope proof: `grep -rn "surface: 'channel'" runtime/lib/*.ts` returns five sites (terminal, telegram, slack, signal, whatsapp) and none passes `terminal`; `ANSWER_SURFACES` at `answer.ts:64` still lists `'terminal'`, so the seam supports the other choice.
   Affected surface hints: ["channel-terminal answer path", "answer.ts roster gate", "phase 011 goal D3", "channel-link module header"]
   Case: an operator on a host with no `operators.json` runs `bots channel listen terminal`, a run parks a needs-you item, and the operator answers `1`; the code prints M17 (`The host has no roster, so answers from a chat are refused`) while goal D3 promises the terminal answer needs no roster.

```json
{
  "type": "spec_contradiction",
  "claim": "The phase 011 goal states the terminal answer needs no roster; the settled spec decision, the code and the transport test all require a roster that names the OS user.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/goal.md:47",
    ".skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:8-9",
    ".skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts:230",
    ".skilled/skills/system-skilled-bots/runtime/lib/answer.ts:289",
    "specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/spec.md:226",
    "specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/spec.md:296",
    ".skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:1015"
  ],
  "counterevidenceSought": "Read the spec's decisions table and the transport test: both take the channel surface, so the code is not the outlier; the goal and the module header are.",
  "alternativeExplanation": "goal.md D3 may predate the answer-seam decision and describe the pre-decision intent; the spec's row at :296 explicitly says changing it is a change to that row and to child 005 REQ-015 together, which marks the decision as later and deliberate.",
  "finalSeverity": "P1",
  "confidence": "high",
  "downgradeTrigger": "Downgrade to P2 if goal.md is read as narrative intent rather than a governing contract; the code, spec and test would then be internally consistent and only one stale sentence and one module comment would remain."
}
```

### P2 Findings

None new this iteration.

## Traceability Checks

- `spec_code` — pass for the security questions read. Inbound identity is the provider-asserted sender id compared with the link record in one place (`channel-link.ts:494-508`), a mismatch and a missing link return the same refusal (`:505-506`) so a stranger learns nothing, every transport resolves the link before it emits (`channel-telegram.ts:442`, `channel-slack.ts:446`, `channel-signal.ts:330,370`, `channel-whatsapp.ts:377`), pairing compares six-digit codes with `timingSafeEqual` (`channel-link.ts:600`), five wrong codes lock a chat for 300 s (`:515-518,625-632`), and every token-bearing string read passes `redactToken` (`channel-telegram.ts:285,359-364,672`, `channel-slack.ts:309,805`, `channel-whatsapp.ts:917`, `channel-signal.ts:643`). File modes are 0700 for directories and 0600 for files (`state-root.ts:47,50`), and an identity is percent-encoded before it becomes a folder (`identity.ts:105-107`), so no caller-supplied id reaches a path unescaped.
- `checklist_evidence` — partial. Seeded F001/F002 were refuted in iteration 1; seeded F022 remains deferred because the playbook mentions `unlink` in its feature files and the row cannot be settled without reading them.

## Integration Evidence

- `.skilled/commands/deep/assets/deep-review.yaml` `step_dispatch_iteration` binds this iteration's FRONTIER block from `frontier-admit.cjs block --node-id F-1-004 --dimension security`.
- `.skilled/skills/system-deep-loop/runtime/scripts/append-mode-event.cjs` records the iteration; `.skilled/skills/system-deep-loop/runtime/scripts/reduce-state.cjs --artifact-dir <lineage>` refreshes registry, dashboard and strategy afterwards.

## Edge Cases

- The terminal's surface choice is defensible either way; the finding records the contradiction, not a preferred side, and the adjudication names the spec decision as the authority so the fix is a doc amendment rather than a code change.
- `channel-signal.ts:330` resolves a group message against the sender's direct-chat link. That is an availability assumption about Signal chat ids, not a security claim; it was not converted into a finding.

## Confirmed-Clean Surfaces

- The roster gate runs before the item lock and before any write (`answer.ts:287-290`), so a refused answerer never holds the lock a second answerer waits on.
- A press from a chat that does not hold the prompt resolves to `item-unknown` with no answer call (`channel-approval.ts:603-606`), and a group press is refused with M16 (`:591`).
- A sender mismatch is dropped in silence with a seen record and no reply (`channel-telegram.ts:448-450`), so a probing sender cannot tell a linked chat from an unlinked one.
- The link code is minted with `randomInt(0, 1_000_000)` (`channel-link.ts:412`), stored 0600, consumed by its first use and replaced by a later link.

## Ruled Out

- Path traversal through `identity`, `itemId` or a queue key — ruled out: `identityKey` percent-encodes (`identity.ts:105-107`), `isSafeSegment` rejects separators and `..` (`state-root.ts:262-264`), and the queue key is regex-bound (`channel-queue.ts:269`).
- Token leakage through provider error strings — ruled out: each transport redacts the token or account before the string reaches a log, a queue entry or a send error (`channel-telegram.ts:359-364`, `channel-slack.ts:805`, `channel-whatsapp.ts:917`, `channel-signal.ts:643`).
- Brute force of the pairing code — ruled out: the per-code failure counter is shared across chats (`channel-link.ts:615-623`), so five wrong guesses retire the code regardless of how many chats send them.

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-1-004's docs surface — `runtime/lib/README.md` module count and FILES table, the `delivery.ts` and `runner.ts` rows, and seeded F003-F011 which were filed against that file
- Reason: security is covered on F-1-004 with one P1 carried; the node's next uncovered dimension is traceability, and the seeded README rows give it concrete targets
- Rotation status: correctness and security covered on F-1-004; traceability next
- Blocked/productive carry-forward: productive — the spec's decisions table settled the terminal question and showed that seeded rows can be refuted by reading the governing spec
- Required evidence: file:line for each seeded row, and the module count recomputed from the directory rather than quoted from the doc

Review verdict: CONDITIONAL
