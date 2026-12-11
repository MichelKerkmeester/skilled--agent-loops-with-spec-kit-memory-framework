---
title: "Acceptance Criteria: Open work loop for bots refinement research"
description: "The planned closure gate for the bots refinement open work, documentation updates, scenario evidence and convergence cycle."
trigger_phrases:
  - "open work loop acceptance criteria"
  - "bots refinement closure gate"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/011-open-work-loop"
    last_updated_at: "2026-12-10T17:27:04Z"
    last_updated_by: "codex"
    recent_action: "Filled planned closure criteria"
    next_safe_action: "Run Stage 1 tasks in a disposable checkout"
    blockers: []
    key_files:
      - "spec.md"
      - "plan.md"
      - "tasks.md"
      - "acceptance-criteria.md"
      - "implementation-summary.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-open-work-loop"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 11: open-work-loop

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when every row below is Met, Waived or Superseded. A Waived or Superseded row must name an ADR that exists in decision-record.md.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 011-open-work-loop
**Level:** 2
**Status:** Complete
**Date:** 2026-12-10
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the phase 004 payload change is approved and tested, when its records are reconciled, then spec.md and implementation-summary.md say Complete and T014 and T021 are checked with observed results. | Observed in the phase 004 records: T014 prints Tests 58 passed (58), T001 records Test Files 7 passed (7), T008 records 8 files and 274 tests passed, and the phase 004 spec and summary say Complete with the payload evidence. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:54`, `:55`, `specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention/tasks.md:38`. | Met | - |
| AC-002 | REQ-002 | Given the sample edit the build already made, when the approval is recorded, then the parent decision record names it, the design sample has delivery: [] on the three needs-you rows and the payload tests pass. | Observed: T004 records the parent decision Q010 approval, T005 records three needs-you rows with delivery: [], T007 prints Tests 58 passed (58) and T008 records 274 tests passed. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:51`, `:52`, `:54`, `:55`. | Met | - |
| AC-003 | REQ-003 | Given the disposable checkout has one queued request and the create and forget inputs, when the three live routes run, then drain ends STATUS=OK, create refuses ../x before writing and forget is refused with its CLI remedy. | Observed: cycles.md section 2 records the drain, create and forget commands with captured output and PASS verdicts; create leaves no bots/ directory and forget names its CLI remedy. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:39`, `:40`, `:41`. | Met | - |
| AC-004 | REQ-004 | Given the three live checks pass, when the phase 005 documents are reconciled, then all three live tasks and all three dependent completion criteria are checked with their observed output. | Observed: phase 005 T032, T033 and T034 plus the dependent completion criteria are checked; its spec and implementation summary say Complete and record the live results. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/tasks.md:81`, `:82`, `:83`, `:94`, `:96`. | Met | - |
| AC-005 | REQ-005 | Given the router has the bots run keyword, when singular and plural prompts are scored, then bots run reaches run mode and bots runs reaches status mode. | Observed on the final head: router replay maps "bots runs" to skilled-bot-status and "bots run my-bot" to skilled-bot-execution; the 81-case canary set has 3 pre-existing misses; runtime Vitest reports 103 files and 1959 tests passed. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:69`, `:103`, `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:29`. Regression test: runtime/tests/hub-routing.vitest.ts asserts both routes, 2 passed; against the pre-fix hub-router.json it fails, expected skilled-bot-execution to be skilled-bot-status. | Met | - |
| AC-006 | REQ-006 | Given the final CLI source, when each architecture verb citation is checked, then every cited line points to the current verb or function. | Remapped 123 bots.cjs and installer.ts citations in ARCHITECTURE.md through a line diff from the cycle 02 base to the final head, with none left unmapped; spot checks: bots run cites bots.cjs:4015, the run dispatch, bots status cites 3177, statusVerb, bots stop cites 3399, stopVerb. | Met | - |
| AC-007 | REQ-007 | Given terminal design copies may be stale, when the existing write-frames.sh script is assessed, then the log records either successful refreshed copies or the evidence and reason not to run it. | Observed: T021 records that write-frames.sh ran and refreshed both packet mockup copies; cycle 06 records the synchronized packet frame copy. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:71`, `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:25`. | Met | - |
| AC-008 | REQ-008 | Given the five accepted limitations and the dropped observations, when each is checked against the evidence bar, then it is fixed only with complete evidence and otherwise remains an explained observation. | Observed: T022 to T029 record each evidence-bar fix or Keep decision; cycles.md STOP lists later observations as follow-ups. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:72`, `:79`, `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:29`. | Met | - |
| AC-009 | REQ-009 | Given worktree 671 does not have the hook installed, when the installer and hook scenario run, then the hook is active and its refusal line matches the playbook. | Observed: T027 records that the existing core.hooksPath reaches the primary checkout hooks; cycles.md records the BOT-025 refusal scenario PASS and the final post-commit-leg result is 34 passed, 0 failed. The installer was not run because it would repoint the global hook directory. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:77`, `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:51`, `:29`. | Met | - |
| AC-010 | REQ-010 | Given packet frontmatter changes, when the trigger index is regenerated and checked, then the check reports a fresh index. | Observed: T028 records regeneration and a fresh --check --json result; the final-head --check exits 0 after regeneration. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:78`, `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:29`. | Met | - |
| AC-011 | REQ-011 | Given the nineteen behaviors listed in spec.md, when the feature catalog and playbook are updated, then each behavior has a catalog entry and a matching scenario. | Observed: T030 and T031 record all nineteen mappings; the catalog validator and playbook validator pass, with the playbook reporting 176 scenarios and 0 violations. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:83`, `:84`. | Met | - |
| AC-012 | REQ-012 | Given every new or changed scenario, when it is run in the disposable checkout, then its actual command, output and verdict are recorded. Chat scenarios also run through the bots CLI and terminal app. | Observed: cycles.md section 2 records each changed scenario command, output and PASS verdict, including the CLI and terminal-app chat flow. Evidence: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md:39`, `:59`, `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md:86`. | Met | - |
| AC-013 | REQ-013 | Given the six review areas, when the loop runs, then each closed cycle has ranked findings, evidence-backed fixes, all five passing gates and a commit, and the branch is pushed only after convergence. | cycles.md rows 01 to 09 each name their commit, and the STOP row records the no-progress stop the operator chose (decision-record.md Q002). The cycle 09 and closeout commit ebbdea8280a was pushed: git push printed 03be0cd9913..ebbdea8280a, and git status -sb shows the branch even with origin. All five gates passed on that head. | Met | - |
| AC-014 | REQ-013 | Given the ten STOP-row follow-ups and the operator decisions Q003 to Q005, when they are fixed, then each has a passing test or a recorded check, the identity mismatch refuses with its documented line, and every gate passes on the pushed head. | Observed: T043 to T052 checked with evidence; the live playbook run prints the identity-mismatch line with exit=4 and writes no state; vitest 1972 passed; bots-tui cargo test 1323 passed, 0 failed; cargo fmt --check and clippy -D warnings clean; post-commit-leg 34 passed; follow-up rows in cycles.md section 2 all PASS. | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| Met | Verified. The Verification cell names evidence that was actually observed. |
| Unmet | Not yet satisfied. Blocks closure. |
| Waived | Deliberately not pursued. Requires an ADR in decision-record.md. |
| Superseded | Replaced by a different criterion or decision. Requires an ADR in decision-record.md. |

### Waiver cell

Write - when the row is Met or Unmet. Write ADR-NNN when the row is Waived or Superseded, naming a decision record that exists in decision-record.md. A waiver naming an ADR that is not there fails validation.

<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Reopened by the operator for the ten STOP-row follow-ups (Q003). All ten are fixed or closed with a recorded check, and AC-014 is Met.
<!-- /ANCHOR:closure -->

