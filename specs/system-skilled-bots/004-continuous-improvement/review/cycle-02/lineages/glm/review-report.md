# Review Report — system-skilled-bots docs vs bots CLI and runtime (glm lineage)

Lineage: `fanout-glm-1796345003084-kjg7y1`, generation 1, cycle-02 fan-out (deepseek/glm/luna). Spec folder: `specs/system-skilled-bots/004-continuous-improvement`. Artifact dir: `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm`.

## 1. Executive Summary

- Overall verdict: **FAIL** — derived by `review-verdict.cjs` from the findings registry and the state log: the required **coverage** quality gate is still failing at the terminal stop (dimension `maintainability` was never dispatched under the 3-iteration cap), with 1 active P1 alongside.
- hasAdvisories: false (verdict is FAIL, so the advisory flag does not apply).
- P0/P1/P2 counts the verdict used: **0 / 1 / 2** (active findings in `deep-review-findings-registry.json`).
- Self-check outcomes: the adversarial self-check re-read every cited anchor for **R1-P1-001** and confirmed it at **P1** (recorded as a `deep_review.claim_adjudication` row with `findingId: R1-P1-001, finalSeverity: P1`); no finding was downgraded or called a false positive. R1-P2-001 and R2-P2-001 were not adjudication-gated (P2 tier).
- Review scope summary: 11 in-scope docs (SKILL.md, README.md, ARCHITECTURE.md, INSTALL-GUIDE.md, USER-GUIDE.md and six mode-packet references) checked claim-by-claim against `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`; comparator modules read: bots.cjs, secrets.ts, request-drain.ts, setup-steps.ts, definition.ts, routine.ts, skills.ts, repo-config.ts, event-intake.ts, event-adapters.ts, run-context.ts, actor.ts.
- Operator review focus (config.reviewFocus verbatim): "Places where the bots skill documentation disagrees with the runtime and the bots CLI as they are now. Check every concrete claim (a verb, flag, option, exit code, refusal or error line, default, file path, state folder, env variable, setup step) against .skilled/bin/bots.cjs and runtime/lib/*.ts. The latest code changes to verify in the docs: bots enqueue now refuses --source answer and --source git-commit (exit 2, naming the producer) beside --source chain, and names an extra positional word; a malformed drained request id no longer keeps its .json suffix; the secret prompt aborts on Ctrl+C or Ctrl+D even after a byte is typed; bots secret list writes no state; a setup record job undo needs its id. Report only mismatches you can tie to a doc file and line plus the code file and line that contradicts it: a wrong or stale claim, a missing refusal or exit code, a command that would fail as written, or a broken cross-reference. Do not report style or wording preferences."
- Focus outcome: all five named code changes were verified against the in-scope docs — the enqueue `--source` refusals/exit-2/extra-positional-word and the drained-id `.json` change are already correctly documented or leave no contradicting claim; `secret list` writes no state (docs consistent); the secret-prompt Ctrl+C/Ctrl+D abort produced a P2 documentation gap; the setup-record job-undo id requirement has no in-scope doc claim to contradict. The P1 came from the anchor sweep the focus's method implied.

## 2. Planning Trigger

`/speckit:plan` **is required** (verdict FAIL). The remediation is documentation-only.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id": "R1-P1-001", "severity": "P1", "title": "Child-write-bar Evidence column cites stale bots.cjs line anchors", "file": ".skilled/skills/system-skilled-bots/ARCHITECTURE.md:777"},
    {"id": "R1-P2-001", "severity": "P2", "title": "secret-no-input prompt-abort producer undocumented in USER-GUIDE secrets group", "file": ".skilled/skills/system-skilled-bots/USER-GUIDE.md:2474"},
    {"id": "R2-P2-001", "severity": "P2", "title": "Documented keychain value bound (1984 bytes) does not match the enforced 4095-byte line bound", "file": ".skilled/skills/system-skilled-bots/USER-GUIDE.md:2475"}
  ],
  "remediationWorkstreams": [
    "Refresh every line anchor in ARCHITECTURE.md section 6 (child-write bar table rows 773-782 and the prose at 787) against the current .skilled/bin/bots.cjs",
    "Document the prompt-abort producer of bots: secret-no-input in USER-GUIDE.md section 9.2 (and the INSTALL-GUIDE.md troubleshooting row if desired)",
    "Reconcile the keychain bound: either the enforced KEYCHAIN_LINE_MAX_BYTES check or the 1984-byte refusal text and USER-GUIDE.md:2475, so the stated bound matches behavior"
  ],
  "specSeed": [
    "Doc-accuracy rule: every file:line citation in the bots skill docs must resolve to the claimed content",
    "Refusal-producer completeness: a documented refusal names every producer path the code implements"
  ],
  "planSeed": [
    "Anchor-refresh pass over ARCHITECTURE.md section 6 with a verification grep per row",
    "Secrets-section completeness pass over USER-GUIDE.md 9.2 and INSTALL-GUIDE.md troubleshooting",
    "Bound reconciliation between secrets.ts checkValue and its refusal text"
  ],
  "findingClasses": ["broken-cross-reference", "missing-refusal-producer", "wrong-stale-claim"],
  "affectedSurfacesSeed": ["ARCHITECTURE.md section 6", "USER-GUIDE.md section 9.2", "runtime/lib/secrets.ts refusal text"],
  "fixCompletenessRequired": false
}
```

## 3. Active Finding Registry

| ID | Severity | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | findingClass | scopeProof | affectedSurfaceHints |
|----|----------|-------|-----------|-----------|----------|--------|--------------------|-------------|--------------|------------|----------------------|
| R1-P1-001 | P1 | Child-write-bar Evidence column cites stale bots.cjs line anchors | correctness | .skilled/skills/system-skilled-bots/ARCHITECTURE.md:777 | Ten cited anchors (bots.cjs 3315, 3322, 3328, 3333, 3340, 3265, 3271, 3277, 3283, 2190) point at unrelated code; actual checks at 3332-3365, 3288-3311, 2193-2194 | An auditor verifying any enforcement row lands on the wrong code; the section's verifiability contract is broken though every refusal claim is true | Refresh all cited anchors against current bots.cjs | active | broken-cross-reference | in-scope doc vs declared comparator | ARCHITECTURE.md §6 table + following prose |
| R1-P2-001 | P2 | secret-no-input prompt-abort producer undocumented | correctness | .skilled/skills/system-skilled-bots/USER-GUIDE.md:2474 | bots.cjs:2561-2563, 2591 produce `secret-no-input` on Ctrl+C/Ctrl+D even after bytes typed; doc names only the empty pipe | Terminal users misread the refusal's cause; nothing is stored either way | Name the prompt-abort producer beside the empty-pipe one | active | missing-refusal-producer | in-scope doc vs declared comparator | USER-GUIDE.md §9.2 rest-of-group list |
| R2-P2-001 | P2 | Documented keychain value bound does not match the enforced bound | security | .skilled/skills/system-skilled-bots/USER-GUIDE.md:2475 | secrets.ts:68 enforces a 4095-byte whole-line bound (`checkValue`, 708-712); doc and refusal text state a flat 1984-byte value bound | Values in a narrow window are accepted where the doc claims refusal; the refusal text itself carries the stale figure | Reconcile the enforced bound with the refusal text and the doc | active | wrong-stale-claim | in-scope doc vs declared comparator | USER-GUIDE.md §9.2 bounds list; secrets.ts refusal text |

## 4. Remediation Workstreams

- **P1 (required before merge):** WS1 — anchor refresh for ARCHITECTURE.md §6 (R1-P1-001). Mechanical: re-derive each Evidence cell from the current `bots.cjs` and re-verify by reading each cited line.
- **P2 advisories (schedule follow-up):** WS2 — document the secret-prompt abort producer (R1-P2-001); WS3 — reconcile the keychain bound figure (R2-P2-001).

## 5. Spec Seed

- Every `file:line` citation in the bots skill docs must resolve to the claimed content (the §6 drift shows citations age silently).
- A documented refusal names every producer path the code implements (the `secret-no-input` case).
- A stated store bound matches the enforced constant, in the same units.

## 6. Plan Seed

- Starter task 1: script or manual pass that extracts every `bots.cjs:NNN` / `runtime/lib/*.ts:NNN` citation from the 11 docs and asserts the cited line contains the claimed symbol or message.
- Starter task 2: USER-GUIDE §9.2 completeness pass against `readSecretValue`/`secretPromptBytes` producers.
- Starter task 3: secrets.ts bound/message reconciliation.

## 7. Traceability Status

**Core protocols (required):**
- `spec_code` — pass (iterations 1-3). Evidence: `USER-GUIDE.md:2394` ↔ `bots.cjs:409-411`; `USER-GUIDE.md:2471` ↔ `secrets.ts:179-180`; `ARCHITECTURE.md:621` ↔ `secrets.ts:56,207`; `USER-GUIDE.md:1813-1819` ↔ `event-intake.ts:42,224-225` + `event-adapters.ts:38`; `run-queue-and-answer.md:39-40` ↔ `bots.cjs:350,356`; `bot-definition.md:50-76` ↔ `routine.ts:22-45`, `definition.ts:201-381`, `skills.ts:29-32`; `schedule-lifecycle.md:38-62` ↔ `bots.cjs:601-646,2718-2728`; `status-and-inbox.md:72,82` ↔ `bots.cjs:3319-3321`, `repo-config.ts:105,134`. Residual drift: the §6 enforcement-table anchors (R1-P1-001).
- `checklist_evidence` — pass (iterations 1-3). All five dispatch-named code changes were checked against the in-scope docs each pass; findings R1-P2-001 and R2-P2-001 and the R1-P1-001 anchor set are the checklist's output.

**Overlay protocols:**
- `skill_agent` — pass (iteration 1): SKILL.md carries no concrete CLI claim contradicted by code.
- `agent_cross_runtime` — notApplicable: the declared review target names no runtime mirror surface.
- `feature_catalog_code` — notApplicable: the feature catalog is outside the declared 11-file review target.
- `playbook_capability` — notApplicable: the manual-testing playbook is outside the declared review target.
- `AC_COVERAGE`: exempt — the review target type is `files`, not a spec folder under review.

## 8. Deferred Items

- Dimension `maintainability` was never dispatched: three iterations against four configured dimensions under the `max-iterations` cap. This is the gate failure behind the FAIL verdict; a future run should dispatch it (a pattern-compliance and documentation-quality pass over the same 11 docs).
- Residual from iteration 3: the `apps`-related refusals (`apps-unknown-server` / `apps-refused` / `apps-unenforceable`, `bot-definition.md:56`) were not exhaustively verified; no contradicting line surfaced.
- A full cited-anchor audit across all 11 docs (README.md and INSTALL-GUIDE.md carry no line anchors today; other docs' anchors beyond the sampled set were not exhaustively checked).
- No frontier nodes exist (default depth mode); nothing to list from a registry frontier object.

## Dimension Expansion Map

- Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Swept: none recorded (no divergent pivot ran; the lineage rode the dimension queue correctness → security → traceability under `stopPolicy=max-iterations`).
- Remaining frontier: none recorded.

## 9. Search Ledger

- `searchCoverage` (latest record, iteration 3): requiredBugClasses [stale_claim, broken_cross_reference, missing_refusal, wrong_exit_code]; covered: []; ruledOut: all four; deferred: []; blocked: []; graphCoverageMode: graph.
- `candidateCoverage`: covered [], ruledOut [wrong_exit_code, failing_command, trust_boundary_mismatch, missing_refusal (partially — R1-P2-001)], deferred [], blocked [].
- `searchDebt`: none recorded — hasSearchDebt: false.
- `ruledOutCandidates`: enqueue extra-positional-word documentation; drained request id `.json` suffix claims; setup-record undo-shape claims; `bots secret list` state writes; child-write read-form drift; intake trust-boundary drift; `--as` rule drift; channel-link exit-code drift; §4 module-table anchor drift; README/INSTALL-GUIDE anchors; definition-grammar/budget drift; keychain-bound severity upgrade to P1.
- `cleanSearchProof`: per-ledger-row dispositions in `deltas/iter-001.jsonl` (SL-001..004), `deltas/iter-002.jsonl` (SL-101..103), `deltas/iter-003.jsonl` (SL-201..204), each with method, result and evidenceRefs.

## 10. Audit Appendix

- **Convergence summary:** stop reason `maxIterationsReached` (bound stop policy `max-iterations`, cap 3); the convergence vote stayed telemetry throughout (graph decision blocked on uncovered dimensions at every pass; `stopPolicyMaxIterations` held the decision at CONTINUE until the cap). Terminal gates: evidence pass, scope pass, coverage **fail** (missing dimensions) → `failedRequiredGateIds: ["coverage"]`.
- **Coverage summary:** dimensions covered 3/4 (correctness i1, security i2, traceability i3); maintainability uncovered. Coverage graph: 25+ nodes across scope seed, finding, dimension and file projections; blockedStop rows: none (the policy never let a blocked stop reach the ledger).
- **Ruled-out claims:** see section 9; each carries its iteration and evidence.
- **Sources reviewed:** the 11 in-scope docs (line ranges per iteration files), `.skilled/bin/bots.cjs`, and 11 `runtime/lib` modules; full lists in `iterations/iteration-001.md` through `iteration-003.md` `## Files Reviewed`.
- **Cross-reference appendix — Core Protocols:** spec_code (pass, i1-3), checklist_evidence (pass, i1-3).
- **Cross-reference appendix — Overlay Protocols:** skill_agent (pass, i1), agent_cross_runtime (notApplicable), feature_catalog_code (notApplicable, i3), playbook_capability (notApplicable, i3).
- **Iteration verdicts (leaf self-reports):** i1 CONDITIONAL, i2 CONDITIONAL, i3 CONDITIONAL — each maps active P1 + no P0 per the iteration contract; the release verdict above is recomputed from the registry and terminal gates per the fan-out contract.
