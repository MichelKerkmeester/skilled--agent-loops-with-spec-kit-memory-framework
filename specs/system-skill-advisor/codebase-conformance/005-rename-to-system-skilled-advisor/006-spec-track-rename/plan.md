---
title: "Implementation Plan: Phase 6: spec-track-rename"
description: "Move the advisor spec track with one git mv, rewrite its path locators with a scripted pass, then re-derive metadata and regenerate the indexes that name the track."
trigger_phrases:
  - "spec track rename plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: spec-track-rename

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, JSON, Node.js scripts |
| **Framework** | system-spec-kit toolchain |
| **Storage** | None |
| **Testing** | `validate.sh --strict`, vitest, the README verdict parity script |

### Overview
One `git mv` moves the track. `scratch/rewrite-track-locators.mjs` then rewrites only the fields that record where a packet lives, `repair-derived.cjs` re-derives the fingerprints those edits invalidate, and the generators rebuild the indexes. The precedent is commit `33a389caa0a`, which renamed the hooks track the same way.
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
- [ ] `validate.sh specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor --strict --recursive` prints `RESULT: PASSED` for every folder
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Move, then rewrite locators.

### Key Components
- **`scratch/rewrite-track-locators.mjs`**: rewrites identity fields and pointers by exact match or leading prefix, never by substring.
- **`repair-derived.cjs`**: re-derives each packet's graph metadata after its documents changed.

### Data Flow
`git mv` moves the files, the rewrite edits their locators, the re-derive refreshes fingerprints, and the generators read the moved tree.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| Track metadata and packet pointers | Record each packet's path | update | Live-surface rows in section 5 print 0 |
| Trigger index and its fixtures | Index document paths | regenerate | `generate-trigger-index.mjs --check` exits 0 |
| `specs/descriptions.json` | Cache of every packet description | regenerate | `git grep -c 'system-skill-advisor/' specs/descriptions.json` finds no track row |
| `cite-drift-redirects.json` | Maps moved prefixes for cite scans | update | The new row reads `specs/system-skill-advisor/` to `specs/system-skilled-advisor/` |
| `baseline-readme-verdicts.json` | Parity baseline read by file path | update | `test_readme_verdict_parity.py` prints `PARITY PASS` |
| `anchor-repair-sample/index.json`, `synthesis-closeout-refinements.vitest.ts` | Frozen test data | not a consumer | Both test files pass unchanged |
| Changelogs, benchmark reports, other tracks' prose | History | unchanged | Historical rows in section 5 match the baseline |
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup captures the baseline in `scratch/rg/` and scaffolds this phase. Implementation moves the track, runs the rewrite, the re-derive, the track-root refresh and the generators. Verification runs the strict validate, the tests and the section 5 check. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The anchor-repair sample and the deep-loop closeout refinements | vitest |
| Integration | Every packet in the parent, and the README verdict baseline | `validate.sh --strict --recursive`, `test_readme_verdict_parity.py` |
| Manual | Live and historical path counts | `git grep` against the baseline in `scratch/rg/` |

The check, run from the worktree root:

```bash
# live rows, each must print 0
git ls-files specs/system-skill-advisor | wc -l
node <phase>/scratch/rewrite-track-locators.mjs --root specs/system-skilled-advisor --from system-skill-advisor --to system-skilled-advisor   # every count 0
git grep -c 'specs/system-skill-advisor/' -- .skilled/skills/system-spec-kit/runtime/data/trigger-index.json .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures specs/descriptions.json .skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json | wc -l
# historical rows, each must match scratch/rg/before-*.txt
git grep -c -i 'specs/system-skill-advisor' -- . ':!specs' | awk -F: '{s+=$NF} END{print s}'
git grep -c -i 'specs/system-skill-advisor' -- specs ':!specs/system-skilled-advisor' ':!specs/descriptions.json' | awk -F: '{s+=$NF} END{print s}'
```
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Provisioned worktree `599-rename-skilled-advisor-spec-track` | Internal | Green | The toolchain would not run and validate results would mean nothing |
| `generate-trigger-index.mjs`, `cite-drift-scan.mjs`, `ensureDescriptionCache` | Internal | Green | An index keeps the old paths |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a validate failure that cannot be repaired, or a historical count that changed.
- **Procedure**: `git revert` the phase's commits in reverse order. The move is a git rename, so the revert restores the old track whole.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The skill rename on `main` | Implementation |
| Implementation | The baseline in `scratch/rg/` | Verification |
| Verification | The moved and rewritten track | Closing this phase |
<!-- /ANCHOR:phase-deps -->

---
