---
title: "Implementation Plan: Phase 19.2: synthesis"
description: "Re-measures every baseline case on the head 003 builds from, has an Opus 5.5 medium agent rank 001's PF rows on those numbers, has a fresh Fable 5.2 medium agent review the ranking with at most one revision pass, and records the rows the operator approves. Nothing in the product changes."
trigger_phrases:
  - "performance synthesis plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 19.2: synthesis

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | 001's Node harness, Markdown research docs and JSON registries |
| **Framework** | The Agent tool's own dispatch parameters, `subagent_type: opus-medium` at `effort: medium` for the synthesis and `model: fable` at `effort: medium` for the review |
| **Storage** | `scratch/` for the re-measure, `research/` for the synthesis, the review and the approval lines |
| **Testing** | `validate.sh --strict`, `rg -c` counts, `diff` of case ids, `node -e` reads of 001's registries |

### Overview
This phase re-measures, ranks, reviews and approves. The top orchestrator runs every case id of 001's baseline at three runs into `scratch/remeasure.md`, an Opus 5.5 medium agent ranks 001's `PF-` rows on those numbers in `research/research.md`, and a fresh Fable 5.2 medium agent with no prior context checks that ranking in `research/peer-review.md`. The proof is the re-measure table, the ranked table, a review record that ends `Final verdict: PASS` and the two approval lines the operator's answer produces.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] 001 has closed: `node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-measure-and-audit/research'),g('001-measure-and-audit/research/lineages/fable'))"` prints `13 1` and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/acceptance-criteria.md` prints nothing
- [ ] T002's two probes passed: an Agent dispatch with `subagent_type: opus-medium` and `effort: medium` and the prompt `Reply with OK` returns `OK`, and an Agent dispatch with `model: fable` and `effort: medium` and the same prompt returns `OK`
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research` exits 1, so the record starts fresh
- [ ] Re-measure ready: the head holds 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up, so `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/{012-channel-messages,013-grants-and-skills,014-trigger-extensions,019-first-run-setup,009-screen-commands}/acceptance-criteria.md` prints nothing

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis --strict` prints `RESULT: PASSED`
- [ ] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/peer-review.md` prints `1`
- [ ] The approval lines exist: `rg -c -e '^Approved rows: ' -e '^Decision: Q' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` prints `2`
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Re-measure, write, review, at most one revision, approve

### Key Components
- **The top orchestrator**: runs the re-measure, dispatches both agents with the Agent tool, passes `subagent_type: opus-medium` and `effort: medium` for the synthesis and `model: fable` and `effort: medium` for the review, asks the operator which rows 003 builds, records that answer in `../../decision-record.md` and in `research/research.md`, and records each dispatch in `implementation-summary.md`
- **001's harness**: `scratch/harness/measure.mjs` and `scratch/harness/cases.json` in `001-measure-and-audit`, run from this folder with `--out` pointing at `scratch/` and `--name remeasure`, so the re-measure lands here and 001's folder stays read only
- **The Opus 5.5 medium synthesis agent**: reads 001's `research/research.md`, `research/findings-registry.json` and `scratch/baseline.md` plus this folder's `scratch/remeasure.md`, and writes only `research/research.md`
- **The fresh Fable 5.2 medium reviewer**: a Claude agent with `model: fable` and `effort: medium`, named `fable-medium` in the Dispatches table, reads the synthesis and 001's `research.md` and `baseline.md` with no prior context, checks the conditions in the review brief and writes only `research/peer-review.md`
- **The operator**: answers the AskUserQuestion multi-select over the ranked rows, and that answer is the only thing that decides which rows 003 builds

### Data Flow
001 closes first. The top orchestrator re-measures every case id in 001's `scratch/baseline.md` at three runs into `scratch/remeasure.jsonl`, then writes `scratch/remeasure.md` from it. It then dispatches the synthesis as a Claude agent with the Agent tool's own parameters `subagent_type: opus-medium` and `effort: medium`. That agent reads 001's `research/research.md`, `research/findings-registry.json` and `scratch/baseline.md` plus this folder's `scratch/remeasure.md`, and writes only `research/research.md`. The top orchestrator then dispatches a fresh Fable 5.2 medium agent with no prior context, which reads the synthesis and 001's `research.md` and `baseline.md` and writes only `research/peer-review.md`. On `Verdict: REVISE` only, one revision pass by a fresh Opus 5.5 medium agent answers each `PR-` finding in a `## Revision` section of `research/research.md`, then one re-check by a fresh Fable 5.2 medium agent appends the re-check and final verdict lines. After `Final verdict: PASS` the top orchestrator asks the operator which `PF-` rows 003 builds, records the answer as the next free Q id in `../../decision-record.md` and appends the two `## Operator approval` lines to `research/research.md`. The close records each dispatch and validates the folder.

### Re-measure

Every case id in 001's `scratch/baseline.md` runs three times, one case at a time, from the repository root. The two commands are:

```bash
node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case <id> --runs 3 --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/scratch --name remeasure
node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --report --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/scratch --name remeasure
```

The first writes one JSON line per run and metric to `scratch/remeasure.jsonl`. The second writes `scratch/remeasure.md` in the same table format as 001's baseline, one row per case and metric. Every case runs through the suite lock that `measure.mjs` takes around each run itself, as 001's `plan.md` section 3 says, so no outer lock wraps the command. Any rebuild of the release screen, `cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`, runs through `bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh <dir> <command...>`, as D7 requires. A case that fails a run is re-run, never reported from fewer than three good runs.

### Synthesis brief

The dispatch is told to do this, in this order.

- Read 001's `research/research.md`, `research/findings-registry.json` and `scratch/baseline.md` plus this folder's `scratch/remeasure.md` before writing anything.
- Write only `research/research.md`, and nothing else.
- Give the synthesis the sections `## Summary`, `## Recommendations`, `## Baseline drift`, `## Cross-surface themes`, `## Ruled-out directions` and `## Sources`.
- In `## Recommendations`, write one table under the header row `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |`. Each row keeps its `PF-nn` id from 001, re-ranked by value against cost on the re-measured numbers.
- Name `remeasure.md` in every Evidence cell, with the case id and its median.
- Move a row the re-measure shows already fixed to `## Ruled-out directions`, with both numbers.
- Give every row an Area of `runtime`, `jobs`, `screen` or `suites`, a Value of High, Medium or Low and a Cost of S, M or L.
- Give every Plan seed the scope, the files it touches, the harness case that proves it and its first acceptance check.
- Do not reopen the frozen decisions D1 to D6, and let no row start, queue, schedule or answer another bot.

### Review brief

The dispatch starts with no prior context and is told to do this.

- Read the synthesis, 001's `research.md` and `baseline.md` and this folder's `remeasure.md`.
- Check that each row traces to a 001 row of the same id.
- Check that each number matches `remeasure.md`.
- Check that the ranking follows Value against Cost.
- Check that every plan seed names its harness case.
- Check that a sample of citations resolve.
- Check that no 001 row was dropped without a stated reason.
- Check that no row reopens D1 to D6 and no row lets a bot drive another bot.
- Write only `research/peer-review.md`, and stay read-only on every other file.
- Record a findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward, then one line `Verdict: PASS` or `Verdict: REVISE`. On `Verdict: PASS`, end the record with the line `Final verdict: PASS`. On `Verdict: REVISE`, write no `Final verdict:` line. The re-check writes it.

### Approval

After `Final verdict: PASS`, the top orchestrator asks the operator through AskUserQuestion which `PF-` rows 003 builds. The approval is at most four multi-select questions of two to four rows each, split as evenly as possible. With more than 16 rows, question four holds rows 13 to 15 plus 'all remaining'. A single row is offered beside 'none'. The question, its options and the answer are recorded verbatim as the next free Q id in `../../decision-record.md`, in the shape of Q055 and Q056: one row in the operator decisions table and one `### Qnnn` appendix holding the question, the options and the answer. The top orchestrator then appends `## Operator approval` to `research/research.md` with exactly two lines, `Approved rows: PF-01, PF-03` (the ids the operator approved as a comma separated list, or `Approved rows: none`) and `Decision: Q0NN` (the real Q id).

### Record formats

Three records carry this phase.

- **The synthesis**, `research/research.md`. Its `## Recommendations` section holds one table under the header row `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |`. Each row keeps its `PF-nn` id from 001, re-ranked by value against cost on the re-measured numbers. Every Evidence cell names `remeasure.md` with the case id and its median. A row the re-measure shows already fixed sits in `## Ruled-out directions` with both numbers. The record ends with the `## Operator approval` section and its two lines.
- **The peer review**, `research/peer-review.md`. A findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward, then one line `Verdict: PASS` or `Verdict: REVISE`. After a revision pass the re-check appends `Re-check verdict: PASS` or `Re-check verdict: FAIL`. The record ends with exactly one line `Final verdict: PASS` or `Final verdict: FAIL`. A `FAIL` holds this child for the operator.
- **The dispatch record**, `### Dispatches` in `implementation-summary.md`. Header `| Step | Agent | Model | Effort | Returned |`, rows `synthesis`, `review` and, when they ran, `revision` and `re-check`, each with the model and effort exactly as passed. The synthesis agent is `opus-medium`, model `opus` at `medium`, as ADR-002 names it, and so is the revision agent. The reviewer is the `fable-medium` agent, model `fable` at `medium`, as Q066 names it.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup checks that 001 has closed, probes the two dispatches, confirms the record starts fresh and holds until the head carries 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up. Re-measure runs every baseline case id at three runs into `scratch/remeasure.md`. Synthesis and review runs the two dispatches, checks the table, the numbers and the exclusions, and runs the revision pass and the re-check only on `Verdict: REVISE`. Approval asks the operator which rows 003 builds and records the answer in `../../decision-record.md` and in `research/research.md`. Close checks that nothing was written outside this folder apart from that one decision-record entry, marks each acceptance row `Met` and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | The case ids of 001's baseline against `scratch/remeasure.md`, the synthesis table and the peer review record | `diff` of the case ids, `rg -c` counts and `node -e` reads, as `acceptance-criteria.md` writes them |
| Manual | The operator reads the ranked table in `research/research.md` and picks the rows 003 builds | A text editor and the AskUserQuestion prompt |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 001 closed | Internal | Red until 001 closes | The re-measure has no case ids and the synthesis has nothing to rank |
| Every 018 code unit merged, 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up | Internal | Red until they merge | Holds the re-measure only, so the synthesis and the review wait behind it |
| The Agent dispatch on `opus` at `medium` | Internal | Yellow until T002 probes it | The synthesis does not start |
| The Agent dispatch on `fable` at `medium` | Internal | Yellow until T002 probes it | The review does not start |
| The suite lock | Internal | Green, `suite-lock.sh` exists | `npm-suite`, `cargo-suite` and the soak cases do not run, so the re-measure is incomplete |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a write outside this folder other than the one decision-record entry, the review returns `Final verdict: FAIL` or a second revision pass is proposed.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding. A `Final verdict: FAIL` holds this child for the operator, and no second revision pass runs without the operator.

One revision pass and one re-check are the whole bound. The revision pass answers each `PR-` finding in a `## Revision` section of `research/research.md`, and the re-check appends `Re-check verdict: PASS` or `Re-check verdict: FAIL` and the final verdict line.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Re-measure ──► Synthesis and review ──► Approval and Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | 001 closed and the 018 head | Re-measure |
| Re-measure | Setup | Synthesis and review |
| Synthesis and review | Re-measure | Approval and Close |
| Approval and Close | Synthesis and review | `003-improvements-build` |
<!-- /ANCHOR:phase-deps -->

---
