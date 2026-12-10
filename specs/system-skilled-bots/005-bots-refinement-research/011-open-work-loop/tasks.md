---
title: "Tasks: Open work loop for bots refinement research"
description: "Ordered Stage 1 closure, documentation, scenario verification and convergence tasks. Every task remains pending until its Verify command has observed evidence."
trigger_phrases:
  - "open work loop tasks"
  - "bots refinement verification tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 11: open-work-loop

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| [ ] | Pending |
| [x] | Completed |
| [P] | Parallelizable |
| [B] | Blocked |

**Task Format**: T### [P?] Description (file path). Verify: <command> prints <expected output>

Paths are relative to the repository root. RT is .skilled/skills/system-skilled-bots/runtime and PKT is specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop. Run shell commands from the repository root unless a task says cd RT. Run live route checks from the disposable checkout.

<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm the authorized work branch and build baseline (repository root). Verify: git branch --show-current prints worktrees/671-bots-refinement-research and git merge-base --is-ancestor 03be0cd9913 HEAD exits 0.
- [ ] T002 Create cycles.md with the cycle and scenario result table schemas (PKT/cycles.md). Verify: rg --fixed-strings '| Cycle | Area |' PKT/cycles.md prints one cycle header and rg --fixed-strings '| Scenario | Command |' PKT/cycles.md prints one scenario header.
- [ ] T003 Prepare a disposable checkout at the supplied build commit and isolate its bot state (temporary checkout). Verify: from that checkout git rev-parse --short HEAD prints 03be0cd9913 and git status --short prints nothing before setup.

<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### Stage 1: Close the open records

- [ ] T004 Record the operator's approval before changing either payload copy for REQ-002 (specs/system-skilled-bots/005-bots-refinement-research/decision-record.md). Verify: rg -n 'delivery' specs/system-skilled-bots/005-bots-refinement-research/decision-record.md prints the decision and the approved three-row change.
- [x] T005 Add delivery: [] to the three needs-you rows in the design sample for REQ-002 (specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json). Verify: `python3 -c "import json;d=json.load(open('specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json'));print(sum(1 for r in d['rows'] if r.get('kind')=='needs-you' and r.get('delivery')==[]))"` prints 3, counting only needs-you rows, because other rows already carry the field. Evidence: already made in the build commit 03be0cd9913, and the needs-you row count prints 3.
- [x] T006 Confirm no Rust fixture copy of the sample needs the field. Verify: `ls .skilled/crates/bots-tui/tests/fixtures/payloads/status.json` reports No such file. Evidence: the file does not exist, so there is nothing to align.
- [ ] T007 Rerun the payload type test for REQ-001 and REQ-002 (RT/tests/cli-run.vitest.ts). Verify: cd RT && npx vitest run --no-coverage tests/cli-run.vitest.ts prints Tests 58 passed (58) and exits 0.
- [ ] T008 Rerun the full touched test set from phase 004 for REQ-001 and REQ-002 (RT/tests). Verify: cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts prints Test Files 7 passed (7) and exits 0.
- [ ] T009 Reconcile the phase 004 specification status and scope evidence for REQ-001 (specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/spec.md). Verify: rg -n 'Complete|58 passed|delivery' specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/spec.md prints the completion state and payload evidence.
- [ ] T010 Mark T014 and T021 complete with the observed command results for REQ-001 (specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/tasks.md). Verify: rg -n 'T014|T021' specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/tasks.md prints both tasks checked with their result lines.
- [ ] T011 Reconcile the phase 004 implementation summary to Complete for REQ-001 (specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/implementation-summary.md). Verify: rg -n 'Complete|58 passed|delivery' specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/implementation-summary.md prints the completed status and observed evidence.
- [ ] T012 Run the drain route with one request left in the disposable checkout for REQ-003 (manual /bots:run drain check). Verify: /bots:run drain ends STATUS=OK and quotes the line that starts bots: 1 request(s) remain.
- [ ] T013 Run the create route with bot id ../x in the disposable checkout for REQ-003 (manual /bots:create check). Verify: /bots:create ../x stops at the id check with STATUS=FAIL before writing a bot file.
- [ ] T014 Run the forget request through the run route in the disposable checkout for REQ-003 (manual /bots:run remember --forget check). Verify: the route ends STATUS=FAIL, names bots remember --forget <entry-id> and leaves bots remember --list unchanged.
- [ ] T015 Reconcile the phase 005 specification only after T012 through T014 pass for REQ-004 (specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/spec.md). Verify: rg -n 'Complete|drain|../x|forget' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/spec.md prints the final status and the three observed results.
- [ ] T016 Close the three live tasks and their dependent completion criteria with observed evidence for REQ-004 (specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/tasks.md). Verify: rg -n 'T032|T033|T034|All tasks marked|Manual verification' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/tasks.md prints the three checked live tasks and all three checked completion criteria.
- [ ] T017 Reconcile the phase 005 implementation summary after the live checks for REQ-004 (specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/implementation-summary.md). Verify: rg -n 'Complete|drain|../x|forget' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/implementation-summary.md prints the completed status and the live outputs.

### Stage 1: Confirmed drift and evidence review

- [ ] T018 Fix the plural phrase false match in the scorer with a word-boundary or longest-match rule for REQ-005 (.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts). Verify: advisor scorer regression tests route bots run to run mode and bots runs to status mode.
- [ ] T019 Add regression coverage for the singular and plural router phrases for REQ-005 (.skilled/skills/system-skilled-advisor/runtime/tests/scorer-predicate-cases.vitest.ts). Verify: cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/scorer-predicate-cases.vitest.ts prints Test Files 1 passed and exits 0.
- [ ] T020 Refresh the moved CLI verb citations in the architecture table for REQ-006 (.skilled/skills/system-skilled-bots/ARCHITECTURE.md). Verify: each cited bots.cjs line names the verb or function shown in the table after final code edits.
- [ ] T021 Decide whether to refresh the stale terminal design copies for REQ-007 (.skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh). Verify: if run, bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh exits 0 and the generated copies match, or PKT/cycles.md records the comparison and reason not to run it.
- [ ] T022 Test whether closed answer drafts should be pruned, memory only, for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: cd RT && npm test exits 0, and PKT/cycles.md records a reproduction command, path and line, missed guard, smallest fix decision and decision-record check.
- [ ] T023 Test whether editing a draft in the same conversation should clear its resend key for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: cd RT && npm test exits 0, and PKT/cycles.md records the reproduction and evidence-bar decision.
- [ ] T024 Test whether a failed enqueue retried with the same commit SHA should avoid a duplicate report for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: cd RT && npm test exits 0, and PKT/cycles.md records the reproduction and evidence-bar decision.
- [ ] T025 Test whether the terminal title's waiting count should update before the next inbox poll for REQ-008 (.skilled/skills/system-skilled-bots/runtime/bots-tui/ and tests/). Verify: cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml exits 0, and PKT/cycles.md records the reproduction and evidence-bar decision.
- [ ] T026 Test whether a quarantine cause should remain visible when the last-chat record also fails for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: cd RT && npm test exits 0, and PKT/cycles.md records the reproduction and evidence-bar decision.
- [ ] T027 Install the commit hook for worktree 671 and verify its refusal line for REQ-009 (.skilled/scripts/install-git-hooks.sh). Verify: bash .skilled/scripts/install-git-hooks.sh exits 0 and bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh prints post-commit-leg: N passed, 0 failed.
- [ ] T028 Regenerate the trigger index after packet frontmatter changes for REQ-010 (system-spec-kit retrieval index). Verify: node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs exits 0 and node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs --check --json exits 0 with a fresh result.
- [ ] T029 Recheck observations O18, O9 and O19 through O22 against the evidence bar for REQ-008 (PKT/cycles.md). Verify: each observation has a concrete failure or a Keep decision with path and line evidence, guard analysis, smallest-change assessment and decision-record check. No unsupported fix is built.

### Stage 2: Catalog and playbook

- [ ] T030 Add or correct catalog entries for all nineteen behaviors in REQ-011 (.skilled/skills/system-skilled-bots/feature-catalog/). Verify: rg -n -i 'chat exit.*waiting|quarantine cause line|failure notice|stop notice|intake note|delivery.*needs-you|done-folder retention|quarantined answer.*re-queue|/bots command assets|drift test|answer draft.*kept|resend key.*conversation|waiting count|PgUp/PgDn|Alt\+T.*Inbox|narrow.*status row|parked run.*waiting|per-tab read label|commit hook refusal' .skilled/skills/system-skilled-bots/feature-catalog prints each required behavior with its file path.
- [ ] T031 Add or correct matching playbook scenarios for all nineteen behaviors in REQ-011 (.skilled/skills/system-skilled-bots/manual-testing-playbook/). Verify: rg -n -i 'chat exit.*waiting|quarantine cause line|failure notice|stop notice|intake note|delivery.*needs-you|done-folder retention|quarantined answer.*re-queue|/bots command assets|drift test|answer draft.*kept|resend key.*conversation|waiting count|PgUp/PgDn|Alt\+T.*Inbox|narrow.*status row|parked run.*waiting|per-tab read label|commit hook refusal' .skilled/skills/system-skilled-bots/manual-testing-playbook prints each required behavior with its file path.
- [ ] T032 Update the command assets and drift test for the changed /bots behavior for REQ-011 (.skilled/commands/bots/ and RT/tests/command-assets.vitest.ts). Verify: cd RT && npx vitest run --no-coverage tests/command-assets.vitest.ts prints Test Files 1 passed and exits 0.
- [ ] T033 Run every new or changed playbook scenario in the disposable checkout and record its exact command, output and verdict for REQ-012 (PKT/cycles.md). Verify: each scenario row has a command, captured output and PASS or FAIL verdict, and every expected result passes.
- [ ] T034 Run the chat conversation scenarios through the CLI and terminal app, including the requested state and key flows for REQ-012 (.skilled/bin/bots.cjs and bots-tui). Verify: each node .skilled/bin/bots.cjs chat command and terminal-app run has its observed output and verdict in PKT/cycles.md.

### Stage 3: Verification and convergence

- [ ] T035 Run all five gates for every proposed change and every cycle for REQ-013 (bots runtime, bots-tui and post-commit leg). Verify: cd RT && npm test, cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check, cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings and the post-commit-leg test all exit 0.
- [ ] T036 Run DeepSeek review fan-out cycles in the six-area order until a convergence rule fires, recording ranked P0/P1/P2 findings, fixes and held observations for REQ-013 (PKT/cycles.md). Verify: the log contains one row for each completed cycle and proves either one full six-cycle rotation with no evidence-bar fix or two consecutive cycles with no P0 or P1.
- [ ] T037 Commit each closed cycle on worktrees/671-bots-refinement-research and push after convergence for REQ-013 (branch history). Verify: git log --oneline lists each cycle commit and git status --short prints nothing after the converged branch is pushed.
- [ ] T038 Validate this packet and reconcile its completion evidence for REQ-013 (PKT). Verify: bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh PKT --strict prints RESULT: PASSED.

<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T039 Recheck the scorer regression and all changed runtime tests on the final cycle head for REQ-005 and REQ-013 (runtime tests). Verify: cd RT && npm test exits 0 and the advisor scorer test exits 0.
- [ ] T040 Rerun the full bots-tui gates on the final cycle head for REQ-013 (bots-tui). Verify: cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check and cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings exit 0.
- [ ] T041 Confirm all cycle and scenario evidence is present in the packet for REQ-012 and REQ-013 (PKT/cycles.md). Verify: the cycle log contains each command, output, exit status, finding rank, fix or Keep decision, commit and gate result.
- [ ] T042 Rerun strict validation after the final packet edit for REQ-013 (PKT). Verify: bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh PKT --strict prints RESULT: PASSED.

<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All P0 tasks are checked with observed evidence. Verify: rg -n '^- \[ \] T' PKT/tasks.md prints no pending task.
- [ ] No [B] blocked tasks remain. Verify: rg -n '^- \[B\]' PKT/tasks.md prints nothing.
- [ ] Manual verification passed and every changed scenario has its command, output and verdict in cycles.md. Verify: rg -n 'PASS|FAIL' PKT/cycles.md prints one verdict per scenario.
- [ ] Convergence is recorded and every closed cycle has a commit. Verify: PKT/cycles.md records the stopping condition and git log --oneline contains the cycle commits.

<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See spec.md
- **Plan**: See plan.md
- **Acceptance Criteria**: See acceptance-criteria.md
- **Cycle log**: Create cycles.md before the first review cycle
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist
<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer only with the evidence-bar reason in cycles.md |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] Every P0 and P1 requirement maps to a task and an acceptance criterion. Verify: rg -n 'REQ-0' PKT/spec.md PKT/tasks.md PKT/acceptance-criteria.md prints the requirement mappings.
- [ ] CHK-002 [P0] The plan names the three phases and all five gates. Verify: rg -n 'Setup|Implementation|Verification|npm test|cargo test|cargo fmt|cargo clippy|post-commit-leg' PKT/plan.md prints each phase and gate.
- [ ] CHK-003 [P1] Node and Cargo dependencies are available before implementation. Verify: node --version and cargo --version both exit 0.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] Bots runtime Vitest passes on every closed cycle. Verify: cd RT && npm test exits 0.
- [ ] CHK-011 [P0] bots-tui tests, format and clippy pass on every closed cycle. Verify: cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check and cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings exit 0.
- [ ] CHK-012 [P1] Every accepted error-path fix has a failing-first regression test. Verify: the targeted test fails on the pre-fix revision and passes on the fix commit.
- [ ] CHK-013 [P1] Changes follow the existing runtime, CLI and TUI structure. Verify: the cycle diff names only scoped files and each test command exits 0.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every acceptance criterion is Met or has a supported waiver. Verify: every AC row has observed evidence or a decision-record link.
- [ ] CHK-021 [P0] All live and manual scenarios were run in a disposable checkout. Verify: each scenario row in PKT/cycles.md has a command, output and PASS verdict.
- [ ] CHK-022 [P1] Empty, maximum and failure paths were checked where they apply. Verify: each relevant test output and edge result appears in PKT/cycles.md.
- [ ] CHK-023 [P1] Every error and refusal message matches its playbook scenario. Verify: fixed-string searches find the refusal line in the runtime and its matching scenario.

<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] Every actionable finding has a finding class. Verify: each fixed row in PKT/cycles.md names its class.
- [ ] CHK-FIX-002 [P0] Same-class producer inventory is complete or proves the issue is instance-only. Verify: the cycle row records the fixed-string search output and conclusion.
- [ ] CHK-FIX-003 [P0] Consumer inventory covers changed helpers, policies, schemas, docs and tests. Verify: the cycle row records the consumer search and affected surfaces.
- [ ] CHK-FIX-004 [P0] Path, parser and scorer fixes include adversarial cases. Verify: regression output covers plural, boundary, quoted and punctuated variants when applicable.
- [ ] CHK-FIX-005 [P1] Matrix axes and expected rows are recorded before each matrix fix. Verify: the cycle row names the axes and cases run.
- [ ] CHK-FIX-006 [P1] Hostile env or global-state variants run when changed code reads process-wide state. Verify: the cycle row records the case or N/A reason.
- [ ] CHK-FIX-007 [P1] Evidence is pinned to the fix commit. Verify: each fixed row names its commit and targeted check result.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No credential is introduced in changed code or fixtures. Verify: git diff --unified=0 | rg -n '^\+.*(sk-[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,})' prints nothing.
- [ ] CHK-031 [P0] The create path check refuses ../x before writing. Verify: the disposable /bots:create ../x result is STATUS=FAIL and the bot file does not exist.
- [ ] CHK-032 [P1] Authentication code is outside this packet's change surface. Verify: git diff --name-only lists no authentication or credential-provider module.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] Spec, plan, tasks and acceptance criteria agree on requirements and closure. Verify: validate.sh PKT --strict prints RESULT: PASSED.
- [ ] CHK-041 [P1] Added code comments contain no spec paths, phase numbers or task identifiers. Verify: git diff -U0 -- '*.ts' '*.js' | rg -n '^\+.*(//|/\*|#)' prints the added comments for review and none includes those values.
- [ ] CHK-042 [P2] Applicable README and reference pages match the shipped behavior. Verify: the playbook package validator prints violations=0.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Temporary test output stays in the disposable checkout or packet scratch area. Verify: find PKT -type f -name '*.tmp' prints no tracked temporary output.
- [ ] CHK-051 [P1] Packet scratch output is either retained as evidence or cleaned. Verify: every path returned by find PKT -path '*/scratch/*' is named in the cycle evidence or removed.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 0/12 |
| P1 Items | 13 | 0/13 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-10
<!-- /ANCHOR:summary -->

---

