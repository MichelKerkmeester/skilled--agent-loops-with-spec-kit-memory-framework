---
title: "Implementation Plan: Phase 3: prose-path-citations"
description: "Update the 290 prose files that cite the old path or name, AGENTS.md line 64 first, then root docs, other docs outside the folder and the folder's own docs. One playbook page named after the plugin is moved."
trigger_phrases:
  - "prose path citations plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: prose-path-citations

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
| -------- | ------- |
| **Language/Stack** | Markdown and plain text |
| **Framework** | git, `rg`, `sed` with an anchored pattern |
| **Storage** | None |
| **Testing** | Residue command, a link check on the moved page, short-token count comparison |

### Overview
Every edit replaces the long id where it names the skill, its folder, its launcher file or its plugin file, and nothing else. `AGENTS.md:64` goes first because every session reads it. The proof is the residue command plus a count of the kept short-token mentions before and after.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The phase 002 check passes
- [ ] `scratch/scope-files.txt` is regenerated
- [ ] `scratch/short-token-baseline.txt` holds the counts T010 compares

### Definition of Done
- [ ] Every row of `acceptance-criteria.md` is `Met`
- [ ] The T008 residue is KEEP lines only
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Anchored path replace

### Key Components
- **`AGENTS.md:64`**: the one prose line every runtime reads. `~/.claude/CLAUDE.md` is a symlink to this file, so one edit covers both.
- **The folder's own docs**: 159 files. `SKILL.md` lines 207 to 209 hold the long plugin name beside the kept CLI name.
- **The playbook page**: one file named after the plugin, moved with `git mv`.

### Data Flow
No data moves. A reader follows a cited path; after this phase each cited path exists.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
| --------- | -------------- | -------- | -------------- |
| `AGENTS.md:64` | Gate 2 pointer to the hook doc | update | T003 |
| `~/.claude/CLAUDE.md` | Symlink to `AGENTS.md` | not a separate edit | `readlink ~/.claude/CLAUDE.md` |
| `agents-md-manifest.json` | Embedded copy of `AGENTS.md` bodies, edited in phase 002 | compare only | T009 |
| Docs that explain K1 to K4 identifiers | Describe names the code still uses | unchanged | T008 records them |
| `changelog/`, `benchmark/`, `specs/` | History | not a consumer | Excluded by the list's path filter |

Required inventories:
- Same-class producers: `git grep -ln system-skill-advisor -- '*.md' '*.txt' '*.markdown' ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/changelog'`.
- Consumers of the moved playbook page: `git grep -n 'plugin-utilization/system-skill-advisor' -- . ':!specs'`.
- Matrix axes: location (root, outside the folder, inside the folder) by action (edit, keep as K, frozen).
- Algorithm invariant: in every edited file the count of `skill-advisor` not preceded by `system-` or `system-skilled-` is unchanged.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reruns the phase 002 check, regenerates `scratch/scope-files.txt` and counts the short-token mentions. Implementation edits `AGENTS.md` line 64, then the 289 other files in the list. Verification runs the residue command and compares the short-token counts.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

- **Entry condition**: the phase 002 check passes.
- **Observable check**: the T008 residue is KEEP lines only, T003 prints 1, T009 shows no difference and T010 prints the baseline counts.
- **Because D-001 was answered "rename" (D-004 permanent fallback)**: T005 and T006 also update the prose that names the socket directory, the service name, the plugin ids and the environment variables, and a note on the compatibility window is added to `SKILL.md` and `INSTALL-GUIDE.md`.
- **Comment rule**: no spec path, packet or phase number, task id, requirement id or decision id goes into a code comment. A comment keeps the durable reason only.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
| ----------- | ------- | ------- |
| Static | Residue, the path on `AGENTS.md:64`, inbound links to the moved page, short-token counts | `git grep`, `test -f`, `grep -c` |
| Integration | `/doctor:agents-md` check, run in phase 004 with the other doctor checks | Doctor command |
| Manual | Read `SKILL.md` lines 200 to 215 after the edit | Reader |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
| ------------ | ------ | -------- | ------------------- |
| Phase 002 handoff | Internal | Red | T009 cannot pass |
| git, `rg` | Internal | Green | The checks cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: T010 prints a short-token count that differs from the baseline, or a check fails three times for the same symptom.
- **Procedure**: `git checkout <phase-002-commit> -- $(grep -v '^#' scratch/scope-files.txt | cut -d: -f1)`, then move the playbook page back with `git mv`.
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
| Setup | Phase 002 | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Phase 004 |
<!-- /ANCHOR:phase-deps -->

---

