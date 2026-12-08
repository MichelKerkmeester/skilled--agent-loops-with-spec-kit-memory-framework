---
title: "Implementation Plan: Phase 2: capture-guard-and-validators"
description: "Key the capture token guard on the file name, bring protectedPathsFor and loadState up to their siblings' checks, export and assert the adopt allowlist, fix the marked-section base-copy reading and missing-marker throw, and drop the pre-commit remedy adopt refuses. Close the case-containment row with probe evidence."
trigger_phrases:
  - "capture guard and validators plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: capture-guard-and-validators

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS, Markdown |
| **Framework** | None |
| **Storage** | `overlay-manifest.json` and `sync-state.json` in the overlay folder |
| **Testing** | `node --test` |

### Overview
Six functions in the overlay engine change in place, and one export is added. Each change gets a test written first and run on the unchanged engine to see it fail: five new tests and two extended ones. Two sentences in `references/overlays.md` follow the code. R1-P2-001 changes nothing and closes with the probe output.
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
- [ ] `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 597` and `fail 0`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
In-place guard fixes.

### Key Components
- **`isCaptureRestricted`** (`:4368-4376`): the inline `value.toLowerCase().includes('token')` becomes `isTokenName(value)`. The env test and the exact-record escape stay as they are.
- **`protectedPathsFor`** (`:4308-4333`): refuses a value holding `\0` or `\`, or one `path.win32.isAbsolute` accepts, with its existing "is not a path inside the entry" refusal.
- **`loadState`** (`:958-964`): the key test it runs on `files` also runs on the keys of `links`, `items`, `sets` and `keys`.
- **`classifyDestination`** (`:4856-4900`): a live file equal to the entry's `base` copy reads as `overlay-edited`, the same answer the `pinnedSha256` branch gives and the planner's `currentText === baseText` branch (`:3023`) acts on. The function takes no `ctx`, so its caller passes the base copy's bytes the way it already passes `upstreamBytes`.
- **`captureUnderLock`** (`:6172-6174`): a missing begin or end marker becomes a `refuse:` line, a reason line and a `Next:` line with exit 2, the shape of every other capture refusal.
- **`commandPreCommit`** (`:8806-8816`): when `isRefusedAdoptName(change.key)` is true, the `apply --adopt` line is left out and the restore line becomes the `Next:` line.
- **Exports** (`:9454`): add `isRefusedAdoptName`.

### Data Flow
Nothing new flows. Each change narrows or widens one existing predicate, or changes one printed line.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the suite count after phase 1 and reruns the probes. Implementation takes the seven findings one at a time: a test first, a failing run, the fix, a passing run. Verification runs the sk-code checks, the doc validator and the whole suite. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each test is written and run before its fix, on the engine as phase 1 left it, and must fail. That ordering is the failing-first proof, because the guard-table tests call the engine module through `require('../overlay-engine.cjs')`, which `OVERLAY_ENGINE_UNDER_TEST` does not redirect. The new CLI tests use `createSyncFixture`, and the `pre-commit` test reuses the git fixture of `overlay-engine-strict-writes.test.cjs:492`. The whole suite must print `fail 0` with 597 tests.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None new. Restraint pass: no new file, module or layer. Each fix extends the function that owns the behavior, and the one new symbol is an export of a function that exists. A shared secret-name predicate was considered and dropped: after the capture guard uses `isTokenName`, the five sites hold three different policies, and none fails today for lack of a shared layer.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a capture copies a token-named file, a valid manifest or state file is refused, or `pre-commit` stops refusing an unowned change. Revert the one commit that holds this phase. Phase 1 does not depend on it.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Imported from the review report's Planning Packet. Finding classes: "class-of-bug" (R1-P1-002, R1-P2-002, R4-P2-001), "instance-only" (R1-P2-001) and "UNKNOWN" (R3-P2-001, R5-P2-001, R8-P2-002). Each row was re-read in the engine before planning.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `isCaptureRestricted` (`:4368-4376`) | Capture token and env guard | Update | Token-folder capture test, guard table rows |
| `captureUnderLock` guard calls (`:6115`, `:6143`) | Pass the typed path and the canonical live path | Unchanged | The absolute-path capture in the token-folder test |
| `isTokenName` (`:4271`), `isProtectedReadPath` (`:4340`) | The file-name rule and the read guard | Unchanged, the model | Guard table |
| `isRefusedAdoptName` (`:8056`), `TOKEN_NAME_ADOPT_EXTENSIONS` (`:126`) | Adopt refusal and its allowlist | Export, assert | Guard table rows |
| `protectedPathsFor` (`:4308`), `exactManifestPaths` (`:4281`) | Validates and resolves `protectedPaths` | Update the validator | Extended refusal test in `overlay-engine-fixes.test.cjs:585` |
| `resolveRemoveRootPath` (`:337`) | The stricter sibling validator | Unchanged, the model | Existing removal tests |
| `loadState` (`:958`) | State shape refusals | Update | New state-key test |
| `listedRecords` (`:5756`), `stateAfterWrites` (`:5780`) | Build the four maps | Unchanged | Whole suite `fail 0` |
| `classifyDestination` (`:4856-4900`), the marked-section planner (`:3023`) | Classify and plan a marked-section destination | Update the classifier | New base-copy test |
| `extractMarkedSection` (`:6054`) and its capture call (`:6173`) | Raw throw on a missing marker | Refuse at the call | New missing-marker test |
| `stagedUnownedChanges` (`:8323`), `commandPreCommit` remedy (`:8813`) | Refuses unowned staged changes and prints remedies | Update the remedy only | New `pre-commit` test |
| `isWithin`, `relativeKey`, `sourceRelative` (`:310`, `:322`, `:1024`) | Case-sensitive containment | Unchanged, closed with evidence | `scratch/token-and-case-probe.test.cjs` prints `escapes=false` twice |
| `references/overlays.md:199`, `:359` | `protectedPaths` refusals, adopt refusals | Update | `validate_document.py` prints `Total issues: 0` |

Matrix axes for the capture guard: scope (`file`, `marked-section`, `directory`, `skill-root`), where `token` sits (file name, in-tree folder, ancestor outside the tree), input form (relative, absolute, canonical through a link), and env names. The guard table keeps a row for each scope and name form, and the token-folder test covers the folder and input-form axes.

Algorithm invariant for both path validators: a manifest- or state-supplied relative path is refused when it holds `\0` or `\`, is absolute in either dialect, or has a `..`, `.` or empty segment. Adversarial cases: `..\..\x-token.txt`, `a\0b`, `C:\x`, `/x`, `a//b`, `./a`.
<!-- /ANCHOR:affected-surfaces -->

---
