---
title: "Feature Specification: Phase 1: skill-folder-move-and-identity"
description: "The skill folder, the launcher file and the OpenCode plugin file still carry the old id system-skill-advisor, and 11 symlinks point at them. This phase moves them, retargets the links and updates the identity sources and machine-read files inside the folder."
trigger_phrases:
  - "skill folder move and identity"
  - "phase 1 skill folder move and identity"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 1: skill-folder-move-and-identity

<!-- SPECKIT_LEVEL: 3 -->

---

## EXECUTIVE SUMMARY

The advisor skill is named `system-skill-advisor` while its siblings are `system-skilled-bots` and `system-skilled-doctor`. This phase moves the folder, the launcher file and the OpenCode plugin file to the new name, retargets 11 symlinks and updates the 103 machine-read files in scope. The proof is that the old paths are gone, all 11 links resolve and `jq -r .skill_id` on the moved `graph-metadata.json` prints `system-skilled-advisor`.

**Key Decisions**: folder, `name` and `skill_id` move in one commit (ADR-001 in `plan.md`), the protocol identifiers follow decision D-001 in `../decision-record.md`

**Critical Dependencies**: operator answers to D-001 and D-002

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
| ------- | ------- |
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | Set by decision D-002 in `../decision-record.md`; phases 001 to 004 share one branch |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 5 |
| **Predecessor** | None |
| **Successor** | ../002-outside-path-consumers/spec.md |
| **Handoff Criteria** | The old folder, launcher and plugin paths are gone, the 11 links resolve and the scope's residue is KEEP lines only |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the Rename the skill system-skill-advisor to system-skilled-advisor specification.

**Scope Boundary**: Files inside `.skilled/skills/system-skill-advisor/` that a machine reads, plus `.skilled/bin/system-skill-advisor-launcher.cjs`, `.opencode/plugins/system-skill-advisor.js` and the 11 symlinks. Prose inside the folder belongs to phase 003, except the `name` line of `SKILL.md` and the identity constants of `ROUTER.md`.

**Dependencies**:
- Decisions D-001 and D-002 answered in `../decision-record.md`
- A clean workspace created through an sk-git command
- No advisor launcher process running from that workspace

**Deliverables**:
- The folder at `.skilled/skills/system-skilled-advisor/`, the launcher at `.skilled/bin/system-skilled-advisor-launcher.cjs` and the plugin at `.opencode/plugins/system-skilled-advisor.js`
- 11 symlinks that resolve to the new paths
- Identity sources, runtime code, scripts, fixtures and tests inside the folder on the new id
- `scratch/baseline.txt` with the suite counts every later phase compares against
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The folder name, the `SKILL.md` `name` and the graph-metadata `skill_id` must match, and sk-doc's `validate_name_matches_folder` rejects a mismatch. So the folder cannot move alone. The launcher and the OpenCode plugin are files named after the skill, and 11 tracked symlinks name the old root or the old plugin file in their targets, which `git grep` does not search.

### Purpose
After this phase the skill lives at its new path under its new id, every link resolves, and no machine-read file inside the folder names the old root.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -vc '^#' scratch/scope-files.txt
103
$ grep -vc '^#' scratch/scope-symlinks.txt
11
$ grep -n '^name:' .skilled/skills/system-skill-advisor/SKILL.md
2:name: system-skill-advisor
$ jq -r .skill_id .skilled/skills/system-skill-advisor/graph-metadata.json
system-skill-advisor
$ jq -r .name .skilled/skills/system-skill-advisor/runtime/package.json
@spec-kit/system-skill-advisor
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Create the workspace, stop the advisor daemon of that workspace and capture the suite baselines
- Move the folder, the launcher file, the plugin file and the plugin's test file inside the folder with `git mv`
- Retarget the 11 symlinks and rename the four links whose own name carries the old id
- Update the identity sources: `SKILL.md` `name`, `graph-metadata.json`, `leaf-manifest.config.json`, `ROUTER.md`, `leaf-scopes.json`, `runtime/package.json` and `runtime/package-lock.json`
- Update root paths in runtime code, scripts, live fixtures and the 61 test files inside the folder

### Out of Scope
- Hand edits to `leaf-manifest.json`, `leaf-aliases.json`, `runtime/scripts/skill-graph.json` and `runtime/dist/` - phase 004 regenerates them
- `runtime/scripts/routing-accuracy/command-routing-baseline.json`, `changelog/` and `benchmark/` - captured history
- Prose inside the folder - phase 003
- Removing the legacy protocol names: D-001 "rename" with D-004 keeps them as permanent fallbacks

### Files to Change

| File Path | Change Type | Description |
| ----------- | ------------- | ------------- |
| `.skilled/skills/system-skill-advisor/` | Move | To `.skilled/skills/system-skilled-advisor/` |
| `.skilled/bin/system-skill-advisor-launcher.cjs` (18 lines) | Move and modify | New file name, new `kitDir` at lines 87 and 312; `serviceName` at line 936 is K2 |
| `.opencode/plugins/system-skill-advisor.js` (9 lines) | Move and modify | New file name, new paths at lines 143 to 157; lines 39, 168 and 1715 are K3 |
| 11 symlinks in `scratch/scope-symlinks.txt` | Retarget | New targets; four links also get a new name |
| `SKILL.md`, `graph-metadata.json` (14), `leaf-manifest.config.json` (2), `ROUTER.md` (7), `leaf-scopes.json` (1), `runtime/package.json` (3), `runtime/package-lock.json` (2) | Modify | Identity sources |
| Runtime code and scripts listed in `scratch/scope-files.txt` | Modify | Root paths, database directory, process identity |
| 61 test files under `runtime/tests/` and `runtime/stress-test/` | Modify | Assertions on the live root |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
| ---- | ------------- |
| REQ-001 | The folder, the launcher file and the plugin file exist only under the new name |
| REQ-002 | All 11 tracked symlinks resolve to an existing path |
| REQ-003 | `SKILL.md` `name`, `graph-metadata.json` `skill_id` and the folder name are all `system-skilled-advisor` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
| ---- | ------------- |
| REQ-004 | No machine-read file in the phase scope names the old id outside the KEEP classes |
| REQ-005 | The suite baselines exist before the first `git mv` |
| REQ-006 | Frozen files in the folder are byte-identical to the base commit |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `test ! -e .skilled/skills/system-skill-advisor` exits 0 and `test -d .skilled/skills/system-skilled-advisor` exits 0.
- **SC-002**: The symlink loop of task T017 prints 11 lines that end in `ok`.
- **SC-003**: `jq -r .skill_id $R/graph-metadata.json` prints `system-skilled-advisor`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
| ------ | ------ | -------- | ------------ |
| Dependency | Decisions D-001 and D-002 | The phase cannot start | The tasks are written for the recommended answers and `plan.md` names what changes otherwise |
| Risk | A replace rewrites the kept short token or a K1 to K3 literal | High | Edit by anchored pattern per file class; T016 lists every remaining line for review |
| Risk | A daemon from this workspace holds the old folder open during the move | Med | T003 stops it and proves it with `pgrep` |
| Risk | The tree does not build until phase 004 | Med | Phases 001 to 004 share one branch and nothing is merged in between |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A. The phase changes names and paths, not work done per call.

### Security
- **NFR-S01**: No new file is tracked that `.gitignore` used to hide. T019 checks the untracked list.

### Reliability
- **NFR-R01**: The primary checkout and its daemon are untouched until the merge in phase 004.

---

## 8. EDGE CASES

- Empty input: a fresh worktree has no `runtime/database/` state and no daemon, so T003 records that and passes.
- Maximum input: the largest file in scope is `leaf-aliases.json` with 118 lines; it is generated, so nobody edits it here.
- Failure path: a `git mv` that fails on a dirty tree exits 128 and leaves nothing moved; clean the workspace and rerun.

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
| ----------- | ------- | ---------- |
| Scope | 18/25 | Files: 103 and 11 links, LOC: about 420 |
| Risk | 16/25 | Auth: N, API: N under D-001 option A, Breaking: Y until phase 004 |
| Research | 6/20 | Research is done; one unknown, the daemon stop |
| Multi-Agent | 5/15 | Workstreams: 1 |
| Coordination | 12/15 | Dependencies: 2 decisions, 4 later phases |
| **Total** | **57/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
| --------- | ------------- | -------- | ------------ | ------------ |
| R-001 | A substring replace changes `skill-advisor.cjs`, `/doctor:skill-advisor` or a K1 to K3 literal | H | M | Anchored patterns; T016 and T018 |
| R-002 | A symlink is missed because `git grep` does not read link targets | M | M | The mode-120000 scan in T005 and the loop in T017 |
| R-003 | A fixture that is a captured baseline is edited as if it were a live expectation | M | M | T013 classifies each fixture first; T018 diffs the frozen files |
| R-004 | Runtime state files named after the launcher are left behind in the moved folder | L | M | They are gitignored and the daemon re-creates them; T003 stops the daemon first |

---

## 11. USER STORIES

### US-001: The skill lives under its family name (Priority: P0)

**As a** maintainer of the Skilled repo, **I want** the advisor skill to live at `.skilled/skills/system-skilled-advisor/` with a matching `name` and `skill_id`, **so that** the three system skills share one naming family and sk-doc accepts the folder.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Nothing historical is rewritten (Priority: P1)

**As a** reader of an old spec or changelog, **I want** captured baselines, changelogs and benchmark reports to stay as they were, **so that** they still record what was true at the time.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

- How is the advisor daemon stopped cleanly? `node .skilled/bin/skill-advisor.cjs --help` lists no stop command. T003 answers it and records the answer.
- Do `command-prompts.jsonl`, `doctor-prompts.jsonl` and `behaviour-fresh-prompts.jsonl` hold live expected ids or captured prompt text? The research classified only `gate2-golden-prompts.jsonl`. T013 classifies them before editing.
- Does anything resolve `.skilled/changelog/<skill name>` by the skill's folder name? T009 renames that link on the assumption it does; T017 proves the link resolves either way.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Acceptance Criteria**: See `acceptance-criteria.md`
- **Cross-phase plan and decisions**: See `../plan.md` and `../decision-record.md`
