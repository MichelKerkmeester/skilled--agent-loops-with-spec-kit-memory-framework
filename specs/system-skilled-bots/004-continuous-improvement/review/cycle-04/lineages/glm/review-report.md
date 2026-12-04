# Review Report — cycle-04 fan-out lineage glm

Review target: system-skilled-bots CLI UX — the bots CLI (.skilled/bin/bots.cjs) and the runtime text it prints: help and usage lines, refusal and error messages, exit codes, and the first-run and guided setup flow (runtime/lib/first-run-setup.ts, setup-steps.ts, secrets.ts, channel-setup.ts).
Session: fanout-glm-1796352779668-mi7o2a · generation 1 · lineageMode new · executor cli-pi (glm-5.3-flash) · 2 iterations, stop reason maxIterationsReached.

## 1. Executive Summary

- Overall verdict: **FAIL** (from review-verdict.cjs over the findings registry and the state log: 0 active P0, 1 active P1, 4 active P2, and the required coverage quality gate still failing at the terminal stop — failed required gate ids: `coverage`). The per-iteration self-report lines read CONDITIONAL (findings-only mapping); the release verdict the merge reads is this registry-derived one, where a required gate still failing at the stop forces FAIL.
- hasAdvisories: false (verdict is not PASS).
- P0/P1/P2 counts the verdict used: 0 / 1 / 4.
- Self-check outcomes: the adversarial self-check re-verified the single active P1 (glm-i1-1) at its cited lines in iteration 2 and confirmed P1 — no finding was downgraded or called a false positive, so the Referee changed nothing and no per-finding adjudication row was needed.
- Review scope summary: five files (.skilled/bin/bots.cjs; runtime/lib/first-run-setup.ts, setup-steps.ts, secrets.ts, channel-setup.ts), ~7,700 lines, read in full across two iterations; all findings carry file:line anchors verified by direct reads; no command, workflow, skill, or mirror surface was relied on for a finding.
- Operator review focus: "Operator-facing CLI UX defects in .skilled/bin/bots.cjs and the runtime lib text it prints. Look for: unclear or inconsistent wording between verbs; a refusal or error that does not say what to do next; a verb or subcommand with no --help or a help line that disagrees with what the parser accepts; inconsistent flag names for the same idea; wrong or inconsistent exit codes (usage error vs refusal vs failure); and setup or first-run steps that dead-end or name a command that does not exist. Already known, do not report: the keychain refusal says 1984 bytes; the ui-not-built and ui-unavailable lines omit --locked. The terminal app crate (.skilled/crates/**) is out of scope. Report only defects tied to a file and line plus the evidence (the parser line, the help line, or the command run). No style preferences." Every finding is in one of the focus's classes; the two operator-known issues were excluded; the crate was not reviewed; help/parse agreement was checked verb-by-verb and found clean.

## 2. Planning Trigger

`/speckit:plan` is required for the P1 finding (the P2s are advisory; the coverage-gate failure is a loop-cap artifact, recorded in section 7 and Deferred Items, not remediation work).

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {"findingId": "glm-i1-1", "severity": "P1", "title": "Not-found drop requests exit three different ways across the drop verbs", "file": ".skilled/bin/bots.cjs:1372-1375", "dimension": "correctness", "findingClass": "correctness", "scopeProof": "all three call sites inside the declared review target; exit codes are the documented runtime table", "affectedSurfaceHints": ["bots CLI exit codes", "operator scripts keying on exit status"]}
  ],
  "remediationWorkstreams": [
    "WS1 (P1): make the not-found case of the drop verbs agree on one exit code — pick the taxonomy slot each case belongs in (refused=4 for grants revoke/remember --forget unknown; keep secret forget's idempotent 0 only if the usage line documents it), then update the usage line's exit-code text to match reality (bots.cjs:177), with a test that fails first on the old mapping.",
    "WS2 (P2, cheap and safe batch): give the CHILD_REFUSED_VERBS refusal the verb name and the same 'runs no write inside a bot run' wording every sibling refusal carries (bots.cjs:3357-3360); add a teaching line to `channel roster list` on an absent roster (bots.cjs:1620-1624); make resolveSecret route invalid names to a name-invalid refusal instead of advising a set that would refuse them (secrets.ts:185, 954); name the --as recovery in the roster step's 'no operator name resolved' detail (channel-setup.ts:414)."
  ],
  "specSeed": [
    "The usage line's exit-code taxonomy is a contract: add a checklist row that validates not-found handling per verb AND across the drop-verb family, closing the gap CHK-023's per-refusal evidence left.",
    "Empty-read teaching lines: extend the EMPTY_TEACHING convention to the roster read so a fresh checkout says what fills it."
  ],
  "planSeed": [
    "Map the three drop-verb not-found paths (remember --forget, grants revoke, secret forget) and their callers before choosing the unified exit; the idempotent 0 on secret forget is defensible and may stay if documented.",
    "Batch the four P2 wording fixes in one change: they touch three files and no behavior except message text."
  ],
  "findingClasses": ["correctness"],
  "affectedSurfacesSeed": [".skilled/bin/bots.cjs", ".skilled/skills/system-skilled-bots/runtime/lib/secrets.ts", ".skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts"],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

| ID | Sev | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | findingClass | scopeProof | affectedSurfaceHints |
|----|-----|-------|-----------|-----------|----------|--------|--------------------|-------------|--------------|------------|----------------------|
| glm-i1-1 | P1 | Not-found drop requests exit three different ways across the drop verbs | correctness | .skilled/bin/bots.cjs:1372-1375 | `memory-entry-unknown` → `return 2`; grants revoke unknown → `EXIT_CODES.refused` (bots.cjs:940-944); secret forget unknown → held:false → exit 0 (bots.cjs:2518-2529); taxonomy line bots.cjs:177 | A script keying on exit codes gets a different answer per verb for the same not-found shape; exit 2 (usage) for a well-formed request contradicts the usage line's own taxonomy | Unify the not-found mapping across the three drop verbs and correct the usage line's exit-code text; test fails first | active | correctness | all three call sites in the declared target | bots CLI exit codes; operator scripts |
| glm-i1-2 | P2 | Bot-child refusal for ten verbs prints a bare `bots: child-write-refused` with no verb name or guidance | maintainability | .skilled/bin/bots.cjs:3357-3360 | bare line vs nine sibling refusals that name the verb (bots.cjs:3338-3341, 3345-3348, 3351-3354, 3362-3366, 2191-2194, 1892-1897, 1946-1950, 1962-1966, 1978-1983) | a bot-run log reader cannot tell which verb was refused | print the verb and the sibling wording | active | maintainability | bots.cjs only | bot run logs |
| glm-i1-3 | P2 | `channel roster list` on a fresh checkout prints a dead-end `bots: no roster` line, breaking the EMPTY_TEACHING convention | maintainability | .skilled/bin/bots.cjs:1620-1624 | stderr line and return 0; convention table bots.cjs:213-222; usage line for the filling command bots.cjs:112-116 | the one empty read with no teaching line, on the surface where the operator has no roster yet | add the roster teaching line (the add command) | active | maintainability | bots.cjs only | channel onboarding |
| glm-i1-4 | P2 | `resolveSecret`'s invalid-name refusal advises `bots secret set <name>`, which would itself refuse that name | correctness | .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:954 | unknownName detail (secrets.ts:185) vs the set-side grammar check (bots.cjs:2460-2463; secrets.ts:815) | the refusal's next-step advice cannot work for the input class that reaches this branch | route invalid names to a name-invalid refusal; keep the set advice for valid-but-absent names | active | correctness | secrets.ts in target; parser line cited from bots.cjs | run-time secret resolution refusals |
| glm-i1-5 | P2 | Channel setup's roster step fails with `no operator name resolved` and never names the `--as` recovery | maintainability | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:414 | failed detail with no next step; the CLI resolves the operator from `--as` first (bots.cjs:2096-2104) | the rerun's `setup-step-failed` line dead-ends without the flag that fixes it | name `--as <name>` in the detail | active | maintainability | channel-setup.ts in target | `bots channel setup` on hosts where no actor resolves |

## 4. Remediation Workstreams

- **WS1 — P1 (required before merge):** unify the drop-verb not-found exit codes and make the usage line's exit-code text tell the truth. Files: .skilled/bin/bots.cjs (verbs at 940-944, 1368-1375, 2518-2529; usage text at 177). Test-first per the spec's REQ-003.
- **WS2 — P2 batch (cheap and safe per the spec's scope):** the four wording/next-step fixes of glm-i1-2 … glm-i1-5. Files: .skilled/bin/bots.cjs, runtime/lib/secrets.ts, runtime/lib/channel-setup.ts. Message-text only except glm-i1-4, which changes a refusal routing branch and wants a test on the invalid-name path.

## 5. Spec Seed

- Add a checklist row that validates not-found exit handling across the drop-verb family, so CHK-023's per-refusal evidence no longer leaves cross-verb consistency uncovered.
- Extend the EMPTY_TEACHING convention list to the roster read when the roster surface changes next.
- If the idempotent exit-0 on `secret forget <unknown>` is kept by design, document it on the usage line so the taxonomy matches observed behavior.

## 6. Plan Seed

- WS1: inventory the three not-found paths and their callers; choose refused(4) vs a documented idempotent 0 per verb; adjust the usage line; fail-first test per verb.
- WS2: one batched message-text change across the three files; the glm-i1-4 branch change gets its own test; no behavior change beyond refusal text.

## 7. Traceability Status

- **spec_code — pass** (iteration 2). The spec's fixed-rotation CLI-UX fan-out scope (spec.md:68) matches this lineage's surface; the files-to-change row for bots.cjs (spec.md:83) matches the findings' classes; no finding touches the spec's out-of-scope rows (spec.md:76-78). Evidence: spec.md:68, spec.md:83.
- **checklist_evidence — partial** (iteration 2). CHK-011 verified by direct command (`node --check .skilled/bin/bots.cjs` exit 0); the T015 anchor verified (bots.cjs:3287 prints `async function main(argv) {`). Suite-backed items (T005, T007, T009, T013) were not rerun — repo tooling writes outside the lineage's write surface, which this lineage's contract bars; their cycle-time records stand unchallenged. The coverage gap CHK-023's evidence leaves (per-refusal validation does not adjudicate cross-verb exit-code consistency) maps to glm-i1-1. Evidence: tasks.md:127, tasks.md:140, bots.cjs:177.
- **Overlay protocols** (skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability): not run — none names this CLI surface and the strategy did not request them; left out rather than recorded pending.
- **AC_COVERAGE**: exempt — the review target is a file list, not a spec folder, so the acceptance-coverage signal does not apply.
- Unresolved drift: none beyond the findings above.

## 8. Deferred Items

- **Uncovered by the 2-iteration cap (the failed coverage gate):** the security and maintainability dimensions received no dedicated pass. This lineage's verdict counts that as a failed required coverage gate at the terminal stop (terminal-gates.cjs: evidence pass, scope pass, coverage fail — missing-dimensions). These dimensions are follow-up review work, not evidence of cleanliness; the cross-lineage merge weighs them per its strongest-restriction rule.
- Security-relevant observation carried from the correctness pass, for the follow-up security pass to challenge: the WhatsApp verify-token line (channel-setup.ts:301) prints a generated stored value once; the module header documents the exception (channel-setup.ts:9-12). Not adjudicated here.
- No frontier object exists in this lineage's registry, so no frontier follow-up nodes are listed.

## Dimension Expansion Map

- Completed pivots: 0 · Failed pivots: 0 · Audited overrides: 0
- Swept: none yet · Pivot lineage: none yet · Remaining frontier: none recorded
- The exhausted-approach entries in the strategy are this review's ruled-out directions (help/parse agreement sweep, named-command existence, port-range difference, refusal-prefix convention, answer-grammar difference); none was a pivot.

## 9. Search Ledger

*No search-depth state captured (legacy v1 record).*

## 10. Audit Appendix

- Convergence: stop reason maxIterationsReached (iteration cap 2 reached; the cap is evaluated before every veto). Graph decisions recorded per iteration in the ledger (graph_convergence_evaluated, iteration 1 and 2); final stop decision from convergence.cjs: STOP / maxIterationsReached, with the dimensionCoverageGate failing at the terminal stop and recorded by terminal-gates.cjs (evidence pass, scope pass, coverage fail).
- Coverage: dimensions covered — correctness (iteration 1), traceability (iteration 2); dimensions uncovered — security, maintainability (cap). Per-file coverage: all five scope files read in full in iteration 1; anchor re-reads in iteration 2.
- Ruled-out claims: see the strategy's Exhausted Approaches section (five ruled-out directions with their evidence) and both iteration narratives' Ruled Out sections.
- Sources reviewed: .skilled/bin/bots.cjs; .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts; setup-steps.ts; secrets.ts; channel-setup.ts; context evidence: runtime/lib/run-context.ts (EXIT_CODES), specs/system-skilled-bots/004-continuous-improvement/spec.md and tasks.md (traceability), .skilled/commands/doctor/git.md (command-existence check).
- Core Protocols: spec_code (pass, iteration 2), checklist_evidence (partial, iteration 2).
- Overlay Protocols: none run (not applicable to this target; see section 7).
