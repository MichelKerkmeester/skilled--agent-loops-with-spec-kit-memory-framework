---
title: "Feature Specification: Phase 6: spec-track-rename"
description: "The advisor skill now lives at system-skilled-advisor, but its spec track still sits at specs/system-skill-advisor. This phase moves the track and rewrites the path locators that name it, leaving the history inside it as written."
trigger_phrases:
  - "spec track rename"
  - "phase 6 spec track rename"
  - "rename the system-skill-advisor spec track"
  - "specs/system-skilled-advisor track move"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 6: spec-track-rename

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `worktrees/599-rename-skilled-advisor-spec-track` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 6 |
| **Predecessor** | 005-barter-overlay-and-cite-redirect |
| **Successor** | None |
| **Handoff Criteria** | `specs/system-skill-advisor` no longer exists, every packet in `specs/system-skilled-advisor` records its new path, and the recursive strict validate of the parent prints `RESULT: PASSED` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the rename of `system-skill-advisor` to `system-skilled-advisor`. Phases 001 to 005 renamed the skill and left `specs/` as frozen history. The operator then approved moving the spec track itself, and this phase carries that move.

**Scope Boundary**: the track folder, the path locators inside it, the track-root metadata, and the generated files that index the track.

**Dependencies**:
- The skill rename on `main` (merge `4e9db2e0a1b`), so the track name matches the skill it documents.

**Deliverables**:
- `specs/system-skilled-advisor/` holding every packet the old track held.
- A trigger index and a cite-drift redirect that know the new path.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The skill folder is `system-skilled-advisor`, but its 14,843 tracked spec files still sit under `specs/system-skill-advisor/`. A reader who follows the skill name to its spec track finds nothing, and every new packet in the track records the old name.

### Purpose
The track lives at `specs/system-skilled-advisor/`, every packet in it records that path, and the history inside it reads exactly as it did.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git ls-files specs/system-skill-advisor | wc -l
   14843
$ git ls-files specs/system-skill-advisor | grep -c '/description.json$'
325
$ git ls-files specs/system-skill-advisor | grep -c '/graph-metadata.json$'
325
$ git grep -l -i 'specs/system-skill-advisor' -- . ':!specs' | wc -l
      65
$ git grep -l -i 'specs/system-skill-advisor' -- specs ':!specs/system-skill-advisor' | wc -l
     437
$ node .skilled/skills/system-spec-kit/runtime/cli/spec/relocate.mjs --from system-skill-advisor --to system-skilled-advisor
relocate: refused: from specs/system-skill-advisor: "system-skill-advisor" is not NNN-slug
relocate: refused: to specs/system-skilled-advisor: "system-skilled-advisor" is not NNN-slug
relocate: nothing was written
```

The counts come from `main` at `e74f59b5ce3`. `relocate.mjs` moves packets, not tracks, so the move is a `git mv` plus the scripted rewrite in `scratch/rewrite-track-locators.mjs`. The full baseline is in `scratch/rg/`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Move `specs/system-skill-advisor/` to `specs/system-skilled-advisor/` with one `git mv`.
- Rewrite the identity fields of every `description.json` and `graph-metadata.json` in the track, and the `packet_pointer` line in the leading YAML block of every packet-level document.
- Refresh the track and sub-track roots with `refresh-track-roots.mjs`, and re-derive the metadata fingerprints the pointer edits invalidate.
- Regenerate the trigger index set, and add the cite-drift redirect row for the moved track.
- Follow the move in the one test fixture that reads moved paths live, `baseline-readme-verdicts.json`.

### Out of Scope
- Prose that cites the old path, inside the track or in other tracks - it records where things were when the work ran.
- Research and review iterations, scratch files and logs inside the track - frozen records of past runs.
- Changelogs, benchmark reports, the anchor-repair sample and the deep-loop closeout test - frozen data whose tests do not read the path from disk.
- `relocation-ledger.json` - it records `relocate.mjs` batches, and this move did not run through `relocate.mjs`.
- `specs/descriptions.json` - its producer stamps each row from file times, and every file in a fresh worktree carries the checkout time, so a rebuild here rewrote 5,271 unrelated rows. It is rebuilt on `main` after the merge.
- `.skilled/commands/doctor/` and worktree 597 - another session owns them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-skill-advisor/` | Move | Whole track to `specs/system-skilled-advisor/` |
| `specs/system-skilled-advisor/**/description.json`, `**/graph-metadata.json` | Modify | Identity fields and derived fingerprints |
| `specs/system-skilled-advisor/**/*.md` (packet level) | Modify | `packet_pointer` line only |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` and its `retrieval/fixtures/` sidecars | Regenerate | `generate-trigger-index.mjs` |
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` | Modify | One derived redirect row |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json` | Modify | Eight moved README paths |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Every tracked file under `specs/system-skill-advisor/` moves to the same relative path under `specs/system-skilled-advisor/`, recorded by git as a rename |
| REQ-002 | No identity field in the track's metadata and no packet-level `packet_pointer` names the old track |
| REQ-003 | The parent packet and every phase child print `RESULT: PASSED` under a recursive strict validate |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | The count of old-path citations in historical files is unchanged |
| REQ-005 | The trigger index and its sidecars name no old-track path, and the trigger index check passes |
| REQ-006 | The README verdict parity test and the two vitest files that carry old-track strings pass |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `test ! -e specs/system-skill-advisor` exits 0 and `git ls-files specs/system-skilled-advisor | wc -l` prints the moved count plus this phase's own files.
- **SC-002**: The live-surface check in `plan.md` section 5 prints 0 for every live row, and each historical row prints its baseline count.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `repair-derived.cjs` and `refresh-track-roots.mjs` in a provisioned worktree | Fingerprints stay stale and validate fails | The worktree was provisioned by `worktree-naming.sh create`, and the baseline validate of the parent passed there before any change |
| Risk | A substring replace rewrites a packet name that contains `system-skill-advisor`, such as `006-system-skill-advisor-package-extraction` | High | The rewrite swaps only a leading `system-skill-advisor/` prefix or an exact match, never a substring |
| Risk | A historical file is rewritten | Med | The historical counts in `scratch/rg/` are rerun after the move and must match |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A - the change moves documents and runs no service.

### Security
- **NFR-S01**: N/A - no credential, auth path or data store is touched.

### Reliability
- **NFR-R01**: The rewrite is idempotent: a second `--apply` run reports zero edits.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a packet with no packet-level document gets its JSON identity fields rewritten and no document edit.
- Maximum input: the whole track, 326 metadata pairs and 964 pointer lines, runs in one pass.
- Failure path: a `packet_pointer` that already names another location, such as a `scaffold/` pointer, is left as it is because it does not start with the old track.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 15/25 | 14,843 moved files, about 1,600 edited, one track |
| Risk | 8/25 | Reversible with `git revert`, no runtime code |
| Research | 6/20 | Live versus historical classification of 502 outside hits |
| **Total** | **29/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator approved the move, the worktree and this phase on 2026-11-29.
<!-- /ANCHOR:questions -->

---
