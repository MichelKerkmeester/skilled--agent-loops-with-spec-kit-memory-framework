---
title: "Acceptance Criteria: Phase 6: root-folder-removal"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "root folder removal acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/006-root-folder-removal"
    last_updated_at: "2026-12-09T14:50:04Z"
    last_updated_by: "claude-opus"
    recent_action: "Marked every criterion with observed evidence"
    next_safe_action: "Commit and push the phase"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-root-folder-removal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 6: root-folder-removal

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 006-root-folder-removal
**Level:** 2
**Status:** Complete
**Date:** 2026-12-09
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the change, When `ls repo-rules` runs at the root, Then it fails, and `check-repo-rules.cjs` still passes | `ls: repo-rules: No such file or directory`; `check-repo-rules.cjs` printed `RESULT: PASSED (7/7 checks)` | Met | - |
| AC-002 | REQ-002 | Given the doctor, When the symlink suites run and `--include repo-rules` is tried, Then both suites pass and the extra is refused | `symlink-engine.test.cjs` 25 pass, `doctor-symlink-contract.test.cjs` 34 pass, 0 fail; `symlink-engine.cjs check --include repo-rules` exited 2 with `ERROR: unknown extra: repo-rules`; `.skilled/commands/doctor/symlink.md:58` lists `github`, `utcp`, `env` | Met | - |
| AC-003 | REQ-003 | Given the corpus workflow, When `check-gate-inputs.test.sh` runs, Then it passes with no root filter | `check-gate-inputs: 61 passed, 0 failed`; `.github/workflows/repo-rules-corpus.yml:6` now names `.skilled/repo-rules/**` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Every criterion is met with observed evidence.
<!-- /ANCHOR:closure -->
