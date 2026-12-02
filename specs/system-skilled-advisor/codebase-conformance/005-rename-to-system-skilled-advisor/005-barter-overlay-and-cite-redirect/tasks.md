---
title: "Tasks: Phase 5: barter-overlay-and-cite-redirect"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "barter overlay and cite redirect tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 5: barter-overlay-and-cite-redirect

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
| -------- | --------- |
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

Shell variables these tasks use, set from the workspace root:

```bash
R=.skilled/skills/system-skilled-advisor        # the skill root after the move
OLD_R=.skilled/skills/system-skill-advisor      # the skill root before the move
PKT=specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor
RD=.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json
BM=barter/ai-speckit/overlays/overlay-manifest.json
```

`KEEP` means a line in keep class K1 to K4, F1 or F2 of `../plan.md` section 5. Every command runs from the workspace root unless the task says otherwise.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm a commit that contains the rename exists (`$R/SKILL.md`). Verify: `git log --oneline --diff-filter=R -1 -- $R/SKILL.md | wc -l` prints 1. Evidence: the literal command prints nothing, because limiting the path to the new name alone keeps git from pairing the rename; with both paths, `git log -M --diff-filter=R -1 -- <old>/SKILL.md <new>/SKILL.md` prints `fb6136c9311`, and `--follow` prints the same.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Add the redirect row for the moved root, first by rerunning the derivation named in the file's `source` block and by hand only when it does not produce the row (`$RD`). Verify: `jq '[.rules[] | select(.from==".skilled/skills/system-skill-advisor/" and .to==".skilled/skills/system-skilled-advisor/")] | length' $RD` prints 1. Evidence: the derivation (`cite-drift-scan.mjs --rebuild-redirects` to a temp file) produced the row with 703 records and agreement 0.9804, but would also add 18 unrelated rules and change 2 others, so only the derived row was inserted at its sorted place; the jq check prints 1.
- [x] T003 After the merge, run a staged repin of the Barter tree to the merge commit and record the copy and delete list it prints (`scratch/repin.txt`). Verify: `test -s $PKT/005-barter-overlay-and-cite-redirect/scratch/repin.txt; echo $?` prints 0. Evidence: the staged repin with the advisor `--move` ended `RESULT: STAGED` with copy 1955 and delete 713 paths (`scratch/repin.txt`); the test prints 0.
- [x] T004 Rebase the 23 old-root lines to the new root (`$BM`). Verify: `grep -c system-skill-advisor $BM` prints 0 and `jq empty $BM; echo $?` prints 0. Evidence: the rebase ran through `repin --move`, which rewrote 18 manifest paths and 6 state keys; `grep -c 'system-skill-advisor/' $BM` prints 0 and `jq empty` prints 0. The plain grep prints 1: the entry id `adopted-skilled-skills-system-skill-advisor-runtime-…`, which the move keeps because ids are keys, not paths.
- [x] T005 Run the live repin with `/doctor:overlay repin --upstream <Skilled checkout> --to <merge commit> --root barter/ai-speckit/skilled` (the vendored tree; `barter/ai-speckit` holds no manifest) and append its run id (`scratch/repin.txt`). Verify: `grep -c '^run-id:' $PKT/005-barter-overlay-and-cite-redirect/scratch/repin.txt` prints 1. Evidence: `run-id: 20261129T205807Z-06866f`, `RESULT: PASSED`, run with the `--move` flag the engine gained (`scratch/repin.txt`); the grep prints 1.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T006 Read the overlay status after the repin (`$BM`). Verify: `/doctor:overlay status --root barter/ai-speckit/skilled` reports no missing overlay and no drift row. Evidence: status reads `in-sync=687`, `checked=174 ok=174 miss=0`, `RESULT: PASSED`, no MISS, STALE or drift row.
- [x] T007 Validate this packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $PKT/005-barter-overlay-and-cite-redirect --strict --quiet` prints `RESULT: PASSED` on its first line. Evidence: validate printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `scratch/repin.txt` holds the path list and one `run-id:` line
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Cross-phase plan**: See `../plan.md`
- **Operator decisions**: See `../decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

