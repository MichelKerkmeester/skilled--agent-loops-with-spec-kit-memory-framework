---
title: "Feature Specification: Phase 19.2: synthesis"
description: "A re-measure of every baseline case on the head 003 builds from, one ranking of child 001's PF rows by value and cost on the re-measured numbers by an Opus 5.5 medium agent, a peer review by a fresh Fable 5.2 medium agent with at most one revision pass, then the operator's approval of the rows 003 builds. Nothing in the product changes."
trigger_phrases:
  - "performance synthesis"
  - "phase 19 synthesis"
  - "performance ranking"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 19.2: synthesis

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-01 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/019-performance-audit` |
| **Phase** | 2 of 3 |
| **Predecessor** | `001-measure-and-audit`, which must close first |
| **Successor** | `003-improvements-build`, which builds the approved rows |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `scratch/remeasure.md` holds every baseline case, `research/research.md` holds the ranked table and the `## Operator approval` lines, `research/peer-review.md` ends `Final verdict: PASS`, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 19.2** of the OpenBot parity build: the second child of phase 19. It is not a deep-research run. It re-measures, ranks, has the ranking checked and asks the operator which rows to build.

**Scope Boundary**: The product is read only. The re-measure runs 001's harness with its output in this folder's `scratch/`. The synthesis writes only `research/research.md` and the reviewer writes only `research/peer-review.md`. The top orchestrator adds the operator's answer as one row and one appendix in `../../decision-record.md`.

**Dependencies**:
- `001-measure-and-audit` has closed: its merged registry reads 13 iterations and its Fable lineage 1, and its acceptance file holds no `Unmet` row.
- The head holds 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up before the re-measure runs.
- The top orchestrator's session can dispatch a Claude agent with `subagent_type: opus-medium` and `effort: medium` for the synthesis.
- The top orchestrator's session can dispatch a Claude agent with `model: fable` and `effort: medium` for the review.
- The suite lock, which every full suite and soak case runs through.

**Deliverables**:
- `scratch/remeasure.md`, the re-measure of every baseline case at three runs, in the same table format as 001's baseline.
- `research/research.md`, the synthesis, with the sections `## Summary`, `## Recommendations`, `## Baseline drift`, `## Cross-surface themes`, `## Ruled-out directions` and `## Sources`, the one ranked table under `## Recommendations`, and the `## Operator approval` lines.
- `research/peer-review.md`, the reviewer's findings table `| ID | Severity | Location | Finding | Fix |` with ids `PR-01` upward, then its verdict lines.
- The `### Dispatches` table in `implementation-summary.md`, one row per dispatch.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
001 measures on the head of 2026-12-01, while 018's last code units still change the runtime and the screen. A ranking on those numbers could rank a cost a merged unit already removed, and one writer's ranking passes its blind spots unseen.

### Purpose
The operator gets one ranking on numbers from the head 003 builds from, checked by a reviewer with no prior context, and picks the rows 003 builds.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research
ls: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research: No such file or directory
(exit 1)
```

No re-measure or synthesis exists yet, and 001's baseline does not exist on this branch either.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Confirm that `001-measure-and-audit` has closed and that the head holds every 018 code unit this phase builds from, before anything is dispatched.
- Re-measure every case id in 001's `scratch/baseline.md` at three runs, one case at a time: `node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case <id> --runs 3 --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/scratch`, then `--report --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/scratch --name remeasure`.
- Dispatch the synthesis as a Claude agent with `subagent_type: opus-medium` and `effort: medium`, an Opus 5.5 agent that the Dispatches table names `opus-medium`. It reads 001's `research/research.md`, `research/findings-registry.json` and `scratch/baseline.md` plus this folder's `scratch/remeasure.md`, and writes only `research/research.md`.
- Dispatch a fresh Fable 5.2 medium agent with no prior context to review the synthesis, a Claude agent with `model: fable` and `effort: medium` that the Dispatches table names `fable-medium`. It reads the synthesis and 001's `research.md`, then checks that every row keeps its `PF-nn` id from 001, that the ranking follows Value against Cost on the re-measured numbers, that every Evidence cell names `remeasure.md` with its case id and median, that a sample of citations resolve and that no row reopens D1 to D6 or lets a bot drive another bot. It is read-only on every file except its own record `research/peer-review.md`.
- On `Verdict: REVISE` only, run one revision pass by an Opus 5.5 medium agent that answers each `PR-` finding in a `## Revision` section of `research/research.md`, then one re-check by a fresh Fable 5.2 medium agent that appends the re-check and final verdict lines. No second revision runs without the operator.
- Ask the operator through AskUserQuestion which `PF-` rows 003 builds, and record the answer verbatim as the next free Q id in `../../decision-record.md` and as the two `## Operator approval` lines in `research/research.md`.
- Record one Dispatches row per dispatch in `implementation-summary.md`, with the model and effort exactly as passed.

### Out of Scope
- New research iterations - 001 owns its thirteen iterations and this child runs none.
- Any edit to `001-measure-and-audit/` - that child owns its own folder and this one only reads it.
- Building any row - 003 builds the approved rows.
- Any real `launchctl`, `brew`, network or keychain call - decision D1 of the phase goal keeps every measurement off the host.
- Any code, skill, crate, command or workflow edit - the whole phase is read-only on the product.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/remeasure.jsonl` and `scratch/remeasure.md` | Create | The re-measure, one JSON line per run and one report row per case and metric |
| `research/research.md` | Create | The synthesis by the Opus 5.5 medium agent, with the one ranked table and the `## Operator approval` lines |
| `research/peer-review.md` | Create | The reviewer's findings table and its verdict lines, written by the Fable 5.2 medium agent |
| `../../decision-record.md` | Modify | One Q row and its appendix for the operator's approval, written by the top orchestrator |
| `decision-record.md` | Create | ADR-001, the reviewer amendment of Q066, and ADR-002, the writer amendment |
| `implementation-summary.md` | Modify | The `### Dispatches` table and the close |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files. In the commands below, `R` is `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research`.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `001-measure-and-audit` has closed: its merged registry reads 13 and its Fable lineage 1, and its acceptance file holds no `Unmet` row. |
| REQ-002 | The re-measure runs on a head that holds 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up. |
| REQ-003 | `scratch/remeasure.md` holds every case id of 001's baseline, each at three runs or more. |
| REQ-004 | The synthesis is a Claude agent with `subagent_type: opus-medium` and `effort: medium`, the review a fresh Claude agent with `model: fable` and `effort: medium`, and `implementation-summary.md` holds one Dispatches row per dispatch. |
| REQ-005 | `R/research.md` holds one table under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, each id a `PF-nn` kept from 001, every row filled. |
| REQ-006 | Every row has its Area, Value and Cost in range and its Evidence cell names `remeasure.md`: `rg -c 'remeasure\.md' R/research.md` prints the table's row count. |
| REQ-007 | `R/peer-review.md` ends `Final verdict: PASS` after at most one revision pass and one re-check. |
| REQ-008 | `R/research.md` ends with the `Approved rows:` line and the `Decision:` line, and that Q id has a row in `../../decision-record.md`. |
| REQ-009 | Nothing changes outside this folder apart from that decision record and generated metadata. |
| REQ-010 | `validate.sh --strict` prints `RESULT: PASSED` for this folder. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-011 | No row reopens D1 to D6 of the build goal or lets a bot start, queue, schedule or answer another bot. |
| REQ-012 | A row the re-measure shows fixed moves to `## Ruled-out directions` with both numbers, checked by hand at the close. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranking on re-measured numbers, in `research/research.md`, and every row carries its value, cost, evidence and plan seed.
- **SC-002**: A reviewer with no prior context has passed it, and `research/peer-review.md` ends `Final verdict: PASS`.
- **SC-003**: The operator's approved rows are recorded where 003 reads them: the `Approved rows:` line in `research/research.md` and the Q row in `../../decision-record.md`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `001-measure-and-audit` closed | The ranking has nothing to rank | T001 checks the merged registry and the acceptance file before anything is dispatched |
| Dependency | Every 018 code unit merged, 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up | The re-measure would measure a head 003 does not build from | T004 holds until that head exists |
| Risk | Re-measure noise from other units' suites: the two-drain chain case took 49 s under load where it passes in 28 s [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:477] | Med | Every heavy case runs under the suite lock and the load sits beside every number |
| Risk | The reviewer has write tools | Med | Its brief limits it to `research/peer-review.md` and the outside-folder check |
| Risk | A `Final verdict: FAIL` | Med | The child holds for the operator, and no further dispatch runs without them |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The re-measure runs one case at a time, and every full suite, soak and release build case runs under the suite lock.
- **NFR-P02**: N/A: the phase serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: The reviewer is read only on every file except its own record `research/peer-review.md`.
- **NFR-S02**: No file carries a key, a token or a dotenv value.

### Reliability
- **NFR-R01**: A `Verdict: REVISE` gets exactly one revision pass and one re-check. A second revision runs only when the operator asks for it.
- **NFR-R02**: A case that fails a run is re-run, never reported from fewer than three good runs.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: when 001's merged registry is absent, T001 fails and nothing runs.
- Maximum input: one revision pass and one re-check, and the record then ends on its final verdict line.
- Failure path: a `Final verdict: FAIL` holds this child for the operator, and an operator who approves no row records `Approved rows: none`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | Two files written under `research/`, one under `scratch/`, no code |
| Risk | 5/25 | Read-only on the product, the reviewer's write tools and the re-measure noise are the risks |
| Research | 9/20 | One re-measure of every baseline case, one synthesis across 001's rows and one independent review |
| **Total** | **18/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator's answer on which rows 003 builds is Q081 in `../../decision-record.md`.
- The Dispatches table records the model and effort exactly as passed, `opus` at `medium` for the synthesis and `fable` at `medium` for the review.
<!-- /ANCHOR:questions -->

---
