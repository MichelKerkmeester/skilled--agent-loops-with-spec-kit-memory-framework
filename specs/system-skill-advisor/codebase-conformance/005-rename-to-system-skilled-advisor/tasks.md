---
title: "Tasks: Rename system-skill-advisor to system-skilled-advisor"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "rename to system skilled advisor tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Rename system-skill-advisor to system-skilled-advisor

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

T001 to T010 are the research run and are done. T011 to T020 are the rename program: each one closes a decision or a phase child. The ordered work of a phase lives in that child's own `tasks.md`. `V` below is `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh` and `PKT` is this folder's path from the repository root.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Scaffold this packet (`spec.md`). Verify: `ls spec.md plan.md tasks.md` lists all three.
- [x] T002 Initialize the research state (`research/deep-research-config.json`). Verify: `ls research/deep-research-state.jsonl` prints the path.
- [x] T003 Confirm the executor is present (`codex`). Verify: `codex --version` prints `codex-cli 0.170.0`.
- [x] T011 Plan the rename as five phase children with a scope list each (`plan.md`). Verify: `ls -d 00?-*/ | wc -l` prints 5.
- [x] T012 Record the operator's answer to D-001, keep or rename the protocol identifiers (`decision-record.md`). Verify: `rg -c '^\| D-001 \| Open' decision-record.md` prints nothing and exits 1.
- [ ] T013 Record the operator's answer to D-002, worktree or current branch (`decision-record.md`). Verify: `rg -c '^\| D-002 \| Open' decision-record.md` prints nothing and exits 1.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T004 Run iterations 1-3 on machine-read hits outside the skill folder (`research/iterations/`). Verify: `ls research/iterations | wc -l` prints at least 3.
- [x] T005 Run iterations 4-7 on identity surfaces, mirrors and the skill folder itself (`research/iterations/`). Verify: `ls research/iterations | wc -l` prints at least 7.
- [x] T006 Run iterations 8-10 on frozen history, cutover order and rollback (`research/iterations/`). Verify: `ls research/iterations | wc -l` prints 10.
- [x] T007 Synthesize the inventory (`research/research.md`). Verify: `ls research/research.md research/resource-map.md` lists both.
- [ ] T014 Build phase 001, the folder move and identity (`001-skill-folder-move-and-identity/tasks.md`). Verify: `rg -c '^- \[ \] T[0-9]' 001-skill-folder-move-and-identity/tasks.md` prints nothing and exits 1.
- [ ] T015 Build phase 002, the outside path consumers (`002-outside-path-consumers/tasks.md`). Verify: `rg -c '^- \[ \] T[0-9]' 002-outside-path-consumers/tasks.md` prints nothing and exits 1.
- [ ] T016 Build phase 003, the prose path citations (`003-prose-path-citations/tasks.md`). Verify: `rg -c '^- \[ \] T[0-9]' 003-prose-path-citations/tasks.md` prints nothing and exits 1.
- [ ] T017 Build phase 004, the rebuilds and the runtime verification (`004-rebuilds-and-runtime-verification/tasks.md`). Verify: `rg -c '^- \[ \] T[0-9]' 004-rebuilds-and-runtime-verification/tasks.md` prints nothing and exits 1.
- [ ] T018 Build phase 005, the redirect row and the Barter overlay (`005-barter-overlay-and-cite-redirect/tasks.md`). Verify: `rg -c '^- \[ \] T[0-9]' 005-barter-overlay-and-cite-redirect/tasks.md` prints nothing and exits 1.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T008 Check the inventory against `git grep` (`research/research.md`). Verify: its non-history file count matches `git grep -l` with the history paths excluded.
- [x] T009 Check every row carries a class (`research/research.md`). Verify: no inventory row lacks a class.
- [x] T010 Validate the packet (`spec.md`). Verify: `validate.sh --strict` prints `RESULT: PASSED`.
- [ ] T019 Mark the five phases `complete` in the phase map once each child closes (`spec.md`). Verify: `rg -c '\| complete \|$' spec.md` prints 5.
- [ ] T020 Validate the parent and every child after phase 005 (`spec.md`). Verify: `$V $PKT --strict --quiet` prints six lines and each starts with `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decisions**: See `decision-record.md`, open decisions D-001 and D-002
- **Phase children**: See `001-skill-folder-move-and-identity/` to `005-barter-overlay-and-cite-redirect/`
<!-- /ANCHOR:cross-refs -->

---



