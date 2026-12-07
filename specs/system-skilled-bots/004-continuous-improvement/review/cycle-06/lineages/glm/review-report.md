# Review Report — lineage glm (cycle-06 fan-out)

Run: `fanout-glm-1796360398699-g6nv7a` · generation 1 · lineageMode `new` · stop reason `maxIterationsReached` · 1 iteration dispatched.

## 1. Executive Summary

- Overall verdict: **FAIL** — a required quality gate (coverage) is still failing at the terminal stop. No active P0 finding exists.
- hasAdvisories: false.
- P0/P1/P2 counts the verdict used (recomputed from the findings registry after the adversarial self-check): **P0=0, P1=1, P2=4**.
- Self-check outcomes: `R1-P1-001` re-verified at synthesis (Hunter re-read the caller paths runner.ts:1074 and bots.cjs:3499-3525; Skeptic challenged severity — fail-safe direction and narrow window kept it below P0; Referee confirmed **P1**). No finding was downgraded or called a false positive.
- Review scope summary: system-skilled-bots runtime logic under failure — state-root locking and atomic writes, the request queue, drain and answer paths, run and result records, routines and the cron translator (15 files: `.skilled/bin/bots.cjs` targeted, 14 runtime/lib modules full).
- Operator review focus: Correctness under failure only. Find: state-root lock races (read-modify-write by two processes, a lock not released on an exception path, check-then-act gaps); crash recovery (a run killed mid-write leaving a half file, a torn last JSONL line that makes a reader throw or drop all rows, writes without temp-then-rename, a stale lock from a dead pid that blocks forever or is stolen from a live owner); idempotency of enqueue, drain and answer (same key enqueued twice, an item claimed twice or lost if killed between claim and record, an answer applied twice); clock and timezone edges in schedules and routines (DST gap or repeat, UTC versus local day, clock going backwards, cron that never fires or fires twice). Already fixed in cycle 01, do not repeat: producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout. The Rust crate is out of scope. Report only defects with file, line and the failing sequence.
- Why FAIL without a P0: the leaf's iteration self-report was `CONDITIONAL` (findings-only mapping); the release verdict recomputes from the registry plus the terminal gates, and the terminal coverage gate failed at the stop (`missing-dimensions`: this lineage ran 1 of its 4 dimensions under the `--max-iterations=1` cap). Per the fan-out merge rule, a required quality gate failing at a lineage's stop makes the merged verdict FAIL.

## 2. Planning Trigger

`/speckit:plan` **is required** (verdict FAIL).

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": 5,
  "remediationWorkstreams": [
    "WS1 (P1): serialize routine-state.json writers — one lock file (or a single-writer discipline) shared by recordEnable, recordLastRun, recordUntilOutcome and evaluateFatigue, so an operator enable cannot be undone by a concurrently closing run",
    "WS2 (P2): make registered-roots read-modify-write safe — merge under a lock or per-identity key writes in registerRoot/retireIdentityRoots",
    "WS3 (P2): make writeGenerationStamp increment atomic (locked increment or per-writer stamps) so a derived status index cannot miss a change",
    "WS4 (P2): give run-record field writes a record-level read-modify-write helper so setRunWorkflow and stampAnsweredBy cannot drop each other's field",
    "WS5 (P2): sweep stale claimed/*.owner.json sidecars whose request has left the claimed folder"
  ],
  "specSeed": [
    "State the concurrency contract for per-bot routine state: which writers exist and what lock serializes them",
    "State the freshness contract of the derived status index and its generation stamp under concurrent writers"
  ],
  "planSeed": [
    "Reproduce the enable/last-run interleaving in a test that pins the two writers' read and write order",
    "Introduce the shared routine-state writer lock and re-run the fatigue/enable test matrix",
    "Add a claimed-folder sweep for orphan owner sidecars to the drain's orphan pass"
  ],
  "findingClasses": ["correctness/state-race", "correctness/crash-residue"],
  "affectedSurfacesSeed": [
    ".skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/state-root.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/run-record.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/answer.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts"
  ],
  "fixCompletenessRequired": false
}
```

## 3. Active Finding Registry

| ID | Severity | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | Finding class | Scope proof | Affected surface hints |
|----|----------|-------|-----------|-----------|----------|--------|--------------------|-------------|---------------|-------------|------------------------|
| R1-P1-001 | P1 | Concurrent routine-state writers lose the operator enable (unlocked read-modify-write on routine-state.json) | correctness | .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229 | recordEnable :229-232, recordLastRun :257-271, recordUntilOutcome :212-216, evaluateFatigue :489-546 all read-modify-write the whole file with no shared lock; callers runner.ts:1074 (run close) and bots.cjs:3499-3525 (enable) run in separate processes | An operator's enable is silently reverted: enabledAt lost, fatiguedAt restored, the streak cutoff disappears and the next single failure re-fatigues the bot off pre-enable failures, breaking the invariant at routine-state.ts:59 and 223-225 | Serialize all routine-state writers behind one lock (or write per-field under a lock); add a regression test that pins the enable/last-run interleaving | active | correctness/state-race | Defect is the in-scope module's write path; callers cited as reach evidence only | routine-state writers, enable CLI verb, routines view, fatigue re-disable |
| R1-P2-001 | P2 | registered-roots read-modify-write loses concurrent registrations and retirements | correctness | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:758 | registerRoot :758-772 and retireIdentityRoots :739-750 read, mutate one map, rewrite the whole file with no lock (callers installer.ts:1214/1455, status.ts:858) | A registered checkout vanishes from status or a retired identity reappears after two concurrent installs/unregister | Merge under a lock, or key writes per identity | active | correctness/state-race | In-scope write paths | `bots status` listing, installer preflight |
| R1-P2-002 | P2 | writeGenerationStamp read-modify-write drops increments under concurrent writers | correctness | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:688 | :688-701 read-increment-write with callers across unrelated locks (answer.ts:497/523/529/554, runner.ts:424/1059/1636/1756/1788/1830/1845, needs-you.ts:652, channel-queue.ts:870/977, delivery.ts:483, skill-proposal.ts:476, run-record.ts:579) | A state change is masked under a stamp a status reader already counted; the derived index shows stale data as fresh until the next write | Atomic increment (lock or per-writer monotonically increasing stamps) | active | correctness/state-race | In-scope stamp function | status index freshness only (derived, rebuildable) |
| R1-P2-003 | P2 | Run record full-overwrite RMW: setRunWorkflow and stampAnsweredBy can drop each other's field | correctness | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:560 | setRunWorkflow :560-581 (drain, request-drain.ts:415-422) and stampAnsweredBy (answer.ts:573-580, item lock only) each rewrite the record from their own read; no record-level lock | One of the two optional record fields (workflow group / answeredBy) is lost when an answer lands while the drain finalizes a chain run | Add a record-level read-modify-write helper (lock or field-merge) for record rewrites | active | correctness/state-race | Both write paths in scope; window narrow | chain run records, parked-run records |
| R1-P2-004 | P2 | Crash between a claimed request's move and removeOwner leaks its owner sidecar forever | correctness | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:461 | finishRequest :461-465, releaseClaim :468-472, retryRequest :479-489, quarantineRequest :500-517 remove the sidecar only after the rename; listClaimed filters sidecars (:350) and the orphan pass iterates request names only (request-drain.ts:357-367) | One leaked file per crashed finalize, unbounded; no reader is blocked | Sweep claimed/*.owner.json whose request file is gone during the orphan pass | active | correctness/crash-residue | In-scope paths; no correctness effect on live requests | claimed/ folder hygiene |

## 4. Remediation Workstreams

Ordered: P1 first, then P2 advisories separated.

1. **WS1 (P1)** — Serialize routine-state writers (R1-P1-001): one lock shared by `recordEnable`, `recordLastRun`, `recordUntilOutcome`, `evaluateFatigue`; regression test for the enable/last-run interleaving.
2. **WS2 (P2)** — registered-roots merge safety (R1-P2-001).
3. **WS3 (P2)** — atomic generation-stamp increment (R1-P2-002).
4. **WS4 (P2)** — record-level RMW helper for run records (R1-P2-003).
5. **WS5 (P2)** — stale owner-sidecar sweep in the orphan pass (R1-P2-004).

## 5. Spec Seed

- State the concurrency contract for per-bot routine state: enumerate the four writer entry points and name the lock that serializes them; state that an enable survives any concurrently closing run.
- State the freshness contract of the derived status index: what a dropped generation increment means, and why the next write heals it (or remove that caveat by making the increment atomic).
- Record the cycle-01 fixed classes as non-goals for follow-up reviews (producer-owned enqueue sources, malformed drained id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout).

## 6. Plan Seed

- Starter task: a two-process test that orders `recordLastRun`'s read before `recordEnable`'s write and asserts `enabledAt` survives (fails today, passes after WS1).
- Starter task: mirror test for `registerRoot` (two concurrent registrations, both paths survive) and for `writeGenerationStamp` (two concurrent writers, stamp advances by 2).
- Starter task: extend the drain orphan pass to remove `claimed/<name>.owner.json` when `claimed/<name>.json` is absent.

## 7. Traceability Status

Required core protocols first:

- **spec_code** — partial. Module-header contracts compared against the implementation across all 15 scope files. Aligned: queue one-rename claim semantics (request-queue.ts:5-18 vs :155-180, :415-421), answer-before-enqueue and key-on-item-id (answer.ts:5-19 vs :528-555), idempotent result replay (result-ledger.ts:5-13 vs :256-273), snapshot-before-dispatch and never-backfill slots (slot-accounting.ts:8-17 vs :152-239). Drift: the routine-state `enabledAt` streak-cutoff invariant (routine-state.ts:59, 223-225) is not upheld under concurrent writers (R1-P1-001). Evidence: routine-state.ts:229.
- **checklist_evidence** — notApplicable. Files-target review; no checklist artifact governs these paths.

Applicable overlay protocols: none were exercised this iteration (the target is runtime code, and this lineage's single iteration was bound to correctness); they remain unexercised rather than passed.

- **AC_COVERAGE**: exempt — the review target is a files list, not a lifecycle-active spec folder under this run.

## 8. Deferred Items

- Security, traceability and maintainability dimensions were not covered by this lineage (1-iteration cap). A follow-up `/deep:review` run should start from the strategy's hand-off focus: security (trust boundaries across the queue and state files: untrusted request fields reaching prompts, roster and grant checks, secret handling in answers).
- No `frontier` object exists in the findings registry (default depth mode); no exhausted or blocked frontier nodes to list.

## Dimension Expansion Map

- Completed pivots: 0 · Failed pivots: 0 · Audited overrides: 0
- Swept directions: none recorded · Pivot lineage: none yet · Remaining frontier: none recorded
- Covered by this lineage: correctness (iteration 1). Uncovered: security, traceability, maintainability — recorded by the terminal coverage gate as `missing-dimensions`, which is the reason this lineage's verdict is FAIL.

## 9. Search Ledger

*No search-depth state captured (legacy v1 record)*

- hasSearchDebt: false (reducer searchDebtCount: 0).

## 10. Audit Appendix

- Convergence summary: stop decision STOP with stopReason `maxIterationsReached` (cap 1 reached; convergence telemetry recorded a STOP_BLOCKED graph decision on `uncovered_dimensions` before the dispatch and blocked-stop evidence was left in the ledger by convergence.cjs). Terminal gates at the stop: evidence pass, scope pass, coverage fail (`missing-dimensions`).
- Coverage summary: 15/15 scope files read (14 lib modules in full; bots.cjs by command-map scan plus the enable-flow region — the residual CLI surface is named unreviewed in iteration-001.md). Dimension coverage 1/4 (correctness).
- Ruled-out claims (from iteration 1, evidence cited there): torn-JSONL-reader class; double-apply of enqueue/drain/answer; stale-lock-forever / live-owner steal (chain lock bounded; recycled-pid sidecar is the cycle-01 fixed class); cron never-fires/twice (translator refuses the inexpressible AND-day case, dictionaries deduped, slots never backfilled).
- Sources reviewed: the 15 review-scope files; caller-context reads limited to traceability evidence (runner.ts:1055-1080 and 420-428, installer.ts registerRoot call sites, status.ts:858).
- Cross-reference appendix — Core Protocols: spec_code (partial, evidence above), checklist_evidence (notApplicable). Overlay Protocols: skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability — not exercised by this lineage.
- Artifacts: `iterations/iteration-001.md`, `deltas/iter-001.jsonl`, `deep-review-state.jsonl` (gateway-projected, ledger sequences 1-5), `deep-review-findings-registry.json`, `deep-review-strategy.md`, `deep-review-dashboard.md`, `resource-map.md`.
