---
title: "Feature Specification: Phase 12: crate-move"
description: "Moves the bots-tui Rust crate from .skilled/crates/bots-tui/ into the bots skill at .skilled/skills/system-skilled-bots/runtime/bots-tui/ as one rename commit, then rewrites every live path to it and keeps cargo's target/ out of what the skill tools walk."
trigger_phrases:
  - "crate move"
  - "bots tui crate move"
  - "phase 20 crate move"
  - "crate under skill runtime"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 12: crate-move

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

The `bots-tui` crate that builds the `bots-ui` terminal app lived in `.skilled/crates/bots-tui/`, apart from the skill whose CLI it drives, and the operator asked for it to live inside the skill (Q109, Q134). This child moves it to `.skilled/skills/system-skilled-bots/runtime/bots-tui/` in one rename commit so history follows, rewrites every live path to it and keeps cargo's `target/` out of the skill tools. The proof is the crate gate green at the new `--manifest-path`, the skill tools passing and `rg -l 'crates/bots-tui'` outside `specs/` printing nothing.

**Key Decisions**: one commit holds only the `git mv` (Q109); `.skilled/crates/README.md` is removed with the emptied folder rather than kept as a pointer (ADR-001); the skill packager treats a folder holding `Cargo.toml` as a crate root it does not descend into (ADR-002).

**Critical Dependencies**: 020.011 closed and merged after its review fixes (Q134), so no crate unit is in flight while the paths change.

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `worktrees/646-openbot-020-011-desktop-grade-look` |
| **Parent** | `020-terminal-ux-build` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The crate sat in `.skilled/crates/bots-tui/`, outside the skill folder it belongs to, so a reader of the skill did not find the terminal app beside its runtime. The operator asked twice for it to live inside the skill (Q109 on 2026-12-03, Q134 on 2026-12-05).

### Purpose
The crate builds, tests and runs from `.skilled/skills/system-skilled-bots/runtime/bots-tui/`, every live path names that place, and the skill tools stay green and fast with the crate and its `target/` inside the skill.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Captured on 2026-12-05 at `316e2cb3fdc`, from the repository root, before the move.
```text
$ rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' . | rg -c .
74
$ du -sh .skilled/crates/bots-tui/target
2.4G	.skilled/crates/bots-tui/target
$ find .skilled/crates/bots-tui/target -type f | wc -l
   95750
```
After the rename and before any tool ignore, `node .skilled/commands/doctor/scripts/sk-skill-check.cjs .skilled/skills/system-skilled-bots` exited 2 with `VALIDATOR_CANNOT_RUN: package_skill.py could not run: spawnSync /usr/bin/python3 ENOBUFS`, because the packager reported every file under `target/` as a kebab-case finding.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Move the crate with one `git mv` commit, so `git log --follow` reaches its history
- Rewrite every live path outside `specs/`: CI, `bots.cjs`, first-run setup and its tests, `.gitignore`, the skill's docs, catalog, playbook and references, the crate's READMEs, code and scripts, and sk-doc's README manifest
- Keep `target/` out of the skill tools: the `.gitignore` line and the skill packager's crate ignore
- Re-point the commands of open units that run against the crate: 008's after set and 010's open close rows
- Record the child in the 020 parent (spec, goal) and the epic's BUILD ORCHESTRATION

### Out of Scope
- Historical paths in spec folders - they record where the crate was when that work ran
- The epic `goal.md` criterion 6 `--manifest-path` - the coordinator amends it after the merge (Q109)
- The state-folder scripts (`merge-gate.sh`, `suite-lock.sh` usage) - the coordinator's, named in the handoff
- Any drawn cell, key or behaviour of the app - the move changes paths only

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/` to `.skilled/skills/system-skilled-bots/runtime/bots-tui/` | Move | The whole crate, one rename commit |
| `.skilled/crates/README.md` | Delete | It described a folder that would hold nothing else (ADR-001) |
| `.github/workflows/bots-runtime.yml` | Modify | Crate paths, and the crate filter and its `.opencode` twin go because the skill filter covers the crate |
| `.gitignore` | Modify | `/.skilled/skills/system-skilled-bots/runtime/bots-tui/target` |
| `.skilled/bin/bots.cjs`, `runtime/lib/first-run-setup.ts` and their tests | Modify | The crate directory the `ui` verb and setup resolve |
| The skill's docs, feature catalog, playbook, references and screenshot index | Modify | Paths and relative links |
| The crate's READMEs, `src/style/sheet.rs`, `tests/notices.rs` and `design/write-frames.sh` | Modify | Links and paths recomputed from the crate's new depth |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | Modify | Regenerated by `test_readme_manifest.py --write` |
| `.skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py` and its regression tests | Modify | A crate root is not descended for names, its `target/` is not walked for versioned docs and never packaged (ADR-002) |
| `008-screen-captures/` and `010-ui-architecture/` command lines | Modify | Open commands re-pointed at the new path |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | One commit holds only the rename, and `git log --follow` on a crate file crosses it |
| REQ-002 | The crate gate passes at the new path: `cargo fmt --check`, clippy `-D warnings` and the full suite through `suite-lock.sh` |
| REQ-003 | `rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' .` prints nothing |
| REQ-004 | The runtime suite and typecheck pass through `suite-lock.sh` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | The skill tools pass with the crate inside the skill: route sync, the hub's intent signals, `parent-skill-check.cjs`, command bridges, the playbook validator (88, no violation), sk-doc's README manifest and `sk-skill-check.cjs` runs |
| REQ-006 | `write-frames.sh` leaves the tree clean and 011's `build.py --check` prints `stale=0` |
| REQ-007 | The 020 parent and the epic record the child, `check-goal.cjs` passes on 020 and the epic counts read 20, 20, 20, 19 |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` through `suite-lock.sh` exits 0 with no failed test
- **SC-002**: `rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' .` prints nothing
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 020.011 merged with its review fixes | A crate unit in flight would conflict with every path | The unit starts from a fast-forward of `system-skilled-bots` after 011's close |
| Risk | A relative path inside the crate stops resolving | A test or the frame writer reads the wrong file | `CARGO_MANIFEST_DIR` uses are unchanged, the two paths that leave the crate were recomputed and the full suite and `write-frames.sh` ran |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: The skill packager's check of the bots skill stays near one second with a 2.4 GB `target/` present (measured 1.09 s)

### Security
- **NFR-S01**: N/A. The move adds no input, process or credential.

### Reliability
- **NFR-R01**: Every doctor skill check that worked before the move still runs to a result

---

## 8. EDGE CASES

- Empty input: a checkout with no `target/` builds the crate from scratch at the new path, as CI does
- Maximum input: a `target/` of 95,750 files under the skill stays out of the packager's walks and out of git
- Failure path: a checkout without the crate still makes `bots ui` refuse with `ui-unavailable`, now naming the new path

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 20/25 | Files: about 90, LOC: about 900 changed lines, Systems: crate, CLI, CI, skill docs, sk-doc tool |
| Risk | 12/25 | Auth: N, API: N, Breaking: path only |
| Research | 6/20 | Find every path form and every tool that walks the skill |
| Multi-Agent | 4/15 | Workstreams: 1 |
| Coordination | 8/15 | Dependencies: 011 merged, coordinator amends the epic goal |
| **Total** | **50/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A skill tool walks `target/` and slows or fails | H | H | Each named tool ran with `target/` present, and the one that broke got a crate ignore with tests |
| R-002 | A doc link breaks after the depth change | M | M | Links were recomputed from each file's old and new place, and the rewrite reported no missing target |

---

## 11. USER STORIES

### US-001: Find the app in the skill (Priority: P0)

**As a** reader of the bots skill, **I want** the terminal app's crate under `runtime/`, **so that** the skill holds everything it ships.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Keep the tools quiet (Priority: P1)

**As a** maintainer running the skill checks, **I want** the crate's build output ignored, **so that** the checks stay green and fast.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

- None. The operator chose the place and the timing (Q109, Q134).
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`

---
