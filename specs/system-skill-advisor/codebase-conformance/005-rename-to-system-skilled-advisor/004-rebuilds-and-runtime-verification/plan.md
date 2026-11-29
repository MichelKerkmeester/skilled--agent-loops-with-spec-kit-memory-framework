---
title: "Implementation Plan: Phase 4: rebuilds-and-runtime-verification"
description: "Run the five rebuilds in the research's order, compare each suite with its baseline, run three doctor checks, show the advisor brief on each runtime and get CI green on a pushed branch. No file is edited by hand."
trigger_phrases:
  - "rebuilds and runtime verification plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: rebuilds-and-runtime-verification

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
| -------- | ------- |
| **Language/Stack** | Node, npm, Python 3, shell |
| **Framework** | `ci-skill-root-metadata.cjs`, `tsc` through `npm run build`, `skill-advisor.cjs`, `skill_graph_compiler.py`, `generate-trigger-index.mjs`, vitest |
| **Storage** | `skill-graph.sqlite` and `runtime/dist/`, both gitignored and rebuilt here |
| **Testing** | Five suites against the phase 001 baseline, four doctor checks, one prompt per runtime, CI |

### Overview
Five rebuilds run in a fixed order because each reads what the one before wrote: leaf manifests, then the build, then the graph, then the graph export, then the trigger index. Verification follows from cheapest to most expensive: suites, the untracked list, doctor checks, one prompt per runtime, then CI on a pushed branch. The phase edits nothing by hand.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The phase 003 check passes
- [ ] `scratch/baseline.txt` from phase 001 holds five `suite:` lines
- [ ] `npm ci` has run in `$R/runtime` and in `.skilled/skills/system-spec-kit`

### Definition of Done
- [ ] Every row of `acceptance-criteria.md` is `Met`
- [ ] `scratch/runtime-brief.txt` holds six `brief: yes` lines
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Ordered regenerate, then verify

### Key Components
- **Rebuild chain**: five commands, each a precondition of the next.
- **Suites**: advisor runtime, spec-kit runtime, `.skilled/bin` vitest files, `.opencode/plugins/tests`, doctor script tests.
- **Runtime checks**: Claude Code, OpenCode, Pi, Cursor, Vibe and DSH each load the advisor through a different hook or plugin entry.

### Data Flow
`ci-skill-root-metadata.cjs` reads `leaf-manifest.config.json` and writes the leaf manifests. The build reads the sources and writes `dist/` and the freshness record. `advisor_rebuild` and `skill_graph_scan` read every skill's `graph-metadata.json` and write `skill-graph.sqlite`. The compiler exports that graph to `skill-graph.json`. The trigger index generator reads trigger phrases from specs, skills, hooks and changelogs and writes the index and its sidecars.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
| --------- | -------------- | -------- | -------------- |
| `leaf-manifest.json`, `leaf-aliases.json` | Generated from the leaf config | regenerate | T003 |
| `runtime/dist/` | What every hook and the CLI actually run | regenerate | T004 and T012 |
| `skill-graph.sqlite` | The daemon's graph | regenerate after backup | T005 |
| `runtime/scripts/skill-graph.json` | Tracked export of the graph | regenerate | T006 |
| Trigger index and three sidecars | Gate 1 lookup data | regenerate | T007 |
| Hook or plugin entry of each runtime | Shows the advisor brief | not edited here | T016 |

Required inventories:
- Same-class producers: the five commands of `../research/research.md` section 9; no sixth generated file was found by the research.
- Consumers of the rebuilt graph: `node .skilled/bin/skill-advisor.cjs advisor_status` and each runtime's hook.
- Matrix axes: six runtimes by two observations (brief visible, hook file loaded). Six rows.
- Algorithm invariant: each suite's test count is at least its baseline count, and its failure list is a subset of the baseline's.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reruns the phase 003 check and installs dependencies under `.skilled/skills/system-skilled-advisor/runtime`. Implementation runs the five rebuilds in order, starting with `leaf-manifest.json`. Verification runs the suites, the doctor checks, one prompt per runtime and CI, recorded in `scratch/suite-results.txt` and `scratch/runtime-brief.txt`.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

- **Entry condition**: the phase 003 check passes and dependencies are installed in the workspace.
- **Observable check**: T003 to T007 exit 0 in order, `scratch/suite-results.txt` shows no new failure, the four doctor checks report no drift, `scratch/runtime-brief.txt` holds six `brief: yes` lines, CI is green and T012 prints 0.
- **Because D-001 was answered "rename" (D-004 permanent fallback)**: T016 checks each runtime twice, once with a client that still uses the old socket directory, service name, plugin id and environment names and once with the new ones, and both must show the brief while the compatibility window is open.
- **Comment rule**: no spec path, packet or phase number, task id, requirement id or decision id goes into a code comment. A comment keeps the durable reason only.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
| ----------- | ------- | ------- |
| Unit and integration | Advisor runtime suite, spec-kit runtime suite, `.skilled/bin` vitest files, plugin tests, doctor script tests | `vitest`, `node --test`, each with the command its workflow runs |
| System | Mirrors, symlinks, advisor health, AGENTS.md embed | `/doctor:runtime-mirrors`, `/doctor:symlink`, `/doctor:skill-advisor`, `/doctor:agents-md` |
| Manual | One fresh prompt on each of six runtimes | Each runtime's own client |
| CI | Six workflows on the pushed branch | `gh run list --branch <branch>` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
| ------------ | ------ | -------- | ------------------- |
| Phase 003 handoff | Internal | Red | The rebuilds would read half-edited sources |
| Operator go-ahead to push | External | Red | REQ-005 stays unmet |
| Installed clients for the six runtimes | External | Yellow | A runtime that cannot be started is recorded as not checked and its row stays unmet |
| `gh` CLI | Internal | Green | Read the run result in the browser instead |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a runtime shows no brief after its owning phase re-checked the hook path, a suite gains a failure that three fix attempts do not remove, or CI fails on a path the rename moved.
- **Procedure**: before the merge, discard the workspace. After the merge, `git revert -m 1 <merge commit>`, rerun T003 to T007 on the reverted tree, restore `skill-graph.sqlite` from the T019 backup and restart the daemon under the old path.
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
| Setup | Phase 003 | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation, operator go-ahead for the push | Phase 005 and the merge |
<!-- /ANCHOR:phase-deps -->

---

