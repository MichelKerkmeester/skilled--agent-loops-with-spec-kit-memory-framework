---
title: "Acceptance Criteria: Phase 25: vibe-3-2-1-repin"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "vibe 3 2 1 repin acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin"
    last_updated_at: "2026-12-05T12:41:58Z"
    last_updated_by: "claude-sonnet-5-5"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Commit when the operator asks"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-025-vibe-3-2-1-repin"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 25: vibe-3-2-1-repin

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin
**Level:** 2
**Status:** Complete
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the packet and `.vibe/README.md` pinned 3.1.2, When the pin moves, Then no file there names `vibe 3.1.2` | `rg -l 'vibe 3\.1\.2' .skilled/skills/cli-external-orchestration/cli-mistral-vibe .vibe/README.md` printed nothing; pin at `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:10` and `.vibe/README.md:58` | Met | - |
| AC-002 | REQ-002 | Given the runner pinned 3.1.2, When `VIBE_VERSION` moves, Then its three unit suites pass | `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4657` and `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts:2188`; the three suites printed 284 passed, the baseline count | Met | - |
| AC-003 | REQ-003 | Given `--thinking` overrides the row, When a dispatch passes `--thinking low` or `=high`, Then `vibe-closed-roster` fails, and absent or `max` passes | `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs:1088` and `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs:1022`; `node --test` printed `pass 66` and `fail 0` | Met | - |
| AC-004 | REQ-004 | Given vibe 3.2.1, When a deepseek-flash dispatch passes `--add-dir` and writes a file, Then `export.json` records `exit_code` 0, `outcome` `finished` and `vibe_version` `3.2.1` | `specs/cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin/evidence/e2e-proof.txt:1`; `evidence/export-e2e.json` holds `exit_code` 0, `outcome` `finished`, `vibe_version` `3.2.1` | Met | - |
| AC-005 | REQ-005 | Given the touched suites, When they rerun, Then no count drops | `specs/cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin/implementation-summary.md:102`; hook vitest 417 and 417, rule suite 66 and 66, bots 381 and 381, session reader 11 and 11 | Met | - |
| AC-006 | REQ-006 | Given the capture, When the packet records choices, Then thinking, approval, catalog, read-only tools and the upgrade finding each appear in `SKILL.md` or a reference | `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:89`, `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:90` and `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:91` hold thinking, approval and upgrade; `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/references/providers-and-models.md:137` holds the catalog and `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/changelog/v1.0.1.0.md:32` the read-only tools | Met | - |
| AC-007 | REQ-007 | Given the wrapper's Vibe value-taking list came from the 3.1.2 help, When `--thinking max` or `--approval-policy accept-edits` precedes the prompt, Then the loop replays the option with its value and hops, and the old list fails the test | `.skilled/bin/skilled-loop:678`; `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-launch-arguments.test.cjs:133`; the suite printed 70 pass, and 68 pass with 2 fail against the old list | Met | - |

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

Every row is Met, and the live proof and the strict validation are the rows that decided closure.
<!-- /ANCHOR:closure -->
