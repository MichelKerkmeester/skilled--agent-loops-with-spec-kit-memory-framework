---
title: "Feature Specification: Strip bulk from older review archives"
description: "After a restart archive and after any re-review plan, older archived review generations lose their containment baselines and executor session folders, while the newest archive stays whole and every report, registry, state log and piece of evidence stays."
trigger_phrases:
  - "review archive retention"
  - "review-archive size"
  - "containment baseline prune"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Strip bulk from older review archives

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/666-bounded-re-review-build` |
| **Parent Spec** | ../spec.md |
| **Phase** | 9 of 9 |
| **Predecessor** | 008-dispatch-gate-preamble |
| **Successor** | None |
| **Handoff Criteria** | Last phase: the parent closes once this child is Complete and strict-valid |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 9** of the bounded re-review build.

**Scope Boundary**: A new retention script and its two calls in the review workflow. The archive move itself, the re-review plan and the merge do not change.

**Dependencies**:
- Research section 12A item 2: keep reports, registries and state, expire bulky baselines

**Deliverables**:
- `review-archive-retention.cjs`
- `archive_retention` calls in `step_apply_lifecycle_request` and the confirm `on_restart_choice`
- A sentence in `loop-protocol.md` beside the restart row
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Every restart moves the whole review packet into `review-archive/`, so a chain of generations keeps each lineage's pre-dispatch containment baseline and executor session folders forever. The audited chat UX review's archive held 26 generations in 8.8 GB, almost all of it bulk with no evidence value once a generation is closed.

### Purpose
A long review chain keeps its evidence without keeping gigabytes of byte copies.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
du -sh <specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive>
8.8G
ls <archive> | wc -l
26
du -sh <archive>/20261209T111538Z            (newest generation)
584M
du -sck <newest>/lineages/*/containment/baseline
533288 total
du -sck of containment/baseline, vibe-home, vibe-output in the 25 older archives
8250748 total
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add `review-archive-retention.cjs`: keep the newest `--keep-whole` archives (default 1, refuse below 1), strip the bulk folders from older ones at the packet root and in each lineage, and write `retention.json`
- Call it after the lifecycle archive and the re-review plan, and in the confirm restart path
- Regenerate the compiled workflow contract
- Describe the retention in `loop-protocol.md` and the script and test READMEs

### Out of Scope
- Deleting whole archives: reports, registries and state stay for the generation chain
- Pruning the newest archive: a refused re-review moves it back
- Removing `containment/quarantine`: quarantined writes are evidence
- Pruning the 661 archive now: the script runs on the next restart there

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/scripts/review-archive-retention.cjs` | Create | Retention CLI |
| `.skilled/commands/deep/assets/deep-review.yaml` | Modify | Two `archive_retention` calls |
| `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Modify | Regenerated contract |
| `.skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md` | Modify | Retention sentence beside the restart row |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/review-archive-retention.vitest.ts` | Create | Script and wiring cases |
| Script and unit test READMEs | Modify | Rows |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | With three archives, the script keeps the newest whole and removes `containment/baseline`, `vibe-home` and `vibe-output` from the older two, keeping quarantine, iterations, logs, reports and re-review state, and writes a `retention.json` naming what it removed. |
| REQ-002 | `--keep-whole 0` is refused with exit 3, and a missing archive root is nothing to do with exit 0. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | A symlinked bulk folder is removed as a link and its target is untouched. |
| REQ-004 | The review workflow runs the script after the lifecycle archive and the re-review plan, and in the confirm restart path, and a failure is a warning. |
| REQ-005 | A bulk folder that holds read-only folders, as a Vibe plugin cache does, is removed whole; its symlinks are still not followed. Added after the first run on a real archive stopped on `ENOTEMPTY` and freed nothing. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `npx vitest run tests/unit/review-archive-retention.vitest.ts` prints 4 passed.
- **SC-002**: On the audited archive's layout, the older 25 generations hold 8,250,748 KiB of the bulk the script removes.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Timestamp-slug archive names | Low | Name order is age order; the workflow writes those names |
| Risk | Evidence a later reader needs is removed | Med | Only the three bulk paths go; quarantine and every record stay, and `retention.json` lists what went |
| Risk | A refused re-review moves back a stripped archive | Low | The newest archive always stays whole, and `--keep-whole` below 1 is refused |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: One directory walk per older archive; sizes are summed only for paths about to be removed.

### Security
- **NFR-S01**: Only `containment/baseline`, `vibe-home` and `vibe-output` under an archive are removed; a symlinked bulk folder is removed as a link and its target is never followed.

### Reliability
- **NFR-R01**: A retention failure frees no space but never halts the review run.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- No archive root: exit 0, nothing pruned.
- One archive: kept whole.
- An archive with no bulk: skipped, no manifest.
- A second pass over an already pruned archive: the manifest's removed list and bytes accumulate.
- A symlinked bulk folder: unlinked, target kept.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | New script, two workflow calls, contract and docs |
| Risk | 10/25 | Deletes files under the archive |
| Research | 6/20 | Item 2 of the gaps plus a measured archive |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should the default keep more than one whole archive? One covers the re-review refusal; a larger `--keep-whole` is available.
<!-- /ANCHOR:questions -->

---
