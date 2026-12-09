---
title: "Implementation Plan: Phase 7: agents-md-link-target"
description: "Change the symbolic-link branch of the runtime-copy verdict in agents-md-check.cjs to compare resolved paths instead of the link's file name, and prove it with two failing-first cases."
trigger_phrases:
  - "agents md link target plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 7: agents-md-link-target

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | JavaScript, CommonJS, Node |
| **Framework** | None |
| **Storage** | None |
| **Testing** | `node --test` |

### Overview
One branch of `copyVerdict` in `agents-md-check.cjs` changes. It resolves the link and the root document with `fs.realpathSync` and passes only when both land on the same file. Two new cases in `agents-md-check.test.cjs` prove the link into another repository and the dangling link are findings.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `node --test agents-md-check.test.cjs` prints `tests 46`, `pass 46`, `fail 0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Single verdict branch.

### Key Components
- **`copyVerdict` in `agents-md-check.cjs`**: decides the A10 state of each runtime copy. Only its symbolic-link branch changes.

### Data Flow
The checker reads each runtime copy path, finds a link, resolves it and the root document, and returns `PASS` when the two resolved paths are equal, `broken symlink` when the link does not resolve, and `symlink elsewhere` otherwise.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Setup records the 44-test baseline and the scratch verdicts. Implementation adds the two cases, sees them fail, then changes the link branch of `agents-md-check.cjs`. Verification reruns the suite and the scratch repositories. `tasks.md` owns the ordered work.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

`node --test agents-md-check.test.cjs` from `.skilled/commands/doctor/scripts/tests/` prints `tests 46`, `pass 46`, `fail 0`. The whole doctor suite, `node --test *.test.cjs` in the same folder, keeps its baseline counts.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

Node's built-in `fs` and `path`. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

Trigger: a consumer whose link does resolve to its root document is reported as a finding. Revert the two changed files with `git checkout -- <file>` before commit, or revert the commit after.
<!-- /ANCHOR:rollback -->

---

