---
title: "Feature Specification: Rename system-skill-advisor to system-skilled-advisor"
description: "The advisor skill is the only system skill outside the system-skilled-* naming family. This packet holds the research inventory and the five-phase plan for the full rename to system-skilled-advisor."
trigger_phrases:
  - "rename to system skilled advisor"
  - "rename system skill advisor to system skilled advisor"
  - "system-skilled-advisor rename inventory"
  - "system-skilled-advisor rename plan"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Rename system-skill-advisor to system-skilled-advisor

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | In Progress |
| **Created** | 2026-11-29 |
| **Branch** | `main` for the research and this plan. The build runs in the workspace the operator picks (decision D-002) |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The advisor skill is named `system-skill-advisor`, while its siblings are `system-skilled-bots` and `system-skilled-doctor`. The folder name, the SKILL.md `name` and the graph-metadata `skill_id` must match, so a rename moves all three, and the folder path is read by hooks, CI, the launcher, the build and the Gate 2 text in `AGENTS.md`.

### Purpose
Rename the skill to `system-skilled-advisor` on every live surface while the short `skill-advisor` token stays, with no advisor outage on any runtime. The research inventory is done. The five phase children below carry the build.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git grep -l "system-skill-advisor" | wc -l
   16292
$ git grep -c "system-skill-advisor" | awk -F: '{s+=$NF} END{print s" occurrences"}'
201304 occurrences
$ git grep -l "system-skill-advisor" -- specs | wc -l
   15629
$ git grep -c system-skill-advisor -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/changelog' | wc -l
     508
$ git grep -l SYSTEM_SKILL_ADVISOR_ -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' | wc -l
     118
$ git grep -l system_skill_advisor -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' | wc -l
      16
$ bash .skilled/skills/system-spec-kit/runtime/cli/spec/recommend-level.sh --loc 1977 --files 519 --architectural --db
Recommended Level: 3 (Full)
Score: 82/100 | Confidence: 94%
- Phase Score: 40/50 (threshold: 25)
- Recommended: YES
- Suggested Phases: 3
[the six breakdown lines and the reason line are left out]
```

The 1,977 is the count of matching lines in the 508 live files once the five regenerated files are left out (the trigger index, its three sidecars and `leaf-aliases.json`). The 519 is the 508 files plus the 11 symlinks. Both phase thresholds are met, so this packet is a phase parent.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Rename the folder `.skilled/skills/system-skill-advisor/`, the SKILL.md `name`, the graph-metadata `skill_id`, the package name, the launcher file, the OpenCode plugin file and every root path that names them.
- Retarget the 11 tracked symlinks whose target names the old root or plugin file.
- Update the 508 live tracked files in the order the phase map sets, then run the five rebuilds.
- Verify the advisor brief on every runtime, the three doctor checks and CI on a pushed branch.
- Rebase the Barter overlay manifest and add the redirect for the moved skill root.

### Out of Scope
- The short `skill-advisor` token - `.skilled/bin/skill-advisor.cjs`, `/doctor:skill-advisor`, `skill-advisor-hook.md`, the `.skilled/hooks/skill-advisor/` directory and the `Bash(node .skilled/bin/skill-advisor.cjs *)` permission rule keep their names.
- Frozen history - `specs/` (15,629 files), changelog contents, benchmark reports and captured baselines record what was true at the time and stay unchanged.
- Removing the legacy protocol names: under D-001 "rename" and D-004 "permanent fallback" the new names are canonical and the old ones stay accepted forever.

### Files to Change

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/system-skill-advisor/` (103 machine-read files, plus `SKILL.md` and `ROUTER.md` identity lines) | Move and modify | 001 | Folder move, identity sources, runtime code and the folder's own tests |
| `.skilled/bin/system-skill-advisor-launcher.cjs`, `.opencode/plugins/system-skill-advisor.js` | Move and modify | 001 | Renamed files and their root paths |
| 11 tracked symlinks | Retarget | 001 | Listed in `001-skill-folder-move-and-identity/scratch/scope-symlinks.txt` |
| 115 machine-read files outside the folder | Modify | 002 | Loud and silent path consumers and their tests, two machine-read `.txt` files included |
| 290 prose files (131 outside, 159 inside) | Modify | 003 | Path and name citations, with `AGENTS.md:64` first |
| 7 generated files and the gitignored `runtime/dist/` | Regenerate | 004 | Leaf manifests, the build, the graph export and the trigger index set |
| `barter/ai-speckit/overlays/overlay-manifest.json`, `cite-drift-redirects.json` | Modify | 005 | Overlay rebase and the redirect row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The inventory lists every non-history file that names `system-skill-advisor` | `research/research.md` carries a file list whose count matches `git grep -l` outside `specs/`, changelogs and benchmark reports |
| REQ-004 | No live tracked file names the old id outside the allowlist that decision D-001 sets | After phase 004, the residue command in `plan.md` section 5 prints only allowlisted lines |
| REQ-005 | The advisor brief appears on every runtime after the cutover | Phase 004 records one fresh prompt per runtime with the brief visible |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | Every listed hit carries one of the four classes | No row in the inventory lacks a class |
| REQ-003 | The synthesis names a cutover order, the rebuilds and a rollback | `research/research.md` has one section for each |
| REQ-006 | The short `skill-advisor` token and frozen history are unchanged | `git diff --stat <base>..HEAD -- specs ':!specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor' '**/changelog/**' '**/benchmark/**'` prints only 0-line renames, the `.skilled/changelog` symlink retarget, and the two activation manifests recorded in 004 T020, and `ls .skilled/bin/skill-advisor.cjs` prints the path |
| REQ-007 | The Barter overlay and the redirect follow the rename | Phase 005 closes with both checks in its `tasks.md` passing |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `research/research.md` exists with the classified inventory after 10 iterations.
- **SC-002**: `validate.sh` on this packet with `--strict` prints `RESULT: PASSED`.
- **SC-003**: All five phase children are `complete` in the phase map and each prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | cli-codex with `gpt-6-luna` on the fast tier | No iterations run if the quota is exhausted | Stop and report; do not switch provider |
| Risk | A silent-failure hit is missed, such as a CI path filter | Med | Iterations target silent-failure classes explicitly and cross-check counts against `git grep` |
| Dependency | Operator decisions D-001 and D-002 in `decision-record.md` | Phase 001 cannot start | The plan works under the recommended answers and names the tasks that change otherwise |
| Risk | A substring replace rewrites the kept short token or a kept protocol identifier | High | Each phase edits by an anchored pattern and ends with a residue check against the D-001 allowlist |
| Risk | Advisor daemons from other checkouts keep running on the old tree (four launcher and server processes across two checkouts on 2026-11-29) | Med | Phase 004 stops the primary checkout's daemon before the merge lands and lists the other worktrees for the operator |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- D-001, decided: the protocol identifiers are renamed, and D-004 keeps the old names as a permanent fallback. See `decision-record.md` and `plan.md` section 4.1.
- D-002, open: does the build run in a git worktree or on the current branch? See `decision-record.md`. Blocks phase 001.
- Which code reads the deep-loop `driftGuard` field at run time? Carried as phase 002 task T003.
- Which command refreshes the sk-doc code-folder snapshots? Carried as phase 002 task T004.
- What is the exact Barter repin copy and delete list? Carried as phase 005 task T003, because it needs a commit that contains the rename.
- How does each runtime fail when its hook link is stale? Carried as the per-runtime checks in phase 004.
- What is the supported way to stop the advisor daemon? `skill-advisor.cjs` lists no stop command. Carried as phase 001 task T003.
<!-- /ANCHOR:questions -->

---

<!-- ANCHOR:research-context -->
## 8. RESEARCH CONTEXT

Deep research ran for this topic through `/deep:research:auto`. `research/research.md` is the source of truth for findings. The plan in `plan.md` and the phase children act on it.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
- 10 iterations, stop reason maxIterationsReached. 508 live tracked files and 11 tracked symlinks name the skill; 15,784 files are frozen history and stay unchanged.
- Outside the skill folder: 115 code, config and test files (loud and silent failures) and 133 prose files. Inside it: 101 code, config and test files and 159 prose files.
- Silent failures are the `.gitignore` globs, CI path filters, the setup-action cache keys, the orphan and session cleanup process matchers and the generated trigger index set.
- The daemon service name, socket directory, environment names and plugin tool ids need a compatibility decision before cutover.
- No cite-drift redirect maps the live skill root; one row should be added with the rename.
- The gitignored Barter overlay manifest has 23 old-root lines and must be rebased before its next repin.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:research-context -->

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, verification, decisions, continuity) live inside the phase children. `plan.md` here holds only what spans the phases: the order, the entry condition, the check and the rollback of each.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-skill-folder-move-and-identity/ | Workspace and daemon stop, `git mv` of the folder, launcher and plugin, 11 symlink retargets, identity sources, runtime code and tests inside the folder | complete |
| 2 | 002-outside-path-consumers/ | 115 machine-read files outside the folder: launcher and IPC, build and freshness, hooks and plugins, doctor and create commands, CI filters, `.gitignore`, cleanup matchers and their tests | complete |
| 3 | 003-prose-path-citations/ | 290 prose files, `AGENTS.md:64` first | complete |
| 4 | 004-rebuilds-and-runtime-verification/ | The five rebuilds in order, then the per-runtime brief check, the doctor checks, CI on a pushed branch and the untracked-file check | in progress |
| 5 | 005-barter-overlay-and-cite-redirect/ | Redirect row for the moved root, Barter overlay manifest rebase and repin | in progress |
| 6 | 006-spec-track-rename/ | Move `specs/system-skill-advisor/` to `specs/system-skilled-advisor/`, rewrite its path locators, re-derive its metadata and regenerate the indexes that name it | in progress |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit
- Phases 001 to 004 land as one branch and one merge. The tree does not build between 001 and 004, so no phase is merged alone

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-skill-folder-move-and-identity | 002-outside-path-consumers | The old folder, launcher and plugin paths are gone, the 11 links resolve, and the folder's machine-read files hold only allowlisted old-id lines | `test ! -e .skilled/skills/system-skill-advisor` exits 0, the symlink loop in 001 `tasks.md` prints 11 `ok` lines, and the 001 residue command prints only allowlisted lines |
| 002-outside-path-consumers | 003-prose-path-citations | Every machine-read file outside the folder points at the new root, generated files excepted | The 002 residue command prints only allowlisted lines and the four regenerated files |
| 003-prose-path-citations | 004-rebuilds-and-runtime-verification | No prose file cites the old root | The 003 residue command prints only allowlisted lines |
| 004-rebuilds-and-runtime-verification | 005-barter-overlay-and-cite-redirect | The rebuilds ran in order, the suites match their baselines and every runtime shows the brief | The 004 `acceptance-criteria.md` rows are all `Met` and a commit that contains the rename exists |
| 005-barter-overlay-and-cite-redirect | 006-spec-track-rename | The skill rename is on `main`, so the track name can follow it | `git log --oneline -1 4e9db2e0a1b` prints the merge |
<!-- /ANCHOR:phase-map -->
