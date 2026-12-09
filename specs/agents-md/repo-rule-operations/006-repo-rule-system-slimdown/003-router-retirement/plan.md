---
title: "Implementation Plan: Phase 3: router-retirement"
description: "Remove Gate 5 and the router from AGENTS.md and the root, turn the doctor router row into a retired-router check, and rescope the repo-rule skill and CI to the reply rules and their cards."
trigger_phrases:
  - "router retirement plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: router-retirement

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node (CommonJS), Python 3, Markdown, YAML |
| **Framework** | The doctor command engines and the sk-doc script suite |
| **Storage** | None |
| **Testing** | `node --test`, pytest, `route-validate.sh`, `agents-md-check.cjs --source` |

### Overview
Gate 5 and the router go first, then every tool that read, wrote or checked the router is cut back to what still exists. The doctor engines lose their router code paths, the repo-rule skill keeps only the reply-rule corpus and its cards, and a final `rg` inventory proves no live surface still needs the file.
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
- [x] `agents-md-check.cjs --source` prints `STATUS=OK rows=12 findings=0 unknown=0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: removal of one document and every code path that served it.

### Key Components
- **`agents-md-check.cjs` row A11**: reads one path and reports a surviving router as a finding.
- **`agents-md-embed.cjs`**: composes the root document, the Cursor mirror and the Claude pointer, and no longer composes a router.
- **`check-repo-rules.cjs`**: checks the reply-rule files and their cards without a router.

### Data Flow
A consumer runs `/doctor:agents-md check`. The engine reads `AGENTS.md`, its runtime copies and whether `REPO RULES.md` exists, and prints twelve rows. `embed` never touches the router, so deleting it stays the operator's step.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `agents-md-manifest.cjs` | Derived the router rows into the manifest | update | `--check` passes at 43 sections and 29 pins |
| `agents-md-check.cjs`, `agents-md-embed.cjs` | Checked and composed the router | update | Their suites pass |
| `check-repo-rules.cjs`, `build-rule-cards.cjs`, `measure-rule-compliance.py`, `rule-experiment.py` | Read the router | update | pytest suites and the checker pass |
| `symlink-manifest.json` | Linked the router into consumers | update | Symlink suites pass |
| Overlay engine tests | Use `REPO RULES.md` as an arbitrary root-file name | unchanged | The name is fixture data, and the suite passes |

Required inventories:
- Same-class producers: `rg -n 'router_file|repo_rules|create-router' .skilled/commands/doctor`.
- Consumers of changed symbols: `rg -n 'REPO RULES|REPO%20RULES|Gate 5|GATE 5' . -g '!specs/**' -g '!**/changelog/**'`.
- Matrix axes: router present or absent, by check and embed.
- Algorithm invariant: no plan composes, names or deletes `REPO RULES.md`.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the router and manifest state. Implementation edits `AGENTS.md`, the doctor engines and docs, the repo-rule skill and CI, then deletes the router. Verification runs the doctor suites, the sk-doc suites, the source check and the final inventory.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | A11 present and absent, embed with a surviving router | `node --test` |
| Integration | The source repository through the check, the manifest and the rule-copy canary | `agents-md-check.cjs --source`, `agents-md-manifest.cjs --check`, `check-rule-copies.js` |
| Manual | Remaining mentions | `rg` inventory |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 2 card delivery | Internal | Green | The reply rules would lose their mandatory load |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A consumer or a runtime still needs the router to load a rule.
- **Procedure**: Revert this phase's commit. The router, Gate 5 and the router code paths come back together, because they land in one change.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phases 1 and 2 | Implementation |
| Implementation | The baseline numbers | Verification |
| Verification | Every edit | Packet close |
<!-- /ANCHOR:phase-deps -->

---
