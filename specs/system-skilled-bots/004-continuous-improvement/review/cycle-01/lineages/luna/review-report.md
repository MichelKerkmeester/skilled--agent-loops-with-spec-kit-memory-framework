# Deep Review Report

<!-- MACHINE-OWNED: START -->

## 1. Executive Summary

- **Overall verdict:** FAIL.
- **hasAdvisories:** false. The review retains one active P1 and a failed required coverage gate; the P2 remains an active finding but does not make this a PASS with advisories.
- **Active findings:** P0: 0, P1: 1, P2: 1. These are the counts read by the verdict command after the final self-check refresh.
- **Self-check:** `LUNA-I2-P1-001` confirmed at P1 after rereading the enqueue, identity and drain paths. No P0 was present. P2 `LUNA-I2-P2-001` was not in the P0/P1 adversarial self-check set.
- **Scope:** Three iterations reviewed correctness, security and traceability across the six pre-bound bots CLI/runtime files. Maintainability remains uncovered because the configured iteration cap was reached. This was source review; no tests were run.
- **Stop reason:** `maxIterationsReached` at iteration 3. Release readiness remains `in-progress`.
- **Operator review focus:** Defects in the bots CLI and the runtime logic it calls: verb and option parsing in bots.cjs, the per-verb lazy module loading and the empty-drain fast path added this week, exit codes per outcome, request enqueue, claim and drain, and the first-run setup steps with their undo records. Report only defects you can tie to a file and line: wrong behavior, a missed error path, a race, a refusal that is silent or misleading, or a test that does not prove what it claims. Do not report style.

## 2. Planning Trigger

`/speckit:plan` is required. The active P1 needs a remediation decision and plan, and the terminal coverage gate failed because maintainability was not reviewed before the cap.

### Planning Packet

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "LUNA-I2-P1-001",
      "severity": "P1",
      "title": "Drain can run a queued request from a different checkout sharing its identity",
      "dimension": "security",
      "file": ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388",
      "findingClass": "security",
      "disposition": "active",
      "case": "Enqueue in checkout A, then drain in checkout B with the same committed identity and a different bot definition.",
      "scopeProof": "The source location and all compared behavior are within the six pre-bound review files.",
      "affectedSurfaceHints": [
        "request enqueue-to-drain routing",
        "checkout identity",
        "bot definition selection"
      ],
      "evidenceRefs": [
        ".skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:44",
        ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:211",
        ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:320",
        ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388",
        ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:397"
      ],
      "fixRecommendation": "UNKNOWN (no structured recommendation was recorded)"
    },
    {
      "id": "LUNA-I2-P2-001",
      "severity": "P2",
      "title": "Setup record validation accepts a job undo without its required id",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:160",
      "findingClass": "correctness",
      "disposition": "active",
      "case": "A first-run setup record contains undo {kind: job} without id; --remove accepts it and presents an invalid uninstall action.",
      "scopeProof": "The incomplete shape check and its first-run removal consumer are both in the pre-bound files.",
      "affectedSurfaceHints": [
        "setup state validation",
        "first-run removal plan",
        "job undo record"
      ],
      "evidenceRefs": [
        ".skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:40",
        ".skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:160",
        ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1239",
        ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1289"
      ],
      "fixRecommendation": "UNKNOWN (no structured recommendation was recorded)"
    }
  ],
  "remediationWorkstreams": [
    {
      "priority": "P1",
      "findings": ["LUNA-I2-P1-001"],
      "actions": [
        "Define whether a queued request is bound to its recorded checkout path or whether all checkouts sharing an identity are interchangeable.",
        "Update the implementation and regression coverage to enforce the chosen routing contract."
      ]
    },
    {
      "priority": "P2 advisory",
      "findings": ["LUNA-I2-P2-001"],
      "actions": [
        "Validate the job undo id when reading setup records and verify removal refuses malformed records."
      ]
    },
    {
      "priority": "coverage gate",
      "findings": [],
      "actions": [
        "Review maintainability in an authorized continuation before treating dimension coverage as complete."
      ]
    }
  ],
  "specSeed": [
    "Specify the request routing invariant for queued work when distinct checkouts share a committed identity.",
    "Specify the required fields for each setup undo variant, including the job id.",
    "Replace placeholder acceptance criteria with observable cases for cross-checkout request routing and malformed setup undo records."
  ],
  "planSeed": [
    "Resolve and document the intended same-identity checkout routing behavior; implement the chosen invariant and add a cross-checkout regression case.",
    "Reject job undo records without a valid id and add a malformed-record removal regression case.",
    "Complete a maintainability review of the six pre-bound files in an authorized continuation."
  ],
  "findingClasses": ["security", "correctness"],
  "affectedSurfacesSeed": [
    "request enqueue-to-drain routing, checkout identity, and bot definition selection",
    "setup state validation, first-run removal plan, and job undo record"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

### LUNA-I2-P1-001 — Drain can run a queued request from a different checkout sharing its identity

- **Severity:** P1; **dimension:** security; **disposition:** active.
- **File:** `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388`.
- **Evidence:** Enqueue records `checkoutRoot` as `request.target.path` (`request-queue.ts:211`), while drain checks identity only and passes its own `input.checkoutRoot` to the runner (`request-drain.ts:388-399`). The first-run identity contract says a committed identity follows the file into forks (`first-run-setup.ts:320-323`).
- **Impact:** A drain in a same-identity checkout can run the request using that checkout's bot definition rather than the checkout path recorded at enqueue.
- **Fix recommendation:** UNKNOWN; no structured recommendation was recorded. The intended same-identity routing contract needs to be settled before selecting a fix.
- **findingClass:** security.
- **scopeProof:** The source location and all compared behavior are within the six pre-bound review files.
- **affectedSurfaceHints:** request enqueue-to-drain routing; checkout identity; bot definition selection.

### LUNA-I2-P2-001 — Setup record validation accepts a job undo without its required id

- **Severity:** P2; **dimension:** correctness; **disposition:** active.
- **File:** `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:160`.
- **Evidence:** The validator accepts an undo object with a string `kind` without validating the job variant's required `id`; first-run removal later reads that id (`first-run-setup.ts:1239,1289`).
- **Impact:** A parseable but malformed record can reach removal as an uninstall action with an undefined job id.
- **Fix recommendation:** UNKNOWN; no structured recommendation was recorded.
- **findingClass:** correctness.
- **scopeProof:** The incomplete shape check and its first-run removal consumer are both in the pre-bound files.
- **affectedSurfaceHints:** setup state validation; first-run removal plan; job undo record.

## 4. Remediation Workstreams

1. **P1 — request routing:** Define the behavior for same-identity checkouts, then bind drain execution to the agreed invariant and add a regression case.
2. **P2 advisory — setup undo shape:** Validate required fields for each undo variant and verify malformed records are refused during removal.
3. **Coverage gate:** Review maintainability in a continuation with an authorized iteration budget.

## 5. Spec Seed

- Define whether `request.target.path` is an execution constraint or provenance only when checkouts share a committed identity.
- Record the required shape of each setup undo variant, including the job undo id.
- Replace placeholder acceptance criteria with verifiable cross-checkout routing and malformed undo cases.

## 6. Plan Seed

- Resolve the same-identity checkout contract and add implementation plus regression coverage for the selected behavior.
- Make setup record validation enforce the declared `StepUndo` shape; verify `--remove` refuses malformed job undo data.
- Complete the uncovered maintainability dimension before closing the failed coverage gate.

## 7. Traceability Status

- **Core — `spec_code`: blocked (hard).** The problem/purpose and REQ-001/REQ-002 are placeholders; there is no completed behavioral requirement to compare with the scoped code. Evidence: `spec.md:35,83,89`; `request-drain.ts:388`.
- **Core — `checklist_evidence`: blocked (hard).** AC-001 has placeholder conditions and verification and is Unmet; task setup, implementation and verification entries remain placeholders. Evidence: `acceptance-criteria.md:56`; `tasks.md:36,47,59`.
- **Overlay — `skill_agent`: not assessed.** No agent integration surface was reviewed; no pass or failure is claimed.
- **Overlay — `agent_cross_runtime`: not assessed.** No runtime mirror or cross-runtime parity surface was reviewed; no pass or failure is claimed.
- **Overlay — `feature_catalog_code`: not assessed.** No feature-catalog mapping was reviewed; no pass or failure is claimed.
- **Overlay — `playbook_capability`: not assessed.** No manual-testing playbook surface was reviewed; no pass or failure is claimed.
- **AC_COVERAGE:** exempt; the review target type is files rather than a lifecycle-active spec-folder target. The AC placeholder remains documented under the blocked core checklist protocol.

## 8. Deferred Items

- Maintainability is unreviewed because the configured cap was reached; do not treat this dimension as covered.
- The two core traceability obligations remain blocked until the spec, tasks and acceptance criteria contain usable requirements and verification evidence.
- No exhausted or blocked frontier nodes were recorded in the findings registry.

## Dimension Expansion Map

- **Dimensions reviewed:** correctness, security, traceability.
- **Dimension deferred:** maintainability.
- **Completed pivots:** none recorded.
- **Failed pivots:** none recorded.
- **Audited overrides:** none recorded.
- **Saturated directions:** none recorded.
- **Remaining frontier:** none recorded.
- The breadth record does not change the FAIL verdict or the active finding counts.

## 9. Search Ledger

- **hasSearchDebt:** true; 2 blocked obligations remain. The verdict is FAIL because the terminal coverage gate failed, not merely CONDITIONAL for search debt.
- **Search coverage:** covered: `active_finding_scope`; blocked: `spec_code_alignment`, `checklist_evidence`; deferred: `maintainability_review`; no other required bug classes remained unclassified.
- **Candidate coverage:** covered: `active_finding_scope`, `request_target_binding`, `setup_record_undo_schema`; ruled out: `checkout_path_confinement`, `cli_argument_parsing`, `empty_drain_fast_path`, `lazy_module_loading`, `outcome_exit_mapping`, `queue_claim_ownership`, `request_claim_transition`, `request_record_validation`; blocked: `checklist_evidence`, `spec_code_alignment`; deferred: none.

### Search Debt

- **SL-011 — `spec_code_alignment` (blocked, iteration 3):** Problem/purpose and REQ-001/REQ-002 are template placeholders. Evidence: `spec.md:35,83,89`; `request-drain.ts:388`.
- **SL-012 — `checklist_evidence` (blocked, iteration 3):** AC-001 and task checklist entries are unfinished placeholders. Evidence: `acceptance-criteria.md:56`; `tasks.md:36,47,59`.

### Ruled-Out Candidates and Clean Search Proof

- **SL-001 — `cli_argument_parsing` (iteration 1):** No malformed-input bypass was established. Evidence: `bots.cjs:549,667`.
- **SL-002 — `lazy_module_loading` (iteration 1):** No missing dependency or unintended full-runtime load was established. Evidence: `bots.cjs:692,741`.
- **SL-003 — `empty_drain_fast_path` (iteration 1):** No skipped claimed or queued work was evident. Evidence: `bots.cjs:862,868`.
- **SL-004 — `request_claim_transition` (iteration 1):** No duplicate-claim path was found. Evidence: `request-queue.ts:385,415`.
- **SL-005 — `outcome_exit_mapping` (iteration 1):** No incorrect exit mapping was established. Evidence: `request-drain.ts:169`; `bots.cjs:870`.
- **SL-008 — `request_record_validation` (iteration 2):** No additional concrete security bypass was confirmed. Evidence: `request-record.ts:259,316`.
- **SL-009 — `queue_claim_ownership` (iteration 2):** No duplicate dispatch through a concurrent claim was established. Evidence: `request-queue.ts:385`; `request-drain.ts:371`.
- **SL-010 — `checkout_path_confinement` (iteration 2):** No in-scope path escape was established in the removal planner. Evidence: `first-run-setup.ts:234,1211`.

## 10. Audit Appendix

### Convergence and Coverage Summary

- **Iterations:** 3 of 3; dimensions covered 3/4 (0.75).
- **Iteration new-finding ratios:** 0.00, 1.00, 0.00. Reducer convergence score: 1.00; this telemetry did not stop the run before the configured cap.
- **Active counts used by verdict:** P0=0, P1=1, P2=1; search debt=2.
- **Terminal gates:** evidence PASS (`all-findings-cited`); scope PASS (`all-findings-in-scope`); coverage FAIL (`missing-dimensions`). Failed required gate: `coverage`.
- **Stop:** `maxIterationsReached`; release readiness is `in-progress`.
- **Resource map:** emitted at `resource-map.md`; the Resource Map Coverage Gate was skipped because `resource_map_present` was false.

### Ruled-Out Claims

- No defect was established in the reviewed CLI argument parsing, per-verb lazy loading, empty-drain fast path, claim ownership, or outcome-to-exit mapping.
- No path escape through first-run file undo was established.
- No implementation/spec contradiction was asserted because the governing requirements are placeholders.
- No test result is claimed; this run used source inspection only.

### Sources Reviewed

- Pre-bound review scope: `review-scope-files.txt`.
- Configuration and state: `deep-review-config.json`, `deep-review-state.jsonl`, `deep-review-findings-registry.json`, `deep-review-strategy.md`, `deep-review-dashboard.md`.
- Iterations and deltas: `iterations/iteration-001.md` through `iteration-003.md`; `deltas/iter-001.jsonl` through `iter-003.jsonl`.
- Code: `.skilled/bin/bots.cjs`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`; `request-drain.ts`; `request-record.ts`; `first-run-setup.ts`; `setup-steps.ts`.
- Packet traceability sources: `spec.md`; `tasks.md`; `acceptance-criteria.md`; `implementation-summary.md`; `decision-record.md`.
- Workflow evidence: `.skilled/commands/deep/assets/deep-review.yaml`; `.skilled/skills/system-deep-loop/runtime/scripts/append-mode-event.cjs`; `reduce-state.cjs`; `terminal-gates.cjs`; `review-verdict.cjs`; `synthesis-closeout.cjs`.

### Core Protocols

- `spec_code`: blocked; no completed behavioral requirement exists for code comparison.
- `checklist_evidence`: blocked; AC-001 and task verification rows remain placeholders.

### Overlay Protocols

- `skill_agent`: not assessed; no exact agent integration was reviewed.
- `agent_cross_runtime`: not assessed; no runtime mirror was reviewed.
- `feature_catalog_code`: not assessed; no feature-catalog mapping was reviewed.
- `playbook_capability`: not assessed; no manual-testing playbook surface was reviewed.

<!-- MACHINE-OWNED: END -->
