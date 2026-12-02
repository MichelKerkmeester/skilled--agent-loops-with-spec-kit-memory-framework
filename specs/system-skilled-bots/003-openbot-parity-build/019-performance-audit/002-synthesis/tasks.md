---
title: "Tasks: Phase 19.2: synthesis"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "performance synthesis tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 19.2: synthesis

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

Every command runs from the repository root. Export the variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/019-performance-audit; C1=$N/001-measure-and-audit; C=$N/002-synthesis; R=$C/research; H=$C1/scratch/harness; L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `C1` is child 001, `C` this phase's folder, `R` its research folder, `H` 001's harness and `L` the suite lock.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm 001 has closed (`$C1/acceptance-criteria.md`). Verify: `node -e "const d='./$C1/research/';console.log(require(d+'findings-registry.json').metrics.iterationsCompleted,require(d+'lineages/fable/findings-registry.json').metrics.iterationsCompleted)"` prints `13 1`, and `rg -c '\| Unmet \|' $C1/acceptance-criteria.md` prints nothing. If either fails, stop.
- [x] T002 [P] Probe the two dispatches (`plan.md` section 3). Verify: from the top orchestrator's Claude Code session, an Agent dispatch with `subagent_type: opus-medium` and `effort: medium` and the prompt `Reply with OK` returns `OK`, and an Agent dispatch with `model: fable` and `effort: medium` and the same prompt returns `OK`. If either fails, stop. The earlier Fable high and Fable medium probes answered `OK` from a coordinator session. The Opus medium probe answered `OK` from a coordinator session on 2026-12-02.
- [x] T003 [P] Confirm the record starts fresh (`$R`). Verify: `ls $R` exits 1.
- [x] T004 Confirm the head holds every 018 code unit and record it (`implementation-summary.md`). Under `### Probes` add a `Head` row with `git rev-parse --short=11 HEAD` and one row per unit, `018.012`, `018.013`, `018.014`, `018.019` and `018.009 follow-up`, each with its 11-character merge sha. Until all five have merged, hold here: no re-measure runs. Verify: `for u in 012-channel-messages 013-grants-and-skills 014-trigger-extensions 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, and `git merge-base --is-ancestor "$(rg -o -r '$1' '^\| 018.009 follow-up \| ([0-9a-f]{11}) \|' $C/implementation-summary.md)" HEAD` exits 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Re-measure

- [x] T005 Re-measure every case of 001's baseline at three runs (`$C/scratch/remeasure.jsonl`): for each case id in `$C1/scratch/baseline.md`, run `node $H/measure.mjs --case <id> --runs 3 --out $C/scratch --name remeasure`, with every case through the suite lock that `measure.mjs` takes around each run itself as `$C1/plan.md` section 3 says, so no outer `bash $L` wraps it. Verify: `ls $C/scratch/remeasure.jsonl` exits 0.
- [x] T006 Render the re-measure (`$C/scratch/remeasure.md`) with `node $H/measure.mjs --report --out $C/scratch --name remeasure`. Verify: `diff <(rg -o '^\| [a-z0-9-]+ \|' $C1/scratch/baseline.md | sort -u) <(rg -o '^\| [a-z0-9-]+ \|' $C/scratch/remeasure.md | sort -u)` prints nothing, and `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|' $C/scratch/remeasure.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|([^|]+\|){3} ([3-9]|[1-9][0-9]+) \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $C/scratch/remeasure.md`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Synthesis and Review

- [x] T007 Dispatch the synthesis (`$R/research.md`) as `plan.md` section 3 Synthesis brief says, a Claude agent with `subagent_type: opus-medium` and `effort: medium`. Under `## How It Was Delivered` in `implementation-summary.md`, add a `### Dispatches` table with the header `| Step | Agent | Model | Effort | Returned |` and a `synthesis` row naming `opus-medium`, `opus` and `medium`. Verify: `ls $R/research.md` exits 0, and `rg -c '^\| synthesis \| [^|]+ \| opus \| medium \|' $C/implementation-summary.md` prints `1`.
- [x] T008 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| PF-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\| PF-[0-9]{2} \|' $R/research.md`, and `rg -c '^\| PF-[0-9]{2} \|[^|]+\| (runtime|jobs|screen|suites) \| [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){4}[^|]*remeasure' $R/research.md` each print the row count.
- [x] T009 [P] Check the exclusions (`$R/research.md`). Verify: `rg -c --include-zero -i '^\| PF-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' $R/research.md` prints `0`.
- [x] T010 Dispatch the fresh Fable 5.2 medium review (`$R/peer-review.md`) as `plan.md` section 3 Review brief says, a Claude agent with `model: fable` and `effort: medium`, and add the `review` row to `### Dispatches`, naming `fable-medium`, `fable` and `medium`. Verify: `rg -c -e '^Verdict: PASS$' -e '^Verdict: REVISE$' $R/peer-review.md` prints `1`, `rg -c '^\| review \| (opus-high \| opus \| high|fable-medium \| fable \| medium) \|' $C/implementation-summary.md` prints `1`, and on `Verdict: PASS`, `rg -c '^Final verdict: PASS$' $R/peer-review.md` prints `1`.
- [x] T011 On `Verdict: REVISE` only, run one revision pass by an Opus 5.5 medium agent (`subagent_type: opus-medium` and `effort: medium`) and one re-check by a fresh Fable 5.2 medium agent (`$R/research.md`, `$R/peer-review.md`), and add the `revision` and `re-check` rows to `### Dispatches`. No second revision runs without the operator. Verify: `rg -c '^Final verdict: PASS$' $R/peer-review.md` prints `1` and `rg -c '^Final verdict: ' $R/peer-review.md` prints `1`. A `Final verdict: FAIL` holds this phase for the operator.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Approval and Close

- [x] T012 Ask the operator through AskUserQuestion which `PF-` rows 003 builds, record the question, options and answer verbatim as the next free Q id in `$P/decision-record.md` in the shape of Q050 to Q054, and append `## Operator approval` to `$R/research.md` with the line `Approved rows: ` followed by the approved ids comma separated, or `Approved rows: none`, and the line `Decision: ` followed by that Q id. Verify: `rg -c -e '^Approved rows: (none|PF-[0-9]{2}(, PF-[0-9]{2})*)$' -e '^Decision: Q[0-9]{3}$' $R/research.md` prints `2`, and `rg -c "^\| $(rg -o -r '$1' '^Decision: (Q[0-9]{3})$' $R/research.md) \|" $P/decision-record.md` prints `1`.
- [x] T013 [P] Check nothing was written outside this folder (`$C/`). Verify: `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/decision-record[.]md$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/(graph-metadata|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`.
- [x] T014 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, name the top three rows by id in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `$C/scratch/remeasure.md` holds every baseline case, `$R/peer-review.md` ends `Final verdict: PASS` and `$R/research.md` holds the approval lines
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
- **Parent decision**: Q054 in `../../decision-record.md`, Q066 for the reviewer and ADR-002 in `decision-record.md` for the writer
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

- [x] CHK-001 [P0] T001 printed `13 1` and 001's acceptance file holds no `Unmet` row
- [x] CHK-002 [P0] T004's checks passed before the re-measure
- [x] CHK-003 [P1] T002's two probes passed
- [x] CHK-004 [P1] T003's `ls $R` exited 1 (observed on 2026-12-02)
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] The phase writes no product file: T013 prints `0`
- [x] CHK-011 [P1] Every `[SOURCE: path:line]` tag in `$R/research.md` resolves in T014's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every acceptance row reads `Met`
- [x] CHK-021 [P0] T006's `diff` prints nothing and its two counts are equal
- [x] CHK-022 [P0] T007 and T010 each found their Dispatches row
- [x] CHK-023 [P0] T011 printed `1` for both verdict commands
- [x] CHK-024 [P1] T008's counts are equal
- [x] CHK-025 [P1] T009 printed `0`
- [x] CHK-026 [P0] T012 printed `2` and `1`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No key or token sits in `$C`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $C` prints nothing (Observed 2026-12-02: the only match is this line's own pattern, and the same `rg` with `-g '!tasks.md'` prints nothing.)
- [x] CHK-031 [P1] The reviewer wrote only `$R/peer-review.md`
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `rg -c -e 'opus-medium' -e 'fable-medium' $C/implementation-summary.md $C/tasks.md` prints a count for each file
- [x] CHK-041 [P1] `implementation-summary.md` names the top three rows
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] The phase writes only inside `$C/` apart from the one decision-record entry and generated metadata
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep` and the re-measure files at the close
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | 9/9 |
| P1 Items | 10 | 10/10 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---
