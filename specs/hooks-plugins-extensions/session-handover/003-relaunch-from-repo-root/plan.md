---
title: "Implementation Plan: Relaunch from repo root and subfolder-safe Claude hook guard"
description: "Plan for resolving the git top level in the relaunch wrapper and for a subfolder-safe Claude hook guard. Two regression suites and a registry sync prove both changes."
trigger_phrases:
  - "relaunch from repo root plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Relaunch from repo root and subfolder-safe Claude hook guard

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Bash and Node.js (CommonJS) |
| **Framework** | None |
| **Storage** | None (the relaunch record is a JSON file in the runtime state folder) |
| **Testing** | node:test and Vitest |

### Overview
Three small changes fix one symptom chain. The `skilled-loop` wrapper keeps a recorded cwd that holds its own tree and otherwise starts the receiver at the top level of the start checkout or of the cwd's own checkout. The hook registry renderer gives the Claude guard a second test at the git top level and exports `CLAUDE_PROJECT_DIR` there, so scripts that read the variable see the root. Regression suites prove each change and the registry sync rewrites the settings files.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `node --test .skilled/hooks/session-handover/tests/*.test.cjs` and `npx vitest run --config ../../vitest.config.ts --project cli tests/hook-registration-sync.vitest.ts` both pass, and `validate.sh --strict` prints RESULT: PASSED.
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Fall back to top level.

### Key Components
- **`.skilled/bin/skilled-loop`**: the one wrapper every runtime relaunches through. It keeps a recorded cwd that holds `.skilled/hooks`. Otherwise it starts at the git top level of the folder the loop started in when the cwd lies inside it, then at `git -C "$relaunch_cwd" rev-parse --show-toplevel`, and in the recorded cwd when the lookup prints nothing.
- **`sync-hook-registrations.cjs` `renderProjectDirCommand`**: renders each Claude command with the guard `{ [ -e .skilled/hooks ] || { cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)" && [ -e .skilled/hooks ] && export CLAUDE_PROJECT_DIR="$PWD"; } || exit 0; }`.

### Data Flow
The sender records its live cwd in the relaunch record. The wrapper reads it after the runtime exits, resolves the top level and starts the receiver there. Claude passes the receiver's folder as `CLAUDE_PROJECT_DIR` to each hook command, whose guard runs the hook at the root it finds and, when it had to move, hands the script that root in the same variable.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
Setup captures the baseline suites. Implementation changes the wrapper, the renderer, the two test files and three docs. Verification runs the suites, the registry and user-hook checks and the jq proof.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

Run `node --test .skilled/hooks/session-handover/tests/*.test.cjs` (baseline 1079 of 1079 pass) and the hook registration Vitest file (baseline 10 of 10). Each new case must fail before its code change and pass after it.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

`git` and `jq` on the PATH. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

Trigger: a hook stops running at the repository root or a relaunch lands in the wrong folder. Revert the one commit, run `node .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs` and `node .skilled/bin/sync-claude-user-hooks.mjs` to restore both settings files.
<!-- /ANCHOR:rollback -->

---

