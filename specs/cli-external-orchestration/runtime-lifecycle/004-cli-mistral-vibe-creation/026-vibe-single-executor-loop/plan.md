---
title: "Implementation Plan: Phase 26: vibe-single-executor-loop"
description: "Adds a cli-mistral-vibe case to dispatch-iteration.cjs that reuses the fan-out Vibe builder, runs from the artifact folder and judges the run from export.json, then points both workflow YAML branches at it."
trigger_phrases:
  - "vibe single executor loop plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 26: vibe-single-executor-loop

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS scripts and TypeScript under `system-deep-loop/runtime` |
| **Framework** | None, the deep-loop runtime and its workflow YAMLs |
| **Storage** | None, the artifact folder on disk |
| **Testing** | Vitest (`npx vitest run --no-coverage`) and `tsc --noEmit` |

### Overview
`runMistralVibe` follows the harness handler: it builds the command with `buildLineageCommand`, starts it in the artifact folder, passes the packet and child markers through `dispatchEnv` and removes the run's files in a finally block. The builder gets no `repoRoot`, so the home takes its config and guard hooks from the runtime's own checkout.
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
- [ ] `npx vitest run --no-coverage` in the runtime prints every file passed, and `tsc --noEmit` exits 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
One handler per executor kind inside the dispatcher's switch, each building its command through the shared fan-out builder.

### Key Components
- **`runMistralVibe`** (`dispatch-iteration.cjs`): builds, runs and cleans up one Vibe iteration.
- **`DISPATCH_ENV_KEYS`** (`executor-audit.ts`): admits the three child keys the handler names for this kind.

### Data Flow
The workflow step passes the rendered prompt path and the spec folder. The handler prepends the repository-root line, builds the command, runs it through `runAuditedExecutorCommand` and lets `validateVibeCompletion` read `vibe-output/export.json` before the cleanup removes it.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `dispatch-iteration.cjs` | Single-iteration dispatcher for every CLI kind | Update: kind, handler, `--spec-folder` rule | `dispatch-iteration.vitest.ts` |
| `executor-audit.ts` `DISPATCH_ENV_KEYS` | Admits caller-named env keys per kind | Update: three Vibe keys | the finished-run cell checks each key reached the child |
| Both workflow YAMLs | Single-executor branch | Update: call the dispatcher | `executor-branch-contract.vitest.ts` |
| `workflow-steps.cjs` `refuse-single-vibe` | The refusal | Removed | `rg -n 'refuse-single-vibe'` prints only the negative test |
| `fanout-run.cjs` Vibe builder | Fan-out lineage command | Unchanged | the fan-out suite |

Required inventories:
- Same-class producers: `rg -n 'refuse-single-vibe|runs only as a fan-out lineage|fan-out only' --glob '!specs/**'`.
- Consumers of changed symbols: `rg -n 'DISPATCH_ENV_KEYS|EXECUTOR_KIND_NAMES' .skilled/skills/system-deep-loop`.
- Matrix axes: export outcome (finished, unfinished) by `--spec-folder` (given, missing).
- Algorithm invariant: no `vibe-home`, `vibe-output` or `vibe-prompt.txt` remains in the artifact folder after any exit.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads the harness handler, the Vibe builder and the three test files and records their baseline. Implementation adds the handler and the env keys, switches both YAML branches and rewrites the docs. Verification runs the runtime suite, the typecheck, the contract compile and one stubbed and one live Vibe dispatch. Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The handler with a stub `vibe`: finished run, unfinished run, missing `--spec-folder` | Vitest |
| Integration | Both YAML branches call the dispatcher | Vitest branch contract |
| Manual | One live review iteration on `deepseek-flash` | `dispatch-iteration.cjs` from the Skilled checkout |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `vibe 3.2.1` and the Vibe sign-in key | External | Green, `vibe --version` printed 3.2.1 on 2026-12-10 | The live run cannot happen, the stub tests still run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a deep-loop run with another executor kind fails at dispatch after this change.
- **Procedure**: revert the phase commit, which restores the refusal branch and the subcommand.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | None | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The Barter re-review iteration that runs on Vibe |
<!-- /ANCHOR:phase-deps -->

---
