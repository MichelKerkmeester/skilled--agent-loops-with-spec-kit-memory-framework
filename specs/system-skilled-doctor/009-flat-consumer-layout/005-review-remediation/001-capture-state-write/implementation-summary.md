---
title: "Implementation Summary: 001-capture-state-write"
description: "A capture now keeps the keys record and a pending regeneration in sync-state.json, so it no longer erases key provenance or turns a failing REGEN status into a pass."
trigger_phrases:
  - "capture state write implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/001-capture-state-write"
    last_updated_at: "2026-12-08T19:23:15Z"
    last_updated_by: "generate-context"
    recent_action: "Planned the capture state write fix and its two failing-first tests"
    next_safe_action: "Run /speckit:implement on this folder, starting with T001"
    packet_purpose: "Purpose: A capture changes only the captured destination's hash in the state file, and the pin when no state existed, and every other field `loadState` reads survives it."
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-005-001-capture-state-write"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "2068a5ed-f6bf-404b-9937-f6e9c21df029"
      workspace: "/Users/michelkerkmeester/MEGA/Development/Skilled"
      savedAt: "2026-12-08T19:23:15Z"
      locatorKind: "transcript_path"
      version: 1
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
| **Spec Folder** | 001-capture-state-write |
| **Completed** | 2026-12-08 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

`apply --capture` now hands the state writer everything `loadState` read, with only the captured destination's hash changed, and the pin when no state file existed. The recorded `setKeyOnItem` keys and a pending regeneration survive a capture, so a later drop of an added key can still take it back, and `status` keeps failing with a `REGEN    pending:` line until an apply reruns the step.

### 001-capture-state-write

The `writeStateIfChanged` call at the end of `captureUnderLock` spreads the loaded state and overrides `pin` and `files`. `writeStateIfChanged` is unchanged: it builds the file body from the fields it names, so the extra `schemaVersion`, `loadedVersion` and `exists` fields of the spread never reach the file. No guard code was touched.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modified | `captureUnderLock` state write keeps the loaded state, with a comment stating why |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` | Modified | New test `capture keeps the setKeyOnItem keys an apply recorded` |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs` | Modified | New test `capture keeps a regeneration a failed apply left pending` |
| `spec.md`, `plan.md`, `tasks.md`, `implementation-summary.md` | Modified | Status, Definition of Done, task evidence and this summary |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Tests first. The suite baseline was 590 of 590, exit 0. Both new tests were added and run on the unchanged engine, where each printed `fail 1`: the sync test found `keys` undefined after the capture, and the ux test saw `status` exit 0 with `RESULT: PASSED`. The engine call site was then changed and both tests passed. The ux test also proves the rerun: its last step swaps the failing step for one that writes `regen-ran.txt` and exits 0, and asserts the next apply exits 0, the marker exists and `status` shows no `REGEN` line.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Spread the loaded state instead of adding `keys` and `regeneratePending` to the literal | A literal that names fields drops the next field anyone adds, which is how this defect happened. The two apply sites already pass every field |
| Write each test before the fix and run it on the unchanged engine | The tests call the engine through the CLI, so a run before the edit is the one proof that the tests catch the defect |
| The ux test checks a marker file the rerun step writes | Without it, a passing `status` after the final apply would also hold if the flag had been lost, so the marker is what proves the step ran again |
| No edit to `references/overlays.md` | `:75` and `:490` already state the invariant the code now keeps, so the code fix closes the doc-side finding |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Suite baseline before any edit | `tests 590`, `pass 590`, `fail 0`, exit 0 |
| New sync test on the unchanged engine | `fail 1`, exit 1, `AssertionError: the capture dropped the keys record`, `actual: undefined` |
| New ux test on the unchanged engine | `fail 1`, exit 1, `actual: 0`, `expected: 1`, status printed `RESULT: PASSED` |
| Both new tests after the fix | `tests 2`, `pass 2`, `fail 0`, exit 0 |
| `scratch/capture-state-repro.test.cjs` after the fix | `AFTER fields=schemaVersion,pin,files,sets,keys,regeneratePending` and `STATUS AFTER code=1 REGEN    pending: rebuild \| RESULT: FAILED` |
| `quality-gate.cjs --files <file>`, one call per changed code file | `gate: NO_BLOCKER_FOUND`, `exit_code: 0`, no findings, for all three files |
| `check-comment-hygiene.sh <file>`, one call per changed code file | No output, exit 0, for all three files |
| Suite on the final state | `tests 592`, `pass 592`, `fail 0`, exit 0; the delta is the two new tests |
| `validate.sh <this folder> --strict` | `Errors: 0  Warnings: 0`, `RESULT: PASSED`, after `repair-derived.cjs --apply` re-derived `graph-metadata.json` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No separate post-execution review.** The implement workflow's Step 7 dispatches `@review`. This build ran as a leaf worker that may not dispatch agents, so that review is left to the conductor.
2. **`check-comment-hygiene.sh` is a Python script.** It runs by direct execution; run through `bash` it fails with a syntax error before reading any file.
<!-- /ANCHOR:limitations -->

---
