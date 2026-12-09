---
title: "Implementation Summary: 004-alignment-remediation"
description: "A re-pin stage now copies the in-tree folder a copied link points to, so it ends the way the live re-pin ends. The overlay docs match the engine, system-skilled-doctor ships as v1.3.1.1 and the open v4.3.0.0 notes name the doctor work."
trigger_phrases:
  - "alignment remediation implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation"
    last_updated_at: "2026-12-08T16:40:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Stage link fix, doc drift and v4.3.0.0 fold done"
    next_safe_action: "Ask the operator how to commit and push the Skilled changes"
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs"
      - ".skilled/changelog/skilled/v4.3.0.0.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "alignment-remediation-004"
      parent_session_id: null
    completion_pct: 95
    open_questions: []
    answered_questions:
      - "The fix ships as v1.3.1.1, a build bump on the published v1.3.1.0"
      - "The doctor work folds into v4.3.0.0, per the operator"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-alignment-remediation |
| **Completed** | 2026-12-08 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A re-pin stage of a tree with a link into an unnamed top-level folder now ends `RESULT: STAGED`, as the live re-pin does. Before this phase that stage ended `RESULT: BLOCKED`, so `/doctor:overlay repin` stopped on an overlay that was in sync.

### Phase 4: alignment-remediation

The stage copy now follows each link it copies. When the link lands inside the tree on a top-level entry the stage left out or copied empty, the stage copies that entry whole, so the link resolves in the copy. A folder no link reaches still stays out. The overlay docs now say what the stage copies, the route reads three more engine results right, and the open v4.3.0.0 notes carry a System Skilled Doctor section.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modified | `copyTreeForStage` copies the in-tree target of each copied link |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | Modified | Four stage-versus-live link tests and the sibling `repin-runs/` test |
| `.skilled/skills/system-skilled-doctor/references/overlays.md`, `.skilled/commands/doctor/overlay.md`, `changelog/v1.3.1.0.md` | Modified | The stage wording names every way a project folder enters |
| `.skilled/commands/doctor/assets/doctor-overlay-{apply.yaml,repin.yaml,presentation.txt}` | Modified | Regeneration reason, relayout refusal causes, backup-step failure, STALE-only report |
| Two relayout playbooks and two READMEs under `.skilled/skills/system-skilled-doctor/` | Modified | The `undo:` and `Next:` lines, the `SKD-014` range |
| `.skilled/skills/system-skilled-doctor/SKILL.md`, `changelog/v1.3.1.1.md` | Modified, Created | Version 1.3.1.1 and its entry |
| `.skilled/changelog/skilled/v4.3.0.0.md` | Modified | The doctor section, two glance rows, two checks, the changelog names and the spec folder |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The lane A repro was rerun first and showed the regression. The suite baseline was 585 of 585. The fix went in, then the three tests, each checked against an engine that should fail it. An independent review then found one crash in the new path, which was fixed and covered by two more tests. The doc fixes followed both alignment reports. The recheck of the alignment run closed the release-coverage row and left nothing open.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Follow every copied link, not only layout links | The critic showed a plain project link fails the same way, so a layout-only fix would leave that case broken |
| Copy the whole top-level entry a link reaches | The stage already copies named entries whole, and the engine before v1.3.1.0 copied everything, so this stays inside what a stage has always held |
| Ship as v1.3.1.1 | v1.3.1.0 is on `origin/main`, and the changelog contract's build bump covers a same-day fix on a published version |
| Leave the playbook scenario for later | Four automated tests cover the stage contract. A scenario adds a numbered file, its index rows and both ranges |
| Leave the routing gap out | The critic reproduced the misroute with no flat-layout wording, and the range touched no routing input |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Overlay suite, final state | PASS: tests 590, pass 590, fail 0, exit 0. Baseline 585 of 585 |
| Independent review of the engine change | One P1 confirmed and fixed: a top-level link kept by kind and reached by another link threw `EEXIST`. Two tests added, and each fails on the reviewer's broken engines |
| Link tests on the engine at `caa6504e33f` | FAIL as intended: 2 of 2 fail with `RESULT: BLOCKED` |
| Sibling test on a mutant with the `repin-runs` exclusion off | FAIL as intended: fail 1 |
| `quality-gate.cjs` and `check-comment-hygiene.sh` on both code files | PASS: exit 0 for each |
| `validate_document.py` on the ten edited docs | PASS: 0 issues each |
| `check_changelog_shape.py` on v1.3.1.1, v1.3.1.0 and v4.3.0.0 | PASS: each prints `pass=1 fail=0` |
| `check-release-coverage.cjs` on the alignment scope | PASS: `missing=0`, exit 0 |
| `recheck.cjs` on the alignment run | `resolved=1 still_open=0 new=0 needs_review=8`. A-1 and X-1 are closed by the link tests, A-2 by the sibling test, C-1 by the coverage check, B-1 and D-1 by the wording search. B-2, the missing playbook scenario, and D-2, the re-pin routing, stay open and are planned in `005-review-remediation/004-open-items`. The one resolved item is BAT-01, the release-coverage battery row `S6-release-coverage`, which now passes |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No manual scenario covers the repository-root stage.** The automated stage tests cover it. A new `SKD-015` scenario is the follow-up.
2. **A link into past run records brings them into a sibling stage.** A link outranks the stage's select, so the records are copied. No known overlay folder holds such a link, and the doc comment says so.
3. **Repository-root re-pin requests can route to the status row.** This predates the stage work. Name `/doctor:overlay repin` in the request until the routing gets its own fix.
<!-- /ANCHOR:limitations -->

---
