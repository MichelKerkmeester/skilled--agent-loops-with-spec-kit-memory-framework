---
title: "Implementation Plan: Phase 10: integration-polish"
description: "Nineteen literal briefs fix the /deep:loop router, the loop-file contract, four changelog entries, the hub version and the spec kit docs. The orchestrator then regenerates contract digests and the routing manifest and reruns every check."
trigger_phrases:
  - "integration polish plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 10: integration-polish

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, YAML, JSON and one Node.js test file |
| **Framework** | Skilled command router and parent-hub routing |
| **Storage** | None |
| **Testing** | `node --test`, `validate_document.py`, `check_changelog_shape.py`, `validate.sh --strict` |

### Overview
DeepSeek workers apply nineteen one-change briefs, each with its own check. The orchestrator then runs the generators that the hub version bump makes stale. A scratch probe proves that a `loop.md` built from the contract's example passes strict spec validation.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] `generate-command-routers.cjs --check` prints `path-drift=1` and `checks/probe-loop-frontmatter.sh` exits 1, which confirms both gaps before any edit
- [ ] The loop test baseline prints `tests 78` and `fail 0`
- [ ] The operator has answered whether criterion 6 may grow, before T016 runs

### Definition of Done
- [ ] Every row of `acceptance-criteria.md` is Met
- [ ] `validate.sh --strict --recursive` on `008-dynamic-loop-mode` prints `RESULT: PASSED` for every folder
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Doc-and-asset alignment, no runtime change.

### Key Components
- **`/deep:loop` router and presentation asset**: the router routes and gates; the new asset owns what the operator sees, as the deep family contract requires.
- **Loop contract and workflow**: they tell the AI to write `loop.md` with a frontmatter block, the one change that makes the packet pass strict validation.

### Data Flow
The workflow drafts `loop.md` from the contract's example. `validate.sh` reads its frontmatter, and `loop.cjs` reads only its table and `repeat:` line.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `loop.cjs` | Parses the loop table and repeat line | unchanged | new test in `loop.test.cjs` |
| `validate.sh` grep convention rule | Requires frontmatter on packet markdown | unchanged, not a consumer of the change | `checks/probe-loop-frontmatter.sh` |
| `.codex`, `.pi`, `.dsh`, `.vibe` prompts, `.claude` and `.cursor` command links | Point to `loop.md` | unchanged, regenerated only if a check fails | the four prompt sync `--check` runs and `validate-command-tree-parity.sh` |
| Compiled deep contracts | Record digests of hub files | regenerate | `check-contract-drift.cjs` |
| Compiled routing manifest | Records the hub policy hash | refresh when stale | `compiled-route-manifest.cjs freshness` |
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reruns the two failing checks and the test baseline. Implementation applies briefs T001 to T019 in order, then the generator steps G1 to G3. Verification runs G4 and the strict validation of `008-dynamic-loop-mode`. The ordered work and each task's check are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | A frontmatter `loop.md` passes `checkPacket` | `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` prints 79 tests, 0 failures |
| Integration | Router drift, contract digests, routing manifest, mirrors, both route replays | the commands in G1 to G3 of the brief index, each exit 0 |
| Manual | A loop packet passes strict validation | `checks/probe-loop-frontmatter.sh` prints `+ GREP_CONVENTION` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `compile-command-contracts.cjs`, `compiled-route-manifest.cjs`, `compiled-route-sync.cjs`, `generate-leaf-manifest.cjs` | Internal | Green | The hub bump leaves stale digests, and the front door serves legacy routing |
| Operator answer on criterion 6 | Internal | Yellow | T016 to T019 wait; the rest of the phase still lands |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: any G1 to G4 check fails after three repair attempts, or a route replay changes its action.
- **Procedure**: nothing is committed, so restore each touched file from the brief's OLD text, delete the three created files, and rerun the generators. For the routing manifest, `compiled-route-sync.cjs --revert <rollback>` swaps the retained rollback back.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The briefs in the session scratchpad | Implementation |
| Implementation | Setup baselines; the criterion 6 answer for T016 to T019 | Verification |
| Verification | All briefs and generator steps | Closing this phase and the parent |
<!-- /ANCHOR:phase-deps -->

---
