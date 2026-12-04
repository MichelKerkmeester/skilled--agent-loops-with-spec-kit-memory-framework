# Deep Review Report - system-skilled-bots vitest suite (lineage `deepseek`)

Run: `fanout-deepseek-1796356943641-754yyg` · generation 1 · lineageMode `new` · cycle-05 fan-out lineage `deepseek`
Stop reason: `maxIterationsReached` (cap 2, `stopPolicy: max-iterations`)

## 1. Executive Summary

- **Overall verdict: FAIL** — no active P0, but the required `coverage` quality gate is still failing at the terminal stop (`coverage-too-young`, `terminal-gates.cjs` exit 0 with `failed_required_gate_ids: ["coverage"]`), and the contract maps a failing required gate at the stop to FAIL regardless of the finding severities.
- **hasAdvisories: false** (the verdict is not PASS, so the advisory flag does not apply).
- **Counts the verdict used:** P0 = 0, P1 = 1, P2 = 4, active = 5, searchDebt = 1.
- **Adversarial self-check:** one active P1 was re-examined. The Skeptic's challenge was that `cli-run.vitest.ts:133` already pins the parser's decision; the Referee kept P1 because the half the cycle-04 commit touched is the exit status, and that half has no case. No severity changed, so no adjudication row was written.
- **Review scope:** 20 files from `review-scope-files.txt` — six `runtime/lib` modules, `.skilled/bin/bots.cjs`, and thirteen vitest files. Read in full or in part: 10 of the 20; `queued-run.vitest.ts`, `request-queue.vitest.ts` and `workflow.vitest.ts` were not read and are reported as deferred search debt rather than clean.
- **Operator review focus (verbatim, from `deep-review-config.json` → `reviewFocus`):** "Test defects only. Look for: public behaviour in the listed runtime/lib files or bots.cjs that no test would catch if it broke (name the function and the mutation that would survive, for example flipping a condition or deleting a line); flaky tests (real timers, sleeps, Date.now, shared temp dirs or env between tests, order dependence); weak assertions that pass whatever the code does (toBeTruthy on a string, toContain on a fragment every branch prints, expect inside a branch that never runs, a try/catch that swallows failure); and missing coverage of the recent fixes: enqueue rejecting --event-id with --key, bots <typo> --help exiting non-zero, channel --secret name check, setup --check pending channel rows, grant expiry next step, roster --as hint, own-tunnel step list, channel setup --remove refusing --as, identity-unknown remedy, keychain byte bound. The Rust crate (.skilled/crates/**) is out of scope. Report only defects tied to a file and line plus the evidence."
- **Why the coverage gate failed:** the fan-out bound all four dimensions into a two-iteration budget, so `security`, `traceability` and `maintainability` were first satisfied in the final iteration. The gate requires a stabilization pass after full dimension coverage, and the cap left none.

## 2. Planning Trigger

`/speckit:plan` **is required**: the verdict is FAIL on a required gate and one P1 finding stands.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": ["R1-P1-001", "R1-P2-001", "R1-P2-002", "R1-P2-003", "R2-P2-001"],
  "remediationWorkstreams": [
    "W1: add the process-level case for a typo'd verb plus --help (R1-P1-001)",
    "W2: close the two untested parseChannel --as guards (R2-P2-001)",
    "W3: remove or re-anchor the two flake vectors (R1-P2-001, R1-P2-002)",
    "W4: pin the identity refusal exit code on enqueue (R1-P2-003)",
    "W5: read the three deferred scope files in a follow-up pass and record their coverage"
  ],
  "specSeed": [
    "State that the reviewed artifact is the vitest suite, so a finding about a missing case is a defect of the target rather than a request for production change",
    "Record the exit-status boundary (`bots.cjs` `main` -> `parseArgs` -> `usageExit`) as a surface the suite must pin end to end",
    "Name the deferred scope files so a later pass does not inherit them as clean"
  ],
  "planSeed": [
    "Add `expect(runCli(world, ['badverb','--help']).status).toBe(2)` beside the parseArgs case at cli-run.vitest.ts:133",
    "Add `parseArgs(['channel','roster','add','bob','--role','owner','--as','alice'])` and the `channel unlink --as` twin beside cli-run.vitest.ts:127",
    "Assert the two children overlapped in answer.vitest.ts:493 (both ready files exist before either answers) or fail the case when the wait expires",
    "Replace the `elapsed < 15_000` bound at secrets.vitest.ts:356 with an assertion on the refusal, or raise the case timeout instead of the product bound",
    "Change identity-refusal.vitest.ts:27 from `not.toBe(0)` to `toBe(4)`"
  ],
  "findingClasses": ["missing-test-coverage", "flaky-test", "weak-assertion"],
  "affectedSurfacesSeed": [
    ".skilled/bin/bots.cjs: main, parseArgs, parseChannel",
    ".skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts",
    ".skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts",
    ".skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts",
    ".skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

| ID | Severity | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | findingClass | scopeProof | affectedSurfaceHints |
|---|---|---|---|---|---|---|---|---|---|---|---|
| R1-P1-001 | P1 | A typo'd verb followed by `--help` has no end-to-end exit-status test | correctness | `runtime/tests/cli-run.vitest.ts:133` | `parseArgs(['badverb','--help'])` asserted as `{error}`; no case spawns the CLI with a bad verb; the only usage-exit case is `:47-52` on the valid `run` verb | A change in `main` that answers `--help` from `argv` before parsing keeps the suite green while `bots badverb --help` exits 0 | Add `runCli(world,['badverb','--help'])` asserting the usage exit | active | missing-test-coverage | Both anchors in `review-scope-files.txt` | `bots.cjs` `main`, `usageExit` |
| R1-P2-001 | P2 | The answer race can silently degrade to two sequential answers | correctness | `runtime/tests/answer.vitest.ts:57` | `ANSWER_CHILD` busy-waits 15 s on `Date.now()` then proceeds; no assertion proves overlap | On a slow box the case passes without exercising the concurrent path | Assert both ready files before either answers, or fail on wait expiry | active | flaky-test | In-scope test file | `answerItem` lock path |
| R1-P2-002 | P2 | A wall-clock elapsed bound turns machine speed into a product assertion | correctness | `runtime/tests/secrets.vitest.ts:356` | `elapsed < 15_000` around a 10 s deadline; the refusal is already asserted on the preceding lines | A loaded runner fails a correct refusal | Drop the bound or raise the case timeout | active | flaky-test | In-scope test file | keychain read timeout in `secrets.ts` |
| R1-P2-003 | P2 | `not.toBe(0)` where the sibling case pins the documented code | correctness | `runtime/tests/identity-refusal.vitest.ts:27` | Enqueue refusal asserts non-zero; the sibling at `:50` asserts `4` | The enqueue identity exit code is unpinned | Change to `toBe(4)` | active | weak-assertion | In-scope test file | identity-unknown exit code |
| R2-P2-001 | P2 | The `--as` refusals on `channel roster` and `channel unlink` have no test at any layer | traceability | `.skilled/bin/bots.cjs:473` | `rg 'takes no --as'` over `runtime/tests` returns only `channel setup --remove` and `remember --list` | Deleting `:473` leaves the suite green and `--as` silently ignored on a roster write | Add the two `parseArgs` cases beside `cli-run.vitest.ts:127` | active | missing-test-coverage | Both anchors in `review-scope-files.txt` | `parseChannel` roster and unlink branches |

## 4. Remediation Workstreams

1. **W1 (P1, must fix):** the exit-status case for a typo'd verb plus `--help`. One test, one line of arrangement: `runCli(world, ['badverb', '--help'])` asserting the usage exit code, placed beside `cli-run.vitest.ts:133`. It is the only coverage that separates "the parser refuses" from "the CLI refuses".
2. **W2 (P2, same family):** the two `parseChannel` `--as` refusals at `bots.cjs:465` and `:473`. Add the parse cases beside the existing `channel setup --remove --as` case at `cli-run.vitest.ts:127`.
3. **W3 (P2, flake vectors):** the answer-race handshake (`answer.vitest.ts:57`) and the wall-clock bound (`secrets.vitest.ts:356`). Both are cheap fixes that stop the suite reporting machine speed as product behaviour.
4. **W4 (P2, weak assertion):** `identity-refusal.vitest.ts:27` to `toBe(4)`.
5. **W5 (search debt, not a finding):** read `queued-run.vitest.ts`, `request-queue.vitest.ts` and `workflow.vitest.ts` in a follow-up pass. They are deferred, not clean.

## 5. Spec Seed

- Record that this review's target is the test suite, so a missing case is the defect and the production code is the reference, not the thing to change.
- Name the exit-status boundary (`main` → `parseArgs` → `usageExit`) as a surface the suite must pin at the process level, since the parser unit cases cannot see it.
- Carry the three deferred scope files forward explicitly so a later pass does not read "no finding" as "no defect".

## 6. Plan Seed

- `runtime/tests/cli-run.vitest.ts`: add the bad-verb-plus-help spawn case and the two `parseChannel --as` cases.
- `runtime/tests/answer.vitest.ts`: make the race handshake prove overlap.
- `runtime/tests/secrets.vitest.ts`: replace the elapsed bound with the behaviour already asserted, or widen the case timeout.
- `runtime/tests/identity-refusal.vitest.ts`: pin exit `4` on the enqueue refusal.

## 7. Traceability Status

**Core protocols**

| Protocol | Status | Evidence | Drift |
|---|---|---|---|
| `spec_code` | pass | `specs/system-skilled-bots/004-continuous-improvement/cycles.md:23`; `cli-run.vitest.ts:120`, `:127`, `:133`; `cli-channel.vitest.ts:167`; `identity-refusal.vitest.ts:33`; `secrets.vitest.ts:323` | None for the ten named fixes; the two `parseChannel --as` guards are the exception and are filed as R2-P2-001 |
| `checklist_evidence` | notApplicable | `acceptance-criteria.md` | The target is a test suite; no acceptance row is claimed as evidenced |

**Overlay protocols**

| Protocol | Status | Reason |
|---|---|---|
| `skill_agent` | notApplicable | No agent definition is under review |
| `agent_cross_runtime` | notApplicable | No runtime mirror is under review |
| `feature_catalog_code` | notApplicable | No feature catalog entry is under review |
| `playbook_capability` | notApplicable | No playbook capability is under review |

**AC_COVERAGE:** exempt (the target type is `files`, not a spec folder).

## 8. Deferred Items

- `runtime/tests/queued-run.vitest.ts`, `runtime/tests/request-queue.vitest.ts`, `runtime/tests/workflow.vitest.ts`: in scope, unread in both iterations, recorded as `searchDebt` (SL-106). Not reported clean.
- `runtime/tests/first-run-setup.vitest.ts`: read only around its channel rows and its next-command ordering case; the remaining ~1.8k lines are deferred.
- No `frontier` object exists in the registry, so there are no exhausted or blocked frontier nodes to carry.

## Dimension Expansion Map

- Saturated directions: none. Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Selected review directions: correctness (iteration 1); security, traceability, maintainability (iteration 2).
- Remaining frontier: none recorded — the run is depth `default`, so no frontier store was opened.

## 9. Search Ledger

- **searchCoverage:** required bug classes `missing_test_coverage`, `weak_assertion`, `flaky_test`, `secrecy_assertion`; covered `missing_test_coverage`, `secrecy_assertion`; ruled out `flaky_test`, `weak_assertion`; deferred one row; blocked none; `graphCoverageMode: graphless_fallback`.
- **searchDebt:** non-empty (`hasSearchDebt: true`) — SL-106, the two unread queue test files.
- **candidateCoverage:** `surviving_mutation` was ruled out across iteration 1 after the parser-only coverage was traced to the `main` seam; `missing_test_coverage` remains partly deferred.
- **ruledOutCandidates / cleanSearchProof:** the six ruled-out directions in the iteration artifacts (offset drift, `runCli` argument appending, identity `toContain` fragments, `nextFireAt` clock race, `indexOf` not-found guard, `item-busy` lower bound) plus the isolation audit.

## Audit Appendix

### Convergence summary

| Iteration | Focus | P0 | P1 | P2 | newFindingsRatio | Verdict |
|---|---|---|---|---|---|---|
| 1 | correctness | 0 | 1 | 3 | 1.000 | CONDITIONAL |
| 2 | security, traceability, maintainability | 0 | 0 | 1 | 0.111 | CONDITIONAL |

Run convergence score (reducer): 0.889. Terminal gates: `evidence` pass, `scope` pass, `coverage` **fail** (`coverage-too-young`).

### Coverage summary

Dimension coverage 4 of 4 (correctness, security, traceability, maintainability). The fourth dimension was first satisfied in the final iteration, which is why the coverage gate is still young at the stop.

### Ruled-out claims (six)

`CLOCK_OFFSET_MS` drift; `runCli` argument appending; identity `toContain` fragments; `nextFireAt` clock race; `indexOf` not-found guard; `item-busy` real-time lower bound. Two of the six were drafted as findings and withdrawn after a direct read of the surrounding case, which is recorded in iteration 2's Ruled Out section.

### Sources reviewed

`.skilled/bin/bots.cjs`; `runtime/lib` modules were referenced through their tests rather than read whole; `runtime/tests/{cli-run,answer,secrets,identity-refusal,cli-channel,cli-setup,setup-steps,channel-setup,first-run-setup}.vitest.ts`; `runtime/tests/support.ts`; `runtime/tests/runner-support.ts`; `specs/system-skilled-bots/004-continuous-improvement/cycles.md`.

### Cross-reference appendix — Core Protocols

`spec_code` pass, `checklist_evidence` notApplicable. Evidence paths are listed in section 7.

### Cross-reference appendix — Overlay Protocols

`skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability`: all notApplicable, each with the reason given in section 7.
