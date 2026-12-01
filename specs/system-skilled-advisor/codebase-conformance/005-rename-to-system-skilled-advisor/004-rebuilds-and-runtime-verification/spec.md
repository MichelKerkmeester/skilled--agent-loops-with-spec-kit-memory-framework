---
title: "Feature Specification: Phase 4: rebuilds-and-runtime-verification"
description: "After the edits the generated files still describe the old skill: leaf manifests, dist, the skill graph, the graph export and the trigger index. This phase regenerates them in order, then proves the rename on every runtime, in the doctor checks and in CI."
trigger_phrases:
  - "rebuilds and runtime verification"
  - "phase 4 rebuilds and runtime verification"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: rebuilds-and-runtime-verification

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
| ------- | ------- |
| **Level** | 2 |
| **Priority** | P0 |
| **Status** | In Progress |
| **Created** | 2026-11-29 |
| **Branch** | Set by decision D-002 in `../decision-record.md`; phases 001 to 004 share one branch |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 5 |
| **Predecessor** | ../003-prose-path-citations/spec.md |
| **Successor** | ../005-barter-overlay-and-cite-redirect/spec.md |
| **Handoff Criteria** | The rebuilds ran in order, the suites match their baselines, every runtime shows the brief and a commit that contains the rename exists |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the Rename the skill system-skill-advisor to system-skilled-advisor specification.

**Scope Boundary**: No hand edit. The phase regenerates 7 tracked files (`leaf-manifest.json`, `leaf-aliases.json`, `runtime/scripts/skill-graph.json`, the trigger index and its three sidecars) and the gitignored `runtime/dist/` and `skill-graph.sqlite`, then verifies. A failing check sends the fix back to the phase that owns the file.

**Dependencies**:
- The phase 003 check passes
- The advisor runtime's and the spec-kit runtime's dependencies are installed in the workspace
- The operator's go-ahead for the push and, later, the merge

**Deliverables**:
- Regenerated leaf manifests, dist, skill graph, graph export and trigger index set
- `scratch/suite-results.txt` with each suite's counts beside the phase 001 baseline
- `scratch/runtime-brief.txt` with one observed advisor brief per runtime
- A green CI run on the pushed branch
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The generated projections are built from the files phases 001 to 003 edited, so until they are rebuilt they describe a skill that is no longer there: the leaf manifests carry the old id, `dist/` holds 14 files with old paths, the skill graph is keyed on the old `skill_id` and the trigger index points at the old folder. A hook that cannot resolve its path drops the advisor brief without an error, so only a prompt on each runtime shows whether the rename worked there.

### Purpose
After this phase the advisor answers under its new id on every runtime, the suites match their baselines, and CI selects and passes the jobs for the new path.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git ls-files .skilled/skills/system-skill-advisor/leaf-manifest.json .skilled/skills/system-skill-advisor/leaf-aliases.json .skilled/skills/system-skill-advisor/runtime/scripts/skill-graph.json .skilled/skills/system-spec-kit/runtime/data/trigger-index.json | wc -l
       4
$ grep -E 'trigger-index.json|corpus-manifest.json|generation-diagnostics.json|phrase-variants.json' ../002-outside-path-consumers/scratch/scope-files.txt
.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json:1759
.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/generation-diagnostics.json:650
.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/phrase-variants.json:186
.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1114
$ pgrep -fl system-skill-advisor | wc -l
       4
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Run the five rebuilds in the order of `../research/research.md` section 9
- Run the five suites and compare each with its phase 001 baseline
- Run `/doctor:runtime-mirrors`, `/doctor:symlink` check, `/doctor:skill-advisor` and `/doctor:agents-md` check
- Show the advisor brief on Claude Code, OpenCode, Pi, Cursor, Vibe and DSH with one fresh prompt each
- Push the branch after the operator's go-ahead and read the CI result
- Stop the primary checkout's daemon and back up its graph database before the merge lands

### Out of Scope
- Hand edits to any file - a failing check goes back to phase 001, 002 or 003
- The merge itself - the operator's action
- Old-id rows in the trigger index that come from `specs/` and changelogs - class F2, kept by design
- Daemons running from other worktrees - listed for the operator, not stopped

### Files to Change

| File Path | Change Type | Description |
| ----------- | ------------- | ------------- |
| `$R/leaf-manifest.json`, `$R/leaf-aliases.json` | Regenerate | `ci-skill-root-metadata.cjs --fix` |
| `$R/runtime/dist/` (gitignored) | Regenerate | `npm ci && npm run build` |
| `$R/runtime/database/skill-graph.sqlite` (gitignored) | Regenerate | `advisor_rebuild`, `skill_graph_scan`, `skill_graph_validate` |
| `$R/runtime/scripts/skill-graph.json` | Regenerate | `skill_graph_compiler.py --export-json` |
| `trigger-index.json` and three sidecars | Regenerate | `generate-trigger-index.mjs` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
| ---- | ------------- |
| REQ-001 | The five rebuilds exit 0 in the stated order |
| REQ-002 | Each of the five suites has no failure that its baseline did not have |
| REQ-003 | A fresh prompt on each of the six runtimes shows the advisor brief |
| REQ-004 | The three doctor checks and the agents-md check report no drift |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
| ---- | ------------- |
| REQ-005 | CI is green on the pushed branch and each of the six workflows that name the skill ran |
| REQ-006 | No untracked build or database file appears after the rebuilds |
| REQ-007 | Frozen history has no diff against the base commit |
| REQ-008 | No code line added by the rename carries a packet label |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node .skilled/bin/skill-advisor.cjs advisor_status --workspace-root "$PWD" --format text` exits 0 and names `system-skilled-advisor`.
- **SC-002**: `scratch/suite-results.txt` shows no new failure in any of the five suites.
- **SC-003**: `scratch/runtime-brief.txt` holds six lines that end in `brief: yes`.
- **SC-004**: `git status --porcelain --untracked-files=all | grep -c '^??'` prints 0.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
| ------ | ------ | -------- | ------------ |
| Dependency | Operator go-ahead for the push | No CI evidence | Everything else in the phase runs first; the phase stays open on REQ-005 |
| Risk | A runtime drops the brief without an error because its hook path is stale | High | T016 checks each runtime with a real prompt and records the hook file it loaded |
| Risk | A suite passes because it did not run, such as a stale build that refused to start | High | T008 to T010 compare test counts with the baseline, not only the exit code |
| Risk | The primary checkout's daemon keeps serving the old tree after the merge | Med | T019 stops it and backs up the database before the merge lands |
| Risk | A missed `.gitignore` glob leaves build output untracked | Med | T012 lists untracked files after the build |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A. No performance claim is made. Nothing here was timed.

### Security
- **NFR-S01**: `advisor_rebuild` and `skill_graph_scan` are mutation commands and need `--trusted`; no other trust setting changes.

### Reliability
- **NFR-R01**: The graph database is backed up before `advisor_rebuild`, and `/doctor:skill-advisor` rebuild restores the backup on failure.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a fresh worktree has no `skill-graph.sqlite`; T005 records that there is nothing to back up and continues.
- Maximum input: the trigger index set holds about 3,700 old-id lines today and keeps the ones from frozen sources, so T007 checks the live skill's rows by path, never the total.
- Failure path: a rebuild that exits non-zero stops the phase at that step; later rebuilds are not run on top of it.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
| ----------- | ------- | ---------- |
| Scope | 10/25 | Files: 7 regenerated, hand-edited LOC: 0, Systems: build, graph, retrieval, six runtimes, CI |
| Risk | 18/25 | Auth: N, API: N, Breaking: Y if a runtime loses the brief |
| Research | 5/20 | One open item: per-runtime failure mode |
| Multi-Agent | 6/15 | Workstreams: runtimes can be checked in parallel |
| Coordination | 12/15 | Dependencies: phases 001 to 003, two operator go-aheads |
| **Total** | **51/100** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- How does each runtime fail when its hook link is stale: an error, or a silent missing brief? The research could not answer before the cutover. T016 records what each runtime did.
- Which runtimes beyond the six with a hook or plugin entry show a brief? Codex, Devin and Hermes have no advisor hook link in the symlink census. T016 checks them through the CLI call only and records that.
- Does a branch push to this repository run all six workflows, or do some run only on `main` or on a pull request? T017 records which ran.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Acceptance Criteria**: See `acceptance-criteria.md`
- **Cross-phase plan and decisions**: See `../plan.md` and `../decision-record.md`
