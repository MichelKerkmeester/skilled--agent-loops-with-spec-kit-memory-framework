---
title: "Implementation Plan: Phase 16.3: synthesis-and-peer-review"
description: "One synthesis across both research children by a Fable 5.2 high agent, then a peer review by a fresh Opus high agent with no prior context, then at most one revision pass. The synthesis ranks both children's IO- and WF- rows in one table in research/research.md, and the review records its findings and verdict in research/peer-review.md. Nothing is built."
trigger_phrases:
  - "synthesis and peer review plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16.3: synthesis-and-peer-review

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown research docs and JSON registries, read by two agent dispatches |
| **Framework** | The Agent tool's own dispatch parameters `model: fable` at `effort: high` and the user-level `opus-high` agent |
| **Storage** | `research/` in this folder: the synthesis `research.md` and the peer review record `peer-review.md` |
| **Testing** | `validate.sh --strict`, `rg -c` counts on the synthesis and the review record, `node -e` reads of both children's registries |

### Overview
This phase turns two ranked tables into one. A Fable 5.2 high agent ranks both children's rows in one table in `research/research.md`, and a fresh `opus-high` agent with no prior context checks that table and records its findings in `research/peer-review.md`. The proof is the two records: the ranked table the acceptance rows count and a review record that ends `Final verdict: PASS`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Children 001 and 002 have both closed: `node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-app-and-logic-improvements/research'),g('001-app-and-logic-improvements/research/lineages/fable'),g('002-workflow-triggers-and-authoring/research'),g('002-workflow-triggers-and-authoring/research/lineages/fable'))"` prints `15 5 20 5`
- [ ] `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md` prints nothing
- [ ] T002's two probes passed: an Agent dispatch with `model: fable` and `effort: high` and the prompt `Reply with OK` returns `OK`, and `rg -c -e '^model: claude-opus-5-5$' -e '^effort: high$' ~/.claude/agents/opus-high.md` prints `2`
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research` exits 1, so the record starts fresh

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review --strict` prints `RESULT: PASSED`
- [ ] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/peer-review.md` prints `1`
- [ ] `tasks.md` has every task ticked and `implementation-summary.md` names the top three opportunities
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Write, review, at most one revision

### Key Components
- **The top orchestrator**: dispatches both agents with the Agent tool, passes `model: fable` and `effort: high` for the synthesis and the `opus-high` agent for the review, and records each dispatch in `implementation-summary.md`
- **The Fable high synthesis agent**: reads both children's `research/research.md`, `research/findings-registry.json` and `research/fanout-attribution.md`, opens lineage iteration files under `research/lineages/` only to check a claim, and writes only `research/research.md`
- **The fresh `opus-high` reviewer**: the user-level agent `~/.claude/agents/opus-high.md`, whose definition pins model `claude-opus-5-5` at effort `high`, reads the synthesis and both children's `research.md` with no prior context, checks the conditions in the review brief and writes only `research/peer-review.md`

### Data Flow
Both children close first. The top orchestrator then dispatches the synthesis as a Claude agent with the Agent tool's own parameters `model: fable` and `effort: high`. That agent reads both children's `research/research.md`, `research/findings-registry.json` and `research/fanout-attribution.md`, opens lineage iteration files under `research/lineages/` only to check a claim, and writes only `research/research.md`. The top orchestrator then dispatches a fresh `opus-high` agent with no prior context, which reads the synthesis and both children's `research.md` and writes only `research/peer-review.md`. On `Verdict: REVISE` only, one revision pass by a fresh Fable high agent answers each `PR-` finding in a `## Revision` section of `research/research.md`, then one re-check by a fresh `opus-high` agent appends the re-check and final verdict lines. The close records each dispatch and validates the folder.

### Synthesis brief

The dispatch is told to do this, in this order.

- Read both children's `research/research.md`, `research/findings-registry.json` and `research/fanout-attribution.md` before writing anything.
- Open lineage iteration files under `research/lineages/` only to check a claim.
- Write only `research/research.md`, and nothing else.
- Give the synthesis the sections `## Summary`, `## Recommendations`, `## Cross-run themes`, `## Where the runs disagree`, `## Ruled-out directions` and `## Sources`.
- In `## Recommendations`, write one table under the header row `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |`. Each row keeps the id of the child row it came from, `IO-nn` from child 001 or `WF-nn` from child 002, ranked by value against cost across both runs.
- Merge two child rows that propose the same change into one row that keeps the higher-ranked id and names the other id in its Evidence cell.
- Give every row a Value of High, Medium or Low, a Cost of S, M or L and at least one citation in its Evidence cell.
- Give every Plan seed the phase scope, the files it touches and its first acceptance check.
- Cite both runs, so a reader can reach each child's `research/` folder from the row.
- Do not reopen the frozen decisions D1 to D6, and let no row start, queue, schedule or answer another bot.

### Review brief

The dispatch starts with no prior context and is told to do this.

- Read the synthesis and both children's `research.md`.
- Check that each row traces to a child row of the same id.
- Check that the ranking follows Value against Cost.
- Check that every plan seed names its scope, the files it touches and its first check.
- Check that a sample of citations resolve.
- Check that no child row was dropped without a stated reason.
- Check that no row reopens D1 to D6 and no row lets a bot drive another bot.
- Write only `research/peer-review.md`, and stay read-only on every other file.
- Record a findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward, then one line `Verdict: PASS` or `Verdict: REVISE`. On `Verdict: PASS`, end the record with the line `Final verdict: PASS`. On `Verdict: REVISE`, write no `Final verdict:` line; the re-check writes it.

### Record formats

Three records carry this phase.

- **The synthesis**, `research/research.md`. Its `## Recommendations` section holds one table under the header row `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |`. Each row keeps the id of the child row it came from, `IO-nn` from child 001 or `WF-nn` from child 002, ranked by value against cost across both runs. Two child rows that propose the same change merge into one row that keeps the higher-ranked id and names the other in its Evidence cell.
- **The peer review**, `research/peer-review.md`. A findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward, then one line `Verdict: PASS` or `Verdict: REVISE`. After a revision pass the re-check appends `Re-check verdict: PASS` or `Re-check verdict: FAIL`. The record ends with exactly one line `Final verdict: PASS` or `Final verdict: FAIL`. A `FAIL` holds this child for the operator. On `Verdict: PASS`, end the record with the line `Final verdict: PASS`. On `Verdict: REVISE`, write no `Final verdict:` line; the re-check writes it.
- **The dispatch record**, `### Dispatches` in `implementation-summary.md`. Header `| Step | Agent | Model | Effort | Returned |`, rows `synthesis`, `review` and, when they ran, `revision` and `re-check`, each with the model and effort exactly as passed. The synthesis agent's model is `fable` at `high`. The reviewer is the `opus-high` agent, model `opus` at `high`, the short name of the `claude-opus-5-5` its definition pins.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup checks that both children have closed, probes the two dispatches and confirms the record starts fresh. Synthesis and review runs the two dispatches, checks the table, the citations and the exclusions, and runs the revision pass and the re-check only on `Verdict: REVISE`. Close checks that nothing was written outside this folder, marks each acceptance row `Met` and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | Both children's registries and `research.md` files, the synthesis table and the peer review record | `node -e` reads and `rg -c` counts, as `acceptance-criteria.md` writes them |
| Manual | The operator reads the ranked table in `research/research.md` and the findings in `research/peer-review.md` | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Children 001 and 002 closed | Internal | Red until both close | The synthesis has nothing to rank and the phase does not start |
| The Agent dispatch on `fable` at `high` | Internal | Yellow until T002 probes it | The synthesis does not start |
| The `opus-high` agent definition | Internal | Green, `~/.claude/agents/opus-high.md` exists | The review does not start |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a dispatch writes a file outside this folder, the review returns `Final verdict: FAIL` or a second revision pass is proposed.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding. A `Final verdict: FAIL` holds this child for the operator, and no second revision pass runs without the operator.

One revision pass and one re-check are the whole bound. The revision pass answers each `PR-` finding in a `## Revision` section of `research/research.md`, and the re-check appends `Re-check verdict: PASS` or `Re-check verdict: FAIL` and the final verdict line.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Synthesis and review ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Children 001 and 002 closed | Synthesis and review |
| Synthesis and review | Setup | Close |
| Close | Synthesis and review | The operator's choice of the next phases |
<!-- /ANCHOR:phase-deps -->

---
