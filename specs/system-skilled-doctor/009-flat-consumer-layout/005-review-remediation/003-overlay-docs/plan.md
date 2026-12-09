---
title: "Implementation Plan: Phase 3: overlay-docs"
description: "Name the engine's --guard and pre-commit entry points in the router and the README, fix the guard spelling in the reference, move one stranded doc block onto its function and name every alignment id in 004-alignment-remediation's summary."
trigger_phrases:
  - "overlay docs plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: overlay-docs

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, Node.js CommonJS |
| **Framework** | None |
| **Storage** | None |
| **Testing** | `node --test`, `validate_document.py`, `validate.sh` |

### Overview
Three doc surfaces gain or fix one mention of the hook entry points, and one contract test pins the router's mention. One doc block in the engine moves 50 lines down to its function, with no code change. One evidence row in `004-alignment-remediation`'s summary names the three ids it left out.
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
- [x] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 598` and `fail 0`. Observed `tests 599`, `fail 0`: the baseline after phase 2 was 598, not 597
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Doc-only edits.

### Key Components
- **`overlay.md` section 4**: one sentence after the argument table. It stays plain prose, because the contract test refuses a code fence and pins the headings.
- **`doctor-overlay-contract.test.cjs`**: one new test reading the `ROUTER` text it already loads.
- **`overlay-engine.cjs:8416-8426`**: the block moves above `function auditVendoredTree` at `:8478`.

### Data Flow
None. No behavior changes.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the suite count after phase 2. Implementation adds the contract test and sees it fail, edits the three docs, moves the doc block and fills `004-alignment-remediation`'s recheck row. Verification runs the doc validator, the sk-code checks, `004-alignment-remediation`'s strict validation and the whole suite. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The new contract test must fail before the `overlay.md` edit and pass after it. The moved doc block changes no behavior, so the whole suite must print the same `fail 0` with 598 tests, the one new test on phase 2's 597.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None. Restraint pass: no new file and no new route. The review proposed `_routes.yaml` rows, and they fail today's contract test at `doctor-overlay-contract.test.cjs:97` with no workflow to point at, so the mention lives in prose.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the contract test or a doc validator fails after the edit. Revert the one commit that holds this phase.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Imported from the review report's Planning Packet: R7-P2-001 and R8-P2-001 (class "UNKNOWN"), R2-P2-001 (class "documentation-gap"). Each row was re-read before planning.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/commands/doctor/overlay.md:59-74` | Target and argument tables | Update, one sentence | New contract test |
| `.skilled/commands/doctor/_routes.yaml:646` | Routes `status`, `apply`, `repin` | Unchanged, pinned by `doctor-overlay-contract.test.cjs:97` | Contract suite |
| `.skilled/skills/system-skilled-doctor/README.md:48` | Owned-command row | Update | `validate_document.py` |
| `references/overlays.md:51`, `:346`, `:366` | Names and documents both entry points | Fix `:51` only | `rg` and `validate_document.py` |
| `overlay-engine.cjs:8416-8434`, `:8478` | Doc blocks and the audit function | Move one block | The `rg -B1` check in `tasks.md` |
| `004-alignment-remediation/implementation-summary.md:109` | The recheck evidence row | Update | The nine-id `rg` check and `validate.sh --strict` |
<!-- /ANCHOR:affected-surfaces -->

---
