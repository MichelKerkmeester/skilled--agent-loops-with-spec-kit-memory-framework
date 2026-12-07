# Review Iteration 001 — Correctness

## Dispatcher

- Lineage: fanout-glm-1796339596530-y6lz3k (generation 1, lineageMode new), parent session 2026-12-03T23:12:24Z
- Iteration 1 of 3, stopPolicy max-iterations, convergenceThreshold 0.1 (telemetry before the cap)
- Dimension: correctness
- Operator review focus (addressed this iteration): verb and option parsing in bots.cjs, the per-verb lazy module loading and the empty-drain fast path, exit codes per outcome, and request enqueue, claim and drain. Every finding below is tied to file:line; no style findings are reported. First-run setup steps and their undo records are deferred to the setup-focused passes (iterations 2–3).
- Execution: performed in-process by this lineage's own executor (cli-pi, glm-5.3-flash); no nested dispatch was used or attempted.

## Files Reviewed

- [SOURCE: .skilled/bin/bots.cjs:237] VERB_SPECS verb/option table
- [SOURCE: .skilled/bin/bots.cjs:300] missingValue and [SOURCE: .skilled/bin/bots.cjs:549] parseArgs
- [SOURCE: .skilled/bin/bots.cjs:334] checkActorOptions, [SOURCE: .skilled/bin/bots.cjs:364] checkRemember, [SOURCE: .skilled/bin/bots.cjs:381] checkWith, [SOURCE: .skilled/bin/bots.cjs:397] checkEnqueue, [SOURCE: .skilled/bin/bots.cjs:414] checkChat
- [SOURCE: .skilled/bin/bots.cjs:741] LIGHT_VERBS / loadLight lazy loading, [SOURCE: .skilled/bin/bots.cjs:846] drainVerb with the empty-drain fast path at [SOURCE: .skilled/bin/bots.cjs:861]
- [SOURCE: .skilled/bin/bots.cjs:3263] main() dispatch head, child-write refusals, entry point at [SOURCE: .skilled/bin/bots.cjs:3515]
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:343] drainQueue and routing at [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:169]
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:155] enqueueRequest, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:415] claimRequest, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:479] retryRequest, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:520] atRetryBound
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:218] buildRequest and [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:259] validateRequest
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39] EXIT_CODES (exit codes per outcome)

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Malformed-request drain line keeps the `.json` suffix in its requestId** -- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:384] -- When a watched-folder entry cannot be parsed or validated, the drain pushes `requestId: name` (the file name, e.g. `rq-x.json`), while the orphaned-claim branch strips the suffix ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:363]), the lost-claim branch strips it ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:374]), and every run-based line uses the parsed request's bare id ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:448]). `formatDrainLine` prints the id verbatim ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:206]), and the quarantine reader names the same entry without the suffix ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:535]), so one malformed entry carries two different names across surfaces.
   Case: put `not json` into the watched folder as `rq-x.json` and run `bots drain` — stdout prints `rq-x.json quarantined: malformed-request` while `bots status` quarantine grouping reports the same entry as `rq-x`; a script joining drain lines to quarantine groups finds no match.
   Finding class: instance-only
   Scope proof: grep of request-drain.ts shows the suffix stripped at lines 363 and 374 and kept only at 384; request-queue.ts:535 strips it for quarantine grouping, so the instance is confined to this one push.
   Affected surface hints: bots drain stdout parsing; bots status quarantine grouping
   Original rating context: none (rated P2 directly)

2. **`enqueue` refuses extra positionals with a misleading "needs a bot id" message** -- [SOURCE: .skilled/bin/bots.cjs:404] -- `checkEnqueue` collapses every wrong-arity case into `enqueue needs a bot id`, including the case where a bot id was given and the extra arguments are the actual problem. The `--` end-of-options marker makes any following tokens positional ([SOURCE: .skilled/bin/bots.cjs:555]), so `bots enqueue mybot -- --source cron` parses as ids `[mybot, --source, cron]` and refuses with "enqueue needs a bot id" even though `mybot` was supplied — a misleading refusal, which the operator focus names as reportable.
   Case: run `bots enqueue mybot -- --source cron` — the CLI exits 2 with `bots: enqueue needs a bot id` although a bot id is present; the message names the wrong problem, so a caller diagnosing the failure chases the id instead of the stray positionals.
   Finding class: instance-only
   Scope proof: checkEnqueue (bots.cjs:397-410) has exactly one arity branch (line 404) covering ids.length !== 1; the same message also fires for the two-id case `bots enqueue a b`, so the message is the only text either case can produce.
   Affected surface hints: bots enqueue CLI refusal path
   Original rating context: none (rated P2 directly)

## Confirmed-Clean Surfaces

- **Empty-drain fast path equivalence** (focus item). [SOURCE: .skilled/bin/bots.cjs:861] returns 0 when claimed and inbox are both empty. The full drain resolves its context under `resolveEnv ?? env` ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:346]), the same environment the fast path resolves with ([SOURCE: .skilled/bin/bots.cjs:863]), so both read the same state root and identity. With both folders empty, `drainQueue` would quarantine nothing (orphan pass needs a claimed entry), dispatch nothing, and report `{lines: [], claimedAtStart: [], remaining: 0}`, from which `drainVerb` prints nothing and returns 0 ([SOURCE: .skilled/bin/bots.cjs:874] through [SOURCE: .skilled/bin/bots.cjs:887]) — identical observable behavior. A failed context resolution falls through to the full drain, so `identity-unknown` still surfaces with its refusal and exit 4. Verified, not assumed.
- **Claim exclusivity** (focus item). [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:415] writes an owner sidecar with `wx` before the rename, and only one rename out of the watched folder wins ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:8]). A losing claimer removes a sidecar only after reading a dead or absent pid ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:396]), so a live claimer's sidecar is never removed by a rival. The crash windows (marker before rename) lose an event rather than double-running, which the module header documents as intentional ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:14]).
- **Retry bound arithmetic.** [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:520] `attempts + 1 >= 3` quarantines on the third failed attempt, and `retryRequest` increments attempts ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:482]), so a request runs at most three times — matching the constant's comment.
- **Request identity binding.** [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:293] refuses a record whose `id` does not equal `requestIdFor(workflowId, idempotencyKey)`, closing the rename-a-request-into-another-id path; [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:456] refuses a claimed file whose name does not match its id.
- **Exit codes per outcome** (focus item). [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39] defines completed=0, runFailure=1, usage=2, recursionGuard=3, refused=4, awaitingDecision=5. Verified wiring: parse errors and child-write refusals exit 2 ([SOURCE: .skilled/bin/bots.cjs:3315], [SOURCE: .skilled/bin/bots.cjs:3334]); enqueue shape errors exit 2, queue refusals 4 ([SOURCE: .skilled/bin/bots.cjs:840]); drain-stopped exits 1, other drain refusals 4, remaining requests 1 ([SOURCE: .skilled/bin/bots.cjs:872], [SOURCE: .skilled/bin/bots.cjs:885]); run outcomes map through [SOURCE: .skilled/bin/bots.cjs:3405] `runner.exitCodeFor(outcome)`.
- **Per-verb lazy loading** (focus item). The drain light-load pulls only run-context, repo-config, installer and request-queue ([SOURCE: .skilled/bin/bots.cjs:3359]), and the drain module itself is imported only when a line prints or the full drain runs ([SOURCE: .skilled/bin/bots.cjs:868], [SOURCE: .skilled/bin/bots.cjs:880]); `statusVerb` loads its own modules inside a try/catch that degrades to runFailure rather than crashing ([SOURCE: .skilled/bin/bots.cjs:2830] statusVerb's module-load guard).

## Traceability Checks

None run this iteration. The core protocols (`spec_code`, `checklist_evidence`) are scheduled for the traceability iteration under the same cap (iteration 3); this iteration reviewed code against the observable intent stated in the module headers only. `resource-map.md` is not present, so that gate is skipped.

## Integration Evidence

- `bots drain` CLI → `drainQueue` in request-drain.ts: the fast path, the orphan-claim pass, the claim/read/route loop and the report were reviewed as one surface across both files (line refs above).
- `bots enqueue` CLI → `enqueueFromCheckout`/`enqueueCommit` in request-queue.ts: option checks and the `chain`-source refusal ([SOURCE: .skilled/bin/bots.cjs:407]) reviewed against the queue's marker-then-rename write path.

## Edge Cases

- **Ambiguity — malformed requestId shape:** `DrainLine.requestId` is documented as "the request id, or the entry's file name when it is not a request" ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:74]), so the `.json` value is inside the letter of the contract for a non-request entry; for a torn request the bare id is the request id, which is why this stays a P2 output inconsistency rather than a contract violation.
- **Partial success:** no partial outputs this iteration; all planned surfaces were read.

## Ruled Out

- **State-root mismatch between fast path and drain** — disproven: both resolve under `resolveEnv` (request-drain.ts:346, bots.cjs:863).
- **Double-dispatch race between rival drains** — disproven: sidecar `wx` + single winning rename (request-queue.ts:385-421); a loser only removes a sidecar whose pid is dead or absent.
- **`intake listen --port` accepting privileged ports (1–1023)** — ruled out as a finding: the CLI's refusal text matches its behavior ("a port from 1 to 65535", bots.cjs:636), and `INTAKE_PORT_MIN` (bots.cjs:210) is documented as the floor for *installed* intakes, the `schedule install` path; accepting a low port for a foreground listener matches its stated contract, so this is not a defect on the evidence read.
- **Duplicate suppression holes in enqueue** — the seen marker is written before the inbox rename ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162]); the marker-before-rename crash window loses an event by design rather than running it twice.

## Next Focus

- Dimension: security
- Focus area: trust boundaries of the request pipeline and setup writes — request-record validation as the untrusted-input surface for queue files, first-run-setup.ts and setup-steps.ts write paths, permission modes (0600) and undo-record handling, plus the child-refusal guard's coverage in main().
- Reason: iteration 1 verified the correctness core of the queue pipeline and found the parsing/exit-code paths sound; the setup files (1358 + 502 lines) and their undo records are the largest unreviewed surface, and the operator focus names their undo records explicitly.
- Rotation status: correctness covered; security queued next, then traceability+maintainability in the final iteration under the cap.
- Blocked/productive carry-forward: none blocked; direct file reads were productive.
- Required evidence: file:line citations for every finding; claim-adjudication packets for any P0/P1.

Review verdict: PASS
