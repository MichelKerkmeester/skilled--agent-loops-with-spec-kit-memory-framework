---
title: "Implementation Plan: Research five proposed fixes for deep-review loops that run many rounds without converging"
description: "Run the /deep:research workflow for 5 iterations on cli-codex with gpt-6-luna at max effort and fast tier, and let its synthesis step write research/research.md with a verdict per fix."
trigger_phrases:
  - "bounded re review loops plan"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Research five proposed fixes for deep-review loops that run many rounds without converging

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js deep-loop runtime scripts and Markdown packet docs |
| **Framework** | The `/deep:research` workflow in `.skilled/commands/deep/assets/deep-research.yaml` |
| **Storage** | The `research/` folder of this packet: JSONL state log, iteration files and deltas |
| **Testing** | `validate.sh --strict` on this packet and the workflow's `verify-iteration.cjs` gate per iteration |

### Overview
No source file changes. The workflow dispatches one cli-codex iteration at a time into this packet's `research/` folder. Its synthesis step writes `research/research.md`, and strict validation of the packet proves the docs hold together.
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
- [x] `validate.sh specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops --strict` prints `RESULT: PASSED`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Iterative research loop with externalized state.

### Key Components
- **`deep-research.yaml`**: owns setup, dispatch, convergence, synthesis and the continuity save.
- **`dispatch-iteration.cjs --executor cli-codex`**: runs each iteration through `codex exec` and writes the dispatch receipts.

### Data Flow
Each iteration reads the evidence and writes `research/iterations/iteration-NNN.md`, a delta file and a state record through the append gateway. The reducer refreshes the strategy and registry between iterations, and synthesis compiles every iteration into `research/research.md`.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Setup scaffolds the packet and checks the Codex login. Implementation runs the `/deep:research:auto` workflow for 5 iterations. Verification reads `research/research.md` and runs strict validation. The ordered work is in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

`bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops --strict` must print `RESULT: PASSED`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

`codex` (codex-cli 0.174.0, logged in with ChatGPT) and `node`. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

Trigger: the research output is unusable. Remove the packet folder; nothing outside it except the parent's `children_ids` entry was written.
<!-- /ANCHOR:rollback -->

---
