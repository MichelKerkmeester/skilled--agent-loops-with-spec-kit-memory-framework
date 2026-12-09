---
title: "Feature Specification: Research five proposed fixes for deep-review loops that run many rounds without converging"
description: "A remediation review loop ran 25 rounds without reaching 0 P0 and 0 P1, and an audit proposed five fixes. This packet researches each fix for feasibility, design, touched files, risks and existing coverage before any of them is built."
trigger_phrases:
  - "bounded re review loops"
  - "research five proposed fixes for deep review loops"
  - "review until clean round cap"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Research five proposed fixes for deep-review loops that run many rounds without converging

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `system-skilled-bots` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
A goal criterion of the form "review again after each fix until a round reports 0 P0 and 0 P1" ran 25 deep-review rounds on one packet without converging, because nothing in the goal skill, the spec kit or the deep-loop system caps such a loop or detects a stall across rounds. An audit of that run proposed five fixes, and none of them has been checked against the code, the counterarguments or the parts of the deep-loop system that may already cover them.

### Purpose
Each of the five fixes gets a verdict of adopt, adapt or drop, with the files it would touch, its risks and a confidence level, so a later packet can build the ones that hold up.

### Research Context
The audit report is `/private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md`. The audited run lives in the `661-openbot-chat-ux-redesign` worktree under `specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/`. The research runs as a `/deep:research` loop of 5 iterations on the cli-codex executor, and `research/research.md` is its canonical output. Deep research is active for this topic, and `research/research.md` stays canonical for its findings.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Abridged from `research/research.md`, which stays the source of truth. All five fixes are adapt: Fix 1, a bounded re-review mode (0.84); Fix 2, a goal lint rule that must block and read the Decisions section (0.84); Fix 3, a round-1 describing-doc sweep plus excluding volatile round records rather than whole files (0.84); Fix 4, a runner reap gated on this run's own legal stop, synthesis and stable report (0.86); Fix 5, descriptive doc drift at P2 (0.83). The five fixes miss stable finding identity, archive retention, the workflow bypass and the missing child preamble on single-executor dispatch.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ ls <audited packet>/review-archive | wc -l
      24
$ grep -c '^#\+ Deep review round' <audited packet>/implementation-summary.md
24
$ node .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs <audited packet>/goal.md
criteria=7
rule4_violations=4
rule5_violations=0
errors=0
exit=0
```
The 24 archived rounds plus the live `review/` folder make the 25 rounds. The goal lint exits 0 on a goal whose criterion at line 63 has no round cap.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Research the bounded re-review mode for `/deep:review`: round cap, delta scope, prior P0 and P1 replay and a stall stop.
- Research the goal lint rule that refuses an uncapped "until 0 P1" criterion.
- Research the two scope rules: leave a round's own records out of the next round, and sweep every describing doc in round 1.
- Research the `fanout-run.cjs` reaping of a lineage that has written its report and logged its stop.
- Research the severity rule that keeps descriptive doc drift at P2.

### Out of Scope
- Building any of the five fixes - this packet decides which ones hold up; a later packet builds them.
- Closing AC-006 of the audited packet - that is the operator's decision in that packet.
- Pruning the audited packet's `review-archive/` - it lives in another worktree and is not this packet's to change.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/research/` | Create | The deep-research loop state, iterations and `research.md` synthesis |
| `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/*.md` | Create | The packet docs that frame and close the research |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The `/deep:research` workflow runs 5 iterations on cli-codex with `gpt-6-luna` at `max` effort and `fast` tier | `ls research/iterations/iteration-00*.md \| wc -l` prints 5, and the dispatch receipts name `cli-codex` and `gpt-6-luna` |
| REQ-002 | The workflow's synthesis step writes the research output | `research/research.md` exists and holds a verdict for each of the five fixes |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Each fix is tested against counterarguments and against existing deep-loop coverage | `research/research.md` names, per fix, the files it would touch, its risks and what already covers part of it |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: `research/research.md` gives each of the five fixes a verdict of adopt, adapt or drop with a confidence level.
- **SC-002**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Codex CLI with ChatGPT OAuth on the OpenAI provider | No iteration can run if Codex reports a quota or credit limit | Stop and report the limit; never switch the executor or the model |
| Risk | The audit's line numbers for `fanout-run.cjs` come from the other worktree, which has uncommitted edits | Iterations could cite lines that do not exist in this worktree | Each iteration checks a cited line in the worktree it names before relying on it |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- Which of the five fixes should a later packet build first, and in which order?
- Deep-research topic: for each of the five fixes the review-loop audit proposed (a bounded re-review mode, a goal lint rule, two scope rules, a runner reap in `fanout-run.cjs` and a doc-drift severity rule), is it feasible, how is it designed, which files change, what are its risks, and what already covers it?
<!-- /ANCHOR:questions -->

---
