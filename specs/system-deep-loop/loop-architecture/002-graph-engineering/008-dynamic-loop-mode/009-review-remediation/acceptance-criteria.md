---
title: "Acceptance Criteria: Phase 9: review-remediation"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "review remediation acceptance criteria"
  - "deep loop fixes closure"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/009-review-remediation"
    last_updated_at: "2026-12-11T06:32:43Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-009-review-remediation"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 9: review-remediation

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** 009-review-remediation
**Level:** 2
**Status:** Complete
**Date:** 2026-12-11
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. When a row repeats a review until no P0 or P1 is left, name a round cap and the exit for a round that makes no progress in the same row. GOOD: review again after each fix, at most 3 rounds, and a round whose P1 count does not fall stops with its findings kept as follow-ups. WEAK: review again until a round reports 0 active P1. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a rotation with a non-repeat item after its repeat item, When every area is recorded clean, Then `next` offers the dependent item and `status` says `done` only after it is recorded | `loop.test.cjs` tests 'a non-repeat item after the last repeat item runs before the rotation is done' and 'status counts progress in a clean completed round when a non-repeat item remains' pass (`node --test` on `deep-loop/scripts/tests/` reports 78/78, `loop.test.cjs` 66 of them). `p1-probes.sh` P1-1 prints stop `continue` with open_items `report`, and `next` returns `report` | Met | - |
| AC-002 | REQ-002 | Given the change in the worktree, When the CI checks it broke are rerun, Then hub admission shows 0 drift and the contract drift, sync, guard, bridge, catalog and ratchet checks all pass | Admission `--all` exits 0 (system-deep-loop 17 pass, 0 drift). `check-contract-drift.cjs` prints OK commands=2. Sync `--check` and `--verify`, the route guard, `derive-command-bridges.cjs --check`, `command-catalog-mirror-check.cjs --strict` and the ratchet vitest (9/9) all exit 0. The battery rerun passes 8 of 9 rows, and the open row is S7-skill-graph-freshness | Met | - |
| AC-003 | REQ-003 | Given the wording matrix, When `loop.cjs check` and the goal lint read each row, Then both give the same verdict and cap, and `twenty-one rounds` gives 21 | Both read `deep-loop/scripts/loop-patterns.cjs`. The goal lint test 'a worded twenty-one rotation cap passes and a bare round cap is flagged' passes (`node --test` on `sk-create-goal/scripts/tests/` reports 48/48). After ten step 7 reviews of the cap grammar, `loop-patterns.test.cjs` passes 12/12: the first `Cap:` key decides, a count that sizes one round is skipped, and an unreadable round count refuses the row in both callers. `p1-probes.sh` P1-2 prints runner cap 21, and the lint prints loop_cap_violations=0 on the same row | Met | - |
| AC-004 | REQ-004 | Given the prompt "use the system-deep-loop skill", When the compiled router routes it, Then the action is defer | `compiled-route.cjs --hub system-deep-loop --prompt "use the system-deep-loop skill"` prints action `defer` at policy 68cb644e, generation 4. The `hub-identity-defer` canary passes in admission | Met | - |
| AC-005 | REQ-005 | Given a plain `/deep:loop` prompt, When Gate 3, the dsh and Vibe mirrors and the advisor bridge are checked, Then Gate 3 fires, both mirrors exist and the bridge maps `loop` | The Gate 3 vitest case 'triggers Gate 3 for a plain /deep:loop invocation' passes (70/70). The dsh and Vibe prompt and skill `--check` runs exit 0, and `.dsh/prompts/deep-loop.md` and `.vibe/prompts/deep-loop.md` exist. `command-bridges.generated.json` maps `/deep:loop`, and `derive-command-bridges.cjs --check` exits 0 | Met | - |
| AC-006 | REQ-006 | Given a substituted verify command, a symlinked state file, an edited contract, a second path to the packet, duplicate repeat ids and corrupt state, When the runner is called, Then each is refused or bound once as the spec says and the error text is printed | Runner tests for the declared verify guard, symlinked and dangling state files, edited contract and rebind, the symlinked packet path, duplicate repeat ids and areas, and invalid JSON state all pass in `loop.test.cjs` (66/66, and 78/78 for the `deep-loop/scripts/tests/` directory) | Met | - |
| AC-007 | REQ-007 | Given a capped rotation with an open P1, When `status` runs, Then it prints the open items and the finding counts the report step reads | The test 'status reports the last completed round findings and open items when capped' passes. `deep-loop.yaml` step_report outputs list `open_items` and `findings` and carry the no-progress rule | Met | - |
| AC-008 | REQ-008 | Given the W5 docs, When their validators and the count checks run, Then each passes and every W5 finding id is closed | `validate_document.py` passes `loop-contract.md`, the loop-mode catalog entry and both playbook files. `check_readme_references.py` passes the hub and root READMEs. `check_changelog_shape.py` passes deep-loop v1.0.0.0, hub v2.3.0.0 to v2.3.0.2 and sk-create-goal v1.4.8.0. The root README counts match the registries (48 modes) and `.skilled/commands/` (50 commands) | Met | - |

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
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every criterion is met with observed evidence. The skill-graph reindex stays open for the operator and is out of scope.
<!-- /ANCHOR:closure -->
