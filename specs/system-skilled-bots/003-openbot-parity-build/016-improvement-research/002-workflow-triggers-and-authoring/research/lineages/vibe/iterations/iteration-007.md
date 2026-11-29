# Iteration 7: Should the run record carry the event id and idempotency key (F-2-009)

## Focus

Frontier node F-2-009 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts): Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it?

The worked case is a code review loop that starts when a ClickUp task moves to a code review status. This iteration reads the record's own blocks, the seed that fills them and the status projection that consumes them, so the traceability answer is a field-level decision rather than a general wish.

## Actions Taken

1. Read the `RequestJoin` and `DispatchSnapshot` interfaces in `run-record.ts`.
2. Read the record's `FIELD_GROUPS` validation list.
3. Read the `RecordSeed` construction in `runner.ts` for how `requestId`, `firedSlot` and `source` are set.
4. Read the record assembly in `runner.ts` for the `request` and `dispatch` blocks.
5. Read `deriveRequestId` in `request-record.ts` for what the request id encodes.
6. Read the status index's projection of `dispatch.source`.
7. Read `status.ts` for a consumer that branches on the source string.
8. Read the GitHub Actions workflow-run object as the comparable traceability model.

## Findings

1. The run record's `request` block carries `requestId`, `leaseNonce`, `resultEventId`, `firedSlot`, `resumedItemId` and `grant`, but not the idempotency key or the source's event id. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90]

2. The `dispatch` block carries `source` as a free string, set from the queued request's source or from the request kind, so the record names the source but never the event. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1105]

3. The status index projects `source: record.dispatch.source` into its row, so the source is already surfaced to the status surfaces and a new event field would sit beside a field they already read. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:289]

4. The record's validation groups are `identity`, `request`, `dispatch`, `budget`, `posture`, `exit`, `evidence` and `delivery`, so a new field goes inside an existing group and the group list does not change. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:274]

5. The `request` block is built from a `RecordSeed` whose `requestId` is null for a manual or scheduled run, so a new event field would follow the same nullability rather than needing a new convention. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1102]

6. The request id is `rq-` plus the first 32 hex characters of the event digest, so the id alone cannot be reversed to the event id and the record cannot recover the delivery from it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:135]

7. The seen marker holds the request id as its content, so the mapping from event key to request id is one-way: given a request id you cannot find the event key without scanning the whole seen folder. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150]

8. `bots status` filters on `summary.source !== 'schedule'` to find scheduled runs, so the source string is already load-bearing for a status decision and a new event field must not disturb it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:667]

9. GitHub Actions' workflow run object carries an `event` field naming the trigger that started the run, beside `head_sha`, `head_branch` and `run_number`, so the comparable model records the event on the run rather than only on the queue. [SOURCE: https://docs.github.com/en/enterprise-cloud@latest/rest/actions/workflow-runs?apiVersion=2026-03-10]

## Ruled Out

- Recovering the event from the request id: the id is a truncated digest, so it is one-way by construction and no amount of record reading recovers the event key from it.
- Adding the event to `dispatch` instead of `request`: `dispatch` describes when and how late a run fired, and its `source` is already a free string the status surfaces branch on; the event belongs with the request that carried it.
- Making the new field required: a manual or scheduled run has no event, and the record already models that absence as null for `requestId`, so a required field would break every non-queued run.

## Dead Ends

- Looking for an existing event field under another name: the record's `request` block has `resultEventId`, which names the run's own result event, not the delivery that started it. The two are different events and the name collision is the trap.
- Looking for a status surface that already prints the event: the status index projects the source only, so no surface would show a new field without a projection change.

## Edge Cases

- Ambiguous input: "the event id and idempotency key" could mean both fields or the key alone, since the key already contains the event id. Selected interpretation: both, because the key is `<source>:<eventId>` and storing the key alone would force a consumer to split it to recover the source. Deferred: whether the raw delivery body should also be retained, which is a storage question rather than a record question.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90
- .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:274
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1102
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1105
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:135
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150
- .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:289
- .skilled/skills/system-skilled-bots/runtime/lib/status.ts:667
- https://docs.github.com/en/enterprise-cloud@latest/rest/actions/workflow-runs?apiVersion=2026-03-10

## Assessment

- New information ratio: 1.0
- Questions addressed: Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it?
- Questions answered: Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it?

## Reflection

- What worked and why: reading the record's `FIELD_GROUPS` before the interfaces showed that a new field costs no schema change, which turns the question from "can we" into "where". Reading `deriveRequestId` settled the recovery question in one line, because a truncated digest is obviously one-way.
- What did not work and why: the `resultEventId` name nearly read as the delivery event. The lesson is to check whether a similarly named field already means something else before proposing a new one.
- What I would do differently: read the status projection before the record interfaces, since the projection is what decides whether a new field is visible or merely stored.

## Recommended Next Focus

All four depth-2 nodes are now worked and the frontier is at its node cap. The next iteration should open the fourth research area the topic names but no node covers: workflow templates and a recipe gallery, read against the hub's existing feature-catalog convention, so the ranked table can carry a template opportunity with evidence rather than a guess.
