---
title: "Tasks: Phase 10: ui-architecture"
description: "The tasks of the ui-architecture child: scaffold, deep research, synthesis and the design and the build."
trigger_phrases:
  - "ui architecture tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 10: ui-architecture

<!-- SPECKIT_LEVEL: 2 -->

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

Every command runs from the repository root, with `C` as this folder, `V=.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh`, `CR=.skilled/skills/system-skilled-bots/runtime/bots-tui`, `SK=.skilled/skills/system-skilled-bots`, `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh` and `BASE1=$(sed -n 's/^Base of cut 1: //p' $C/implementation-summary.md)`, with `END1` and `BASE2` read the same way from the lines `End of cut 1: ` and `Base of cut 2: `. `CG`, `C1-` and `C2-` steps are design section 12.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Scaffold this folder at Level 2 with the questions, the operator's words and the boundaries (`$C/spec.md`). Verify: `rg -c '^\| RQ[1-6] \|' $C/spec.md` prints `6`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Run the deep-research fan-out, two lineages of five iterations (`$C/research/`). Verify: the iteration count of each lineage is read from its `deep-research-state.jsonl`.
- [x] T003 Merge and synthesise (`$C/research/research.md`). Verify: `test -s $C/research/research.md` exits 0.
- [x] T004 Check the component inventory table against the crate and open every kept citation (`$C/research/research.md`). Verify: the counts kept and dropped are in `$C/implementation-summary.md`.
- [x] T005 Stage 2: write the design with the approval line, then its second version after review r1 and its third after review r2 (`$C/design/ui-architecture.md`). Verify: `tail -n 1 $C/design/ui-architecture.md` prints `| **Approved** | Pending |`.
- [x] T006 Stage 2: rewrite the build parts of these docs from the design. Verify: `bash $V $C --strict` prints `RESULT: PASSED`.
### Stage 3, the build (waits for the approval line to read Met)

- [x] T009 Confirm the approval line reads Met, 019.003 is closed or released and the operator's word on the order. Write `Base of cut 1: <sha>` into `$C/implementation-summary.md` and that head's test names, from `cargo test --locked --manifest-path $CR/Cargo.toml -- --list`, into `$C/scratch/base-tests-cut1.txt`. Regenerate the line ranges of design section 11 on that head and keep the item names. Verify: `tail -n 1 $C/design/ui-architecture.md` prints `| **Approved** | Met |` and `sed -n 's/^Base of cut 1: //p' $C/implementation-summary.md` prints a sha.
- [x] T010 Cut 1, group A, guards: C1-01 to C1-04, one commit per step (design section 12.1). Verify: the golden passes twice, a changed colour in a scratch copy fails it and both scanner tests pass (REQ-006 to REQ-012).
- [x] T011 Cut 1, group B, leaves: C1-05 and C1-06 (design section 12.1). Verify: CG passes and `rg -n 'crate::theme' $CR/src/state.rs` prints nothing (REQ-006 to REQ-012).
- [x] T012 Cut 1, group C, measurement out of view: C1-07 to C1-10 (design section 12.1). Verify: CG passes and `rg -n 'crate::view' $CR/src/state.rs` prints nothing (REQ-006 to REQ-012).
- [x] T013 Cut 1, group D, components and screens: C1-11 to C1-21 (design section 12.1). Verify: CG passes and `test ! -d $CR/src/view && echo yes` prints `yes` (REQ-006 to REQ-012).
- [x] T014 Cut 1, group E, style: C1-22 to C1-26 (design section 12.1). Verify: CG passes, the literal debt list is empty and `rg -n 'SYSTEM|MONO|GLYPHS' $CR/src --glob '*.rs'` prints nothing (REQ-006, REQ-007, REQ-011, REQ-012).
- [x] T015 Cut 1, group F, library: C1-27 to C1-29 (design section 12.1). Verify: the gallery's three tests pass, `bash $CR/design/write-frames.sh` leaves `git status --short $CR/design` empty and `rg -c 'components/' $SK/assets/screenshots/components/index.md` prints `29` (REQ-008, REQ-009, REQ-017).
- [x] T016 Cut 1, group G, close: C1-30 to C1-32 (design section 12.1). C1-32 writes `End of cut 1: <sha>` into `$C/implementation-summary.md`. Verify: `sed -n 's/^End of cut 1: //p' $C/implementation-summary.md` prints a sha, `rg -n 'crate::(view|theme)\b|bots_tui::(view|theme)\b' $CR/src $CR/tests` prints nothing and the whole suite passes through `$L` (REQ-010, REQ-015).
- [x] T017 Cut 2, groups H and I, after 020.007 is merged: C2-01 to C2-09 (design section 12.2). C2-01 writes `Base of cut 2: <sha>` into `$C/implementation-summary.md` and that head's test names into `$C/scratch/base-tests-cut2.txt`. Verify: `sed -n 's/^Base of cut 2: //p' $C/implementation-summary.md` prints a sha, the golden re-taken at C2-02 passes twice, `find $SK/assets/screenshots/components/desktop $SK/assets/screenshots/components/mobile -name '*.png' 2>/dev/null | wc -l` prints `29` and CG passes (REQ-009, REQ-011). Done: `Base of cut 2: 2c389fca444`, the golden re-taken at C2-02 passed twice, and C2-04 ran at the close as `scratch/gallery/shoot.sh`, so the `find` prints `29`.
- [x] T018 Cut 2, groups J to M: C2-10 to C2-31 (design section 12.2). Verify: the import debt list is empty, `git diff --stat <commit of C2-02> -- $CR/tests/golden/` prints nothing and `rg -n 'pub use crate::' $CR/src` prints nothing (REQ-010, REQ-011, REQ-015).
- [x] T019 Reference scan: every live document and every sibling row that names a moved path reads the new one, except the parent and sibling specs, which the parent's own amendment owns (design section 19 lists the sibling checks). Verify: `rg -n 'src/(state|keys|cli|theme)\.rs|src/view/' $CR/README.md $CR/src $CR/tests $SK --glob '!*.png'` prints nothing, and `python3 .skilled/skills/sk-doc/scripts/tests/test_readme_manifest.py` prints no `FAILURES` (REQ-015). Done at the close: since the crate moved under `$SK` the scan also reads the crate's `design/` folder, where it prints two lines of `design/mockups.md` that cite another repository's own `src/theme.rs`, not a path of this crate. With those two excluded it prints nothing, and the manifest test prints no `FAILURES`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Run strict validation on this folder. Verify: `bash $V $C --strict` prints `RESULT: PASSED`.
- [x] T008 Run the goal check. Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $C` prints `RESULT: PASSED`.
- [x] T020 Build review, one Fable 5.2 medium pass: read `git diff $BASE1..$END1` and `git diff $BASE2..HEAD` against REQ-006 to REQ-017, design sections 3, 4, 6, 7 and 12, the move map and the child-write bar, with the golden diff and the whole gate's output in hand. Write `$C/evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`, the last three cells being `fable`, `medium` and `pass` or `fail`. Verify: `rg -c '\| fable \| medium \| pass \|$' $C/evidence/review.md` prints at least `1` (REQ-016). Done: cut 1 on Fable 5.2 medium then an Opus 5.5 medium re-check, cut 2 on Opus 5.5 medium under Q127, so the row's model reads `fable` or `opus`. `rg -c '\| (fable\|opus) \| medium \| pass \|$'` prints `18`.
- [x] T021 One commit per finding with a test that fails when the fix is reverted. The same review re-reads each fix and adds its row. Verify: `rg -c '\| fail \|$' $C/evidence/review.md` prints nothing (REQ-016). Done: every finding row reads `pass` and the fail count prints nothing.
- [x] T022 Final gates: `cargo fmt --check`, clippy with `-D warnings`, the whole suite through `$L`, the release build, the golden and the key dump diff, the 87 shots, the playbook check and strict. Mark the acceptance rows with what was read. Verify: `bash $V $C --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing (REQ-005, REQ-011 to REQ-014). Done 2026-12-05 at `2a9388c5ad0`: fmt and clippy exit 0, the whole suite 1090 passed, 0 failed and 1 ignored through `$L`, the release build ok, the golden 8 passed, the 87 shots of each cut equal, the playbook check `PASS` with `violations=0`, strict passed and no `Unmet` row.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `design/ui-architecture.md` exists and its last line is the approval line
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements and boundaries documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] No file outside this folder changed in stages 1 and 2: `git diff --stat b4ee6a8b259 -- .skilled` printed nothing before the build. The build's own files are the design's move map
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met: `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing
- [x] CHK-021 [P0] Every kept citation opened
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No credential in any research artifact
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] spec.md, plan.md, tasks.md and goal.md name the same stages
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files only in the session scratch folder
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 6 | 6/6 |
| P1 Items | 2 | 2/2 |

**Verification Date**: 2026-12-05, at the unit close
<!-- /ANCHOR:summary -->

---
