---
title: "Implementation Plan: Phase 3: leave-out-expander"
description: "loadManifest expands a new leaveOut key into remove-root rows, repin.exclude entries and runtime folders, using the derivation rules Barter's leave-out check already proves. Tests assert equality with the hand-written rows."
trigger_phrases:
  - "leave out expander plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: leave-out-expander

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js, CommonJS |
| **Framework** | Skilled doctor overlay engine |
| **Storage** | Files only |
| **Testing** | `node:test` suites under `.skilled/commands/doctor/scripts/tests/` |

### Overview
`loadManifest` gains one expansion step: it reads `leaveOut`, derives the skill and runtime paths from the tree, and appends them to the manifest's rows before anything else reads them. The derivation rules come from Barter's leave-out check, and the tests prove equality with Barter's hand-written rows.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The operator's decision that `leaveOut` belongs upstream is recorded in `spec.md`
- [ ] ai-speckit's `overlays/checks/leave-out.cjs` exists and exits 0

### Definition of Done
- [ ] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs` reports 0 failures with the new tests
- [ ] The equality test fails when one derivable path is removed from the fixture's hand-written rows
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Load-time expansion.

### Key Components
- **`loadManifest` (`overlay-engine.cjs:824`)**: validates `leaveOut` and appends the expanded rows.
- **Derivation rules**: skill folders, changelogs, canonical commands from `command-metadata.json` and compiled-routing entries by basename for skills, and runtime roots, hook adapters and runtime generators for runtimes.

### Data Flow
The manifest loads, `leaveOut` expands against the tree into path lists, the lists join the `remove-root` rows, `repin.exclude` and `repin.runtimeFolders`, and every later mode reads the expanded manifest.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the operator decision, the baseline suite count and Barter's check output. Implementation adds the key and its expansion in `loadManifest` and the tests. Verification runs the suite, then re-pins ai-speckit onto the commit in a stage and compares the expansion with the hand-written rows. `tasks.md` holds the ordered steps.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The equality test uses a fixture copy of Barter's leave-out and its two removal rows. The refusal test uses a misspelled skill id. The whole doctor overlay suite must report 0 failures.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The operator decision, and ai-speckit's `overlays/checks/leave-out.cjs` from ai-speckit phase 006/005.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: an expanded row deletes a path a consumer still needs. Revert the commit. A consumer that switched to `leaveOut` restores its hand-written rows from git, because the key only adds rows and never rewrites the manifest file.
<!-- /ANCHOR:rollback -->

---
