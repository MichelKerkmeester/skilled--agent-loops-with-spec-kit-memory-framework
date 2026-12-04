# Review Iteration 2

## Dispatcher

- Run: `fanout-luna-1796339596530-y6lz3k`; lineage mode: `new`; generation: 1.
- Target: the six files in `review-scope-files.txt`, bound before review.
- Review dimension: security.
- Operator review focus: examined request validation and enqueue/claim/drain boundaries, plus first-run setup checks and the provenance and reversal of setup writes.
- Status: complete for this iteration.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:218` — request construction, validation, event-field rendering, and path storage.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:155` — enqueue, dedupe marker, and request path capture.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:343` — identity comparison and execution of claimed requests.
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:234` — allowed checkout file paths and symlink checks.
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1202` — removal planning from recorded undo data.
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1273` — confirmed removal execution.
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:153` — setup record shape validation.
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:359` — step checks, application, and undo persistence.
- `review-scope-files.txt:1` — pre-bound scope and file order.
- `deep-review-config.json:1` — dimensions, iteration cap, and lineage identity.
- `steer.md` — checked before review; absent.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Drain can run a queued request from a different checkout sharing its identity** — `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388` — Enqueue stores the originating checkout path in `request.target.path`, and `RequestTarget` describes it as where the request is meant to run. The drain compares only normalized identity, then passes its own `input.checkoutRoot` to the runner. Since a committed identity is documented as following the file into forks, two distinct checkouts can share the identity and queue; a drain in the other checkout can run that checkout's bot definition for the queued request.
   - Finding class: security.
   - Scope proof: all cited behavior is in the six pre-bound review files.
   - Affected surface hints: request enqueue-to-drain routing; checkout identity; bot definition selection.
   - Case: enqueue in checkout A, then let a drain in checkout B with the same committed identity claim the shared request while B has a different bot definition; the run receives B's checkout root.
   - Claim adjudication: `{"type":"hunter_skeptic_referee","claim":"A request can be dispatched against a different checkout from the one whose path the request records when both checkouts share an identity.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:44",".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:211",".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:320",".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388",".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:397"],"counterevidenceSought":"Searched every target.path use in the six-file scope and read the enqueue, identity, and drain branches. Enqueue records the checkout path; the drain never compares or consumes it. The identity contract explicitly says committed identities follow files into forks.","alternativeExplanation":"The queue may intentionally be shared by identity and the path may be provenance only. That interpretation conflicts with RequestTarget's stated meaning and leaves no path-binding invariant in the reviewed drain.","finalSeverity":"P1","confidence":0.86,"downgradeTrigger":"Downgrade if a governing contract proves target.path is provenance-only and that every checkout sharing an identity is intentionally interchangeable for request execution."}`

### P2 Findings

2. **Setup record validation accepts a job undo without its required id** — `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:160` — The validator accepts any undo object with a string `kind`, although the declared `job` undo also requires an `id`. A record containing `undo: {"kind":"job"}` therefore passes `readSetupRecord`; removal then builds `bots schedule uninstall undefined` and passes an undefined id to the job uninstaller instead of refusing the malformed record.
   - Finding class: correctness.
   - Scope proof: the incomplete shape check and its first-run removal consumer are both in the pre-bound files.
   - Affected surface hints: setup state validation; first-run removal plan; job undo record.
   - Case: a parseable setup record has a first-run step whose undo is `{"kind":"job"}` with no `id`; `--remove` accepts it and presents an invalid uninstall action.

## Traceability Checks

- No traceability protocol was run in this security iteration. Core `spec_code` and `checklist_evidence` checks remain for the traceability iteration.
- No integration surface was reviewed for code behavior; no `integrationEvidence` claim is made.

## Integration Evidence

No named integration surface was reviewed in this iteration.

## Edge Cases

- The P1 candidate received a Hunter/Skeptic/Referee pass. Hunter identified the unused recorded path and same-identity fork case. Skeptic considered identity-only queue sharing intentional; the explicit target-path contract and lack of any path use in the drain leave that explanation insufficient. Referee retained P1 because execution context can change, while limiting confidence to 0.86 because supported cross-checkout semantics are not stated in the reviewed files.
- The P2 setup-record finding is limited to parseable but schema-invalid undo data; downstream uninstaller behavior was not read because it is outside the declared review target.
- Maintainability remains uncovered because the four configured dimensions exceed the three-iteration cap.
- There was no lineage steer file to add an operator ruling.

## Confirmed-Clean Surfaces

- Request records validate the request object, restrict the target path to absolute paths, derive the request id from workflow and idempotency key, and render only allow-listed own event fields (`request-record.ts:259-330`).
- The first-run file helper permits only `bots/config.json` or a safe bot definition path, and rejects symlinks in the checked `bots` path components (`first-run-setup.ts:234-255`).
- Setup changes are recorded under a state lock; live checks preserve setup provenance and its undo information (`setup-steps.ts:236-255`, `setup-steps.ts:287-311`).
- First-run removal walks the recorded plan in reverse, checks hashes before repository file removal or trimming, and asks for confirmation before executing listed actions (`first-run-setup.ts:1202-1245`, `first-run-setup.ts:1282-1321`).

## Ruled Out

- No path traversal through a recorded repository file undo was established: `checkoutFile` rejects paths outside the allowed config and bot-definition forms before removal uses them.
- No state-loss issue was established in the setup step writer's checked/apply path; it rereads and writes the record under the setup lock, and persists the apply result before reporting failure or waiting.
- Event rendering call sites outside the six-file scope were not inspected, so no broader prompt-injection claim is made from the renderer alone.

## Next Focus

- Dimension: traceability.
- Focus area: compare scoped runtime behavior with the spec, task checklist, acceptance criteria, and named routing surfaces.
- Reason: complete both core traceability protocols and capture where packet scaffolds block a source-of-truth comparison.
- Rotation status: new dimension; correctness and security reviewed once each.
- Blocked/productive carry-forward: productive approach was tracing stored request metadata into the drain consumer and comparing typed undo shapes with their removal consumer; no approach is blocked.
- Required evidence: inspect `spec_code`, `checklist_evidence`, exact packet placeholders, and the scoped implementation lines relevant to each protocol.

Review verdict: CONDITIONAL
