---
title: "Implementation Summary"
description: "The overlay engine no longer loses text after a captured marked block, re-pins a folder upstream turned into a file or link, stops on a person's link, carries mode changes, refuses a duplicated JSON key, prints no dead rollback line and reads the manifest under the lock. Eleven new tests failed on the old engine and pass now."
trigger_phrases:
  - "fresh review fixes implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/006-fresh-review-fixes"
    last_updated_at: "2026-12-09T08:15:48Z"
    last_updated_by: "generate-context"
    recent_action: "Second review approved; review fixes landed, suite 613 of 613"
    next_safe_action: "Commit the engine fixes on main and push to origin"
    packet_purpose: "Purpose: Each of the seven paths either does the right thing or refuses with a remedy that works, and a test proves it against the engine as it stood before."
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs"
    session_dedup:
      fingerprint: "sha256:f3ca6cfe12e670f7321751d26af32aadeae9559a1473968cb564ff9ecb2bdb73"
      session_id: "scaffold-006-fresh-review-fixes"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "2c68a594-358c-4faa-8f6d-9d779e248ea9"
      workspace: "/Users/michelkerkmeester/MEGA/Development/Skilled"
      savedAt: "2026-12-09T08:15:48Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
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
| **Spec Folder** | 006-fresh-review-fixes |
| **Status** | Complete |
| **Completed** | 2026-12-09 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The seven overlay engine paths the fresh review found now either do the right thing or refuse with a remedy that works. A marked-section capture refuses when the live file holds text the next apply would drop, a re-pin takes a folder upstream turned into a file or a link, apply stops on a link a person added and carries a mode change, a duplicated JSON key is refused, a failed backup names no rollback, and `apply`, `apply --capture` and `apply --adopt` read the manifest once the lock is held.

### Fresh review fixes: seven overlay engine findings

- **Marked capture.** `captureUnderLock` rebuilds the file around the captured block with `rebuildAroundBlock`, the helper the marked-section planner now uses too, and refuses when the rebuild is not the live text. The refusal names the end marker and says to move the text inside the block or above the begin marker.
- **Folder to file or link on a re-pin.** `isFolderEmptiedByDeletes` says whether a live folder holds nothing but paths the run deletes. `unownedDrift` and `treeShapeProblems` accept such a folder, and `writeBackup` records it as a path the run creates, so the rollback removes the new file or link and restores the old files. A folder that also holds a project file is still refused.
- **A person's link in a directory overlay.** The planner gives an undesired live link the same removal output a file gets, and `analyze` reads it by its target. With no record and no matching upstream link it is `live-edited`, apply stops, and `apply --capture` copies it into the source as a link.
- **Mode.** `writeFile` sets a named mode with `chmod` after the write. Every planner whose output names a mode writes when only the mode differs, `classifyDestination` calls such a destination `overlay-edited`, and a skill-root retained file keeps its own live mode.
- **Duplicated JSON key.** Every key an entry-set operation walks or writes goes through `soleMember`, which throws `key "<path>" appears N times` for a repeated key. `jsonEntryRemedy` adds the `Next:` line.
- **Failed backup.** The rollback line prints only when a backup exists, a run that failed in its backup step removes its run folder and reports no run id, and a backup refusal names `repin.exclude` only for a path the copy touches, and a move-aside for a path the overlays or the regenerate steps write.
- **Manifest under the lock.** `commandApply`, `commandCapture` and `commandAdopt` call `loadManifest` inside the `withLock` callback, as `commandRelayout` already did.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modified | The seven fixes |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` | Modified | Tests for the marked capture, the person's link and the mode change |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | Modified | Tests for the folder that becomes a file or a link, the folder that still holds a project file, and the failed backup |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs` | Modified | Tests for the duplicated key and the manifest read under the lock |
| `../spec.md` | Modified | Phase map row for this child |
| `spec.md`, `plan.md`, `tasks.md`, `decision-record.md`, `implementation-summary.md` | Created | This packet |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Tests first. The suite baseline was 600 of 600, exit 0. All eleven new tests were written, then run on the unchanged engine, where ten failed for their finding's reason and the one guard test, a folder that still holds a project file, passed as it should. They were run again at the end against a copy of the engine at HEAD through `OVERLAY_ENGINE_UNDER_TEST`, with the same ten failures. Each fix then went in and its tests passed. The lock tests run the engine in process and wrap `fs.openSync`, so taking the lock rewrites the manifest; that stands in for a writer that finished between the read and the lock without a timing race.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Refuse a duplicated JSON key rather than edit its last copy | No copy is unambiguously the one to change, and the engine already refuses an anchor that matches twice. ADR-001 in `decision-record.md` |
| Judge an undesired directory link like an unrecorded file | The engine records no hash for the links a directory source ships, so it cannot prove a link its own; stopping keeps the rule that apply removes only its own output. ADR-002 |
| Check the capture against the planner's own rebuild | One helper serves both, so the capture cannot drift from what apply writes |
| A backup refusal names `mv` for a path the overlays or regenerate steps write | `repin.exclude` drops only copied paths, so the old remedy could not work there; the test follows the new remedy and the rerun exits 0 |
| Split the lock test into three | Each command gets its own fail-first proof; a single test stopped at the first command |
| No edit to `.skilled/commands/doctor/overlay.md` | Step 16 already promised the rollback line only after a backup, which is now true; no other step changed meaning |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Suite baseline before any edit | `tests 600`, `pass 600`, `fail 0`, exit 0 |
| The eleven new tests on the unchanged engine | `tests 11`, `pass 1`, `fail 10`, exit 1; each failing line is in `tasks.md` T003 to T015 |
| The eleven new tests after the fixes | `tests 11`, `pass 11`, `fail 0` |
| Reviewer probes p1 to p4 and the duplicated-key probe on the fixed engine | Each shows the fixed behavior; detail in `tasks.md` T017 |
| `quality-gate.cjs --files <file>`, one call per changed code file | `"gate": "NO_BLOCKER_FOUND"`, exit 0, for all four files |
| `check-comment-hygiene.sh <file>` run directly | No output, exit 0, for all four files |
| `verify_alignment_drift.py --root .skilled/commands/doctor/scripts` | `[alignment-drift] PASS`, `Errors: 0` |
| Post-execution `@review`, first pass | REQUESTED_CHANGES, advisory 88/100: one P1, the repeated-key guard stopping at an array index, and two P2s. The P1 and the link-remedy P2 were fixed with fail-first tests (T022) |
| Post-execution `@review`, second pass | APPROVED, advisory 92/100, no P0 or P1. Its decimal-mode P2 was fixed with a fail-first test (T023) |
| Suite on the final state | `tests 613`, `pass 613`, `fail 0`, exit 0; the delta from the baseline is the thirteen new tests |
| `validate.sh <this folder> --strict`, after the final continuity save refreshed `graph-metadata.json` | `Errors: 0`, `RESULT: PASSED`, with one `LEVEL_MATCH` warning: a decision record in a Level 1 packet |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A person's chmod inside a directory or skill-root overlay is reverted by apply.** Every output there carries the source's mode and the state records none, so status reads the change as `overlay-edited`. Recording the applied mode in the state would tell the two apart; set the mode in the overlay source instead until then.
2. **A link a directory source stops shipping now stops apply once.** The engine has no record of the links it wrote, so that link reads as `live-edited`. Status now offers `rm <path>` beside capture for a link, because capture would put such a link back into the source.
3. **Left alone, seen in passing.** The skill-root planner still deletes a person's link under a replaced folder without a word. `nodeAtPath` outside the entry-set operations, such as the manifest edits and the pinned cross-check, still takes the first copy of a repeated key. A json-entry refusal on a tree with no state reads as `live-edited` with a capture fix that capture then refuses; the `MISS` line under it names the real reason. `repinRun` reads the manifest before the lock for the stage, then reads it again under the lock.
4. **A dotenv-named refusal outside the copy group gives the wrong reason.** A regenerate output or overlay destination with a dotenv name is refused for its name, but the line says the backup keeps only files and links. The printed move-aside fix still works, and the old file stays at its `.keep` name. A test needs a fixture with that name, which the repository's env-secret guard blocks, so the fix waits for a test that can run.
5. **A decimal mode still sets a new file's create mode.** `writeFile` passes the raw number to the create call, as it did before this packet. Only the chmod of an existing file now skips a number above 0o777.
6. **The trigger index is stale for this packet's phrases.** The continuity writer said so; the parent session rebuilds it with the commit.
<!-- /ANCHOR:limitations -->

---
