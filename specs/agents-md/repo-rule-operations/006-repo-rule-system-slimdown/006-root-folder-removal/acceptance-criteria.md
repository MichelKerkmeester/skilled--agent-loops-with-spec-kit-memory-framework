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
    last_updated_at: "2026-12-09T18:20:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Added AC-004 for the retired link"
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
| AC-002 | REQ-002 | Given the doctor, When the symlink suites run and `--include repo-rules` is tried, Then both suites pass and the extra is refused | `symlink-engine.test.cjs` 25 pass (28 after AC-004), `doctor-symlink-contract.test.cjs` 34 pass, 0 fail; `symlink-engine.cjs check --include repo-rules` exited 2 with `ERROR: unknown extra: repo-rules`; `.skilled/commands/doctor/symlink.md:58` lists `github`, `utcp`, `env` | Met | - |
| AC-003 | REQ-003 | Given the corpus workflow, When `check-gate-inputs.test.sh` runs, Then it passes with no root filter | `check-gate-inputs: 61 passed, 0 failed`; `.github/workflows/repo-rules-corpus.yml:6` now names `.skilled/repo-rules/**` | Met | - |
| AC-004 | REQ-004 | Given a project whose `repo-rules` link dangles into the checkout, When `check`, `link` and an older run's `unlink` run, Then check exits 1, link removes it, and unlink accepts the retired entry; a real folder or outside link stays | `symlink-manifest.json:22` adds `retired`; `symlink-engine.cjs:787` `retiredLinks()`, `:1047` plans `remove-broken`, `:1531` `isManifestTarget` includes retired, `:1870` check exit 1; tests `symlink-engine.test.cjs:637`, `:655`, `:676`; suite 28 pass, 0 fail, contract 34 pass; removing the `:1531` line fails `:676`; live temp project: plan listed `remove-broken repo-rules`, apply removed it, check exited 0; `symlink.md:91` documents the list | Met | - |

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
