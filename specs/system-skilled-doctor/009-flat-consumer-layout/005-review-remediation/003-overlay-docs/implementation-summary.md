---
title: "Implementation Summary: 003-overlay-docs"
description: "The router and the README name the engine's --guard and pre-commit entry points and the hooks that run them, the reference spells --guard as the engine does, the auditVendoredTree doc block sits on its function and 004-alignment-remediation's summary names all nine alignment ids."
trigger_phrases:
  - "overlay docs implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/003-overlay-docs"
    last_updated_at: "2026-12-08T19:30:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Phase planned from the overlay-engine deep review"
    next_safe_action: "Wait for phase 2 to merge, then run /speckit:implement on this folder"
    blockers: []
    key_files:
      - ".skilled/commands/doctor/overlay.md"
      - ".skilled/skills/system-skilled-doctor/README.md"
      - ".skilled/skills/system-skilled-doctor/references/overlays.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-005-003-overlay-docs"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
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
| **Spec Folder** | 003-overlay-docs |
| **Completed** | 2026-12-08 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A reader who starts at `/doctor:overlay` or the skill README now learns that the engine has two entry points outside the command. The `overlay-guard` hook runs `--guard <path>` before an agent's write, and a project's git commit hook runs `pre-commit`. Both docs use the names the engine accepts.

### 003-overlay-docs

The router got one plain sentence under its argument table. It names both entry points and the hook that runs each, then points at section 4 of `references/overlays.md`. A new contract test pins that sentence. The README's `/doctor:overlay` row names the same two entry points and links the overlay reference. In the reference, line 51 now spells `--guard`, the flag the engine parses, where it used to say `guard`, which the engine refuses with its usage block and exit 2.

In the engine, the `auditVendoredTree` doc block moved from above `unownedVendoredJudge` to above `auditVendoredTree`. No code changed. `004-alignment-remediation`'s recheck row now names B-2 and D-2 as open and planned in `005-review-remediation/004-open-items`, and BAT-01 as the one item the recheck resolved.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/overlay.md` | Modified | One sentence naming the two hook entry points |
| `.skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` | Modified | New test: the router names `--guard <path>` and `pre-commit` |
| `.skilled/skills/system-skilled-doctor/README.md` | Modified | The `/doctor:overlay` row names both entry points |
| `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modified | `guard` becomes `--guard` on line 51 |
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modified | The `auditVendoredTree` doc block moved onto its function |
| `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md` | Modified | The recheck row names all nine alignment ids |
| `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/graph-metadata.json` | Regenerated | `repair-derived.cjs` re-derived it after the summary edit |
| `tasks.md`, `plan.md`, `spec.md`, `implementation-summary.md` | Modified | Task evidence, Definition of Done and completion state |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The tasks ran in `tasks.md` order. The suite baseline came first. The new contract test failed with `fail 1` before the router edit and passed with `fail 0` after it. The engine and the `overlay-guard` hook were re-read before any sentence was written, so the docs describe the code after phases 1 and 2. That reading showed the `overlay-guard` hook runs `--guard`, not a git hook (`overlay-guard.cjs:95`). The recheck output in the alignment state folder confirmed which id was resolved before that row was written.

Not done: `/speckit:implement` step 7 dispatches `@review` for a post-execution gate. This run is a leaf worker that may not dispatch agents, so no review ran. Step 8, the continuity save, is left to the conductor, so the `_memory` block above still holds the planning values.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Name the entry points in prose, not in `_routes.yaml` | The contract test pins the overlay routes to three targets, and a hook entry point has no workflow for a route to load |
| Name the hook behind each entry point rather than calling both git hooks | The engine and the hook code show the `overlay-guard` agent write hook runs `--guard` and only `pre-commit` runs from a commit hook. The test title says "a hook runs" for the same reason, a small change from the title in `tasks.md` |
| Move the doc block unchanged | The task is a move. Its wording is out of scope, and the open question about it is listed below |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Overlay suite, baseline | PASS: `tests 598`, `pass 598`, `fail 0`, exit 0 |
| New contract test before the router edit | FAIL as intended: `fail 1`, exit 1, `` the router never names `--guard <path>` `` |
| Contract suite after the router edit | PASS: `tests 10`, `pass 10`, `fail 0`, exit 0 |
| `validate_document.py` on `overlay.md`, the README and `overlays.md` | PASS: `Total issues: 0` each, exit 0 |
| Doc block placement, `rg -n -B1` | PASS: ` */` at 8459 above `unownedVendoredJudge` and at 8514 above `auditVendoredTree`. The diff moves 11 lines and changes none |
| Nine alignment ids in `004-alignment-remediation`'s summary | PASS: 9 unique ids in the file and 9 on line 109 |
| `validate.sh --strict` on `004-alignment-remediation` | PASS: `Errors: 0  Warnings: 0`, `RESULT: PASSED` |
| `quality-gate.cjs --files` on the engine and the test | PASS: `NO_BLOCKER_FOUND`, 0 findings, none unverified, exit 0 |
| `check-comment-hygiene.sh` on each code file | PASS: no output, exit 0 for each |
| Overlay suite, final state | PASS: `tests 599`, `pass 599`, `fail 0`, exit 0. Delta +1, the new contract test |
| Post-execution `@review` dispatch | NOT RUN: a leaf worker may not dispatch agents |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The test count differs from the plan.** The plan expected 597 before and 598 after. Phase 2 landed one more test than planned, so the observed counts are 598 and 599.
2. **The presentation contract still spells `guard`.** `.skilled/commands/doctor/assets/doctor-overlay-presentation.txt:592` lists `` `status`, `apply`, `guard` and `pre-commit` ``. That file is outside this phase's scope, so it is recorded here and not changed.
3. **The moved doc block may overstate a re-pin.** It says an unowned drifted file waits for a re-pin to refuse the run. Section 4 of `references/overlays.md` says a re-pin refuses only the paths it copies or deletes, and never refuses others. That conclusion comes from reading the docs, not from a test. A re-pin test on a drifted path no re-pin copies would settle it.
<!-- /ANCHOR:limitations -->
