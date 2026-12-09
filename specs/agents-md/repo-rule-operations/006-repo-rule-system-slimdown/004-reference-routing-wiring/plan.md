---
title: "Implementation Plan: Phase 4: reference-routing-wiring"
description: "Add each moved reference to the router intent its owning skill already associates with it, link it from that skill's docs, and reword its rule framing. Router maps change only where the hub contract allows a shared path."
trigger_phrases:
  - "reference routing wiring plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: reference-routing-wiring

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown routers with embedded Python-style maps, JSON manifests |
| **Framework** | Skilled parent-hub routing |
| **Storage** | None |
| **Testing** | `node --test`, `parent-skill-check.cjs`, `verify-router-sync.cjs` |

### Overview
Each moved reference joins the intent whose workflow doc already links it. sk-code declares the four as shared controls, because they have no single packet owner. The CLI hub's map takes only packet-qualified paths, so its reference is linked from the hub docs, as `child-dispatch-preamble.md` already is.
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
- [x] `verify-router-sync.cjs` prints `router-sync: 5/5 checks passed`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Two-stage hub routing: `hub-router.json` picks the mode, and the root `ROUTER.md` maps the intent to leaf files.

### Key Components
- **`RESOURCE_MAP`**: the per-intent load set each router replays.
- **`SHARED_CONTROL_RESOURCES`**: sk-code's list of hub-level shared paths, exempt from leaf projection.

### Data Flow
A request scores against `INTENT_SIGNALS`, and the winning intent's `RESOURCE_MAP` entries load after the always-loaded preamble.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| sk-code `ROUTER.md` | Names every routable shared doc | Update | `verify-router-sync.cjs` 5/5 |
| CLI hub, sk-git and sk-doc routers | Name each intent's leaves | Update where the contract allows | `parent-skill-check.cjs` 0 warnings |
| Leaf manifests | Generated leaf registry | Unchanged, already fresh | `generate-leaf-manifest.cjs --check` prints OK |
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
| Unit | Router vocabulary, orphans, leaf freshness, hub invariants | `node --test` |
| Integration | Each hub's routing contract | `parent-skill-check.cjs`, `verify-router-sync.cjs` |
| Manual | The sk-doc playbook package | `validate-playbook-package.cjs --package sk-doc` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 1 file moves | Internal | Green | Nothing to wire |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a hub gate fails after commit or a route loads the wrong reference.
- **Procedure**: `git revert` the phase commit on main. The moved references stay reachable through `AGENTS.md`.
<!-- /ANCHOR:rollback -->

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
| Verification | Implementation | Commit |
<!-- /ANCHOR:phase-deps -->
