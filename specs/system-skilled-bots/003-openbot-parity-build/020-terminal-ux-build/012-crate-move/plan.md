---
title: "Implementation Plan: Phase 12: crate-move"
description: "Moves the bots-tui crate under the bots skill's runtime folder with one rename commit, then rewrites the live paths, adds the skill packager's crate ignore, re-points the open units' commands and records the child."
trigger_phrases:
  - "crate move plan"
  - "bots tui crate move plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 12: crate-move

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust (the crate), TypeScript and CommonJS (the CLI and runtime), Python (the skill packager), Markdown |
| **Framework** | ratatui, Vitest |
| **Storage** | None |
| **Testing** | `cargo test` and `npm test` through `suite-lock.sh`, pytest for the packager |

### Overview
`git mv` moves the crate in a commit of its own. A link-aware rewrite then recomputes every relative link in and out of the crate and swaps the path text outside `specs/`, two hand edits fix the paths that leave the crate in code, and the skill packager learns that a folder holding `Cargo.toml` is a crate root. The proof is the crate gate at the new manifest path, the runtime gate and the skill tools.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified: 020.011 merged, `git merge --ff-only system-skilled-bots` succeeded

### Definition of Done
- [x] All acceptance criteria met
- [x] The crate suite through `suite-lock.sh` exits 0 and `rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' .` prints nothing
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Path move, no logic change.

### Key Components
- **The crate**: moves whole, its `CARGO_MANIFEST_DIR` paths need no change
- **The skill packager**: the one skill tool that walked `target/`, so it gets the crate ignore

### Data Flow
`bots ui` joins the Skilled tree with `.skilled/skills/system-skilled-bots/runtime/bots-tui` to find the crate and its `target/release/bots-ui`, then starts the binary as before.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/bin/bots.cjs` and `runtime/lib/first-run-setup.ts` | Resolve the crate folder | update | `cli-ui`, `cli-setup` and `first-run-setup` suites pass |
| `package_skill.py` | Walks the skill for names, versioned docs and packaging | update | `test_package_skill_regressions.py` passes, `sk-skill-check.cjs` runs |
| Route sync, intent signals, `parent-skill-check.cjs`, bridges, playbook validator, leaf manifest, root metadata, frontmatter verify, advisor graph scan | Read or walk the skill | unchanged | Each ran with `target/` present and passed |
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
| Unit | The packager's crate root and build-output predicates | pytest |
| Integration | The crate suite, the runtime suite and typecheck | `cargo test`, `npm test`, `tsc` through `suite-lock.sh` |
| Manual | The skill tools and the path search | The commands in `acceptance-criteria.md` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 020.011 closed and merged | Internal | Green | Paths would conflict with a crate unit in flight |
| The coordinator's epic goal amendment | Internal | Yellow | Epic criterion 6 keeps the old `--manifest-path` until it lands |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the crate or runtime gate fails at the new path and no path fix restores it
- **Procedure**: revert this child's commits newest first, so the rename commit goes last and the crate returns to `.skilled/crates/bots-tui/`
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | 011 merged | The rename |
| Implementation | The rename commit | Verification |
| Verification | Every rewrite and the packager ignore | The handoff |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
rename ──► path rewrites ──► packager ignore ──► open-unit commands ──► parent records ──► gates
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Rename commit | None | The crate at its new place | Rewrites |
| Path rewrites | Rename | Live paths at the new place | Gates |
| Packager ignore | Rename | A skill check that runs | Gates |
| Parent records | None | The 012 rows | Validation |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **Rename commit** - minutes - CRITICAL
2. **Path rewrites** - under an hour - CRITICAL
3. **Crate and runtime gates through the lock** - about ten minutes - CRITICAL

**Total Critical Path**: about one and a half hours

**Parallel Opportunities**:
- The packager ignore and the parent records can run beside the rewrites
- The open-unit command re-points can run after the rename
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Crate moved | `git show --stat` of the rename commit lists only renames | Setup |
| M2 | Paths rewritten | The path search prints nothing | Implementation |
| M3 | Gates green | Every row of `acceptance-criteria.md` reads `Met` | Verification |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: Remove `.skilled/crates/README.md`

**Status**: Accepted

**Context**: After the move `.skilled/crates/` held only its README, which described Rust crates shipped outside any skill folder.

**Decision**: Remove the README, which removes the folder.

**Consequences**:
- No stale folder or README to keep true, and the crate's own README carries its build and validation
- A reader following an old link to the folder finds nothing; the spec folders keep the history

**Alternatives Rejected**:
- A short pointer README: a folder that exists only to say the crate moved is a second home to maintain, and it is the larger change

---

### ADR-002: A folder holding `Cargo.toml` is a crate root the packager does not descend

**Status**: Accepted

**Context**: With the crate in the skill, the packager's name walk entered `target/` and flagged every build file and snake_case module, and the output overflowed the doctor skill check's buffer.

**Decision**: The name walk checks the crate folder's own name but not what is below it, the versioned-doc walk skips a crate's `target/` and packaging never ships it.

**Consequences**:
- The skill check runs again and the packager check of the bots skill takes about one second
- A misnamed file inside a crate is no longer reported by the packager; clippy and rustc own those names

**Alternatives Rejected**:
- A `target` entry in the name-based exempt list: it would still walk 95,750 files and would exempt any folder named `target`

---
