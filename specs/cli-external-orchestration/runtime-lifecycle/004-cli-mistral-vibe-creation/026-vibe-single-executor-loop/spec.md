---
title: "Feature Specification: Phase 26: vibe-single-executor-loop"
description: "A deep-loop run with one cli-mistral-vibe executor exits 2 before dispatch, so Vibe can review or research only as a fan-out lineage. This phase gives the single-executor branch a working dispatch through dispatch-iteration.cjs."
trigger_phrases:
  - "vibe single executor loop"
  - "phase 26 vibe single executor loop"
  - "single executor cli-mistral-vibe"
  - "refuse-single-vibe removal"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 26: vibe-single-executor-loop

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/672-vibe-single-executor-loop` |
| **Parent Spec** | ../spec.md |
| **Phase** | 26 of 26 |
| **Predecessor** | 025-vibe-3-2-1-repin |
| **Successor** | None |
| **Handoff Criteria** | `dispatch-iteration.cjs --executor cli-mistral-vibe` runs one iteration through the shared Vibe builder, both workflow YAMLs call it, the runtime suite passes and `validate.sh --strict` on this folder prints `RESULT: PASSED` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 26** of the cli-mistral-vibe packet. Phase 009 added the `cli-mistral-vibe` executor kind and refused it in a single-executor run, following the harness precedent of that time. Its `goal.md` names that decision as the amendment point if single-executor Vibe runs are wanted. The operator asked for that path on 2026-12-10, to run one re-review iteration on DeepSeek Flash max.

**Scope Boundary**: the single-executor branch of `/deep:review` and `/deep:research`, the dispatcher behind it and the docs that state the refusal. The fan-out Vibe lineage, the Vibe builder's command shape and the `:confirm` YAML gap stay as they are.

**Dependencies**:
- `buildVibeLineageCommand` and `validateVibeCompletion` in `fanout-run.cjs`, unchanged
- `runAuditedExecutorCommand` with `dispatchEnv` and `completionCheck`, unchanged

**Deliverables**:
- A `cli-mistral-vibe` case in `dispatch-iteration.cjs`
- Both workflow YAML branches calling it, with the refusal step removed
- Tests and docs that match
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A `/deep:review` or `/deep:research` run with one `cli-mistral-vibe` executor exits 2 at the dispatch step, so an operator who wants every iteration on Vibe's DeepSeek Flash max route has to fan out two lineages or pick another CLI. `dispatch-iteration.cjs` does not list the kind at all, so the refusal has no working path behind it.

### Purpose
One iteration of either loop runs on Vibe through the same builder, home isolation and completion check the fan-out lineage uses.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs refuse-single-vibe; echo "exit=$?"
cli-mistral-vibe runs only as a fan-out lineage; rerun with --count=2 or a second --executor group, or choose another executor kind
exit=2
$ node .skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs --executor cli-mistral-vibe 2>&1 | tail -1
unknown executor kind 'cli-mistral-vibe'. Supported kinds: native, cli-codex, cli-claude-code, cli-opencode, cli-cursor, cli-devin, cli-pi, cli-deepseek-harness
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add a `cli-mistral-vibe` case to `dispatch-iteration.cjs` that builds the command with `buildLineageCommand`, runs it from the artifact folder, judges it with `validateVibeCompletion` and removes the run's home afterwards.
- Accept `--spec-folder` for `cli-mistral-vibe`, so the session-start hook names the packet.
- Replace the `refuse-single-vibe` step in both workflow YAMLs with the dispatcher call, and remove the subcommand.
- Update the tests and the docs that state the refusal.

### Out of Scope
- The `:confirm` workflow assets - their executor gap is its own packet, as phase 018 of the harness packet recorded.
- The Vibe builder's flags, roster and hook rendering - the fan-out path already proves them, and both paths share them.
- Making Vibe a default route - the cli-mistral-vibe skill forbids it.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs` | Modify | Adds the kind, the handler and the `--spec-folder` rule |
| `.skilled/commands/deep/assets/deep-review.yaml` | Modify | Branch calls the dispatcher |
| `.skilled/commands/deep/assets/deep-research.yaml` | Modify | Branch calls the dispatcher |
| `.skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs` | Modify | Removes `refuse-single-vibe` |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/*.vitest.ts` | Modify | Dispatcher, branch-contract and workflow-steps cells |
| Vibe skill, deep-loop references, catalogs and READMEs | Modify | Drop the fan-out-only wording |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `dispatch-iteration.cjs --executor cli-mistral-vibe` with the required flags and `--spec-folder` builds its command through `buildLineageCommand`, so the version pin, the two-alias roster and the hook rendering fail closed exactly as in fan-out |
| REQ-002 | The run starts in the artifact folder, its home, prompt file and export stay outside the committed tree after the run, and the child gets `AI_SESSION_CHILD=1`, `SYSTEM_SPEC_GATE_DISABLED=1`, `SPECKIT_DIST_AUTO_REBUILD=0` and an absolute `VIBE_SPEC_FOLDER` |
| REQ-003 | A clean exit counts as success only when `export.json` records exit 0 and `finished` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Both workflow YAML branches call the dispatcher, and no live file names `refuse-single-vibe` |
| REQ-005 | The runtime suite passes, with cells for the new case, and the compiled contracts match the edited sources |
| REQ-006 | The docs that said a single Vibe run is refused say it runs through `dispatch-iteration.cjs` |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: A stubbed `vibe` binary run through `dispatch-iteration.cjs --executor cli-mistral-vibe` exits 0 when its `export.json` says `finished`, exits non-zero when it does not, and leaves no `vibe-home` behind.
- **SC-002**: One live review iteration on `deepseek-flash` writes its iteration file, delta and state record.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `vibe 3.2.1` on PATH and the Vibe sign-in key | Without them the dispatch cannot run | The builder already refuses a missing or wrong binary as a usage error, and the audit env swaps in the sign-in key |
| Risk | The run's home holds the session journal and lands in the committed review folder | Med | Remove `vibe-home`, `vibe-output` and the prompt file in a finally block, as the harness path does with its home |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: the dispatch adds one version probe, which the fan-out path already runs per lineage.

### Security
- **NFR-S01**: No key reaches a prompt, a log or the checkout. The key rides the audited env only.

### Reliability
- **NFR-R01**: The child timeout stays 30 s under the step timeout, so the cleanup runs before an outer kill.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no `--spec-folder` exits 64 with the usage line before any child starts.
- Maximum input: N/A: one iteration per call, and the prompt size is the builder's.
- Failure path: a missing `vibe`, a version other than 3.2.1 or a model outside the roster exits 64 with the builder's message, and an export that is not `finished` records a dispatch failure.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | About 18 files, one handler of 60 lines, the rest tests and wording |
| Risk | 12/25 | Shared dispatcher every deep loop uses, so a broken case breaks other kinds' parsing |
| Research | 4/20 | The harness phase 018 is the pattern |
| **Total** | **26/70** | **Level 2** |

The level helper printed Level 1. This packet stays at Level 2 because it edits the dispatcher every deep loop shares and closes on a live run, the same reasons the harness phase 018 used.
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator chose the Skilled-only build on 2026-12-10 and Barter keeps Vibe removed.
<!-- /ANCHOR:questions -->

---
