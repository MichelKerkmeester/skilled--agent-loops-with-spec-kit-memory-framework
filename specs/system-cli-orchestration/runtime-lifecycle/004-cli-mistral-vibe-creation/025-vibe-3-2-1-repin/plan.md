---
title: "Implementation Plan: Phase 25: vibe-3-2-1-repin"
description: "Capture 3.2.1 first, then move the pin and the changed contract through the packet docs, the dispatch rule check and the deep-loop runner, and prove it with one live dispatch."
trigger_phrases:
  - "vibe 3 2 1 repin plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 25: vibe-3-2-1-repin

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js ESM and CommonJS, TypeScript tests, Markdown |
| **Framework** | node:test and vitest |
| **Storage** | None |
| **Testing** | `node --test` for the rule suite, vitest for the hooks, the runner and the bots runtime |

### Overview
Capture vibe 3.2.1 in scratch directories with harmless prompts, then change only what the capture contradicts or pins. Prove the change with the touched suites and one live dispatch.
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
- [ ] `node --test .skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs` prints `fail 0`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single contract edit.

### Key Components
- **`dispatch-rule-checks.mjs`**: parses `--thinking` and refuses levels below max in `vibe-closed-roster`.
- **`fanout-run.cjs`**: owns the runner's version pin and read-only tool list.

### Data Flow
The preflight hook reads the command text, the rule check parses its flags and the live run writes `export.json`, which the caller reads for the verdict.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `dispatch-rule-checks.mjs` | Owns the roster rule | update | `node --test` on its suite |
| `fanout-run.cjs` | Enforces the version before a lineage | update | `vitest` on `fanout-run.vitest.ts` |
| `session-readers/vibe.mjs` | Reads 3.2.1 journals | unchanged | loaded three 3.2.1 journals and listed their tool calls |
| `.vibe/hooks.toml` | Registers the 18 guards | unchanged | live env guard deny on 3.2.1 |
| `.vibe/config.toml` | Holds the roster rows | comment only | no setting changed |

Required inventories:
- Same-class producers: `rg -n '3\.1\.2' --glob '!specs/**' .` lists every pin.
- Consumers of changed symbols: `rg -n 'VIBE_VERSION|VIBE_READ_ONLY_TOOLS' .skilled`.
- Matrix axes: `--thinking` absent, `max`, a lower level, a bare flag and an unexpanded variable.
- Algorithm invariant: only the exact value `max` passes.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The roster rule and the runner pin | node:test, vitest |
| Integration | Hook suites, runner suites and bots suites | vitest |
| Manual | One live deepseek-flash dispatch with `--add-dir` | `vibe` on 3.2.1 |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `vibe 3.2.1` | External | Green | No capture and no live proof |
| `MISTRAL_API_KEY` | External | Green | No live proof |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A suite regresses or the live dispatch does not finish.
- **Procedure**: Revert the working-tree changes to the files listed in `spec.md`, since nothing is committed.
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
| Verification | Implementation | Close |
<!-- /ANCHOR:phase-deps -->

---
