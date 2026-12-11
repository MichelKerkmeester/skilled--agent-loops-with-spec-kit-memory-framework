---
title: "Implementation Plan: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out"
description: "Adds OpenScale to Pi and OpenCode by config, moves the direct-dispatch default to it, and admits its literal to the cli-pi fan-out allowlist while the fan-out defaults stay on DevPass."
trigger_phrases:
  - "openscale deepseek provider plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | JSON config, CommonJS and TypeScript (deep-loop runtime), Markdown |
| **Framework** | Pi 1.8.0 custom providers, OpenCode 2.5.0 `providers` config |
| **Storage** | macOS Keychain item `openscale-api-key`, OpenCode's credential store |
| **Testing** | Vitest (deep-loop runtime), `node --test` (cli-opencode scripts) |

### Overview
OpenScale speaks the OpenAI Chat Completions API at `https://api.openscale.so/v1`, so both runtimes take it as a config-only provider with no code. Pi gets an `openai-completions` block that reads the key from the Keychain. OpenCode gets an OpenCode 2 `providers` block, and its key arrives through `opencode auth import` fed from the Keychain. The fan-out gains one allowlisted literal that maps to itself as the selector.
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
- [x] `npm test` in `system-deep-loop/runtime` prints `Tests  4103 passed, 11 skipped` with no failure, and `node --test cli-opencode/scripts/tests/` prints `fail 0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Config-declared provider, plus one entry in each of the fan-out's closed lookup tables.

### Key Components
- **Pi provider block**: `.pi/models.json` `providers.openscale`, `api: openai-completions`, a `thinkingLevelMap` that keeps `low`, `high` and `max` and nulls the aliases OpenScale folds.
- **OpenCode provider block**: `opencode.json` `providers.openscale`, `package: @ai-sdk/openai-compatible`, `compatibility.reasoningField: reasoning_content`, efforts `low`, `high` and `max`.
- **Fan-out tables**: `PI_SUPPORTED_MODELS` in `executor-config.ts` and its mirrors `PI_ALLOWED_MODELS`, `PI_MODEL_PROVIDERS` and `PI_MODEL_SELECTORS` in `fanout-run.cjs`.

### Data Flow
A dispatch names `openscale/deepseek/deepseek-v4.1-flash`. Pi or OpenCode resolves the `openscale` provider from config, sends `deepseek/deepseek-v4.1-flash` to `api.openscale.so/v1/chat/completions` with the stored key as a Bearer token, and reads reasoning from `reasoning_content`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A. This adds a provider and is not a fix. The consumers of the moved default are listed in `spec.md` §3, and `default-model-id.test.cjs` holds them together.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads OpenScale's docs, the OpenCode 2 config schema and the archived DevPass packet that added the last DeepSeek route. Implementation adds the two provider blocks, the fan-out entries and the docs, then moves the direct-dispatch default. Verification runs both test suites, a placeholder-key call through each runtime and, once the operator stores the key, a live round-trip through each.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Fan-out roster, selector and Flash pin for the new literal | Vitest |
| Unit | cli-opencode default-id agreement across roster, `SKILL.md` and `opencode.json` | `node --test` |
| Integration | A placeholder-key call through Pi and OpenCode reaches OpenScale's `401` | `pi -p`, `opencode run` |
| Manual | Live round-trip with the plan key | `pi -p`, `opencode run` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| OpenScale plan key | External | Green | Stored 2026-12-09. Both live round-trips replied |
| OpenCode 2 `providers` schema | External | Green | Read from `https://opencode.ai/config.json` and accepted by OpenCode 2.5.0 |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: OpenScale fails a live round-trip, changes its API or ends the plan.
- **Procedure**: Revert the branch's commit, or follow the Remove steps in `.pi/custom-providers.md` §6, which point `opencode.json` back at another roster id first.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Operator decisions on default and key | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation, and the plan key for the live round-trip | Closure |
<!-- /ANCHOR:phase-deps -->

---
