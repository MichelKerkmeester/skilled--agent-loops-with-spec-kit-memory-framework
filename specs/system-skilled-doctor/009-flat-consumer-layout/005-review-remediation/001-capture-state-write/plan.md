---
title: "Implementation Plan: Phase 1: capture-state-write"
description: "Replace the hand-built capture state literal with the loaded state plus the files and pin overrides, and prove it with one sync test for the keys record and one ux test for a pending regeneration."
trigger_phrases:
  - "capture state write plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: capture-state-write

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS |
| **Framework** | None |
| **Storage** | `sync-state.json` in the overlay folder |
| **Testing** | `node --test` |

### Overview
One call changes: the `writeStateIfChanged` call at the end of `captureUnderLock` (`overlay-engine.cjs:6179-6185`) spreads the state `loadState` returned and overrides `files` and `pin`. Two new tests prove a capture keeps the `keys` record and the `regeneratePending` flag, and each fails on the engine before the change.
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
- [x] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 592` and `fail 0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single call-site change.

### Key Components
- **`captureUnderLock`**: the capture tail. It now hands the writer the whole loaded state with two overrides, the same shape the two apply sites already pass through `stateAfterWrites`.
- **`writeStateIfChanged`**: unchanged. It builds the body from named fields, so the extra `schemaVersion`, `loadedVersion` and `exists` fields of a spread never reach the file.

### Data Flow
`loadState` reads every recorded field. The capture copies the live bytes into the overlay source, then writes the state with the new hash for the captured key. Every other record passes through as it was read.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the 590-test baseline and confirms the three `writeStateIfChanged(` call sites. Implementation adds the two tests, runs them to see them fail, then changes the capture state write. Verification reruns the new tests, the whole suite and the sk-code checks on the changed files. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The two new tests run before the engine change and must print `fail 2`. After the change they pass and the whole suite prints `fail 0` with 592 tests. The sync test builds its `setKeyOnItem` entry set the way `overlay-engine-fixes.test.cjs:477` does. The ux test extends the failing-regenerate pattern at `overlay-engine-ux.test.cjs:193`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None. No new file, module or package. Restraint pass: building nothing fails, because the measured run shows the capture drops two fields. Extending the one call site in place is the cheapest move that keeps them.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a capture writes a state field it should not, or a first capture records the wrong pin. Revert the one commit that holds this phase.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Imported from the review report's Planning Packet (findings R1-P1-001, R6-P1-001 and R2-REFINE-001, classes "cross-consumer" and "documented-contract-breach"). Each row was re-read in the engine before planning.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `captureUnderLock` (`overlay-engine.cjs:6097-6188`) | The only `writeStateIfChanged` call that builds its object by hand | Update | The two new tests |
| `writeStateIfChanged` (`:988-1022`) | Writes `keys` and `regeneratePending` only when given | Unchanged | `rg -n "writeStateIfChanged\(" .skilled/commands/doctor/scripts/overlay-engine.cjs` prints three call sites |
| `applyUnderLock` state writes (`:5924`, `:5959`) | Pass `stateAfterWrites`, which carries every field | Unchanged, not the defect | Existing apply tests |
| `loadState` (`:865-977`) | Reads `keys` and `regeneratePending` | Unchanged | Existing state-shape tests |
| `commandStatus` REGEN gate (`:5650-5654`) and the apply regenerate gate (`:5920`) | Consumers of the flag | Unchanged | The new ux test |
| `references/overlays.md:75`, `:490` | State the invariant | Unchanged, correct | `rg -n -e "drops it on its next write" -e "must not write" .skilled/skills/system-skilled-doctor/references/overlays.md` |

Algorithm invariant: after a capture, every field of `sync-state.json` other than `files[<captured key>]`, and `pin` on a first capture, holds the bytes it held before.
<!-- /ANCHOR:affected-surfaces -->

---
