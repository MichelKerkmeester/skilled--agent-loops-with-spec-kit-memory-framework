# Iteration 3 - Frontier node F-1-003: security

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-003, depth 1, request pipeline (answer, request-drain, request-queue, request-record, conversation, skill-proposal)
- Dimension this iteration: security
- Operator review focus: the pipeline is the one place a person's words and an operator's grant become a dispatched run, so this pass asked where the boundary between untrusted text and trusted state actually sits, and whether a record a second phase writes can be made to say something the code would refuse. Addressed by auditing the secret path, the path-segment grammar at every join, the lock and file modes, and the prompt-fence escape.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:267-432,438-647` (gate order, secret refusal, lock, record stamp)
- `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:156-180,299-370,440-501` (secret and hidden-character refusal, pin)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:84-154,243-361` (file mode, temp-rename, quarantine)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:142-233` (field validation)
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:120-135,476-540` (control-character strip, prompt fence, secret check)
- Context read for traceability: `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:172-193,251-299`, `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:189-260,292-304`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:97-104`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:488-518`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:493-523`

## Findings - New

### P0 Findings

None.

### P1 Findings

None. Every candidate this pass either had a guard the first reading missed or rests on a same-user write the state root's file modes already bound; both outcomes are recorded under Ruled Out so the next pass does not re-derive them.

### P2 Findings

None this iteration. The clean result is recorded under Confirmed-Clean Surfaces with the evidence that proves each one, so a later pass can tell a verified absence from an unexamined one.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the module headers' security claims hold where they were tested: the answer is secret-checked before it is stored (`answer.ts:12-13` against `:341-346`), the refusal names the key and never the value (`:263-264` against `:346`), and the queue keeps only complete requests in the watched folder (`request-queue.ts:9-12` against `:129-154`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:346]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- the packet's checklist has no security row for the runtime modules; the phase packets that own these modules were not audited for their own checklist claims this iteration.

## Integration Evidence

- Roster gate, both surfaces: `isApprover` returns `roster-missing`, `not-approver` or `approver` (`channel-link.ts:97-104`); `answer.ts:287-290` refuses a missing roster on the channel surface only and refuses `not-approver` on both. Every chat adapter answers with `surface: 'channel'` and the actor the link recorded (`channel-telegram.ts:490-516`, `channel-slack.ts:493-520`, and the same shape in the terminal, signal and whatsapp adapters).
- Prompt fence: `escapeReservedTags` rewrites the opening `<` of every one of `memory`, `skill_content`, `conversation`, `human` and `bot`, with or without a closing slash, in any case (`memory.ts:177-179`), and the conversation block escapes at render time only so the stored file keeps the text verbatim (`conversation.ts:486-496`, `:504-507`).
- Memory cap on the retry path: `appendMemoryEntry` re-runs `checkMemoryAppend` itself (`memory.ts:282-288`), so the settle retry that skips the precheck at `answer.ts:350` still cannot pass the entry or byte bound.

## Edge Cases

- The link-actor model: a chat answers as the actor its one-time code linked, not as the per-message sender. In a group chat, one participant's link therefore authorizes every participant's press. Recorded as a product risk, not a finding, because `channel-link.ts:97-104` states exactly this rule and the adapters implement it unchanged; raising it as a defect would contradict the module's own contract, and changing it is a product decision, not a review fix.

## Confirmed-Clean Surfaces

- The answer's secret refusal names `secret.kind` and `secret.name` and never the value (`answer.ts:346`), and an unreadable vault refuses the answer rather than checking the environment alone (`answer.ts:341-343`).
- Every path segment joined into a path is checked: `isSafeSegment(input.itemId)` before the lock (`answer.ts:292`), `isSafeSegment(input.runId)` before any proposal read (`skill-proposal.ts:336`), the request file name must equal `<id>.json` (`request-queue.ts:291`), and an item's `id`/`runId` must be one safe segment (`needs-you.ts:198`).
- The item lock is created with `wx` at mode `0o600`, and a stale lock is reclaimed only by rename and only after the pid, the nonce and the age are weighed, so a reclaimed owner can never delete the next owner's lock (`answer.ts:531-623`).
- Queue files are written through `tmp/` at mode `0o600` and moved by a single rename, so the watched folder holds no partial file (`request-queue.ts:51,89-99,129-153`).
- The conversation block is fenced, labelled untrusted on the line after its opening tag, capped, and escaped (`conversation.ts:46-52,485-507`); the human message is secret-checked before it is appended (`conversation.ts:528-540`).
- `validateRequest` refuses an unknown key, a relative target path, a non-identity target and an id that does not match its own digest (`request-record.ts:197-233`).

## Ruled Out

- "An item's `runId` can traverse outside the state root because `proposalFile` and `readRunRecord` join it": refuted. `needs-you.ts:198` requires `id === runId` and `isSafeSegment(id)`, so a stored item cannot carry a traversing run id.
- "A precheck that is skipped on the settle retry lets a proposal past the memory bound": refuted. `appendMemoryEntry` re-checks inside itself (`memory.ts:282-288`).
- "`readQuarantineReasons` parses reason files without a guard, so a torn file breaks the status reader": the parse is unguarded (`request-queue.ts:352-356`), but the function has no production caller, so the exposure is a dead export, not a reachable crash. Carried to a maintainability pass rather than raised here.
- "A chat message can close its own conversation block": refuted. The escape covers the reserved tokens with an optional closing slash, any case, and a lookahead for space, `>`, `/` or end (`memory.ts:177-179`), and the render replaces line feeds so one message stays one line (`conversation.ts:496`).

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-1-003, third pass (does each module's header name the refusals and fields the code has, and do the phase packets' claims match these modules)
- Reason: security is covered for this node and found nothing active; traceability is the next uncovered dimension
- Rotation status: correctness and security complete for F-1-003
- Blocked/productive carry-forward: what worked -- reading each guard at its join rather than trusting the docblock, which refuted two candidates; what failed -- no adversarial execution of the queue or the lock, so concurrency claims rest on the code's own stated reasoning
- Required evidence: `answer.ts:258-265` refusal list, `request-drain.ts:5-21` routing claims, `skill-proposal.ts:5-10` proposal-never-in-checkout claim
- Recovery note: none

Review verdict: PASS
