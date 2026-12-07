# Iteration 6: Replay window and dedupe retention for the seen-key marker (F-2-008)

## Focus

Frontier node F-2-008 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts, .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts): What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live?

The worked case is a code review loop that starts when a ClickUp task moves to a code review status. This iteration reads the queue's folder layout, the marker's naming and the retention config, so the replay-window recommendation rests on what the marker actually is rather than on an assumed cache.

## Actions Taken

1. Read `REQUEST_FOLDERS` and `identityStatePaths` in `state-root.ts` for the queue layout.
2. Read `enqueueRequest` for the marker's creation, name and content.
3. Read `eventDigest` and `deriveRequestId` in `request-record.ts` for the digest input.
4. Read `RetentionConfig` and `DEFAULT_RETENTION` in `repo-config.ts`.
5. Grepped `request-queue.ts` and `request-drain.ts` for any sweep, prune or retention reference.
6. Read `finishRequest` for what happens to a request after it runs.
7. Read the channel transport's own seen marker for a second precedent.

## Findings

1. The request queue has six sibling folders — inbox, tmp, claimed, done, quarantine, seen — and only inbox is watched, so the seen marker sits beside the queue rather than inside the watched folder. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:55]

2. The seen folder resolves to `<stateRoot>/<identityKey>/requests/seen`, so the marker is scoped per repository identity and per user state root, not per bot. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:132] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:136]

3. The marker's file name is `eventDigest(workflowId, idempotencyKey)` — a sha256 over `<workflowId>\0<idempotencyKey>` — and its content is the request id, so one event can reach several bots once each. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:129] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150]

4. The retention config has four bounds — `indexRowsPerIdentity`, `runFoldersPerBot`, `skippedSlotsPerSummary` and `closedNeedsYouPerIdentity` — and none covers the seen folder, so the marker has no retention bound today. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:32]

5. `DEFAULT_RETENTION` is a frozen object of four positive integers, which is the pattern a fifth bound would follow rather than a new config shape. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:87]

6. Neither `request-queue.ts` nor `request-drain.ts` contains a sweep, prune or retention reference, so nothing ever deletes a seen marker and the folder grows for the life of the state root. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143]

7. A finished request moves from claimed to done by rename, so after completion the seen marker is the only durable dedupe record; the done folder is never consulted for dedupe. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:388]

8. The queue module's header states the crash-safety tradeoff explicitly: a crash after the marker and before the rename loses the event rather than running it twice, so the marker is deliberately never cleaned before the rename. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:14]

9. The channel transport keeps a second seen marker named by a sha256 of the message id under the channel folder's own `seen/<channel>/`, which is the same unbounded pattern in a second place. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:556]

10. ClickUp's idempotency key is `{{webhook_id}}:{{history_item_id}}`, stable per delivery, so a marker keyed on it dedupes a re-delivery of the same history item but not a second distinct status change on the same task. [SOURCE: https://developer.clickup.com/docs/webhooks.md]

## Ruled Out

- Treating the marker as a cache with a time-to-live: the marker is the only durable dedupe record once a request reaches done, so expiring it would let a re-delivered event run a second time. A retention bound has to be a count or an age that is longer than any provider's replay window, not a short TTL.
- Deduping on the done folder instead of the marker: the done folder holds requests, not events, and its name is the request id, which is already derived from the marker's key, so reading it would be a slower path to the same answer.
- Adding the bound to `RetentionConfig` without a sweep: the config is read by the status and installer paths, and nothing in the queue reads it, so a bound with no sweep would be a documented promise the runtime does not keep.

## Dead Ends

- Looking for a replay-window constant anywhere in the runtime: there is none. The WhatsApp receiver checks the digest only, with no timestamp tolerance, so the runtime has no replay-window precedent to copy.
- Looking for a marker sweep in the drain: the drain's only folder operations are claim, finish, retry, release and quarantine, so a sweep would be new code rather than a call to an existing one.

## Edge Cases

- Ambiguous input: "replay window" could mean the provider's retry window or the runtime's own tolerance for a re-delivered event. Selected interpretation: the runtime's tolerance, expressed as how long a marker must survive, because the provider's window is not something the runtime controls. Deferred: whether a receiver should also reject a delivery whose timestamp is older than a tolerance, which needs a timestamp in the payload.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:55
- .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:132
- .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:136
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:129
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:14
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:388
- .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:32
- .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:87
- .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:556
- https://developer.clickup.com/docs/webhooks.md

## Assessment

- New information ratio: 1.0
- Questions addressed: What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live?
- Questions answered: What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live?

## Reflection

- What worked and why: grepping for sweep, prune and retention in the two queue modules answered the retention question in one call, because an absence is as decisive as a presence when the search covers the whole module. Reading `finishRequest` established that the marker outlives the request, which is what makes a short TTL unsafe.
- What did not work and why: looking for a replay-window constant cost a call, because the runtime has none. The lesson is to treat a missing constant as a finding rather than as a search failure.
- What I would do differently: read `RetentionConfig` before the queue layout, since the config's four bounds tell you immediately which folders the runtime already bounds and which it does not.

## Recommended Next Focus

Frontier node F-2-009: whether the run record should carry the event id and idempotency key so a run can be traced back to the delivery that started it. This iteration established that the marker is the only durable dedupe record and that it holds the request id, so the next node is where the traceability gap closes or is accepted.
