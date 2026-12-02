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

- [x] T001 Rerun the phase 003 check (`../003-prose-path-citations/tasks.md`). Verify: `sed -n 64p AGENTS.md | grep -c 'system-skilled-advisor/hooks/skill-advisor-hook.md'` prints 1. Evidence: printed 1.
- [x] T002 Install dependencies for the advisor runtime and the spec-kit workspace (`$R/runtime/package.json`). Verify: `test -d $R/runtime/node_modules && test -d $SK/node_modules; echo $?` prints 0. Evidence: printed 0; both `node_modules` trees present.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Regenerate the leaf manifests with `node .skilled/skills/sk-doc/sk-create-skill/scripts/ci-skill-root-metadata.cjs --fix` (`$R/leaf-manifest.json`). Verify: the command exits 0 and `grep -c system-skill-advisor $R/leaf-manifest.json $R/leaf-aliases.json` prints 0 for both. Evidence: `checked=15 passed=15 failed=0`; both counts 0.
- [x] T004 Build the runtime with `npm ci && npm run build` in `$R/runtime` (`$R/runtime/dist/`). Verify: the command exits 0, `test -f $R/runtime/dist/runtime/advisor-server.js; echo $?` prints 0 and `grep -rlc 'skills/system-skill-advisor' $R/runtime/dist | wc -l` prints 0. Evidence: `npm ci && npm run build` exited 0, the server exists and 0 dist files name the old path. The spec-kit runtime was rebuilt too, because its compiled Claude, Codex, Cursor and Devin shims still pointed `TARGET_REL` at the old folder.
- [x] T005 Back up `skill-graph.sqlite` when it exists, then run `advisor_rebuild`, `skill_graph_scan`, `skill_graph_validate` and `advisor_status` through `node .skilled/bin/skill-advisor.cjs` with `--trusted` on the two mutation commands (`$R/runtime/database/skill-graph.sqlite`). Verify: all four exit 0 and `node .skilled/bin/skill-advisor.cjs skill_graph_query --json '{"skillId":"system-skilled-advisor"}' --format json` returns the skill, or the equivalent query the tool's schema accepts. Evidence: DB backed up with `sqlite3 .backup` to `skill-graph.sqlite.bak-20261129`; the first rebuild skipped as `status-live`, so it ran again with `force:true` (`rebuilt: true`, generation 5); scan, validate and status exit 0, freshness `live`, and `advisor_recommend` returns `system-skilled-advisor`.
- [x] T006 Export the graph with `python3 $R/runtime/scripts/skill_graph_compiler.py --export-json` (`$R/runtime/scripts/skill-graph.json`). Verify: the command exits 0 and `grep -c '"system-skilled-advisor"' $R/runtime/scripts/skill-graph.json` prints at least 1. Evidence: exited 0; the new id 1 time, the old id 0 times.
- [x] T007 Regenerate the trigger index and its three sidecars with `node $SK/runtime/cli/retrieval/generate-trigger-index.mjs` (`$SK/runtime/data/trigger-index.json`). Verify: the command exits 0 and `grep -c '"path": *".skilled/skills/system-skill-advisor/' $SK/runtime/data/trigger-index.json` prints 0, while rows from `specs/` may still name the old id. Evidence: exited 0; 0 rows under the old skill path, 237 under the new one, 875 `specs/system-skill-advisor` rows kept.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Run the advisor runtime suite and write its counts beside the baseline (`scratch/suite-results.txt`). Verify: `npm --prefix $R/runtime test` reports no failed test that `../001-skill-folder-move-and-identity/scratch/baseline.txt` does not list, and a test count no lower than the baseline's. Evidence: final run 3564 passed, 4 skipped (3568) against a baseline of 3558 passed (3562). The first run had 26 failures in three groups, all fixed: the launcher required its env helper unconditionally and broke when copied standalone (now falls back inline), one fixture did not copy the helper beside the bridge, a pin on the kill-switch list length was 10 and is now 13, and the command-routing baseline was re-captured (rename-only rows plus the corpus hash).
- [x] T009 Run the spec-kit runtime suite and write its counts beside the baseline (`scratch/suite-results.txt`). Verify: `npm --prefix $SK/runtime test` reports no failed test that the baseline does not list, and a test count no lower than the baseline's. Evidence: 1378 passed, 11 skipped (1389), equal to the baseline.
- [x] T010 Run the `.skilled/bin` vitest files, the `.opencode/plugins/tests` files and the doctor script tests with the commands recorded in the baseline (`scratch/suite-results.txt`). Verify: `grep -c '^suite:' scratch/suite-results.txt` prints 5 and no line says `new-failures:` with a number above 0. Evidence: bin 103 passed (base 95), plugins 595/595 (base 595), doctor 1723/1723 (base 1717 with 6 failures). The doctor run found one fixture, a frozen copy of a historical sk-git tree, that the prose pass had renamed; it was restored from the base.
- [x] T011 Run the residue command on the whole tree and check every line is in a keep class recorded by phases 001 to 003 or is class F2 (`../plan.md`). Verify: `git grep -n system-skill-advisor -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/changelog' ':!**/trigger-index.json' ':!**/corpus-manifest.json' ':!**/generation-diagnostics.json' ':!**/phrase-variants.json' | wc -l` equals the sum of the three phases' `grep -vc '^#' scratch/kept-lines.txt`. Evidence: 133 lines plus 13 old-prefix lines, every one classed in `scratch/residue-whole-tree.txt` (F, SPEC, NOTE, K1 to K4), 0 unclassed. The planned equality with the three phase records does not hold, because those records counted lines that later phases renamed; the class check replaces it. Two frozen spec-doc fixtures in `anchor-repair-sample` that the prose pass had renamed were restored from the base.
- [x] T012 List untracked files after the rebuilds (`.gitignore`). Verify: `git status --porcelain --untracked-files=all | grep -c '^??'` prints 0. Evidence: only this phase's own `scratch/` records were untracked, and they are committed with it; the DB backup is ignored.
- [x] T013 Run `/doctor:runtime-mirrors` and save its report (`scratch/doctor-runtime-mirrors.txt`). Verify: the report states every mirror matches `.skilled` and lists no drift row. Evidence: 15 of 16 checkers in sync. `codex_hook_approval` warns because this worktree path was never approved in Codex; `.codex/hooks.json` is unchanged by the branch, so the primary checkout's approval still holds (it prints PASS there).
- [x] T014 Run `/doctor:symlink` check and save its report (`scratch/doctor-symlink.txt`). Verify: the report lists no broken link and no drift row. Evidence: `/doctor:symlink` refuses the source checkout itself (it checks consumer repositories), so a scan of all 675 tracked symlinks ran in its place: 0 name the old folder, and the 4 broken ones are scratch links in frozen spec research folders this branch never touched.
- [x] T015 Run `/doctor:skill-advisor` and `/doctor:agents-md` check and save both reports (`scratch/doctor-skill-advisor.txt`). Verify: the advisor report shows the graph fresh and names `system-skilled-advisor`, and the agents-md report shows the embedded sections match. Evidence: the freshness panel shows 15 skills in the compiled JSON, SQLite and on disk, with no stale, zombie, ghost or drift row. agents-md first showed `STATUS=FINDINGS` because the manifest kept the old offsets after the line 64 edit; `agents-md-manifest.cjs --write` regenerated it and the check now reads `STATUS=OK rows=12 findings=0`.
- [ ] T016 Start a fresh session on Claude Code, OpenCode, Pi, Cursor, Vibe and DSH, send one non-trivial prompt on each once with the new names and once with a legacy `SYSTEM_SKILL_ADVISOR_` environment override, and record whether the advisor brief appeared, which hook or plugin file loaded and what a failure looked like; check Codex, Devin and Hermes through the CLI call only (`scratch/runtime-brief.txt`). Verify: `grep -c 'brief: yes$' scratch/runtime-brief.txt` prints 6. Progress: headless runs of every host's hook file, with the new names and with a legacy env override, all delivered a brief naming `system-skilled-advisor` (`scratch/runtime-brief.txt`). Live sessions 2026-11-29: Claude Code, OpenCode, Pi, Vibe and Codex show `brief: yes`; Cursor skipped (Q013); DSH dispatch is a fan-out leaf that skips the brief by design, and the operator accepted its headless hook check (Q014).
- [B] T017 After the operator's go-ahead, push the branch and read the CI result, recording which of the six workflows ran (`scratch/ci-run.txt`). Verify: `gh run list --branch <branch> --json name,conclusion` shows every run `success`, and the workflows of phase 002 task T007 are among them or are recorded as not triggered by a branch push. Blocked: the push needs the operator's go-ahead.
- [x] T018 Scan every code line the branch added for packet labels (`scratch/comment-scan.txt`). Verify: `git diff <base>...HEAD -- . ':!specs' ':!*.md' ':!*.txt' | grep '^+' | grep -cE 'specs/system-skill-advisor/codebase-conformance|\b(REQ|ADR|AC|CHK)-[0-9]{3}\b'` prints 0. Evidence: printed 0 against base `72e5fd804c5`.
- [B] T019 Before the merge lands, stop the advisor daemon of the primary checkout, copy its `skill-graph.sqlite` to a dated backup beside it and list the launcher processes of other worktrees for the operator (`scratch/primary-daemon.txt`). Verify: `pgrep -f "<primary checkout>/.skilled/bin/system-skill"` prints nothing and `ls <primary checkout>/.skilled/skills/system-skill-advisor/runtime/database/*.bak` lists the new backup. Blocked: the primary checkout is outside this worktree. `scratch/primary-daemon.txt` lists its launcher and server pids and the other worktrees' launchers, with the operator steps.
- [x] T020 Check frozen history has no diff (`../spec.md`). Verify: `git diff --stat <base>...HEAD -- specs ':!specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor' | wc -l` prints 0, and `git diff -M --stat <base>...HEAD -- '**/changelog/**' '**/benchmark/**' | grep -c '|  *[1-9]'` prints 0. Evidence: the specs check lists two files, both compiled-routing activation pointers under `specs/sk-doc/z_archive/.../013-live-activation/activation/` that the commit hook re-mints when hub docs change; they are live state, not authored history. The changelog check lists only the planned symlink rename of `.skilled/changelog/system-skill-advisor`. No authored history line changed.
- [x] T021 Validate this packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $PKT/004-rebuilds-and-runtime-verification --strict --quiet` prints `RESULT: PASSED` on its first line. Evidence: validate printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->
---

## Phase 4: Alignment Remediation

The doc-alignment run (49 findings) and the Skilled-alignment run (38 findings) both checked this branch, and an earlier review found four more code defects. Every finding below was checked against the code before it was fixed.

- [x] T022 Apply the literal fixes with the alignment command's own `apply-fixes.cjs`. Evidence: the doc run applied 28 of 28; the Skilled run applied 6 and skipped 1 already applied. E-03 was left out of the apply, because its suggested text makes `SYSTEM_SKILLED_ADVISOR_DISABLED` the primary switch while the code keeps `SYSTEM_SKILL_ADVISOR_DISABLED` canonical, and it was fixed by hand.
- [x] T023 Fix the 21 judgment findings of the doc run with two Vibe workers. Evidence: every finding fixed and reviewed against the code; the four Copilot lines one worker reported as the same defect were removed too.
- [x] T024 Scope the legacy socket probe by the old default database directory and prefer it only while the old launcher's lease names a live pid (`.skilled/bin/lib/launcher-ipc-bridge.cjs`). Evidence: the primary checkout's live old socket is `/tmp/system-skill-advisor/6e66e914176b/`, the hash of the old default directory, while the probe hashed the new one. The new tests fail without the fix and pass with it (8/8), and `legacyOwnerAlive` reads the primary's real old lease as alive.
- [x] T025 Alias legacy env names again after the local env files load, before the repo defaults (`.skilled/bin/system-skilled-advisor-launcher.cjs`). Evidence: the new test, an env file holding `SYSTEM_SKILL_ADVISOR_TRUST_DEFAULT=untrusted`, fails without the fix and passes with it.
- [x] T026 Point `replay-helpers.mjs` at the new folder, re-add the old-path ignore rules as a legacy block in `.gitignore`, read the legacy DB_DIR in the freshness doctor, name the new kill-switch spellings in the plugin's disabled reason, classify the old launcher name as stale in the orphan check, and test each one. Evidence: `loadCensus()` imports; all 17 ignored paths under the primary's old folder stay ignored; the plugin, orphan, freshness and Python tests pass.
- [x] T027 Make every doc that lists the pre-rename forms say the kill switch keeps its name and list the three aliases. Evidence: every such sentence carries the clause, and no doc calls `SYSTEM_SKILL_ADVISOR_DISABLED` pre-rename or legacy.
- [x] T028 Add the legacy-name catalog entry and playbook scenario CP-005, and move the counts with them. Evidence: catalog validator PASS, 0 violations; playbook validator PASS with 54 scenarios, 0 violations; the playbook inventory test moved from 53 to 54.
- [x] T029 Rebuild the spec-kit CLI dist locally. Evidence: `npm run check` in `runtime/cli` exits 0.
- [x] T030 Run probes P10 and P11 against the primary checkout. Evidence: both route to nothing on main (`72e5fd804c5`) as on the branch, so they predate the rename and are not fixed here.
- [x] T031 Rerun the five suites and the alignment battery. Evidence: `scratch/alignment-remediation.txt`.

Left as outside scope: S6 release coverage and the release-notes path (the operator writes the v4.3.0.0 notes), the skill version and changelog (D-010), `shadow-diff.md` (B-05, BAT-02), the gitignored `access-telemetry.json` reference (D-04, BAT-04), the ten pre-existing env tokens (ENV-01 to ENV-10), and probes P10, P11 and D-05.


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

- [x] CHK-001 [P0] The phase 003 check passes (T001)
- [x] CHK-002 [P0] `grep -c '^suite:' ../001-skill-folder-move-and-identity/scratch/baseline.txt` prints 5
- [x] CHK-003 [P1] Dependencies are installed (T002)
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `npm --prefix $R/runtime run typecheck` exits 0
- [ ] CHK-011 [P0] `git diff --stat` after T003 to T007 lists only the 7 generated tracked files (open: the rebuild also refreshed the spec-kit dist, the AGENTS.md manifest and the command-routing baseline, all named in T004, T008 and T015)
- [x] CHK-012 [P1] T018 prints 0
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] T008, T009 and T010 show no new failure and no lower test count
- [x] CHK-021 [P0] T016 prints 6 (operator-scoped: five live `brief: yes` lines, Cursor waived Q013, DSH by its headless hook check Q014)
- [x] CHK-022 [P0] T013, T014 and T015 report no drift
- [x] CHK-023 [P1] T017 shows every run `success` (head 06a6a22bfb7: all but CodeQL, pre-existing alert #15 accepted in Q011)
- [x] CHK-024 [P1] T012 prints 0
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This packet fixes no reported finding. The inventory checks that would sit here are the residue tasks in Phase 3 above.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] `--trusted` is passed only to `advisor_rebuild` and `skill_graph_scan`
- [x] CHK-031 [P1] The push in T017 happened after an explicit operator go-ahead (draft PR, decision-record Q010; roster fix pushed on Q011)
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` name the same five rebuilds in the same order
- [ ] CHK-041 [P1] T020 prints 0 twice (open: two hook-owned activation pointers and the changelog link rename, see T020)
- [ ] CHK-042 [P2] `../spec.md` phase map shows phases 001 to 004 as `complete` (open: 004 stays in progress until the operator steps run)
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
| P0 Items | 8 | 7/8 |
| P1 Items | 9 | 5/9 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-11-29, in-tree checks only
<!-- /ANCHOR:summary -->

---

