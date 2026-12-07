# Review Report — system-skilled-bots CLI and request pipeline

- Session: `fanout-swe-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto`
- Target: `.skilled/bin/bots.cjs`, `runtime/lib/request-queue.ts`, `request-drain.ts`, `request-record.ts`, `first-run-setup.ts`, `setup-steps.ts` (files target, six files)
- Iterations: 3 of 3 (`stopPolicy: max-iterations`), dimensions correctness, security, traceability, maintainability
- Stop: `maxIterationsReached`; terminal gates recorded **all three required gates passing** (`evidence`, `scope`, `coverage` = `coverage-complete`)

---

## 1. Executive Summary

- **Overall verdict: CONDITIONAL** (active P1 present, no active P0)
- **hasAdvisories: false** (the verdict is not PASS)
- **Counts the verdict used: P0 = 0, P1 = 3, P2 = 8** (all eleven active at the stop)
- **Required quality gates at the stop: all PASS** — `evidence` (`all-findings-cited`), `scope` (`all-findings-in-scope`), `coverage` (`coverage-complete`). All four dimensions carry coverage and both core traceability protocols closed complete: `spec_code` `pass` (every documented verb, option bound, child bar and exit-code rule was walked against the parser and dispatch, with the divergences on record as findings) and `checklist_evidence` `notApplicable` (the packet's criteria table is still the scaffold's placeholder row). The cross-lineage merge applies strongest-restriction; this lineage contributes a merged **PASS** on coverage while its own findings verdict is CONDITIONAL.
- **Self-check outcomes:** no P0 candidate arose, so no full Hunter/Skeptic/Referee pass was needed. Two P1 adjudications ran their compact pass: the enqueue secret-check gap was kept at P1 with `confidence: 0.62` and a downgrade trigger (the four sibling free-text paths all gate the same class of text), and the resumed-step chain stall was re-confirmed and deepened — its exclusion is enforced at request build and validation, not incidental. Four candidates were refuted during verification (`--delivery`, `grants revoke` id, the cron first-start check, `progress.started` ordering) and are on record as ruled out.
- **Review scope summary:** three focused iterations over the six bound files — correctness, then security+traceability+maintainability, then a deepen pass on the chain-progress state machine — with three iteration narratives, three deltas, one findings registry.
- **Operator review focus:** "Defects in the bots CLI and the runtime logic it calls: verb and option parsing in bots.cjs, the per-verb lazy module loading and the empty-drain fast path added this week, exit codes per outcome, request enqueue, claim and drain, and the first-run setup steps with their undo records. Report only defects you can tie to a file and line: wrong behavior, a missed error path, a race, a refusal that is silent or misleading, or a test that does not prove what it claims. Do not report style."

## 2. Planning Trigger

`/speckit:plan` **is required**: the run closes with three active P1s and eight P2s whose remediation must be decided together (two P1s share the chain-progress surface).

```json
{
  "triggered": true,
  "verdict": "CONDITIONAL",
  "hasAdvisories": false,
  "activeFindings": [
    { "id": "R1-P1-001", "severity": "P1", "dimension": "correctness", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:319", "findingClass": "state-machine-gap", "title": "A resumed needs-you step never advances its chain — the resume's kind/source is forced to answer at build, so followChain's run/kind gate is unreachable by construction" },
    { "id": "R1-P1-002", "severity": "P1", "dimension": "correctness", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:430", "findingClass": "liveness-check", "title": "orphanedClaimDetail absolute-trusts a live pid — a recycled pid leaves a dead claim orphaned forever and a stale sidecar wedges the inbox entry on lost-claim" },
    { "id": "R2-P1-001", "severity": "P1", "dimension": "security", "file": ".skilled/bin/bots.cjs:831", "findingClass": "missed-validation", "title": "bots enqueue --prompt is the only operator free-text path that never runs the secret-literal check — a stored value reaches the queue file and the run prompt" },
    { "id": "R1-P2-001", "severity": "P2", "dimension": "correctness", "file": ".skilled/bin/bots.cjs:3091", "findingClass": "filter-drops-signal", "title": "The workflow check WORKFLOW_LINE filter drops FAILs whose id is not workflow*, so a checker exit 1 can surface as verb exit 0" },
    { "id": "R1-P2-002", "severity": "P2", "dimension": "correctness", "file": ".skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:389", "findingClass": "ordering", "title": "runSteps applies the step before writeStep records it — a failed write after a successful apply leaves an unrecorded change --remove cannot reverse" },
    { "id": "R1-P2-003", "severity": "P2", "dimension": "correctness", "file": ".skilled/bin/bots.cjs:2472", "findingClass": "read-causes-write", "title": "bots secret list, a read, calls ensureIdentityState and creates the state tree" },
    { "id": "R2-P2-001", "severity": "P2", "dimension": "security", "file": ".skilled/bin/bots.cjs:2557", "findingClass": "input-handling", "title": "readSecretFromPrompt pushes Ctrl+C/Ctrl+D into the secret once any byte is typed, instead of aborting" },
    { "id": "R2-P2-002", "severity": "P2", "dimension": "maintainability", "file": ".skilled/bin/bots.cjs:2901", "findingClass": "copy-drift", "title": "activityVerb's module-load failure message names the wrong module set" },
    { "id": "R2-P2-003", "severity": "P2", "dimension": "maintainability", "file": ".skilled/bin/bots.cjs:866", "findingClass": "duplicated-surface", "title": "The empty-drain fast path keeps a second, unenforced copy of drainQueue's pre-pass reads" },
    { "id": "R2-P2-004", "severity": "P2", "dimension": "maintainability", "file": ".skilled/bin/bots.cjs:3359", "findingClass": "table-drift", "title": "The drain verb's light-load module list lives outside LIGHT_VERBS as a literal" },
    { "id": "R3-P2-001", "severity": "P2", "dimension": "correctness", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:310", "findingClass": "documented-gap", "title": "A chain-lock wait past CHAIN_LOCK_WAIT_MS drops the step completion — or the whole chain start — silently and forever" }
  ],
  "remediationWorkstreams": [
    "W1 (P1): let a resume carry its chain link — a chain-resume kind or a second follow gate — so a parked step's completion reaches progress.completed, and record the drop when it cannot",
    "W2 (P1): re-verify a claim's owner pid against a recorded claim time or a second liveness signal, and give the lost-claim path a sidecar sweep, so a recycled pid cannot strand a request",
    "W3 (P1): run the same collectAllKnownSecrets/findSecretLiteral gate the four sibling paths share on the enqueue --prompt text before the request is written",
    "W4 (P2): make the workflow check verb compute its exit from every checker FAIL, not only lines whose id starts with workflow",
    "W5 (P2): record the step (or its undo) before applying it, so --remove can reverse a write that failed after the apply",
    "W6 (P2): let bots secret list read without creating the state tree — a read-only identity probe or a late ensureIdentityState",
    "W7 (P2): treat Ctrl+C/Ctrl+D as abort at any buffer length in readSecretFromPrompt",
    "W8 (P2): rename the activityVerb catch text to its real module set, and fold the drain's module list into LIGHT_VERBS so the table is the single source",
    "W9 (P2): tie the empty-drain fast path to drainQueue's preamble — a shared pre-pass read — so a new first-pass check cannot be skipped silently",
    "W10 (P2): make the chain-lock timeout drop visible — a record on the progress file or a retried completion — so a >10s hold cannot stall a chain run without a trace"
  ],
  "specSeed": [
    "State whether a resumed run may advance the chain run its parked step belonged to, and how the resume request carries the link.",
    "State what proves a claim's owner is alive — the pid alone, or the pid plus a freshness bound.",
    "State that every operator free-text input, enqueue prompts included, passes the vault-literal check before it is stored.",
    "State the expected lifetime of a chain-lock wait and what a dropped completion must leave behind."
  ],
  "planSeed": [
    "Add a chain-resume path in buildRequest/request-record validation and a regression test that answers a chained step's item and asserts progress.completed gains it.",
    "Add a sidecar sweep on the drain's lost-claim path and a pid-reuse test for orphanedClaimDetail.",
    "Call collectAllKnownSecrets + findSecretLiteral in enqueueVerb for --prompt, refusing by the same reason the other paths use.",
    "Compute the check verb's exit over all FAIL lines; add a checker-id that fails outside workflow* to the verb's tests.",
    "Write the step record before applying, and assert --remove reverses a mid-apply write failure.",
    "Split a read-only identity resolve out of ensureIdentityState for the list paths that take it.",
    "Abort the prompt read on 0x03/0x04 regardless of buffer length; test mid-entry interrupt stores nothing.",
    "Fold the drain entry into LIGHT_VERBS and rename the activityVerb catch to name the activity module.",
    "Extract drainQueue's preamble reads into one helper the fast path shares.",
    "Record a dropped-completion marker (or retry once) when withChainLock returns its fallback inside followChain."
  ],
  "findingClasses": ["state-machine-gap", "liveness-check", "missed-validation", "filter-drops-signal", "ordering", "read-causes-write", "input-handling", "copy-drift", "duplicated-surface", "table-drift", "documented-gap"],
  "affectedSurfacesSeed": [
    "runtime/lib/request-drain.ts (followChain, queueReadySteps, drainQueue prelude)",
    "runtime/lib/request-record.ts (buildRequest, resume validation, ANSWER_SOURCE)",
    "runtime/lib/request-queue.ts (claimRequest, orphanedClaimDetail, releaseClaim)",
    "runtime/lib/chain.ts (withChainLock, CHAIN_LOCK_WAIT_MS, ChainProgress)",
    "runtime/lib/answer.ts (the resume request the answer enqueues)",
    "runtime/lib/setup-steps.ts (runSteps write ordering, checkedEntry, removalPlan)",
    "bots.cjs (enqueueVerb, secretVerb, readSecretFromPrompt, activityVerb, drainVerb, LIGHT_VERBS, workflowVerb)"
  ]
}
```

## 3. Active Finding Registry

| Id | Severity | Dimension | File | Class | Title |
|----|----------|-----------|------|-------|-------|
| R1-P1-001 | P1 | correctness | request-drain.ts:319 | state-machine-gap | A resumed needs-you step never advances its chain |
| R1-P1-002 | P1 | correctness | request-queue.ts:430 | liveness-check | Orphaned-claim detail absolute-trusts a live pid |
| R2-P1-001 | P1 | security | bots.cjs:831 | missed-validation | Enqueue --prompt skips the secret-literal check every sibling runs |
| R1-P2-001 | P2 | correctness | bots.cjs:3091 | filter-drops-signal | Workflow check drops non-workflow FAIL ids, turning exit 1 into exit 0 |
| R1-P2-002 | P2 | correctness | setup-steps.ts:389 | ordering | Apply precedes the step's undo record |
| R1-P2-003 | P2 | correctness | bots.cjs:2472 | read-causes-write | bots secret list creates the state tree |
| R2-P2-001 | P2 | security | bots.cjs:2557 | input-handling | Ctrl byte joins a mid-entry secret |
| R2-P2-002 | P2 | maintainability | bots.cjs:2901 | copy-drift | activityVerb names the status modules on its own load failure |
| R2-P2-003 | P2 | maintainability | bots.cjs:866 | duplicated-surface | The empty-drain fast path copies drainQueue's preamble |
| R2-P2-004 | P2 | maintainability | bots.cjs:3359 | table-drift | The drain's light-load list bypasses LIGHT_VERBS |
| R3-P2-001 | P2 | correctness | request-drain.ts:310 | documented-gap | A 10s chain-lock wait drops a completion silently |

## 4. Remediation Workstreams

- **W1 (P1, chain resume):** the resume is `kind:'resume'`/`source:'answer'` by construction (`answer.ts:533`, enforced at `request-record.ts:284`), so `followChain`'s gates exclude it structurally. Decide the mechanism — a resume kind that may carry a chain link, or a follow gate that consults the item's link — then a regression test that answers a chained step's item and asserts `progress.completed` gains it. `request-drain.ts:306-319`, `answer.ts:524-555`.
- **W2 (P1, claim liveness):** `orphanedClaimDetail` returns the claim when `process.kill(pid, 0)` succeeds — a recycled pid passes. Pair the pid with a freshness bound or a recorded claim marker, and sweep stale owner sidecars on the lost-claim path. `request-queue.ts:430`.
- **W3 (P1, secret boundary):** `enqueueVerb` takes `--prompt` text straight into `enqueueFromCheckout`; chat/remember/channel-send/answer all run `collectAllKnownSecrets` + `findSecretLiteral` first. Add the same call for `--prompt`, refusing by the same reason name. `bots.cjs:831-840`, `dispatch.ts:309-339`.
- **W4 (P2, check exit):** the WORKFLOW_LINE regex discards `definition`, `config`, `reserved-id` and other FAIL ids before the verb computes its exit. Compute over every FAIL line. `bots.cjs:3091`.
- **W5 (P2, undo ordering):** write the step record before applying the step, so a failed write after a successful apply still leaves a reversible record. `setup-steps.ts:389`.
- **W6 (P2, read purity):** `bots secret list` calls `ensureIdentityState`, which mkdirs the identity tree. Give list paths a read-only resolve. `bots.cjs:2472`.
- **W7 (P2, input abort):** drop the `bytes.length === 0` condition so a control byte aborts mid-entry too. `bots.cjs:2557`.
- **W8 (P2, load tables):** rename the activityVerb catch to its real module set and fold the drain entry into `LIGHT_VERBS`. `bots.cjs:2901,3359`.
- **W9 (P2, fast-path drift):** share one preamble-read helper between `drainVerb`'s fast path and `drainQueue`. `bots.cjs:866`, `request-drain.ts:346-369`.
- **W10 (P2, lock fallback):** make `withChainLock`'s timeout inside `followChain` leave a marker or retry once, so a dropped completion is visible. `request-drain.ts:310,325`, `chain.ts:336-348`.

## 5. Spec Seed

- State whether a resumed run may advance the chain run its parked step belonged to, and how the resume request carries the link.
- State what proves a claim's owner is alive — the pid alone, or the pid plus a freshness bound.
- State that every operator free-text input, enqueue prompts included, passes the vault-literal check before it is stored.
- State the expected lifetime of a chain-lock wait and what a dropped completion must leave behind.
- State whether read verbs (secret list, inbox, status) may create state on first run.

## 6. Plan Seed

- Add a chain-resume path in `buildRequest`/`request-record` validation and a regression test that answers a chained step's item and asserts `progress.completed` gains it.
- Add a sidecar sweep on the drain's lost-claim path and a pid-reuse test for `orphanedClaimDetail`.
- Call `collectAllKnownSecrets` + `findSecretLiteral` in `enqueueVerb` for `--prompt`, refusing by the same reason the other paths use.
- Compute the check verb's exit over all FAIL lines; add a checker id that fails outside `workflow*` to its tests.
- Write the step record before applying, and assert `--remove` reverses a mid-apply write failure.
- Split a read-only identity resolve out of `ensureIdentityState` for the list paths that take it.
- Abort the prompt read on 0x03/0x04 at any buffer length; test a mid-entry interrupt stores nothing.
- Fold the drain entry into `LIGHT_VERBS` and rename the activityVerb catch to name the activity module.
- Extract `drainQueue`'s preamble reads into one helper the fast path shares.
- Record a dropped-completion marker (or retry once) when `withChainLock` returns its fallback inside `followChain`.

## 7. Traceability Status

| Protocol | Status | Evidence |
|----------|--------|----------|
| spec_code (core) | pass | `.skilled/bin/bots.cjs:34` USAGE walked against the parser and dispatch; `bots.cjs:1389` stated invariant vs the enqueue gap (R2-P1-001); `runtime/lib/README.md:87` drain contract vs the resume exclusion (R1-P1-001); `chain.ts:336-341` documented fallback vs the silent drop (R3-P2-001). Deviations are filed as findings; the verification itself is complete. |
| checklist_evidence (core) | notApplicable | `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:54` — the criteria table is still the scaffold's placeholder row. |
| overlay protocols | none applicable to a files target | — |

## 8. Deferred Items

None. All candidates resolved to a filed finding or a ruled-out direction inside the iteration budget.

## Dimension Expansion Map

- **correctness (iteration 1, deepened iteration 3):** the request pipeline's two state-machine stalls (resume→chain gate, lock-timeout drop), the claim-liveness trust, the check-verb exit filter, the setup write ordering, and a read that writes state.
- **security (iteration 2):** every operator free-text path walked against the secret-literal gate — one gap (enqueue `--prompt`); the secret readers (prompt/pipe/env) confirmed byte-safe except the mid-entry control byte; child bars, path containment and spawn surfaces confirmed.
- **traceability (iterations 2-3):** both core protocols closed complete — `spec_code` `pass` with deviations filed, `checklist_evidence` `notApplicable`.
- **maintainability (iteration 2):** the lazy-load table's bypassed entry, the copy-drift error message, and the duplicated drain preamble — each a drift the code cannot catch today.
- **deepen (iteration 3):** R1-P1-001 re-confirmed as structural (build-time enforcement, two independent gates); `queueReadySteps`' started/enqueued ordering ruled out; one new P2 on the lock fallback.

## 9. Search Ledger

- **searchesRun:** three focused iterations over the six bound files — full reads of `bots.cjs` (3,530 lines), `request-queue.ts` (557), `request-drain.ts` (468), `request-record.ts` (392), targeted reads of `setup-steps.ts`, `first-run-setup.ts`, `answer.ts`, `conversation.ts`, `runner.ts`, `chain.ts`, `state-root.ts`, `event-intake.ts`, `routine.ts`, `secrets.ts`, and the `channel-*` transports.
- **confirmations:** every finding carries `file:line` and a case; the two P1 adjudications carry evidence refs, counterevidence sought, the alternative reading, a confidence and a downgrade trigger.
- **ruledOutCandidates:** recorded per iteration in the deltas and consolidated below.
- **cleanSearchProof:** the reducer reports `corruptionCount: 0` and `searchDebtCount: 0`; every finding carries a `file:line` and a case.

## 10. Audit Appendix

**Convergence summary**

| Iteration | Dimension | New findings | newFindingsRatio | Convergence |
|-----------|-----------|--------------|------------------|-------------|
| 1 | correctness | 2 P1 + 3 P2 | 1.0000 | 0.0 |
| 2 | security + traceability + maintainability | 1 P1 + 4 P2 | 1.0000 | 0.0 |
| 3 | all four (deepen) | 1 P2 + 1 deepened P1 | 1.0000 | 0.0 |

The run used its full iteration budget (`maxIterations: 3`), so convergence is telemetry only and the stop reason is `maxIterationsReached`.

**Coverage summary**

| Dimension | Reviewed | Iteration |
|-----------|----------|-----------|
| correctness | yes | 1, 3 |
| security | yes | 2 |
| traceability | yes | 2, 3 |
| maintainability | yes | 2 |

**Ruled-out claims (consolidated)**

- `enqueue --delivery` silently dropped — `ENQUEUE_OPTIONS` has no `delivery` entry; the parser refuses it first (`bots.cjs:193`).
- `grants revoke` id path traversal — `grantFile` routes the id through `segmentOrThrow` (`state-root.ts:389`).
- `routinesVerb` first-start cron check — `routine.ts:111` requires a lone cron at `starts[0]`; the verb's check matches.
- `isBotChild` marker clearing by a child — documented as a bar, not an authentication (`bots.cjs:322-325`).
- `intake listen --secret` free name — `resolveSecret` enforces `SECRET_NAME_PATTERN` downstream (`secrets.ts:155`).
- `collectAllKnownSecrets` under `process.env` vs `resolveEnv` — the check scans shell env plus the state-root vault resolved under job env; a job-env-only secret is a marginal undocumented case.
- `readQuarantineReasons` unguarded — no caller reaches it outside the quarantine path that already holds a name.
- `progress.started` written before the step request lands — the push follows a successful enqueue (`request-drain.ts:286-289`).
- Chain-run progress races between drains — `withChainLock`'s pid-suffixed rename serializes takeover (`chain.ts:365-377`).
- A duplicate chain step re-queued — `chainKey` dedupes on chainRunId+stepId and the step still counts as started.

**Sources reviewed:** `.skilled/bin/bots.cjs` (all sections), `runtime/lib/request-record.ts`, `request-queue.ts`, `request-drain.ts`, plus targeted reads of `runtime/lib/first-run-setup.ts`, `setup-steps.ts`, `answer.ts`, `conversation.ts`, `runner.ts`, `chain.ts`, `state-root.ts`, `event-intake.ts`, `routine.ts`, `secrets.ts`, `needs-you.js` (producer context), the `channel-*` transports, and the packet's `acceptance-criteria.md`.

**Cross-reference appendix — Core Protocols:** `spec_code` `pass` (deviations filed as findings); `checklist_evidence` `notApplicable` (placeholder criteria). **Overlay Protocols:** none applicable to a files target.

**Stop evidence:** `deep_review.terminal_gates_recorded` (gate `evidence` pass, `scope` pass, `coverage` pass `coverage-complete`), stop reason `maxIterationsReached`.

**Review verdict: CONDITIONAL**
