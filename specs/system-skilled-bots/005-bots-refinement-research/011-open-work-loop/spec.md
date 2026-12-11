---
title: "Feature Specification: Open work loop for bots refinement research"
description: "Level 2 plan to close the open work left by the bots refinement build, align its playbook and feature catalog with shipped behavior, then test and refine in evidence-gated cycles until convergence."
trigger_phrases:
  - "bots refinement open work loop"
  - "close bots refinement open work"
  - "bots refinement convergence"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 11: open-work-loop

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 11 of 11 |
| **Predecessor** | 010-terminal-polish |
| **Successor** | None |
| **Handoff Criteria** | Stage 1 records and live checks have evidence, the playbook and catalog match the build, changed scenarios pass, and the cycle log proves a convergence condition. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This phase closes the remaining work from the bots refinement build, reconciles the affected packet records, updates the manual testing playbook and feature catalog, runs the changed scenarios in a disposable checkout, then repeats focused review and verification until a stated convergence condition is met.

**Scope Boundary**: Work is limited to the open items and behavior list in this packet. A proposed fix for an accepted limitation is built only when it passes the evidence bar.

**Dependencies**:
- The refinement build commit is `03be0cd9913` on `worktrees/671-bots-refinement-research`.
- The records in `004-notices-status-retention` and `005-command-assets-drift-test` are reconciled from observed test and live-check results.
- Live checks and manual scenarios run in a disposable checkout with isolated bot state.

**Deliverables**:
- Completed evidence-backed records for the two affected build phases and the approval record for the payload sample.
- The scorer and architecture reference fixes that pass their regression checks, plus a recorded decision on the terminal design copies.
- Feature catalog entries and playbook scenarios for every listed behavior, with command, output and verdict recorded for each run.
- A `cycles.md` log with one row per completed refinement cycle and the final convergence evidence.
<!-- /ANCHOR:phase-context -->

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots refinement build is present, but several packet records still show open work, three live `/bots` checks have not been run, and the router scorer and architecture verb table have known drift. The feature catalog and manual testing playbook also omit changed behavior, while several memory and observation issues remain accepted limitations without evidence that justifies a fix.

### Purpose
Close the listed work with observed evidence, keep the manuals aligned with the build and continue six-area reviews until the loop meets one of its convergence conditions.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```
N/A: This authoring turn is planning-only and did not run a bots command. The supplied task reports that the phase 004 payload test passes 58 of 58 and that three needs-you rows in the frozen status sample need delivery: []. Stage 1 must capture the test output before reconciling records.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Reconcile the phase 004 and phase 005 records after their named checks pass, and record the approved payload sample change in the parent decision record.
- Run the three live `/bots` checks in a disposable checkout, fix the confirmed scorer and architecture drift and decide whether to refresh the terminal design copies.
- Recheck accepted limitations and dropped observations against the evidence bar before building any fix.
- Update the feature catalog and manual testing playbook for all nineteen behaviors listed in REQ-011.
- Run every changed playbook scenario and the chat scenarios through the CLI and terminal app, then refine in six review areas until convergence.

### Out of Scope
- Fixing accepted limitations that do not pass the evidence bar. Record why each stays open.
- New abstractions, options, layers or dependencies without a concrete failure that needs them.
- Unrelated bots features, real user state, real credentials and live network services.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/{spec.md,tasks.md,implementation-summary.md}` | Modify | Close the payload sample tasks with the observed test output |
| `specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/{spec.md,tasks.md,implementation-summary.md}` | Modify | Reconcile the three live checks and their dependent completion criteria |
| `specs/system-skilled-bots/005-bots-refinement-research/decision-record.md` | Modify | Record approval to add `"delivery": []` to the three needs-you sample rows |
| `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json` | Modify | Add the approved delivery field to the three needs-you rows |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts` | Modify | Match the bots run phrase at a word boundary so plural runs route to status |
| `.skilled/skills/system-skilled-advisor/runtime/tests/scorer-predicate-cases.vitest.ts` | Modify | Add the scorer regression cases |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modify | Refresh verb table citations to current CLI lines |
| `.skilled/skills/system-skilled-bots/runtime/lib/` and `.skilled/skills/system-skilled-bots/runtime/tests/` | Modify | Make only evidence-backed runtime fixes with failing-first tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/` | Modify | Make only evidence-backed terminal fixes and refresh copies when justified |
| `.skilled/skills/system-skilled-bots/feature-catalog/` | Modify | Add or correct catalog entries for changed behavior |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | Add or correct scenarios and record their observed outcomes |
| `.skilled/commands/bots/` and `.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts` | Modify | Align command assets and run the drift test |
| `.skilled/scripts/install-git-hooks.sh` | Run | Install the commit hook for the target worktree and verify its refusal line |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` | Generate | Refresh the trigger index after packet frontmatter changes |
| `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md` | Create | Record cycle area, review results, evidence decisions, fixes, commits and gates |
<!-- /ANCHOR:scope -->

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | In `004-notices-status-retention`, the payload test prints `Tests  58 passed (58)`. `spec.md`, `tasks.md` and `implementation-summary.md` agree on Complete, and T014 and T021 carry the observed evidence. |
| REQ-002 | The parent decision record carries the operator's approval of the status sample edit. The design sample contains `"delivery": []` on all three needs-you rows, which the build commit already made, and the phase 004 payload tests pass. No Rust fixture copy of the sample exists, so there is no second copy to align. |
| REQ-003 | In a disposable checkout, the drain that leaves one request ends `STATUS=OK`, `/bots:create ../x` stops at the id check before writing, and the forget request is refused with the CLI remedy. |
| REQ-004 | After REQ-003, the phase 005 record agrees with the three observed live results, and its three live tasks plus three dependent completion criteria are closed with evidence. |
| REQ-005 | The scorer routes `bots run` to run mode and `bots runs` to status mode, with passing regression cases for both phrases. |
| REQ-006 | Every cited verb row in `ARCHITECTURE.md` points to a current line in `.skilled/bin/bots.cjs`, verified after the final code edits. |
| REQ-007 | The terminal design-copy decision is recorded. If `design/write-frames.sh` runs, the generated copies match the approved frames and its checks pass. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-008 | The answer-draft pruning, resend-key scope, duplicate enqueue, waiting-count and hidden quarantine-cause items, plus O18, O9 and O19 through O22, each have an evidence-bar decision. Only items passing the bar may be fixed. |
| REQ-009 | The worktree commit hook is installed and the hook refusal-line scenario has an observed result. |
| REQ-010 | The trigger index is regenerated after packet frontmatter changes, and its check reports fresh. |
| REQ-011 | The feature catalog and manual testing playbook each have an entry and matching scenario for every behavior listed below. |
| REQ-012 | Every new or changed playbook scenario is run for real. Chat conversations are run through `node .skilled/bin/bots.cjs chat` and the terminal app. Each scenario record contains its command, observed output and verdict. |
| REQ-013 | Each cycle reviews one area in the six-area rotation, records ranked P0/P1/P2 findings and fixes only evidence-backed findings. The five gates pass for every closed cycle, each cycle is committed on the named branch and the branch is pushed only after convergence. |

### Behaviors to document

- Chat exit leaves the run waiting.
- The quarantine cause line appears.
- Failure notices are shown.
- The stop notice is shown.
- An intake note is recorded.
- Status needs-you rows include delivery.
- The done-folder retention bound is documented.
- A quarantined answer can be re-queued.
- `/bots` command assets match the shipped behavior.
- The `/bots` command asset drift test covers those assets.
- An answer draft is kept.
- The resend key is scoped to its conversation.
- The terminal waiting count updates.
- PgUp and PgDn work while typing.
- Alt+T opens Inbox.
- The narrow status row remains readable.
- A parked run appears as waiting.
- The read label is per tab.
- The commit hook refusal line is documented.

### Loop Rules

- Use GPT Luna at max effort on the fast tier through `cli-codex` by default. Use DeepSeek Flash at max effort through `cli-mistral-vibe` (alias `deepseek-flash`) or `cli-opencode` on the OpenCode Go provider when the orchestrator judges it a better fit, including the required wide review fan-out. Use Opus at medium effort only for a UI task after GPT Luna and DeepSeek each get it wrong twice. Record every switch away from the default with its reason.
- The main session verifies every worker result by checking its export or exit status, reviewing the diff, rerunning tests, checking comment hygiene and running strict validation.
- Run these gates for each change: bots runtime Vitest, bots-tui Cargo tests, `cargo fmt --check`, clean `cargo clippy` and the post-commit-leg test.
- Never put a spec path, phase number or identifier in a code comment.
- A fix passes the evidence bar only with a concrete failure, path and line evidence, an explanation of why the existing guard misses it, the smallest change and a check against the decision records. Anything short of that is recorded as an observation.
- Rotate through runtime logic and CLI commands, docs and guides, slash commands and assets, CLI UX, tests, then terminal app UI and UX.
- Stop after one full six-cycle rotation with no fix passing the evidence bar, or after two consecutive cycles find no P0 or P1.
- Commit each closed cycle on `worktrees/671-bots-refinement-research`. Push once the loop converges.
<!-- /ANCHOR:requirements -->

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Both prior phase packets have accurate completion metadata, and the payload decision and all three live-check outputs are recorded in their owning documents.
- **SC-002**: The scorer distinguishes `bots run` from `bots runs`, and the architecture table has no stale CLI citations.
- **SC-003**: The catalog and playbook cover every behavior in REQ-011, and every changed scenario has a recorded command, output and verdict.
- **SC-004**: The cycle log shows the six areas in order until either convergence condition is met, all required gates pass for closed cycles, each closed cycle has a commit and the converged branch is pushed.
<!-- /ANCHOR:success-criteria -->

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | CLI executor routes, Node.js with Vitest and the Rust toolchain | An unavailable route or tool leaves a review or gate unverified | Record the unavailable surface and stop closure until the required route or tool is available |
| Dependency | A disposable checkout and isolated bot state | Without isolation a live check could touch the operator's worktree or state | Run all live commands from the disposable checkout and capture its root before testing |
| Risk | A proposed fix treats a symptom without evidence or changes a settled decision | It can create behavior outside the build's intent | Require the full evidence bar and check the existing decision records before the fix |
| Risk | The design-copy script rewrites more than the stale copies | Unrelated frame changes could enter the packet | Read the script, compare its outputs and review the diff before accepting its results |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A. This loop has no service latency or throughput target. Review and test cycles stop at the stated convergence condition.
- **NFR-P02**: N/A. This loop does not add a runtime service or background worker.

### Security
- **NFR-S01**: All live `/bots` checks use a disposable checkout with a state root isolated from the operator's working state.
- **NFR-S02**: No scenario uses a real credential or writes to the operator's personal bot state.

### Reliability
- **NFR-R01**: Every closed cycle records exit status and output for all five required gates.
- **NFR-R02**: A failing gate keeps the cycle open until repaired or reverted and verified again.

<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: A cycle with no P0 or P1 finding records zero findings and still runs its gates.
- Maximum input: Findings that cannot be fixed in the current cycle stay held with their evidence and priority in `cycles.md`.
- Failure path: If a review route or required gate is unavailable or fails, record the command and output, leave the cycle open and do not commit it as closed.

<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 15/25 | Runtime, CLI, documentation, tests and terminal UI across one coordinated loop |
| Risk | 10/25 | Shared behavior changes are bounded by disposable checks and required gates |
| Research | 12/20 | Every candidate fix needs a review pass and a concrete evidence record |
| **Total** | **37/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The stated evidence bar decides whether accepted limitations become fixes. The design-copy task records a reason if the script is not run.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See the verification sections in `tasks.md`

