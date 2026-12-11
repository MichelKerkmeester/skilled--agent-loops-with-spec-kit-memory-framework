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

### Open items 1 to 15

Each item from the operator's open work list, the tasks that closed it and its outcome.

| Item | Open work | Tasks | Outcome |
|------|-----------|-------|---------|
| 1 | Phase 004 records predate the payload update | T007 to T011 | Closed: phase 004 reads Complete, 0 unchecked |
| 2 | Phase 005 Complete with 6 items unchecked | T015 to T017 | Closed: phase 005 reads Complete, 0 unchecked |
| 3 | Sample-file approval missing from the decision record | T004 | Closed: recorded as Q010 in the parent decision record |
| 4 | Three live /bots checks | T012 to T014 | Closed: drain, create ../x and forget all ran with recorded results |
| 5 | bots runs reaches the run mode | T018, T019, T039 | Closed: router fix plus canaries and runtime/tests/hub-routing.vitest.ts |
| 6 | Stale ARCHITECTURE.md line numbers | T020 | Closed: citations fixed in stage 1 and cycle 02, remapped again at closeout |
| 7 | Packet 003 design copies stale | T021 | Closed: write-frames.sh ran and refreshed both copies |
| 8 | Closed answer drafts never pruned | T022 | Kept: no user failure, phase 006 accepts it |
| 9 | Resend key kept after a same-conversation edit | T023 | Kept: Enter sends the visible draft, phase 006 accepts it |
| 10 | Retried enqueue with the same commit reports duplicate | T024 | Kept: phase 007 retains the at-most-once marker |
| 11 | Terminal title waiting count lags | T025 | Kept: phase 009 accepts the lag until the next poll |
| 12 | Quarantine cause hidden behind a last-chat warning | T026 | Closed: cli_line prefers the quarantine line, with two tests |
| 13 | Commit hook does not fire in worktree 671 | T027 | Closed: hooks already fire through the global hook folder; install-git-hooks.sh is not run because it would repoint every repository |
| 14 | Trigger index stale | T028 | Closed: regenerated, --check exits 0 on the final head |
| 15 | Observations O18, O9 and O19 to O22 | T029 | Kept: each stays an observation with path and line evidence |

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm the authorized work branch and build baseline (repository root). Verify: git branch --show-current prints worktrees/671-bots-refinement-research and git rev-parse --short HEAD prints 42b16582e5b. Evidence: the branch was worktrees/671-bots-refinement-research and the baseline commit was 42b16582e5b.
- [x] T002 Create cycles.md with the cycle and scenario result table schemas (PKT/cycles.md). Verify: rg --fixed-strings '| Cycle | Area |' PKT/cycles.md prints one cycle header and rg --fixed-strings '| Scenario | Command |' PKT/cycles.md prints one scenario header. Evidence: cycles.md contains both tables.
- [x] T003 Prepare a disposable checkout at the supplied build commit and isolate its bot state (temporary checkout). Verify: from that checkout git rev-parse --short HEAD prints 42b16582e5b and git status --short prints nothing before setup. Evidence: a disposable clone was prepared from 42b16582e5b, SKILLED_BOTS_STATE_ROOT pointed inside it and node_modules was linked.

<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### Stage 1: Close the open records

- [x] T004 Record the operator's approval before changing either payload copy for REQ-002 (specs/system-skilled-bots/005-bots-refinement-research/decision-record.md). Verify: rg -n 'delivery' specs/system-skilled-bots/005-bots-refinement-research/decision-record.md prints the decision and the approved three-row change. Evidence: Q010 in the parent decision record answers “Update the sample (Recommended)”.
- [x] T005 Add delivery: [] to the three needs-you rows in the design sample for REQ-002 (specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json). Verify: `python3 -c "print(sum(1 for r in __import__('json').load(open('specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json'))['rows'] if r.get('kind')=='needs-you' and r.get('delivery')==[]))"` prints 3, counting only needs-you rows, because other rows already carry the field. Evidence: already made in the build commit 03be0cd9913, and the needs-you row count prints 3.
- [x] T006 Confirm no Rust fixture copy of the sample needs the field. Verify: `ls .skilled/crates/bots-tui/tests/fixtures/payloads/status.json` reports No such file. Evidence: the file does not exist, so there is nothing to align.
- [x] T007 Rerun the payload type test for REQ-001 and REQ-002 (RT/tests/cli-run.vitest.ts). Verify: cd RT && npx vitest run --no-coverage tests/cli-run.vitest.ts prints Tests 58 passed (58) and exits 0. Evidence: tests/cli-run.vitest.ts printed Tests 58 passed (58).
- [x] T008 Rerun the phase 004 test set for REQ-001 and REQ-002 (RT/tests). Verify: the recorded phase 004 run prints Test Files 8 passed (8) and Tests 274 passed (274), and exits 0. Evidence: the orchestrator reported eight phase 004 test files and 274 passed (274).
- [x] T009 Reconcile the phase 004 specification status and scope evidence for REQ-001 (specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/spec.md). Verify: rg -n 'Complete|58 passed|delivery' specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/spec.md prints the completion state and payload evidence. Evidence: phase 004 spec.md is Complete and records the payload evidence.
- [x] T010 Mark T014 and T021 complete with the observed command results for REQ-001 (specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/tasks.md). Verify: rg -n 'T014|T021' specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/tasks.md prints both tasks checked with their result lines. Evidence: T014 and T021 are checked, and phase 004 tasks.md has 0 unchecked boxes.
- [x] T011 Reconcile the phase 004 implementation summary to Complete for REQ-001 (specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/implementation-summary.md). Verify: rg -n 'Complete|58 passed|delivery' specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/implementation-summary.md prints the completed status and observed evidence. Evidence: phase 004 implementation-summary.md says Complete and records 58 passed (58) plus the delivery result.
- [x] T012 Run the drain route with one request left in the disposable checkout for REQ-003 (manual /bots:run drain check). Verify: /bots:run drain ends STATUS=OK and quotes the line that starts bots: 1 request(s) remain. Evidence: /bots:run drain ended STATUS=OK. The CLI exited 1 and stderr contained “bots: 1 request(s) remain in the watched folder for the next pass”.
- [x] T013 Run the create route with bot id ../x in the disposable checkout for REQ-003 (manual /bots:create check). Verify: /bots:create ../x stops at the id check with STATUS=FAIL before writing a bot file. Evidence: /bots:create ../x ended STATUS=FAIL ERROR="Invalid bot id: ../x". Git status was clean and no bots/ directory was created.
- [x] T014 Run the forget request through the run route in the disposable checkout for REQ-003 (manual /bots:run remember --forget check). Verify: the route ends STATUS=FAIL, names bots remember --forget <entry-id> and leaves bots remember --list unchanged. Evidence: the route ended STATUS=FAIL and named bots remember --forget <entry-id>. The before and after bots remember --list outputs were unchanged.
- [x] T015 Reconcile the phase 005 specification only after T012 through T014 pass for REQ-004 (specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/spec.md). Verify: rg -n 'Complete|drain|../x|forget' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/spec.md prints the final status and the three observed results. Evidence: phase 005 spec.md says Complete and its drain, create and forget requirements have passing route evidence.
- [x] T016 Close the three live tasks and their dependent completion criteria with observed evidence for REQ-004 (specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/tasks.md). Verify: rg -n 'T032|T033|T034|All tasks marked|Manual verification' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/tasks.md prints the three checked live tasks and all three checked completion criteria. Evidence: T032, T033 and T034 and the three dependent completion criteria are checked.
- [x] T017 Reconcile the phase 005 implementation summary after the live checks for REQ-004 (specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/implementation-summary.md). Verify: rg -n 'Complete|drain|../x|forget' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/implementation-summary.md prints the completed status and the live outputs. Evidence: the summary says Complete and records the live checks as passed, not blocked.

### Stage 1: Confirmed drift and evidence review

- [x] T018 Fix the plural phrase false match in the compiled bots router for REQ-005 (.skilled/skills/system-skilled-bots/hub-router.json). Verify: the run-mode signal treats bots run as a whole-word match and the status mode matches bots runs. Evidence: the compiled router uses containsSignal substring matching. The data-only fix changed the run signal to “~bots run” and added “bots runs” to status mode.
- [x] T019 Add regression canaries for the singular and plural router phrases for REQ-005 (.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json). Verify: replay routes bots runs to skilled-bot-status and bots run my-bot to skilled-bot-execution. Evidence: status-plural-bots-runs and run-singular-bots-run-named canaries were added. Replay misses fell from 4, including the new canary, to 3, all pre-existing misses.
- [x] T020 Refresh the moved CLI verb citations in the architecture table for REQ-006 (.skilled/skills/system-skilled-bots/ARCHITECTURE.md). Verify: each cited bots.cjs line names the verb or function shown in the table after final code edits. Evidence: a spot check of five citations landed on the named function. Other ARCHITECTURE.md sections still contain stale bots.cjs lines and were logged for the docs cycle.
- [x] T021 Decide whether to refresh the stale terminal design copies for REQ-007 (.skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh). Verify: if run, bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh exits 0 and the generated copies match, or PKT/cycles.md records the comparison and reason not to run it. Evidence: write-frames.sh ran and copied current frames into the two packet 003 design copies at 003-terminal-screen/001-ux-and-component-map/design/mockups.md and 010-conversations/001-chat-ux-and-pane-map/design/mockups.md. Crate design docs were unchanged.
- [x] T022 Assess whether closed answer drafts should be pruned, memory only, for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: PKT/scratch/stage1-assessment.md records a KEEP decision with the evidence-bar reason. Evidence: KEEP because no concrete user failure was shown and phase 006 explicitly leaves drafts unpruned.
- [x] T023 Assess whether editing a draft in the same conversation should clear its resend key for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: PKT/scratch/stage1-assessment.md records a KEEP decision with the evidence-bar reason. Evidence: KEEP because Enter sends the visible draft and phase 006 accepts the cue while composing.
- [x] T024 Assess whether a failed enqueue retried with the same commit SHA should avoid a duplicate report for REQ-008 (.skilled/skills/system-skilled-bots/runtime/lib/ and runtime/tests/). Verify: PKT/scratch/stage1-assessment.md records a KEEP decision with the evidence-bar reason. Evidence: KEEP because phase 007 explicitly retains the at-most-once marker behavior.
- [x] T025 Assess whether the terminal title's waiting count should update before the next inbox poll for REQ-008 (.skilled/skills/system-skilled-bots/runtime/bots-tui/ and tests/). Verify: PKT/scratch/stage1-assessment.md records a KEEP decision with the evidence-bar reason. Evidence: KEEP because phase 009 accepts the count lag until the next poll.
- [x] T026 Prefer the quarantine cause when the last-chat record also fails for REQ-008 (.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs). Verify: the two cli_line cases pass, the full bots-tui suite has 0 failures, fmt passes and clippy is clean. Evidence: cli_line now prefers a “bots:” line containing “ quarantined: ” and otherwise keeps the first “bots:” line. Tests quarantine_line_is_preferred_over_last_chat_warning and warning_is_kept_when_no_quarantine_line_exists passed. Two full suite reruns had 0 failures, fmt and clippy were clean. One earlier full run had a single non-repeating failure, recorded as a flaky test observation for the tests cycle.
- [x] T027 Confirm the existing commit hook path for worktree 671 without repointing the global hook directory for REQ-009 (.skilled/scripts/install-git-hooks.sh). Verify: the existing global core.hooksPath reaches the primary checkout hooks and post-commit-leg.test.sh prints 34 passed, 0 failed. Evidence: hooks already fire through ~/.config/git/hooks, which links to the primary checkout's hooks. Running install-git-hooks.sh here would repoint the global folder for every repository and break when this worktree is removed. The new post-commit reaches the live path when the branch merges, and post-commit-leg.test.sh printed 34 passed.
- [x] T028 Regenerate the trigger index after packet frontmatter changes for REQ-010 (system-spec-kit retrieval index). Verify: node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs exits 0 and node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs --check --json exits 0 with a fresh result. Evidence: generate-trigger-index.mjs regenerated the index and --check --json exited 0.
- [x] T029 Recheck observations O18, O9 and O19 through O22 against the evidence bar for REQ-008 (PKT/scratch/stage1-assessment.md). Verify: each observation has a concrete failure or a Keep decision with path and line evidence, guard analysis, smallest-change assessment and decision-record check. No unsupported fix is built. Evidence: O18, O9 and O19 through O22 are KEEP in the assessment with path and line evidence and reasons tied to accepted decisions or no demonstrated failure.

### Stage 2: Catalog and playbook

- [x] T030 Add or correct catalog entries for all nineteen behaviors in REQ-011 (.skilled/skills/system-skilled-bots/feature-catalog/). Verify: rg -n -i 'chat exit.*waiting|quarantine cause line|failure notice|stop notice|intake note|delivery.*needs-you|done-folder retention|quarantined answer.*re-queue|/bots command assets|drift test|answer draft.*kept|resend key.*conversation|waiting count|PgUp/PgDn|Alt\+T.*Inbox|narrow.*status row|parked run.*waiting|per-tab read label|commit hook refusal' .skilled/skills/system-skilled-bots/feature-catalog prints each required behavior with its file path. Evidence: catalog entries corrected or added per scratch/stage2-mapping.md (19 behavior rows). validate_catalog_package.py --package system-skilled-bots --strict exited 0.
- [x] T031 Add or correct matching playbook scenarios for all nineteen behaviors in REQ-011 (.skilled/skills/system-skilled-bots/manual-testing-playbook/). Verify: rg -n -i 'chat exit.*waiting|quarantine cause line|failure notice|stop notice|intake note|delivery.*needs-you|done-folder retention|quarantined answer.*re-queue|/bots command assets|drift test|answer draft.*kept|resend key.*conversation|waiting count|PgUp/PgDn|Alt\+T.*Inbox|narrow.*status row|parked run.*waiting|per-tab read label|commit hook refusal' .skilled/skills/system-skilled-bots/manual-testing-playbook prints each required behavior with its file path. Evidence: playbook scenarios corrected or added per scratch/stage2-mapping.md, six new. validate-playbook-package.cjs --package system-skilled-bots --strict: PASS, 176 scenarios, 0 violations.
- [x] T032 Update the command assets and drift test for the changed /bots behavior for REQ-011 (.skilled/commands/bots/ and RT/tests/command-assets.vitest.ts). Verify: cd RT && npx vitest run --no-coverage tests/command-assets.vitest.ts prints Test Files 1 passed and exits 0. Evidence: no command asset change was needed for the stage 2 behaviors. tests/command-assets.vitest.ts passes inside the full runtime suite (103 files, 1955 tests).
- [x] T033 Run every new or changed playbook scenario in the disposable checkout and record its exact command, output and verdict for REQ-012 (PKT/cycles.md). Verify: each scenario row has a command, captured output and PASS or FAIL verdict, and every expected result passes. Evidence: cycles.md section 2 lists every changed scenario with command, output and verdict. All behaviors PASS, five scenario texts corrected, playbook validator PASS with 0 violations.
- [x] T034 Run the chat conversation scenarios through the CLI and terminal app, including the requested state and key flows for REQ-012 (.skilled/bin/bots.cjs and bots-tui). Verify: each node .skilled/bin/bots.cjs chat command and terminal-app run has its observed output and verdict in PKT/cycles.md. Evidence: chat conversation run end to end through `bots chat` and the Chat tab in tmux, both replies in one conversation (scratch/stage3-tui-report.md).

### Stage 3: Verification and convergence

- [x] T035 Run all five gates for every proposed change and every cycle for REQ-013 (bots runtime, bots-tui and post-commit leg). Verify: cd RT && npm test, cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check, cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings and the post-commit-leg test all exit 0. Evidence: final head runtime vitest: Test Files 103 passed (103), Tests 1959 passed (1959); bots-tui cargo test --locked: 1323 passed, 0 failed; cargo fmt --check exit 0; cargo clippy --all-targets -- -D warnings exit 0; post-commit-leg.test.sh: 34 passed, 0 failed. cycles.md records per-cycle gate results.
- [x] T036 Run DeepSeek review fan-out cycles in the six-area order until a convergence rule fires, recording ranked P0/P1/P2 findings, fixes and held observations for REQ-013 (PKT/cycles.md). Verify: the log contains one row for each completed cycle and proves either one full six-cycle rotation with no evidence-bar fix, two consecutive cycles with no P0 or P1, or a no-progress stop authorized by Q002. Evidence: cycles.md records cycles 01 to 09 and the STOP row; decision-record.md Q002 records the operator's choice to fix both cycle 09 P1s, then stop after the same two P0+P1 findings recurred in cycle 03 and cycle 09.
- [x] T037 Commit each closed cycle on worktrees/671-bots-refinement-research and push after convergence for REQ-013 (branch history). Verify: git log --oneline lists each cycle commit and git status --short prints nothing after the converged branch is pushed. Evidence: cycles.md rows name each cycle commit; git push 03be0cd9913..ebbdea8280a; git status -sb even with origin.
- [x] T038 Validate this packet and reconcile its completion evidence for REQ-013 (PKT). Verify: bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh PKT --strict prints RESULT: PASSED. Evidence: validate.sh --strict printed RESULT: PASSED.

<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T039 Recheck the scorer regression and all changed runtime tests on the final cycle head for REQ-005 and REQ-013 (runtime tests). Verify: cd RT && npm test exits 0 and the advisor scorer test exits 0. Evidence: final head runtime vitest: Test Files 103 passed (103), Tests 1959 passed (1959); router replay: "bots runs" -> skilled-bot-status, "bots run my-bot" -> skilled-bot-execution; canaries 81 cases, 3 misses, all pre-existing.
- [x] T040 Rerun the full bots-tui gates on the final cycle head for REQ-013 (bots-tui). Verify: cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check and cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings exit 0. Evidence: bots-tui cargo test --locked: 1323 passed, 0 failed; cargo fmt --check exit 0; cargo clippy --all-targets -- -D warnings exit 0.
- [x] T041 Confirm all cycle and scenario evidence is present in the packet for REQ-012 and REQ-013 (PKT/cycles.md). Verify: the cycle log contains each command, output, exit status, finding rank, fix or Keep decision, commit and gate result. Evidence: cycles.md rows 01 to 09 and STOP name the area, findings by rank, fixes, follow-ups, commit and gate results; each row names its scratch report with the commands and output.
- [x] T042 Rerun strict validation after the final packet edit for REQ-013 (PKT). Verify: bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh PKT --strict prints RESULT: PASSED. Evidence: validate.sh --strict printed RESULT: PASSED after the final edit.


### Follow-up fixes

The operator reopened this packet to fix the ten follow-ups on the STOP row (decision-record.md Q003 to Q005).

- [x] T043 Make an item answered by a grant whose resume was never queued re-answerable (runtime/lib/answer.ts). Verify: a failing-first answer.vitest.ts case returns enqueued. Evidence: "re-queues a standing-grant answer when its resume is missing" passes (1 passed) and fails against the pre-fix answer.ts.
- [x] T044 Stop listing a quarantine reason file whose request is gone, and test finishRequest's quarantine cleanup directly (runtime/lib/request-queue.ts). Verify: request-queue.vitest.ts cases pass, the reader case fails first. Evidence: "does not list a reason file when its quarantined request is gone" fails pre-fix and passes; a direct finishRequest cleanup case passes; request-queue.vitest.ts 20 cases pass.
- [x] T045 Refuse a shell SKILLED_BOTS_IDENTITY that differs from the repository identity, per Q004 (runtime and bots.cjs). Verify: a failing-first test, the guide rows and a playbook step. Evidence: identity-refusal and installer vitest 123 passed, 5 failing against the pre-fix code; the live playbook run prints the identity-mismatch line with exit=4 and an empty state folder; a matching pin enqueues with exit 0; the line is quoted in INSTALL-GUIDE.md, USER-GUIDE.md, the catalog and the playbook.
- [x] T046 Hide Enter open and select on an Inbox whose read failed (bots-tui footer_keys.rs). Verify: a new test and cargo test. Evidence: the worker's unit test passed against the pre-fix code too, so it was dropped; the re-recorded golden_lists and snapshot::inbox_error frames fail against the pre-fix footer and pass now (1 and 2 passed); only the Inbox-error footer rows changed.
- [x] T047 Delete the help title nothing draws, per Q005 (bots-tui state/help.rs). Verify: cargo test with no frame change. Evidence: help title removed from state/help.rs, state/mod.rs and state/README.md; cargo test 1323 passed with no frame change from this task.
- [x] T048 Correct the loose bots.cjs citations in ARCHITECTURE.md. Verify: every verb-table citation points at its line. Evidence: citations corrected, then remapped after the identity change moved bots.cjs (ui early exit 3920, main 3882, uiVerb 3759, schedule preview 4003 spot-checked).
- [x] T049 Report the schedule hold only when the CLI printed one in both schedule workflow assets. Verify: command-assets.vitest.ts passes. Evidence: both schedule YAMLs report the CLI hold line or "not reported by <action>"; command-assets.vitest.ts 7 passed.
- [x] T050 Assert the linked-worktree refusal through the real run path (cli-run.vitest.ts). Verify: the new case passes. Evidence: "prints the linked-worktree refusal through the run CLI" passes (1 passed) on a real linked worktree.
- [x] T051 Recheck pf_01 on the final head. Verify: full pty_smoke runs with TERM unset pass. Evidence: env -u TERM cargo test --locked --test pty_smoke three times, 38 passed 0 failed each; not reproduced in seven full runs, closed as not reproducible.
- [x] T052 Run the follow-up scenarios and all gates, then commit and push. Verify: cycles.md rows, gate output, git status -sb even. Evidence: eight follow-up rows in cycles.md section 2, all PASS; vitest 1972 passed; bots-tui cargo test 1323 passed, 0 failed; cargo fmt --check and clippy -D warnings clean; post-commit-leg 34 passed; trigger index and recursive strict validate rerun before the commit; committed and pushed on worktrees/671-bots-refinement-research.
- [x] T053 Retake the published terminal pictures from the final head. Evidence: the capture harness from 004-chat-ux-redesign/004-open-items-fixes ran 116 desktop and 16 phone shots at a2e3ffb31c7 with no failed shot after retaking 01 and 103; 129 of 132 frames changed (moved relative times, per-tab read age, Inbox footer hints), 3 came out byte-identical; the component gallery re-rendered 36 pictures, 32 byte-identical and 4 replaced; both indexes and the contact sheet name the new head.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All P0 tasks are checked with observed evidence. Verify: rg -n '^- \[ \] T' PKT/tasks.md prints no pending task. Evidence: T001 to T042 are checked once T037 closes with the push.
- [x] No [B] blocked tasks remain. Verify: rg -n '^- \[B\]' PKT/tasks.md prints nothing. Evidence: rg -n '^- \[B\]' tasks.md printed nothing, exit 1.
- [x] Manual verification passed and every changed scenario has its command, output and verdict in cycles.md. Verify: rg -n 'PASS|FAIL' PKT/cycles.md prints one verdict per scenario. Evidence: cycles.md section 2 holds the 4 live checks and 17 stage 3 scenario rows, each with command, output and a PASS verdict.
- [x] Convergence is recorded and every closed cycle has a commit. Verify: PKT/cycles.md records the stopping condition and git log --oneline contains the cycle commits. Evidence: cycles.md ends on the STOP row, a no-progress stop chosen by the operator (decision-record.md Q002); rows 01 to 08 name their commits.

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

- [x] CHK-001 [P0] Every P0 and P1 requirement maps to a task and an acceptance criterion. Verify: rg -n 'REQ-0' PKT/spec.md PKT/tasks.md PKT/acceptance-criteria.md prints the requirement mappings. Evidence: the read-only REQ-0 search prints mappings across spec.md, tasks.md and acceptance-criteria.md.
- [x] CHK-002 [P0] The plan names the three phases and all five gates. Verify: rg -n 'Setup|Implementation|Verification|npm test|cargo test|cargo fmt|cargo clippy|post-commit-leg' PKT/plan.md prints each phase and gate. Evidence: the read-only plan search prints Setup, Implementation and Verification plus npm test, cargo test, cargo fmt, cargo clippy and post-commit-leg.
- [x] CHK-003 [P1] Node and Cargo dependencies are available before implementation. Verify: node --version and cargo --version both exit 0. Evidence: T003 records node_modules linked in the disposable checkout; runtime Vitest and bots-tui Cargo tests pass on the final head.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Bots runtime Vitest passes on every closed cycle. Verify: cd RT && npm test exits 0. Evidence: vitest ran on every cycle that changed runtime or CLI code (03, 04, 05, 07, 09); final head 103 files, 1959 passed.
- [x] CHK-011 [P0] bots-tui tests, format and clippy pass on every closed cycle. Verify: cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check and cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings exit 0. Evidence: cargo test, fmt and clippy ran on the cycles that changed bots-tui (05, 06); final head 1323 passed, 0 failed, fmt and clippy -D warnings clean.
- [ ] CHK-012 [P1] Every accepted error-path fix has a failing-first regression test. Verify: the targeted test fails on the pre-fix revision and passes on the fix commit. Not met: failing-first was shown for the request-queue, installer and definition fixes only; the doc, asset and frame fixes have no failing-first run recorded.
- [x] CHK-013 [P1] Changes follow the existing runtime, CLI and TUI structure. Verify: the cycle diff names only scoped files and each test command exits 0. Evidence: each cycle diff named only the files its findings cited, and every gate above exits 0.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every acceptance criterion is Met or has a supported waiver. Verify: every AC row has observed evidence or a decision-record link. Evidence: all 13 AC rows are Met.
- [x] CHK-021 [P0] All live and manual scenarios were run in a disposable checkout. Verify: each scenario row in PKT/cycles.md has a command, output and PASS verdict. Evidence: cycles.md section 2 records each scenario command, output and PASS verdict, including the live routes and CLI/TUI chat checks.
- [x] CHK-022 [P1] Empty, maximum and failure paths were checked where they apply. Verify: each relevant test output and edge result appears in PKT/cycles.md. Evidence: cycle 04 ran refusals and declined steps, cycle 06 drove failed status reads, an empty Inbox and windows below the floor, cycle 05 ran TERM variants.
- [x] CHK-023 [P1] Every error and refusal message matches its playbook scenario. Verify: fixed-string searches find the refusal line in the runtime and its matching scenario. Evidence: rg over manual-testing-playbook finds no refusal text the cycles replaced; the roster refusal scenario quotes the new line (cycle 07).

<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] Every actionable finding has a finding class. Verify: each fixed row in PKT/cycles.md names its class. Not met: the review reports for cycles 01, 02 and 05 name a finding class; the other cycle rows do not.
- [ ] CHK-FIX-002 [P0] Same-class producer inventory is complete or proves the issue is instance-only. Verify: the cycle row records the fixed-string search output and conclusion. Not met: a same-class producer search is recorded in the cycle 05 and 06 reports only.
- [ ] CHK-FIX-003 [P0] Consumer inventory covers changed helpers, policies, schemas, docs and tests. Verify: the cycle row records the consumer search and affected surfaces. Not met: consumer inventories are recorded per finding in the review reports, not in the cycle rows.
- [x] CHK-FIX-004 [P0] Path, parser and scorer fixes include adversarial cases. Verify: regression output covers plural, boundary, quoted and punctuated variants when applicable. Evidence: router canaries cover singular bots run, named bots run my-bot and plural bots runs; replay 81 cases, 3 pre-existing misses.
- [x] CHK-FIX-005 [P1] Matrix axes and expected rows are recorded before each matrix fix. Verify: the cycle row names the axes and cases run. Evidence: N/A, no cycle made a matrix fix.
- [x] CHK-FIX-006 [P1] Hostile env or global-state variants run when changed code reads process-wide state. Verify: the cycle row records the case or N/A reason. Evidence: cycle 05 ran pty_smoke under TERM=dumb and TERM unset; the jobEnv pin test runs with a relative and an absolute root; other fixes read no process-wide state (N/A).
- [x] CHK-FIX-007 [P1] Evidence is pinned to the fix commit. Verify: each fixed row names its commit and targeted check result. Evidence: every cycle row in cycles.md names its commit and its gate result.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No credential is introduced in changed code or fixtures. Verify: git diff --unified=0 | rg -n '^\+.*(sk-[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,})' prints nothing. Evidence: the read-only added-diff scan returned 0 matching lines.
- [x] CHK-031 [P0] The create path check refuses ../x before writing. Verify: the disposable /bots:create ../x result is STATUS=FAIL and the bot file does not exist. Evidence: T013 and cycles.md section 2 record STATUS=FAIL for ../x and no bots/ directory created.
- [x] CHK-032 [P1] Authentication code is outside this packet's change surface. Verify: git diff --name-only lists no authentication or credential-provider module. Evidence: the read-only changed-path list contains no authentication or credential-provider module.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan, tasks and acceptance criteria agree on requirements and closure. Verify: validate.sh PKT --strict prints RESULT: PASSED. Evidence: validate.sh --strict printed RESULT: PASSED.
- [x] CHK-041 [P1] Added code comments contain no spec paths, phase numbers or task identifiers. Verify: git diff -U0 -- '*.ts' '*.js' | rg -n '^\+.*(//|/\*|#)' prints the added comments for review and none includes those values. Evidence: the read-only added-comment search found no new TypeScript or JavaScript comment lines.
- [x] CHK-042 [P2] Applicable README and reference pages match the shipped behavior. Verify: the playbook package validator prints violations=0. Evidence: playbook validator PASS, 0 violations; catalog validator PASS (cycle 08).
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temporary test output stays in the disposable checkout or packet scratch area. Verify: find PKT -type f -name '*.tmp' prints no tracked temporary output. Evidence: the read-only find command printed no .tmp paths.
- [x] CHK-051 [P1] Packet scratch output is either retained as evidence or cleaned. Verify: every path returned by find PKT -path '*/scratch/*' is named in the cycle evidence or removed. Evidence: every scratch file is named in cycles.md or tasks.md as evidence.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 5/12 |
| P1 Items | 13 | 4/13 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-11
<!-- /ANCHOR:summary -->

---

