# Deep Review Strategy

Runtime template copied into the resolved `{artifact_dir}/` during initialization. Tracks review progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{artifact_dir}/deep-review-strategy.md` and populates Topic, Review Dimensions, Known Context, and Review Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Protection:** None (shared mutable state). Orchestrator validates consistency on resume.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
The whole `/deep:loop` dynamic loop mode (target type: files, 33 files). It covers the deep-loop packet (`loop.cjs` runner with check/next/record/status, `loop-contract.md`, tests), the `/deep:loop` command doc and `deep-loop.yaml` workflow with four runtime mirrors, the four loop-mode playbook scenarios, the system-deep-loop hub routing and registry wiring at v2.3.0.1, the compiled-routing canary fixtures, and the goal `Loop:` row lint in sk-create-goal.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
- The deep-research and deep-review modes themselves, except where the loop mode reuses them.
- Spec-folder docs under `specs/` (the packet is the owner, not the target).
- Generated metadata freshness, already checked by validate.sh.

---

## 5. STOP CONDITIONS
- stopPolicy is max-iterations: run all 10 iterations; convergence is telemetry only.
- Stop early only on manual stop, three consecutive failed iterations or the duration budget.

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
- P1 (Required): 4
- P2 (Suggestions): 23
- Resolved: 4

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Empirical probes of loop.cjs against throwaway scratchpad packets: reproduced the rotation-done and duplicate-repeat defects directly (iteration 1)
- Running loop.cjs check and the goal lint side by side on scratch goal.md Loop rows exposed cap-syntax divergence in both directions (iteration 2)
- Scratchpad probes with a symlinked loop-state.jsonl, a symlinked packet dir outside git and a substituted `--verify-cmd 'true'` confirmed three security findings directly (iteration 3)
- Rerunning each phase REQ proof command and the tasks Verify gates from the final state gave direct checklist evidence (iteration 4)
- Running each runtime's prompt-sync `--check` generator exposed missing dsh and Vibe `deep-loop.md` stubs; extracting and running the four LM bash blocks confirmed every Expected Signal (iteration 5)
- A full read of loop.cjs plus one scratchpad probe running both the runner and the goal lint on the same `Loop : rotation` row found the error-path and parity gaps (iteration 6)
- Re-running the R1/R2 probes and the dsh/Vibe `--check` generators against current files reconfirmed all three P1s. A copied-packet probe exposed the missing binding-repair path (iteration 7)
- A dangling-symlink probe sharpened R3-P2-003, and a capped rotation probe showed status drops finding counts at close (iteration 8)
- Function-level recovery: reading the scorer's hyphen-folding substring match against the hub-router vocabulary classes, then probing the live `compiled-route.cjs --hub system-deep-loop`, exposed hub-only prompts routing to loop (R9-P1-001) (iteration 9)
- Final-state reprobes of all four P1s (scratch rotation packet, four-phrase cap matrix, dsh/Vibe `--check`, hub-only router prompts) reconfirmed each one unchanged. A 16-prompt live router probe showed loop-alias subjects never misroute research or review prompts; ties fall to the designed clarify (iteration 10)

---

## 9. WHAT FAILED
- Nothing failed in iteration 1; the workflow YAML was not reached within budget (iteration 1)
- Reading exit codes through PIPESTATUS after a pipe inside a loop printed blank; re-read exit codes individually (iteration 2)
- A probe goal.md without a `## Decisions` heading is rejected before the runner reaches state; include the heading in scratch packets (iteration 3)
- `node <path>` with an empty path from a failed find exits 0 silently; locate gate scripts from the packet docs first (iteration 4)
- Iteration 2's mirror pass covered four of six trees; checking only symlinks and the codex/pi pointers missed the dsh and Vibe generated trees (iteration 5)
- Nothing failed in iteration 6. The traceability protocols were not re-run, because maintainability makes no requirement-level claims (iteration 6)
- A first probe used `none` in the after cell, which `check` rejects as an unknown id, and ran the lint CLI on a goal with no criteria section (lint exit 0 on no input). Leave the after cell empty, and call `readLoopCapFindings` with a criteria section present (iteration 7)
- The cap-zero candidate was dropped: loop.test.cjs:429-430 pins `capped` as intended (iteration 7)
- A zsh `for` loop using `set -- $var` did not word-split, so every record call failed silently. Use explicit per-call arguments (iteration 8)
- `check-documentation-drift.cjs --links-only` is not an option; the checker takes no such flag. It is outside the 33-file scope, and it exits 1 with `family count mismatch: 3` now that deep-loop is a third registry packet. Recorded as an out-of-scope follow-up, not a finding (iteration 9)
- `compiled-route.cjs --help` is not an option; read the usage from its error line. Nothing else failed in iteration 10. Tie prompts such as "deep review the verified loop rules" return clarify, which the canary pins as intended (canary-cases.v1.json:62), so they were not filed (iteration 10)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### `--diff-read` remnants anywhere in the loop surfaces: none. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: `--diff-read` remnants anywhere in the loop surfaces: none.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `depth-capped frontier` as a misroute source: it scores zero modes. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: `depth-capped frontier` as a misroute source: it scores zero modes.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `phase_loop` has `repeat: true` beside `after_all_ready: goto step_get_next` (yaml:31, :62). These are redundant but not contradictory. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: `phase_loop` has `repeat: true` beside `after_all_ready: goto step_get_next` (yaml:31, :62). These are redundant but not contradictory.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `round` exceeding cap in capped status as a defect: documented at loop-contract.md:104. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: `round` exceeding cap in capped status as a defect: documented at loop-contract.md:104.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### A `command-metadata.json` /deep:loop drift from `loop.md`: the description and argument hint are identical. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: A `command-metadata.json` /deep:loop drift from `loop.md`: the description and argument hint are identical.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### A cap of zero as a defect: the behavior is intended and pinned by loop.test.cjs:429-430. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: A cap of zero as a defect: the behavior is intended and pinned by loop.test.cjs:429-430.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Blocked detection across rounds for repeat items: uses latest row per item+area across rounds; a later `repaired` row clears it; consistent with contract line 108. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Blocked detection across rounds for repeat items: uses latest row per item+area across rounds; a later `repaired` row clears it; consistent with contract line 108.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Cap parsing first-match behavior: documented in loop-contract.md:20. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Cap parsing first-match behavior: documented in loop-contract.md:20.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Changelog v2.3.0.1 overclaiming: each bullet was checked against code or YAML, and none overclaims. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: Changelog v2.3.0.1 overclaiming: each bullet was checked against code or YAML, and none overclaims.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Child-loop verify spoofing through the reason text: JSON-escaped quotes cannot match `'"stop":"done"'`. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Child-loop verify spoofing through the reason text: JSON-escaped quotes cannot match `'"stop":"done"'`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Classification catalog still saying two modes: it names three `workflowMode` packets including loop. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: Classification catalog still saying two modes: it names three `workflowMode` packets including loop.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Command mirror drift: symlinks and generated pointers. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Command mirror drift: symlinks and generated pointers.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Escalating any open P1 to P0: none is exploitable or destructive. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: Escalating any open P1 to P0: none is exploitable or destructive.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Escalating R6-P2-006 to P1: the spaced-token instance only makes the lint under-check and produces no wrong runner result. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: Escalating R6-P2-006 to P1: the spaced-token instance only makes the lint under-check and produces no wrong runner result.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Escalating the error-path group to P1: every path fails closed into BLOCKED (deep-loop.yaml:38, :61). -- RULED OUT (iteration 7, 1 attempt)
- What was tried: Escalating the error-path group to P1: every path fails closed into BLOCKED (deep-loop.yaml:38, :61).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Feature catalog missing the loop mode: present. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: Feature catalog missing the loop mode: present.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Feature catalog runner claims overstated: `loop.cjs:752` validates before every runner command; not a finding. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: Feature catalog runner claims overstated: `loop.cjs:752` validates before every runner command; not a finding.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Goal-lint test count mismatch between implementation summary and strategy: both are the directory run. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: Goal-lint test count mismatch between implementation summary and strategy: both are the directory run.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Markdown escaping of pipes in verify cells: unescaped correctly (loop.cjs:56-58, probe). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Markdown escaping of pipes in verify cells: unescaped correctly (loop.cjs:56-58, probe).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Mirror-specific quoting drift: mirrors carry no command text of their own (iteration 2). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Mirror-specific quoting drift: mirrors carry no command text of their own (iteration 2).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Off-by-one in `completedRounds`: loop counts only contiguous complete rounds from 1; correct. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Off-by-one in `completedRounds`: loop counts only contiguous complete rounds from 1; correct.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Other loop-aliases keywords (`loop mode`, `loop contract`, `loop.md`, `dynamic loop`, `bounded loop`, `graph loop`, `rotation loop`, `verified loop`) as a misroute source for research or review prompts: ties fall to clarify by design and dominant research or review prompts route correctly. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: Other loop-aliases keywords (`loop mode`, `loop contract`, `loop.md`, `dynamic loop`, `bounded loop`, `graph loop`, `rotation loop`, `verified loop`) as a misroute source for research or review prompts: ties fall to clarify by design and dominant research or review prompts route correctly.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### R3-P2-001 to P1: trusted-caller model documented at SKILL.md:65, and `--exit` is equally self-reported. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: R3-P2-001 to P1: trusted-caller model documented at SKILL.md:65, and `--exit` is equally self-reported.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### R3-P2-003 to P1: the packet author already controls the executed verify cells, so the symlink grants no new capability. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: R3-P2-003 to P1: the packet author already controls the executed verify cells, so the symlink grants no new capability.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### RefusalError declared mid-file (loop.cjs:393) while UsageError is declared at the top: style only, with no runtime effect because both are used after module evaluation. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: RefusalError declared mid-file (loop.cjs:393) while UsageError is declared at the top: style only, with no runtime effect because both are used after module evaluation.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Shell injection through item ids: blocked by ID_PATTERN (loop.cjs:11, 260). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Shell injection through item ids: blocked by ID_PATTERN (loop.cjs:11, 260).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The YAML text-match tests (loop.test.cjs:691-715) pin exact prose. That is brittle, but it is a deliberate contract lock for the quoting and exit rules. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: The YAML text-match tests (loop.test.cjs:691-715) pin exact prose. That is brittle, but it is a deliberate contract lock for the quoting and exit rules.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Workflow continuing after a refused `record`: yaml:61 stops BLOCKED. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Workflow continuing after a refused `record`: yaml:61 stops BLOCKED.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Workflow hang with `continue` and empty `ready`: not reproduced across the rotation walk. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: Workflow hang with `continue` and empty `ready`: not reproduced across the rotation walk.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Workflow treating a `next` refusal line as a stop value: yaml:38 forbids it explicitly. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Workflow treating a `next` refusal line as a stop value: yaml:38 forbids it explicitly.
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
[Review angles that were investigated and definitively eliminated -- consolidated from iteration dead-end data]
- [Approach]: [Why ruled out] (iteration N, evidence: [source])

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none (final iteration). Synthesis next.
- Focus area: synthesis should carry four active P1s and 23 P2s, verdict CONDITIONAL.
- Reason: max-iterations stop policy reached at 10 of 10.
- Rotation status: all four dimensions complete.
- Blocked/productive carry-forward: live compiled-router probes and scratch-packet reprobes stay productive for remediation verification.
- Required evidence: remediation must rerun the R1 probe, the R2 cap matrix, the dsh and Vibe `--check` and the hub-only router prompts.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
Phases 002-006 built and live-trialled the mode. Phase 007 researched graph teachings and phase 008 built five adopt-now items in the last session: a verify-cell rule (each verify must exit nonzero when its evidence bar is unmet), the finding_counts rule in deep-loop.yaml (record failed, never 0, when COUNTS/FIXED lines are missing), one shape rule replacing five branches in checkPacket (rotation requires a repeat line, list and graph must not have one), removal of the unread `--diff-read` flag, and a child-loop paragraph in loop-contract.md. The hub was bumped to 2.3.0.1. Known residual: the verify rule is guidance only, the runner cannot tell whether a verify command can fail. The playbook coverage note still says 2.3.0.0. Gates at handoff: runner tests 51/51, goal lint 47/47, parent-skill-check exit 0, four loop-mode playbook scripts exit 0.

### Bounded Context Snapshot

Populate during initialization before the first review dimension runs. Keep this pointer-based and scoped to the declared review target:

- Target pointers: files, specs, symbols, or resource-map entries under review.
- Behavior claims: acceptance criteria, public contracts, or docs to verify.
- Reuse and conventions: existing patterns that define expected implementation shape.
- Review risks and gaps: stale graph or memory caveats, missing files, and out-of-scope areas.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use this snapshot only to seed review dimensions and final traceability.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 4 | 008 REQ-001..005, 004 REQ-002, 005 REQ-001/002 proofs pass; open gaps R1/R2/R3 plus R4-P2-002 |
| `checklist_evidence` | core | pass | 4 | 008 tasks Verify lines rerun: runner 51/51, goal-lint dir 47/47, parent-skill-check exit 0; playbook bash blocks not rerun |
| `skill_agent` | overlay | pass | 5 | mode-registry loop entry matches command-metadata.json:99 and leaf-manifest.json |
| `agent_cross_runtime` | overlay | fail | 5 | dsh and Vibe prompt checks exit 1, deep-loop.md missing (R5-P1-001); claude/cursor symlinks, codex/pi/opencode in sync |
| `feature_catalog_code` | overlay | partial | 5 | loop-mode.md claims match loop.cjs:752; deep-loop.yaml missing from source table (R5-P2-002) |
| `playbook_capability` | overlay | partial | 5 | LM-001..004 bash blocks rerun, all signals match; R4-P2-003 open; LM-004 depends on R3-P2-001 (R5-P2-001) |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/skills/system-deep-loop/deep-loop/SKILL.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/deep-loop/ROUTER.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/deep-loop/README.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/deep-loop/changelog/v1.0.0.0.md | none | 0 | 0 | pending |
| .skilled/commands/deep/loop.md | none | 0 | 0 | pending |
| .skilled/commands/deep/assets/deep-loop.yaml | none | 0 | 0 | pending |
| .claude/commands/deep/loop.md | none | 0 | 0 | pending |
| .codex/prompts/deep-loop.md | none | 0 | 0 | pending |
| .cursor/commands/deep-loop.md | none | 0 | 0 | pending |
| .pi/prompts/deep-loop.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/check-contract-shape.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/single-writer-next.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/SKILL.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/ROUTER.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/README.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/mode-registry.json | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/hub-router.json | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/command-metadata.json | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/leaf-manifest.json | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/description.json | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/feature-catalog/deep-loop-mode-classification/deep-loop-mode-classification.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/changelog/v2.3.0.0.md | none | 0 | 0 | pending |
| .skilled/skills/system-deep-loop/changelog/v2.3.0.1.md | none | 0 | 0 | pending |
| .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json | none | 0 | 0 | pending |
| .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs | none | 0 | 0 | pending |
| .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs | none | 0 | 0 | pending |
| .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md | none | 0 | 0 | pending |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 10
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=2026-12-11T05:00:06Z, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=spec_code,checklist_evidence, overlay=skill_agent,agent_cross_runtime,feature_catalog_code,playbook_capability
- Started: 2026-12-11T05:00:06Z
- Stop policy: max-iterations
<!-- MACHINE-OWNED: END -->

---

