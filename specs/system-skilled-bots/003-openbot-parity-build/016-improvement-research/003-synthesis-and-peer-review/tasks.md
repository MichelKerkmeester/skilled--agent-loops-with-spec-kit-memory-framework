---
title: "Tasks: Phase 16.3: synthesis-and-peer-review"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "synthesis and peer review tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16.3: synthesis-and-peer-review

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: the command prints the expected output`

Every command runs from the repository root. Export the three variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/003-synthesis-and-peer-review; R=$C/research`. `P` is the build parent, `C` is this phase's folder and `R` is this phase's research folder.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm both research children have closed (`$P/016-improvement-research/001-app-and-logic-improvements/acceptance-criteria.md` and `$P/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md`). Verify: `node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-app-and-logic-improvements/research'),g('001-app-and-logic-improvements/research/lineages/fable'),g('002-workflow-triggers-and-authoring/research'),g('002-workflow-triggers-and-authoring/research/lineages/fable'))"` prints `15 5 20 5`, and `rg -c '\| Unmet \|' $P/016-improvement-research/001-app-and-logic-improvements/acceptance-criteria.md $P/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md` prints nothing. If either fails, stop: the synthesis does not start.
- [ ] T002 [P] Probe the two dispatches (`plan.md` section 3). Verify: from the top orchestrator's Claude Code session, an Agent dispatch with `model: fable` and `effort: high` and the prompt `Reply with OK` returns `OK`, and `rg -c -e '^model: claude-opus-5-5$' -e '^effort: high$' ~/.claude/agents/opus-high.md` prints `2`. If either fails, stop: the synthesis does not start.
- [ ] T003 [P] Confirm the record starts fresh (`$R`). Verify: `ls $R` exits 1.
- [ ] T011 Commit children 001 and 002 before the synthesis starts (`../001-app-and-logic-improvements/`, `../002-workflow-triggers-and-authoring/`), so neither research run's output sits uncommitted when T009 lists the tree. T004 starts only after this. Verify: `git status --porcelain specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/00[12]-*` prints nothing.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Synthesis and Review

- [ ] T004 Dispatch the synthesis (`$R/research.md`). The top orchestrator dispatches a Claude agent with the Agent tool's own parameters `model: fable` and `effort: high`. It reads both children's `research/research.md`, `research/findings-registry.json` and `research/fanout-attribution.md`, opens lineage iteration files under `research/lineages/` only to check a claim, and writes only `$R/research.md`, with the sections `## Summary`, `## Recommendations`, `## Cross-run themes`, `## Where the runs disagree`, `## Ruled-out directions` and `## Sources`. Under `## How It Was Delivered` in `implementation-summary.md`, add a `### Dispatches` table with the header `| Step | Agent | Model | Effort | Returned |` and a `synthesis` row naming the agent, `fable` and `high` exactly as passed. Verify: `ls $R/research.md` exits 0, and `rg -c '^\| synthesis \| [^|]+ \| fable \| high \|' $C/implementation-summary.md` prints `1`.
- [ ] T005 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| (IO|WF)-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\| (IO|WF)-[0-9]{2} \|' $R/research.md`, `rg -c '^\| IO-[0-9]{2} \|' $R/research.md` and `rg -c '^\| WF-[0-9]{2} \|' $R/research.md` each print at least `1`, and `rg -c '^\| (IO|WF)-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md` prints the row count.
- [ ] T006 [P] Check the citations and the exclusions (`$R/research.md`). Verify: `rg -c -e '^\| (IO|WF)-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: [^|]+:[0-9]' -e '^\| (IO|WF)-[0-9]{2} \|([^|]+\|){4}[^|]*https?://' $R/research.md` prints the row count, `rg -c --include-zero -i '^\| (IO|WF)-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' $R/research.md` prints `0`, and `rg -c '001-app-and-logic-improvements/research/' $R/research.md` and `rg -c '002-workflow-triggers-and-authoring/research/' $R/research.md` each print at least `1`.
- [ ] T007 Dispatch the fresh `opus-high` review (`$R/peer-review.md`). The top orchestrator dispatches the user-level agent `~/.claude/agents/opus-high.md`, model `claude-opus-5-5` at effort `high`, with no prior context. It reads the synthesis and both children's `research.md`, checks that each row traces to a child row of the same id, that the ranking follows Value against Cost, that every plan seed names its scope, files and first check, that a sample of citations resolve, that no child row was dropped without a stated reason and that no row reopens D1 to D6 or lets a bot drive another bot. It is read-only on every file except its own record `$R/peer-review.md`, which holds a findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward and one line `Verdict: PASS` or `Verdict: REVISE`. On `Verdict: PASS`, end the record with the line `Final verdict: PASS`. On `Verdict: REVISE`, write no `Final verdict:` line; the re-check writes it. Add the `review` row to `### Dispatches` in `implementation-summary.md`, naming `opus-high`, `opus` and `high` exactly as passed. Verify: `rg -c -e '^Verdict: PASS$' -e '^Verdict: REVISE$' $R/peer-review.md` prints `1`, and `rg -c '^\| review \| opus-high \| opus \| high \|' $C/implementation-summary.md` prints `1`, and on `Verdict: PASS`, `rg -c '^Final verdict: PASS$' $R/peer-review.md` prints `1`.
- [ ] T008 On `Verdict: REVISE` only, run the revision pass and the re-check (`$R/research.md`, `$R/peer-review.md`). A fresh Fable high agent (`model: fable`, `effort: high`) answers each `PR-` finding in a `## Revision` section of `$R/research.md`, then a fresh `opus-high` agent appends the re-check and final verdict lines to `$R/peer-review.md`. Add the `revision` and `re-check` rows to `### Dispatches` when they ran. No second revision runs without the operator. Verify: `rg -c '^Final verdict: PASS$' $R/peer-review.md` prints `1` and `rg -c '^Final verdict: ' $R/peer-review.md` prints `1`. On `Verdict: PASS` the record already ends `Final verdict: PASS`, so this task verifies K5-003 alone. A `Final verdict: FAIL` holds this phase for the operator.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Close

- [ ] T009 [P] Check the phase wrote nothing outside this folder (`$C/`). Verify: `ls $R/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/(graph-metadata|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`. T011 committed children 001 and 002, so neither folder is allowed in this filter.
- [ ] T010 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, name the top three opportunities by id in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] `$R/research.md` holds one ranked table across both runs and `$R/peer-review.md` ends `Final verdict: PASS`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
- **Parent decision**: Q038 in `../../decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A P0 item blocks the close. A P1 item needs a recorded reason to stay open.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] T001 printed `15 5 20 5` and neither child's `acceptance-criteria.md` holds an `Unmet` row
- [ ] CHK-002 [P1] T002's two probes passed: the Agent dispatch returned `OK` and `rg -c -e '^model: claude-opus-5-5$' -e '^effort: high$' ~/.claude/agents/opus-high.md` printed `2`
- [ ] CHK-003 [P1] T003's `ls $R` exited 1, so the record starts fresh
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] The phase writes no code and nothing outside this folder: T009 prints `0`
- [ ] CHK-011 [P1] Every `[SOURCE: path:line]` tag in `$R/research.md` resolves, because the `SOURCE_TAGS` rule passes in T010's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every row in `acceptance-criteria.md` reads `Met`
- [ ] CHK-021 [P0] T005 printed `1` for the header row and equal row counts for the two table commands
- [ ] CHK-022 [P0] T004 and T007 each found their `### Dispatches` row, and K2-003 prints `2`
- [ ] CHK-023 [P0] T007 wrote `$R/peer-review.md` with one `Verdict:` line and T008 printed `1` for both K5-003 commands
- [ ] CHK-024 [P1] T006 printed the row count for the citations and `0` for the exclusions
- [ ] CHK-025 [P1] T006 printed at least `1` for each child's `research/` path
- [ ] CHK-026 [P1] The hand check of merged duplicates found every merged row keeping the higher-ranked id and naming the other id in its Evidence cell
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No key or token sits in `$R`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $R` prints nothing
- [ ] CHK-031 [P1] The reviewer wrote only `$R/peer-review.md`, so T009's `git status --porcelain` names no other file under `$C`
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] `implementation-summary.md` and `tasks.md` name the same two dispatches: `rg -c -e 'fable' -e 'opus-high' $C/implementation-summary.md $C/tasks.md` prints a count for each file
- [ ] CHK-041 [P1] `implementation-summary.md` names the top three opportunities by id
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The synthesis and the review write only inside `$C/` apart from generated metadata
- [ ] CHK-051 [P1] `scratch/` holds only `.gitkeep` at the close
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 7 | [ ]/7 |
| P1 Items | 11 | [ ]/11 |
| P2 Items | 0 | [ ]/0 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
