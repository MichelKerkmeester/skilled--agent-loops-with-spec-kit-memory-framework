---
title: "Tasks: Terminal app UI/UX testing scenarios and conversations for bots-ui"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "terminal uiux scenarios tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Terminal app UI/UX testing scenarios and conversations for bots-ui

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
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Merge `origin/system-skilled-bots` into the worktree and build the release binary (`.skilled/crates/bots-tui`). Verify: `bots-ui --version` prints `bots-ui 0.1.0 contract 1`.
- [x] T002 Write the inventory of the built screen (`scratch/uiux-inventory.md`). Verify: `rg -c 'pending' scratch/uiux-inventory.md` prints a count above 20.
- [x] T003 Write the shared worker guide (`scratch/worker-guide.md`). Verify: `rg -n 'world block' scratch/worker-guide.md` prints a line.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Add six fixture transcripts and their README (`.skilled/crates/bots-tui/tests/fixtures/conversations/`). Verify: the shape script prints `OK` for all six.
- [x] T005 Add BOT-059 to BOT-076 (`manual-testing-playbook/terminal-screen/`). Verify: the playbook validator prints `violations=0`.
- [x] T006 Add BOT-077 to BOT-086, the chat conversations (`manual-testing-playbook/conversations/`). Verify: the playbook validator prints `violations=0`.
- [x] T007 Add BOT-087 and BOT-088, the live bot conversations, and run one live smoke on a scratch state root. Verify: the smoke exits 0 and its record names `llmgateway/glm-5.3-flash`.
- [x] T008 Amend the forward-looking counts of 020.006, 020.007 and 020.011 to 88 with Q130. Verify: `rg -n 'scenarios=58' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/0{06,07,11}-*` prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Drive a sample of scenarios in a tmux pty and correct every claim the screen contradicts. Verify: `implementation-summary.md` lists the sample and the four corrections.
- [x] T010 Run the playbook validator with every file registered. Verify: it prints `PASS` with `scenarios=88` and `violations=0`.
- [x] T011 Run `validate.sh --strict` on this folder and its parent. Verify: each prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---



