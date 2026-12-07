---
title: "Tasks: Reference repo review: agent loop and terminal UI/UX references scored against skilled bots"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "reference repo review tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Reference repo review: agent loop and terminal UI/UX references scored against skilled bots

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

`C` is `specs/system-skilled-bots/context`. `R` is `research/research.md` in this folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Read the skill's overview and architecture (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `rg -n 'The boundary is the CLI' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints line 666.
- [x] T002 Confirm each named repo and its license through the GitHub API (`gh api repos/<owner>/<name>`). Verify: `gh api repos/useagenthq/useagent --jq .license.spdx_id` prints `AGPL-3.0`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Shallow-clone the 21 confirmed repos (`$C/<repo>-main/`). Verify: `git -C $C/herdr-main rev-parse HEAD` prints `e8d7d9705a7a2c89cef4dd42079379f05685af87`.
- [x] T004 Write the clone index (`$C/REFERENCE-REPOS.md`). Verify: `rg -c '^\| .* \| https://github.com/' $C/REFERENCE-REPOS.md` prints 21.
- [x] T005 Write the confirmation table and the claim checks (`$R`). Verify: `rg -n '^## 4. Write-up claims checked' $R` prints one line.
- [x] T006 Write the agent loop and UI/UX score tables with evidence (`$R`). Verify: `rg -n '^## (5|6)\.' $R` prints two lines.
- [x] T007 Write the ranked adoption lists and the misfit table (`$R`). Verify: `rg -n '^## (7|8|9)\.' $R` prints three lines.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Spot-check citation line numbers against the clones (`$R`). Verify: `rg -n 'Conversation revision' $C/OpenMatter-main/docs/TURN_TOOLS.md` prints line 113.
- [x] T009 Validate the 004 parent recursively (`specs/system-skilled-bots/004-continuous-improvement`). Verify: `validate.sh specs/system-skilled-bots/004-continuous-improvement --recursive --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the clone index counts 21 repos and the recursive strict validate passes
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Findings**: See `research/research.md`
<!-- /ANCHOR:cross-refs -->

---
