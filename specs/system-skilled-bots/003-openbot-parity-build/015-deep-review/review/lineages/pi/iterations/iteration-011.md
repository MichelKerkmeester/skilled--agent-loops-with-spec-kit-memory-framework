# Iteration 11 - Frontier node F-2-009: traceability

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-2-009, depth 2, the five chat adapters
- Dimension this iteration: traceability
- Operator review focus: a doc that promises a channel can answer a prompt by number, or that a channel is linkable, is only true if the capability matrix says so, so this pass checked each promise against the matrix and each configurable channel name against the CLI. Addressed by diffing `CAPABILITY_MATRIX` and `CONFIGURED_CHANNELS` against `bots-run/references/messaging-channels.md` and playbook scenario BOT-033.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:142-205` (capability matrix, descriptors, intent map)
- `.skilled/skills/system-skilled-bots/bots-run/references/messaging-channels.md:28-50,96,160-200`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md:1-100`
- Context read: `.skilled/bin/bots.cjs:151-154,339-345`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

None. The capability claims, the linkable channel list and the playbook's numbered-reply claim all match the code.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- every capability claim the docs make holds: the terminal, Signal and WhatsApp declare `numberedReply: true` with `buttons: false`, and Telegram and Slack declare the inverse (`channel.ts:142-187`), which is exactly the grammar split the playbook's BOT-033 states. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:143]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers the channel docs.
- `feature_catalog_code` -- status: pass, gateClass: soft, applicable: true -- `CONFIGURED_CHANNELS` names the four linkable chat channels (`channel.ts:249`) and the CLI refuses a link for any other name with that list in the message (`bots.cjs:151,342`); the terminal is a listen transport only (`bots.cjs:154`) and no doc asks to link it.
- `playbook_capability` -- status: pass, gateClass: soft, applicable: true -- scenario BOT-033 proves the numbered reply on the terminal transport and states that Signal and WhatsApp share that grammar, which the matrix confirms (`channel-link-and-reply.md:19` against `channel.ts:172-187`).

## Integration Evidence

- The link refusal the docs quote is the refusal the CLI emits: `bots channel link <channel> --as <actor>` refuses a non-roster actor with `answer-not-approver` and exit 4 (`messaging-channels.md:46` against `channel-link.ts:372-378` and the CLI's refused exit code).
- The pair-code message the docs quote ("Linked. This chat now answers as <actor>.") is produced by the pair path the scenario drives, and the scenario checks the six-digit code and its actor binding from `links.json` rather than trusting the text.

## Edge Cases

- A WhatsApp prompt sent outside the 24-hour window is documented as a `failed` delivery whose index entry is gone so a reply cannot answer it (`messaging-channels.md:197`), which matches the answer path's `delivered` filter. Recorded as verified, not raised.
- The terminal transport is in `LISTEN_CHANNELS` but not in `CHANNEL_NAMES`, so `bots channel link terminal` is refused. Recorded, not raised: the terminal needs no account and no link, and no doc names that command.

## Confirmed-Clean Surfaces

- The five adapters' capability rows are complete and each transport's chunk limit and ack policy is stated once in `CHANNEL_DESCRIPTORS` (`channel.ts:190-196`).
- The intent-to-capability map refuses an undeclared operation before any I/O (`channel.ts:199-201`).
- The playbook's channel scenarios name what they cannot prove (a real provider account) instead of implying coverage (`channel-link-and-reply.md:21`).

## Ruled Out

- "A doc tells an operator to link the terminal channel": refuted, no doc names that command.
- "The playbook asserts a numbered reply on a buttons channel": refuted, BOT-033 names the terminal transport and says Signal and WhatsApp share the grammar.

## Next Focus

- Dimension: maintainability
- Focus area: frontier node F-2-009, fourth pass (the answer block copied across the adapters, the `answerAs` wrapper, per-adapter reply tables)
- Reason: traceability is covered for this node; maintainability is the last uncovered dimension
- Rotation status: correctness, security and traceability complete for F-2-009
- Required evidence: the answer call block in each adapter, the `answerAs` helper, the reply tables per adapter
- Recovery note: none

Review verdict: PASS
