---
title: "Implementation Plan: Continuous improvement loop for system-skilled-bots"
description: "One cycle per dispatch: a deep-review fan-out on the cycle's area across four CLI lineages, triage against the code, fix waves by CLI workers with failing-first tests, then the runtime, playbook and packet gates."
trigger_phrases:
  - "continuous improvement plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Continuous improvement loop for system-skilled-bots

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (bots runtime), Node CommonJS (`bots.cjs`), Markdown docs |
| **Framework** | None; the runtime is a set of contract libraries |
| **Storage** | Files and SQLite under the bots state root (tests use temporary roots) |
| **Testing** | Vitest (`npm test`), `tsc --noEmit` (`npm run typecheck`), the playbook validator |

### Overview
Each cycle reviews one area of the skill with a four-lineage deep-review fan-out, confirms each finding against the code, and fixes the confirmed ones through CLI workers. The gates prove it: the runtime suite and typecheck, the playbook validator and strict validation on this packet, all on the cycle's head.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `suite-lock.sh <runtime> npm test` and `npm run typecheck` exit 0 and the playbook validator prints `violations=0`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Review, triage, fix.

### Key Components
- **Review fan-out**: `fanout-run.cjs` with lineages on cli-pi DeepSeek V4.1 Flash max, cli-pi GLM 5.3 Flash max, cli-codex Luna xhigh fast and cli-devin SWE-2 max; state in `review/cycle-NN/`.
- **Fix workers**: the worker scripts in the overnight state folder, one change per brief, each worker on its own files.

### Data Flow
The fan-out writes each lineage's findings under `review/cycle-NN/lineages/`. The orchestrator confirms each finding by reading the code or by a failing test, briefs a worker per confirmed fix, checks the diff, runs the gates and commits.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/*.ts` | Owns the bots behavior | update per confirmed finding | the failing-first test for each fix |
| `bots.cjs`, docs, command assets | Expose the behavior to the operator | update when a fix changes what they describe | `rg` for the changed wording, the playbook validator |

Required inventories:
- Same-class producers: each cycle row names the `rg` it ran for the fixed pattern.
- Consumers of changed symbols: each fix's commit body names the callers it checked.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup merges `origin/system-skilled-bots`, picks the cycle's area and records the baseline gates. Implementation runs the review fan-out, triages and lands the fix waves. Verification runs the gates on the head and writes the `cycles.md` row. The ordered work is in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The function each fix changes | Vitest, a test that fails before the fix |
| Integration | The whole runtime suite and typecheck | `suite-lock.sh` with `npm test` and `npm run typecheck` |
| Manual | The playbook package shape | `validate-playbook-package.cjs` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| cli-pi, cli-codex and cli-devin routes | External | Green (smoke-tested in cycle 01) | The cycle runs on the remaining lanes |
| `suite-lock.sh` | Internal | Green | Full suites would collide with other units' runs |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a gate goes red on a fix commit, or the coordinator's merge shows a regression.
- **Procedure**: `git revert <sha>` on the fix commit in WT 648, a new commit, never an amend or reset.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The coordinator's merge of the previous cycle | Implementation |
| Implementation | The baseline gates | Verification |
| Verification | Every fix commit of the cycle | The handoff line |
<!-- /ANCHOR:phase-deps -->

---
