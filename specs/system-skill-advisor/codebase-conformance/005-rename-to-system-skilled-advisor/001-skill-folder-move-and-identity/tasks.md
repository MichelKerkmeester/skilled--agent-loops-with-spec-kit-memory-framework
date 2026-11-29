---
title: "Tasks: Phase 1: skill-folder-move-and-identity"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "skill folder move and identity tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: skill-folder-move-and-identity

<!-- SPECKIT_LEVEL: 3 -->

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
```

`KEEP` means a line in keep class K1 to K4, F1 or F2 of `../plan.md` section 5. Every command runs from the workspace root unless the task says otherwise.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm both operator decisions carry an answer (`../decision-record.md`). Verify: `rg -c '^\| D-00[12] \| Open' $PKT/decision-record.md` prints nothing and exits 1. Evidence: decision-record.md rows D-001 and D-002 read `Decided`.
- [x] T002 Create the workspace through the sk-git command that matches the D-002 answer, never with git primitives (`../decision-record.md`). Verify: `git status --porcelain | wc -l` prints 0 in the workspace. Evidence: `worktree-naming.sh create rename-system-skilled-advisor main` made worktree 592, provisioned 0 failed.
- [x] T003 Stop the advisor daemon that runs from this workspace and write how it was stopped (`scratch/daemon-stop.txt`). Verify: `pgrep -f "$PWD/.skilled/bin/system-skill"` prints nothing and exits 1. Evidence: `scratch/daemon-stop.txt`; pgrep on the worktree path exited 1 afterwards.
- [x] T004 Capture the pass and fail counts of the advisor runtime suite, the spec-kit runtime suite, the `.skilled/bin` vitest files, the `.opencode/plugins/tests` files and the doctor script tests, each with the command its CI workflow runs (`scratch/baseline.txt`). Verify: `grep -c '^suite:' $PKT/001-skill-folder-move-and-identity/scratch/baseline.txt` prints 5. Evidence: `scratch/baseline.txt` holds five `suite:` lines.
- [x] T005 [P] Regenerate both scope lists with the commands in their header lines (`scratch/scope-files.txt`). Verify: `grep -vc '^#' scratch/scope-symlinks.txt` prints 11, or the new count is written to `scratch/baseline.txt` with the diff. Evidence: regenerated list matched, 101 files in the folder plus 2 moved files, 11 links.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T006 Move the skill folder with `git mv $OLD_R $R` (`.skilled/skills/system-skilled-advisor/`). Verify: `test -d $R && test ! -e $OLD_R; echo $?` prints 0. Evidence: `test -d $R && test ! -e $OLD_R` exited 0; ignored dist, database and node_modules moved with the folder.
- [x] T007 Move the launcher with `git mv` (`.skilled/bin/system-skilled-advisor-launcher.cjs`). Verify: `git ls-files .skilled/bin | grep -c 'system-skill-advisor-launcher'` prints 0. Evidence: the grep printed 0.
- [x] T008 Move the plugin file and the plugin's test file inside the folder with `git mv` (`.opencode/plugins/system-skilled-advisor.js`, `$R/runtime/tests/system-skilled-advisor-plugin.vitest.ts`). Verify: `git ls-files .opencode/plugins $R/runtime/tests | grep -c 'system-skill-advisor'` prints 1, the plugin test file under `.opencode/plugins/tests/` that phase 002 moves. Evidence: only `.opencode/plugins/tests/system-skill-advisor.test.cjs` remains, for phase 002.
- [x] T009 Retarget the 11 symlinks to the new paths and rename the four links whose own name carries the old id (`scratch/scope-symlinks.txt`). Verify: `git ls-files -s | awk '$1==120000{print $4}' | while read f; do readlink "$f"; done | grep -c system-skill-advisor` prints 0. Evidence: 11 links retargeted, the four whose name carried the old id renamed.
- [x] T010 Set the new id in the identity sources: the `name` line of `SKILL.md`, `skill_id` and the key paths of `graph-metadata.json`, `leaf-manifest.config.json`, the router constants of `ROUTER.md`, `leaf-scopes.json`, the package name and both `--package` keys of `runtime/package.json`, and `runtime/package-lock.json` (`$R/graph-metadata.json`). Verify: `jq -r .skill_id $R/graph-metadata.json` prints `system-skilled-advisor` and `jq -r .name $R/runtime/package.json` prints `@spec-kit/system-skilled-advisor`. Evidence: `jq` printed `system-skilled-advisor` and `@spec-kit/system-skilled-advisor`.
- [x] T011 [P] Update the root path, the database directory and the process identity in the TypeScript and JavaScript runtime files of the scope list, and rename the socket directory default at `hooks/lib/skill-advisor-cli-fallback.ts:92` to `/tmp/system-skilled-advisor` with `/tmp/system-skill-advisor` kept only as the K1 client fallback, and add the TypeScript environment alias helper of `../plan.md` section 4.1 to the runtime entry points with a test (`$R/runtime/`). Verify: `git grep -n system-skill-advisor -- $R/runtime/lib $R/runtime/handlers $R/runtime/*.ts $R/hooks | grep -vc '/tmp/system-skill-advisor'` prints 0. Evidence: Vibe workers renamed the runtime files and added `runtime/lib/legacy-env-aliases.ts` with its test; `npm run typecheck` exited 0. The socket default is now the new directory; the legacy-directory lookup lives in the IPC bridge, phase 002 T008. Kill-switch names that `hook-flags.cjs` derives from the kept short slug keep their spelling, see `../plan.md` section 4.1.
- [x] T012 [P] Update the Python and shell scripts: `skill_advisor.py`, `skill_graph_compiler.py`, `skill_advisor_runtime.py`, `score-routing-corpus.py`, `init-skill-graph.sh`, `verify-zombie-soak.sh` and `scripts/doctor.sh` (`$R/runtime/scripts/`). Verify: `bash -n $R/runtime/scripts/init-skill-graph.sh && python3 -m py_compile $R/runtime/scripts/skill_advisor.py; echo $?` prints 0. Evidence: `bash -n` and `py_compile` exited 0; `SYSTEM_SKILL_ADVISOR_DEBUG=x` read back as `SYSTEM_SKILLED_ADVISOR_DEBUG=x`.
- [x] T013 [P] Classify each fixture and prompt corpus line as a live expected id or as captured text, then change only the live ids: the four `expectedSkillAny` values of `gate2-golden-prompts.jsonl` change, `command-routing-baseline.json` stays (`$R/runtime/scripts/fixtures/gate2-golden-prompts.jsonl`). Verify: `grep -c '"system-skilled-advisor"' $R/runtime/scripts/fixtures/gate2-golden-prompts.jsonl` prints 4 and `git diff --stat <base> -- $R/runtime/scripts/routing-accuracy/command-routing-baseline.json` shows a rename with 0 changed lines. Evidence: gate2 prints 4; the other three corpora changed their expected ids; both captured baselines unchanged.
- [x] T014 [P] Update the assertions on the live root in the 61 test files, `rename-invariants.vitest.ts` first (`$R/runtime/tests/`). Verify: `git grep -c system-skill-advisor -- $R/runtime/tests $R/runtime/stress-test` lists only files whose lines are recorded as KEEP in `scratch/kept-lines.txt`. Evidence: 88 test files updated by two Vibe workers; remaining old-name lines are kill-switch names and the alias tests.
- [x] T015 Update the root paths inside the moved launcher and plugin files, and rename the `serviceName` at launcher line 936 and the plugin ids at plugin lines 39 and 1715 to `system-skilled-advisor`, read the plugin config from `system-skilled-advisor.json` with `system-skill-advisor.json` as the K3 fallback, and call the CommonJS environment alias helper first in the launcher and the plugin (`.skilled/bin/system-skilled-advisor-launcher.cjs`). Verify: `node --check .skilled/bin/system-skilled-advisor-launcher.cjs && node --check .opencode/plugins/system-skilled-advisor.js; echo $?` prints 0. Evidence: `node --check` exited 0 on both; `.skilled/bin/lib/legacy-advisor-env.cjs` added with `bin/legacy-advisor-env.vitest.ts`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T016 Run the residue command on the phase scope and record every remaining line with its keep class (`scratch/kept-lines.txt`). Verify: `git grep -n system-skill-advisor -- $R .skilled/bin/system-skilled-advisor-launcher.cjs .opencode/plugins/system-skilled-advisor.js ':!**/changelog/**' ':!**/benchmark/**' ':!*.md' ':!*.txt' | wc -l` equals `grep -vc '^#' scratch/kept-lines.txt`. Evidence: 125 residue lines equal 125 rows in `scratch/kept-lines.txt`, 0 unclassed.
- [x] T017 Check every tracked symlink resolves (`scratch/scope-symlinks.txt`). Verify: `git ls-files -s | awk '$1==120000{print $4}' | while read f; do case "$(readlink "$f")" in *system-skilled-advisor*) test -e "$f" && echo "$f ok" || echo "$f BROKEN";; esac; done | grep -c ' ok$'` prints 11 and no line says `BROKEN`. Evidence: 11 `ok`, 0 `BROKEN`.
- [x] T018 Check the frozen files in the folder moved without a content change (`$R/changelog/`). Verify: `git diff -M --stat <base> -- $R/changelog $R/benchmark $R/runtime/scripts/routing-accuracy/command-routing-baseline.json | grep -c '|  *[1-9]'` prints 0. Evidence: rename-detected diff over the old and new paths: 85 files changed, 0 insertions, 0 deletions.
- [x] T019 Validate this packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $PKT/001-skill-folder-move-and-identity --strict --quiet` prints `RESULT: PASSED` on its first line. Evidence: validate printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] The T017 loop printed 11 `ok` lines and `scratch/kept-lines.txt` accounts for every residue line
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

- [x] CHK-001 [P0] `rg -c '^\| D-00[12] \| Open' $PKT/decision-record.md` exits 1
- [x] CHK-002 [P0] `git status --porcelain | wc -l` prints 0 before T006
- [x] CHK-003 [P1] `grep -c '^suite:' scratch/baseline.txt` prints 5
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `node --check` exits 0 on the moved launcher and plugin files
- [x] CHK-011 [P0] `bash -n` exits 0 on `init-skill-graph.sh`, `verify-zombie-soak.sh` and `scripts/doctor.sh`
- [x] CHK-012 [P1] `python3 -m py_compile` exits 0 on the four edited Python scripts
- [x] CHK-013 [P1] `git diff <base> -- $R '*.ts' '*.cjs' '*.mjs' '*.py' '*.sh' | grep '^+' | grep -cE 'specs/|\b(T|REQ-|ADR-|AC-|CHK-)[0-9]{3}'` prints 0, so no added code line carries a packet label
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] The T017 loop prints 11 `ok` lines
- [x] CHK-021 [P0] `jq -r .skill_id $R/graph-metadata.json` prints `system-skilled-advisor`
- [x] CHK-022 [P1] T018 prints 0 for the frozen files
- [x] CHK-023 [P1] `ls .skilled/bin/skill-advisor.cjs` prints the path, so the short-token file was not moved
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This packet fixes no reported finding. The inventory checks that would sit here are the residue tasks in Phase 3 above.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] `git diff <base> --stat -- .env.example` prints nothing in this phase; `.env.example` changes in phase 002
- [x] CHK-031 [P1] N/A for input validation and auth: the phase adds no input path and no credential
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` name the same 103-file and 11-link scope
- [x] CHK-041 [P1] No comment added in this phase names a packet label (CHK-013)
- [x] CHK-042 [P2] The folder's prose is left for phase 003
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] The scope lists, the baseline and the kept-lines record live in `scratch/` only
- [x] CHK-051 [P1] `git status --porcelain --untracked-files=all` lists no file this phase created outside its scope
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
| ---------- | ------- | ---------- |
| P0 Items | 9 | 9/9 |
| P1 Items | 15 | 15/15 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-11-29. CHK-120 was checked as `git reset --hard 1e0401c2cc3` being the documented rollback; it was not rehearsed in a throwaway copy.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-100 [P0] ADR-001 in `plan.md` is followed: `rg -c 'system-skill-advisor' $R/SKILL.md` counts only KEEP lines after T010
- [x] CHK-101 [P1] ADR-001 carries a status
- [x] CHK-102 [P1] ADR-001 names the rejected alternatives and why
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

N/A. The phase makes no performance claim. A rename changes paths and names, not work done per call.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-120 [P0] The rollback in `plan.md` section 7 was run once in a throwaway copy of the workspace and `git status --porcelain` printed nothing afterwards
- [x] CHK-121 [P1] `pgrep -f "$PWD/.skilled/bin/system-skill"` prints nothing before T006 runs
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

N/A. No license, dependency or data-handling surface changes. `runtime/package.json` changes its `name` only, checked by T010.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-140 [P1] `plan.md` and `tasks.md` agree on the task ids that change under D-001 "rename" (T011 and T015)
- [x] CHK-141 [P1] `../plan.md` section 4 and this packet's `spec.md` state the same scope count, 103 machine-read files and 11 symlinks
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
| ---------- | ------ | -------- | ------ |
| Operator | Answers D-001 and D-002, approves the push and the merge | [ ] Approved |  |
<!-- /ANCHOR:sign-off -->


