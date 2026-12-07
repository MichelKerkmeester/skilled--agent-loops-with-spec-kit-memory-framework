# Iteration 12 - Frontier node F-2-009: maintainability

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-2-009, depth 2, the five chat adapters
- Dimension this iteration: maintainability
- Operator review focus: the answer seam is the one block every adapter must get right, so this pass measured how much of it is copied rather than shared, because a copy is where the next channel drifts. Addressed by diffing the answer call block between adapters and counting what a contract change would touch.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:484-520`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:489-525`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:285-300,340-355`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:420-455`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts:220-240`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:523-540`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The answer call block is copied into every chat adapter, and two copies are identical apart from one reply constant** -- .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:490 -- Each adapter builds the same `answerFromChat` call: `stateRoot`, `identity`, `channel`, `conversation`, `actor`, `actionId`, `text`, the `delivered` predicate that scans the queue entries for this item, channel and conversation, and the `answer` closure that calls `answerItem` with `actor`, `surface: 'channel'` and `now`. Telegram's block at `:490-518` and Slack's at `:495-523` differ only in which reply they queue for the exhausted-pair case (a `diff` of the two ranges reports one changed line). Signal (`:346-350`) and WhatsApp (`:425-449`) carry the same shape, and the terminal adapter carries it once more with its own actor source (`channel-terminal.ts:225-235`). A change to the answer contract — a new surface, a new refusal to translate, or a different `delivered` rule — must be made in five places, and the roster gate those calls feed is the security boundary the whole node exists to check.
   Finding class: maintainability
   Scope proof: the duplicated block is `channel-telegram.ts:490-518` against `channel-slack.ts:495-523` (one-line diff), with the same shape at `channel-signal.ts:346-350`, `channel-whatsapp.ts:425-449` and `channel-terminal.ts:225-235`; the shared callee already exists at `channel-approval.ts:525`.
   Affected surface hints: every chat adapter, the roster gate in `answer.ts:287-290`, the approval index's `delivered` rule
   Case: a later change adds a sixth channel or a per-channel scope. The author copies the nearest adapter's block, including its `delivered` predicate, and the new channel silently inherits a rule nobody re-checked against its own queue semantics.
   Fix recommendation: one `answerAsChat` helper beside `answerFromChat` that takes the channel, the link actor, the conversation and the `answerItem` call, and have each adapter supply only its channel constants and reply table.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the shared grammar the adapters call is documented once and used identically: `answerFromChat` owns the press and typed-reply grammar (`channel-approval.ts:523-540`), and the capability matrix owns what each channel may receive (`channel.ts:142-187`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:490]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers adapter structure.

## Integration Evidence

- The one shared seam: every adapter hands the same `{stateRoot, identity, channel, conversation, actor, actionId, text, delivered, answer}` shape to `answerFromChat`, and the answer closure always passes `surface: 'channel'`.
- The capability matrix makes the copies diverge legitimately in one place only: whether a typed reply is accepted is decided by `takesTypedReply` in the shared module, not by the adapter (`channel-approval.ts:508-511`).

## Edge Cases

- The terminal adapter's block is not a copy of the chat block: its actor is the local OS user and it has no pair code, so a shared helper would take the actor as an argument rather than deriving it. Recorded so the fix does not erase that difference.
- The `delivered` predicate is a linear scan of the queue entries on every candidate (`channel-telegram.ts:497-506`). Recorded as a cost, not raised: the scan runs once per reply against a folder of tens of entries.

## Confirmed-Clean Surfaces

- Each adapter's reply table is its own; no adapter re-implements the grammar.
- The pair-code path and the answer path are separate blocks in every adapter, so a change to one does not silently move the other.

## Ruled Out

- "The adapters duplicate the answer decision itself": refuted, the decision lives once in `answerFromChat`; what is copied is the call site and its `delivered` predicate.

## Next Focus

- Dimension: none remaining
- Focus area: the frontier is drained once F-2-009 closes; the next step is the stop decision, which the convergence script computes
- Reason: all three nodes now have all four dimensions covered
- Rotation status: all dimensions complete for F-2-009
- Required evidence: none
- Recovery note: none

Review verdict: PASS
