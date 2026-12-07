# Deep Review Synthesis — Continuous Improvement Cycle 05 / Luna

## Executive Summary

- **Overall verdict: FAIL** — `review-verdict.cjs` returned FAIL because the terminal coverage gate failed. The evidence and scope gates passed.
- **hasAdvisories:** false under the review verdict contract because the verdict is FAIL; four active P2 suggestions remain.
- **Counts used by the verdict:** P0=0, P1=0, P2=4; search debt=0.
- **Stop reason:** `maxIterationsReached` at the configured two-iteration cap.
- **Dimension coverage:** correctness and security reviewed (2/4); traceability and maintainability were not reviewed. The terminal coverage gate records `missing-dimensions`.
- **Self-check outcomes:** no P0/P1 candidate was raised, so the P0 Hunter/Skeptic/Referee and gate-relevant P1 skeptic/referee protocols were not required. P2 findings were recorded with evidence and cases.
- **Review scope:** the pre-bound 20-file JavaScript source/test list in `review-scope-files.txt`; Rust and other paths remain outside scope.
- **Operator review focus:** Test defects only. Look for: public behaviour in the listed runtime/lib files or bots.cjs that no test would catch if it broke (name the function and the mutation that would survive, for example flipping a condition or deleting a line); flaky tests (real timers, sleeps, Date.now, shared temp dirs or env between tests, order dependence); weak assertions that pass whatever the code does (toBeTruthy on a string, toContain on a fragment every branch prints, expect inside a branch that never runs, a try/catch that swallows failure); and missing coverage of the recent fixes: enqueue rejecting --event-id with --key, bots <typo> --help exiting non-zero, channel --secret name check, setup --check pending channel rows, grant expiry next step, roster --as hint, own-tunnel step list, channel setup --remove refusing --as, identity-unknown remedy, keychain byte bound. The Rust crate (.skilled/crates/**) is out of scope. Report only defects tied to a file and line plus the evidence.

## Planning Trigger

**Planning Packet**

`/speckit:plan` is required because the review verdict is FAIL at a required terminal gate. The coverage failure itself requires a follow-up `/deep:review` pass for the two unreviewed dimensions; the P2 findings below are test-only remediation work.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "R1-P2-001",
      "severity": "P2",
      "title": "Answer race tests use wall-clock time for their barrier and elapsed check",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:536",
      "findingClass": "test-isolation",
      "scopeProof": "The exact scoped test uses Date.now for its peer-ready deadline and elapsed lock-wait assertion.",
      "affectedSurfaceHints": ["answer concurrency barrier", "stale-lock timing test"],
      "evidenceRefs": [".skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:57-58", ".skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:536-540"]
    },
    {
      "id": "R1-P2-002",
      "severity": "P2",
      "title": "Identity refusal test leaves one remediation unprotected",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:23",
      "findingClass": "matrix/evidence",
      "scopeProof": "The renderer prints two remedies; scoped test assertions cover only the identity/config text.",
      "affectedSurfaceHints": ["bots CLI identity refusal", "identity-refusal.vitest.ts"],
      "evidenceRefs": [".skilled/bin/bots.cjs:804-805", ".skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:23-25"]
    },
    {
      "id": "R1-P2-003",
      "severity": "P2",
      "title": "Standing-grant test does not check the next request after expiry",
      "dimension": "correctness",
      "file": ".skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:1345",
      "findingClass": "matrix/evidence",
      "scopeProof": "The scoped test checks grant duration and the active decision, with no assertion at or after expiresAt.",
      "affectedSurfaceHints": ["standing-grant expiry", "answer.vitest.ts"],
      "evidenceRefs": [".skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:1331-1347"]
    },
    {
      "id": "R2-P2-001",
      "severity": "P2",
      "title": "Authorized channel link with --as is only exercised on Darwin",
      "dimension": "security",
      "file": ".skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:146",
      "findingClass": "security-test-coverage",
      "scopeProof": "Both the conditional test and the CLI actor-resolution/forwarding code are in the declared 20-file scope.",
      "affectedSurfaceHints": ["bots channel link --as", "TTY actor authorization", "channel-link actor attribution"],
      "evidenceRefs": [".skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:146-165", ".skilled/bin/bots.cjs:350-351", ".skilled/bin/bots.cjs:1630"],
      "downgradeTrigger": "If the supported test matrix is macOS-only, or the PTY helper cannot exercise other supported hosts, the cross-platform portion is not an active gap."
    }
  ],
  "remediationWorkstreams": [
    {"priority": "P2", "findingIds": ["R1-P2-001"], "action": "Replace wall-clock test deadlines and elapsed assertions with a deterministic readiness signal and monotonic timing."},
    {"priority": "P2", "findingIds": ["R1-P2-002", "R2-P2-001"], "action": "Assert the full identity refusal guidance and exercise the authorized and off-roster TTY --as channel-link paths on every supported platform."},
    {"priority": "P2", "findingIds": ["R1-P2-003"], "action": "Add a next-request assertion at or after expiresAt and verify a fresh approval is required."}
  ],
  "specSeed": [
    "Specify a deterministic answer-race barrier and cover clock-independent stale-lock behavior.",
    "Require identity-unknown refusal tests to assert every supported remediation.",
    "Require a post-expiry standing-grant request to re-enter approval.",
    "Define platform coverage for TTY channel linking with --as, including authorized attribution and off-roster refusal."
  ],
  "planSeed": [
    "Implement the four scoped P2 test improvements above.",
    "Run a further bounded review over traceability and maintainability; the configured two-pass cap ended before those dimensions were covered."
  ],
  "findingClasses": {
    "test-isolation": ["R1-P2-001"],
    "matrix/evidence": ["R1-P2-002", "R1-P2-003"],
    "security-test-coverage": ["R2-P2-001"]
  },
  "affectedSurfacesSeed": [
    "answer concurrency barrier",
    "stale-lock timing test",
    "bots CLI identity refusal",
    "identity-refusal.vitest.ts",
    "standing-grant expiry",
    "answer.vitest.ts",
    "bots channel link --as",
    "TTY actor authorization",
    "channel-link actor attribution"
  ],
  "fixCompletenessRequired": false
}
```

The packet fields above are sourced from the reducer registry plus the two state-log `findingDetails` records. The reducer registry preserves the new iteration's finding metadata, but its three iteration 1 entries still have null/empty class, scope-proof, and surface-hint fields because the write-once iteration 1 delta omitted them; the iteration 1 state record contains those fields, so the packet uses the state-record values rather than prose reconstruction.

## Active Finding Registry

All four findings remain open and are P2. No active P0/P1 is present.

1. **R1-P2-001 — P2 — correctness:** Answer race tests use wall-clock time for their barrier and elapsed check. **Location:** `answer.vitest.ts:536`. **Evidence:** `answer.vitest.ts:57-58, 536-540`. **Impact:** clock adjustment can open the peer barrier early or make the elapsed assertion flaky. **Fix:** use an explicit peer-ready signal and monotonic/deterministic timing. **Disposition:** active advisory. **Class:** `test-isolation`. **Scope proof:** exact scoped test uses Date.now for its peer-ready deadline and elapsed lock-wait assertion. **Affected surfaces:** answer concurrency barrier; stale-lock timing test.
2. **R1-P2-002 — P2 — correctness:** Identity refusal test leaves one remediation unprotected. **Location:** `identity-refusal.vitest.ts:23`. **Evidence:** `bots.cjs:804-805`; `identity-refusal.vitest.ts:23-25`. **Impact:** removing the origin-remote remedy would not fail the test. **Fix:** assert the origin-remote remedy as well as identity configuration advice. **Disposition:** active advisory. **Class:** `matrix/evidence`. **Scope proof:** the renderer prints two remedies; scoped test assertions cover only identity/config text. **Affected surfaces:** bots CLI identity refusal; identity-refusal test.
3. **R1-P2-003 — P2 — correctness:** Standing-grant test does not check the next request after expiry. **Location:** `answer.vitest.ts:1345`. **Evidence:** `answer.vitest.ts:1331-1347`. **Impact:** a grant that stays active after expiry could pass this test. **Fix:** submit the next request at or after expiresAt and assert fresh approval is required. **Disposition:** active advisory. **Class:** `matrix/evidence`. **Scope proof:** test checks grant duration and active decision but no assertion at or after expiresAt. **Affected surfaces:** standing-grant expiry; answer test.
4. **R2-P2-001 — P2 — security:** Authorized channel link with `--as` is only exercised on Darwin. **Location:** `cli-channel.vitest.ts:146`. **Evidence:** `cli-channel.vitest.ts:146-165`; `bots.cjs:350-351, 1630`. **Impact:** a non-Darwin TTY regression could accept or misattribute an off-roster actor without failing this test. **Fix:** cover the authorized and refused TTY actor paths for every supported platform or state that the CLI test matrix is macOS-only. **Disposition:** active advisory, with a platform-matrix downgrade trigger. **Class:** `security-test-coverage`. **Scope proof:** both the conditional test and actor-resolution/forwarding code are in the declared 20-file scope. **Affected surfaces:** channel-link `--as`; TTY actor authorization; actor attribution.

## Remediation Workstreams

1. **P2 — deterministic concurrency tests:** replace wall-clock peer waits and elapsed assertions with deterministic coordination; finding `R1-P2-001`.
2. **P2 — CLI identity and actor coverage:** assert both identity-unknown remedies and test `--as` authorized attribution plus off-roster refusal across supported TTY platforms; findings `R1-P2-002`, `R2-P2-001`.
3. **P2 — grant expiry:** verify the next request at or beyond the recorded expiry requires a new approval; finding `R1-P2-003`.

No P0/P1 remediation workstream exists. The failed coverage gate also calls for another review pass on traceability and maintainability.

## Spec Seed

- Add a deterministic concurrency-test requirement for peer readiness and stale-lock timing.
- Add assertions for every identity-unknown remediation branch.
- Add a boundary case for a standing grant's next decision at or after expiration.
- Define the supported-platform TTY test matrix for authorized and unauthorized channel `--as` actor handling.

## Plan Seed

- Add the four P2 test cases described above and tie each to the corresponding behavior mutation.
- Run a new `/deep:review` with enough iterations to cover traceability and maintainability; do not promote this review while the terminal coverage gate remains failed.
- Confirm whether the supported CLI test matrix is macOS-only before deciding whether `R2-P2-001` stays active at P2.

## Traceability Status

- **Core — `spec_code`:** not applicable; the review target is the pre-bound code/test file list and contains no spec file.
- **Core — `checklist_evidence`:** not applicable; no acceptance checklist is in the pre-bound review target.
- **Overlay — `skill_agent`:** not applicable to this bounded test-defect review.
- **Overlay — `agent_cross_runtime`:** not applicable; this review was limited to the JavaScript source/test list.
- **Overlay — `feature_catalog_code`:** not applicable to this test-defect pass.
- **Overlay — `playbook_capability`:** not applicable to this test-defect pass.
- **Dimension coverage:** correctness and security covered; traceability and maintainability remain unreviewed. Terminal coverage gate failed with `missing-dimensions`.
- **AC_COVERAGE:** exempt for this file-scoped test-defect review; implementation checklist closure was not part of the bound target.

## Deferred Items

- Review traceability and maintainability; both dimensions remain uncovered at the configured cap.
- Resolve whether non-Darwin TTY channel-link tests are supported by the project test matrix; apply the stated downgrade trigger to `R2-P2-001` only when that evidence is available.
- Preserve the iteration 1 registry metadata limitation: its state record has the required metadata, but its write-once delta did not, leaving three reducer registry entries with null/empty metadata. The iteration 2 row is complete and its delta finding row includes all required metadata.
- No blocked or exhausted frontier nodes were recorded.

## Dimension Expansion Map

- **Correctness:** reviewed in iteration 1; three P2 test gaps remain active.
- **Security:** reviewed in iteration 2; one P2 platform-gated TTY authorization coverage gap remains active; secret storage, argv confidentiality, redaction, and direct off-roster answer refusal have scoped tests.
- **Traceability:** not reviewed; required terminal coverage remains open.
- **Maintainability:** not reviewed; required terminal coverage remains open.
- **Selected review directions:** correctness in iteration 1 and security in iteration 2; traceability and maintainability remain unreviewed.
- **Saturated directions, completed/failed pivots, audited overrides, Council artifacts, remaining frontier:** none recorded.

## Search Ledger

- **Latest iteration search coverage:** required bug classes: `secret_storage_permissions`, `keychain_argument_confidentiality`, `secret_output_redaction`, `channel_actor_tty_authorization`, and `off_roster_answer_refusal`. All five were covered; the first, second, third, and fifth were ruled out, while the TTY authorization class links to `R2-P2-001`. Blocked, deferred, and search-debt arrays are empty.
- **Accumulated candidate coverage:**

  | Bug class | Covered | Ruled out | Iterations |
  |---|---:|---:|---|
  | `test_timing_reliability` | yes | no | 1 |
  | `identity_remedy_assertion` | yes | no | 1 |
  | `grant_expiry_boundary` | yes | no | 1 |
  | `named_cli_fix_regressions` | yes | yes | 1 |
  | `setup_step_regressions` | yes | yes | 1 |
  | `secret_byte_bound` | yes | yes | 1 |
  | `secret_storage_permissions` | yes | yes | 2 |
  | `keychain_argument_confidentiality` | yes | yes | 2 |
  | `secret_output_redaction` | yes | yes | 2 |
  | `channel_actor_tty_authorization` | yes | no | 2 |
  | `off_roster_answer_refusal` | yes | yes | 2 |

- **Reducer-owned ruled-out candidates:**

  | ID | Bug class | Evidence |
  |---|---|---|
  | SL-004 | `named_cli_fix_regressions` | `cli-run.vitest.ts:120-164`; `cli-channel.vitest.ts:170-177` |
  | SL-005 | `setup_step_regressions` | `first-run-setup.vitest.ts:1263-1282`; `channel-setup.vitest.ts:448-461, 1050-1058` |
  | SL-006 | `secret_byte_bound` | `secrets.ts:709-714`; `secrets.vitest.ts:323-335` |
  | SL-007 | `secret_storage_permissions` | `secrets.vitest.ts:284-292` |
  | SL-008 | `keychain_argument_confidentiality` | `secrets.vitest.ts:305-322` |
  | SL-009 | `secret_output_redaction` | `secrets.vitest.ts:699-875` |
  | SL-011 | `off_roster_answer_refusal` | `answer.vitest.ts:564-620` |

- **Reducer-owned cleanSearchProof:** SL-004 through SL-009 and SL-011 carry the same evidence references listed above and a proof sentence explaining the assertions checked. SL-010 remains a finding rather than clean proof.
- **Search debt:** none.
- **Graph coverage mode:** graphless fallback; accumulated candidate coverage contains all required bug classes. The graph stop was blocked by incomplete dimension coverage, while the loop stop reason remained `maxIterationsReached`.

## Audit Appendix

### Convergence and terminal evidence

- The convergence script returned overall stop decision `STOP`, reason `maxIterationsReached`; graph decision `STOP_BLOCKED` due uncovered dimensions.
- Terminal gates: evidence PASS (`all-findings-cited`); scope PASS (`all-findings-in-scope`); coverage FAIL (`missing-dimensions`). The `deep_review.terminal_gates_recorded` event is in the gateway-backed state projection at iteration 2 with `failedRequiredGateIds: ["coverage"]`.
- The exact terminal gate runner output and the `review-verdict.cjs` output both support the FAIL verdict.
- Iteration 1's initial broad exploratory search briefly traversed outside the pre-bound tests directory; its results were discarded and the deviation is documented in that iteration. Iteration 2 searched only the exact 20 supplied paths.

### Core Protocols

- `spec_code`: notApplicable; no spec file in review scope.
- `checklist_evidence`: notApplicable; no acceptance checklist in review scope.

### Overlay Protocols

- `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, and `playbook_capability`: notApplicable to this JavaScript-only test-defect scope.

### Sources reviewed

- `.skilled/bin/bots.cjs`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts`

### State provenance

- Session `fanout-luna-1796356943641-754yyg`, generation 1, lineage mode `new`; iteration records 1 and 2 have gateway route proof.
- Iteration 2 gateway receipt: sequence 4, event ID `event-bb1d5e3a-7f99-406b-acdf-99524def9cf2`; graph convergence event receipt: sequence 5; terminal gate event receipt: sequence 6.
- Iteration 1's iteration record has the finding classification/scope/surface metadata; the reducer-owned registry does not because the iteration 1 delta's finding rows omitted those fields. This is disclosed above and the synthesis packet uses the state-log `findingDetails` rather than inferring the missing values.
- No tests were run as part of this review pass.
