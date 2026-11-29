---
title: "Feature Specification: Phase 2: outside-path-consumers"
description: "115 machine-read files outside the skill folder still point at the old root after the move. Some fail loudly, and the CI path filters, .gitignore globs and cleanup matchers fail without an error. This phase updates all of them and their tests."
trigger_phrases:
  - "outside path consumers"
  - "phase 2 outside path consumers"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: outside-path-consumers

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
| ------- | ------- |
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | Set by decision D-002 in `../decision-record.md`; phases 001 to 004 share one branch |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 5 |
| **Predecessor** | ../001-skill-folder-move-and-identity/spec.md |
| **Successor** | ../003-prose-path-citations/spec.md |
| **Handoff Criteria** | Every machine-read file outside the folder points at the new root; the residue is KEEP lines and the four regenerated files |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the Rename the skill system-skill-advisor to system-skilled-advisor specification.

**Scope Boundary**: The 115 files in `scratch/scope-files.txt`: 113 code, config and test files outside the skill folder and two machine-read `.txt` files. The moved launcher and plugin belong to phase 001. Four of the 115 are regenerated in phase 004 and are not hand-edited.

**Dependencies**:
- The phase 001 check passes
- Decision D-001 answered, because eight files in this scope hold a K1, K2 or K3 literal

**Deliverables**:
- `.gitignore`, the two cleanup scripts, six workflows and the setup action on the new paths
- Launcher, IPC, build, hook, plugin, doctor and create-command consumers on the new root
- 50 test files asserting the new root
- `scratch/drift-guard-reader.txt` and `scratch/snapshot-refresh.txt` answering two open research items
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
After phase 001 the launcher imports, the build freshness registry, the hook entry paths of each runtime and the doctor commands point at a folder that no longer exists, so they error. The CI path filters, the `.gitignore` globs and the process matchers in the cleanup scripts do not error: a stale filter stops selecting the job, a stale glob lets build output show up as untracked, and a stale matcher no longer recognizes the daemon.

### Purpose
After this phase every machine-read consumer outside the folder names the new root, and the silent ones are proven with a positive check each.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -vc '^#' scratch/scope-files.txt
115
$ grep -cE 'test|vitest|/tests/' scratch/scope-files.txt
50
$ grep -c system-skill-advisor .gitignore
41
$ grep -E '^\.github/' scratch/scope-files.txt
.github/actions/setup/action.yml:5
.github/scripts/tests/broken-move-drill.sh:3
.github/workflows/advisory-checks.yml:2
.github/workflows/prompt-card-sync.yml:2
.github/workflows/routing-registry-drift.yml:11
.github/workflows/skill-advisor-stress.yml:18
.github/workflows/skill-doc-frontmatter.yml:5
.github/workflows/spec-kit-check.yml:10
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Update the silent-failure files: `.gitignore`, `orphan-mcp-sweeper.sh`, `session-cleanup.sh`, six workflows and the setup action
- Update the loud consumers: launcher and IPC, build and freshness, runtime hooks and plugins, doctor and create commands, guards and identity inputs
- Update the 50 test files and move `.opencode/plugins/tests/system-skill-advisor.test.cjs` to the plugin's new name
- Trace the run-time reader of the deep-loop `driftGuard` field and find the refresh command for the sk-doc snapshots

### Out of Scope
- `trigger-index.json`, `corpus-manifest.json`, `generation-diagnostics.json` and `phrase-variants.json` - phase 004 regenerates them
- Existing rows of `cite-drift-redirects.json` and `relocation-ledger.json`, historical rows of the two sk-doc snapshots and the `anchor-repair-sample` fixtures - captured history
- Removing the legacy environment names and the `system_skill_advisor` token: under D-001 and D-004 they are renamed and the old forms stay accepted as K4 fallbacks

### Files to Change

| File Path | Change Type | Description |
| ----------- | ------------- | ------------- |
| `.gitignore` (41 lines) | Modify | Build output, database and lease globs |
| `.skilled/scripts/orphan-mcp-sweeper.sh` (5), `session-cleanup.sh` (2) | Modify | Launcher and server process matchers |
| Six files under `.github/workflows/`, `.github/actions/setup/action.yml`, `.github/scripts/tests/broken-move-drill.sh` | Modify | Path filters, `npm --prefix`, `working-directory`, cache keys |
| `.skilled/bin/skill-advisor.cjs` (5), `.skilled/bin/lib/launcher-ipc-bridge.cjs` (4), `system-spec-kit/shared/ipc/socket-server.ts` (3) | Modify | Runtime root and freshness key; K1 and K2 literals stay |
| `dist-freshness.cjs` (4), `finalize-dist.mjs`, `deploy-mcp.sh`, `check-source-dist-alignment.ts` | Modify | Package id, root and rebuild command |
| Hook and plugin entries for Claude, Cursor, OpenCode, Pi and Vibe | Modify | Dist and import paths |
| Doctor and create command assets and scripts, `_routes.yaml` | Modify | Root paths; the `/doctor:skill-advisor` route name stays |
| 50 test files | Modify | Assertions on the live root |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
| ---- | ------------- |
| REQ-001 | No machine-read file in the phase scope names the old root outside the KEEP classes and the four regenerated files |
| REQ-002 | The new `runtime/dist` and `runtime/database` paths are ignored by git |
| REQ-003 | Every workflow path filter that named the old root names the new one |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
| ---- | ------------- |
| REQ-004 | The cleanup scripts match the new launcher and server process strings |
| REQ-005 | The `driftGuard` reader and the snapshot refresh command are recorded, or recorded as not found with the searches that were run |
| REQ-006 | The short-token names are unchanged |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The T017 residue prints only KEEP lines and the four regenerated files.
- **SC-002**: `git check-ignore -q .skilled/skills/system-skilled-advisor/runtime/dist/x.js; echo $?` prints 0.
- **SC-003**: `grep -c 'skills/system-skill-advisor' .github/workflows/*.yml .github/actions/setup/action.yml` prints 0 for every file.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
| ------ | ------ | -------- | ------------ |
| Dependency | Phase 001 handoff | Files in this scope import paths that do not exist yet | T001 reruns the phase 001 check |
| Risk | A CI path filter is missed and its job stops running without an error | High | T007 checks every workflow by count and phase 004 watches the jobs run on a pushed branch |
| Risk | A `.gitignore` glob is missed and build output becomes untracked noise | Med | T019 uses `git check-ignore` on the new paths; phase 004 checks the untracked list after the build |
| Risk | `agents-md-manifest.json` embeds `AGENTS.md` bodies and drifts from the file phase 003 edits | Med | T012 edits the embedded line and phase 003 task T009 compares the two |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A. Paths and names change, not work done per call.

### Security
- **NFR-S01**: The `Bash(node .skilled/bin/skill-advisor.cjs *)` permission rule is unchanged, checked by T018.

### Reliability
- **NFR-R01**: A hook that cannot find its dist path drops the advisor brief without an error on that runtime. Phase 004 checks each runtime.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a file in the list that no longer matches at build time is dropped from the list by T002 and noted.
- Maximum input: `trigger-index.json` holds 1,114 old-id lines and its three sidecars 2,595 more; none is edited by hand.
- Failure path: a workflow that fails to parse after the edit fails T018 with the parser's exit code and message.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
| ----------- | ------- | ---------- |
| Scope | 17/25 | Files: 115, hand-edited LOC: about 570, Systems: CI, hooks of five runtimes, build, doctor |
| Risk | 14/25 | Auth: N, API: N under D-001 option A, Breaking: silent classes |
| Research | 6/20 | Two open research items traced in Setup |
| Multi-Agent | 4/15 | Workstreams: 1 |
| Coordination | 9/15 | Dependencies: phase 001, D-001 |
| **Total** | **50/100** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Which code reads `driftGuard` in `.skilled/skills/system-deep-loop/mode-registry.json` at run time? Only its test paths were traced. T003.
- Which command refreshes `durable-directory-manifest.json` (48 lines) and `baseline-readme-verdicts.json` (60 lines)? Not found by the research. T004.
- Do the two `anchor-repair-sample` fixture files, whose own names carry old spec paths, have a reader that derives the path from the name? The plan treats them as frozen; T015 confirms their test still passes in phase 004.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Acceptance Criteria**: See `acceptance-criteria.md`
- **Cross-phase plan and decisions**: See `../plan.md` and `../decision-record.md`
