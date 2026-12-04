# Deep Review Report — system-skilled-bots CLI UX

## 1. Executive Summary

- **Overall verdict:** FAIL
- **hasAdvisories:** false
- **Active findings used by the verdict:** P0=0, P1=0, P2=3
- **Self-check outcomes:** No active P0 or P1 findings required a synthesis Hunter/Skeptic/Referee pass. The three active P2 findings remain active at their original severity.
- **Review scope:** The five pre-bound files `.skilled/bin/bots.cjs`, `first-run-setup.ts`, `setup-steps.ts`, `secrets.ts`, and `channel-setup.ts`. `.skilled/crates/**` and the two explicitly excluded defects were not reviewed or reported.
- **Operator review focus:** Operator-facing CLI UX defects in `.skilled/bin/bots.cjs` and the runtime lib text it prints. Look for: unclear or inconsistent wording between verbs; a refusal or error that does not say what to do next; a verb or subcommand with no `--help` or a help line that disagrees with what the parser accepts; inconsistent flag names for the same idea; wrong or inconsistent exit codes (usage error vs refusal vs failure); and setup or first-run steps that dead-end or name a command that does not exist. Already known, do not report: the keychain refusal says 1984 bytes; the `ui-not-built` and `ui-unavailable` lines omit `--locked`. The terminal app crate (`.skilled/crates/**`) is out of scope. Report only defects tied to a file and line plus the evidence (the parser line, the help line, or the command run). No style preferences.
- **Stop reason:** `maxIterationsReached`. The review-verdict command returned FAIL because the required terminal coverage gate failed (`coverage: missing-dimensions`), even though all active findings are P2.
- **Release readiness:** `in-progress`; two of four dimensions remain uncovered and the required coverage gate failed.

## 2. Planning Trigger

`/speckit:plan` is required because the review ended with a failed required coverage gate. The P2 findings are remediation candidates; the coverage gap and deferred cross-verb checks also need follow-up review.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "LUNA-CLI-UX-001",
      "severity": "P2",
      "dimension": "correctness",
      "title": "Setup help is refused in bot-child mode without a recovery step",
      "file": ".skilled/bin/bots.cjs:1898",
      "evidence": [".skilled/bin/bots.cjs:1894", ".skilled/bin/bots.cjs:1898", ".skilled/bin/bots.cjs:3291", ".skilled/bin/bots.cjs:3314"],
      "findingClass": "operator-guidance",
      "scopeProof": ".skilled/bin/bots.cjs is in review-scope-files.txt",
      "affectedSurfaceHints": ["bots setup --help", "bots channel setup <channel> --help"]
    },
    {
      "id": "LUNA-CLI-UX-002",
      "severity": "P2",
      "dimension": "security",
      "title": "First-run setup prints preserved config values before validation",
      "file": ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:570",
      "evidence": [".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:269", ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:407", ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:570", ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:574"],
      "findingClass": "security-disclosure",
      "scopeProof": "first-run-setup.ts is in review-scope-files.txt",
      "affectedSurfaceHints": ["bots setup first-run config preview"]
    },
    {
      "id": "LUNA-CLI-UX-003",
      "severity": "P2",
      "dimension": "security",
      "title": "Invalid secret-name errors echo the rejected operand without naming a recovery step",
      "file": ".skilled/bin/bots.cjs:2474",
      "evidence": [".skilled/bin/bots.cjs:144", ".skilled/bin/bots.cjs:2473", ".skilled/bin/bots.cjs:2474", ".skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:153"],
      "findingClass": "operator-guidance",
      "scopeProof": ".skilled/bin/bots.cjs is in review-scope-files.txt",
      "affectedSurfaceHints": ["bots secret set <name> with a rejected name"]
    }
  ],
  "remediationWorkstreams": [
    {
      "priority": "coverage",
      "items": ["Review traceability and maintainability dimensions", "Complete the deferred cross-verb flag and exit-code comparison"]
    },
    {
      "priority": "P2 advisories",
      "findingIds": ["LUNA-CLI-UX-001", "LUNA-CLI-UX-002", "LUNA-CLI-UX-003"],
      "items": ["Keep read-only setup help available under bot-child markers", "Redact or summarize preserved config values before setup preview output", "Give invalid secret-name refusals a safe format and retry instruction without echoing the operand"]
    },
    {
      "priority": "cycle acceptance evidence",
      "items": ["Reconcile AC-001 through AC-006 with actual cycle test, diff, playbook, and strict-validation evidence before packet closure"]
    }
  ],
  "specSeed": [
    "If these UX behaviors are accepted for remediation, add explicit requirements for help availability under child markers, non-disclosing setup previews, and actionable secret-name refusals.",
    "Keep cycle-level acceptance evidence for tests, out-of-bounds diff checks, playbook validation, and strict validation separate from this CLI UX review."
  ],
  "planSeed": [
    "Add focused failing-first coverage for setup and channel setup help when child markers are set, then preserve the write guard for mutating commands.",
    "Change the first-run preview to validate and redact/summarize preserved config values before printing; add a regression case containing a sensitive custom value.",
    "Change invalid secret-name errors to avoid repeating the rejected operand and explain the accepted name format and safe retry path; assert the refusal exit code remains 2.",
    "Run the cycle-required suite, typecheck, playbook validator, strict packet validator, and out-of-bounds diff check, recording observed results in cycles.md and acceptance evidence."
  ],
  "findingClasses": ["operator-guidance", "security-disclosure"],
  "affectedSurfacesSeed": [
    "bots setup --help and bots channel setup help in bot-child mode",
    "bots setup first-run config preview",
    "bots secret set <name> invalid-name refusal"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

### LUNA-CLI-UX-001 — P2, correctness

**Setup help is refused in bot-child mode without a recovery step** — `.skilled/bin/bots.cjs:1898` (first seen in iteration 1; active). The setup guard runs before argument parsing, so `bots setup --help` and channel setup help receive a write-refusal response instead of help. The refusal supplies no next step. Evidence: `.skilled/bin/bots.cjs:1894,1898,3291,3314`.

- Finding class: `operator-guidance`
- Scope proof: `.skilled/bin/bots.cjs` is among the five paths in `review-scope-files.txt`.
- Affected surface: `bots setup --help`; `bots channel setup <channel> --help`.
- Suggested fix: allow parser help to complete before the write guard, while retaining the guard for mutating setup operations; add a child-marker regression case.

### LUNA-CLI-UX-002 — P2, security

**First-run setup prints preserved config values before validation** — `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:570` (first seen in iteration 2; active). Existing raw config values are copied into the proposed config and serialized to stdout before `parseRepoConfig` validates the proposal. A sensitive custom value can therefore enter terminal output or captured logs. Evidence: `first-run-setup.ts:269,407,570,574`.

- Finding class: `security-disclosure`
- Scope proof: `first-run-setup.ts` is among the five paths in `review-scope-files.txt`.
- Affected surface: `bots setup` first-run config preview.
- Suggested fix: print a validated, redacted, or field-only summary instead of serializing arbitrary preserved values; add a regression case with a sensitive custom value.

### LUNA-CLI-UX-003 — P2, security

**Invalid secret-name errors echo the rejected operand without naming a recovery step** — `.skilled/bin/bots.cjs:2474` (first seen in iteration 2; active). A safe dummy invocation with `invalid/name` printed the rejected operand and exited 2, without stating the accepted name format or a safe retry action. The usage text says secret values must come from a prompt or pipe, so echoing the operand can also repeat text accidentally placed in the name position. Evidence: `.skilled/bin/bots.cjs:144,2473-2474`; `secrets.ts:153`.

- Finding class: `operator-guidance`
- Scope proof: `.skilled/bin/bots.cjs` is among the five paths in `review-scope-files.txt`.
- Affected surface: `bots secret set <name>` with an invalid name.
- Suggested fix: omit the rejected operand, state the valid name rule, and provide a safe retry instruction that keeps the value in the prompt or piped input.

## 4. Remediation Workstreams

No P0 or P1 findings were raised. Keep the P2 items separate from the gate follow-up:

1. **Coverage follow-up:** review the remaining `traceability` and `maintainability` dimensions and complete the deferred `cross_verb_flag_consistency` and all-verb exit-code comparison.
2. **P2 CLI UX advisories:** address the setup-help refusal, config-preview disclosure, and invalid secret-name guidance in their respective CLI/runtime surfaces, with failing-first tests for behavior changes.
3. **Cycle closure evidence:** collect the evidence required by AC-001 through AC-006 before changing any acceptance status or closing the packet.

## 5. Spec Seed

- Add an explicit operator-facing requirement for read-only `--help` behavior when bot-child markers are present, including the distinction between help and write operations.
- Define the first-run config preview as non-disclosing: arbitrary preserved values must not be printed before validation.
- Define invalid secret-name refusals to avoid echoing the rejected operand and to identify the accepted name format and safe retry route.
- Keep cycle-level completion requirements unchanged: each accepted behavior fix needs failing-first coverage, and cycle closure still needs the required test, typecheck, playbook, diff, and strict-validation evidence.

## 6. Plan Seed

1. Add regression tests for `bots setup --help` and `bots channel setup <channel> --help` under child markers; adjust guard ordering or read-only help handling without enabling writes.
2. Replace full raw-config preview output with a validated and redacted summary; test that a custom sensitive value is absent from output.
3. Improve invalid secret-name guidance without repeating the submitted operand; test stderr and exit code 2 while confirming values still enter only through the prompt or pipe.
4. Review the remaining dimensions and the deferred cross-verb flag/exit-code cases; record any additional findings with exact file and line evidence.
5. Run cycle-required verification and record its actual output in `cycles.md` and acceptance evidence.

## 7. Traceability Status

### Core Protocols

| Protocol | Gate class | Status | Evidence and unresolved drift |
|---|---|---|---|
| `spec_code` | hard | partial | The target paths fall within the packet’s stated scope (`spec.md:81,99`), but no normative requirement specifies these three output behaviors. Cycle-level behavior fixes remain follow-up work. |
| `checklist_evidence` | hard | partial | AC-001 through AC-006 are all `Unmet` in `acceptance-criteria.md:55-58`; this read-only leaf review did not run cycle tests or validators. |

### Overlay Protocols

| Protocol | Applicability | Status | Evidence and unresolved drift |
|---|---|---|---|
| `skill_agent` | not applicable to target type `files` | notApplicable | This pass did not review a skill target. |
| `agent_cross_runtime` | not applicable to target type `files` | notApplicable | This pass did not review an agent target. |
| `feature_catalog_code` | applicable to `files` | partial | No dedicated feature-catalog-to-code pass ran before the iteration cap. |
| `playbook_capability` | not applicable to target type `files` | notApplicable | This pass did not review a skill, agent, or spec-folder target. |

- **AC_COVERAGE:** exempt for this files-target review; the packet’s acceptance rows are still explicitly partial under `checklist_evidence` above.
- **Resource-map coverage:** skipped. The spec folder had no `resource-map.md` at initialization. The lineage-local resource map generated during synthesis is review output, not the spec-folder resource map used by this gate.

## 8. Deferred Items

- `SL-004` remains search debt: compare flag names across verbs and verify usage-error, refusal, and failure exit consistency across all verbs.
- `traceability` and `maintainability` remain uncovered because the lineage reached its two-iteration cap.
- The packet’s six acceptance criteria remain `Unmet`; this review did not establish cycle-level closure evidence.
- Apply and test the three P2 findings if the operator chooses remediation; no source files were changed in this review.
- No frontier nodes were recorded as exhausted or blocked.

## Dimension Expansion Map

- **Reviewed dimensions:** correctness (iteration 1), security (iteration 2).
- **Remaining dimensions:** traceability, maintainability.
- **Saturated directions:** none recorded.
- **Completed pivots:** 0; **failed pivots:** 0; **audited overrides:** 0.
- **Remaining frontier:** none recorded. The coverage graph remains blocked at 50% dimension coverage.

## 9. Search Ledger

- **Search debt:** 1 — `cross_verb_flag_consistency` (`SL-004`, iteration 1), deferred for a later pass.
- **Covered bug classes:** `help_refusal_control_flow`, `help_parser_exit_code`, `guided_setup_command_validity`, `first_run_config_preview_disclosure`, `secret_error_recovery_guidance`, and `secret_value_output`.
- **Ruled out:** sampled guided setup commands naming unsupported parser verbs; sampled setup exit mapping mismatch; secret values printed by normal list/set paths; WhatsApp token leakage in handshake errors. The review did not verify every cross-verb combination.
- **Clean-search evidence:** command builders were checked against parser/usage surfaces in iteration 1; safe secret-path source lines were read in iteration 2. The invalid-name behavior was reproduced with a dummy operand and no real secret backend.
- **Coverage gate:** terminal evidence passed (`all-findings-cited`); scope passed (`all-findings-in-scope`); coverage failed (`missing-dimensions`).

## 10. Audit Appendix

### Convergence and coverage

| Iteration | Dimension | New findings | `newFindingsRatio` | Result |
|---|---|---:|---:|---|
| 1 | correctness | 1 P2 | 1.0 | Continue |
| 2 | security | 2 P2 | 0.6666666667 | Iteration cap reached |

The configured threshold was 0.1 and the cap was 2 iterations. At the cap, the convergence evaluator returned `STOP_BLOCKED` because only two of four dimensions were covered. The terminal stop reason was `maxIterationsReached`. The failed terminal coverage gate makes the synthesis verdict FAIL; this does not change the iteration-level P2-only verdict lines.

| Dimension | Coverage |
|---|---|
| correctness | complete |
| security | complete |
| traceability | incomplete |
| maintainability | incomplete |

### Files reviewed

Both iterations were bound to the same five-file target list:

- `.skilled/bin/bots.cjs`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`

The operator-listed exclusions were honored. No source under review was modified. No real keychain or network integration was invoked.

### Ruled-out claims and sources

- Iteration 1 sampled guided setup command strings matched the CLI parser; the inspected help and setup exit paths had no additional mapping mismatch (`SL-002`, `SL-003`).
- Iteration 2 normal secret list/set paths did not print stored values and handshake error text removed the query and token (`SL-007`, `SL-008`).
- The user-excluded keychain refusal byte-count issue and UI build-message omissions were not reported.
- Traceability sources included `specs/system-skilled-bots/004-continuous-improvement/spec.md:81,99`, `acceptance-criteria.md:55-58`, and `tasks.md:97`. Review state and convergence sources are the two iteration records, `deep-review-findings-registry.json`, `deep-review-strategy.md`, the terminal-gate row, and `review-scope-files.txt`.

### Cross-reference Appendix

#### Core Protocols

| Protocol | Result | Evidence |
|---|---|---|
| `spec_code` | partial | Packet scope was checked against the reviewed files; the packet does not set exact requirements for the new UX findings. |
| `checklist_evidence` | partial | AC-001–AC-006 remain `Unmet`; no cycle-level suite or validator evidence was produced here. |

#### Overlay Protocols

| Protocol | Result | Evidence |
|---|---|---|
| `skill_agent` | notApplicable | Target type is `files`. |
| `agent_cross_runtime` | notApplicable | Target type is `files`. |
| `feature_catalog_code` | partial | Applicable to files, but no dedicated pass ran before the cap. |
| `playbook_capability` | notApplicable | Target type is `files`, outside this overlay’s applicable types. |
