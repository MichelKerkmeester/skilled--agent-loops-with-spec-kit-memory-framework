# Review Iteration 3

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 3 of 3, status `complete`
- Session: `fanout-swe-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimensions: **all four** — a deepen pass, not a new surface: re-verify the iteration-1 P1s against the answer producer, sweep `chain.ts`/`followChain` for a second silent-stall class adjacent to R1-P1-001, re-emit the traceability protocols, and confirm no P2 hardened into a P1 across passes
- Focus coverage: this iteration re-read `followChain`'s gate order against the resume's actual `kind`/`source` as the answer producer builds it, traced `queueReadySteps`' started-vs-enqueued ordering, and re-checked `withChainLock`'s fallback semantics — and reports one new finding plus one deepened confirmation, each tied to a file and line. Style was not reviewed.
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:273-331` — `queueReadySteps` ordering and `followChain`'s two gates
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:343-468` — the drain pass's claim/quarantine prelude and the single `followChain` call site
- `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts:290-380` — `planChain`, `writeChainProgress`, `withChainLock`, `lockHolderGone`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:524-555` — the resume request the answer enqueues
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:222,284` — `resume-source-invalid` and the resume record's enforced shape
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:157-256` — the resume run's kind and carried grant

## Findings - New

### P0 Findings

None. No release-blocking failure was confirmed in the deepen pass.

### P1 Findings

None new. R1-P1-001 is re-confirmed and deepened below; R1-P1-002 stands unchanged (the pid check in `orphanedClaimDetail` still trusts a live pid absolutely — `request-queue.ts:430`).

### P2 Findings

1. **A chain-lock wait past `CHAIN_LOCK_WAIT_MS` drops the step completion — or the whole chain start — silently and forever** -- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:310` -- both `withChainLock` calls inside `followChain` pass `[] as string[]` as the timeout fallback. `withChainLock`'s contract (`chain.ts:336-348`) returns the fallback when a live holder keeps the lock past `waitMs` (10s default, never overridden at either call site) — so the `progress.completed.push` at `:315` never runs for a completed chain step, and the `started`/`completed` record at `:324-325` never lands for a chain start. `followChain` is invoked once per completed run (`request-drain.ts:450`); nothing retries, marks, or logs the dropped completion. `chain.ts:339-341` documents the trade-off — "that one completion moves the chain on no further" — but the stall it accepts is permanent: the chain run wedges with progress that looks merely unfinished, indistinguishable from the R1-P1-001 stall and with no diagnostic to tell the two apart.
    - Finding class: `documented-gap`
    - Scope proof: both `withChainLock` fallback sites and the single call site are in `request-drain.ts`; the fallback contract is in `chain.ts`.
    - Affected surface hints: `followChain`, `withChainLock`, `ChainProgress.completed`, and every multi-step workflow whose drains contend on one chain run.
    - Case: two drains complete runs of steps in one chain run; the second's `withChainLock` wait expires against a live holder — the completed step is never pushed to `progress.completed`, `ready` never contains its dependents, and the chain run is permanently stuck with no record anywhere that a completion was dropped.

## Findings - Deepened

- **R1-P1-001 (resumed needs-you step never advances its chain) — confirmed and mechanism narrowed.** The resume's deadness is structural, not incidental: `buildRequest` at `answer.ts:533-534` fixes `kind: 'resume'` and `source: ANSWER_SOURCE`, and the validator at `request-record.ts:284` *requires* `source === 'answer'` for any `kind === 'resume'` record — so a resume cannot carry a chain source even if the producer wanted it to. On completion it then hits `followChain`'s second gate `request.kind !== 'run'` at `request-drain.ts:319` and returns `[]` before `chainLinkOf` is ever consulted; the first gate (`source === CHAIN_SOURCE`, `:306`) is unreachable for it. Both gates independently exclude the resume — even a request that somehow kept a chain link would die at `:319`. Transition: `P1 → P1` (confirmed), no severity change.

## Traceability Checks

- `spec_code` (**core**) -- status `pass`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:87` (the drain contract's "follows an approved workflow through followChain" vs the resume exclusion in R1-P1-001), `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts:336-341` (the lock fallback documented vs the silent drop in R3-P2-001), `.skilled/bin/bots.cjs:34` (USAGE walked in iteration 1).
  - Summary: re-emitted complete — the documented behaviors were all traced to code; every divergence found across the three passes is on record as a finding. The protocol stays at pass with its deviations filed.
- `checklist_evidence` (**core**) -- status `notApplicable`, applicable: false, gateClass `hard`
  - Evidence: `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:54` — the packet's criteria table remains the scaffold's placeholder row.
  - Summary: unchanged from iteration 2 — no authored criteria exist, discharged as not applicable.

## Integration Evidence

- `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts:290-292` — `planChain`'s readiness rule (started-not-completed with needs met) is what both stall classes violate: a step that never reaches `completed` blocks every dependent permanently.
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.js` (via `runner.ts:80` imports) — the parked item the resume request keys on; cited as the producer context, not reviewed.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:430` — re-checked `orphanedClaimDetail`'s pid test for R1-P1-002; unchanged.

## Edge Cases

- **Ambiguity: is the lock-timeout drop an accepted design cost?** `chain.ts`'s comment names it deliberately — graded P2 as a documented gap rather than P1, because the window needs a live holder past 10s on one progress file. The severity reflects the narrow trigger, not the permanence of the stall.
- **Ambiguity: could a resume legitimately need `source: 'chain'`?** The deepen shows the exclusion is enforced at build and validation, so fixing R1-P1-001 is a design decision (e.g., a chain resume kind or a second follow gate), not a one-line patch — recorded in the finding's deepening, not resolved here.
- **Severity sweep:** all nine open P2s re-checked — none hardened into a P1 (each needs either a narrow trigger or a documented posture); the two P1s stand.
- **Scope edge:** `needs-you.js`, `runner.ts` internals cited as producers, not reviewed.

## Confirmed-Clean Surfaces

1. **`queueReadySteps` records a step as started only after the enqueue lands.** `progress.started.push(step.id)` runs after `enqueueRequest` returns ok (`request-drain.ts:286-289`), and a `duplicate` still counts as started — correctly, since a prior queue record exists. No started-but-never-queued steps.
2. **`withChainLock`'s takeover is race-safe.** The `lockHolderGone` check plus the pid-suffixed rename means of two waiters that both see a dead holder only one takes over (`chain.ts:365-377`); the lock is always removed after `fn`.
3. **The drain's orphan quarantine runs before any claim.** `claimedAtStart` is swept and quarantined ahead of the inbox loop (`request-drain.ts:356-365`), so a re-run cannot double-dispatch — the quarantine reason is the only defect there (R1-P1-002's trust in the live pid, not the ordering).
4. **A resume request's identity key is a safe segment.** `request-record.ts:284` requires `isSafeSegment` on the item-id idempotency key, so the resume key cannot form a path escape.

## Ruled Out

- **`progress.started` written before the step lands.** Verified `request-drain.ts:286-289` — the push follows the successful enqueue; a failed `built`/`sent` `continue`s before it. Not a third stall class.
- **Chain-run progress file races between drains.** The lock-takeover path serializes rewrites (`chain.ts:336-382`); the only loss is the documented 10s wait fallback, filed as R3-P2-001.
- **A duplicate chain step re-queued.** `chainKey` includes chainRunId+stepId, so dedupe makes a requeued step return `duplicate`, still counted started — the comment's stated intent, verified.

## Next Focus

- None — `maxIterations=3` reached. Terminal gates and synthesis follow.

Review verdict: CONDITIONAL
