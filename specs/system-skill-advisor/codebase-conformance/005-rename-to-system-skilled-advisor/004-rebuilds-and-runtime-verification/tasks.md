---
title: "Tasks: Phase 4: rebuilds-and-runtime-verification"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "rebuilds and runtime verification tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: rebuilds-and-runtime-verification

<!-- SPECKIT_LEVEL: 2 -->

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
PKT=specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor
SK=.skilled/skills/system-spec-kit
```

`KEEP` means a line in keep class K1 to K4, F1 or F2 of `../plan.md` section 5. Every command runs from the workspace root unless the task says otherwise.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Rerun the phase 003 check (`../003-prose-path-citations/tasks.md`). Verify: `sed -n 64p AGENTS.md | grep -c 'system-skilled-advisor/hooks/skill-advisor-hook.md'` prints 1.
- [ ] T002 Install dependencies for the advisor runtime and the spec-kit workspace (`$R/runtime/package.json`). Verify: `test -d $R/runtime/node_modules && test -d $SK/node_modules; echo $?` prints 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T003 Regenerate the leaf manifests with `node .skilled/skills/sk-doc/sk-create-skill/scripts/ci-skill-root-metadata.cjs --fix` (`$R/leaf-manifest.json`). Verify: the command exits 0 and `grep -c system-skill-advisor $R/leaf-manifest.json $R/leaf-aliases.json` prints 0 for both.
- [ ] T004 Build the runtime with `npm ci && npm run build` in `$R/runtime` (`$R/runtime/dist/`). Verify: the command exits 0, `test -f $R/runtime/dist/runtime/advisor-server.js; echo $?` prints 0 and `grep -rlc 'skills/system-skill-advisor' $R/runtime/dist | wc -l` prints 0.
- [ ] T005 Back up `skill-graph.sqlite` when it exists, then run `advisor_rebuild`, `skill_graph_scan`, `skill_graph_validate` and `advisor_status` through `node .skilled/bin/skill-advisor.cjs` with `--trusted` on the two mutation commands (`$R/runtime/database/skill-graph.sqlite`). Verify: all four exit 0 and `node .skilled/bin/skill-advisor.cjs skill_graph_query --json '{"skillId":"system-skilled-advisor"}' --format json` returns the skill, or the equivalent query the tool's schema accepts.
- [ ] T006 Export the graph with `python3 $R/runtime/scripts/skill_graph_compiler.py --export-json` (`$R/runtime/scripts/skill-graph.json`). Verify: the command exits 0 and `grep -c '"system-skilled-advisor"' $R/runtime/scripts/skill-graph.json` prints at least 1.
- [ ] T007 Regenerate the trigger index and its three sidecars with `node $SK/runtime/cli/retrieval/generate-trigger-index.mjs` (`$SK/runtime/data/trigger-index.json`). Verify: the command exits 0 and `grep -c '"path": *".skilled/skills/system-skill-advisor/' $SK/runtime/data/trigger-index.json` prints 0, while rows from `specs/` may still name the old id.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T008 Run the advisor runtime suite and write its counts beside the baseline (`scratch/suite-results.txt`). Verify: `npm --prefix $R/runtime test` reports no failed test that `../001-skill-folder-move-and-identity/scratch/baseline.txt` does not list, and a test count no lower than the baseline's.
- [ ] T009 Run the spec-kit runtime suite and write its counts beside the baseline (`scratch/suite-results.txt`). Verify: `npm --prefix $SK/runtime test` reports no failed test that the baseline does not list, and a test count no lower than the baseline's.
- [ ] T010 Run the `.skilled/bin` vitest files, the `.opencode/plugins/tests` files and the doctor script tests with the commands recorded in the baseline (`scratch/suite-results.txt`). Verify: `grep -c '^suite:' scratch/suite-results.txt` prints 5 and no line says `new-failures:` with a number above 0.
- [ ] T011 Run the residue command on the whole tree and check every line is in a keep class recorded by phases 001 to 003 or is class F2 (`../plan.md`). Verify: `git grep -n system-skill-advisor -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/changelog' ':!**/trigger-index.json' ':!**/corpus-manifest.json' ':!**/generation-diagnostics.json' ':!**/phrase-variants.json' | wc -l` equals the sum of the three phases' `grep -vc '^#' scratch/kept-lines.txt`.
- [ ] T012 List untracked files after the rebuilds (`.gitignore`). Verify: `git status --porcelain --untracked-files=all | grep -c '^??'` prints 0.
- [ ] T013 Run `/doctor:runtime-mirrors` and save its report (`scratch/doctor-runtime-mirrors.txt`). Verify: the report states every mirror matches `.skilled` and lists no drift row.
- [ ] T014 Run `/doctor:symlink` check and save its report (`scratch/doctor-symlink.txt`). Verify: the report lists no broken link and no drift row.
- [ ] T015 Run `/doctor:skill-advisor` and `/doctor:agents-md` check and save both reports (`scratch/doctor-skill-advisor.txt`). Verify: the advisor report shows the graph fresh and names `system-skilled-advisor`, and the agents-md report shows the embedded sections match.
- [ ] T016 Start a fresh session on Claude Code, OpenCode, Pi, Cursor, Vibe and DSH, send one non-trivial prompt on each once with the new names and once with a legacy `SYSTEM_SKILL_ADVISOR_` environment override, and record whether the advisor brief appeared, which hook or plugin file loaded and what a failure looked like; check Codex, Devin and Hermes through the CLI call only (`scratch/runtime-brief.txt`). Verify: `grep -c 'brief: yes$' scratch/runtime-brief.txt` prints 6.
- [ ] T017 After the operator's go-ahead, push the branch and read the CI result, recording which of the six workflows ran (`scratch/ci-run.txt`). Verify: `gh run list --branch <branch> --json name,conclusion` shows every run `success`, and the workflows of phase 002 task T007 are among them or are recorded as not triggered by a branch push.
- [ ] T018 Scan every code line the branch added for packet labels (`scratch/comment-scan.txt`). Verify: `git diff <base>...HEAD -- . ':!specs' ':!*.md' ':!*.txt' | grep '^+' | grep -cE 'specs/system-skill-advisor/codebase-conformance|\b(REQ|ADR|AC|CHK)-[0-9]{3}\b'` prints 0.
- [ ] T019 Before the merge lands, stop the advisor daemon of the primary checkout, copy its `skill-graph.sqlite` to a dated backup beside it and list the launcher processes of other worktrees for the operator (`scratch/primary-daemon.txt`). Verify: `pgrep -f "<primary checkout>/.skilled/bin/system-skill"` prints nothing and `ls <primary checkout>/.skilled/skills/system-skill-advisor/runtime/database/*.bak` lists the new backup.
- [ ] T020 Check frozen history has no diff (`../spec.md`). Verify: `git diff --stat <base>...HEAD -- specs ':!specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor' | wc -l` prints 0, and `git diff -M --stat <base>...HEAD -- '**/changelog/**' '**/benchmark/**' | grep -c '|  *[1-9]'` prints 0.
- [ ] T021 Validate this packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $PKT/004-rebuilds-and-runtime-verification --strict --quiet` prints `RESULT: PASSED` on its first line.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] `scratch/runtime-brief.txt` holds six `brief: yes` lines and `scratch/ci-run.txt` shows every run `success`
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

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
| ---------- | ---------- | ------------------- |
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A blocked task stops the phase. Record the blocker with its command output in `scratch/` and report it; do not start the next phase.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] The phase 003 check passes (T001)
- [ ] CHK-002 [P0] `grep -c '^suite:' ../001-skill-folder-move-and-identity/scratch/baseline.txt` prints 5
- [ ] CHK-003 [P1] Dependencies are installed (T002)
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] `npm --prefix $R/runtime run typecheck` exits 0
- [ ] CHK-011 [P0] `git diff --stat` after T003 to T007 lists only the 7 generated tracked files
- [ ] CHK-012 [P1] T018 prints 0
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] T008, T009 and T010 show no new failure and no lower test count
- [ ] CHK-021 [P0] T016 prints 6
- [ ] CHK-022 [P0] T013, T014 and T015 report no drift
- [ ] CHK-023 [P1] T017 shows every run `success`
- [ ] CHK-024 [P1] T012 prints 0
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This packet fixes no reported finding. The inventory checks that would sit here are the residue tasks in Phase 3 above.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] `--trusted` is passed only to `advisor_rebuild` and `skill_graph_scan`
- [ ] CHK-031 [P1] The push in T017 happened after an explicit operator go-ahead recorded in `scratch/ci-run.txt`
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` name the same five rebuilds in the same order
- [ ] CHK-041 [P1] T020 prints 0 twice
- [ ] CHK-042 [P2] `../spec.md` phase map shows phases 001 to 004 as `complete`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The scope lists, the baseline and the kept-lines record live in `scratch/` only
- [ ] CHK-051 [P1] `git status --porcelain --untracked-files=all` lists no file this phase created outside its scope
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
| ---------- | ------- | ---------- |
| P0 Items | 8 | 0/8 |
| P1 Items | 9 | 0/9 |
| P2 Items | 1 | 0/1 |

**Verification Date**: not verified yet; the phase is planned, not built
<!-- /ANCHOR:summary -->

---

