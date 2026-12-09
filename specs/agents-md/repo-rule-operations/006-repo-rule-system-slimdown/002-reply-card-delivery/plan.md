---
title: "Implementation Plan: Phase 2: reply-card-delivery"
description: "Generate the reply-rule cards with the existing generator, append them to every session-prime brief after the budget cut, and rewrite Gate 6 around that delivery."
trigger_phrases:
  - "reply card delivery plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: reply-card-delivery

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (Node), Markdown |
| **Framework** | The system-spec-kit hook runtime |
| **Storage** | None |
| **Testing** | Vitest, `build-rule-cards.cjs --check`, the AGENTS.md checks |

### Overview
`build-rule-cards.cjs` already renders a card per rule and the corpus checker already proves the cards match. Every runtime except OpenCode reaches `session-prime.js` at session start, so one function there delivers the cards everywhere.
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
- [x] `npx vitest run tests/hook-session-start.vitest.ts` prints `Tests  24 passed (24)`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: a hook section appended to an existing hook's output.

### Key Components
- **`buildReplyRulesSection(projectRoot)`**: reads the cards in sorted order, lowers their headings under the section and rewrites card-relative links to root-relative ones.
- **`runSessionStartHook`**: cuts the brief to budget, then appends the section.

### Data Flow
A runtime's SessionStart adapter runs `session-prime.js` from the project root. The hook builds the brief for the source, cuts it to budget, appends the cards and writes the text to stdout, which the adapter injects as model context.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `session-prime.ts` | Builds every session-start brief | update | Vitest, end-to-end run of the built hook |
| Codex, Cursor, Devin, Pi, DSH, Vibe adapters | Run `session-prime.js` and inject its text | unchanged, inherit the section | Adapter working directories traced, Vibe and Pi suites pass |
| OpenCode plugins | Run no session-prime | not a consumer | Gate 6 fallback documented |

Required inventories:
- Same-class producers: `rg -l 'session-prime' .skilled/skills/system-spec-kit/runtime/hooks .skilled/hooks .vibe .opencode/plugins`.
- Consumers of changed symbols: `runSessionStartHook` callers are the Claude entrypoint and the tests.
- Matrix axes: source (startup, resume, clear, compact) by cards present or absent.
- Algorithm invariant: the brief is never shortened by the cards, and the cards are never cut.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup generates the cards and runs the session-start suite as a baseline. Implementation adds the section builder, the append and the Gate 6 rewrite. Verification runs the suites, the built hook end to end and the AGENTS.md checks.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Section present, absent and after truncation | Vitest |
| Integration | Built hook from the repository root, other runtime suites | `node dist/.../session-prime.js`, Vitest, `node --test` |
| Manual | Gate 6 wording against the prefix budget | `agents-md-manifest.cjs --check` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 1 moves | Internal | Green | Without them the folder would hold ten rules and ten cards |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: The section breaks a runtime's session start or crowds out a recovered brief.
- **Procedure**: Revert the `session-prime.ts` change and rebuild `dist`. Deleting `.skilled/repo-rules/cards/` alone also stops the section, because the hook treats a missing folder as no cards.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phase 1 | Implementation |
| Implementation | Cards and baseline | Verification |
| Verification | Hook, tests, Gate 6 | Phase 3 |
<!-- /ANCHOR:phase-deps -->

---
