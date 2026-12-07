---
title: Deep Review Strategy - system-skilled-bots CLI and runtime
description: Review progress, dimension coverage, findings and exhausted approaches for the bots CLI and request pipeline lineage.
importance_tier: normal
contextType: planning
version: 1.0.0
---

# Deep Review Strategy - system-skilled-bots CLI and runtime lineage

## 1. OVERVIEW

### Purpose

Persistent review brain for this lineage: which dimensions remain, what was found, which approaches worked, and where the next iteration points.

### Usage

Read at every iteration. Updated in place by the iteration agent after each pass.

---

## 2. TOPIC

Defect review of the bots CLI front door (`.skilled/bin/bots.cjs`) and the runtime logic it calls: the request queue, the request drain, the request record, and first-run setup with its undo records.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- No style, naming or formatting findings.
- No implementation of fixes; this lineage reports only.
- No review of the six scope files' callers beyond what traceability needs (cited as context evidence only).
- No review of the TUI crate, channel transports or delivery code except where a scope file routes into them.

---

## 5. STOP CONDITIONS

- `config.stopPolicy` is `max-iterations` with `maxIterations` 3, so the loop runs all three iterations and treats convergence as telemetry.
- Terminal gate script must record `deep_review.terminal_gates_recorded` before synthesis.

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
- P1 (Required): 3
- P2 (Suggestions): 8
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

[First iteration -- populated after iteration 1 completes]

---

## 9. WHAT FAILED

[First iteration -- populated after iteration 1 completes]

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`bot-check.cjs` `usage`/`checker-error` FAIL lines being dropped by `WORKFLOW_LINE`.** Those ids exit 2, which `workflowVerb` routes through `CHECKER_LINE` and returns 2 on (`bots.cjs:3106-3113`); only exit-1 findings are filtered, which is filed as finding 3. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`bot-check.cjs` `usage`/`checker-error` FAIL lines being dropped by `WORKFLOW_LINE`.** Those ids exit 2, which `workflowVerb` routes through `CHECKER_LINE` and returns 2 on (`bots.cjs:3106-3113`); only exit-1 findings are filtered, which is filed as finding 3.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`collectAllKnownSecrets` under `process.env` vs `resolveEnv`.** The check scans the shell env plus the state-root vault resolved under the job env; a secret existing only in the job's own env vars is a marginal, undocumented case, not a filed defect. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`collectAllKnownSecrets` under `process.env` vs `resolveEnv`.** The check scans the shell env plus the state-root vault resolved under the job env; a secret existing only in the job's own env vars is a marginal, undocumented case, not a filed defect.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`enqueue --delivery` silently dropped.** Not an option -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`enqueue --delivery` silently dropped.** Not an option
- Why ruled out: `ENQUEUE_OPTIONS` (`bots.cjs:193`) has no `delivery` entry, so the parser refuses it before it can be ignored.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`grants revoke` id traversal.** `parsed.id` is unvalidated at the CLI, but `grantFile` routes it through `segmentOrThrow('grant-id', ...)` (`state-root.ts:389`), so a `../` id throws rather than escaping the grants folder. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`grants revoke` id traversal.** `parsed.id` is unvalidated at the CLI, but `grantFile` routes it through `segmentOrThrow('grant-id', ...)` (`state-root.ts:389`), so a `../` id throws rather than escaping the grants folder.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`intake listen --secret` free name.** `resolveSecret` enforces `SECRET_NAME_PATTERN` downstream (`secrets.ts:155`), so an unsafe name refuses as `secret-name-invalid`, same class as the secret verb's own check. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`intake listen --secret` free name.** `resolveSecret` enforces `SECRET_NAME_PATTERN` downstream (`secrets.ts:155`), so an unsafe name refuses as `secret-name-invalid`, same class as the secret verb's own check.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`isBotChild` clearing.** A child that unsets `SKILLED_BOT_RUN_ID`/`AI_SESSION_CHILD` escapes the bars -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`isBotChild` clearing.** A child that unsets `SKILLED_BOT_RUN_ID`/`AI_SESSION_CHILD` escapes the bars
- Why ruled out: acknowledged in the file's own comment as a bar, not an auth boundary.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`progress.started` written before the step lands.** Verified `request-drain.ts:286-289` -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`progress.started` written before the step lands.** Verified `request-drain.ts:286-289`
- Why ruled out: the push follows the successful enqueue; a failed `built`/`sent` `continue`s before it. Not a third stall class.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`readQuarantineReasons` throwing on a torn reason file.** `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:525-529` does an unguarded `JSON.parse(readFileSync(...))` where `quarantineByReason` (`:532-552`) tolerates the same tear under `UNREADABLE_REASON` -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`readQuarantineReasons` throwing on a torn reason file.** `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:525-529` does an unguarded `JSON.parse(readFileSync(...))` where `quarantineByReason` (`:532-552`) tolerates the same tear under `UNREADABLE_REASON`
- Why ruled out: but the export has no caller in the repository, so the hazard is latent rather than an active defect.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`routinesVerb` reading a cron routine's next fire only from `starts[0]`.** `.skilled/bin/bots.cjs:3032` checks `routine.starts[0]?.kind === 'cron'`, but `routine.ts:111` refuses any routine whose single cron start is not first (`routine-starts-cron-not-first`), and an all-cron list trivially has cron first -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`routinesVerb` reading a cron routine's next fire only from `starts[0]`.** `.skilled/bin/bots.cjs:3032` checks `routine.starts[0]?.kind === 'cron'`, but `routine.ts:111` refuses any routine whose single cron start is not first (`routine-starts-cron-not-first`), and an all-cron list trivially has cron first
- Why ruled out: so a live cron start is always `starts[0]` and no misreport is reachable.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A duplicate chain step re-queued.** `chainKey` includes chainRunId+stepId, so dedupe makes a requeued step return `duplicate`, still counted started -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **A duplicate chain step re-queued.** `chainKey` includes chainRunId+stepId, so dedupe makes a requeued step return `duplicate`, still counted started
- Why ruled out: the comment's stated intent, verified.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Chain-run progress file races between drains.** The lock-takeover path serializes rewrites (`chain.ts:336-382`); the only loss is the documented 10s wait fallback, filed as R3-P2-001. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **Chain-run progress file races between drains.** The lock-takeover path serializes rewrites (`chain.ts:336-382`); the only loss is the documented 10s wait fallback, filed as R3-P2-001.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The `intake listen` / `schedule install` port-bound split and the `--key` dedupe-slot claim.** Both are real but already filed by the sibling lineage; not re-reported here. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **The `intake listen` / `schedule install` port-bound split and the `--key` dedupe-slot claim.** Both are real but already filed by the sibling lineage; not re-reported here.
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

[Review angles investigated and eliminated -- consolidated from iteration dead ends]

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- None — `maxIterations=3` reached. Terminal gates and synthesis follow.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `.skilled/bin/bots.cjs`; `runtime/lib/request-queue.ts`, `request-drain.ts`, `request-record.ts`, `first-run-setup.ts`, `setup-steps.ts` under `.skilled/skills/system-skilled-bots/`.
- Behavior claims to verify: the `USAGE` block in bots.cjs is the documented contract (forms, options, exit codes); the queue's claim/drain invariants; the first-run setup steps and their undo records.
- Reuse and conventions: `Result<T>` refusals carry `reason`/`detail`; per-verb lazy module loading and the empty-drain fast path were added this week.
- Review risks and gaps: resource-map.md not present; skipping coverage gate. Prior context: none loaded (autonomous lineage).
- Operator review focus: defects tied to file:line only — wrong behavior, missed error paths, races, silent or misleading refusals, tests that do not prove what they claim; no style.

---

## 14. CROSS-REFERENCE STATUS

<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pending | - | - |
| `checklist_evidence` | core | pending | - | - |
| `skill_agent` | overlay | pending | - | - |
| `agent_cross_runtime` | overlay | pending | - | - |
| `feature_catalog_code` | overlay | pending | - | - |
| `playbook_capability` | overlay | pending | - | - |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW

<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/bin/bots.cjs` | - | - | - | pending |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | - | - | - | pending |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | - | - | - | pending |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | - | - | - | pending |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | - | - | - | pending |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | - | - | - | pending |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES

<!-- MACHINE-OWNED: START -->
- Max iterations: 3 (stopPolicy max-iterations)
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-swe-1796339596530-y6lz3k, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-03T23:16:49.000Z
<!-- MACHINE-OWNED: END -->
