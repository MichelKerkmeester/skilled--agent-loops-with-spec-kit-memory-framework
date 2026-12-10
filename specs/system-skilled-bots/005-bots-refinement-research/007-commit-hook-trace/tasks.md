---
title: "Tasks: Phase 7: commit-hook-trace"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "commit hook trace tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 7: commit-hook-trace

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

Paths are relative to the repository root. The task list uses these files: the hook `.skilled/scripts/git-hooks/post-commit`, the hook test `.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` and the probe `specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh`. Each task writes its path out in full.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm the baseline hook test before any edit (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: 30 passed, 0 failed` and exits 0.
- [ ] T002 Confirm the current silence with the probe (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh`). Verify: `bash specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh` prints `cli exit=4` and `hook stderr lines=0`.
- [ ] T003 [P] Re-open the cited hook lines (`.skilled/scripts/git-hooks/post-commit`). Verify: `sed -n '133p;136p;153p;155p' .skilled/scripts/git-hooks/post-commit` prints the "Every failure is swallowed" comment, the `SKILLED_BOT_RUN_ID` test, the `enqueue --git-commit` call and `} || true`.
- [ ] T004 [P] Re-open the two doc lines (`.skilled/skills/system-skilled-bots/USER-GUIDE.md` and `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `rg -n 'The hook prints nothing' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints `2179:` and `rg -n 'Every failure is swallowed' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints `777:`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T005 Replace the enqueue call in the bots block with a capture of its status and stderr, and print one `bots:` stderr line on a non-zero status (`.skilled/scripts/git-hooks/post-commit`, the block at lines 152 to 155). Verify: `rg -c 'enqueue refused for this commit' .skilled/scripts/git-hooks/post-commit` prints 1, and `bash -n .skilled/scripts/git-hooks/post-commit` exits 0.
- [ ] T006 Rewrite comment line 133 in place, so lines 120 to 136 keep their numbers (`.skilled/scripts/git-hooks/post-commit`). Verify: `rg -c 'Every failure is swallowed' .skilled/scripts/git-hooks/post-commit` prints 0, and `sed -n '136p' .skilled/scripts/git-hooks/post-commit` prints the `SKILLED_BOT_RUN_ID` test.
- [ ] T007 [P] Add the section 1 check "a commit that queues prints nothing on stderr" after the first queued commit (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Verify: `rg -c 'prints nothing on stderr' .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints 2, the existing no-config row and the new row.
- [ ] T008 Add section 9b after section 9: a refused enqueue exits 0, prints exactly one `bots:` line on stderr, and that line names `SYSTEM_BOTS_ENQUEUE_DISABLED=1` (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Run it after T005. Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh | rg -c '^PASS: (a refused enqueue|the refused enqueue line)'` prints 3.
- [ ] T009 [P] Replace the sentence "The hook prints nothing" at line 2179 with the new refusal wording (`.skilled/skills/system-skilled-bots/USER-GUIDE.md`). Verify: `rg -c 'The hook prints nothing' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 0, and `rg -c 'SYSTEM_BOTS_ENQUEUE_DISABLED' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1 or more.
- [ ] T010 [P] Replace "Every failure is swallowed" in the row at line 777, and update its `post-commit:153` evidence to the new call line number (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `rg -c 'Every failure is swallowed' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints 0, and `rg -o 'post-commit:[0-9]+' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` lists `post-commit:136` and the line that `rg -n 'enqueue --git-commit' .skilled/scripts/git-hooks/post-commit` prints.
- [ ] T011 [P] Replace "Every failure in the leg is swallowed, and the hook always exits 0" at line 26 with a sentence that says a refused enqueue prints one `bots:` line on stderr and the hook always exits 0 (`.skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md`). Verify: `rg -c 'Every failure in the leg is swallowed' .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md` prints 0, and `rg -c 'refused enqueue prints one' .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md` prints 1.
- [ ] T012 [P] Replace "Every failure in the leg is swallowed, so it never fails a commit" in the `post-commit` row at line 115 with a sentence that says a refused enqueue prints one `bots:` line on stderr, and the leg never fails a commit (`.skilled/scripts/git-hooks/README.md`). Verify: `rg -c 'Every failure in the leg is swallowed' .skilled/scripts/git-hooks/README.md` prints 0, and `rg -c 'refused enqueue prints one' .skilled/scripts/git-hooks/README.md` prints 1.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T013 Run the full hook test (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: 34 passed, 0 failed`, and the exit status is 0.
- [ ] T014 Rerun the probe after the change (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh`). Verify: `bash specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh` prints `hook commit exit=0` and `hook stderr lines=1`, and the one stderr line names `identity-unknown` and `SYSTEM_BOTS_ENQUEUE_DISABLED=1`.
- [ ] T015 Confirm the seen marker and the CLI are unchanged (`.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` and `.skilled/bin/bots.cjs`). Verify: `git diff HEAD --stat -- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts .skilled/bin/bots.cjs` prints nothing.
- [ ] T016 Confirm the change set touches only the six named paths (`.skilled/scripts/git-hooks/post-commit`, `post-commit-leg.test.sh`, `USER-GUIDE.md`, `ARCHITECTURE.md`, `feature-catalog/requests/commit-triggered-requests.md` and `.skilled/scripts/git-hooks/README.md`). Verify: `git status --short -- .skilled/scripts/git-hooks .skilled/skills/system-skilled-bots` lists exactly those six paths.
- [ ] T017 Record the outcome in the implementation summary (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/implementation-summary.md`), replacing each "Planned: not changed" row with its real action. Verify: `rg -c 'Planned: not changed' specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/implementation-summary.md` prints 0, and the token count in T018 finds no unfilled token.
- [ ] T018 Validate the packet (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: the probe prints `hook stderr lines=1` and the hook test prints `post-commit-leg: 34 passed, 0 failed`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Research**: `../research/combined-synthesis.md`, section 3 item C5 and section 4 change set E
<!-- /ANCHOR:cross-refs -->

---
