---
title: "Acceptance Criteria: Phase 4: reference-routing-wiring"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "reference routing wiring acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring"
    last_updated_at: "2026-12-09T12:19:17Z"
    last_updated_by: "claude-opus"
    recent_action: "Marked every criterion with observed evidence"
    next_safe_action: "Repin Barter onto the pushed main"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-reference-routing-wiring"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 4: reference-routing-wiring

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring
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
| AC-001 | REQ-001 | Given the wired sk-code router, When `verify-router-sync.cjs` runs, Then it prints `router-sync: 5/5 checks passed` with no orphan line | Observed `router-sync: 5/5 checks passed`; the baseline printed `4/5` with four orphans | Met | - |
| AC-002 | REQ-002 | Given the edited hubs, When `parent-skill-check.cjs` runs on sk-code, cli-external-orchestration and sk-doc, Then each passes with 0 warnings | Each printed `OK: parent-skill-check — all hard invariants passed, 0 warnings` | Met | - |
| AC-003 | REQ-003 | Given the sk-git and sk-create-skill routers, When their maps are read, Then FINISH names `references/blast-radius.md` and PARENT_HUB names `references/parent-skill/skill-hub-routing.md` | `rg` finds both map lines; leaf-manifest `--check` prints OK for all four skills; `node --test` prints `pass 152`, `fail 0` | Met | - |
| AC-004 | REQ-004 | Given the moved references, When `rg 'expands .AGENTS\|WHAT THIS RULE IS NOT'` runs over them, Then it prints nothing | rg exit 1 with no output | Met | - |
| AC-005 | REQ-005 | Given the four patch entries, When the shape gate runs, Then each exits 0 | `check_changelog_shape.py` exit 0 on all four and on `v4.3.0.0.md`; voice scan 0 hard blockers | Met | - |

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
