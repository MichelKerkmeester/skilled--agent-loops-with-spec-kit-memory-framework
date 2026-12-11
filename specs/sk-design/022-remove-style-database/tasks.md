---
title: "Tasks: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "remove style database tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`S` is `.skilled/skills/sk-design/sk-design-md-generator/styles`. `L` is `$S/lib/engine/style-library.mjs`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Record the baseline suites (`$S/tests`). Verify: `node --test $S/tests/engine/index.mjs` prints `pass 20` and `node --test $S/tests/database/index.mjs` prints `pass 73`. Evidence: engine `pass 20`, database `pass 73`, both exit 0.
- [x] T002 Record the baseline query output (`scratch/` in the session scratchpad). Verify: `node $L query --request '{"text":"product interface restrained motion","limit":3}'` prints `"rankingMode": "fts5-bm25"`. Evidence: default query printed `fts5-bm25`, top three `a80507cb`, `1bd3b2ba`, `b38702a0`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 Delete the database modules (`$S/lib/database/`). Verify: `test -e $S/lib/database` exits 1. Evidence: `git rm -r` exit 0, path absent.
- [x] T004 Delete the database tests and the oracle (`$S/tests/database/`, `$S/tests/oracle/`). Verify: `test -e $S/tests/database || test -e $S/tests/oracle` exits 1. Evidence: both paths absent.
- [x] T005 Delete the publication folder (`$S/database/`). Verify: `test -e $S/database` exits 1. Evidence: path absent.
- [x] T006 Delete the migration adapter (`$S/lib/engine/persistent-adapter.mjs`). Verify: `test -e $S/lib/engine/persistent-adapter.mjs` exits 1. Evidence: path absent.
- [x] T007 Rename the ranker and drop the FTS5 path (`$S/lib/engine/rank-lexical.mjs`). Verify: `rg -c "sqlite|fts5|useFts" $S/lib/engine/rank-lexical.mjs` prints nothing. Evidence: `node --check` exit 0, `rg` for sqlite, fts and database prints nothing. The byte cap was also raised to cover the corpus, see the summary.
- [x] T008 Point the facade at the flat-file engine and drop the backend flags (`$S/lib/engine/style-library.mjs`). Verify: `rg -n "persistent-adapter|--backend|--database|useFts" $L` prints nothing. Evidence: `node --check` exit 0, `rg` prints nothing.
- [x] T009 Drop `DATABASE_ROOT` (`$S/lib/paths.mjs`). Verify: `rg -n DATABASE_ROOT $S` prints nothing. Evidence: `rg` prints nothing.
- [x] T010 Rewrite the ranker test for the single path (`$S/tests/engine/rank-lexical.test.mjs`). Verify: the file holds a test asserting `degraded: true` under `scanLimits`. Evidence: three tests. The second asserts `degraded: true` with `maxRecords: 1`, and the third, added after review, asserts it with `maxBytes: 10`.
- [x] T011 Follow the rename in the engine tests (`$S/tests/engine/index.mjs`, `$S/tests/engine/eligibility-first.test.mjs`). Verify: `rg -n "rank-fts|useFts|fallback.test" $S/tests` prints nothing. Evidence: `rg` prints nothing.
- [x] T012 [P] Update the styles READMEs (`$S/README.md`, `$S/lib/README.md`, `$S/lib/engine/README.md`, `$S/tests/README.md`, `$S/tests/engine/README.md`, `$S/library/README.md`, `$S/library/manifests/README.md`). Verify: `rg -n -i "sqlite|database|oracle|persistent|fts" <those files>` prints nothing. Evidence: the seven READMEs now describe the flat-file path only.
- [x] T013 [P] Drop the switch from the environment template (`.env.example`). Verify: `rg -n SK_DESIGN_STYLE_DB .env.example` prints nothing. Evidence: `rg` prints nothing.
- [x] T014 [P] Drop the allowlist rows for deleted files (`.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/lane-residue-allowlist.json`). Verify: `rg -c "sk-design-md-generator/styles/(lib|tests)/(database|oracle)" <file>` prints nothing and `node -e 'JSON.parse(...)'` exits 0. Evidence: 47 entries became 40, `git diff --numstat` shows 0 added and 28 removed lines.
- [x] T015 Regenerate the README manifest (`.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json`). Verify: `python3 .skilled/skills/sk-doc/scripts/tests/test_readme_manifest.py --write` prints `WROTE`. Evidence: `WROTE ... directories=903`. The verdict baseline lost its five deleted-README entries the same way.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T016 Run the engine suite (`$S/tests/engine/index.mjs`). Verify: it prints `fail 0`. Evidence: `tests 21`, `pass 21`, `fail 0` after the review hardening.
- [x] T017 Check the manifest and run a query (`$L`). Verify: `build --check` exits 0, and `query` prints `"rankingMode": "source-scan"`, `"degraded": false` and three cards. Evidence: `build --check` exit 0. Query exit 0, `ok true`, `source-scan`, `degraded false`, three cards.
- [x] T018 Run the README checks (`.skilled/skills/sk-doc/scripts/tests/`). Verify: `test_readme_manifest.py` prints `manifest=reproducible` and `test_readme_verdict_parity.py` prints `PARITY PASS`. Evidence: `manifest=reproducible` and `PARITY PASS: verdict diff is empty`, both exit 0.
- [x] T019 Sweep for removed names (repository). Verify: the AC-005 `rg` command prints nothing and the AC-001 `rg` command prints nothing. Evidence: both `rg` sweeps exit 1 with no output.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The engine suite prints `fail 0` and the AC-001 sweep prints nothing
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist
<!-- FILL: Fill each checklist section below. GOOD: Each CHK line names the command that answers it. WEAK: The checklist is done. -->

<!-- ANCHOR:protocol -->
## Verification Protocol
<!-- FILL: Keep the three rows and add the rule this packet uses for a blocked task. GOOD: P0 blocks close. P1 needs a recorded reason. WEAK: Follow the priorities. -->

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A blocked task is marked `[B]` with its blocker named on the same line.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation
<!-- FILL: Write one check per setup fact, each with a command. GOOD: CHK-001 [P0] The start commit is in `goal.md` section 4. WEAK: Setup is ready. -->

- [x] CHK-001 [P0] Requirements documented in spec.md, checked by `rg -c "^\| REQ-" spec.md` printing 7. Evidence: `rg -c` prints 7.
- [x] CHK-002 [P0] Technical approach defined in plan.md, with the files it changes in the affected-surfaces table. Evidence: plan.md affected-surfaces table.
- [x] CHK-003 [P1] Baseline recorded: engine 20 of 20, database 73 of 73, `build --check` exit 0. Evidence: T001 evidence.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] `node --check` exits 0 for `rank-lexical.mjs`, `style-library.mjs` and `paths.mjs`. Evidence: all three exit 0.
- [x] CHK-011 [P0] The engine suite prints no warning about `node:sqlite`. Evidence: suite output holds no `ExperimentalWarning`.
- [x] CHK-012 [P1] `path-escape` and `invalid-query` still throw from the ranker. Evidence: `hydrate-guard` path-escape test passes, `queryTerms` unchanged.
- [x] CHK-013 [P1] Changed files keep the box banner and numbered section layout of the engine modules. Evidence: banners and numbered sections kept.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met. Evidence: acceptance-criteria.md, 7 of 7 Met.
- [x] CHK-021 [P0] A CLI query over the real corpus returns three cards. Evidence: T017 evidence.
- [x] CHK-022 [P1] The truncated-scan edge case is tested. Evidence: two degraded tests pass.
- [x] CHK-023 [P1] An old `--backend persistent` flag still gets flat-file results. Evidence: `query --backend persistent` exit 0, source-scan cards.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No credential or secret is read or written by the changed files. Evidence: no env or credential read in the diff.
- [x] CHK-031 [P0] The realpath containment check stays on every DESIGN.md read. Evidence: `readDesignDocument` keeps its realpath check.
- [x] CHK-032 [P1] N/A. The style library has no auth surface. Evidence: N/A, no auth surface.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec, plan and tasks name the same deleted paths. Evidence: all three name the same five deleted paths.
- [x] CHK-041 [P1] Code comments carry no spec path or task id. Evidence: quality gate 0 findings, no ids in comments.
- [x] CHK-042 [P2] The styles READMEs describe one flat-file path. Evidence: T012 evidence.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Before-and-after query captures live in the session scratchpad, not the repository. Evidence: captures in the session scratchpad.
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep` at close. Evidence: `ls -A scratch` prints `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 12 | 12/12 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-11
<!-- /ANCHOR:summary -->

---



