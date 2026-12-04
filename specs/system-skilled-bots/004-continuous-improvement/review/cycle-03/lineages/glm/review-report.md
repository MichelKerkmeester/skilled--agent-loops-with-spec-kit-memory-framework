# Review Report — system-skilled-bots slash commands (cycle-03, lineage glm)

- Run: fanout-glm-1796348560447-gbirdp, generation 1, lineageMode new
- Stop reason: maxIterationsReached (2 of 2 iterations, stop policy max-iterations)
- Terminal gates: evidence pass, scope pass, coverage FAIL (traceability and maintainability uncovered under the cap)
- Adversarial self-check: ITER1-P1-001 re-verified against fresh reads of run.md:15, bots-run-auto.yaml:38 and the CLI channel verb (bots.cjs:134-139); Referee confirmed P1 unchanged (ledger seq 7). No finding was downgraded or called a false positive.

## 1. Executive Summary

- Overall verdict: **FAIL**
- hasAdvisories: false (the verdict is FAIL, so the advisory flag does not apply)
- P0/P1/P2 counts, the counts the verdict used: **0 active P0, 1 active P1, 4 active P2** (review-verdict.cjs over deep-review-findings-registry.json)
- The FAIL is not from a P0: it comes from the required **coverage** quality gate still failing at the terminal stop — the 2-iteration cap covered correctness and security but left traceability and maintainability unreviewed.
- Self-check outcomes: the one active P1 was re-verified and confirmed (see header).
- Review scope summary: 21 scoped command-surface files — /bots:create, /bots:run, /bots:schedule, /bots:status and /doctor:bots command docs, their auto/confirm workflow YAML and presentation assets, and command-metadata.json — checked against .skilled/bin/bots.cjs, the system-skilled-bots runtime modules, the definition checker bot-check.cjs and the four owning mode packets.
- Operator review focus: "Mismatches between the bots slash commands (command docs, auto/confirm YAML, presentation text, command-metadata.json) and the real bots CLI (.skilled/bin/bots.cjs, runtime/), the /doctor:bots checker and the owning mode packets. Check each command line a step would run: verb, subcommand, flags, argument order, ids (listen:<channel>, daemon:signal, tunnel:whatsapp, intake:<provider>, drain), exit codes, parsed refusal lines, script paths. Check auto and confirm YAML agree, presentation matches the workflow, argument-hint and description match command-metadata.json and the CLI, read-only commands run no mutating verb, and confirm-mode gates exist. Report only mismatches tied to a command file and line plus the contradicting code or mode-packet line. No style preferences."

## 2. Planning Trigger

`/speckit:plan` **is required**: the verdict is FAIL (coverage gate failing at the terminal stop) and one P1 remains active.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    { "id": "ITER1-P1-001", "severity": "P1", "title": "Run workflow and presentation omit the channel setup subverb their router documents", "file": ".skilled/commands/bots/assets/bots-run-auto.yaml:38" },
    { "id": "ITER1-P2-001", "severity": "P2", "title": "command-metadata.json /bots:schedule entry lags the CLI and the command doc on job ids", "file": ".skilled/skills/system-skilled-bots/command-metadata.json:106" },
    { "id": "ITER1-P2-002", "severity": "P2", "title": "schedule.md argument-hint omits the reserved drain id and intake:<provider>", "file": ".skilled/commands/bots/schedule.md:3" },
    { "id": "ITER1-P2-003", "severity": "P2", "title": "schedule presentation usage line omits every reserved job id", "file": ".skilled/commands/bots/assets/bots-schedule-presentation.txt:36" },
    { "id": "ITER2-P2-005", "severity": "P2", "title": "Run workflow interpolates operator text into shell positions with no quoting discipline, including third-party chat content", "file": ".skilled/commands/bots/assets/bots-run-auto.yaml:52" }
  ],
  "remediationWorkstreams": [
    "WS1 (P1): add the channel setup subverb to the run workflow's channel_args list and step table in bots-run-auto.yaml and bots-run-confirm.yaml, and to the presentation resolution list in bots-run-presentation.txt, matching run.md:15 and the CLI",
    "WS2 (P2 advisories): align the schedule job-id grammar across command-metadata.json:105-106, schedule.md:3 and bots-schedule-presentation.txt:36 with the CLI and the workflow YAMLs",
    "WS3 (P2 advisory): add quoting discipline (or the CLI stdin forms) to the run workflow's text-carrying steps",
    "WS4 (coverage): run a follow-up /deep:review covering the traceability and maintainability dimensions this cap left uncovered"
  ],
  "specSeed": [
    "Record the shared schedule job-id grammar (bot-id, drain, listen:<channel>, intake:<provider>, daemon:signal, tunnel:whatsapp) once and have every command surface cite it",
    "Record that /bots:run owns all channel subverbs the CLI exposes, including channel setup"
  ],
  "planSeed": [
    "Task: extend bots-run-auto.yaml and bots-run-confirm.yaml channel_args inputs and execution steps with channel setup, and update bots-run-presentation.txt:22",
    "Task: update command-metadata.json /bots:schedule description and argumentHint to the CLI id grammar",
    "Task: update schedule.md:3 argument-hint and bots-schedule-presentation.txt:36 usage line",
    "Task: add a quoting note (or stdin form) to the answer/chat/remember/channel-send workflow steps",
    "Task: schedule a follow-up review for the traceability and maintainability dimensions"
  ],
  "findingClasses": {
    "ITER1-P1-001": "class-of-bug",
    "ITER1-P2-001": "instance-only",
    "ITER1-P2-002": "class-of-bug",
    "ITER1-P2-003": "instance-only",
    "ITER2-P2-005": "class-of-bug"
  },
  "affectedSurfacesSeed": [
    "/bots:run workflow YAML", "/bots:run presentation", "bots CLI channel verb",
    "command-metadata.json", "/bots:schedule argument routing", "/bots:schedule presentation",
    "bots CLI answer/chat/remember/channel send"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

| ID | Severity | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | Finding class | Scope proof | Affected surface hints |
|----|----------|-------|-----------|-----------|----------|--------|--------------------|-------------|---------------|-------------|------------------------|
| ITER1-P1-001 | P1 | Run workflow and presentation omit the `channel setup` subverb their router documents | correctness | .skilled/commands/bots/assets/bots-run-auto.yaml:38 | run.md:15 documents `channel setup`; bots.cjs:134-139 implements it; the workflow's subverb list and step table omit it (also bots-run-confirm.yaml:40, bots-run-presentation.txt:22) | A documented, CLI-supported verb is unreachable through /bots:run's own workflow | Add `setup` to the channel_args lists and a matching execution step in both run YAMLs and the presentation | active | class-of-bug | three scoped files share the omission; no other route owns channel verbs | /bots:run workflow YAML; /bots:run presentation; bots CLI channel verb |
| ITER1-P2-001 | P2 | command-metadata.json /bots:schedule entry lags the CLI and the command doc on job ids | correctness | .skilled/skills/system-skilled-bots/command-metadata.json:106 | schedule.md:2-3 and installer.ts:109-115 accept daemon:/tunnel: ids; the metadata hint and description stop at listen:<channel> | Metadata consumers cannot see daemon/tunnel scheduling support | Update the schedule entry's description and argumentHint to the CLI id grammar | active | instance-only | only the schedule entry drifts; the other three entries match their docs | command-metadata.json; /bots:schedule argument routing |
| ITER1-P2-002 | P2 | schedule.md argument-hint omits the reserved `drain` id and `intake:<provider>` | correctness | .skilled/commands/bots/schedule.md:3 | bots.cjs:65-71 reserves drain and intake ids; the schedule YAMLs and presentation table document drain | The command's usage line is narrower than the CLI and its sibling assets | Add drain (and intake:<provider>) to the schedule.md argument-hint | active | class-of-bug | four sibling surfaces agree on drain; only schedule.md:3 omits it | /bots:schedule argument-hint; bots CLI schedule install |
| ITER1-P2-003 | P2 | schedule presentation usage line omits every reserved job id | correctness | .skilled/commands/bots/assets/bots-schedule-presentation.txt:36 | the file's own resolution table (line 16) accepts drain and listen:<channel>; the usage line names bot-ids only | The fail-fast display shows a usage that rejects the ids the same file accepts | Extend the usage line's id grammar to match the resolution table | active | instance-only | the contradiction is inside one file | /bots:schedule presentation |
| ITER2-P2-005 | P2 | Run workflow interpolates operator text into shell positions with no quoting discipline, including third-party chat content | security | .skilled/commands/bots/assets/bots-run-auto.yaml:52 | step templates put answer/chat/remember text inside bare double quotes and pass channel_args unquoted; the CLI offers `--` and a stdin form (bots.cjs:1039) | Text containing quotes or shell metacharacters breaks or injects into the composed command; chat-sourced third-party content flows through these positions | Add quoting discipline (or the CLI stdin forms) to the text-carrying steps in both run YAMLs | active | class-of-bug | every text-carrying step in both YAMLs shares the template shape; no scoped file or packet states quoting rules | /bots:run workflow YAML; bots CLI answer/chat/remember/channel send |

## 4. Remediation Workstreams

- **P1 first (WS1):** ITER1-P1-001 — restore `channel setup` to the run workflow and presentation (three files).
- **P1 next (none):** no other P1 is active.
- **P2 advisories (WS2, WS3):** the id-grammar alignment across metadata/schedule surfaces, and quoting discipline in the run workflow's text steps.
- **Coverage follow-up (WS4):** the coverage gate failed at the stop; a follow-up review must cover traceability and maintainability.

## 5. Spec Seed

- Record the shared schedule job-id grammar once (bot id, drain, listen:<channel>, intake:<provider>, daemon:signal, tunnel:whatsapp) and derive every command surface from it.
- Record that /bots:run owns every channel subverb the CLI exposes, `channel setup` included.
- Record the quoting contract for workflow steps that interpolate operator text.

## 6. Plan Seed

- Extend bots-run-auto.yaml and bots-run-confirm.yaml (channel_args inputs, execution steps) and bots-run-presentation.txt:22 with `channel setup`.
- Align command-metadata.json:105-106, schedule.md:3 and bots-schedule-presentation.txt:36 to the CLI job-id grammar.
- Add quoting or stdin guidance to the answer/chat/remember/channel-send workflow steps.
- Schedule the follow-up review for traceability and maintainability.

## 7. Traceability Status

- `spec_code` (core) — pass: every command line a workflow step runs was checked against the CLI verbs, options and dispatch (.skilled/bin/bots.cjs:34-166, 3327-3520) and the runtime modules (installer.ts, label.ts, setup-steps.ts, first-run-setup.ts).
- `checklist_evidence` (core) — pass: exit-code tables (bots.cjs:80) and every parsed refusal code located in code (schedule-not-cron bots.cjs:2718/2728; listen-channel-invalid label.ts:157; tool-path-invalid/tunnel-kind-invalid installer.ts:1168/1178; child-write-refused bots.cjs:1896; checker prefixes and exits bot-check.cjs:22, 166-176, 274).
- `skill_agent` (overlay) — pass: each command doc's owning packet exists and matches the delegation; the execution packet's channel reference agrees with the docs (skilled-bot-execution/references/messaging-channels.md:30).
- `agent_cross_runtime` (overlay) — notApplicable: single-runtime command surfaces, no mirror claims in scope.
- `feature_catalog_code` (overlay) — pass: launchd-installer and feature-catalog entries match the CLI id grammar (launchd-installer.md:34, feature-catalog.md:154).
- `playbook_capability` (overlay) — notApplicable: read-only review; no playbook scenario executed.
- AC_COVERAGE: exempt (the review target is a file list, not a spec folder's checklist lifecycle; no checklist.md consumption applies to this lineage's target type).

## 8. Deferred Items

- The `intake:<provider>` schedule id is accepted by the CLI but named by no scoped command file; folding it into the id-grammar alignment (WS2) is advisory, not blocking.
- Chat `--transcript`/`--list` forms are unimplemented in the run workflow; run.md promises only "chat", so this is a completeness note, not a mismatch.
- No frontier nodes exist (default depth mode); nothing to list from a registry frontier.

## Dimension Expansion Map

- Completed pivots: 0; failed pivots: 0; audited overrides: 0.
- Swept directions: none (no divergent pivot ran under the max-iterations stop).
- Remaining frontier: none recorded.

## 9. Search Ledger

- searchCoverage: required bug classes [contract_drift, id_grammar_drift, presentation_drift, doc_vs_code_mismatch, injection_exposure, secret_exposure, privilege_misuse, readonly_bypass]; covered: contract_drift, id_grammar_drift, presentation_drift, doc_vs_code_mismatch, injection_exposure; ruledOut: secret_exposure, privilege_misuse, readonly_bypass; deferred: []; blocked: [].
- candidateCoverage: covered classes recorded per iteration in the state log (SL-001…SL-007).
- searchDebt: none (hasSearchDebt: false).
- ruledOutCandidates: daemon:/tunnel: ids as CLI fiction (disproved by installer.ts:105-115); metadata missing /doctor:bots as a mismatch; bare `workflow`/`workflow-steps` ids; doctor --root vs checker positional; recipe validation as an injection hole; the setup-check JSON parse as an injection surface; missing `--scope` as a gap; chat loop/transcript forms as a claimed gap.
- cleanSearchProof: every ruled-out direction carries its file:line disproof in the iteration narratives and the state log's ruled_out rows.

## 10. Audit Appendix

- Convergence summary: stop policy max-iterations; the graph decision was telemetry only (STOP_ALLOWED with the coverage guard failing in the legal-stop gates; the cap decided the stop at iteration 2).
- Coverage summary: correctness and security covered (2/4 dimensions); traceability and maintainability uncovered — the failed terminal coverage gate and the FAIL verdict both record it.
- Ruled-out claims: see section 9.
- Sources reviewed: the 21 scoped files in deep-review-config.json reviewScopeFiles, plus .skilled/bin/bots.cjs, runtime/lib/{installer,label,setup-steps,first-run-setup}.ts, scripts/bot-check.cjs, feature-catalog/scheduling/launchd-installer.md, feature-catalog/feature-catalog.md, feature-catalog/operator-loop/messaging-channels.md, skilled-bot-execution/references/messaging-channels.md, ARCHITECTURE.md:81, INSTALL-GUIDE.md:48.

### Core Protocols

| Protocol | Status | Evidence |
|----------|--------|----------|
| spec_code | pass | .skilled/bin/bots.cjs:34-166, 3327-3520; runtime/lib/installer.ts:105-115; runtime/lib/label.ts:151-157 |
| checklist_evidence | pass | .skilled/bin/bots.cjs:80, 2718, 1896; scripts/bot-check.cjs:157-176; runtime/lib/setup-steps.ts:90 |

### Overlay Protocols

| Protocol | Status | Evidence |
|----------|--------|----------|
| skill_agent | pass | .skilled/skills/system-skilled-bots/skilled-bot-*/SKILL.md ownership vs command-doc delegation lines |
| agent_cross_runtime | notApplicable | no cross-runtime mirror claims in the scoped files |
| feature_catalog_code | pass | feature-catalog/scheduling/launchd-installer.md:34; feature-catalog/feature-catalog.md:154 |
| playbook_capability | notApplicable | read-only review; no scenario executed |

---

*Machine-owned markers follow; the reducer refreshes them on re-run.*

Review verdict: FAIL
