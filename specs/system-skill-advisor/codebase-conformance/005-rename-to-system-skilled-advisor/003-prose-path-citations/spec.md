---
title: "Feature Specification: Phase 3: prose-path-citations"
description: "290 prose files cite the old skill path or name. They break nothing, but AGENTS.md line 64 sends every runtime to a hook doc path that no longer exists after the move. This phase updates the citations."
trigger_phrases:
  - "prose path citations"
  - "phase 3 prose path citations"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: prose-path-citations

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
| ------- | ------- |
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | Draft |
| **Created** | 2026-11-29 |
| **Branch** | Set by decision D-002 in `../decision-record.md`; phases 001 to 004 share one branch |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 5 |
| **Predecessor** | ../002-outside-path-consumers/spec.md |
| **Successor** | ../004-rebuilds-and-runtime-verification/spec.md |
| **Handoff Criteria** | No prose file cites the old root; the residue is KEEP lines only |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the Rename the skill system-skill-advisor to system-skilled-advisor specification.

**Scope Boundary**: The 290 `.md`, `.txt` and `.markdown` files in `scratch/scope-files.txt`: 131 outside the skill folder and 159 inside it. Changelog and benchmark prose is excluded by the list's path filter.

**Dependencies**:
- The phase 002 check passes

**Deliverables**:
- `AGENTS.md:64` pointing at `.skilled/skills/system-skilled-advisor/hooks/skill-advisor-hook.md`
- Root docs, skill docs, hook docs, playbooks and feature catalogs on the new path
- The OpenCode playbook page moved to `plugin-utilization/system-skilled-advisor.md` with its inbound links
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Prose that cites `.skilled/skills/system-skill-advisor/` misleads a reader after the move. One citation is read by every session: `AGENTS.md:64` tells each runtime where the advisor hook doc lives, and `~/.claude/CLAUDE.md` is a symlink to that file. The folder's own `SKILL.md` names the plugin file right beside the kept CLI name on lines 207 to 209, so a substring replace would damage the CLI name.

### Purpose
After this phase every live doc cites the new path and name, and the kept short token reads exactly as before.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -vc '^#' scratch/scope-files.txt
290
$ grep -v '^#' scratch/scope-files.txt | grep -c '^.skilled/skills/system-skill-advisor/'
159
$ grep -n system-skill-advisor AGENTS.md | cut -c1-60
64:1. A) Primary: use the Skill Advisor Hook brief the runti
$ readlink ~/.claude/CLAUDE.md
/Users/michelkerkmeester/MEGA/Development/Skilled/AGENTS.md
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Update `AGENTS.md:64`, which also updates `~/.claude/CLAUDE.md` through its symlink
- Update root `README.md`, `INSTALL-SKILLED.md`, `CONTRIBUTING.md`, `SECURITY.md` and `.skilled/skills/README.txt`
- Update the remaining 126 prose files outside the folder and the 159 inside it
- Move the playbook page `plugin-utilization/system-skill-advisor.md` to the plugin's new name and fix its inbound links

### Out of Scope
- `changelog/` and `benchmark/` prose - captured history
- Prose under `specs/` - frozen
- Mentions of `SYSTEM_SKILL_ADVISOR_*`, `system_skill_advisor`, `/tmp/system-skill-advisor` and the plugin id - classes K1 to K4
- Rewording, reflowing or fixing anything else in a touched doc - only the path and the name change

### Files to Change

| File Path | Change Type | Description |
| ----------- | ------------- | ------------- |
| `AGENTS.md` line 64 | Modify | Gate 2 hook doc path |
| Root `README.md`, `INSTALL-SKILLED.md`, `CONTRIBUTING.md`, `SECURITY.md`, `.skilled/skills/README.txt` | Modify | Path and name citations |
| 126 more prose files outside the folder | Modify | READMEs, skill docs, hook docs, playbooks, feature catalogs |
| 159 prose files inside the folder | Modify | `SKILL.md`, `README.md`, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, references, feature catalog, playbook |
| `cli-opencode/manual-testing-playbook/plugin-utilization/system-skill-advisor.md` | Move | Named after the plugin file |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
| ---- | ------------- |
| REQ-001 | `AGENTS.md:64` names the new hook doc path and that path exists |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
| ---- | ------------- |
| REQ-002 | No prose file in the phase scope names the old id outside the KEEP classes |
| REQ-003 | The embedded `AGENTS.md` bodies in `agents-md-manifest.json` match `AGENTS.md` |
| REQ-004 | The kept short-token mentions are unchanged in count |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `sed -n 64p AGENTS.md | grep -c 'system-skilled-advisor/hooks/skill-advisor-hook.md'` prints 1.
- **SC-002**: The T008 residue prints only KEEP lines.
- **SC-003**: `grep -c 'node .skilled/bin/skill-advisor.cjs' .skilled/skills/system-skilled-advisor/SKILL.md` prints the same number as the T002 baseline.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
| ------ | ------ | -------- | ------------ |
| Dependency | Phase 002 handoff | `agents-md-manifest.json` is not updated yet, so T009 would fail | T001 reruns the phase 002 check |
| Risk | A replace turns `skill-advisor.cjs` or `/doctor:skill-advisor` into a name that does not exist | High | The pattern requires the `system-` prefix; T010 compares short-token counts with the T002 baseline |
| Risk | A doc explains a K1 to K4 identifier and is rewritten to a name the code does not use | Med | T005 and T006 leave K lines alone and record them |
| Risk | Editing `AGENTS.md` mid-session changes the instructions of live sessions in every runtime | Low | The edit is one path on one line, done in the workspace, live only after the merge |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A. Prose only.

### Security
- **NFR-S01**: N/A. No credential, permission or input path is in a prose file's change.

### Reliability
- **NFR-R01**: The path on `AGENTS.md:64` must exist at every commit from T003 on; T003 checks it with `test -f`.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a file in the list that no longer matches at build time is dropped by T002 and noted.
- Maximum input: the file with the most lines in scope is checked for K lines before it is edited; no file is edited whole.
- Failure path: a moved playbook page whose inbound link was missed shows up in the T007 link count, which then prints more than 0.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
| ----------- | ------- | ---------- |
| Scope | 15/25 | Files: 290, LOC: about 1,100, Systems: docs |
| Risk | 6/25 | Auth: N, API: N, Breaking: N |
| Research | 2/20 | None |
| Multi-Agent | 6/15 | Workstreams: can split by directory |
| Coordination | 6/15 | Dependencies: phase 002 |
| **Total** | **35/100** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should prose that describes the K1 to K4 identifiers say they are legacy names? The plan leaves that prose unchanged; adding the explanation is a separate change the operator may ask for.
- None other. The file list is complete as of 2026-11-29 and T002 regenerates it.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Acceptance Criteria**: See `acceptance-criteria.md`
- **Cross-phase plan and decisions**: See `../plan.md` and `../decision-record.md`
