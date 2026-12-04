# Deep Review Report — Luna

## 1. Executive Summary

- **Overall verdict:** FAIL
- **hasAdvisories:** false
- **P0/P1/P2 counts used:** 0 / 2 / 1
- **Self-check outcomes:** `R1-P1-001` confirmed P1 after rereading the marker/publication sequence; `R1-P1-002` confirmed P1 after rereading orphan-claim handling and the pre-dispatch boundary. Both have an intentional at-most-once rationale, but it does not recover the proven pre-publication/pre-dispatch loss cases. `R1-P2-001` remains a P2 metadata-staleness finding.
- **Review scope:** Correctness under failure in the 15 pre-bound files listed in `review-scope-files.txt`. The run completed its single configured iteration, which reviewed correctness. Security, traceability, and maintainability remain uncovered.
- **Operator review focus:** Correctness under failure only. Find: state-root lock races (read-modify-write by two processes, a lock not released on an exception path, check-then-act gaps); crash recovery (a run killed mid-write leaving a half file, a torn last JSONL line that makes a reader throw or drop all rows, writes without temp-then-rename, a stale lock from a dead pid that blocks forever or is stolen from a live owner); idempotency of enqueue, drain and answer (same key enqueued twice, an item claimed twice or lost if killed between claim and record, an answer applied twice); clock and timezone edges in schedules and routines (DST gap or repeat, UTC versus local day, clock going backwards, cron that never fires or fires twice). Already fixed in cycle 01, do not repeat: producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout. The Rust crate is out of scope. Report only defects with file, line and the failing sequence.
- **Terminal gates:** evidence PASS; scope PASS; coverage FAIL (`missing-dimensions`). The one-iteration cap leaves three configured dimensions unreviewed.
- **Evidence reconciliation:** A synthesis reread located the current enqueue marker/publication sequence at `request-queue.ts:167-179`. The write-once iteration and delta preserve the original locator `request-queue.ts:162-177`; the finding remains supported by the current sequence, and this report uses the current lines. No target-file change is present.

## 2. Planning Trigger

`/speckit:plan` is required. Two active P1 findings remain, and the required terminal coverage gate failed.

### Planning Packet

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "R1-P1-001",
      "severity": "P1",
      "title": "A seen marker can permanently suppress an unpublished enqueue",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:167-179",
      "findingClass": "reliability",
      "scopeProof": "Listed in the pre-bound review-scope-files.txt.",
      "affectedSurfaceHints": ["enqueue idempotency", "answer resume enqueue", "request inbox"]
    },
    {
      "id": "R1-P1-002",
      "severity": "P1",
      "title": "A dead drain quarantines a request claimed just before dispatch",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:357-368",
      "findingClass": "reliability",
      "scopeProof": "Listed in the pre-bound review-scope-files.txt.",
      "affectedSurfaceHints": ["request claim recovery", "queued run dispatch", "quarantine recovery"]
    },
    {
      "id": "R1-P2-001",
      "severity": "P2",
      "title": "Clock rollback can leave the routine's last-run state stale",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:262-270",
      "findingClass": "correctness",
      "scopeProof": "Listed in the pre-bound review-scope-files.txt.",
      "affectedSurfaceHints": ["routine last-run metadata", "bot status"]
    }
  ],
  "remediationWorkstreams": [
    {
      "priority": "P1",
      "findingIds": ["R1-P1-001", "R1-P1-002"],
      "action": "Make queue publication and orphan-claim recovery distinguish unpublished or undispatched work from work that may already have run."
    },
    {
      "priority": "P2",
      "findingIds": ["R1-P2-001"],
      "action": "Preserve execution ordering for routine last-run state when wall-clock time moves backward."
    }
  ],
  "specSeed": [
    "Define how an enqueue retry reconciles a seen marker with temp, inbox, claimed, and done state after a process stop.",
    "Define how an orphaned claim is reconciled with a durable run record before requeue or quarantine.",
    "Define last-run ordering behavior under wall-clock rollback."
  ],
  "planSeed": [
    "Add crash-recovery handling for the marker-before-inbox publication gap.",
    "Add run-record-aware recovery for claims abandoned before dispatch.",
    "Add a monotonic or sequence-based routine last-run ordering rule."
  ],
  "findingClasses": ["reliability", "correctness"],
  "affectedSurfacesSeed": ["request enqueue", "request drain", "answer resume", "routine state/status"],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

### R1-P1-001 — A seen marker can permanently suppress an unpublished enqueue

- **Dimension / file:** correctness — `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:167-179`
- **Evidence:** `enqueueRequest` writes a temp request, creates an exclusive seen marker, and only then renames the temp request into inbox. A stop in that gap leaves the marker to classify a retry as duplicate while no inbox item exists.
- **Impact:** An accepted request can be omitted from automatic execution after a process crash or failed rename.
- **Fix recommendation:** Reconcile marker and request state on retry, or publish through a crash-recoverable protocol that cannot leave a conclusive seen marker without a recoverable inbox item.
- **Disposition:** Active P1; hunter/skeptic/referee confirmed.
- **Finding class:** reliability
- **Scope proof:** Listed in the pre-bound review-scope-files.txt.
- **Affected surface hints:** enqueue idempotency; answer resume enqueue; request inbox.

### R1-P1-002 — A dead drain quarantines a request claimed just before dispatch

- **Dimension / file:** correctness — `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:357-368`
- **Evidence:** A successful claim moves the request from inbox to claimed before `run(...)`; the next drain quarantines a dead owner's claim without checking for a run record. A kill between claim and invocation therefore leaves no automatic dispatch.
- **Impact:** Accepted work can be stranded in quarantine even when the previous process never invoked the runner.
- **Fix recommendation:** Reconcile orphan claims against durable request/run records and requeue only when dispatch did not begin.
- **Disposition:** Active P1; hunter/skeptic/referee confirmed.
- **Finding class:** reliability
- **Scope proof:** Listed in the pre-bound review-scope-files.txt.
- **Affected surface hints:** request claim recovery; queued run dispatch; quarantine recovery.

### R1-P2-001 — Clock rollback can leave the routine's last-run state stale

- **Dimension / file:** correctness — `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:262-270`
- **Evidence:** `recordLastRun` returns without writing when the later run's wall-clock `dispatchedAt` is earlier than the persisted `lastRunAt`.
- **Impact:** Routine status continues reporting an earlier run until the wall clock advances past the stored timestamp.
- **Fix recommendation:** Use a monotonic execution sequence or another ordering value that remains valid when wall time moves backward.
- **Disposition:** Active P2.
- **Finding class:** correctness
- **Scope proof:** Listed in the pre-bound review-scope-files.txt.
- **Affected surface hints:** routine last-run metadata; bot status.

## 4. Remediation Workstreams

1. **P1 — Queue crash consistency:** make seen-marker creation and inbox publication recoverable after a stop; preserve idempotency without suppressing an unpublished request.
2. **P1 — Drain crash recovery:** distinguish an orphan that never reached runner invocation from a possibly dispatched claim before quarantining it.
3. **P2 — Routine state ordering:** keep last-run metadata aligned with execution order under clock rollback.

## 5. Spec Seed

- Specify durable enqueue retry semantics across temp, marker, inbox, claimed, and done states.
- Specify a recovery decision for orphan claims that uses durable dispatch evidence.
- Specify routine last-run ordering independently from wall-clock monotonicity.

## 6. Plan Seed

- Implement and document crash recovery for the marker-before-inbox gap.
- Implement and document run-record-aware recovery for claims stopped before dispatch.
- Replace wall-clock-only last-run ordering with a rollback-safe ordering rule.
- Add one failure-sequence verification per workstream when implementation is planned.

## 7. Traceability Status

### Core Protocols

- `spec_code`: blocked / not assessed. The dispatched scope was code files only; no specification pair was included.
- `checklist_evidence`: blocked / not assessed. No acceptance checklist was included in the pre-bound code-file scope.

### Overlay Protocols

- `skill_agent`: not assessed; no agent-runtime alignment claim was required for this code-only target.
- `agent_cross_runtime`: not assessed.
- `feature_catalog_code`: not assessed.
- `playbook_capability`: not assessed.
- `AC_COVERAGE`: exempt because the target type is files, not a spec folder.

## 8. Deferred Items

- `SL-004` — state-root lock races and generation-stamp update order; this pass did not establish a user-visible lost update.
- `SL-005` — run-record atomicity; the target delegates to `writeStateAtomic`, whose implementation was outside the pre-bound file list.
- `SL-006` — result-ledger recovery; append and recovery internals were not resolved from the target wrapper.
- `SL-008` — cron DST gap/repeat behavior; slot enumeration is delegated to a module outside the pre-bound file list.
- The run capped at one iteration, leaving security, traceability, and maintainability review dimensions uncovered.

## Dimension Expansion Map

- Completed dimensions: correctness.
- Remaining dimensions: security, traceability, maintainability.
- Divergence pivots, audited overrides, and active frontier: none recorded.

## 9. Search Ledger

- **Covered with findings:** `queue_publication_crash` (`R1-P1-001`), `orphan_claim_before_dispatch` (`R1-P1-002`), `routine_clock_rollback` (`R1-P2-001`).
- **Ruled out:** `answer_duplicate_application`; per-item locking plus the stored resume request ID prevents a same-item answer from queuing a second resume in the reviewed path.
- **Deferred:** `state_root_lock_races`, `run_record_crash_atomicity`, `result_ledger_recovery`.
- **Blocked:** `cron_dst_gap_or_repeat`; the slot-enumeration implementation was outside the pre-bound list.
- **Search debt:** 4 open rows (`SL-004`, `SL-005`, `SL-006`, `SL-008`).
- **Coverage mode:** graphless fallback; review targets came from the pre-bound scope file and evidence came from exact search plus direct reads.

## 10. Audit Appendix

### Convergence Summary

- Iterations: 1 of 1.
- Stop reason: `maxIterationsReached`.
- Active findings: P0=0, P1=2, P2=1.
- Dimension coverage: 1 / 4 (0.25).
- Terminal required gates: evidence pass; scope pass; coverage fail (`missing-dimensions`).

### Coverage Summary

- Correctness reviewed in iteration 1.
- Security, traceability, and maintainability remain uncovered due the configured cap.
- The iteration's source scope and line evidence were not expanded to cover the Rust crate or cycle-01 exclusions.

### Ruled-Out Claims

- Healthy same-key duplicate enqueue is refused by the exclusive seen marker.
- Concurrent/repeated same-item answer handling is serialized and reuses the saved resume request ID.
- The listed cycle-01 fixes were not re-raised.

### Sources Reviewed

- `request-queue.ts`, `request-drain.ts`, `answer.ts`, `state-root.ts`, `run-record.ts`, `result-ledger.ts`, `routine-state.ts`, `cron-translator.ts`, and `slot-accounting.ts` within the declared target.
- `.skilled/commands/deep/assets/deep-review.yaml` for inline iteration, terminal-gate, and synthesis workflow behavior.
- One exploratory read of `status-index.ts` fell outside the 15-file target and was used only to challenge a generation-stamp hypothesis; no finding relies on it. This scope-discipline deviation is recorded for audit.
- At synthesis reread, the queue marker/publication lines were found at `request-queue.ts:167-179`; the iteration and delta retain their earlier write-once locator. This report uses the current evidence lines.

### Cross-Reference Appendix

#### Core Protocols

- `spec_code`: blocked; no spec-to-code pair was in scope.
- `checklist_evidence`: blocked; no checklist was in scope.

#### Overlay Protocols

- `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, and `playbook_capability`: not assessed for this code-only correctness pass.
