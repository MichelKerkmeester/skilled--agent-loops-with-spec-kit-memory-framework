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
**Status:** Planned
**Date:** 2026-12-10
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the phase 004 payload change is approved and tested, when its records are reconciled, then spec.md and implementation-summary.md say Complete and T014 and T021 are checked with observed results. | cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/cli-run.vitest.ts prints Tests 58 passed (58). The touched-set command prints Test Files 7 passed (7), and phase 004 docs carry both results. | Unmet | - |
| AC-002 | REQ-002 | Given the sample edit the build already made, when the approval is recorded, then the parent decision record names it, the design sample has delivery: [] on the three needs-you rows and the payload tests pass. | The parent decision record names the approval. A count of needs-you rows whose delivery is [] in the design sample prints 3, and the phase 004 payload commands exit 0. | Unmet | - |
| AC-003 | REQ-003 | Given the disposable checkout has one queued request and the create and forget inputs, when the three live routes run, then drain ends STATUS=OK, create refuses ../x before writing and forget is refused with its CLI remedy. | PKT/cycles.md records each /bots command, captured output and PASS verdict. | Unmet | - |
| AC-004 | REQ-004 | Given the three live checks pass, when the phase 005 documents are reconciled, then all three live tasks and all three dependent completion criteria are checked with their observed output. | rg -n 'T032|T033|T034|All tasks marked|Manual verification' specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/tasks.md prints the checked rows, while its specification and summary agree. | Unmet | - |
| AC-005 | REQ-005 | Given the router has the bots run keyword, when singular and plural prompts are scored, then bots run reaches run mode and bots runs reaches status mode. | The advisor scorer Vitest command passes both regression cases. | Unmet | - |
| AC-006 | REQ-006 | Given the final CLI source, when each architecture verb citation is checked, then every cited line points to the current verb or function. | A line-by-line check of the architecture verb table against .skilled/bin/bots.cjs has no stale citation. | Unmet | - |
| AC-007 | REQ-007 | Given terminal design copies may be stale, when the existing write-frames.sh script is assessed, then the log records either successful refreshed copies or the evidence and reason not to run it. | PKT/cycles.md records the script command and output or the comparison and Keep reason. | Unmet | - |
| AC-008 | REQ-008 | Given the five accepted limitations and the dropped observations, when each is checked against the evidence bar, then it is fixed only with complete evidence and otherwise remains an explained observation. | PKT/cycles.md records a concrete failure, path and line, missed guard, smallest change and decision-record check for every proposed fix, or a Keep decision for each remaining item. | Unmet | - |
| AC-009 | REQ-009 | Given worktree 671 does not have the hook installed, when the installer and hook scenario run, then the hook is active and its refusal line matches the playbook. | bash .skilled/scripts/install-git-hooks.sh exits 0 and the post-commit-leg and manual refusal checks have recorded passing output. | Unmet | - |
| AC-010 | REQ-010 | Given packet frontmatter changes, when the trigger index is regenerated and checked, then the check reports a fresh index. | node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs --check --json exits 0 with a fresh result. | Unmet | - |
| AC-011 | REQ-011 | Given the nineteen behaviors listed in spec.md, when the feature catalog and playbook are updated, then each behavior has a catalog entry and a matching scenario. | Searches across feature-catalog and manual-testing-playbook find all nineteen behaviors in both surfaces. The playbook validator prints violations=0. | Unmet | - |
| AC-012 | REQ-012 | Given every new or changed scenario, when it is run in the disposable checkout, then its actual command, output and verdict are recorded. Chat scenarios also run through the bots CLI and terminal app. | Every scenario row in PKT/cycles.md has a command, captured output and verdict, and every expected result passes. | Unmet | - |
| AC-013 | REQ-013 | Given the six review areas, when the loop runs, then each closed cycle has ranked findings, evidence-backed fixes, all five passing gates and a commit, and the branch is pushed only after convergence. | PKT/cycles.md proves a full six-cycle rotation without an evidence-bar fix, two consecutive cycles without P0 or P1, the 12-cycle cap or a no-progress stop, with open findings listed as follow-ups. git log contains the cycle commits and the converged branch is pushed. | Unmet | - |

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

**Closeable:** No

The packet is Planned. Closure waits for the recorded Stage 1 evidence, updated behavior documentation, scenario results and a documented convergence condition.
<!-- /ANCHOR:closure -->

