# Iteration 1 - Frontier node F-1-003: correctness

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-003, depth 1, scope answer.ts, request-drain.ts, request-queue.ts, request-record.ts, conversation.ts, skill-proposal.ts
- Dimension this iteration: correctness
- Operator review focus: reviewed the request pipeline as one artifact written by several phases (006 answer, 010 conversation, 009 proposals, 011 delivery) and looked for a record two of them both write, for a doc that names a field or refusal the code lacks, and for a test that asserts a stale shape. Addressed by tracing the answered item, the resume request, the run record and the conversation file as one chain, and by checking each module header's stated contract against its body.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:1-647`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:1-311`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:1-361`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:1-233`
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:1-589`
- `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:1-501`
- Context read for traceability, not review targets: `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:274-277,445-494`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1620-1655`, `.skilled/bin/bots.cjs:657-681,752-770,2238-2258`, `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:90-94`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:97-104`, `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:362-375`, `.skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md:24`

## Findings - New

### P0 Findings

None. No correctness failure was confirmed at P0 severity in this node.

### P1 Findings

None. Every candidate considered either sat outside a reachable call path or had a documented and durable recovery; the ones rejected are recorded under Ruled Out and Edge Cases rather than raised.

### P2 Findings

1. **A chat transcript loses an earlier unanswered message's no-reply marker as soon as any later bot reply lands** -- .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:369 -- `unansweredIds` keeps one pending set and calls `pending.clear()` on every bot message, so it returns only the human messages that follow the last bot message. A human message that never got a reply because the process died between the append and the enqueue stops being reported the moment a later exchange completes, which is exactly the state the function's own doc says it exists to report (`conversation.ts:364-368`), and `bots transcript` renders that marker through `bots.cjs:767`.
   Finding class: correctness
   Scope proof: `conversation.ts:369-379` returns the degraded set; `conversation.ts:364-368` states the crash-recovery purpose; `bots.cjs:763-767` is the only production consumer and prints `(no reply yet)` from this set; `conversation.vitest.ts:187-188` covers one human message with and without a reply, so the masking case is untested.
   Affected surface hints: `bots transcript`, `bots chat` transcript pane, the conversation file's own recovery story after a crash between append and enqueue
   Case: append human message A, lose the process before its request is enqueued, then send message B from a second sitting and let B's run reply. A human message with no reply is a state the file already holds, and one reply erases A's marker even though A was never answered.
   Fix recommendation: close pending entries per reply instead of clearing the whole set, or keep entries whose id predates the bot message that follows more than one human message.

2. **`answerItem`'s documented refusal list omits two refusals the function actually returns** -- .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:264 -- The `@returns` paragraph enumerates `answer-empty`, `scope-invalid`, `actor-invalid`, `surface-invalid`, `answer-not-approver`, `channel-roster-missing`, `item-unknown`, `item-busy`, `item-expired`, `item-answered-differently`, `answer-secret`, `review-answer-invalid`, `memory-full`, `memory-secret`, `proposal-stale` "or a queue refusal", but the body also returns `secret-store-unreadable` when the vault cannot be read (`answer.ts:343`), and passes through `item-invalid`/`item-unreadable` from `readNeedsYouItem` (`answer.ts:321-324`). An operator sees the undocumented reasons verbatim, because the CLI prints `bots: <reason>: <detail>` for any reason it does not special-case (`bots.cjs:573-579`), and the vault catalog documents `secret-store-unreadable` for the `bots secret` verbs only (`feature-catalog/vault/secret-vault.md:24`).
   Finding class: traceability
   Scope proof: the enumeration is `answer.ts:258-265`; the unlisted return is `answer.ts:341-346`; the second is `answer.ts:320-325`; the CLI rendering is `bots.cjs:573-579`.
   Affected surface hints: `bots answer` refusal output, the approval-ladder reference a reader uses to triage a refusal, the vault catalog's refusal table
   Case: an operator answers an item on a host whose keychain is locked. The command exits 4 with `bots: secret-store-unreadable: the vault could not be read`, a reason the function contract and its refusal list never name.
   Fix recommendation: add both reasons to the `@returns` list, or point the list at the vault catalog's refusal table so the two surfaces cannot drift.

## Traceability Checks

- `spec_code` -- status: partial, gateClass: hard, applicable: true -- the module headers state the behaviour, and two headers claim more than the body delivers: the crash-recovery marker purpose at `conversation.ts:364-368` against `conversation.ts:369-379`, and the refusal list at `answer.ts:258-265` against `answer.ts:341-346`. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:369]`, `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:264]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers `runtime/lib` module behaviour; the packet's acceptance criteria are exercised through the phase packets, which this iteration did not audit.
- `feature_catalog_code` -- status: partial, gateClass: soft, applicable: true -- `feature-catalog/vault/secret-vault.md:24` names `secret-store-unreadable` for `bots secret`, and the answer path reuses that reason without a catalog row naming it for `bots answer`. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md:24]`.

## Integration Evidence

- Resume-to-conversation chain, checked end to end and confirmed working: the parked run stamps `conversationId` on the item (`runner.ts:1624-1650`), the answer carries it on the resume request (`answer.ts:414-419`), the drain hands it to the run (`request-drain.ts:266-268`) and appends the bot message to that conversation (`request-drain.ts:192-207`, `:293`, `:305`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:266]`.
- Review items do not wedge a bot's unattended runs: the hold predicates filter `kind === 'decision'` (`needs-you.ts:449-453`, `:483-491`), so the request id a review item records with no queued request behind it (`answer.ts:375-383`) is inert. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:487]`.
- Roster gate: `isApprover` runs before the lock and before any write (`answer.ts:287-290`); the channel surface refuses a missing roster and the terminal surface does not (`channel-link.ts:97-104`). Every chat adapter passes `surface: 'channel'` (`channel-terminal.ts:230`, `channel-telegram.ts:515`, `channel-slack.ts:519`, `channel-signal.ts:294`, `channel-whatsapp.ts:450`), which is what makes that refusal reachable. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:288]`.

## Edge Cases

- The review-item scope override: `answer.ts:328-329` lets a review item's claim decide the recorded scope, so `confirm --scope deny` records `once`. Recorded here rather than raised because the code comments state the rule and a test asserts it (`answer.vitest.ts:380`), so it is intended behaviour, not drift.
- The `resume: false` branch is not reachable from the CLI: the `answer` verb parses only `as` and `scope` (`bots.cjs:178`), so the only production caller is `bots enable` answering a fatigue item with the fixed text `enabled` (`bots.cjs:2242-2247`). A second, different answer through that branch reports `reviewed` without writing (`answer.ts:386-406`); impact is bounded because nothing reads that item's text, so it is recorded as a watched risk, not a finding.
- `drainQueue` returns a refusal without a partial report when a pass stops on an environment fault (`request-drain.ts:285-289`). The moves it already made are durable, so no state is wrong; only the printed report is short. Recorded, not raised.

## Confirmed-Clean Surfaces

- Queue transitions are single renames with a claim that only one consumer can win, and the retry bound is three total attempts (`request-queue.ts:129-154`, `:271-273`, `:346-349`).
- Request records validate every field on read, including the derived id, so a hand-edited record cannot masquerade as another request (`request-record.ts:197-233`).
- Item locking reclaims a stale lock by rename and never deletes a lock another answer holds (`answer.ts:524-623`).
- The skill-proposal pin refuses a target that changed, a target that appeared and a target that vanished, and a damaged proposal settles nothing rather than refusing every answer (`skill-proposal.ts:440-457`, `:466-494`).

## Ruled Out

- "A review item's answer can overwrite an already recorded decision through `--no-resume`": no CLI flag exposes the branch, and the one production caller passes a fixed text, so the route is not in reach.
- "A crash between the seen-key marker and the inbox rename loses a request": documented as the chosen trade at `request-queue.ts:14-16` and `:149`, so it is a decision, not drift.
- "A review item's request id makes the bot wait for a resume that never runs": refuted, because both hold predicates exclude review kinds (`needs-you.ts:449-453`, `:483-491`).

## Next Focus

- Dimension: security
- Focus area: frontier node F-1-003, second pass (secret handling, path segments, lock and grant trust boundaries in answer.ts and skill-proposal.ts)
- Reason: correctness is now covered for the node; the frontier registry carries security next
- Rotation status: correctness complete for F-1-003
- Blocked/productive carry-forward: what worked -- reading the module header as the contract and each consumer call site as reach; what failed -- no runtime execution of the pipeline, so behaviour was proved by call-path reading only
- Required evidence: `answer.ts:341-346` secret collection, `skill-proposal.ts:163`, `:302-316`, `:334-354` hidden-character and secret refusal, `request-record.ts:212-231` path and identity validation
- Recovery note: none

Review verdict: PASS
