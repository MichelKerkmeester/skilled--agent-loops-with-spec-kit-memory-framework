---
title: "Implementation Plan: Phase 1: skill-folder-move-and-identity"
description: "Move the skill folder, the launcher and the plugin with git mv, retarget 11 symlinks, then update identity sources, runtime code and tests inside the folder. Static checks only; the build and the suites run in phase 004."
trigger_phrases:
  - "skill folder move and identity plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: skill-folder-move-and-identity

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
| -------- | ------- |
| **Language/Stack** | TypeScript, CommonJS, Python, shell, JSON |
| **Framework** | git, `jq`, `rg` |
| **Storage** | None written. The gitignored `runtime/database/` moves with the folder |
| **Testing** | Static checks only: path tests, `jq`, the symlink loop and the residue command |

### Overview
Three `git mv` calls move the folder, the launcher and the plugin. The 11 symlinks are re-pointed, then the identity sources and the machine-read files inside the folder are edited by anchored pattern. The phase proves itself with path and `jq` checks; the build and the suites run in phase 004 because the outside consumers still point at the old root until phase 002.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] `rg -c '^\| D-00[12] \| Open' ../decision-record.md` prints nothing, exit 1
- [ ] `git status --porcelain` in the workspace prints nothing
- [ ] `scratch/baseline.txt` holds the suite counts

### Definition of Done
- [ ] Every row of `acceptance-criteria.md` is `Met`
- [ ] The T017 loop prints 11 `ok` lines and the T016 residue is KEEP lines only
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Move then repoint

### Key Components
- **The skill folder**: moved whole with one `git mv`, so history follows every file.
- **Identity sources**: the seven files that say what the skill is called. They change in the same commit as the folder.
- **Symlinks**: 11 tracked links. Four carry the old id in their own name and are renamed too: `.dsh/skills/system-skill-advisor`, `.vibe/skills/system-skill-advisor`, `.skilled/changelog/system-skill-advisor` and `.skilled/hooks/skill-advisor/opencode/system-skill-advisor.js`.

### Data Flow
Nothing runs in this phase. The launcher resolves `kitDir` from the skills directory plus the folder name, the plugin resolves the launcher and the server by relative path, and each hook link resolves into the folder. Each of those three hops is re-pointed here.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
| --------- | -------------- | -------- | -------------- |
| Folder name, `SKILL.md` `name`, `skill_id` | The identity triple sk-doc checks | update together | T017 |
| `runtime/package.json` name and its two `--package` freshness keys | Read by `dist-freshness.cjs` in phase 002's scope | update | T010; the registry side is phase 002 task T009 |
| `hooks/lib/skill-advisor-cli-fallback.ts` | Socket directory and database path defaults | update the database path; line 92 is K1 | T011 and T016 |
| `runtime/lib/daemon/lease.ts`, `freshness/generation.ts`, `scorer/projection.ts` | Process identity and database directory | update | T011 |
| `leaf-manifest.json`, `leaf-aliases.json`, `runtime/scripts/skill-graph.json` | Generated projections | unchanged here | Phase 004 |
| `command-routing-baseline.json`, `changelog/`, `benchmark/` | Captured history | unchanged | T018 |

Required inventories:
- Same-class producers: `git grep -n system-skill-advisor -- $R ':!**/changelog/**' ':!**/benchmark/**' ':!*.md' ':!*.txt'`.
- Consumers of the changed paths: the outside scope list of phase 002.
- Matrix axes: file class (identity, runtime code, script, fixture, test) by action (edit, regenerate later, frozen). Every file in `scratch/scope-files.txt` gets exactly one action.
- Algorithm invariant: after the phase, the string `skill-advisor` not preceded by `system-` or `system-skilled-` occurs exactly as often as before in every edited file.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup creates the workspace, stops the daemon and captures the baselines. Implementation moves three paths with `git mv`, retargets 11 symlinks and edits the 103 files in `scratch/scope-files.txt`. Verification runs the symlink loop, the identity checks and the residue command.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

- **Entry condition**: D-001 and D-002 are answered, the workspace is clean, no launcher process runs from it and `scratch/baseline.txt` exists.
- **Observable check**: `test ! -e .skilled/skills/system-skill-advisor` exits 0, the T017 loop prints 11 `ok` lines, the three identity commands print the new id and the T016 residue is KEEP lines only.
- **Because D-001 was answered "rename" (D-004 permanent fallback)**: T011 and T015 also rename the socket directory default in `hooks/lib/skill-advisor-cli-fallback.ts:92`, the `serviceName` at launcher line 936 and the plugin ids at plugin lines 39, 168 and 1715, and K1 to K3 leave the KEEP classes for this phase.
- **Comment rule**: no spec path, packet or phase number, task id, requirement id or decision id goes into a code comment. A comment keeps the durable reason only.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
| ----------- | ------- | ------- |
| Static | Paths, links, identity fields, residue | `test`, `readlink`, `jq`, `git grep` |
| Unit and integration | Not run here; baselines captured in T004 and compared in phase 004 | `vitest`, `node --test` |
| Manual | Review of `scratch/kept-lines.txt` | Reader |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
| ------------ | ------ | -------- | ------------------- |
| Operator answers to D-001 and D-002 | External | Red | The phase does not start |
| An sk-git worktree or branch command | Internal | Green | No workspace |
| `jq`, `rg`, git | Internal | Green | The checks cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a check fails three times for the same symptom, or a frozen file shows a diff in T018.
- **Procedure**: `git reset --hard <base>` in the workspace, or discard the worktree. Nothing outside the workspace has changed.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
| ------- | ------------ | -------- |
| Setup | D-001, D-002 | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Phase 002 |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
T001-T005 setup ──► T006-T008 git mv ──► T009 symlinks ──► T010 identity ──► T011-T015 contents ──► T016-T019 checks
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
| ----------- | ------------ | ---------- | -------- |
| The three moves | A clean workspace with no daemon | The new paths | Symlinks, identity, contents |
| Symlink retargets | The three moves | 11 resolving links | Phase 002 hook checks |
| Identity sources | The folder move | A folder sk-doc accepts | Phase 004 rebuild 1 |
| Runtime code, scripts, fixtures, tests | The folder move | Files that point at the new root | Phase 004 build and suites |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **Setup, T001 to T005** - CRITICAL. Blocked on the two operator decisions.
2. **The three moves and the symlinks, T006 to T009** - CRITICAL. Everything after edits files at their new paths.
3. **Identity and contents, T010 to T015** - CRITICAL.

**Total Critical Path**: one working session. No duration is estimated; nothing here was timed.

**Parallel Opportunities**:
- T011, T012, T013 and T014 touch different files and can run at the same time after T010.
- T004 and T005 can run at the same time.
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
| ----------- | ------------- | ------------------ | -------- |
| M1 | Workspace ready | `pgrep -f "$PWD/.skilled/bin/system-skill"` prints nothing and `scratch/baseline.txt` exists | End of Setup |
| M2 | Paths moved | The T017 loop prints 11 `ok` lines | After T009 |
| M3 | Scope clean | The T016 residue is KEEP lines only | End of phase |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: Move the folder, the `name` and the `skill_id` in one commit

**Status**: Proposed

**Context**: sk-doc's `validate_name_matches_folder` rejects a skill whose folder name differs from its `SKILL.md` `name`, and the skill graph keys on `skill_id`. The research ruled out renaming only the folder.

**Decision**: T006 and T010 land in the same commit, and the launcher and plugin file names change with them. The short `skill-advisor` token is not touched anywhere.

**Consequences**:
- The identity triple is never inconsistent in any commit.
- The tree does not build from this commit until phase 004 finishes. Mitigation: phases 001 to 004 share one branch and nothing merges in between.

**Alternatives Rejected**:
- Rename only the folder and keep `name` and `skill_id`: sk-doc rejects the mismatch.
- A tree-wide string replace: it would rewrite frozen history and the kept short token.

---

## AI EXECUTION PROTOCOL

### Pre-Task Checklist

- Read `../plan.md` sections 3 to 5 and `../decision-record.md` before the first edit.
- Regenerate `scratch/scope-files.txt` and `scratch/scope-symlinks.txt` (T005).
- Confirm `pgrep -f "$PWD/.skilled/bin/system-skill"` prints nothing.

### Execution Rules

| Rule | Applies to |
|------|-----------|
| Edit by anchored pattern or by line, never by a tree-wide replace | Every task in Phase 2 |
| Leave `skill-advisor` alone when it is not preceded by `system-` | Every edited file |
| Do not hand-edit a generated file or any frozen file | T010 to T014 |
| No spec path, phase number, task id, requirement id or decision id in a code comment | Every code edit |

### Status Reporting Format

After each task, one line: the task id, the verify command and the output it printed. A task is `[x]` only after its verify command printed the expected output.

### Blocked Task Protocol

Mark the task `[B]`, write the command and its output to `scratch/blocked-<task id>.txt`, stop the phase and report. Do not start a later task that depends on it, and do not start phase 002.

