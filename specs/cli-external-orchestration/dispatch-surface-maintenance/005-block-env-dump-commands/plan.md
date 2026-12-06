---
title: "Implementation Plan: Block shell commands that print a process environment, so an agent can never put an API key in a transcript"
description: "Add one environment dump rule to the dispatch engine that every runtime Bash preflight already runs, cover Pi's early return, and move the cli-pi key docs to the Keychain form."
trigger_phrases:
  - "block env dump commands plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Block shell commands that print a process environment, so an agent can never put an API key in a transcript

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node ESM (`.mjs`) for the rule and its tests, TypeScript for the Pi adapter |
| **Framework** | None. The rule is dependency-free, like the rest of the dispatch engine |
| **Storage** | None |
| **Testing** | `node --test` for the rule and the Claude adapter run, vitest for the Pi adapter |

### Overview
The dispatch engine's `evaluateDispatch` already runs in every runtime's Bash preflight, and each adapter already denies on a `block` violation. The change adds one verdict to it, from a new `process-env-dump.mjs`, so the Claude, Codex, Devin, DSH, OpenCode and Vibe adapters enforce the rule with no change of their own, and Cursor does through Claude's. Only Pi returns before `evaluateDispatch` on a command with no dispatch, so it gets a three-line call to the same rule. The proof is a blocked and allowed matrix, one run of the Claude adapter and the suites that existed before.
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
- [x] `node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` prints `pass 7` and `fail 0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Shared core, thin adapters. The choice of home is the decision this packet records.

### Key Components
- **`lib/process-env-dump.mjs`**: reads a command and names the form that would print an environment. A new file, because the dotenv guard's tokenizer cannot be imported from there (that guard refuses an agent's edits to its own folder) and the dispatch engine's own helpers split neither commands nor substitutions.
- **`evaluateDispatch` in `lib/dispatch-rule-checks.mjs`**: appends the verdict as the pseudo-skill `env-dump-guard`. Extending the engine beats a separate guard, because a separate guard would need its own registration for Claude, Codex, Cursor, Devin, OpenCode, Pi, DSH and Vibe, and the engine's adapters already deny on `block`.
- **The Pi adapter**: its `tool_call` handler returns before `evaluateDispatch` when the command holds no dispatch, so it calls `evaluateProcessEnvDump` there.

### Data Flow
Bash call, then the runtime's preflight adapter, then `evaluateDispatch(command, skillsRoot)`. It grades each dispatch against its skill's `hard-rules.json`, then appends the environment verdict. The adapter turns a `block` violation into its runtime's deny.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state. Setup reads the dispatch engine, the adapters and the cli-pi docs, finds how pi is spawned and counts the existing suites. Implementation adds the rule, wires the engine and Pi, writes the tests and updates the docs. Verification reruns every suite, the quality gate and `validate.sh`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

`node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` prints `pass 7`. Commands in the tests are literal strings judged by the rule or sent to an adapter as a payload, and none is run. The rule is never tested by listing a real process environment.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

`node` and `vitest`, both already in the repository. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

Trigger: the rule refuses an ordinary command and the fix is not quick. The quick stop is `SYSTEM_DISPATCH_GUARD_DISABLED=1`, which also stops the dispatch rules. The full undo is reverting the one commit that carries these files. Until then the change is a working-tree edit to tracked files plus new files, so `git diff` shows all of it.
<!-- /ANCHOR:rollback -->

---
