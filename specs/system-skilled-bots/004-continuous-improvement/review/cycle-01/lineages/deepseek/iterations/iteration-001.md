# Review Iteration 1

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 1 of 3, status `complete`
- Session: `fanout-deepseek-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimension: **correctness** (D1)
- Focus coverage: this iteration reviewed the operator focus in the correctness dimension — verb and option parsing (`parseArgs`, `parseChannel`, `parseSecret`, `checkEnqueue`, `missingValue`, `barWords`), the per-verb lazy module loading (`LIGHT_VERBS`, `loadLight`, the drain queue load), the empty-drain fast path, and the exit code each outcome returns — and reports three findings, each tied to a file and line. Style was not reviewed.
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/bin/bots.cjs:34-183` — the USAGE contract (documented forms, option sets, port range, exit-code table)
- `.skilled/bin/bots.cjs:185-300` — option tables, verb specs, refusal sets
- `.skilled/bin/bots.cjs:549-671` — `parseArgs` and its verb dispatchers
- `.skilled/bin/bots.cjs:741-888` — `LIGHT_VERBS`, `loadLight`, `enqueueVerb`, `drainVerb`
- `.skilled/bin/bots.cjs:2454-2530` — `secretVerb` refusal-to-exit mapping
- `.skilled/bin/bots.cjs:3230-3530` — `main`, dispatch order, child bars, `uiVerb`, entry point
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:110-295` — key/id derivation, record validation
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:148-180` — enqueue and the seen marker
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:343-468` — `drainQueue` pass shape

## Findings - New

### P0 Findings

None. No correctness failure that blocks a release was confirmed in this iteration.

### P1 Findings

1. **An operator request can take the `answer` producer's dedupe slot, and the lost resume is reported as queued** -- `.skilled/bin/bots.cjs:407` -- `checkEnqueue` refuses only `--source chain`, so `--source answer` and `--source git-commit` are accepted even though `bots answer` and the post-commit leg are the only intended writers of those sources. The record key for a resume is the bare needs-you item id (`request-record.ts:230-232`), the request id ignores kind and source (`request-record.ts:140-142`), and the seen marker is keyed by `eventDigest(workflowId, idempotencyKey)` alone (`request-queue.ts:162`). A plain run queued with `--source answer --key <item-id>` therefore occupies exactly the id and marker a later resume for that item needs; `bots answer` then enqueues nothing and still exits 0 with `duplicate: already queued` (`bots.cjs:920-921`).
    - Finding class: `missed-validation`
    - Scope proof: all three cited sites are inside the declared review scope (`.skilled/bin/bots.cjs`, `request-record.ts`, `request-queue.ts`); the forged request is created by the documented `enqueue <id> --source <name> (--event-id <id> | --key <key>)` form (`.skilled/bin/bots.cjs:54-56`).
    - Affected surface hints: `bots enqueue`, `bots answer`, `runtime/lib/request-record.ts` (`requestIdFor`, `eventDigest`, `buildRequest`), `runtime/lib/request-queue.ts` (`enqueueRequest`), and every consumer that treats a request id as "already queued".
    - Case: `bots inbox --json` lists item `item-abc` for bot `manual-ok`; run `bots enqueue manual-ok --source answer --key item-abc` (exit 0, "enqueued rq-<32 hex>"); then run `bots answer item-abc yes` -- the resume request derives the same `rq-` id, `enqueueRequest` returns `duplicate`, and the CLI prints `bots: item item-abc answered; resume request rq-<same> duplicate: already queued` with exit 0 while the queue actually holds a plain run, so the parked run never resumes.
    - Claim adjudication:

```json
{
  "type": "correctness",
  "claim": "An operator enqueue can claim the idempotency slot a resume for a visible needs-you item would use, so answering the item enqueues nothing and reports the resume as already queued.",
  "evidenceRefs": [
    ".skilled/bin/bots.cjs:407",
    ".skilled/bin/bots.cjs:831",
    ".skilled/bin/bots.cjs:920",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:140",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:230",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162"
  ],
  "counterevidenceSought": "Read buildRequest and validateRequest for any kind or source component in the key or the id (none: requestIdFor takes only workflowId and idempotencyKey); read checkEnqueue for a source allow-list (only 'chain' is refused); checked whether answerItem re-checks the queue before reporting duplicate (answerVerb prints the enqueue result as-is).",
  "alternativeExplanation": "Resume and run requests are deliberately namespaced by kind and the collision is impossible. The code contradicts this: buildRequest keys a resume on input.eventId alone and requestIdFor hashes only (workflowId, idempotencyKey), which is exactly what a run with --key <item-id> produces.",
  "finalSeverity": "P1",
  "confidence": 0.62,
  "downgradeTrigger": "Downgrade to P2 if `--source` is documented as an inert free-text label that carries no producer identity, making source impersonation a hardening gap rather than a broken invariant."
}
```

### P2 Findings

2. **A host with no keychain program is reported as a usage error** -- `.skilled/bin/bots.cjs:2507` -- `secretVerb` maps `SECRET_USAGE_REASONS` to exit 2, and that set contains `secret-keychain-unavailable` (`bots.cjs:235`), although the set's own comment defines it as "the set refusals that mean the request itself was written wrong, as opposed to a store that broke". `secrets.ts:170` returns that reason when the host has no keychain program, which is an environment fact, not a malformed argv.
    - Finding class: `exit-code-contract`
    - Scope proof: `.skilled/bin/bots.cjs` is in scope; `secrets.ts` is cited only as context evidence for the reason's origin, not as a reviewed target.
    - Affected surface hints: `bots secret set`, `bots secret forget`, exit-code consumers of the documented table (`.skilled/bin/bots.cjs:145`, "2 usage ... 4 refused before dispatch").
    - Case: on a macOS host without the `security` binary on PATH, `bots secret set deploy-token --store keychain` exits 2 (usage), so a wrapper that retries only exit 4 or reports usage errors to the operator misclassifies a missing store as a malformed command, while the same argv with `--store file` would succeed.

3. **The intake port has two different bounds, so the same number is a usage error on one verb and a bind failure on another** -- `.skilled/bin/bots.cjs:635` -- `parseArgs` accepts `--port` from 1 to 65535 for `intake listen`, while the same option for `schedule install intake:<provider>` is refused below `INTAKE_PORT_MIN` 1024 (`bots.cjs:597`), a constant documented as "the lowest port an installed intake may bind" (`bots.cjs:210-212`). The listener the schedule installs and the listener `intake listen` starts are the same listener.
    - Finding class: `validation-asymmetry`
    - Scope proof: both parsers are in the reviewed file; the USAGE sentence "that binds --port, from 1024 to 65535" (`.skilled/bin/bots.cjs:63-64`) is the documented contract for the installed form.
    - Affected surface hints: `bots intake listen`, `bots schedule install intake:<provider>`, `INTAKE_PORT_MIN`, and any doc or test that assumes one bound.
    - Case: `bots schedule install intake:github --port 80` is refused at parse with exit 2, while `bots intake listen github --port 80` parses, reaches the bind and fails as a refusal from the OS (exit 4) -- the same value, two exit classes, depending on which verb names it.

## Traceability Checks

- `spec_code` (**core**) -- status `partial`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/bin/bots.cjs:34` (USAGE is the operator contract), `.skilled/bin/bots.cjs:635` (intake port bound), `.skilled/bin/bots.cjs:145` (exit-code table).
  - Summary: the documented forms match the parser for every verb checked (run, disable, enable, pause, resume, enqueue, drain, schedule, answer, grants, chat, remember, channel, setup, intake, secret, status, activity, routines, runs, workflow, ui) except the intake port bound recorded as finding 3; the exit-code table is enforced except for the keychain reason recorded as finding 2.
- `checklist_evidence` (**core**) -- not run this iteration; deferred to iteration 3, which carries the packet's acceptance criteria against the reviewed behavior.

## Integration Evidence

Checked, and named because the findings route through them:

- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` -- the producer-facing record builder every enqueue path calls (`buildRequest`, `requestIdFor`, `eventDigest`).
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` -- `enqueueRequest`, the only writer of the seen marker.
- `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` -- `EXIT_CODES` and `REFUSAL_CAUSES`, the vocabulary every exit code in this iteration was measured against.
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` -- read only to confirm the resume producer's key and the `--expires` refusal path.

## Edge Cases

- **Ambiguity: producer identity of `--source`.** The USAGE line documents `--source <name>` without an allow-list, so the P1 finding is reported with `confidence: 0.62` and an explicit downgrade trigger rather than as an invariant violation. Chosen interpretation: the `chain` refusal at `bots.cjs:407` shows the authors treat some source names as producer-owned, so `answer` and `git-commit` belong to the same class.
- **Scope edge: `secrets.ts` cited but not reviewed.** Its line is used only to show where the refusal reason originates; no finding is claimed against it.
- **Severity edge: no P0 candidate arose**, so no Hunter/Skeptic/Referee pass was needed; the P1 received the compact skeptic/referee pass recorded in its adjudication packet.
- **Target edge: two recent perf commits changed load order** (`ed0de1d90ed` light loads, `204dfd5c102` empty-drain fast path). Both were read as current state; the fast path is recorded under Confirmed-Clean Surfaces rather than as a finding.

## Confirmed-Clean Surfaces

1. **The empty-drain fast path is behaviorally equivalent to a full pass on an empty queue.** `.skilled/bin/bots.cjs:862-868` repeats the three reads `drainQueue` itself performs first -- `resolveBotContext` (`request-drain.ts:346`), `queueFolders` (`:349`), `listClaimed`/`listInbox` (`:357`, `:369`, `:467`) -- and returns 0 exactly when both lists are empty, which is also the case where the orphan loop, the claim loop and the `remaining` counter are all empty. `claimedAtStart` notices cannot be lost because `listClaimed` drives both the fast-path test and that loop.
2. **A non-numeric `--expires` cannot produce an invalid grant date.** `.skilled/bin/bots.cjs:903` passes `Number.NaN`, and `answer.ts:345` refuses `grant-expiry-required` because `Number.isInteger(NaN)` is false, so the documented exit-4 refusal path is what runs.
3. **The `inbox --with` refresh answers each part with that verb's own bytes.** `.skilled/bin/bots.cjs:2796-2825` runs the same verb functions against capture streams, and `runtime/tests/cli-run.vitest.ts` "PF-06 one call answers several reads" compares all four parts to the standalone verbs, so a light load that missed a module would fail that test rather than ship silently.
4. **Light-load completeness for the read verbs.** `status`, `activity`, `runs` and `routines` load their own modules inside the verb (`bots.cjs:2836`, `:2894`, `:2938`, `:2979`), and `main` only needs `runner`, `repoConfig` and `installer` from `loadLight` (`bots.cjs:3359-3372`), which `loadLight` provides (`bots.cjs:751-760`).

## Ruled Out

- **`barWords` diverging from `parseArgs`.** `.skilled/bin/bots.cjs:1908-1930` skips a known value-taking option's value and an unknown option alone. Walked the documented forms with options before and after the verb and after `--`; no argv was found where a child bar sees a different verb than the parser would.
- **`missingValue` accepting a flag as a free-text value.** `.skilled/bin/bots.cjs:300-305` refuses a known `--option` as the value of `--prompt/--origin/--key/--message` and accepts `-`, which is the documented stdin form for `--message`.
- **`loadLight` for `drain` missing a module.** `drainVerb` uses `rt.runner`, `rt.installer`, `rt.queue`, and resolves `request-drain` lazily for the line formatter only (`bots.cjs:880`); every one of those is provided by the `[['queue','request-queue']]` light load.
- **A scheduled pass backing off with exit 0 while a refused pass exits 4.** `drainVerb` returns 0 for `backing-off` and maps `drained` to 0 and every other refusal to 4 (`bots.cjs:851-872`), which matches the documented table; the double line a refused-with-backoff pass prints is copy, not a wrong exit.

## Next Focus

- Dimension: security
- Focus area: the request pipeline's trust boundaries — `enqueueFromCheckout`/`queueContext` identity resolution, the seen-marker and quarantine file naming, `readClaimed` validation, and the claim/owner sidecar race in `claimRequest`, `writeOwner`, `orphanedClaimDetail`
- Reason: iteration 1 established the producer boundary (finding 1) and the exit-code contract; the claim and orphan paths are where the queue's "exactly one consumer wins" invariant is actually enforced and were only read, not audited
- Rotation status: correctness reviewed (score 0.30); security next, then traceability (packet acceptance criteria and the setup undo records)
- Blocked/productive carry-forward: productive — `Result`-reason taxonomy tracing found all three findings; keep using it
- Required evidence: file:line for every claim, plus the counterevidence read for each P1
- Recovery note: none

Review verdict: CONDITIONAL
