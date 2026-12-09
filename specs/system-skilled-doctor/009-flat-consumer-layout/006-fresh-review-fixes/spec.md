---
title: "Feature Specification: Fresh review fixes: seven overlay engine findings"
description: "A fresh read-only review of the overlay engine found two P1 and five P2 defects: a marked-section capture loses text written after the block, a re-pin refuses an upstream folder that became a file, apply deletes a person's link and ignores mode changes, a duplicated JSON key hides an edit, a failed backup prints a dead rollback line, and three commands read the manifest before the lock. This packet fixes all seven, each with a test that fails first."
trigger_phrases:
  - "fresh review fixes"
  - "fresh review fixes seven overlay engine findings"
  - "marked section capture drops text after block"
  - "repin folder becomes file upstream"
  - "overlay apply mode only change"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Fresh review fixes: seven overlay engine findings

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 6 |
| **Predecessor** | 005-review-remediation |
| **Successor** | None |
| **Handoff Criteria** | Each of the seven new tests fails on the engine before its fix and passes after, and the overlay suite prints `fail 0` with 600 plus the new tests |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the flat consumer layout packet. Its sibling `005-review-remediation` fixed an earlier review of the same engine.

**Scope Boundary**: `.skilled/commands/doctor/scripts/overlay-engine.cjs`, the overlay test files under `.skilled/commands/doctor/scripts/tests/`, and `.skilled/commands/doctor/overlay.md` only where its text would stop being true. The seven engine findings of a fresh read-only review, given to this packet by the operator. The other seven findings of that review live in another repository's packet.

**Dependencies**:
- None. No other phase has to finish first.

**Deliverables**:
- Seven engine fixes, one new test per finding that fails on the unchanged engine, and a green overlay suite.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The engine loses or refuses work in seven places. A marked-section capture copies only the block but records the whole live file's hash, so the next apply drops text a person wrote after the end marker and exits 0. A re-pin refuses an upstream commit that turns a folder into a file or a link, with a refusal line that is false. Inside a directory overlay, apply deletes a link a person added without a word, and it never carries a permission-only change to a destination that exists. A `set` on a key the live JSON holds twice edits the first copy while readers use the last. A re-pin that fails in its backup step prints a rollback line that then refuses. And `apply`, `apply --capture` and `apply --adopt` read the manifest before they take the lock.

### Purpose
Each of the seven paths either does the right thing or refuses with a remedy that works, and a test proves it against the engine as it stood before.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node probes/p2.cjs overlay-engine.cjs   (marked block applied, then edited inside the block, with "## My notes" added after the end marker)
--- capture
exit=0
captured doc.md
fragment now: "<!-- BEGIN -->\nnew block\n<!-- END -->\n"
--- apply
exit=0
1 changed
doc after apply: "# Header\n\n<!-- BEGIN -->\nnew block\n<!-- END -->\n"

$ bash probes/p3.sh overlay-engine.cjs   (upstream C1 ships .skilled/x/a.txt, C2 replaces it with a file .skilled/x)
refuse: unowned .skilled/x is not in the old pin, and the tree holds its own copy there
exit=2

$ node probes/p1.cjs overlay-engine.cjs   (directory overlay; a person adds live/my-link, the overlay edits readme.md, then chmod 755 on the source run.sh)
--- apply
exit=0
1 changed
link still there? false
--- status after chmod +x on source
exit=0
RESULT: PASSED
--- apply
exit=0
0 changed
dest mode 644 src mode 755

$ node p5.cjs overlay-engine.cjs   (live settings.json holds "mode" twice; the entry set sets mode to "ours")
live after apply: "{\n  \"mode\": \"ours\",\n  \"mode\": \"b\"\n}\n"
JSON.parse(live).mode = b
--- status
exit=0
RESULT: PASSED

$ bash probes/p4.sh overlay-engine.cjs   (a FIFO at a regenerate output path, then the rollback the run printed)
error: refusing to back up gen.fifo, which is not a file or a link
  Next: add "gen.fifo" to repin.exclude in overlay-manifest.json, then rerun the re-pin
rollback: node .skilled/commands/doctor/scripts/overlay-engine.cjs repin --rollback 20261209T071439Z-6ad435 --root /tmp/ovl-repin-j8VIWB/tree
refuse: no backup for run 20261209T071439Z-6ad435 in skilled-overlays/repin-runs

$ rg -n "const manifest = loadManifest\(ctx\);" -A1 overlay-engine.cjs | rg "withLock"
6020-  return withLock(ctx, 'overlay-engine apply', () => applyUnderLock(ctx, manifest), options);
6251-  return withLock(ctx, 'overlay-engine capture', () => captureUnderLock(ctx, manifest, inputPath), options);
8290-  return withLock(ctx, 'overlay-engine adopt', () => adoptUnderLock(ctx, manifest, inputPath), options);
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Refuse a marked-section capture when the live text outside the block differs from what apply would rebuild around the captured block, with a remedy line.
- Let a re-pin replace a folder with the file or link upstream now ships there, when the run deletes every entry under that folder.
- Make a link a person adds inside a directory overlay read as `live-edited` and stop apply, and let capture copy it into the overlay as a link.
- Make status and apply see and fix a mode difference, for a source's mode and for the manifest's per-entry `mode`.
- Refuse a JSON entry-set operation whose path crosses a key the live document holds more than once.
- Print a re-pin rollback line only once a backup exists, remove the run folder a failed backup leaves, and give a backup refusal a remedy that works for the path it names.
- Load the manifest inside the lock for `apply`, `apply --capture` and `apply --adopt`.

### Out of Scope
- The other seven findings of the same review. They belong to another repository and its own packet.
- The skill-root planner's own link handling, the stage manifest read in `repinRun`, and any other defect seen in passing. Each is noted in `implementation-summary.md` and left alone.
- A version bump or changelog entry. The parent session decides that at commit time.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | The seven fixes |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` | Modify | Tests for the marked-section capture, the foreign link and the mode change |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | Modify | Tests for the folder that becomes a file or a link, and for the failed backup |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs` | Modify | Tests for the duplicated JSON key and the manifest read inside the lock |
| `.skilled/commands/doctor/overlay.md` | Modify only if needed | Only where a step's text would stop being true |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A marked-section capture never records a live file whose outside text apply would drop | With text after the end marker, `apply --capture` exits 2, prints a `Next:` line, and leaves the overlay fragment and the live file as they were. After the text moves inside the block, capture exits 0 and the next apply keeps it. The test fails on the unchanged engine |
| REQ-002 | A re-pin takes an upstream folder that became a file or a link | With every file under the folder unchanged from the old pin, `repin` exits 0, the tree holds the new file or link, and `repin --rollback <run>` puts the folder back. The test fails on the unchanged engine, for both shapes |
| REQ-008 | The overlay suite stays green | `node --test overlay-engine-*.test.cjs doctor-overlay-contract.test.cjs` from the tests folder prints `fail 0`, and its test count is the 600 baseline plus the new tests |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | A person's link inside a directory overlay stops apply | `status` prints `live-edited` for the link and exits 1, `apply` exits 1 and leaves the link, and `apply --capture <link>` copies it into the overlay source as a link. The test fails on the unchanged engine |
| REQ-004 | A mode difference reaches the destination | After `chmod 755` on a directory source file, and after a changed manifest `mode` on a file entry, `status` exits 1 and `apply` sets the destination's mode. The test fails on the unchanged engine |
| REQ-005 | A duplicated key on an edited JSON path is refused | `status` reports the destination as `cannot-apply` with a line naming the duplicated key, `apply` writes nothing, and the reason carries a `Next:` line. The test fails on the unchanged engine |
| REQ-006 | A failed backup prints no dead rollback line | A FIFO at a regenerate output makes the re-pin exit 2 with no `rollback:` line and no run folder left, and its remedy, followed, lets the rerun exit 0. The test fails on the unchanged engine |
| REQ-007 | `apply`, `apply --capture` and `apply --adopt` plan against the manifest as it stands once the lock is held | A test that rewrites the manifest while the lock is being taken sees each command act on the rewritten manifest. The test fails on the unchanged engine |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Run on the unchanged engine, every new test fails, each for its finding's reason, and the failing lines are recorded in `tasks.md`.
- **SC-002**: On the final engine the overlay suite prints `fail 0`, and its count is 600 plus the new tests.
- **SC-003**: `validate.sh` on this folder with `--strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Another live session edits this checkout | A stray write to its files would mix two changes | Touch only the files listed above, and compare `git status --short` at the end with the list taken at the start |
| Risk | The mode check makes a destination whose mode drifted read as `overlay-edited` | Med | Compare mode only where an output names one, apply it with `chmod` so umask never bends it, and run the whole suite |
| Risk | The engine keeps no record of the links a directory overlay writes, so a link the source stops shipping reads as a person's link | Low | Apply stops instead of deleting, which is the rule that apply removes only its own output. The case is named in `decision-record.md` |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Edit the last copy of a duplicated JSON key, or refuse? Decision: refuse, recorded as ADR-001 in `decision-record.md`.
- Which findings does this packet hold? Decision: the seven engine findings, all fixed now, P1 and P2 alike (operator).
<!-- /ANCHOR:questions -->

---
