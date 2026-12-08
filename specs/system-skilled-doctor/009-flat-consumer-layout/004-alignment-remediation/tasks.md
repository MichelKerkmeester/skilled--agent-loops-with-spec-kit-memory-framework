---
title: "Tasks: Phase 4: alignment-remediation"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "alignment remediation tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: alignment-remediation

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`E` is `.skilled/commands/doctor/scripts/overlay-engine.cjs`. `T` is `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs`. `D` is `.skilled/skills/system-skilled-doctor`. `SUITE` is `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Rerun lane A's repro against the live engine (`$E`). Verify: the stage ends `RESULT: BLOCKED` and the live run `RESULT: PASSED`. Evidence: `node --test --test-name-pattern=REPRO repro.test.cjs` printed `STAGE code=1`, `blocked layout: refused docs links to project-docs, which does not exist`, `RESULT: BLOCKED`, then `LIVE code=0 RESULT: PASSED`. The engine at `5ec391aedd6` printed `STAGE code=0 RESULT: STAGED`.
- [x] T002 Record the suite baseline before any edit (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints its counts. Evidence: tests 585, pass 585, fail 0, exit 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Copy the in-tree target of each copied link (`$E`, `copyTreeForStage`). Verify: the repro prints `STAGE code=0`, `RESULT: STAGED`, `LIVE code=0`. Evidence: it printed exactly those lines, `pass 1 fail 0`.
- [x] T004 Add stage-versus-live tests for a layout link and a project link (`$T`). Verify: both pass on the fix and fail on the engine at `caa6504e33f`. Evidence: 2 pass on the fix, 2 fail with `OVERLAY_ENGINE_UNDER_TEST` set to the `caa6504e33f` engine, which printed `RESULT: BLOCKED`.
- [x] T005 Add the sibling `repin-runs/` test (`$T`). Verify: it passes, and it fails on a mutant whose exclusion is disabled. Evidence: pass on the fix, `fail 1` on the mutant.
- [x] T006 [P] Narrow the stage wording (`$D/references/overlays.md`, `.skilled/commands/doctor/overlay.md`, `$D/changelog/v1.3.1.0.md`). Verify: `rg -n "never copies the project|none of its \`.git\` or project folders|never puts it into the stage" .skilled` prints nothing, and the new text matches. Evidence: no match, exit 1. A positive control on the new wording printed four lines.
- [x] T007 [P] Fix the doc-alignment drift (`.skilled/commands/doctor/assets/doctor-overlay-{apply.yaml,repin.yaml,presentation.txt}`, the two relayout playbooks, the two READMEs). Verify: `grep -c "run node .skilled/commands/doctor/scripts/overlay-engine.cjs apply\`"` on both playbooks prints 0. Evidence: 0 and 0.
- [x] T008 Ship v1.3.1.1 (`$D/SKILL.md`, `$D/changelog/v1.3.1.1.md`). Verify: `grep -n "^version" $D/SKILL.md` prints `1.3.1.1`, and `check_changelog_shape.py` passes the entry. Evidence: line 5 reads `version: 1.3.1.1`. The check printed `pass=1 fail=0`.
- [x] T009 Fold the doctor work into the open notes (`.skilled/changelog/skilled/v4.3.0.0.md`). Verify: `check-release-coverage.cjs` on the alignment scope prints `missing=0`. Evidence: `STATUS=OK check-release-coverage: required=1 missing=0`, exit 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Fix what the independent review confirmed (`$E`, `$T`). Verify: a top-level link kept by kind and reached by another link stages clean, and the two new kind-kept tests fail on the reviewer's two broken engines. Evidence: before the fix the new test failed with `EEXIST: file already exists, symlink 'proj-shared'`. After it, 5 of 5 stage tests pass, each broken engine fails 2 and the engine at `caa6504e33f` fails 4.
- [x] T011 Run the sk-code checks on both code files (`$E`, `$T`). Verify: `quality-gate.cjs` and `check-comment-hygiene.sh` exit 0. Evidence: exit 0 for each file on both checks.
- [x] T012 Validate every edited doc (`$D`, `.skilled/commands/doctor/overlay.md`, `.skilled/changelog/skilled/v4.3.0.0.md`). Verify: `validate_document.py` prints `Total issues: 0` on each. Evidence: 0 issues on all ten.
- [x] T013 Recheck the alignment run (`~/.local/state/local-skilled-alignment/Skilled/20261208T153503Z`). Verify: `recheck.cjs` prints `still_open=0 new=0`. Evidence: `resolved=1 still_open=0 new=0 needs_review=8`. Each needs-review finding has its evidence in `implementation-summary.md`.
- [x] T014 Run the whole suite on the final state (`.skilled/commands/doctor/scripts/tests/`). Verify: `$SUITE` prints `fail 0`. Evidence: tests 590, pass 590, fail 0, exit 0. The delta from the baseline is the five new tests.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the lane A repro stages clean, and the recheck reports nothing still open
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
