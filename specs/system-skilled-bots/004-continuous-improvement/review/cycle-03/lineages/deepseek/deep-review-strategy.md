---
title: Deep Review Strategy - system-skilled-bots slash commands
description: Session tracking for the bots slash-command vs bots CLI consistency review (cycle-03 deepseek lineage).
trigger_phrases:
  - "deep review strategy"
  - "bots slash command review"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking

## 1. OVERVIEW

### Purpose

Persistent brain for this review lineage: which dimensions remain, what was found (P0/P1/P2), which review angles worked or failed, and where to focus next.

### Usage

- Init populated Topic, Review Dimensions, Known Context, and Review Boundaries from config.
- Per iteration: read Next Focus, review the assigned dimension plus the operator review focus, write the iteration narrative, record state through the append gateway, then update this file.

---

## 2. TOPIC

system-skilled-bots slash commands and their assets: `/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status` and `/doctor:bots` command docs, their auto/confirm workflow YAML and presentation assets, and `command-metadata.json`, checked against `.skilled/bin/bots.cjs`, `runtime/` and the mode packets.

Operator review focus: mismatches between the bots slash commands (command docs, auto/confirm YAML, presentation text, command-metadata.json) and the real bots CLI (`.skilled/bin/bots.cjs`, `runtime/`), the `/doctor:bots` checker and the owning mode packets — every command line a step would run (verb, subcommand, flags, argument order, ids, exit codes, refusal parsing, script paths), auto/confirm agreement, presentation vs workflow, argument-hint/description vs metadata and CLI, read-only commands running no mutating verb, and confirm-mode gates. Findings must tie a command file line to a contradicting code or mode-packet line. No style preferences.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Fixing any mismatch found (review is observation-only).
- Style, wording, and formatting preferences.
- Reviewing the bots CLI implementation quality beyond what a command file invokes.
- Runtime mirrors and generated packaging surfaces as sources of truth.

---

## 5. STOP CONDITIONS

- `maxIterations` = 2 reached (configured `stopPolicy: max-iterations`).
- Three consecutive failed iterations (stop reason `error`).
- An unreadable state file or refused gateway append (report `error`).

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 5
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Reading each workflow step as an executable command line and testing it against `parseArgs` in `.skilled/bin/bots.cjs` (VERB_SPECS plus the per-verb parsers): it settled every syntax question in one pass and left only claim-level drift. (iteration 1)
- Following each verb to its implementation instead of trusting the command doc: `bots status` looked read-only until `statusVerb` -> `statusReport` -> `openSnapshot` -> `rebuildIndex` was read. (iteration 1)
- Comparing all three surfaces of one command (argument hint, presentation usage line, metadata hint) against the CLI option table: the `--as` and intake omissions only became visible when all four were side by side. (iteration 1)
- Reading the permission frontmatter against the prose that describes it: the packet's "Bash allowlist" claim and the bare `Bash` grant only separated when line 4 of each router was put beside line 21 of the status router and line 26 of the routing packet. (iteration 2)
- Using the create router as a positive control: it claims no Bash and grants no Bash, which proved the pack can scope a grant and that the other three simply do not. (iteration 2)
- Diffing each confirm workflow's checkpoint position against its single mutating step: four gates sit before their action and one sits after, which is visible only as a cross-workflow comparison. (iteration 2)

---

## 9. WHAT FAILED
- Treating the presentation usage lines as authoritative for the accepted id set: they are narrower than both the command doc and the CLI, so a presentation-only read would have missed the daemon/tunnel ids that the doc does carry. (iteration 1)
- Reading the doctor setup leg as a plain read: `setup --check --json` reaches `checkFirstRun`, and only the `setup-steps.ts` layer is write-free; the check must be traced one layer further before the "writes nothing" claim is accepted. (iteration 1)
- Treating unknown-argument rejection in `/doctor:bots` as input validation: `--root` is accepted as any string, so the route validates the flag name but not the path value it interpolates into two command lines. (iteration 2)
- Searching the manual-testing playbook for command-surface claims by the four command names only: it returned no page, so the protocol is recorded notApplicable; a capability-description search would be needed before claiming the playbook covers these routes. (iteration 2)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **A `--full-access` gate gap.** The CLI refuses `--full-access` without a tty for install and refuses it outright for uninstall; the schedule workflow passes it only on install and only when the request asks. Ruled out, iteration 2. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A `--full-access` gate gap.** The CLI refuses `--full-access` without a tty for install and refuses it outright for uninstall; the schedule workflow passes it only on install and only when the request asks. Ruled out, iteration 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A hidden mutating verb inside `/doctor:bots`.** `bot-check.cjs` contains no write, delete, rename or spawn call, and `checkFirstRun` reads its setup record without writing. Ruled out by direct read of both layers, iteration 2. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A hidden mutating verb inside `/doctor:bots`.** `bot-check.cjs` contains no write, delete, rename or spawn call, and `checkFirstRun` reads its setup record without writing. Ruled out by direct read of both layers, iteration 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A missing or wrong script path.** Every command line names an existing script and every referenced asset path exists (template, recipes folder, four mode `SKILL.md` files, `run-queue-and-answer.md`, `bot-check.cjs`). Ruled out by direct existence checks, iteration 1. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A missing or wrong script path.** Every command line names an existing script and every referenced asset path exists (template, recipes folder, four mode `SKILL.md` files, `run-queue-and-answer.md`, `bot-check.cjs`). Ruled out by direct existence checks, iteration 1.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A privilege escalation through `--as` or `--role` in the run/schedule workflows.** `resolveActor`/roster validation reject a name the machine cannot take and a role outside `owner|member`; the workflows never pass `--role`. Ruled out by reading `.skilled/bin/bots.cjs:334-396`, iteration 2. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A privilege escalation through `--as` or `--role` in the run/schedule workflows.** `resolveActor`/roster validation reject a name the machine cannot take and a role outside `owner|member`; the workflows never pass `--role`. Ruled out by reading `.skilled/bin/bots.cjs:334-396`, iteration 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **An argument-count or unknown-flag break in any workflow command line.** Every line parses under `parseArgs` with the positional counts the parser enforces (`answer` 2, `skill` 2, `schedule` 2, `run` 1, `remember` 1, `chat` 1, `channel` 0 with its own subverb parser, `status`/`activity`/`routines`/`inbox`/`drain` 0). Ruled out, iteration 1. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **An argument-count or unknown-flag break in any workflow command line.** Every line parses under `parseArgs` with the positional counts the parser enforces (`answer` 2, `skill` 2, `schedule` 2, `run` 1, `remember` 1, `chat` 1, `channel` 0 with its own subverb parser, `status`/`activity`/`routines`/`inbox`/`drain` 0). Ruled out, iteration 1.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **An exit-code mismatch in `/bots:run`.** The workflow's 0/1/2/3/4/5 table matches the CLI usage line and the execution reference one for one. Ruled out, iteration 1. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **An exit-code mismatch in `/bots:run`.** The workflow's 0/1/2/3/4/5 table matches the CLI usage line and the execution reference one for one. Ruled out, iteration 1.
- Why ruled out: One pass of evidence did not support this direction.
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
- Missing or wrong script path in any workflow command line: every referenced script and asset exists (template, recipes folder, four mode `SKILL.md` files, `run-queue-and-answer.md`, `bot-check.cjs`). (iteration 1, evidence: direct existence test)
- Argument-count or unknown-flag break in a workflow command line: every line parses under `parseArgs` with the positional count its `VERB_SPECS` row enforces. (iteration 1, evidence: `.skilled/bin/bots.cjs:237-262`)
- Exit-code mismatch in `/bots:run`: the workflow's 0/1/2/3/4/5 table matches the CLI usage line and the execution reference one for one. (iteration 1, evidence: `.skilled/bin/bots.cjs:177`, `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:77-86`)
- `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp` id grammar: matches `buildListenLabel`/`buildDaemonLabel`/`buildTunnelLabel` and the channel constants, so no CLI-side id bug exists; the defect is only that the command surfaces omit ids. (iteration 1, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:151-190`)
- A hidden mutating verb inside `/doctor:bots`: `bot-check.cjs` has no write, delete, rename or spawn call and `checkFirstRun` reads its setup record without writing. (iteration 2, evidence: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:405-438`, `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:428-448`)
- Privilege escalation through `--as` or `--role`: `resolveActor` and roster validation reject a name the machine cannot take and a role outside `owner|member`, and the workflows never pass `--role`. (iteration 2, evidence: `.skilled/bin/bots.cjs:334-396`)
- A `--full-access` gate gap: the CLI refuses it without a tty on install and refuses it on uninstall; the schedule workflow passes it only on install when the request asks. (iteration 2, evidence: `.skilled/bin/bots.cjs:3396-3405`)

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining; both iterations are complete.
- Focus area: synthesis. The open set is one P1 (`R1-P1-001`) and five P2 findings; the P0 set is empty.
- Reason: `maxIterations` = 2 reached under `stopPolicy: max-iterations`.
- Rotation status: complete.
- Blocked/productive carry-forward: productive through both passes; nothing blocked.
- Required evidence: already recorded per finding.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: 21 pre-bound scope files listed in `pre-bound review scope` below; CLI at `.skilled/bin/bots.cjs`; bots runtime under `.skilled/skills/system-skilled-bots/runtime/`; mode packets under `.skilled/skills/system-skilled-bots/`.
- Behavior claims: each command doc and workflow YAML step names the exact CLI invocation it runs and the refusal lines it parses.
- Reuse and conventions: auto and confirm YAML pairs share step bodies and differ only in approval gates; presentation assets must match their workflow steps.
- Review risks and gaps: no resource-map; runtime mirrors excluded as sources of truth; `command-metadata.json` is the only metadata surface in scope.

### Pre-bound review scope

21 files, one per line, in the order `step_scope_discovery` pre-bound them (see `review-scope-files.txt`).

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 1 | Every workflow command line parses; three surface claims drift (R1-P1-001, R1-P2-001, R1-P2-002) |
| `checklist_evidence` | core | notApplicable | 1 | No checklist.md governs a command pack |
| `skill_agent` | overlay | pass | 1 | Four ownerMode packets exist and match the routers |
| `agent_cross_runtime` | overlay | pass | 1 | Sampled mirror `.opencode/commands/bots/status.md` matches the canonical frontmatter |
| `feature_catalog_code` | overlay | partial | 2 | Handler rows match the four routers; the routing packet's Bash-allowlist claim has no frontmatter implementation (R2-P2-001) |
| `playbook_capability` | overlay | notApplicable | 2 | The playbook covers CLI capability pages; no page names a bots command surface |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/commands/bots/create.md` | correctness, traceability | 1 | 0 | complete |
| `.skilled/commands/bots/run.md` | correctness, traceability | 1 | 1 P2 | complete |
| `.skilled/commands/bots/schedule.md` | correctness, traceability | 1 | 0 (carried in metadata row) | complete |
| `.skilled/commands/bots/status.md` | correctness, traceability | 1 | 1 P1 | complete |
| `.skilled/commands/doctor/bots.md` | correctness, traceability | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-create-auto.yaml` | correctness | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-create-confirm.yaml` | correctness | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-run-auto.yaml` | correctness, traceability | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-run-confirm.yaml` | correctness, traceability | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-schedule-auto.yaml` | correctness, traceability | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-schedule-confirm.yaml` | correctness, traceability | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-status-auto.yaml` | correctness, traceability | 1 | 1 P1 | complete |
| `.skilled/commands/bots/assets/bots-status-confirm.yaml` | correctness, traceability | 1 | 1 P1 | complete |
| `.skilled/commands/bots/assets/bots-create-presentation.txt` | correctness | 1 | 0 | complete |
| `.skilled/commands/bots/assets/bots-run-presentation.txt` | correctness, traceability | 1 | 1 P2 | complete |
| `.skilled/commands/bots/assets/bots-schedule-presentation.txt` | correctness, traceability | 1 | 1 P2 | complete |
| `.skilled/commands/bots/assets/bots-status-presentation.txt` | correctness | 1 | 0 | complete |
| `.skilled/commands/doctor/assets/doctor-bots-auto.yaml` | correctness | 1 | 0 | complete |
| `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml` | correctness | 1 | 0 | complete |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | correctness | 1 | 0 | complete |
| `.skilled/skills/system-skilled-bots/command-metadata.json` | correctness, traceability | 1 | 1 P1, 2 P2 | complete |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-deepseek-1796348560447-gbirdp, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 40 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T01:43:09Z
<!-- MACHINE-OWNED: END -->
