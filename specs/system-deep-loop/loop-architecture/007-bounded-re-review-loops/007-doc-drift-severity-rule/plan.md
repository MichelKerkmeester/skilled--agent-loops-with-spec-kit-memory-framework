---
title: "Implementation Plan: Rate documentation drift by what a reader does with it"
description: "State the drift rule once and point the deep-review surfaces at it."
trigger_phrases:
  - "doc drift severity rule plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Rate documentation drift by what a reader does with it

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown doctrine and templates, TypeScript tests |
| **Framework** | None |
| **Storage** | None |
| **Testing** | Vitest |

### Overview
The rule lives in the shared review doctrine, where severity is defined. The deep-review severity table and its iteration prompt each get one line that carries both sides of the rule and names the doctrine section, so a reviewer reading either surface applies it. A test checks the section exists once and the two pointers stay in step.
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
- [x] `npx vitest run tests/unit/doc-drift-severity-rule.vitest.ts` prints 2 passed
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
One doctrine section plus two pointer lines

### Key Components
- **Documentation Drift section**: the rule with its P2 and P1 sides
- **Pointer lines**: one in the severity table, one in the iteration prompt

### Data Flow
The iteration prompt is rendered from the template for every review iteration, so each reviewer sees the pointer line next to the severity scale. A reviewer who needs the detail follows it to `review-core.md` §2.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `review-core.md` §2 | Review doctrine | Update: new section | `.skilled/skills/system-deep-loop/runtime/tests/unit/doc-drift-severity-rule.vitest.ts:33` |
| Deep-review severity table | Skill doc | Update: pointer line | `.skilled/skills/system-deep-loop/runtime/tests/unit/doc-drift-severity-rule.vitest.ts:44` |
| Iteration prompt template | Rendered per iteration | Update: pointer line | `.skilled/skills/system-deep-loop/runtime/tests/unit/doc-drift-severity-rule.vitest.ts:44` |
| Golden review prompt pack | Fixture | Update: same line | Review golden tests, 14 of 14 |

Required inventories:
- Surfaces that define review severity: `rg -n 'Severity scale|SEVERITY DEFINITIONS' .skilled/skills/sk-code/sk-code-review .skilled/skills/system-deep-loop/deep-review` lists the three changed.
- Matrix axes: descriptive drift, a documented step, an accepted contract, an expected value, a scope gap.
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
| Unit | Rule section and pointer lines | Vitest |
| Golden | Default review prompt pack | Vitest |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Golden review fixture | Internal | Green | A template change without the fixture line fails the golden test |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: Reviewers rate wrong guidance P2 under the new wording.
- **Procedure**: Revert the phase commit. The three surfaces return to their prior wording.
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
