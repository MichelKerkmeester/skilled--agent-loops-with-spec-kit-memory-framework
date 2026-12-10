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

- [x] T001 Confirm the baseline hook test before any edit (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: 30 passed, 0 failed` and exits 0. Evidence: it printed `post-commit-leg: 30 passed, 0 failed` and exited 0.
- [x] T002 Confirm the current silence with the probe (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh`). Verify: `bash specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh` prints `cli exit=4` and `hook stderr lines=0`. Evidence: it printed `cli exit=4`, `hook commit exit=0` and `hook stderr lines=0`.
- [x] T003 [P] Re-open the cited hook lines (`.skilled/scripts/git-hooks/post-commit`). Verify: `sed -n '133p;136p;153p;155p' .skilled/scripts/git-hooks/post-commit` prints the "Every failure is swallowed" comment, the `SKILLED_BOT_RUN_ID` test, the `enqueue --git-commit` call and `} || true`. Evidence: all four lines printed as cited.
- [x] T004 [P] Re-open the two doc lines (`.skilled/skills/system-skilled-bots/USER-GUIDE.md` and `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `rg -n 'The hook prints nothing' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints `2179:` and `rg -n 'Every failure is swallowed' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints `777:`. Evidence: both printed their line numbers.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T005 Replace the enqueue call in the bots block with a capture of its status and stderr, and print one `bots:` stderr line on a non-zero status (`.skilled/scripts/git-hooks/post-commit`, the block at lines 152 to 155). Verify: `rg -c 'enqueue refused for this commit' .skilled/scripts/git-hooks/post-commit` prints 1, and `bash -n .skilled/scripts/git-hooks/post-commit` exits 0. Evidence: `rg -c` printed 1 and `bash -n` exited 0.
- [x] T006 Rewrite comment line 133 in place, so lines 120 to 136 keep their numbers (`.skilled/scripts/git-hooks/post-commit`). Verify: `rg -c 'Every failure is swallowed' .skilled/scripts/git-hooks/post-commit` prints 0, and `sed -n '136p' .skilled/scripts/git-hooks/post-commit` prints the `SKILLED_BOT_RUN_ID` test. Evidence: `rg -c` found no match and line 136 still held the test.
- [x] T007 [P] Add the section 1 check "a commit that queues prints nothing on stderr" after the first queued commit (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Verify: `rg -c 'prints nothing on stderr' .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints 2, the existing no-config row and the new row. Evidence: `rg -c` printed 2.
- [x] T008 Add section 9b after section 9: a refused enqueue exits 0, prints exactly one `bots:` line on stderr, and that line names `SYSTEM_BOTS_ENQUEUE_DISABLED=1` (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Run it after T005. Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh | rg -c '^PASS: (a refused enqueue|the refused enqueue line)'` prints 3. Evidence: it printed 3 and all three checks printed PASS.
- [x] T009 [P] Replace the sentence "The hook prints nothing" at line 2179 with the new refusal wording (`.skilled/skills/system-skilled-bots/USER-GUIDE.md`). Verify: `rg -c 'The hook prints nothing' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 0, and `rg -c 'SYSTEM_BOTS_ENQUEUE_DISABLED' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1 or more. Evidence: the first found no match and the second printed 1.
- [x] T010 [P] Replace "Every failure is swallowed" in the row at line 777, and update its `post-commit:153` evidence to the new call line number (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `rg -c 'Every failure is swallowed' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints 0, and `rg -o 'post-commit:[0-9]+' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` lists `post-commit:136` and the line that `rg -n 'enqueue --git-commit' .skilled/scripts/git-hooks/post-commit` prints. Evidence: no match remained and the citations were 120, 136 and 157.
- [x] T011 [P] Replace "Every failure in the leg is swallowed, and the hook always exits 0" at line 26 with a sentence that says a refused enqueue prints one `bots:` line on stderr and the hook always exits 0 (`.skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md`). Verify: `rg -c 'Every failure in the leg is swallowed' .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md` prints 0, and `rg -c 'refused enqueue prints one' .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md` prints 1. Evidence: the first found no match and the second printed 1.
- [x] T012 [P] Replace "Every failure in the leg is swallowed, so it never fails a commit" in the `post-commit` row at line 115 with a sentence that says a refused enqueue prints one `bots:` line on stderr, and the leg never fails a commit (`.skilled/scripts/git-hooks/README.md`). Verify: `rg -c 'Every failure in the leg is swallowed' .skilled/scripts/git-hooks/README.md` prints 0, and `rg -c 'refused enqueue prints one' .skilled/scripts/git-hooks/README.md` prints 1. Evidence: the first found no match and the second printed 1.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T013 Run the full hook test (`.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh`). Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: 34 passed, 0 failed`, and the exit status is 0. Evidence: it printed `post-commit-leg: 34 passed, 0 failed` and exited 0.
- [x] T014 Rerun the probe after the change (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh`). Verify: `bash specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh` prints `hook commit exit=0` and `hook stderr lines=1`, and the one stderr line names `identity-unknown` and `SYSTEM_BOTS_ENQUEUE_DISABLED=1`. Evidence: it printed `hook commit exit=0` and `hook stderr lines=1`, and the line named exit 4, `identity-unknown` and the switch.
- [x] T015 Confirm the seen marker and the CLI are unchanged (`.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` and `.skilled/bin/bots.cjs`). Verify: `git diff HEAD --stat -- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts .skilled/bin/bots.cjs` prints nothing. Evidence: it printed nothing when this phase ran it, and a rerun after a concurrent worker in another phase edited `.skilled/bin/bots.cjs` showed that worker's chat send changes. This phase changed neither file.
- [x] T016 Confirm the change set touches only the six named paths (`.skilled/scripts/git-hooks/post-commit`, `post-commit-leg.test.sh`, `USER-GUIDE.md`, `ARCHITECTURE.md`, `feature-catalog/requests/commit-triggered-requests.md` and `.skilled/scripts/git-hooks/README.md`). Verify: `git status --short -- .skilled/scripts/git-hooks .skilled/skills/system-skilled-bots` lists exactly those six paths. Evidence: it listed the six paths plus files a concurrent worker in other phases was editing in the same worktree, among them `runtime/lib/delivery.ts`, `runtime/lib/runner.ts`, `runtime/lib/status.ts`, several runtime tests and `.skilled/bin/bots.cjs`. This phase touched none of them.
- [x] T017 Record the outcome in the implementation summary (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/implementation-summary.md`), replacing each "Planned: not changed" row with its real action. Verify: `rg -c 'Planned: not changed' specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/implementation-summary.md` prints 0, and the token count in T018 finds no unfilled token. Evidence: `rg -c` found no match and the placeholder check passed.
- [x] T018 Validate the packet (`specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace --strict` prints `RESULT: PASSED`. Evidence: it printed `RESULT: PASSED` with 0 errors and 0 warnings.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the probe prints `hook stderr lines=1` and the hook test prints `post-commit-leg: 34 passed, 0 failed`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Research**: `../research/combined-synthesis.md`, section 3 item C5 and section 4 change set E
<!-- /ANCHOR:cross-refs -->

---
