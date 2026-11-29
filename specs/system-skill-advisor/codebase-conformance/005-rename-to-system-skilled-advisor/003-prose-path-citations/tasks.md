---
title: "Tasks: Phase 3: prose-path-citations"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "prose path citations tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 3: prose-path-citations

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

- [x] T001 Rerun the phase 002 check (`../002-outside-path-consumers/tasks.md`). Verify: `git check-ignore -q $R/runtime/dist/x.js; echo $?` prints 0. Evidence: printed 0.
- [x] T002 Regenerate the scope list and record the count of each kept short-token form per file: `skill-advisor.cjs`, `/doctor:skill-advisor`, `skill-advisor-hook.md` and `hooks/skill-advisor/` (`scratch/short-token-baseline.txt`). Verify: `grep -vc '^#' scratch/scope-files.txt` prints 290, or the new count is noted, and `test -s scratch/short-token-baseline.txt; echo $?` prints 0. Evidence: 291 prose files; `scratch/short-token-baseline.txt` holds the per-file counts at the base commit.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Change the hook doc path on line 64 (`AGENTS.md`). Verify: `sed -n 64p AGENTS.md | grep -c 'system-skilled-advisor/hooks/skill-advisor-hook.md'` prints 1 and `test -f $R/hooks/skill-advisor-hook.md; echo $?` prints 0. Evidence: printed 1 and the hook doc exists at the new path.
- [x] T004 Update the root docs (`README.md`, `INSTALL-SKILLED.md`, `CONTRIBUTING.md`, `SECURITY.md`, `.skilled/skills/README.txt`). Verify: `git grep -c 'skills/system-skill-advisor' -- README.md INSTALL-SKILLED.md CONTRIBUTING.md SECURITY.md .skilled/skills/README.txt` prints nothing. Evidence: the count printed nothing and exited 1.
- [x] T005 [P] Update the remaining prose files outside the folder, including the prose that names the socket directory, the service name, the plugin ids and the environment names, which now names the new form and says the old form is still accepted (`scratch/scope-files.txt`). Verify: `git grep -c 'skills/system-skill-advisor/' -- '*.md' '*.txt' '*.markdown' ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/skills/system-skilled-advisor'` prints nothing. Evidence: two Vibe workers ran the anchored replace over 132 outside files and added the pre-rename note to the env examples and config docs; the grep printed nothing.
- [x] T006 [P] Update the folder's own prose, editing `SKILL.md` lines 207 to 209 by hand so the plugin file name changes and `node .skilled/bin/skill-advisor.cjs` does not, and renaming the environment names and protocol identifiers in the prose with a note that the old forms stay accepted (`$R/SKILL.md`). Verify: `git grep -c 'skills/system-skill-advisor/' -- $R ':!**/changelog/**' ':!**/benchmark/**'` prints nothing. Evidence: two Vibe workers covered the 159 folder files; `SKILL.md` keeps `node .skilled/bin/skill-advisor.cjs`; the grep printed nothing.
- [x] T007 Move the playbook page with `git mv` to `plugin-utilization/system-skilled-advisor.md` and fix its inbound links (`.skilled/skills/cli-external-orchestration/cli-opencode/manual-testing-playbook/plugin-utilization/`). Verify: `git grep -c 'plugin-utilization/system-skill-advisor' -- . ':!specs' ':!**/changelog/**'` prints nothing. Evidence: moved with `git mv`; the inbound link in `manual-testing-playbook.md` follows the new name.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Run the residue command on the phase scope and record every remaining line with its keep class (`scratch/kept-lines.txt`). Verify: `git grep -n system-skill-advisor -- '*.md' '*.txt' '*.markdown' ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/changelog' | wc -l` equals `grep -vc '^#' scratch/kept-lines.txt`. Evidence: 16 residue lines, all the added pre-rename note, recorded in `scratch/kept-lines.txt`, 0 unclassed.
- [x] T009 Compare the Gate 2 line embedded in the manifest with line 64 (`.skilled/commands/doctor/assets/agents-md-manifest.json`). Verify: `grep -c 'system-skilled-advisor/hooks/skill-advisor-hook.md' .skilled/commands/doctor/assets/agents-md-manifest.json` prints at least 1 and `grep -c 'skills/system-skill-advisor/' .skilled/commands/doctor/assets/agents-md-manifest.json` prints 0. Evidence: the manifest holds the new hook doc path 3 times, the same path as line 64.
- [x] T010 Recount the kept short-token forms and compare with the baseline (`scratch/short-token-baseline.txt`). Verify: the recount written to `scratch/short-token-after.txt` makes `diff scratch/short-token-baseline.txt scratch/short-token-after.txt` print nothing, moved file paths aside. Evidence: `diff` of baseline and recount printed nothing.
- [x] T011 Validate this packet (`spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $PKT/003-prose-path-citations --strict --quiet` prints `RESULT: PASSED` on its first line. Evidence: validate printed `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `diff` of the two short-token count files printed nothing and T003 printed 1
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

- [x] CHK-001 [P0] `git check-ignore -q $R/runtime/dist/x.js; echo $?` prints 0, so phase 002 is in place
- [x] CHK-002 [P0] `scratch/short-token-baseline.txt` is non-empty before T003
- [x] CHK-003 [P1] `readlink ~/.claude/CLAUDE.md` prints the path of `AGENTS.md`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] N/A for lint: no code file is in scope. `git diff <phase-002-commit> --stat -- . ':!*.md' ':!*.txt' ':!*.markdown'` prints nothing
- [x] CHK-011 [P1] Each touched doc's diff holds only path and name changes: `git diff <phase-002-commit> --numstat` shows equal added and removed counts per file
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] T003 prints 1 and the cited path exists
- [x] CHK-021 [P0] T008 counts match
- [x] CHK-022 [P1] T009 prints at least 1 and then 0
- [x] CHK-023 [P1] T010 `diff` prints nothing
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This packet fixes no reported finding. The inventory checks that would sit here are the residue tasks in Phase 3 above.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] N/A. No secret, permission or input path is in a prose change
- [x] CHK-031 [P1] `git diff <phase-002-commit> -- AGENTS.md | grep -c '^[+-][^+-]'` prints 2, one line removed and one added
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` name the same 290-file scope
- [x] CHK-041 [P1] `git diff <phase-002-commit> --stat -- specs '**/changelog/**' '**/benchmark/**'` prints nothing
- [x] CHK-042 [P2] The root `README.md` cites the new path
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
| P0 Items | 6 | 6/6 |
| P1 Items | 9 | 9/9 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

