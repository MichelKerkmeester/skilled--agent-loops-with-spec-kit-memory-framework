---
title: "Implementation Plan: Fresh review fixes: seven overlay engine findings"
description: "Seven local fixes in overlay-engine.cjs, each proved by one new node:test that fails on the engine before the fix: a capture rebuild check, a folder-emptied-by-deletes test in the re-pin guards and backup, a link output in the directory planner, a mode comparison in the planners and the classifier, a duplicate-key refusal on the edit path, a backup-failure tail, and the manifest load moved inside the lock."
trigger_phrases:
  - "fresh review fixes plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Fresh review fixes: seven overlay engine findings

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS |
| **Framework** | None |
| **Storage** | `sync-state.json`, `overlay-manifest.json` and `repin-runs/<id>/` in the overlay folder |
| **Testing** | `node --test` |

### Overview
Every change sits in `.skilled/commands/doctor/scripts/overlay-engine.cjs` and stays inside the function that owns the defect. Each finding gets one test in the overlay suite, written first and run against the unchanged engine to see it fail for the finding's reason. The whole suite then has to print `fail 0` with 600 plus the new tests.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `node --test overlay-engine-*.test.cjs doctor-overlay-contract.test.cjs`, run from `.skilled/commands/doctor/scripts/tests/`, prints `fail 0` and a count of 600 plus the new tests
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Local fixes, one per finding.

### Key Components
- **`captureUnderLock`** (finding 1): after it extracts a marked block, it rebuilds the file the way the marked-section planner would around that block. When the rebuild differs from the live text, it refuses and names the lines to move. Without the check the capture records a hash that the next apply overwrites with less text.
- **`unownedDrift`, `treeShapeProblems`, `writeBackup`** (finding 2): one helper says whether a live folder holds nothing the run does not delete. Each of the three treats such a folder as upstream's at a path upstream now ships as a file or link. The delete-then-copy order in `repinWrites` and `pruneEmptyParents` already clears the folder, and a backup entry marked missing lets the rollback remove the new file and restore the old files.
- **`planDirectoryOverlay` and `analyze`** (finding 3): a live link the source does not ship gets an output with no desired bytes, read by its link target, so the classifier gives it the same verdict as a person's file. `captureUnderLock` copies such a link into the source as a link.
- **`writeFile`, the planners and `classifyDestination`** (finding 4): an output that names a mode is compared on mode as well as bytes, and `writeFile` applies a given mode with `chmod`, so an existing destination takes it too.
- **`planOperation`** (finding 5): the edit path is walked with a member lookup that throws when a key appears more than once. The json-entry planner already turns a thrown reason into a refused destination, and `jsonEntryRemedy` gets the matching `Next:` line.
- **`repinUnderLock` tail and `writeBackup`** (finding 6): the rollback line prints only when a backup exists, a backup failure removes its run folder, and the backup refusal names `repin.exclude` only for a path the copy touches, and a move-aside for any other.
- **`commandApply`, `commandCapture`, `commandAdopt`** (finding 7): `loadManifest` moves inside the `withLock` callback, as `commandRelayout` already does.

### Data Flow
Each command still reads the manifest and the state, plans every overlay, classifies each output and writes under the lock. The fixes change only what a plan emits for a link and a mode, which outputs count as in sync, and when the manifest is read.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the 600-test baseline, the starting `git status --short` and a copy of the engine before any edit. Implementation adds each finding's test, sees it fail on the unchanged engine, then makes the fix. Verification reruns the seven tests, the whole suite and the sk-code checks, and validates this folder strict. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each new test is run alone against the unchanged engine first, and its failing line is copied into `tasks.md`. The finding 7 test runs in process: it wraps `fs.openSync` so that taking the lock first rewrites the manifest, which stands in for a writer that finished between the read and the lock without a timing race. After all seven fixes, the whole suite runs once from the final state.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None. No new file, module or package. Restraint pass: each fix extends the function that owns the defect, and the one new helper, the folder-emptied test, has three callers. `mkfifo` and `git` are already used by the overlay suites.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: an overlay command in a consumer project refuses or writes where it did before this change, and the cause traces to one of the seven fixes. Revert the commit that holds this packet. No state or manifest format changes, so nothing written by the new engine needs undoing.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

No `review/review-report.md` exists for this packet: the findings came from the operator's brief and each was re-read in the engine before planning.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `captureUnderLock` marked-section branch | Copies the block, records the whole file's hash | Update | The finding 1 test |
| `planMarkedSectionOverlay` | Rebuilds `head + block` without an anchor, `head + block + rest` with one | Unchanged, the rebuild the capture now mirrors | The finding 1 test and the placed-block capture tests |
| `unownedDrift`, `treeShapeProblems`, `writeBackup` | Refuse a folder where upstream ships a file or link | Update | The finding 2 tests |
| `repinWrites`, `pruneEmptyParents`, `rollbackUnderLock` | Delete, then copy; the rollback removes created paths, then restores | Unchanged, they already carry the new shape | The finding 2 tests' rollback step |
| `planDirectoryOverlay` undesired-path loop | Gives a file an output, a link none | Update | The finding 3 test |
| `planSkillRootOverlay` undesired-path loop | Same gap for a link under a replaced subtree | Unchanged, noted | Named in `implementation-summary.md` |
| `writeFile`, `planFileOverlay`, `planDirectoryOverlay`, `planMarkedSectionOverlay`, `planJsonOverlay`, `planSkillRootOverlay`, `classifyDestination` | Compare bytes only; mode applies on create only | Update | The finding 4 test and the whole suite |
| `planOperation` paths and `jsonEntryRemedy` | Take the first member of a key | Update | The finding 5 test |
| `nodeAtPath` callers outside `planOperation` (manifest edits, pinned cross-check) | Same first-member lookup | Unchanged, noted | Named in `implementation-summary.md` |
| `repinUnderLock` tail, `writeBackup` refusal | Print a rollback line without a backup; name `repin.exclude` for every path | Update | The finding 6 test |
| `commandApply`, `commandCapture`, `commandAdopt` | Load the manifest before `withLock` | Update | The finding 7 test |
| `commandStatus`, `commandGuard`, `commandPreCommit`, `repinRun` | Read the manifest without a lock and write nothing to the tree, or reload it under the lock | Unchanged, not writers under this lock | `rg -n "loadManifest\(" overlay-engine.cjs` |
| `.skilled/commands/doctor/overlay.md` step 16 | Promises the rollback line only after a backup | Unchanged unless the fix makes it untrue | Reread after the fix |

Required inventories:
- Same-class producers: `rg -n "const manifest = loadManifest\(ctx\);" overlay-engine.cjs` lists every early load. `rg -n "Buffer.compare\(existing.buffer, wanted.buffer\)|expected === currentText|Buffer.compare\(current, desired\)" overlay-engine.cjs` lists every bytes-only no-write test.
- Matrix axes for finding 2: the new upstream shape (file or link) by whether the folder holds a path the run does not delete. Rows: file, link, and a project file left in the folder, which must still refuse.
- Algorithm invariant for finding 1: a capture records the live hash only when apply, given the captured block, writes exactly the live text.
<!-- /ANCHOR:affected-surfaces -->

---
