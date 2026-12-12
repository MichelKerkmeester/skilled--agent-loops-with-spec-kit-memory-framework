---
title: "Acceptance Criteria: Phase 10: integration-polish"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "integration polish acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/010-integration-polish"
    last_updated_at: "2026-12-11T15:00:53Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-integration-polish"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 10: integration-polish

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** 010-integration-polish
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
| AC-001 | REQ-001 | Given the deep family contract names a presentation asset, When `node .skilled/skills/system-spec-kit/runtime/cli/codex/generate-command-routers.cjs --check` runs, Then it prints `routers=43 clean=43 path-drift=0 shape-drift=0` and exits 0, and `test -f .skilled/commands/deep/assets/deep-loop-presentation.txt` exits 0 | `generate-command-routers.cjs --check` printed `routers=43 clean=43 path-drift=0 shape-drift=0` and exited 0. The presentation asset exists at `.skilled/commands/deep/assets/deep-loop-presentation.txt`. | Met | - |
| AC-002 | REQ-002 | Given a `loop.md` built from the contract's frontmatter example, When `bash specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/010-integration-polish/checks/probe-loop-frontmatter.sh` runs, Then it prints `+ GREP_CONVENTION` and exits 0, `rg -c 'frontmatter block loop-contract.md shows' .skilled/commands/deep/assets/deep-loop.yaml` prints 1, and `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` prints `tests 79` and `fail 0` | The probe printed `+ GREP_CONVENTION` and `+ LOOP_CHECK` and exited 0, and its `--negative` run exited 0 after `- GREP_CONVENTION`. Breaking the contract example made it exit 1. The grep printed 1, and the loop tests printed 79 tests, 79 pass, 0 fail. | Met | - |
| AC-003 | REQ-003 | Given the router takes a required `<situation>`, When `python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py .skilled/commands/deep/loop.md --type command` runs, Then it prints `Total issues: 0`, and `rg -n '^### MANDATORY INPUT GATE$' .skilled/commands/deep/loop.md` prints a line before `## 1. ROUTER CONTRACT` | `validate_document.py` on `loop.md` printed `Total issues: 0`. The gate heading is at `.skilled/commands/deep/loop.md:11`, before `## 1. ROUTER CONTRACT` at `.skilled/commands/deep/loop.md:18`. | Met | - |
| AC-004 | REQ-004 | Given the four existing entries, When `check_changelog_shape.py` and `validate_document.py` run on `deep-loop/changelog/v1.0.0.0.md` and hub `v2.3.0.0.md`, `v2.3.0.1.md`, `v2.3.0.2.md`, Then each prints `pass=1 fail=0` and `Total issues: 0` | `check_changelog_shape.py` on deep-loop v1.0.0.0, hub v2.3.0.0 to v2.3.0.3 and spec kit v2.18.0.1 printed `SUMMARY files=6 pass=6 fail=0`. `validate_document.py` printed `Total issues: 0` on each entry. | Met | - |
| AC-005 | REQ-005 | Given the hub files changed, When `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop` runs, Then it prints `PASS: 13a-version ... 2.3.0.3`, `PASS: 13b-version` and `OK: parent-skill-check` | `parent-skill-check.cjs .skilled/skills/system-deep-loop` printed `PASS 13a-version` and `13b-version` at 2.3.0.3, then `OK: parent-skill-check`. | Met | - |
| AC-006 | REQ-006 | Given the spec kit docs, When `rg -n 'loop-state.jsonl' .skilled/skills/system-spec-kit/references/structure/folder-structure.md .skilled/skills/system-spec-kit/SKILL.md` runs, Then both files print a line, `rg -c '^version: 2.18.0.1$' .skilled/skills/system-spec-kit/SKILL.md` prints 1 and `changelog/v2.18.0.1.md` passes the shape check | `rg -n 'loop-state.jsonl'` hit `.skilled/skills/system-spec-kit/references/structure/folder-structure.md:306-310` and `.skilled/skills/system-spec-kit/SKILL.md:72`. The version grep printed 1, and the 2.18.0.1 entry passed the shape check. | Met | - |
| AC-007 | REQ-007 | Given the regenerated surfaces, When `check-contract-drift.cjs`, `compiled-route-manifest.cjs freshness --hub system-deep-loop`, `compiled-route-admission.cjs --all`, the four prompt sync `--check` runs and `validate-command-tree-parity.sh` run, Then each exits 0 with `"fresh":true`, and `compiled-route.cjs --hub system-deep-loop` returns `route` to `deep-loop` for a `/deep:loop` prompt and `defer` for `use the system-deep-loop skill` | `check-contract-drift.cjs` printed `OK commands=2` and exited 0, and the freshness check printed `"fresh":true`. Admission `--all` exited 0, the four prompt sync checks each printed `PASS 52 prompts`, and the parity script exited 0. The two replays returned `route` and `defer` as expected. | Met | - |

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

Every criterion is met with observed evidence. The skill-graph reindex and the trigger index rebuild stay with the operator and are out of scope.
<!-- /ANCHOR:closure -->
