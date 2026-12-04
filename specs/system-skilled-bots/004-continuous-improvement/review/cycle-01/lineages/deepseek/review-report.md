# Review Report — system-skilled-bots CLI and request pipeline

- Session: `fanout-deepseek-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto`
- Target: `.skilled/bin/bots.cjs`, `runtime/lib/request-queue.ts`, `request-drain.ts`, `request-record.ts`, `first-run-setup.ts`, `setup-steps.ts` (files target, six files)
- Iterations: 3 of 3 (`stopPolicy: max-iterations`), dimensions correctness, security, traceability, maintainability
- Stop: `maxIterationsReached`; terminal gates recorded with a **failing required `coverage` gate** (`traceability-incomplete`)

---

## 1. Executive Summary

- **Overall verdict: CONDITIONAL** (active P1 present, no active P0)
- **hasAdvisories: false** (the verdict is not PASS)
- **Counts the verdict used: P0 = 0, P1 = 1, P2 = 4** (all five active at the stop)
- **Required quality gate at the stop: `coverage` = FAIL**, reason `traceability-incomplete`, `failedRequiredGateIds: ["coverage"]`. The reducer's latest `spec_code` result is `partial` (two open documentation/implementation drifts) and `checklist_evidence` is `notApplicable` (the packet has no filled acceptance criterion), so the stop cannot certify coverage. The cross-lineage merge applies strongest-restriction, so this lineage contributes a merged **FAIL** while its own findings verdict is CONDITIONAL. This is stated at the top of the report so no reader takes the CONDITIONAL as a release pass.
- **Self-check outcomes:** no P0 candidate arose, so no full Hunter/Skeptic/Referee pass was needed. Two P1 candidates were downgraded or withdrawn during their compact skeptic/referee pass: a "request runs against the wrong checkout" candidate was withdrawn to a ruled-out direction because the drain's documented target rule is identity-scoped, and two setup-undo candidates were refuted by the code that implements the rollback. The single active P1 carries `confidence: 0.62` and an explicit downgrade trigger.
- **Review scope summary:** three focused iterations over the six bound files, 27 file ranges read, three iteration narratives, three deltas, one findings registry.
- **Operator review focus:** "Defects in the bots CLI and the runtime logic it calls: verb and option parsing in bots.cjs, the per-verb lazy module loading and the empty-drain fast path added this week, exit codes per outcome, request enqueue, claim and drain, and the first-run setup steps with their undo records. Report only defects you can tie to a file and line: wrong behavior, a missed error path, a race, a refusal that is silent or misleading, or a test that does not prove what it claims. Do not report style."

## 2. Planning Trigger

`/speckit:plan` **is required**: the run closes with one active P1 and four P2s, and the coverage gate records two unresolved spec/code drifts that remediation must close.

```json
{
  "triggered": true,
  "verdict": "CONDITIONAL",
  "hasAdvisories": false,
  "activeFindings": [
    { "id": "R1-P1-001", "severity": "P1", "dimension": "correctness", "file": ".skilled/bin/bots.cjs:407", "findingClass": "missed-validation", "title": "Operator enqueue can claim the answer producer dedupe slot and the lost resume is reported as queued" },
    { "id": "R1-P2-001", "severity": "P2", "dimension": "correctness", "file": ".skilled/bin/bots.cjs:2507", "findingClass": "exit-code-contract", "title": "A host with no keychain program is reported as a usage error" },
    { "id": "R1-P2-002", "severity": "P2", "dimension": "correctness", "file": ".skilled/bin/bots.cjs:635", "findingClass": "validation-asymmetry", "title": "The intake port has two different bounds across intake listen and schedule install" },
    { "id": "R2-P2-001", "severity": "P2", "dimension": "security", "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:385", "findingClass": "claim-token-lifecycle", "title": "The claim owner sidecar is only removed by request name, so a crash can lock a request out of dispatch permanently" },
    { "id": "R3-P2-001", "severity": "P2", "dimension": "traceability", "file": ".skilled/bin/bots.cjs:127", "findingClass": "doc-implementation-drift", "title": "The help text promises the runtime dependencies first and the step table runs them seventh" }
  ],
  "remediationWorkstreams": [
    "W1 (P1): bind the producer sources, or refuse an operator enqueue that names `answer` or `git-commit`, and make `bots answer` report a duplicate only when the queued request really is the resume",
    "W2 (P2): separate a missing keychain store from a usage error in the secret verb's exit mapping",
    "W3 (P2): give the intake port one bound, checked by both `intake listen` and `schedule install intake:<provider>`",
    "W4 (P2): collect unreferenced claim owner sidecars, and make liveness tolerate a recycled pid so a claimed request cannot strand",
    "W5 (P2): correct the guided order in the help text, or reorder the step table, so the documented sequence matches the run"
  ],
  "specSeed": [
    "State which sources are producer-owned and may not be named by `bots enqueue`.",
    "State one intake port bound and where it is enforced.",
    "State whether the queue target is the repository identity alone or the identity plus the checkout path."
  ],
  "planSeed": [
    "Add the source gate to `checkEnqueue` and a regression test that answers an item after a forged `--source answer` enqueue.",
    "Split `secret-keychain-unavailable` out of `SECRET_USAGE_REASONS` and assert exit 4.",
    "Unify the intake port validation in `parseArgs` behind `INTAKE_PORT_MIN`.",
    "Add a sidecar sweep on the drain's empty and orphan paths, with a pid-reuse test.",
    "Align `.skilled/bin/bots.cjs` USAGE with `firstRunSteps` order, or reorder the table."
  ],
  "findingClasses": ["missed-validation", "exit-code-contract", "validation-asymmetry", "claim-token-lifecycle", "doc-implementation-drift"],
  "affectedSurfacesSeed": [
    "bots enqueue / bots answer (producer boundary)",
    "runtime/lib/request-record.ts (requestIdFor, eventDigest, buildRequest)",
    "runtime/lib/request-queue.ts (enqueueRequest, writeOwner, claimRequest, orphanedClaimDetail)",
    "bots secret set / bots secret forget (exit-code mapping)",
    "bots intake listen and bots schedule install intake:<provider> (port validation)",
    "bots setup and bots setup --check (guided order and help text)"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

| ID | Sev | Title | Dimension | file:line | Evidence | Impact | Fix recommendation | Disposition | findingClass | scopeProof | affectedSurfaceHints |
|----|-----|-------|-----------|-----------|----------|--------|--------------------|-------------|--------------|------------|----------------------|
| R1-P1-001 | P1 | Operator enqueue can claim the answer producer dedupe slot and the lost resume is reported as queued | correctness | `.skilled/bin/bots.cjs:407` | only `--source chain` is refused (`.skilled/bin/bots.cjs:407`); source passed through (`:831`); resume keys on the bare item id (`request-record.ts:230-232`); id ignores kind (`:140-142`); marker keyed by digest alone (`request-queue.ts:162`); duplicate line (`bots.cjs:920-921`) | A parked run never resumes; the CLI exits 0 saying the resume is already queued | Refuse `--source answer`/`--source git-commit` for an operator enqueue, or namespace the id by kind | open | missed-validation | all sites inside the bound files; the form is documented at `bots.cjs:54-56` | `bots enqueue`, `bots answer`, request-record, request-queue |
| R1-P2-001 | P2 | A host with no keychain program is reported as a usage error | correctness | `.skilled/bin/bots.cjs:2507` | `SECRET_USAGE_REASONS` comment (`:235`); exit mapping (`:2507`); reason origin (`secrets.ts:170`) | A wrapper reading exit 2 as "malformed command" misreports a missing store | Move the reason out of the usage set, exit 4 | open | exit-code-contract | `bots.cjs` in scope; `secrets.ts` cited as context only | `bots secret set`, `bots secret forget` |
| R1-P2-002 | P2 | The intake port has two different bounds | correctness | `.skilled/bin/bots.cjs:635` | intake parser (`:635`); schedule parser (`:597`); `INTAKE_PORT_MIN` comment (`:210-212`) | The same number is exit 2 on one verb and a bind refusal on the other | One bound enforced in both parsers | open | validation-asymmetry | both parsers in the bound file | `bots intake listen`, `bots schedule install intake:*` |
| R2-P2-001 | P2 | The claim owner sidecar can outlive its claim | security | `request-queue.ts:385` | `writeOwner` (`:385-401`); `orphanedClaimDetail` no age fallback with a pid (`:428-437`); removal after the rename (`:461-472`, `:500-517`); filter (`:349-351`); `remaining` counts the inbox only (`request-drain.ts:467`) | A crash between rename and removal plus a recycled pid can strand a request forever, with the drain exiting 0 | Sweep unreferenced sidecars; bound liveness by age even when a pid is present | open | claim-token-lifecycle | both files in scope | `bots drain`, `bots enqueue` after a marker prune |
| R3-P2-001 | P2 | The help text promises the runtime dependencies first and the step table runs them seventh | traceability | `.skilled/bin/bots.cjs:127` | documented order (`:127-133`); implemented order (`first-run-setup.ts:1048-1059`) | The operator is asked to approve a launchd job before the dependency install they were promised first | Align the help text or the table | open | doc-implementation-drift | both files in scope | `bots setup`, `bots setup --check` |

Resolved findings: none. Repeated findings: none.

## 4. Remediation Workstreams

1. **W1 — producer identity (P1, R1-P1-001).** Add the missing source gate at the enqueue boundary, and make `answerVerb` distinguish "the queued request is this resume" from "the id is taken". Test: enqueue with `--source answer --key <item-id>`, then answer the item, and assert the resume is enqueued or the answer refuses.
2. **W2 — exit-code classification (P2, R1-P2-001).** Split the missing-store reason from the usage set; assert exit 4.
3. **W3 — one intake port bound (P2, R1-P2-002).** Validate both verbs against `INTAKE_PORT_MIN`; assert the same exit for the same value.
4. **W4 — claim token lifecycle (P2, R2-P2-001).** Sweep sidecars with no request in `claimed`, and treat a sidecar older than the claim grace as dead even when its pid is alive; assert a replayed event after a marker prune is claimed.
5. **W5 — guided order (P2, R3-P2-001).** Correct the help text or the table so the documented order is the run order.

P2 advisories are W2–W5; none blocks a release on its own.

## 5. Spec Seed

- Name the producer-owned sources (`answer`, `git-commit`, `chain`) and say an operator enqueue may not borrow them.
- State the single intake port bound and the exit code a bad port produces.
- Record whether a queue target is the repository identity alone (current behaviour) or identity plus checkout path (what the record stores).
- Say what `--remove` deliberately leaves behind (the state root, records, memory, secrets), so the help text and the engine agree.

## 6. Plan Seed

- `checkEnqueue` source gate + regression test (W1).
- `SECRET_USAGE_REASONS` split + exit assertion (W2).
- Shared port validation helper used by both parsers (W3).
- Sidecar sweep on the drain's empty and orphan paths + pid-reuse test (W4).
- USAGE/step-table alignment (W5).
- Optional: a test that asserts an operator enqueue cannot take a resume's id.

## 7. Traceability Status

**Core protocols**

| Protocol | Status | Evidence | Unresolved drift |
|----------|--------|----------|------------------|
| `spec_code` | `partial` (gating) | `.skilled/bin/bots.cjs:127`, `first-run-setup.ts:1048`, `.skilled/bin/bots.cjs:635` | Two drifts open: the guided order (R3-P2-001) and the intake port bound (R1-P2-002). This `partial` is what fails the stop's coverage gate. |
| `checklist_evidence` | `notApplicable` (applicable: false) | `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:54` | The packet's only criteria row is the template placeholder and the closure statement is unfilled, so there is no acceptance criterion to verify against. |

**Overlay protocols** — none applicable to a files target, so none were run: `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability`.

**AC_COVERAGE** — exempt: the target is a files list, not a lifecycle-active spec folder.

## 8. Deferred Items

- **AC coverage for the packet.** `acceptance-criteria.md` holds a placeholder row, so no acceptance gate can be evaluated for this cycle. This does not change the verdict; it is a packet-authoring follow-up.
- **R1-P1-001's downgrade path.** If `--source` is later documented as an inert label, the P1 becomes a P2 hardening item; the decision belongs to the spec, not to another review pass.
- **`bots setup --check` exits 1 when work remains** while the exit table calls 1 a run failure. Recorded as an ambiguity in iteration 3, not a finding; a follow-up should decide whether a check needs its own code.
- **No frontier object** exists in the registry (default depth mode), so no exhausted or blocked frontier nodes carry forward.

## Dimension Expansion Map

- Selected review directions: correctness (parsing, lazy loading, empty-drain fast path, exit codes), security (claim token lifecycle, seen marker, child-write matrix, secret read path), traceability (setup steps, undo records, removal plan, doc order), maintainability (module headers and doc comments read as claims).
- Saturated directions: the empty-drain fast path, `barWords`/`parseArgs` parity, light-load completeness, the target path, the setup rollback paths — each was read to its counterevidence and then ruled out rather than re-entered.
- Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Remaining frontier: none (default depth mode).

## 9. Search Ledger

- **searchCoverage:** required bug classes for the bound files were `state_transition`, `missed_validation`, `race`, `exit_code_contract`, `undo_completeness`, `dedupe_identity`. Covered: `state_transition`, `race`, `exit_code_contract`, `dedupe_identity`, `undo_completeness`, `missed_validation`. Ruled out: `race` (claim/seen-marker discipline holds), `state_transition` (drain routing complete), `undo_completeness` (setup rollback complete). Deferred: none. Blocked: none (graphless fallback; no semantic search was used).
- **candidateCoverage:** candidates raised and adjudicated — source impersonation (kept P1), keychain exit code (kept P2), intake port bound (kept P2), owner sidecar lifecycle (kept P2), guided order (kept P2), target-path dispatch (withdrawn), setup undo loss (withdrawn twice), unbounded secret intake (withdrawn), torn quarantine reason (withdrawn).
- **searchDebt:** none. `searchDebtCount: 0` in the reducer output.
- **ruledOutCandidates:** recorded per iteration in the deltas and summarized in this report's expansion map.
- **cleanSearchProof:** the reducer reports `corruptionCount: 0` and `searchDebtCount: 0`; every finding carries a `file:line` and a case.

## 10. Audit Appendix

**Convergence summary**

| Iteration | Dimension | New findings | newFindingsRatio | Convergence |
|-----------|-----------|--------------|------------------|-------------|
| 1 | correctness | 1 P1 + 2 P2 | 1.0000 | 0.0 |
| 2 | security | 1 P2 | 0.1250 | 0.8750 |
| 3 | traceability | 1 P2 | 0.0909 | 0.9091 |

The run used its full iteration budget (`maxIterations: 3`), so convergence is telemetry only and the stop reason is `maxIterationsReached`.

**Coverage summary**

| Dimension | Reviewed | Iteration |
|-----------|----------|-----------|
| correctness | yes | 1 |
| security | yes | 2 |
| traceability | yes | 3 |
| maintainability | yes (residual, via doc-comment claims) | 3 |

**Ruled-out claims (consolidated)**

- The empty-drain fast path skipping real work — it repeats the three reads `drainQueue` performs first and returns only when both lists are empty.
- Dispatch against the wrong checkout — the drain's target rule is documented and implemented as identity-scoped.
- A stolen claim through a torn owner sidecar — the takeover rename returns `claim-lost` and removes only the taker's sidecar.
- A lost setup undo on every failure path — the ownership write precedes the enable and `appliedEntry` keeps a recorded undo.
- A removal plan running out of order — it walks the step table reversed, matching the order `runSteps` writes.
- `SETUP_EXIT` colliding with the documented exit table — `needsTty: 4` and `waiting: 5` match the documented meanings.

**Sources reviewed:** `.skilled/bin/bots.cjs` (sections 1-14), `runtime/lib/request-record.ts`, `request-queue.ts`, `request-drain.ts`, `first-run-setup.ts`, `setup-steps.ts`, plus context reads of `run-context.ts`, `answer.ts`, `installer.ts`, `state-root.ts`, `identity.ts`, `secrets.ts`, `runtime/tests/first-run-setup.vitest.ts`, `runtime/tests/cli-run.vitest.ts`, `runtime/tests/import-closure.vitest.ts`, and the packet's `acceptance-criteria.md`.

**Cross-reference appendix — Core Protocols:** `spec_code` `partial` (two drifts open); `checklist_evidence` `notApplicable` (placeholder criteria). **Overlay Protocols:** none applicable to a files target.

**Stop evidence:** `deep_review.terminal_gates_recorded` (gate `evidence` pass, `scope` pass, `coverage` fail `traceability-incomplete`), stop reason `maxIterationsReached`.

**Review verdict: CONDITIONAL**
