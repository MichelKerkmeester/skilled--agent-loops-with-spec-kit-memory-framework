---
title: Deep Review Strategy - system-skilled-bots docs vs bots CLI and runtime
description: Lineage strategy for the glm fan-out lineage of cycle-02 doc-vs-code review.
trigger_phrases:
  - "deep review strategy"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - glm Lineage

## 1. REVIEW CHARTER

- Target: system-skilled-bots docs and guides against the code: SKILL.md, README.md, ARCHITECTURE.md, INSTALL-GUIDE.md, USER-GUIDE.md and the mode packet references, checked against .skilled/bin/bots.cjs and runtime/lib (files)
- Dimensions: correctness, security, traceability, maintainability
- Stop policy: max-iterations (convergence vote is telemetry until the cap); max iterations 3; convergence threshold 0.1 (weighted P0=10/P1=5/P2=1)
- Operator review focus (bound, covered every iteration): doc-vs-code mismatches — every concrete claim (verb, flag, option, exit code, refusal/error line, default, path, state folder, env variable, setup step) checked against .skilled/bin/bots.cjs and runtime/lib/*.ts. Recent code changes to verify in docs: enqueue refuses `--source answer`/`--source git-commit` (exit 2, naming the producer) beside `--source chain`, names an extra positional word; malformed drained request id loses its `.json` suffix; secret prompt aborts on Ctrl+C/Ctrl+D even after a byte; `bots secret list` writes no state; setup record job undo needs its id.
- Non-goals: style or wording preferences; findings without a doc file:line plus a contradicting code file:line; any edit to reviewed files.
- Review target files are READ-ONLY.

## 2. TOPIC

Review: system-skilled-bots docs and guides against the code — SKILL.md, README.md, ARCHITECTURE.md, INSTALL-GUIDE.md, USER-GUIDE.md and the mode packet references, checked against .skilled/bin/bots.cjs and runtime/lib.

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- No style or wording preferences.
- No finding without doc file:line + contradicting code file:line.
- No modification of any reviewed file.

## 5. STOP CONDITIONS

- maxIterations (3) reached → stop with maxIterationsReached (bound stop policy).
- 3 consecutive failed iterations → stop with error.

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 2
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Direct anchor verification: reading each doc-cited `bots.cjs` line before trusting it exposed ten stale evidence anchors in one sweep (iteration 1).
- Grep-then-read on the five focus changes: located every producer/refusal in code first, then searched the 11 scope docs for contradicting claims, keeping the focus coverage tight (iteration 1).
- Security lens over trust-boundary doc rows (read forms, env naming, intake limits, exit mapping): every pair verified against the exact code line, so clean surfaces are provable, not assumed (iteration 2).
- Convention-aware anchor auditing: reading the doc's stated evidence convention (ARCHITECTURE.md:168) before judging anchors separated the drifting §6 table from the correct §4 tables (iteration 3).

## 9. WHAT FAILED

- Nothing failed this iteration; both candidate upgrades (secret-abort to P1, extra-positional omission to P1) were ruled out for lack of a contradicting doc claim (iteration 1).
- The keychain bound first looked P1 (security bound) but the divergence window is narrow and code-permissive only, so it settled at P2 after the skeptic pass (iteration 2).
- No failure; the zero-finding final iteration is a clean pass, recorded honestly at ratio 0.0 (iteration 3).

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### `apps`-related refusals (`apps-unknown-server`/`apps-refused`/`apps-unenforceable`, `bot-definition.md:56`): no contradicting code line surfaced in the sweep; not verified exhaustively this iteration (recorded as a residual, not a pass claim). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: `apps`-related refusals (`apps-unknown-server`/`apps-refused`/`apps-unenforceable`, `bot-definition.md:56`): no contradicting code line surfaced in the sweep; not verified exhaustively this iteration (recorded as a residual, not a pass claim).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `bots secret list` as a child-readable write risk: verified again as a pure read (`bots.cjs:2479-2495`, `secrets.ts:884-893`); the docs' placement of it in the open-reads list is correct. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: `bots secret list` as a child-readable write risk: verified again as a pure read (`bots.cjs:2479-2495`, `secrets.ts:884-893`); the docs' placement of it in the open-reads list is correct.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `EAGAIN` note at the secret prompt (`USER-GUIDE.md:2453`, `INSTALL-GUIDE.md:659`): the prompt path performs no EAGAIN handling in code, but the doc describes an observed Node error output and its remedy, not a code behavior claim; no contradiction found this iteration. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: `EAGAIN` note at the secret prompt (`USER-GUIDE.md:2453`, `INSTALL-GUIDE.md:659`): the prompt path performs no EAGAIN handling in code, but the doc describes an observed Node error output and its remedy, not a code behavior claim; no contradiction found this iteration.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### A second systemic anchor-drift finding for §4: the module-table evidence column states and follows a different convention (import lines), and five sampled rows support their claims; only the §6 enforcement table drifts. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: A second systemic anchor-drift finding for §4: the module-table evidence column states and follows a different convention (import lines), and five sampled rows support their claims; only the §6 enforcement table drifts.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Checker exit-code drift (`bot-definition.md:76`: 0/1/2): the checker contract matches the documented exits; no contradicting line found. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Checker exit-code drift (`bot-definition.md:76`: 0/1/2): the checker contract matches the documented exits; no contradicting line found.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Drained request id `.json` suffix: no in-scope doc shows a `.json`-suffixed quarantined request id (grep for `request-id.json`/`.json suffix` patterns across scope files: no hits), so the `request-drain.ts:363` change leaves no stale doc claim. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Drained request id `.json` suffix: no in-scope doc shows a `.json`-suffixed quarantined request id (grep for `request-id.json`/`.json suffix` patterns across scope files: no hits), so the `request-drain.ts:363` change leaves no stale doc claim.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Enqueue extra-positional-word refusal documentation: no in-scope doc claims extra positional arguments to `enqueue` are accepted or ignored (grep over all 11 scope files for "unexpected argument"/"ignored" found nothing about enqueue), so there is no doc line the `bots.cjs:405` refusal contradicts. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Enqueue extra-positional-word refusal documentation: no in-scope doc claims extra positional arguments to `enqueue` are accepted or ignored (grep over all 11 scope files for "unexpected argument"/"ignored" found nothing about enqueue), so there is no doc line the `bots.cjs:405` refusal contradicts.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Intake stale-timestamp 401 (`event-intake.ts:236`): the in-scope docs do not mention the timestamp check; omission without a contradicting claim, not reported. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Intake stale-timestamp 401 (`event-intake.ts:236`): the in-scope docs do not mention the timestamp check; omission without a contradicting claim, not reported.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Redaction claims: no in-scope doc states the redaction form list or the minimum search length, so `runner.ts:596-664` has nothing in-scope to contradict (feature-catalog-only content, out of scope). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Redaction claims: no in-scope doc states the redaction form list or the minimum search length, so `runner.ts:596-664` has nothing in-scope to contradict (feature-catalog-only content, out of scope).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Secret prompt abort severity: considered P1 (an operator could believe a partially typed value was stored); ruled out -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Secret prompt abort severity: considered P1 (an operator could believe a partially typed value was stored); ruled out
- Why ruled out: the code stores nothing on abort (`bytes` are discarded at `bots.cjs:2591-2592`), so no behavior is degraded; the gap is description-only, P2.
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

[None yet]

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining under the cap; the run stops at `maxIterationsReached` with `maintainability` uncovered.
- Focus area: follow-up work for a future run — a maintainability pass (pattern compliance and documentation-quality claims across the same 11 docs) and a full anchor audit of every `file:line` citation in the skill's docs against current code.
- Reason: the 3-iteration cap is reached; the two open findings and the uncovered dimension are recorded for the merge.
- Rotation status: correctness (1), security (2), traceability (3) complete; maintainability uncovered.
- Blocked/productive carry-forward: productive — the anchor-sweep method is proven; nothing blocked.
- Required evidence: any follow-up finding needs doc file:line plus code file:line, per the bound focus.
- Recovery note: not applicable.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: docs = .skilled/skills/system-skilled-bots/{SKILL.md, README.md, ARCHITECTURE.md, INSTALL-GUIDE.md, USER-GUIDE.md} + {skilled-bot-creation/references/bot-definition.md, skilled-bot-execution/references/{approval-ladder.md, messaging-channels.md, run-queue-and-answer.md}, skilled-bot-scheduling/references/schedule-lifecycle.md, skilled-bot-status/references/status-and-inbox.md}; code = .skilled/bin/bots.cjs + .skilled/skills/system-skilled-bots/runtime/lib/*.ts.
- Behavior claims to verify: enqueue `--source` refusals (answer, git-commit) with exit 2 naming the producer, beside `--source chain`; extra positional word naming; malformed drained request id without `.json` suffix; secret prompt abort on Ctrl+C/Ctrl+D after a byte; `bots secret list` writes no state; setup record job undo requires its id.
- Reuse and conventions: docs cite commands, exit codes, state folders under the bots state root, env variables — each is a checkable claim.
- Risks and gaps: 3 iterations against 4 dimensions (maintainability expected uncovered at the cap; recorded honestly at terminal gates). resource-map.md not present; skipping coverage gate.

## 14. CROSS-REFERENCE STATUS

<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pass | 1-3 | USER-GUIDE.md:2394 ↔ bots.cjs:409-411; USER-GUIDE.md:2471 ↔ secrets.ts:179-180; ARCHITECTURE.md:777 ↔ bots.cjs:3364 |
| `checklist_evidence` | core | pass | 1-3 | all five focus changes checked against code + docs; 4 clean, 2 findings |
| `skill_agent` | overlay | pass | 1 | SKILL.md carries no concrete CLI claim contradicted by code |
| `agent_cross_runtime` | overlay | notApplicable | 1 | no runtime mirror surface in the declared target |
| `feature_catalog_code` | overlay | notApplicable | 3 | feature catalog outside the declared 11-file target |
| `playbook_capability` | overlay | notApplicable | 3 | manual-testing playbook outside the declared target |
<!-- MACHINE-OWNED: END -->

## 15. FILES UNDER REVIEW

<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/skills/system-skilled-bots/SKILL.md | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/README.md | - | - | - | partial |
| .skilled/skills/system-skilled-bots/ARCHITECTURE.md | D1 | 1 | 0 P0, 1 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md | D2 | 2 | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | D1, D2 | 2 | 0 P0, 0 P1, 2 P2 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md | D3 | 3 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/approval-ladder.md | D3 | 3 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md | D2 | 2 | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md | D1, D2, D3 | 3 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md | D3 | 3 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md | D1, D3 | 3 | 0 P0, 0 P1, 0 P2 | complete |
<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES

<!-- MACHINE-OWNED: START -->
- Max iterations: 3
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-glm-1796345003084-kjg7y1, parentSessionId=2026-12-04T00:43:00Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T00:44:58.000Z
<!-- MACHINE-OWNED: END -->
