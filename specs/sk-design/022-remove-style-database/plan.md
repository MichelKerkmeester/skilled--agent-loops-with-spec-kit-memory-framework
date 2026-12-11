---
title: "Implementation Plan: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator"
description: "Delete the SQLite style database, its adapter, oracle and tests, strip the FTS5 path from the flat-file ranker and point the style-library facade straight at the flat-file engine."
trigger_phrases:
  - "remove style database plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | JavaScript ES modules on Node 22 and later |
| **Framework** | None |
| **Storage** | Flat files under `styles/library/` after the change. SQLite before it |
| **Testing** | `node --test`, plus the sk-doc README Python checks |

### Overview
The change deletes the persistent style database, its migration adapter, its differential oracle and its tests, then removes the in-memory FTS5 ranker so the bounded source scan ranks every query. The `style-library.mjs` facade calls the flat-file query and hydrate directly, which is what the adapter already did in its default `legacy` mode. The engine suite, `build --check`, a CLI query and an `rg` sweep for the removed names prove it.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `node --test styles/tests/engine/index.mjs` prints `fail 0` and `build --check` exits 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Other: subtractive change to a flat-file retrieval engine.

### Key Components
- **`styles/lib/engine/style-library.mjs`**: the facade every corpus consumer calls. It loses the adapter hop and the `--backend` and `--database` flags.
- **`styles/lib/engine/rank-lexical.mjs`** (renamed from `rank-fts.mjs`): ranks the eligible set with the bounded source scan only. `degraded` turns true only when the scan limit cuts records off.

### Data Flow
A query loads the committed manifest, checks it against the live corpus, applies eligibility, ranks the eligible records by scanning their DESIGN.md files and returns cards. A hydrate binds the manifest and reads the live bundle. No step opens a database.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `styles/lib/engine/rank-fts.mjs` | Produces `rankingMode` and `degraded` | update, renamed to `rank-lexical.mjs` | `rank-lexical.test.mjs` |
| `styles/lib/engine/style-library.mjs` | Forwards `useFts` and the backend options | update | Engine suite and a CLI query |
| `styles/tests/engine/*.test.mjs` | Import `rank-fts.mjs`, pass `useFts` | update | Engine suite |
| `backend/scripts/study-prepare.ts` | Calls `style-library.mjs` by path | unchanged, it passes no backend flag | `rg -n "backend\|database" backend/scripts/study-prepare.ts` |
| sk-doc and spec-kit fixtures | Name the deleted folders | update | sk-doc README tests, `rg` |

Consumer inventory: `rg -n "useFts|acceleratorGenerationHash|rankingMode|rank-fts|persistent-adapter|SK_DESIGN_STYLE_DB" .skilled .claude .opencode` before the edit found callers only inside the styles engine, its tests and the files being deleted.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Setup records the baseline: engine 20 of 20, database 73 of 73, `build --check` exit 0 and the top three cards for a fixed query. Implementation deletes the database paths, rewrites the ranker and the facade and updates the docs and fixtures. Verification reruns the engine suite, `build --check`, the CLI query, the README checks and the `rg` sweep. Follow the ordered tasks in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | `rankEligibleStyles`, the facade query and hydrate | `node --test styles/tests/engine/index.mjs` |
| Integration | CLI `query` and `build --check` over the real corpus | `node style-library.mjs` |
| Manual | Removed-name sweep and README checks | `rg`, `python3` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| sk-doc README audit scripts | Internal | Green | The manifest check fails until the manifest is regenerated |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: a corpus consumer needs the persistent backend or BM25 ranking back, or the engine suite fails after the change.
- **Procedure**: the change is uncommitted working-tree edits on `main`, so `git restore` and `git checkout -- <paths>` on the listed files bring it back. After a commit, revert that one commit.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES
<!-- FILL: Draw the phase order in the fence, then fill the table with depends-on and blocks. Write `N/A` with one reason, or delete the whole section. GOOD: Setup to Implementation to Verification. Verification blocks close. WEAK: Phases depend on each other. -->

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | None | Implementation |
| Implementation | The recorded baseline | Verification |
| Verification | Every implementation task | Packet close |
<!-- /ANCHOR:phase-deps -->

---

