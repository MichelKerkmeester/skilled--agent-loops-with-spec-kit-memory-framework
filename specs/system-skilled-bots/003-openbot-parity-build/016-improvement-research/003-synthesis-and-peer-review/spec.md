---
title: "Feature Specification: Phase 16.3: synthesis-and-peer-review"
description: "One synthesis across the two research children by a Fable 5.2 high agent, then a peer review by a fresh Opus high agent with no prior context, then at most one revision pass and one re-check. It ranks the IO- and WF- rows from both runs in one table and holds the packet when the final verdict is FAIL. Nothing is built in this phase."
trigger_phrases:
  - "synthesis and peer review"
  - "phase 3 synthesis and peer review"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16.3: synthesis-and-peer-review

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/016-improvement-research` |
| **Phase** | 3 of 3 |
| **Predecessor** | `001-app-and-logic-improvements` and `002-workflow-triggers-and-authoring`, which must both close first |
| **Successor** | None |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `research/research.md` holds the one ranked table across both runs with evidence and a plan seed in every row, `research/peer-review.md` ends `Final verdict: PASS`, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. A plan seed becomes a later phase only when the operator approves it. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16.3** of the OpenBot parity build: the third and last child of phase 16. It is not a deep-research run. It reads the two research children and writes one ranking across both, then a reviewer who did not write that ranking checks it.

**Scope Boundary**: The synthesis writes only `research/research.md` and the reviewer writes only `research/peer-review.md`. A revision pass appends its `## Revision` section to `research/research.md`. Nothing outside this folder changes apart from generated metadata.

**Dependencies**:
- `001-app-and-logic-improvements` and `002-workflow-triggers-and-authoring` have both closed, which K1-003 checks: their merged registries read 15 and 20 iterations and neither acceptance file holds an `Unmet` row.
- The top orchestrator's session can dispatch a Claude agent with `model: fable` and `effort: high`.
- The user-level agent `~/.claude/agents/opus-high.md` exists, on model `claude-opus-5-5` at effort `high`.

**Deliverables**:
- `research/research.md`, the synthesis across both runs, with the sections `## Summary`, `## Recommendations`, `## Cross-run themes`, `## Where the runs disagree`, `## Ruled-out directions` and `## Sources`, and the one ranked table under `## Recommendations`.
- `research/peer-review.md`, the reviewer's findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward, then its verdict lines.
- The `### Dispatches` table in `implementation-summary.md`, one row per dispatch.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The two research children give two ranked tables, `IO-` and `WF-` ids, from two executors and thirty-five iterations. Without one ranking across both, checked by a reviewer who did not write it, the operator compares them by hand and one writer's blind spots pass unseen.

### Purpose
The operator gets one ranking across both runs, each row traced to the child row it came from and checked by a reviewer with no prior context, so the next phases can be chosen from one list.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research: No such file or directory
(exit 1)
$ node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-app-and-logic-improvements/research'),g('001-app-and-logic-improvements/research/lineages/fable'),g('002-workflow-triggers-and-authoring/research'),g('002-workflow-triggers-and-authoring/research/lineages/fable'))"
Error: Cannot find module './specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research/findings-registry.json'
```

No synthesis has run yet, and neither child's merged registry exists on this branch, so K1-003 fails today and nothing is dispatched.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Check that both research children have closed before anything is dispatched: their merged registries read 15 and 20 iterations and neither acceptance file holds an `Unmet` row.
- Dispatch the synthesis as a Claude agent with `model: fable` and `effort: high`. It reads both children's `research/research.md`, `research/findings-registry.json` and `research/fanout-attribution.md`, opens a lineage iteration file under `research/lineages/` only to check a claim, and writes only `research/research.md`.
- Dispatch a fresh `opus-high` agent with no prior context to review the synthesis. It reads the synthesis and both children's `research.md`, then checks that each row traces to a child row of the same id, that the ranking follows Value against Cost, that every plan seed names its scope, files and first check, that a sample of citations resolve, that no child row was dropped without a stated reason and that no row reopens D1 to D6 or lets a bot drive another bot. It is read-only on every file except its own record `research/peer-review.md`.
- On `Verdict: REVISE` only, run one revision pass by a fresh Fable high agent that answers each `PR-` finding in a `## Revision` section of `research/research.md`, then one re-check by a fresh `opus-high` agent that appends the re-check and final verdict lines. No second revision runs without the operator.
- Record one Dispatches row per dispatch in `implementation-summary.md`, with the model and effort exactly as passed.

### Out of Scope
- New research iterations - the two children own their thirty-five iterations and this child runs none.
- Any edit to `001-app-and-logic-improvements/` or `002-workflow-triggers-and-authoring/` - each child owns its own folder and this one only reads it.
- Building any opportunity - each plan seed becomes a later phase only when the operator approves it.
- D6's three items, the desktop app, a research skip list and a browser computer per bot - the parent goal's frozen decision keeps them out, and no row reopens D1 to D6.
- Any code, skill, crate, command or workflow edit - the whole phase is read-only on the product.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/research.md` | Create | The synthesis across both runs by the Fable high agent, with the one ranked table |
| `research/peer-review.md` | Create | The reviewer's findings table and its verdict lines, written by the `opus-high` agent |
| `implementation-summary.md` | Modify | The `### Dispatches` table and the close |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files. In the commands below, `R` is `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research`.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Both research children have closed before anything is dispatched: K1-003 prints `15 5 20 5` and neither child's `acceptance-criteria.md` holds an `Unmet` row. |
| REQ-002 | The synthesis is written by a Claude agent dispatched with `model: fable` and `effort: high`, the review by a fresh `opus-high` agent on model `claude-opus-5-5` at effort `high`, and `implementation-summary.md` holds one Dispatches row per dispatch with the model and effort exactly as passed (K2-003). |
| REQ-003 | `research/research.md` holds one table under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, every row has seven filled cells, each id is an `IO-nn` or `WF-nn` kept from the child row it came from, and both prefixes appear (K3-003). |
| REQ-004 | Every table row has a Value of High, Medium or Low, a Cost of S, M or L and at least one citation in its Evidence cell: the first command of K4-003 prints the row count, and `rg -c '^\\| (IO\|WF)-[0-9]{2} \\|([^\|]+\\|){2} [HML][a-z]+ \\| [SML] \\|' R/research.md` prints the same count. |
| REQ-005 | `research/peer-review.md` ends `Final verdict: PASS` after at most one revision pass and one re-check (K5-003). |
| REQ-006 | The phase is read-only outside this folder: nothing changes outside it apart from generated metadata (K6-003). |
| REQ-007 | `validate.sh --strict` prints `RESULT: PASSED` for this folder (K7-003). |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-008 | No table row reopens D1 to D6 or lets a bot start, queue, schedule or answer another bot (the second command of K4-003). |
| REQ-009 | The synthesis cites both runs: `rg -c '001-app-and-logic-improvements/research/' R/research.md` and `rg -c '002-workflow-triggers-and-authoring/research/' R/research.md` each print at least `1`. |
| REQ-010 | Two child rows that propose the same change merge into one row that keeps the higher-ranked id and names the other id in its Evidence cell, checked by hand at the close against both children's tables. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranked table in `research/research.md` that spans both runs, and every row carries value, cost, evidence and a plan seed.
- **SC-002**: Every row traces to a child row of the same id, and a reviewer with no prior context has checked that trace.
- **SC-003**: `research/peer-review.md` ends `Final verdict: PASS`, and no file outside this folder changes apart from generated metadata.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `001-app-and-logic-improvements` and `002-workflow-triggers-and-authoring` both closed | The synthesis would rank rows from a run that is still moving | K1-003 checks both merged registries and both acceptance files before anything is dispatched, and the child waits until it passes |
| Dependency | The user-level agent `~/.claude/agents/opus-high.md` on model `claude-opus-5-5` at effort `high` | No independent review, so the synthesis would stand unchecked | The first task confirms the agent file exists and that the dispatch returns, and a missing agent stops the child |
| Risk | The thirty-five iterations may not fit one agent's context | High | The synthesis reads the two children's `research.md` and registries first and opens iteration files only to check a claim |
| Risk | One writer's synthesis carries its own blind spots | Med | The reviewer is a different model with no prior context, and it checks every row against the child row of the same id |
| Risk | The reviewer has write tools | Med | Its brief limits it to `research/peer-review.md`, and K6-003 checks the working tree after the close |
| Risk | A `Final verdict: FAIL` | Med | The child holds for the operator, and no further dispatch runs without them |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The synthesis reads the two children's `research.md` and registries first and opens a lineage iteration file only to check a claim, so the thirty-five iterations do not have to fit one agent's context.
- **NFR-P02**: N/A: the phase serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: The reviewer is read-only on every file except `research/peer-review.md`, and K6-003 checks the working tree after the close.
- **NFR-S02**: No prompt, synthesis or review file carries a key, a token or a dotenv value.

### Reliability
- **NFR-R01**: A `Verdict: REVISE` gets exactly one revision pass and one re-check. A second revision runs only when the operator asks for it.
- **NFR-R02**: N/A: one synthesis and one review have no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: when a child's merged registry is absent, K1-003 fails and nothing is dispatched.
- Maximum input: a `Verdict: REVISE` gets one revision pass and one re-check, and the record then ends on its final verdict line.
- Failure path: a `Final verdict: FAIL` holds this child for the operator, and no further dispatch runs without them.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 3/25 | Two files written under `research/`, no code |
| Risk | 5/25 | Read-only on the product, the reviewer's write tools and the context budget are the risks |
| Research | 8/20 | One synthesis across thirty-five iterations and one independent review |
| **Total** | **16/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. Whether a `Final verdict: FAIL` becomes a second revision is the operator's call, and the record holds this child until they make it.
- None block the plan. The Dispatches table records the model and effort exactly as passed, `fable` at `high` for the synthesis and `opus` at `high` for the review.
<!-- /ANCHOR:questions -->

---
