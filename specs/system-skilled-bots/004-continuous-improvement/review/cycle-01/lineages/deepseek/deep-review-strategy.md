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
- P1 (Required): 1
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Tracing each refusal reason to the exit code the CLI returns for it: found the keychain misuse (P2) and confirmed the `--expires` NaN path is refused, not crashed (iteration 1).
- Reading the USAGE block as the contract and diffing every documented form against its parser: found the intake port bound split (P2) and cleared 22 verb forms (iteration 1).
- Deriving the queue's dedupe identity by hand from `requestIdFor`/`eventDigest` rather than trusting the module header: found the source-impersonation slot theft (P1) (iteration 1).
- Reading the drain pass body end to end to test the new empty-pass fast path against it, instead of trusting the commit message (iteration 1).
- Reading the module doc comments as claims and testing each against its implementation: the drain's "another repository" target rule confirmed the implementation and killed a would-be false P1 (iteration 2).
- Walking the setup drain step through every failure path (declined yes, refused install, refused enable, unwritable record, kill between install and enable) instead of assuming the rollback: cleared all five (iteration 3).

---

## 9. WHAT FAILED

- Assuming the reviewed commit messages describe current code: the empty-drain fast path is documented as covering the scheduled pass, and the scheduled branch in `drainVerb` has no fast path (the installer's `scheduledDrain` owns it instead). Trust the file, not the message (iteration 1).
- Looking for a defect in the empty-drain fast path itself: three reads shared with `drainQueue` and an empty-vs-empty predicate leave no behavioral gap, so the time spent there yielded no finding (iteration 1).
- Reading the record's `target.path` as a dispatch target: the drain's own doc comment scopes the rule to the identity, so the finding had to be withdrawn to a ruled-out direction (iteration 2).
- Expecting the setup undo records to be leaky: the ownership write before the enable and `appliedEntry`'s undo fallback cover every path the first reading suspected, so two candidate P1s died on the code (iteration 3).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`--check` reporting `by: 'setup'` for a step that is now missing as if setup had just done it.** `checkSteps` copies the record's `by` verbatim (`setup-steps.ts:426-427`), which is the intended meaning ("setup did this and it is now gone") and is what keeps `--remove` able to find it. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`--check` reporting `by: 'setup'` for a step that is now missing as if setup had just done it.** `checkSteps` copies the record's `by` verbatim (`setup-steps.ts:426-427`), which is the intended meaning ("setup did this and it is now gone") and is what keeps `--remove` able to find it.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`barWords` diverging from `parseArgs`.** `.skilled/bin/bots.cjs:1908-1930` skips a known value-taking option's value and an unknown option alone. Walked the documented forms with options before and after the verb and after `--`; no argv was found where a child bar sees a different verb than the parser would. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`barWords` diverging from `parseArgs`.** `.skilled/bin/bots.cjs:1908-1930` skips a known value-taking option's value and an unknown option alone. Walked the documented forms with options before and after the verb and after `--`; no argv was found where a child bar sees a different verb than the parser would.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`loadLight` for `drain` missing a module.** `drainVerb` uses `rt.runner`, `rt.installer`, `rt.queue`, and resolves `request-drain` lazily for the line formatter only (`bots.cjs:880`); every one of those is provided by the `[['queue','request-queue']]` light load. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`loadLight` for `drain` missing a module.** `drainVerb` uses `rt.runner`, `rt.installer`, `rt.queue`, and resolves `request-drain` lazily for the line formatter only (`bots.cjs:880`); every one of those is provided by the `[['queue','request-queue']]` light load.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`missingValue` accepting a flag as a free-text value.** `.skilled/bin/bots.cjs:300-305` refuses a known `--option` as the value of `--prompt/--origin/--key/--message` and accepts `-`, which is the documented stdin form for `--message`. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`missingValue` accepting a flag as a free-text value.** `.skilled/bin/bots.cjs:300-305` refuses a known `--option` as the value of `--prompt/--origin/--key/--message` and accepts `-`, which is the documented stdin form for `--message`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`readQuarantineReasons` throwing on a torn reason file.** The unguarded `JSON.parse` (`request-queue.ts:525-529`) has no production caller -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`readQuarantineReasons` throwing on a torn reason file.** The unguarded `JSON.parse` (`request-queue.ts:525-529`) has no production caller
- Why ruled out: the drain and status paths use `quarantineByReason`, which guards (`:532-552`) — so no reachable failure exists.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`SETUP_EXIT` colliding with the CLI's documented exit table.** `needsTty: 4` and `waiting: 5` (`setup-steps.ts:90`) line up with the documented `4 refused before dispatch` and `5 awaiting decision` (`.skilled/bin/bots.cjs:145`), so no finding is raised. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`SETUP_EXIT` colliding with the CLI's documented exit table.** `needsTty: 4` and `waiting: 5` (`setup-steps.ts:90`) line up with the documented `4 refused before dispatch` and `5 awaiting decision` (`.skilled/bin/bots.cjs:145`), so no finding is raised.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A failed apply losing the undo of a job it installed.** Refuted by reading `drainStep` end to end: the ownership entry is written before the enable, and `appliedEntry` keeps the recorded undo when the apply omits one (`setup-steps.ts:310`), so the only case where `undo` becomes null is the case where the job was actually uninstalled. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **A failed apply losing the undo of a job it installed.** Refuted by reading `drainStep` end to end: the ownership entry is written before the enable, and `appliedEntry` keeps the recorded undo when the apply omits one (`setup-steps.ts:310`), so the only case where `undo` becomes null is the case where the job was actually uninstalled.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A removal that runs out of order.** `removalPlan` walks the step table reversed (`first-run-setup.ts:1216`), which is the recorded order because `runSteps` writes entries in table order; a file two steps wrote is simulated as it goes (`:1191-1198`), so one yes covers both. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **A removal that runs out of order.** `removalPlan` walks the step table reversed (`first-run-setup.ts:1216`), which is the recorded order because `runSteps` writes entries in table order; a file two steps wrote is simulated as it goes (`:1191-1198`), so one yes covers both.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A scheduled pass backing off with exit 0 while a refused pass exits 4.** `drainVerb` returns 0 for `backing-off` and maps `drained` to 0 and every other refusal to 4 (`bots.cjs:851-872`), which matches the documented table; the double line a refused-with-backoff pass prints is copy, not a wrong exit. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A scheduled pass backing off with exit 0 while a refused pass exits 4.** `drainVerb` returns 0 for `backing-off` and maps `drained` to 0 and every other refusal to 4 (`bots.cjs:851-872`), which matches the documented table; the double line a refused-with-backoff pass prints is copy, not a wrong exit.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A stolen claim through a torn sidecar.** An unreadable sidecar is taken over (`request-queue.ts:395-397`), but the request it names is in `claimed`, not `inbox`, so the following rename returns `claim-lost` and the taker removes only its own sidecar (`:418-420`). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A stolen claim through a torn sidecar.** An unreadable sidecar is taken over (`request-queue.ts:395-397`), but the request it names is in `claimed`, not `inbox`, so the following rename returns `claim-lost` and the taker removes only its own sidecar (`:418-420`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Dispatch against the wrong checkout.** `target.path` is recorded and never used for dispatch; the drain's documented rule is identity-scoped (`request-drain.ts:119-120`), and the record's path is provenance. Ruled out as a defect, with the documentation cited above. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **Dispatch against the wrong checkout.** `target.path` is recorded and never used for dispatch; the drain's documented rule is identity-scoped (`request-drain.ts:119-120`), and the record's path is provenance. Ruled out as a defect, with the documentation cited above.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Unbounded secret intake.** The prompt form reads one byte at a time and the pipe form refuses past 65,536 bytes (`bots.cjs:2603`), and both normalize to 16,384 code points (`:2619`). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **Unbounded secret intake.** The prompt form reads one byte at a time and the pipe form refuses past 65,536 bytes (`bots.cjs:2603`), and both normalize to 16,384 code points (`:2619`).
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
- Dimension: none remaining — synthesis
- Focus area: consolidate the four open findings into the review report and hand the run to the terminal gates and the merger
- Reason: the three configured iterations are spent (`stopPolicy: max-iterations`, `maxIterations: 3`); convergence is telemetry for this run
- Rotation status: correctness, security and traceability reviewed; maintainability was covered only as a residual read (the module headers, the doc comments and the doc/implementation drift in finding 1)
- Blocked/productive carry-forward: productive — testing each doc comment as a claim (setup order, removal exclusions, target scope) produced finding 1 and killed two would-be false findings
- Required evidence: the findings registry plus this iteration's file:line set
- Recovery note: none

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `.skilled/bin/bots.cjs` (3530 lines, sections 1-14 numbered in-file); `runtime/lib/request-queue.ts` (557), `request-drain.ts` (468), `request-record.ts` (392), `first-run-setup.ts` (1358), `setup-steps.ts` (502).
- Behavior claims to verify: the `USAGE` block in bots.cjs is the documented contract (forms, options, port ranges, exit codes 0/1/2/3/4/5); the queue module's header states that a request is in exactly one folder at a time and that a crash after the seen marker loses the event rather than running it twice; the drain module's header states only a setup fault stops a pass with the claimed request put back, and that a chat request is never retried.
- Reuse and conventions: `Result<T>` refusals carry `reason`/`detail`; `EXIT_CODES` lives in `run-context.ts` and is the CLI's only exit vocabulary; `REFUSAL_CAUSES` is the refusal taxonomy that `refusalObject` maps to a `class`.
- Review risks and gaps: three recent perf commits changed load order (`ed0de1d90ed`, `204dfd5c102`, `ed005362355`); the runtime module graph is TypeScript loaded through `tsx`, so a light load that misses a module fails only on the verb that needs it, at runtime.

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
- Session lineage: sessionId=fanout-deepseek-1796339596530-y6lz3k, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T00:20:00.000Z
<!-- MACHINE-OWNED: END -->
