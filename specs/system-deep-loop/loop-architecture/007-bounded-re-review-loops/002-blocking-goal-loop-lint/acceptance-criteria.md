---
title: "Acceptance Criteria: Blocking goal lint for uncapped review loops"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "blocking goal loop lint acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/002-blocking-goal-loop-lint"
    last_updated_at: "2026-12-09T15:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Met every criterion"
    next_safe_action: "Build phase 003-stable-finding-identity"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "002-blocking-goal-loop-lint-build"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Blocking goal lint for uncapped review loops

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `002-blocking-goal-loop-lint`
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
| AC-001 | REQ-001 | Given the audited D5 wording without its later cap, When the linter runs on it, Then it prints a `loop_cap` row naming the D5 line with both gaps | `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:291`. Scratch copy of the audited goal printed `loop_cap specs/audited/goal.md:48: missing round cap \| no-progress exit`, exit 1 | Met | - |
| AC-002 | REQ-002 | Given an uncapped loop goal and a goal with only rule 4 and 5 rows, When the CLI runs on each, Then the first exits 1 and the second exits 0 | `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:427` and `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:721`. The suite prints pass 20, fail 0 | Met | - |
| AC-003 | REQ-003 | Given a 10-iteration loop, a quoted example, a log row, a cap in another criterion and a named `/deep:review` loop, When the reader runs, Then only the iteration case is flagged | `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:370`, `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:392`, `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:403` and `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:414` pass | Met | - |
| AC-004 | REQ-004 | Given either create-goal workflow, When step 5 runs, Then `step_loop_cap` runs the linter and step 6 requires `loop_cap_violations=0` | `.skilled/commands/create/assets/create-goal-auto.yaml:235` and its precondition at line 242. The confirm file carries the same step | Met | - |
| AC-005 | REQ-005 | Given the authoring standards and the AC template, When a reader opens them, Then section 4 states the review-loop rule and the template's fill comment covers loop rows | `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:68` and `.skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:54`. Template cli tests: 35 pass | Met | - |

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
