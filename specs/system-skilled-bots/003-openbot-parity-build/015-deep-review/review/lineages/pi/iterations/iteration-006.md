# Iteration 6 - Frontier node F-1-003: maintainability

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-003, depth 1, request pipeline
- Dimension this iteration: maintainability
- Operator review focus: the pipeline is the code two later phases extend, so this pass asked what the next change costs: how many places must agree for one rule, and which exports exist for a caller that never arrived. Addressed by counting the copies of the resume-id rule and by checking each exported helper against its callers.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:319-432,434-647`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:346-361`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:87-102`
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:84-88`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:112-131`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The resume-id write and the generation stamp are copied three times inside one function, and the review copy records an id no request backs** -- .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:375 -- `answerLocked` writes `resumeRequestId` and then the generation stamp in three places: the review branch (`answer.ts:375-383`), the no-resume branch (`:386-407`) and the queued branch (`:424-431`). The first and second derive the same id with the same fallback expression (`:376` and `:388`), and all three repeat the `if (item.resumeRequestId === null) { writeNeedsYouItem(...) ; changed = true }` shape. A change to the stamp rule, or to when the id is written, must be made in three places, and the review copy is the one that records a request id with no queue entry behind it, which only the hold predicate's kind filter makes harmless (`needs-you.ts:483-491`).
   Finding class: maintainability
   Scope proof: the three copies are `answer.ts:375-383`, `:386-407`, `:424-431`; the duplicated fallback expression is `:376` and `:388`; the invariant that makes the review copy safe is `needs-you.ts:486-491`.
   Affected surface hints: `bots answer`, the item record, the resume hold predicate
   Case: a later change decides the generation stamp should move only when a request is actually queued. The reviewer finds three stamp calls and must decide which two to remove, and the review branch is the one whose id never named a request.
   Fix recommendation: one small helper that writes the id and moves the stamp, called with a flag for "queued" so the review branch's no-request case is explicit rather than incidental.

2. **`readQuarantineReasons` is exported with no caller, and it parses every reason file without a guard** -- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:351 -- The helper's doc says it exists "for a status reader or a test" (`request-queue.ts:351`), but no non-test file calls it, so the only consumer is the test suite. It also `JSON.parse`s each reason file directly (`:355`), so the first caller that does arrive inherits a throw on one damaged file where every other read in this module returns a named refusal.
   Finding class: maintainability
   Scope proof: the export and its doc are `request-queue.ts:351-356`; a search over the skill's runtime and CLI sources finds no caller outside tests; every sibling read in the module returns a `Result` instead (`request-queue.ts:275-293,320-344`).
   Affected surface hints: quarantine reporting, `bots status` or `bots inbox` if either ever lists quarantine reasons
   Case: a status reader is wired to this helper, one reason file is half-written by hand, and the reader throws where the module's own convention is to return `request-unreadable`.
   Fix recommendation: return a `Result` with a per-file skip count, or keep the helper unexported and let a future reader add the guard with its first caller.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the module headers' structural claims hold: the item lock stays beside the item (`answer.ts:460-463`), the queue's files move by rename only (`request-queue.ts:101-111`), and the answer's writes happen while the lock is held (`answer.ts:296-300`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:375]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers these module internals.

## Integration Evidence

- The three-branch shape reaches `bots answer` as three statuses (`enqueued`, `duplicate`, `reviewed`) printed at `bots.cjs:674-681`, so the branches are user-visible and any consolidation must preserve all three.
- `readQuarantineReasons` is not reachable from the CLI: the `inbox` verb lists items, not quarantine reasons (`bots.cjs:2156-2194`).

## Edge Cases

- The `pause` helper blocks the thread with `Atomics.wait` on a shared buffer (`answer.ts:506-512`). Recorded, not raised: the comment states it is deliberate so `answerItem` stays synchronous, and changing it would change every caller's contract.
- Three modules keep their own closed-record key list (`request-record.ts:87-102`, `conversation.ts:85`, `needs-you.ts:112-131`). Recorded, not raised: the lists differ in content and each is paired with its own validator, so a shared helper would have to carry three shapes and save little.

## Confirmed-Clean Surfaces

- Lock acquisition, staleness and release are one loop with the nonce checks in one place (`answer.ts:524-623`).
- The queue's move/claim/finish/retry/quarantine helpers all take the folder set once and return `Result` (`request-queue.ts:101-111,266-344`).
- The request record's field list is written once and validated once (`request-record.ts:87-102,197-233`).

## Ruled Out

- "The duplicated stamp block can lose a generation": refuted, every branch that writes the item sets `changed` and every branch that sets it calls the stamp (`answer.ts:365,369,382,395,404,405,430`).
- "`readQuarantineReasons` is dead code that can be removed outright": it is used by the test suite, so removal is a decision about test coverage rather than a no-op.

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-1-008, third pass (docs naming verbs, flags, fields and files the code lacks)
- Reason: F-1-003 now has all four dimensions covered; the next open node dimension is F-1-008's traceability
- Rotation status: all four dimensions covered for F-1-003
- Blocked/productive carry-forward: what worked -- counting copies of one rule and checking exports against callers; what failed -- no consolidation was attempted, since review is read-only
- Required evidence: `bots-run`, `bots-status`, `bots-schedule` references, `feature-catalog/*` entries whose verbs changed in phase 011
- Recovery note: none

Review verdict: PASS
