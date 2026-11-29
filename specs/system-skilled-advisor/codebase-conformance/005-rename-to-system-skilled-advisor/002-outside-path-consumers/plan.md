---
title: "Implementation Plan: Phase 2: outside-path-consumers"
description: "Update the 115 machine-read files outside the skill folder by class: silent failures first, then launcher and IPC, build, hooks, commands, guards and tests. Two open research items are traced before their files are touched."
trigger_phrases:
  - "outside path consumers plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: outside-path-consumers

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
| -------- | ------- |
| **Language/Stack** | CommonJS, TypeScript, shell, YAML, JSON |
| **Framework** | git, `rg`, `jq`, `node --check`, `bash -n` |
| **Storage** | None |
| **Testing** | Residue command, syntax checks, `git check-ignore`; the suites run in phase 004 |

### Overview
The 115 files are edited by class, silent failures first because nothing will report them later. Each class ends with a count that must print 0 or a positive check that must match. Eight files hold a K1, K2 or K3 literal that stays under D-001 option A; those lines are recorded, not edited.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The phase 001 check passes: `test ! -e .skilled/skills/system-skill-advisor; echo $?` prints 0
- [ ] `scratch/scope-files.txt` is regenerated
- [x] D-001 carries an answer

### Definition of Done
- [ ] Every row of `acceptance-criteria.md` is `Met`
- [ ] The T017 residue is KEEP lines and the four regenerated files only
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Class-by-class repoint

### Key Components
- **Silent consumers**: `.gitignore`, cleanup matchers, CI filters and cache keys. Each gets a positive check because a miss raises no error.
- **Loud consumers**: imports, build commands, doctor checks and tests. A miss errors when run, which phase 004 does.
- **Kept literals**: K1 at `launcher-ipc-bridge.cjs:24`, `skill-advisor.cjs:25` and `socket-server.ts:32`; K2 at `launcher-ipc-bridge.cjs:92` and `:102`.

### Data Flow
A hook calls `.skilled/bin/skill-advisor.cjs`, which resolves the runtime root at line 22 and the freshness key at line 73, then reaches the daemon through `launcher-ipc-bridge.cjs`. This phase re-points the root and the key and leaves the socket directory and the service id as they are.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
| --------- | -------------- | -------- | -------------- |
| `.gitignore` | Hides build output, databases and leases | update 41 lines | T019 |
| `orphan-mcp-sweeper.sh`, `session-cleanup.sh` | Recognize the daemon by process string | update | T006 |
| Six workflows and the setup action | Select jobs by path, restore caches by manifest path | update | T007 and phase 004 task T017 |
| `skill-advisor.cjs` | Kept file name; reads the runtime root and freshness key | update lines 22 and 73, keep line 25 | T008 |
| `dist-freshness.cjs` | Registry of package ids and rebuild commands | update to match `runtime/package.json` | T009 and phase 004 rebuild 2 |
| `_routes.yaml` | Doctor routes and the advisor command bridge inputs | update paths, keep the `/doctor:skill-advisor` route name | T011 and T018 |
| `agents-md-manifest.json` | Embedded `AGENTS.md` bodies | update the embedded Gate 2 line | T012 and phase 003 task T009 |
| The trigger index and its three sidecars | Generated | not a consumer of this phase's edits | Phase 004 |

Required inventories:
- Same-class producers: `git grep -n system-skill-advisor -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/skills/system-skilled-advisor' ':!*.md'`.
- Consumers of the changed package id: `rg -n 'system-skilled-advisor/runtime' .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs .skilled/skills/system-skilled-advisor/runtime/package.json`.
- Matrix axes: failure class (silent, loud, comment) by action (edit, regenerate later, frozen, keep). Every file in the list gets exactly one action.
- Algorithm invariant: the counts of `skill-advisor.cjs`, `/doctor:skill-advisor` and `hooks/skill-advisor/` in the tree are the same before and after.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reruns the phase 001 check, regenerates `scratch/scope-files.txt` and traces two open items. Implementation edits the 115 files by class, `.gitignore` first. Verification runs the residue command, the syntax checks and `git check-ignore`.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

- **Entry condition**: the phase 001 check passes and D-001 is answered.
- **Observable check**: the T017 residue is KEEP lines and the four regenerated files only, T018 exits 0 for every edited shell, JavaScript and workflow file, and T019 prints 0.
- **Because D-001 was answered "rename" (D-004 permanent fallback)**: T008 and T013 also rename the socket default and the service id in `launcher-ipc-bridge.cjs`, `skill-advisor.cjs:25`, `socket-server.ts:32` and `sweep-lane-residue.mjs`, each accepting both names for the compatibility window. A new first task inventories `SYSTEM_SKILL_ADVISOR_*` (118 files) and `system_skill_advisor` (16 files), because 46 of those files are in no scope list.
- **Comment rule**: no spec path, packet or phase number, task id, requirement id or decision id goes into a code comment. A comment keeps the durable reason only.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
| ----------- | ------- | ------- |
| Static | Residue, syntax, ignore rules, workflow filter counts | `git grep`, `bash -n`, `node --check`, a YAML parser, `git check-ignore` |
| Unit and integration | The 50 edited test files; run in phase 004 against the phase 001 baseline | `vitest`, `node --test` |
| Manual | Review of `scratch/kept-lines.txt` | Reader |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
| ------------ | ------ | -------- | ------------------- |
| Phase 001 handoff | Internal | Red | The phase does not start |
| D-001 answer | External | Red | Eight files cannot be edited with confidence |
| A YAML parser (`python3 -c 'import yaml'` or `yq`) | Internal | Yellow | T018 falls back to `actionlint` or to the pushed-branch run in phase 004 |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a check fails three times for the same symptom, or a short-token name shows a diff in T018.
- **Procedure**: `git checkout <phase-001-commit> -- $(grep -v '^#' scratch/scope-files.txt | cut -d: -f1)`.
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
| Setup | Phase 001 | Implementation |
| Implementation | Setup, D-001 | Verification |
| Verification | Implementation | Phase 003 |
<!-- /ANCHOR:phase-deps -->

---

