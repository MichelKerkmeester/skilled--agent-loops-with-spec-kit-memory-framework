---
title: "Implementation Plan: Phase 8: teachings-build"
description: "Build the five adopt-now teachings one item at a time with DeepSeek V4.1 Flash max workers. The orchestrator reads each diff and reruns every gate before the next item starts."
trigger_phrases:
  - "teachings build plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 8: teachings-build

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js (CommonJS), Markdown, YAML |
| **Framework** | None |
| **Storage** | `loop-state.jsonl` rows, unchanged in shape |
| **Testing** | `node --test`, loop-mode playbook scripts, `parent-skill-check.cjs` |

### Overview
Build the five adopt-now teachings one item at a time with DeepSeek V4.1 Flash max workers. The orchestrator reads each diff and reruns every gate before the next item starts. Each item is proved by the grep and test commands in the 007 build sheet.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [x] Problem statement clear and scope documented (spec.md sections 2 and 3)
- [x] Success criteria measurable (each REQ names its proof command)
- [x] Dependencies identified (worker route and fallback in spec.md section 6)

### Definition of Done
- [x] All acceptance criteria met
- [x] `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` prints fail 0, and the goal-lint suite, `parent-skill-check.cjs` and the four playbook scripts exit 0
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Serial edit-and-verify. No new component.

### Key Components
- **`loop-contract.md`**: the rules a loop author follows (verify rule, shape rule, child loops).
- **`deep-loop.yaml`**: the `/deep:loop` workflow that drafts packets and records rows (verify drafting, counts).
- **`loop.cjs`**: the runner that checks packets and records rows (shape rule, flag list).

### Data Flow
The workflow drafts `goal.md` and `loop.md` per the contract, `loop.cjs check` validates them, and `loop.cjs record` appends rows the workflow reads back through `next` and `status`. No data shape changes, except that rows no longer carry `diff_read`.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

After each item: the runner suite, the goal-lint suite, `parent-skill-check.cjs` and the fenced bash blocks of the four `manual-testing-playbook/loop-mode/` scenarios, all exit 0, plus the item's own proof commands.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

`opencode` with the opencode-go provider, and `vibe` as the fallback. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

Trigger: a gate fails and three worker fixes do not clear it. The files are untracked in the worktree, so revert by restoring the pre-item copy saved under `scratch/workers/` before each item.
<!-- /ANCHOR:rollback -->

---

