---
title: "Implementation Plan: Give a single-executor iteration the child-dispatch preamble"
description: "Prefix the fan-out child preamble in the shared prompt reader."
trigger_phrases:
  - "dispatch gate preamble plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Give a single-executor iteration the child-dispatch preamble

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS, TypeScript tests |
| **Framework** | None |
| **Storage** | None |
| **Testing** | Vitest |

### Overview
Every executor kind in the dispatcher reads the iteration prompt through `readPrompt`. Prefixing the preamble there covers every kind in one place. The wording is copied from the fan-out runner, and a test reads both scripts so the two cannot drift apart unseen.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `npx vitest run tests/unit/dispatch-iteration-preamble.vitest.ts` prints 2 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Prompt prefix built in the one shared prompt reader

### Key Components
- **childDispatchPreamble**: the three opening lines bound to the artifact folder
- **readPrompt**: preamble, then the persona-wrapped iteration prompt

### Data Flow
An executor kind calls `readPrompt(context)`. It returns the preamble with the context's artifact folder, a blank line, then the iteration prompt wrapped in the agent persona. The kind passes that text to its CLI as before.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `readPrompt` | Shared prompt reader | Update: preamble prefix | `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration-preamble.vitest.ts:34` |
| Claude, builtin, opencode, codex and DeepSeek dispatch | Callers | Unchanged: they receive the prefixed prompt | Dispatch tests, 96 of 96 |
| Fan-out lineage prompt | Wording source | Unchanged | `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration-preamble.vitest.ts:67` |

Required inventories:
- Callers of `readPrompt`: `rg -n 'readPrompt\(' .skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs` shows six call sites, all inside the dispatcher.
- Matrix axes: research or review, executor kind, persona or none.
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
| Unit | Prefix for research and review | Vitest |
| Unit | Wording matches the fan-out runner | Vitest |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Fan-out lineage prompt wording | Internal | Green | The wording test would have no source to match |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: An executor misreads the preamble and skips work it should do.
- **Procedure**: Revert the phase commit. Iteration prompts return to the bare prompt.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Research child 001 and the prior build child | Implementation |
| Implementation | Setup baselines | Verification |
| Verification | Implementation | The next build child |
<!-- /ANCHOR:phase-deps -->

---
