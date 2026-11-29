# Iteration 5 - Frontier node F-1-003: traceability

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-003, depth 1, request pipeline
- Dimension this iteration: traceability
- Operator review focus: the pipeline's headers are the only spec these modules have, so this pass read each header as a contract and checked it against the routing table, the retry table and the field grammar underneath it. Addressed by taking every absolute claim in the six headers ("never", "always", "the only") and finding the branch that could falsify it.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5-21,99-131,146-167,214-311`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:5-21,42-52,305-318`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:5-12,104-136`
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:5-11,120-135,300-362`
- `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:5-10,36-40,334-354`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:5-30,228-265`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Two pipeline headers promise that every refusal is quarantined, while the routing table retries two causes and stops the pass on two more** -- .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:8 -- The drain's header states "A refusal is quarantined with its cause and never retried" (`request-drain.ts:8-9`), and the queue's header states "a refused or exhausted request leaves for `quarantine/` with a reason file, never back into the watched folder" (`request-queue.ts:9-12`). The routing table does neither: `identity-unknown` and `run-folder-refused` stop the whole pass and put the request back (`request-drain.ts:105-106,157-160,285-289`), `executor-unavailable` stops the pass and counts no attempt (`:130,152`), and `lease-held` and `awaiting-resume-hold` count an attempt and return the request to the watched folder (`:113,161,296-300`). The transient set's own comment explains why: those causes lift themselves (`:108-113`). A reader who trusts either header concludes that a request with a transient cause is a permanent refusal.
   Finding class: traceability
   Scope proof: the two absolutes are `request-drain.ts:8-9` and `request-queue.ts:9-12`; the counter-branches are `request-drain.ts:105-106,113,130,152,157-161,285-300`; the retry write back into the watched folder is `request-queue.ts:310-318`.
   Affected surface hints: queue behaviour documentation, `bots drain` reporting, the operator reading a `lease-held` retry as a permanent refusal
   Case: a bot's own run holds the lease when a second request arrives. The drain counts an attempt and returns the request to the watched folder, and the request runs on a later pass; a reader of either header expects it to be quarantined and stops looking for the run.
   Fix recommendation: state the three outcomes the router actually has (done, retry, quarantine) plus the stop-the-pass causes, in both headers, instead of the single "never retried" claim.

## Traceability Checks

- `spec_code` -- status: partial, gateClass: hard, applicable: true -- one header pair contradicts its router; the other four headers' absolutes held: the key is never a body hash (`request-record.ts:5-12` against `:117-136`), a message keeps its line feeds and drops other control characters (`conversation.ts:5-11` against `:127-129`), a draft never lands in a checkout (`skill-proposal.ts:5-10` against `:86-98`), and an answered item's scope and actor land in one write (`answer.ts:19-25` against `:355-366`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:8]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers these module headers.

## Integration Evidence

- `bots drain` prints each line through `formatDrainLine` (`request-drain.ts:182-185`), so the three outcomes the router really produces are the three an operator can see; the header describing two of them is what this finding corrects.
- The stop-the-pass causes reach the CLI as `drain-stopped` with the cause in the detail (`request-drain.ts:285-289`), which is the only surface that tells an operator the request was put back rather than quarantined.

## Edge Cases

- The queue header's "never back into the watched folder" is true for a quarantined or finished request and false only for the retry path, so the finding is scoped to the retry and stop branches rather than to the whole header.
- The `attempts` counter is the one record that tells the two apart at runtime: a retried request carries `attempts + 1` (`request-queue.ts:313`), while a request put back by a stop carries no increment. The docs never name that field for this purpose.

## Confirmed-Clean Surfaces

- Idempotency: the key is `<source>:<event id>` or a caller key, never a body hash, and the derived request id matches the digest the queue reconstructs (`request-record.ts:117-136,231`).
- Conversation reads skip and count a line that does not parse, including a torn last line (`conversation.ts:324-362`).
- A skill proposal's target path is a checkout-relative `.skilled/skills/<name>/SKILL.md` and the record is pinned to the digest read there (`skill-proposal.ts:77,334-354`).

## Ruled Out

- "The answer header's refusal list is the only drift in the pipeline": already reported as R1-P2-002; not re-raised here.
- "The drain's `requestIds` filter can dispatch more than the one chat request it names": refuted, the filter compares the stripped file name against the wanted set (`request-drain.ts:230-232`).

## Next Focus

- Dimension: maintainability
- Focus area: frontier node F-1-003, fourth pass (duplication between the answer, queue and drain modules; dead exports; lock and pause mechanics)
- Reason: traceability is covered for this node; maintainability is the last uncovered dimension
- Rotation status: correctness, security and traceability complete for F-1-003
- Blocked/productive carry-forward: what worked -- reading each "never" as a falsifiable claim and finding the branch; what failed -- no draft of a corrected header was written, since review is read-only
- Required evidence: `request-queue.ts:352-356` dead export, `answer.ts:506-512` blocking pause, the duplicated lock/queue gate between `answer.ts` and `channel-link.ts`
- Recovery note: none

Review verdict: PASS
