# Deep Review Report — lineage glm

**Run:** session `fanout-glm-1796356943641-754yyg` · generation 1 · lineageMode new · spec folder `specs/system-skilled-bots/004-continuous-improvement`
**Review target (files):** system-skilled-bots tests — the vitest suite under `.skilled/skills/system-skilled-bots/runtime/tests` against `runtime/lib` and `.skilled/bin/bots.cjs`, weighted on the cycle 01–04 files (answer.ts, channel-setup.ts, first-run-setup.ts, request-drain.ts, secrets.ts, setup-steps.ts, bots.cjs). Scope: the 20 paths in `review-scope-files.txt`. The Rust crate (`.skilled/crates/**`) is out of scope.
**Stop:** `maxIterationsReached` (stopPolicy max-iterations, maxIterations 2) · terminal gates recorded at iteration-2 (ledger sequence 4).

---

## 1. Executive Summary

- **Overall verdict: FAIL** — the required **coverage** quality gate is still failing at the terminal stop (traceability and maintainability dimensions uncovered when the 2-iteration cap was reached), per the verdict the registry and state log recompute (`review-verdict.cjs`: `failed_required_gate_ids: ["coverage"]`). No active P0 exists; the evidence and scope gates pass.
- **hasAdvisories:** false (verdict is not PASS).
- **P0/P1/P2 counts (the counts the verdict used):** P0=0, P1=1, P2=4 — all five findings active in `deep-review-findings-registry.json`.
- **Self-check outcomes:** the run's single P0/P1 finding F1-P1-001 was adjudicated twice: in-iteration (iteration 1, compact skeptic/referee, confidence 0.85) and at synthesis (iteration 2 closed its counterevidence: the executor-side `options.as` reads at bots.cjs:338-344, 917, 1398, 1622, 2116-2120, 3443 belong to link/send/answer paths; no roster re-validation exists). Referee confirmed **P1, no change**; the `deep_review.claim_adjudication` row is in the state log. No finding was downgraded or called a false positive.
- **Review scope summary:** 2 iterations over a 20-file scope (~48k lines) with grep-swept targeted reads. Iteration 1 (correctness) mapped the operator's ten named recent fixes to covering tests — 9 of 10 verified covered, roster `--as` verified uncovered — and swept weak assertions and timer patterns. Iteration 2 (security) verified the secret-handling, permission, name-grammar, approver/confirm-gate and env-isolation surfaces and resolved the deferred flaky-timer rows.
- **Operator review focus (config.reviewFocus, verbatim):** "Test defects only. Look for: public behaviour in the listed runtime/lib files or bots.cjs that no test would catch if it broke (name the function and the mutation that would survive, for example flipping a condition or deleting a line); flaky tests (real timers, sleeps, Date.now, shared temp dirs or env between tests, order dependence); weak assertions that pass whatever the code does (toBeTruthy on a string, toContain on a fragment every branch prints, expect inside a branch that never runs, a try/catch that swallows failure); and missing coverage of the recent fixes: enqueue rejecting --event-id with --key, bots <typo> --help exiting non-zero, channel --secret name check, setup --check pending channel rows, grant expiry next step, roster --as hint, own-tunnel step list, channel setup --remove refusing --as, identity-unknown remedy, keychain byte bound. The Rust crate (.skilled/crates/**) is out of scope. Report only defects tied to a file and line plus the evidence."
- **Leaf self-report lines:** iteration-001 `Review verdict: CONDITIONAL`, iteration-002 `Review verdict: CONDITIONAL` (each maps only that iteration's active findings, per the leaf contract). The verdict above is the registry-recomputed release verdict, which additionally weighs the failed required coverage gate.

## 2. Planning Trigger

`/speckit:plan` **is required**: one active P1 plus the failed coverage gate call for a remediation plan before the packet may close.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id": "F1-P1-001", "severity": "P1", "file": ".skilled/bin/bots.cjs", "line": 473, "title": "Untested CLI guard: channel roster takes no --as", "dimension": "correctness"},
    {"id": "F2-P2-001", "severity": "P2", "file": ".skilled/bin/bots.cjs", "line": 503, "title": "Sibling takes-no guards on channel drain/listen uncovered", "dimension": "correctness"},
    {"id": "F3-P2-002", "severity": "P2", "file": ".skilled/bin/bots.cjs", "line": 520, "title": "channel setup --remove guard covered only on its --as arm", "dimension": "correctness"},
    {"id": "F4-P2-003", "severity": "P2", "file": ".skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts", "line": 133, "title": "bots <typo> --help exit contract verified only at parse level", "dimension": "correctness"},
    {"id": "F5-P2-004", "severity": "P2", "file": ".skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts", "line": 359, "title": "Load-sensitive upper-bound timing assertion around the 10s keychain kill", "dimension": "security"}
  ],
  "remediationWorkstreams": [
    {"id": "WS-1", "priority": "P1", "title": "Lock the roster --as refusal with a process- or parse-level test", "findings": ["F1-P1-001"]},
    {"id": "WS-2", "priority": "P2", "title": "Cover the sibling guard arms (drain/listen takes-no; setup --remove non--as arms) and the typo+--help process exit", "findings": ["F2-P2-001", "F3-P2-002", "F4-P2-003"]},
    {"id": "WS-3", "priority": "P2", "title": "Widen the keychain kill-read assertion window or assert the kill cause instead of wall-clock", "findings": ["F5-P2-004"]},
    {"id": "WS-4", "priority": "gate", "title": "Close the coverage gate: run D3 Traceability and D4 Maintainability iterations over the same target", "findings": []}
  ],
  "specSeed": [
    "Extend the continuous-improvement loop's fix-discipline row: every CLI parse-guard fix lands with a test asserting the exact refusal line and exit code (AC-003's fail-before-fix, currently unproven for roster --as).",
    "Record in the packet that the 2-iteration fan-out cap leaves D3/D4 uncovered; a rerun with a higher cap or narrower dimension set closes the coverage gate."
  ],
  "planSeed": [
    "Add `channel roster add ada --role owner --as bob` → exit 2, stderr `bots: channel roster takes no --as` (kills a deletion of bots.cjs:473).",
    "Parametrise the guard-family test over `channel drain|listen` × `--role|--secret|--as` (bots.cjs:503-504, 512-513).",
    "Extend cli-run.vitest.ts:127 to cover the `--secret`, `--tunnel` and `--hostname` arms of the `channel setup --remove` guard (bots.cjs:520-521).",
    "Add a process-level test: `bots badverb --help` exits non-zero via usageExit (bots.cjs:3328-3332).",
    "In secrets.vitest.ts:346-362, replace `elapsed < 15_000` with an assertion on the refusal reason/detail (already exact at :357-358) and drop the wall-clock upper bound, or raise the headroom above the CI noise floor."
  ],
  "findingClasses": {"F1-P1-001": "instance-only", "F2-P2-001": "class-of-bug", "F3-P2-002": "instance-only", "F4-P2-003": "instance-only", "F5-P2-004": "test-isolation"},
  "affectedSurfacesSeed": {
    "F1-P1-001": ["bots channel roster", "parseArgs guard family", "CLI usage contract"],
    "F2-P2-001": ["bots channel drain", "bots channel listen", "parseArgs guard family"],
    "F3-P2-002": ["bots channel setup --remove", "parseArgs guard family"],
    "F4-P2-003": ["bots <unknown-verb> --help", "usageExit mapping", "process exit codes"],
    "F5-P2-004": ["secrets kill-read timeout test", "CI runner load", "vitest timeout budget"]
  },
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

| ID | Sev | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | Finding class | Scope proof | Affected surface hints |
|----|-----|-------|-----------|-----------|----------|--------|--------------------|-------------|---------------|-------------|------------------------|
| F1-P1-001 | P1 | Untested CLI guard: `channel roster takes no --as` | correctness | .skilled/bin/bots.cjs:473 | `rg "takes no --as" runtime/tests/*.vitest.ts` → only cli-run.vitest.ts:129 and :1424; zero roster hits; roster handler (bots.cjs:468-479) never reads options.as | Deleting bots.cjs:473 survives the whole suite; `channel roster add ada --role owner --as bob` flips from exit-2 refusal to silent acceptance | Add a test asserting exit 2 + exact first stderr line `bots: channel roster takes no --as` | active (adjudicated ×2, confirmed P1) | instance-only | guard asserted nowhere in the 13 in-scope suites | ["bots channel roster", "parseArgs guard family", "CLI usage contract"] |
| F2-P2-001 | P2 | Sibling takes-no guards on `channel drain`/`channel listen` uncovered | correctness | .skilled/bin/bots.cjs:503-504, 512-513 | `rg "drain takes no\|listen takes no" runtime/tests` → zero hits | Removing any arm of the six refusals is uncaught; the option is silently ignored | Parametrise one test over drain/listen × --role/--secret/--as | active | class-of-bug | same guard pattern as F1; same grep | ["bots channel drain", "bots channel listen", "parseArgs guard family"] |
| F3-P2-002 | P2 | `channel setup --remove` guard covered only on its --as arm | correctness | .skilled/bin/bots.cjs:520-521 | cli-run.vitest.ts:127-129 is the guard's only test, covering --as only | Dropping `secret`/`tunnel`/`hostname` from the guard list survives the suite | Extend cli-run.vitest.ts:127 to the other three arms | active | instance-only | single covering test read in full | ["bots channel setup --remove", "parseArgs guard family"] |
| F4-P2-003 | P2 | `bots <typo> --help` exit contract verified only at parse level | correctness | .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:133-136 | `rg "unknown verb\|runCli\(world, \['…bad"` → only the parse-level test; process-level usage exit asserted only for other argv (cli-run.vitest.ts:51) | A regression routing typo+--help to the help path with exit 0 would survive every in-scope test | Add a process-level test: `bots badverb --help` exits non-zero | active | instance-only | composition parse-error → usageExit (bots.cjs:3328-3332) untested end to end; parseArgs never sets both help and error, so the help-before-error order is currently harmless | ["bots <unknown-verb> --help", "usageExit mapping", "process exit codes"] |
| F5-P2-004 | P2 | Load-sensitive upper-bound timing assertion around the 10 s keychain kill | security | .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:359 | KEYCHAIN_TIMEOUT_MS=10_000 (secrets.ts:65); asserted `elapsed < 15_000` (secrets.vitest.ts:359); vitest budget 20_000 (:361); the only load-sensitive timing direction in the scope (the other is a load-safe lower bound, answer.vitest.ts:540) | On a loaded runner the 5 s headroom can breach, failing a test whose behaviour is correct | Assert the refusal reason/detail (already exact at :357-358) and drop or widen the wall-clock bound | active | test-isolation | both timing assertions in scope read in full; race tests are winner-independent | ["secrets kill-read timeout test", "CI runner load", "vitest timeout budget"] |

## 4. Remediation Workstreams

Ordered: no P0 workstreams. P1 first, then P2 advisories.

1. **WS-1 (P1):** Lock the roster `--as` refusal with a test (F1-P1-001). One test, exact-message assertion, kills the single-line mutation.
2. **WS-2 (P2 advisory):** Guard-family coverage (F2-P2-001, F3-P2-002, F4-P2-003) — parametrised refusal tests over the sibling arms and the typo+--help process exit.
3. **WS-3 (P2 advisory):** Kill-read timing bound (F5-P2-004) — assert cause, not wall clock.
4. **WS-4 (gate):** Coverage gate — D3 Traceability and D4 Maintainability were never reviewed; a rerun over the same target closes the failed required gate.

## 5. Spec Seed

- Fold "every parse-guard fix lands with its exact-refusal test" into the packet's fix discipline (AC-003 currently unproven for roster `--as`; evidence: acceptance-criteria.md:56, bots.cjs:473).
- Record the fan-out cap's coverage cost in the packet: with maxIterations 2 over four dimensions the coverage gate cannot pass; scope fan-out runs accordingly (maxIterations ≥ dimension count, or a narrower `--dimensions` set).

## 6. Plan Seed

- Seed tasks are the five bullets in the Planning Packet's `planSeed` (§2), each with its file:line and the mutation it kills.
- Verification for every task: `npm test` (suite + typecheck per AC-001) green, and the new test fails against the parent commit per AC-003.

## 7. Traceability Status

Core protocols first:

| Protocol | Level | Status | Evidence / unresolved drift |
|----------|-------|--------|------------------------------|
| `spec_code` | core | pass | The ten operator-named fixes mapped to covering tests (9/10 verified: cli-run.vitest.ts:120-136, cli-channel.vitest.ts:169-177, cli-setup.vitest.ts:286-297, answer.vitest.ts:1300-1328, channel-setup.vitest.ts:1050-1069 + 684-697, cli-run.vitest.ts:127-129, identity-refusal.vitest.ts:21-41, secrets.vitest.ts:323-335); the uncovered fix (roster `--as`) is filed as F1-P1-001. Security surfaces verified covered in iteration 2 (queued-run.vitest.ts:54-63; secrets.vitest.ts:284-289, 315-320; cli-channel.vitest.ts:163-165; channel-setup.vitest.ts:272-286; cli-run.vitest.ts:81-83). No unresolved drift beyond the filed findings. |
| `checklist_evidence` | core | partial | AC-003 (acceptance-criteria.md:56) requires each fix's new test to fail pre-fix; unproven for roster `--as` (no covering test exists). The AC rows themselves are consistently `Unmet`/in-progress — no stale-evidence drift claimed. Unresolved: the fail-before-fix proof for F1's future test. |

Overlay protocols — all `notApplicable` for a files-target test review (no skill/agent, cross-runtime, feature-catalog or playbook surface inside the declared scope): `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability`.

**AC_COVERAGE:** exempt — the review target type is `files`, not the spec folder.

## 8. Deferred Items

- The registry holds no `frontier` object (default depth mode), so no frontier follow-ups are listed.
- The iteration-1 flaky-timer deferral was resolved in iteration 2 (one P2 filed, two sites ruled out); `searchDebt` is empty.
- Follow-up review work (does not change this verdict): D3 Traceability and D4 Maintainability iterations over the same target — the coverage gate's named gap (WS-4).

## Dimension Expansion Map

Breadth record only; it does not alter the verdict, findings or self-check results.

- Completed pivots: 0 · Failed pivots: 0 · Audited overrides: 0 (registry `divergence` all empty; `saturatedDirections: []`).
- Selected review directions: iteration 1 D1 Correctness (named-fix coverage matrix, weak-assertion sweep, guard-family sweep); iteration 2 D2 Security (secret-handling, permissions, name grammar, approver/confirm gates, env isolation, flaky-timer resolution).
- Remaining frontier: D3 Traceability, D4 Maintainability — uncovered at the stop (`missing-dimensions`).

## 9. Search Ledger

- `searchCoverage`: requiredBugClasses [untested_cli_guard, missing_fix_coverage, weak_assertion, flaky_timer]; covered [untested_cli_guard, missing_fix_coverage, flaky_timer]; ruledOut [weak_assertion]; deferred []; blocked []; graphCoverageMode `graphless_fallback`.
- `candidateCoverage`: byBugClass — untested_cli_guard covered (it.1,2); missing_fix_coverage covered (it.1,2); flaky_timer covered (it.1,2); weak_assertion ruledOut (it.1,2); env_isolation ruledOut (it.2); missing_gate_coverage ruledOut (it.2).
- `searchDebt`: [] — `hasSearchDebt: false`.
- `ruledOutCandidates` / `cleanSearchProof`:
  - SL-003 (weak_assertion, it.1): "no assertion found that passes whatever the code does" — evidence cli-channel.vitest.ts:100-101.
  - SL-006 (env_isolation, it.2): "env and temp-dir hygiene verified clean" — evidence activity.vitest.ts:39-45.
  - SL-007 (missing_gate_coverage, it.2): "gate refusal path covered" — evidence channel-setup.vitest.ts:272-286.

## 10. Audit Appendix

- **Convergence summary:** stopPolicy max-iterations; convergence treated as telemetry before the cap. Registry convergenceScore 0.889 at the stop; newFindingsRatio 1.0 (iteration 1), 0.111 (iteration 2). Terminal stop reason `maxIterationsReached`, recorded with the terminal-gates row.
- **Coverage summary:** dimensions covered 2/4 (correctness, security); traceability and maintainability uncovered → required coverage gate `fail` (`missing-dimensions`); evidence gate `pass` (`all-findings-cited`); scope gate `pass` (`all-findings-in-scope`).
- **Ruled-out claims:** the nine verified-covered named fixes and the five ruled-out directions listed in §9 and iteration narratives, each with file:line evidence.
- **Sources reviewed:** `.skilled/bin/bots.cjs`; `runtime/lib/{answer,channel-setup,first-run-setup,request-drain,secrets,setup-steps}.ts` (targeted regions); the 13 in-scope vitest suites (targeted regions + full reads of secrets/identity-refusal/queued-run-critical regions); `acceptance-criteria.md` (traceability context); doctrine `review-core.md`.
- **Cross-reference appendix — Core Protocols:** `spec_code` pass (it.1, it.2); `checklist_evidence` partial (it.2).
- **Cross-reference appendix — Overlay Protocols:** `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability` — all notApplicable (it.2).
- **Lineage artifacts:** config, state log (gateway-projected), findings registry, dashboard, strategy, `iterations/iteration-001..002.md`, `deltas/iter-001..002.jsonl`, `resource-map.md` (emitted by this lineage), records/ ledger events. Review target files were never modified.
