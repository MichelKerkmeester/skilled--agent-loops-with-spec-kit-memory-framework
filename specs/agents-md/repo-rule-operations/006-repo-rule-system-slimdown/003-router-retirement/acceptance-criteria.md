---
title: "Acceptance Criteria: Phase 3: router-retirement"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "router retirement acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/003-router-retirement"
    last_updated_at: "2026-12-09T10:30:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Marked every criterion with observed evidence"
    next_safe_action: "Operator decides whether to commit the worktree"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "repo-rule-slimdown-2026-12-09"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 3: router-retirement

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** agents-md/repo-rule-operations/006-repo-rule-system-slimdown/003-router-retirement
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
| AC-001 | REQ-001 | Given the worktree, When `ls 'REPO RULES.md'` and `rg -n 'REPO RULES\|Gate 5\|GATE 5' AGENTS.md` run, Then the file is absent and rg prints nothing | Both observed: no such file, rg exit 1 with no output | Met | - |
| AC-002 | REQ-002 | Given the source repository, When `agents-md-check.cjs --source` runs, Then it ends `STATUS=OK rows=12 findings=0 unknown=0` with A11 at PASS | `A11 retired router: no REPO RULES.md, as shipped (PASS)` and `STATUS=OK rows=12 findings=0 unknown=0` | Met | - |
| AC-003 | REQ-003 | Given a fixture holding a `REPO RULES.md`, When the check runs, Then A11 is FINDING with a delete line | Test `A11 reports a surviving router as a finding that says to delete it` passes; the source check before deletion printed `REPO RULES.md routes to a gate AGENTS.md no longer has: delete it` | Met | - |
| AC-004 | REQ-004 | Given the embed engine, When `plan --create-router` runs, Then it exits 2, and a plan over a tree with a router names no router target | `ERROR: unknown argument: --create-router` exit 2; test `a surviving router is left alone and is not a target` passes | Met | - |
| AC-005 | REQ-005 | Given no router, When the corpus checker and the repo-rule suites run, Then both pass | `[repo-rules-check] RESULT: PASSED (7/7 checks)`; pytest `69 passed` | Met | - |
| AC-006 | REQ-006 | Given the final inventory outside specs, changelogs and fixtures, When `rg -n 'REPO RULES'` runs, Then each hit states the retirement, keeps the restore path, or is release history or fixture data | Inventory reviewed: README Gate 6 note, doctor A11 and embed allowlist, manifest history bodies, overlay test fixture name, test assertions | Met | - |
| AC-007 | REQ-007 | Given the edited `AGENTS.md`, When the manifest check runs, Then the last anchor ends within 16,384 bytes | `Budget: 15323 / 16384 bytes to the last anchor, 27263 / 32768 bytes total` | Met | - |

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

Every criterion is met with observed evidence, and committing the worktree is the operator's call.
<!-- /ANCHOR:closure -->
