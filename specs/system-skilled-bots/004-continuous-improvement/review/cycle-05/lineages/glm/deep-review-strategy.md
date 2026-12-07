---
title: Deep Review Strategy - Session Tracking Template
description: Runtime template copied to review/ during initialization to track review progress, dimension coverage, findings, and outcomes across iterations.
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking Template

Runtime strategy for the fan-out lineage `glm` (session `fanout-glm-1796356943641-754yyg`), resolved under `specs/system-skilled-bots/004-continuous-improvement/review/cycle-05/lineages/glm/`.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for this deep review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next.

### Usage

- **Init:** Copied from the deep-review strategy template and populated with Topic, Review Dimensions, Known Context, and Review Boundaries from config.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by the iteration agent throughout the session.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
Review: system-skilled-bots tests — the vitest suite under .skilled/skills/system-skilled-bots/runtime/tests against runtime/lib and .skilled/bin/bots.cjs, with weight on the code cycles 01 to 04 changed (answer.ts, channel-setup.ts, first-run-setup.ts, request-drain.ts, secrets.ts, setup-steps.ts, bots.cjs).

Operator review focus (reviewFocus, verbatim in config): test defects only — untested public behaviour, flaky tests, weak assertions, and missing coverage of the ten named recent fixes.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
- The Rust crate (.skilled/crates/**) is out of scope.
- No code fixes during review; review target files are READ-ONLY.
- Findings outside the declared review target (the 20 reviewScopeFiles) are out of scope except as traceability context.

---

## 5. STOP CONDITIONS
- stopPolicy=max-iterations with maxIterations=2: convergence before the cap is telemetry only; broaden review angles instead of synthesizing early.
- Terminal stop requires record_terminal_gates before synthesis; synthesis closeout carries stopReason maxIterationsReached when the cap is hit.

---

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
## 7A. ITERATION 1 LEDGER
- F1-P1-001 Untested CLI guard: `channel roster takes no --as` (bots.cjs:473) — active
- F2-P2-001 Sibling takes-no guards on channel drain/listen uncovered (bots.cjs:503-504, 512-513) — active
- F3-P2-002 `channel setup --remove` guard covered only on its --as arm (bots.cjs:520-521) — active
- F4-P2-003 `bots <typo> --help` exit contract verified only at parse level (cli-run.vitest.ts:133-136) — active
- F5-P2-004 Load-sensitive upper-bound timing assertion around the 10s keychain kill (secrets.vitest.ts:359) — active
- Iteration-2: F1 counterevidence closed (no executor-side --as re-validation on roster; bots.cjs:338-344, 917, 1398, 1622, 2116-2120, 3443 read); flaky_timer deferral resolved (1 P2 found, race tests and busy-lock lower bound ruled out).

---

## 8. WHAT WORKED
- Grep the exact guard/error string across the in-scope suites, then read the cited region: proved the roster --as guard uncovered in one sweep and confirmed 9/10 named fixes covered with file:line evidence (iteration 1).
- Mapping each operator-named fix to its covering test before hunting new defects kept the iteration anchored to the review focus (iteration 1).

---

## 9. WHAT FAILED
- Full-file reads: 20 in-scope files (~48k lines) exceed the per-iteration budget, so grep-swept targeted reads were required; two planned protocol reads (acceptance-criteria.md for checklist_evidence) were deferred to iteration 2 (iteration 1).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### `--help` alone (bare) and per-verb `--help`: parse-level covered (cli-run.vitest.ts:135-136, cli-ui.vitest.ts:192); the gap is only the typo+help composition (finding 4). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: `--help` alone (bare) and per-verb `--help`: parse-level covered (cli-run.vitest.ts:135-136, cli-ui.vitest.ts:192); the gap is only the typo+help composition (finding 4).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `workflow.vitest.ts` / `queued-run.vitest.ts` weak assertions: grep returned zero toBeDefined/toBeTruthy-class hits. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: `workflow.vitest.ts` / `queued-run.vitest.ts` weak assertions: grep returned zero toBeDefined/toBeTruthy-class hits.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Confirm-gate bypass: install only after a typed yes is tested on the false path (channel-setup.vitest.ts:272-286) and on partial confirm sequences (1486, 1525). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Confirm-gate bypass: install only after a typed yes is tested on the false path (channel-setup.vitest.ts:272-286) and on partial confirm sequences (1486, 1525).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Executor-side `--as` re-validation on roster: none exists, closing F1's counterevidence (see Edge Cases). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Executor-side `--as` re-validation on roster: none exists, closing F1's counterevidence (see Edge Cases).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Flaky-env class: secrets.vitest.ts uses `mkdtempSync(join(tmpdir(), prefix))` per-test worlds (secrets.vitest.ts:69); cli tests use per-world state roots; no shared fixed temp dir found in the in-scope suites this iteration. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Flaky-env class: secrets.vitest.ts uses `mkdtempSync(join(tmpdir(), prefix))` per-test worlds (secrets.vitest.ts:69); cli tests use per-world state roots; no shared fixed temp dir found in the in-scope suites this iteration.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The answer race test's 15 s busy-wait (answer.vitest.ts:57-58): bounded real-timer rendezvous; a timeout degrades into the same concurrent-answer race the test exists to exercise; no unbounded sleep or shared-state leak claimed. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: The answer race test's 15 s busy-wait (answer.vitest.ts:57-58): bounded real-timer rendezvous; a timeout degrades into the same concurrent-answer race the test exists to exercise; no unbounded sleep or shared-state leak claimed.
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
- enqueue --event-id with --key rejection: covered (cli-run.vitest.ts:120-122) (iteration 1, evidence: cli-run.vitest.ts:120-122)
- channel --secret name check: covered (cli-channel.vitest.ts:169-177) (iteration 1, evidence: cli-channel.vitest.ts:169-177)
- setup --check pending channel rows: covered (cli-setup.vitest.ts:286-297) (iteration 1, evidence: cli-setup.vitest.ts:286-297)
- grant expiry next step: covered (answer.vitest.ts:1300-1328) (iteration 1, evidence: answer.vitest.ts:1300-1328)
- own-tunnel step list: covered (channel-setup.vitest.ts:1050-1069, 684-697) (iteration 1, evidence: channel-setup.vitest.ts:1050-1069)
- channel setup --remove refusing --as: covered (cli-run.vitest.ts:127-129) (iteration 1, evidence: cli-run.vitest.ts:127-129)
- identity-unknown remedy: covered (identity-refusal.vitest.ts:21-41) (iteration 1, evidence: identity-refusal.vitest.ts:21-41)
- keychain byte bound: covered (secrets.vitest.ts:323-335) (iteration 1, evidence: secrets.vitest.ts:323-335)
- Answer race tests flaky: ruled out — winner-independent assertions with bounded rendezvous nudge (iteration 2, evidence: answer.vitest.ts:463-505, 604-648)
- Busy-lock lower-bound timing flake: ruled out — lower bounds are load-safe (iteration 2, evidence: answer.vitest.ts:536-540)
- Env isolation defects: ruled out — per-test PATH/HOME temp dirs, TZ save/restore, no un-restored env mutation (iteration 2, evidence: cli-setup.vitest.ts:352-560, activity.vitest.ts:39-45)
- Confirm-gate bypass: ruled out — typed-yes false path and partial confirms tested (iteration 2, evidence: channel-setup.vitest.ts:272-286, 1486, 1525)

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- dimension: none remaining — the iteration cap (2) is reached; D3 Traceability and D4 Maintainability stay uncovered and are named for the operator or a rerun.
- focus area: n/a (terminal stop).
- reason: stopPolicy max-iterations with maxIterations 2; terminal gates and synthesis follow.
- rotation status: D1 complete (CONDITIONAL), D2 complete (CONDITIONAL via carried P1), D3/D4 not covered.
- blocked/productive carry-forward: PRODUCTIVE — exact-string guard grep + targeted region read; the uncovered roster `--as` guard and the three guard-family P2s are the concrete remediation seeds.
- required evidence: n/a (terminal stop).
- recovery note: a rerun of `/deep:review` over the same target with D3/D4 dimensions would close the coverage gap the cap leaves.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `.skilled/bin/bots.cjs`; `.skilled/skills/system-skilled-bots/runtime/lib/{answer,channel-setup,first-run-setup,request-drain,secrets,setup-steps}.ts`; the 13 in-scope vitest suites under `.skilled/skills/system-skilled-bots/runtime/tests/`.
- Behavior claims: the ten recent fixes named in reviewFocus (enqueue --event-id with --key rejection; bots &lt;typo&gt; --help non-zero exit; channel --secret name check; setup --check pending channel rows; grant expiry next step; roster --as hint; own-tunnel step list; channel setup --remove refusing --as; identity-unknown remedy; keychain byte bound) must be locked by at least one test each.
- Reuse and conventions: vitest suite lives in `.skilled/skills/system-skilled-bots/runtime/tests/`; tests target lib modules and the CLI entry bots.cjs.
- Review risks and gaps: ~48k in-scope lines versus a 2-iteration cap, so coverage is grep-swept and targeted-read based; sibling lineages (deepseek, luna) run the same target in parallel and the cross-lineage merge dedupes.
- Packet docs: spec.md, acceptance-criteria.md, implementation-summary.md exist at the spec folder for traceability context.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pass | 1 | 9/10 named fixes verified covered; roster --as gap raised as F1-P1-001; typo --help parse-only gap as F4-P2-003. Iteration 2: security surfaces verified covered (secret quarantine, perms, name grammar, approver/confirm gates, env pinning). |
| `checklist_evidence` | core | partial | 2 | AC-003 (fail-before-fix) unproven for the roster --as fix, which has no covering test; other 9 named fixes carry covering tests. Evidence: acceptance-criteria.md:54-59, bots.cjs:473. |
| `skill_agent` | overlay | notApplicable | 2 | files-target test review; no skill/agent surface in declared scope. |
| `agent_cross_runtime` | overlay | notApplicable | 2 | files-target test review; no cross-runtime surface in declared scope. |
| `feature_catalog_code` | overlay | notApplicable | 2 | files-target test review; no feature-catalog surface in declared scope. |
| `playbook_capability` | overlay | notApplicable | 2 | files-target test review; no playbook surface in declared scope. |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| (20 reviewScopeFiles — see config.reviewScopeFiles) | - | - | - | partial |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-glm-1796356943641-754yyg, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T04:04:45Z
<!-- MACHINE-OWNED: END -->
