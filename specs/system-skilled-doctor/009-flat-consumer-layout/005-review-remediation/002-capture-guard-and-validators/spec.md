---
title: "Feature Specification: Phase 2: capture-guard-and-validators"
description: "The capture token guard tests the whole path, so a checkout under a folder whose name holds token cannot capture. Around it, two path validators accept what their siblings refuse, the adopt allowlist is untested, a marked-section capture ends in a raw throw and pre-commit prints a remedy adopt refuses."
trigger_phrases:
  - "capture guard and validators"
  - "phase 2 capture guard and validators"
  - "capture token guard ancestor folder"
  - "protectedPaths backslash null byte"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: capture-guard-and-validators

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 4 |
| **Predecessor** | 001-capture-state-write |
| **Successor** | 003-overlay-docs |
| **Handoff Criteria** | Every new or extended test failed on the engine before its fix and passes after, R1-P2-001 is closed with the probe output, and the overlay suite prints `fail 0` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the review remediation for the overlay-engine deep review.

**Scope Boundary**: Findings R1-P1-002, R1-P2-001, R1-P2-002, R3-P2-001, R4-P2-001, R5-P2-001 and R8-P2-002 of `../../004-alignment-remediation/review/review-report.md`, in `overlay-engine.cjs`, its tests and the two `references/overlays.md` sentences those findings change.

**Dependencies**:
- Phase 1 is merged first, because both phases edit `captureUnderLock`.

**Deliverables**:
- Six findings fixed with tests that fail before each fix, and R1-P2-001 closed with probe evidence and no code change.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`isCaptureRestricted` refuses any value whose whole path holds `token` (`overlay-engine.cjs:4374`), and the second call passes the canonical absolute live path (`:6142-6143`), so every `directory` or `skill-root` capture under a token-named ancestor folder is refused, though the read guard keys on the file name. Next to it, `protectedPathsFor` accepts a backslash, a null byte and a Windows absolute path that `resolveRemoveRootPath` refuses, and `loadState` checks map keys only in `files`. `isRefusedAdoptName` is not exported, so the guard table cannot assert the adopt allowlist. A marked-section destination restored to its base copy reads `live-edited` without `pinnedSha256`, and the capture that status then prints ends in a raw throw. `pre-commit` offers `apply --adopt` for names adopt refuses.

### Purpose
Each guard and validator gives the answer its sibling and its doc give, and each refusal names a remedy that works.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ TMPDIR=<a folder named tokenizer-ws> node --test scratch/token-and-case-probe.test.cjs   (engine at 810f29a2818)
CAPTURE relative code=2 refuse: protected capture path: directory-live/readme.md |   the live file resolves to a protected path, which may hold a credential, so capture never copies it
BELOW STATUS code=1 escapes=false
ROOT-CASE STATUS code=1 escapes=false

$ node -e '<require overlay-engine.cjs, call the exported guards>'
isRefusedAdoptName export: undefined
tokenizer ancestor, canonical path: true
in-tree design-tokens folder: true
read guard on same file: false

$ node --test scratch/state-key-probe.test.cjs   (an applied sync fixture whose state map gains the key ../escape)
FILES code=2 [overlay-engine] sync-state.json has an invalid file entry: ../escape
LINKS code=0 no state refusal

$ node --test scratch/marked-section-repro.test.cjs   (marked-block without pinnedSha256, applied, then marked.md restored to its base copy)
STATUS code=1
live-edited marked.md  (overlay: skilled-overlays/marked/block.md)  fix: node .skilled/commands/doctor/scripts/overlay-engine.cjs apply --capture marked.md
CAPTURE code=2
[overlay-engine] live file is missing the begin marker
```
The `protectedPaths` gap is from the predicate at `overlay-engine.cjs:4318-4320` run in `node -e`: it accepts `..\..\secrets\github-token.txt` and `a\0b`. The `pre-commit` remedy is from reading `:8323` (no env-name exemption), `:8813` (the `apply --adopt` line) and `:8056-8058` (adopt refuses env names).
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Make `isCaptureRestricted` test the token rule with `isTokenName`, the file-name predicate the read guard uses (R1-P1-002).
- Refuse a `protectedPaths` value with a backslash, a null byte or a Windows absolute path, and refuse an unsafe map key in `links`, `items`, `sets` and `keys` the way `files` refuses one (R3-P2-001, R1-P2-002).
- Export `isRefusedAdoptName`, assert its allowlist in the guard table and name the seven extensions in `references/overlays.md` (R4-P2-001).
- Read a marked-section destination that holds the entry's base copy as waiting for apply, and turn a missing-marker capture into a `refuse:` line with a `Next:` line (R5-P2-001).
- Print only the `git restore --staged` remedy in `pre-commit` for a path adopt refuses (R8-P2-002).
- Close R1-P2-001 with the probe output and no code change.

### Out of Scope
- One shared secret-name predicate across the five sites. Once the capture guard uses `isTokenName`, the three remaining criteria are three policies: the exact-path set for reads, the entry scope for captures and the extension allowlist for adopt. A shared layer would couple them.
- Exempting env-named keys from `pre-commit`, as the audit judge does. That would let a staged change to a vendored env-named file pass `strictWrites` unreviewed.
- A capture given an absolute path spelled in another case than `--root`. The probe printed `refuse: path is not an overlay destination` there. It is not the escape the review recorded, and it is named here as a follow-up.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | `isCaptureRestricted`, `protectedPathsFor`, `loadState`, the marked-section classifier, the capture marker refusal, the `pre-commit` remedy, the export list |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` | Modify | Token-folder capture, guard table rows, state map keys, two marked-section tests |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-fixes.test.cjs` | Modify | Backslash and null-byte `protectedPaths` rows |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-strict-writes.test.cjs` | Modify | The `pre-commit` remedy for a refused name |
| `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modify | The adopt extensions at `:359` and the `protectedPaths` refusals at `:199` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A capture refuses a token-named file by its name and never by a folder above it | A new sync test captures `design-tokens/readme.md` under a `directory` entry, by relative and by absolute path, and exits 0. The guard table asserts `false` for an absolute path under a `tokenizer-service` ancestor and for `tokens/readme.md`, and still `true` for `tokens.css` under a walked entry. Both fail before the fix |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | `protectedPaths` refuses what `resolveRemoveRootPath` refuses | The `protectedPaths` refusal test gains `..\\..\\secrets\\github-token.txt` and a null-byte value, each `status` exits 2 naming `protectedPaths`, and the extended test fails before the fix |
| REQ-003 | `loadState` refuses an unsafe key in every map | A new test writes `../escape` into `links`, `items`, `sets` and `keys` in turn, and each `status` exits 2 naming the state file. It fails before the fix |
| REQ-004 | The adopt allowlist is exported, asserted and documented | The guard table asserts `isRefusedAdoptName` is `false` for a token-named file with each of `.md`, `.css`, `.ts`, `.js`, `.cjs`, `.mjs`, `.svelte` and `true` for `api-token.json` and `.env.local`. `references/overlays.md` names the seven extensions |
| REQ-005 | A marked-section base copy waits for apply, and a missing marker is a refusal | One new test restores `marked.md` to its base copy on an entry without `pinnedSha256`, and `status` prints no `live-edited` line and `apply` exits 0 with the block back. A second deletes the markers by hand, and the capture exits 2 with a `refuse:` line and a `Next:` line. Both fail before the fix |
| REQ-006 | `pre-commit` names only a remedy that works | A new test stages a change to an unowned `.env.sample` and `api-token.json`, and the refusal prints `restore --staged` for each and no `apply --adopt`. It fails before the fix |
| REQ-007 | R1-P2-001 is closed with evidence | `scratch/token-and-case-probe.test.cjs` prints `escapes=false` for both case probes, and `implementation-summary.md` quotes it |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 598`, `fail 0`, six new tests on phase 1's 592. The sixth proves a state file keyed by a `./`-prefixed manifest destination loads again.
- **SC-002**: Each new or extended test recorded a failure on the unchanged engine before its fix.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 1 edits the same function, `captureUnderLock` | A merge conflict if both phases run at once | Start this phase after phase 1 is merged |
| Risk | The capture guard loosens: a non-token file under a token-named folder is now captured | Med | The file name still decides, as for reads, and `.env` names stay refused. The table keeps every token-named file row `true` for a walked entry |
| Risk | A stricter `loadState` refuses a state file the engine itself wrote | Med | `listedRecords` keys `items`, `sets` and `keys` by the manifest `destination` (`overlay-engine.cjs:5763`), and `stateAfterWrites` keys `links` by the layout link `path` (`:5797`). The whole suite writes state in many runs and must still print `fail 0`, and a refusal keeps the existing `git restore` remedy |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Does R1-P2-001 hold? Decision: no, not as recorded. A case-mismatched destination below the root and a `--root` spelled in another case both ran with no `escapes the sync root` line, because `relativeKey` always gets a path built from `ctx.root`. It closes with that evidence.
- Should the guard table's `tokens/readme.md` row flip from `true` to `false`? Decision: yes. `references/overlays.md:185` states the rule for a file whose name holds `token`, and the read guard already allows that path.
- Which `pre-commit` fix, exemption or remedy line? Decision: the remedy line, so the gate still refuses the change and names the one command that works.
<!-- /ANCHOR:questions -->

---
