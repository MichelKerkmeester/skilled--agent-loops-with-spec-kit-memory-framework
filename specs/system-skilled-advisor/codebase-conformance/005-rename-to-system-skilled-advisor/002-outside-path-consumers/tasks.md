---
title: "Tasks: Phase 2: outside-path-consumers"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "outside path consumers tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: outside-path-consumers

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
```

`KEEP` means a line in keep class K1 to K4, F1 or F2 of `../plan.md` section 5. Every command runs from the workspace root unless the task says otherwise.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Inventory the `SYSTEM_SKILL_ADVISOR_` and `system_skill_advisor` forms the hyphen search missed, outside `specs/`, changelogs and benchmark reports, with each file classed as reader, writer, test or prose (`scratch/env-token-inventory.txt`). Verify: `test -s $PKT/002-outside-path-consumers/scratch/env-token-inventory.txt; echo $?` prints 0. Evidence: `scratch/env-token-inventory.txt`, 51 files classed; code readers were updated in phases 001 and 002.
- [x] T001 Rerun the phase 001 check (`../001-skill-folder-move-and-identity/tasks.md`). Verify: `test ! -e $OLD_R; echo $?` prints 0. Evidence: printed 0.
- [x] T002 Regenerate the scope list with the command in its header, then drop the two moved files (`scratch/scope-files.txt`). Verify: `grep -vc '^#' scratch/scope-files.txt` prints 115, or the new count is noted beside the diff. Evidence: regenerated list matched the 115-file scope; the new hits were the env and underscore forms of T000.
- [x] T003 Trace the code that reads `driftGuard` at run time and record the reader with its file and line, or record the searches that found none (`scratch/drift-guard-reader.txt`). Verify: `test -s $PKT/002-outside-path-consumers/scratch/drift-guard-reader.txt; echo $?` prints 0. Evidence: `scratch/drift-guard-reader.txt` names `parent-skill-check.cjs:938` and `:1006`.
- [x] T004 Find the command that refreshes the two sk-doc code-folder snapshots and record it, or record the searches that found none (`scratch/snapshot-refresh.txt`). Verify: `test -s $PKT/002-outside-path-consumers/scratch/snapshot-refresh.txt; echo $?` prints 0. Evidence: `scratch/snapshot-refresh.txt` names both `--write` commands.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T005 Update the 41 ignore lines to the new root (`.gitignore`). Verify: `grep -c system-skill-advisor .gitignore` prints 0. Evidence: `grep -c system-skill-advisor .gitignore` printed 0; `git check-ignore` matched the new dist and database paths.
- [x] T006 Update the launcher and server process matchers (`.skilled/scripts/orphan-mcp-sweeper.sh`, `.skilled/scripts/session-cleanup.sh`). Verify: `grep -c 'system-skilled-advisor-launcher' .skilled/scripts/orphan-mcp-sweeper.sh` prints at least 1 and `bash -n` exits 0 on both. Evidence: both scripts match the old and the new launcher and server names, because daemons from older checkouts keep the old ones; `bash -n` exited 0.
- [x] T007 Update path filters, `npm --prefix`, `working-directory` and cache keys in the six workflows, the setup action and the move drill (`.github/workflows/`). Verify: `grep -c 'system-skill-advisor' .github/workflows/*.yml .github/actions/setup/action.yml .github/scripts/tests/broken-move-drill.sh | grep -vc ':0$'` prints 0. Evidence: the count over the workflows, the setup action and the drill printed nothing.
- [x] T008 Update the runtime root and freshness key at lines 22 and 73 of the CLI shim, the database root in the IPC bridge and the two non-K1 lines of the socket server, rename the socket default to `/tmp/system-skilled-advisor` with `/tmp/system-skill-advisor` as the K1 client fallback, make the IPC bridge accept both service ids, add the CommonJS environment alias helper and call it first in the CLI shim, and rename every `SYSTEM_SKILL_ADVISOR_` reader and writer in the T000 inventory to `SYSTEM_SKILLED_ADVISOR_` (`.skilled/bin/skill-advisor.cjs`). Verify: `node .skilled/bin/skill-advisor.cjs --help | head -1` prints a line that starts with `skill-advisor` and every remaining `system-skill-advisor` and `SYSTEM_SKILL_ADVISOR_` line in the edited files is recorded as K1, K2 or K4 in `scratch/kept-lines.txt`. Evidence: the bridge accepts both service ids, defaults to `/tmp/system-skilled-advisor` and finds a legacy socket through `preferExisting`; `bin/launcher-ipc-bridge-legacy-names.vitest.ts` passed; remaining old-id lines are K1 and K2 in `scratch/kept-lines.txt`.
- [x] T009 Update the package id, the root and the rebuild command (`.skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs`, `finalize-dist.mjs`, `deploy-mcp.sh`, `check-source-dist-alignment.ts`). Verify: `git grep -c system-skill-advisor -- .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs` prints nothing. Evidence: printed nothing.
- [x] T010 [P] Update the dist and import paths in the hook and plugin entries of each runtime (`.skilled/skills/system-spec-kit/runtime/hooks/`, `.opencode/plugins/lib/opencode-message-identity.js`, `.pi/extensions/prompt-advisor.ts`, `.skilled/hooks/session-lifecycle/vibe/`). Verify: `git grep -c system-skill-advisor -- .skilled/skills/system-spec-kit/runtime/hooks .opencode/plugins/lib .pi/extensions .skilled/hooks/session-lifecycle` prints nothing. Evidence: printed nothing.
- [x] T011 [P] Update the root paths in the doctor and create command assets and scripts, including the two printed npm commands of `doctor-install-presentation.txt`, keeping the `/doctor:skill-advisor` route name (`.skilled/commands/doctor/_routes.yaml`). Verify: `grep -c 'command: /doctor:skill-advisor' .skilled/commands/doctor/_routes.yaml` prints 1 and `git grep -c 'skills/system-skill-advisor' -- .skilled/commands ':!*.md'` prints nothing. Evidence: 6 `/doctor:skill-advisor` routes, as before the change; no `skills/system-skill-advisor` left in command assets.
- [x] T012 [P] Update the guards and identity inputs: `pre-commit`, the prerequisite edge in `sk-code/graph-metadata.json`, the two `driftGuard` paths, `quality-defaults.json`, `router-replay-lib.cjs`, `worktree-naming.sh`, `worktree-provision-paths.txt`, `smart-router-measurement.ts` and the embedded Gate 2 line of `agents-md-manifest.json` (`.skilled/skills/sk-code/graph-metadata.json`). Verify: `jq -r '..|strings' .skilled/skills/sk-code/graph-metadata.json | grep -c '^system-skilled-advisor$'` prints 1. Evidence: the `jq` count printed 1.
- [x] T013 Update the path constants and the allowlist rows that name the live root, and rename the service-name constant and the environment names, keeping the old ones only as K2 and K4 fallbacks (`.skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs`, `fixtures/residue-allowlist.json`, `fixtures/lane-residue-allowlist.json`). Verify: `node --check .skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs; echo $?` prints 0. Evidence: `node --check` exited 0; the service constant and env names are new, with the legacy DB_DIR name read as a fallback.
- [x] T014 Change only the snapshot rows that assert the live skill root, using the T004 command when one exists (`.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json`, `baseline-readme-verdicts.json`). Verify: `jq empty` exits 0 on both files and every remaining old-id row is recorded as F1 in `scratch/kept-lines.txt`. Evidence: the manifest was regenerated with its `--write` command; in the verdict baseline only the live-root paths changed, because a full `--write` also rewrote unrelated stale rows. Remaining old-id rows are `specs/` paths, recorded F1.
- [x] T015 Update the assertions on the live root in the 50 test files and move the plugin test file with `git mv` to `.opencode/plugins/tests/system-skilled-advisor.test.cjs`. Verify: `git ls-files .opencode/plugins | grep -c 'system-skill-advisor'` prints 0. Evidence: the plugin test moved with `git mv`; the grep printed 0.
- [x] T016 [P] Update the comments and the one registry description that cite the old path, without adding any packet label (`.opencode/plugins/system-spec-gate.js`, `ci-router-vocabulary-reach.cjs`, `cli-external-orchestration/mode-registry.json`). Verify: `git grep -c system-skill-advisor -- .opencode/plugins/system-spec-gate.js` prints nothing. Evidence: printed nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T017 Run the residue command on the phase scope and record every remaining line with its keep class (`scratch/kept-lines.txt`). Verify: `git grep -n system-skill-advisor -- $(grep -v '^#' scratch/scope-files.txt | cut -d: -f1 | grep -vE 'trigger-index.json|corpus-manifest.json|generation-diagnostics.json|phrase-variants.json') | wc -l` equals `grep -vc '^#' scratch/kept-lines.txt`. Evidence: 111 residue lines equal 111 rows of `scratch/kept-lines.txt`, 0 unclassed.
- [x] T018 Run the syntax checks on every edited shell, JavaScript and workflow file, and check the short-token names are unchanged (`.skilled/bin/skill-advisor.cjs`). Verify: each of `bash -n`, `node --check` and the YAML parse exits 0, and `ls .skilled/bin/skill-advisor.cjs .skilled/hooks/skill-advisor .skilled/commands/doctor/skill-advisor.md` lists all three. Evidence: every syntax check exited 0 and the three short-token paths are listed.
- [x] T019 Check git ignores the new build and database paths (`.gitignore`). Verify: `git check-ignore -q $R/runtime/dist/x.js $R/runtime/database/skill-graph.sqlite; echo $?` prints 0. Evidence: printed 0.
- [x] T020 Validate this packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $PKT/002-outside-path-consumers --strict --quiet` prints `RESULT: PASSED` on its first line. Evidence: validate printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `scratch/kept-lines.txt` accounts for every residue line and T019 printed 0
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

- [x] CHK-001 [P0] `test ! -e $OLD_R; echo $?` prints 0
- [x] CHK-002 [P0] D-001 carries an answer in `../decision-record.md`
- [x] CHK-003 [P1] `scratch/drift-guard-reader.txt` and `scratch/snapshot-refresh.txt` are non-empty
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `bash -n` exits 0 on every edited shell file
- [x] CHK-011 [P0] `node --check` exits 0 on every edited `.cjs`, `.mjs` and `.js` file
- [x] CHK-012 [P1] Every edited workflow file parses as YAML
- [x] CHK-013 [P1] `git diff <phase-001-commit> -- . ':!*.md' ':!specs' | grep '^+' | grep -cE 'specs/|\b(T|REQ-|ADR-|AC-|CHK-)[0-9]{3}'` prints 0, so no added code line carries a packet label
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] T017 counts match
- [x] CHK-021 [P0] T019 prints 0
- [x] CHK-022 [P1] T007 prints 0 for every workflow
- [x] CHK-023 [P1] The three short-token paths of T018 are listed
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This packet fixes no reported finding. The inventory checks that would sit here are the residue tasks in Phase 3 above.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] `git diff <phase-001-commit> --stat -- .claude/settings.json` shows no change to the `Bash(node .skilled/bin/skill-advisor.cjs *)` rule
- [x] CHK-031 [P1] `git diff <phase-001-commit> --stat -- .env.example .skilled/hooks/hook-flags.env.example` prints nothing; class K4 is untouched
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` name the same 115-file scope
- [x] CHK-041 [P1] No comment added in this phase names a packet label (CHK-013)
- [x] CHK-042 [P2] Prose files are left for phase 003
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
| P0 Items | 7 | 7/7 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

