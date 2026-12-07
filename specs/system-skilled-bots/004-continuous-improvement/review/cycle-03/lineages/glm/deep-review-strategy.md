---
title: Deep Review Strategy - fanout-glm-1796348560447-gbirdp
description: Review strategy for the system-skilled-bots slash-command lineage (cycle-03, lineage glm).
trigger_phrases:
  - "deep review strategy"
  - "review dimension tracking"
---

# Deep Review Strategy - Session Tracking

## 1. REVIEW CHARTER

- Target: system-skilled-bots slash commands and their assets: /bots:create, /bots:run, /bots:schedule, /bots:status and /doctor:bots command docs, their auto/confirm workflow YAML and presentation assets, and the command metadata, checked against .skilled/bin/bots.cjs, runtime/ and the mode packets (target type: files)
- Dimensions: correctness, security, traceability, maintainability
- Operator review focus: Mismatches between the bots slash commands (command docs, auto/confirm YAML, presentation text, command-metadata.json) and the real bots CLI (.skilled/bin/bots.cjs, runtime/), the /doctor:bots checker and the owning mode packets. Check each command line a step would run: verb, subcommand, flags, argument order, ids (listen:<channel>, daemon:signal, tunnel:whatsapp, intake:<provider>, drain), exit codes, parsed refusal lines, script paths. Check auto and confirm YAML agree, presentation matches the workflow, argument-hint and description match command-metadata.json and the CLI, read-only commands run no mutating verb, and confirm-mode gates exist. Report only mismatches tied to a command file and line plus the contradicting code or mode-packet line. No style preferences.
- Stop conditions: max-iterations stop policy, cap 2 iterations; convergence telemetry only until the cap
- Max iterations: 2; convergence threshold: 0.1
- Success criteria: every dimension's command surface checked against the real CLI with file:line evidence for each mismatch

## 2. TOPIC

Review the five bots slash commands (create/run/schedule/status) and the /doctor:bots checker: command docs, auto/confirm workflow YAML, presentation text, and command-metadata.json, against the real bots CLI (.skilled/bin/bots.cjs, runtime/) and the owning mode packets.

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- No style preferences; only mismatches tied to a command file and line plus the contradicting code or mode-packet line.
- No fixes to reviewed files; the review target is read-only.
- No review of runtime implementation quality beyond what the commands invoke.

## 5. STOP CONDITIONS

- Stop policy max-iterations: the loop runs exactly 2 iterations, convergence treated as telemetry.
- Terminal gates (evidence, scope, coverage) are recorded at the stop.

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Reading the runtime installer when the CLI grep missed an id grammar: daemon:/tunnel: ids live in runtime/lib/installer.ts, not bots.cjs; the two-surface read settled schedule.md's claims in one pass (iteration 1)
- Checking auto/confirm YAML pairs against each other and each command doc's workflow summary: all five pairs agreed, so the checkpoint placement claims were cleared cheaply (iteration 1)

- Reading the CLI parser and verb handlers before judging the workflow templates: the `--` separator and the `chat --message -` stdin read found in code kept the quoting finding at P2 hardening (iteration 2)
- Sweeping the five confirm checkpoints as one set: one pass cleared the gate-existence claim for every command (iteration 2)

## 9. WHAT FAILED

- Nothing failed; both iterations completed with status complete

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### `workflow`, `workflow-steps` bare invariant ids: the checker emits `workflow.<reason>` ids (bot-check.cjs:75-81), which satisfy the docs' "or starts with `workflow.`" form; no mismatch. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: `workflow`, `workflow-steps` bare invariant ids: the checker emits `workflow.<reason>` ids (bot-check.cjs:75-81), which satisfy the docs' "or starts with `workflow.`" form; no mismatch.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Chat `--transcript`/`--list` forms missing from the run workflow: ruled out -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Chat `--transcript`/`--list` forms missing from the run workflow: ruled out
- Why ruled out: run.md promises only "chat", the workflow implements the `--message` form, and no scoped line claims the loop or transcript forms.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Doctor --root vs checker positional: not a mismatch -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Doctor --root vs checker positional: not a mismatch
- Why ruled out: the YAML resolves `--root` and passes it positionally, which is the checker's documented form (bot-check.cjs:20).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Metadata missing /doctor:bots as a mismatch: ruled out -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Metadata missing /doctor:bots as a mismatch: ruled out
- Why ruled out: no scoped line requires doctor commands in command-metadata.json.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Missing `--scope` support in the run workflow as a security gap: ruled out as a gap -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Missing `--scope` support in the run workflow as a security gap: ruled out as a gap
- Why ruled out: its absence is least-privilege, not a mismatch; the CLI documents the flag for operators who want it (USAGE:56-60).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Recipe parameter validation as an injection hole: ruled out -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Recipe parameter validation as an injection hole: ruled out
- Why ruled out: values land in file content only and the destination path is grammar-checked.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### schedule.md daemon/tunnel claims being fiction: disproved -- RULED OUT (iteration 1, 1 attempt)
- What was tried: schedule.md daemon/tunnel claims being fiction: disproved
- Why ruled out: the runtime installer owns those id prefixes and ARCHITECTURE.md:81 cites the job-only enable/disable branch.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The doctor setup-check JSON parse as an injection surface: ruled out -- RULED OUT (iteration 2, 1 attempt)
- What was tried: The doctor setup-check JSON parse as an injection surface: ruled out
- Why ruled out: the route parses stdout as one document and never interprets it as commands.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS

[Review angles investigated and definitively eliminated]

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- dimension: none remaining under the 2-iteration cap — traceability and maintainability were not covered; the terminal gates record them as missing coverage
- focus area: the loop stops here per the max-iterations stop policy
- reason: iteration 2 of 2 is the cap
- rotation status: correctness complete (CONDITIONAL), security complete (CONDITIONAL on the carried P1), traceability and maintainability uncovered
- blocked/productive carry-forward: ITER1-P1-001 active; P2 advisories ITER1-P2-001/002/003 and ITER2-P2-005 active
- required evidence: n/a — loop ends
- recovery note: a follow-up review should cover the traceability and maintainability dimensions, which this cap left uncovered

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: 21 scoped files under .skilled/commands/bots/, .skilled/commands/doctor/ and .skilled/skills/system-skilled-bots/command-metadata.json; check-against surfaces .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/, and the mode packets skilled-bot-creation/-execution/-scheduling/-status.
- Behavior claims: each command doc/YAML step must run a real CLI verb with real flags, argument order and ids; auto and confirm YAML agree; presentation matches the workflow; argument-hint and description match command-metadata.json and the CLI; read-only commands run no mutating verb; confirm-mode gates exist.
- Reuse and conventions: cycle-02 landed ten doc fixes for docs/guides; cycle-03 is the first command-surface review.
- Review risks and gaps: bots.cjs is large (~184KB); check only the verbs the commands invoke plus the doctor checker paths the docs name. resource-map.md not present; skipping coverage gate.
- Continuity: implementation-summary _memory points at cycles.md and the cycle-01/02 review reports; packet completion at 15% before this cycle.

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pass | 1 | every workflow command line checked against bots.cjs, runtime/lib and bot-check.cjs |
| `checklist_evidence` | core | pass | 1 | exit codes and refusal codes each located in code |
| `skill_agent` | overlay | pass | 1 | owning packets exist and match the delegation lines |
| `agent_cross_runtime` | overlay | notApplicable | 1 | single-runtime command surfaces, no mirror claims in scope |
| `feature_catalog_code` | overlay | pass | 1 | launchd-installer and feature-catalog entries match CLI id grammar |
| `playbook_capability` | overlay | notApplicable | 1 | read-only review; no playbook scenario executed |
<!-- MACHINE-OWNED: END -->

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/commands/bots/create.md | - | - | - | pending |
| .skilled/commands/bots/run.md | - | - | - | pending |
| .skilled/commands/bots/schedule.md | - | - | - | pending |
| .skilled/commands/bots/status.md | - | - | - | pending |
| .skilled/commands/bots/assets/*.yaml,*.txt (12 files) | - | - | - | pending |
| .skilled/commands/doctor/bots.md | - | - | - | pending |
| .skilled/commands/doctor/assets/doctor-bots-*.yaml,*.txt (3 files) | - | - | - | pending |
| .skilled/skills/system-skilled-bots/command-metadata.json | - | - | - | pending |
<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-glm-1796348560447-gbirdp, parentSessionId=2026-12-04T01:42:24Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T01:44:02Z
<!-- MACHINE-OWNED: END -->
