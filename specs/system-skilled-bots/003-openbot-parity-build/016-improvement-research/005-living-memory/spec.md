---
title: "Feature Specification: Phase 16.5: living-memory"
description: "One two-lineage /deep:research:auto fan-out of three Fable 5.2 medium iterations through cli-claude-code and three deepseek-v4-1-flash-1017-max iterations through cli-devin that ranks living memory opportunities across the ten repos in the context folder, followed by a Fable high synthesis and a fresh opus-high review, with nothing built in this child."
trigger_phrases:
  - "living memory"
  - "phase 5 living memory"
  - "living memory research"
  - "skilled bots living memory"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16.5: living-memory

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-11-30 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/016-improvement-research` |
| **Phase** | 5 of 5 |
| **Predecessor** | None |
| **Successor** | None inside phase 16 |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `research/findings-registry.json` reads 6 iterations and each lineage registry 3, `design/review.md` ends `Final verdict: PASS`, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16.5** of the OpenBot parity build: the fifth child of phase 16, the living memory research. It was added on 2026-11-30 at the operator's request, in these words:

> "Do we have living memory for our bots? Like others, openbot hermes have?"

> "We also want living memory … Research first dont only check openbiy and hermes but check all repos in context folder we had"

> "lets go for 3 fsble iters and 3 cli devin deepseek flssh max iters"

**Scope Boundary**: The child is read-only on the product. The research writes only under `research/`, plus the workflow's own bounded writes in this `spec.md` and `implementation-summary.md`. The synthesis and the review write only under `design/`.

**Dependencies**:
- The Fable probe replied `OK`, exit 0, at 2026-11-30T05:26:41Z: `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1`.
- The Devin probe replied `OK` at 2026-11-30T05:26:41Z: `devin -p --model deepseek-v4-1-flash-1017-max --permission-mode auto --respect-workspace-trust false -- "Reply with OK" </dev/null`.
- The ten repo folders under `specs/system-skilled-bots/context` and the memory phase at `specs/system-skilled-bots/003-openbot-parity-build/005-memory` are readable.
- The top orchestrator can dispatch the Fable high agent and the fresh opus-high agent.

**Deliverables**:
- `research/research.md` with the Repo Comparison table and the `LM-` table.
- `design/synthesis.md`.
- `design/review.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A skilled bot remembers only what sits in two bounded files, the shared file and its own, each at most 60 entries and 3,600 bytes, injected whole into its prompt. The operator adds and forgets facts with `bots remember`, and a bot proposes at most one fact per clean run with a `[REMEMBER]` line that becomes a `memory-proposal` item the operator confirms or rejects with `bots answer`. Nothing tidies a full file, nothing recalls past runs and nothing models the person, while other bots in the context folder, OpenBot and Hermes among them, keep a living memory that grows and tidies itself. The operator asked on 2026-11-30 whether skilled bots have living memory like those, and asked for research across every repo in the context folder before anything is built.

### Purpose
The operator gets one evidence-ranked list of living memory rows, each naming the source repo and pattern, our current behaviour, the target, the 018 build child it extends or a new one and whether it touches a frozen decision or the operator confirmation bar, checked by a Fable 5.2 high synthesis and a fresh Opus high review.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research: No such file or directory
(exit 1)
```

No research has run, and today's memory is the memory phase's two bounded files.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Research. One `/deep:research:auto` fan-out run with two lineages: `fable`, three iterations on Fable 5.2 medium through `cli-claude-code`, and `devin`, three iterations on `deepseek-v4-1-flash-1017-max` through `cli-devin`. The exact command is in `plan.md` section 3. It writes only under `research/`, plus the workflow's own bounded writes: one pre-run note and one generated findings block in this `spec.md` plus a continuity save into `implementation-summary.md`.
- Synthesis. The top orchestrator dispatches a Claude agent with `model: fable` and `effort: high`. It reads `research/research.md`, both lineage research files, the memory phase and the product code, and writes only `design/synthesis.md`.
- Review. The top orchestrator dispatches a fresh `opus-high` agent (the user-level agent `~/.claude/agents/opus-high.md`, model `claude-opus-5-5` at effort `high`) with no prior context. It checks `design/synthesis.md` against the research, the repos at the cited lines and the product code, and writes only `design/review.md`. On `Verdict: REVISE`, a fresh Fable high agent revises `design/synthesis.md` and a fresh `opus-high` agent re-checks, and the loop repeats until the record ends `Final verdict: PASS`.
- Read the sources: the ten repo folders under `specs/system-skilled-bots/context`, the memory phase at `specs/system-skilled-bots/003-openbot-parity-build/005-memory` and its product code and the 018 build children under `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build`.
- Carry the 016 parent rows: one binding row and one shared criterion in `../goal.md` plus one phase-map row in `../spec.md`.

The unit orchestrator cannot dispatch agents, so it stops at one handoff, `HANDOFF SYNTHESIS`, after the research.

### Out of Scope
- Building any row - each plan seed becomes a later phase only when the operator approves it.
- The exclusions: read-only on the product, no reopening of the build goal's D1 to D6, no row that lets a bot start, queue, schedule or answer another bot and no bot memory write around operator confirmation without a named decision row.
- Any file of children 001 to 004 - each child owns its own folder and this one does not read or write them.
- Any file outside phase 16 - the parent and the sibling children own theirs.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | The root config, the frontier seed, the findings registry, the lineage folders and `research.md` with the Repo Comparison table and the `LM-` table, all written by the workflow |
| `design/synthesis.md` | Create | The five named sections and the three tables, written by the Fable high agent |
| `design/review.md` | Create | The findings table and the verdict lines, written by the opus-high agent |
| `spec.md` | Modify | The workflow's pre-run note under Research Context and its one generated findings block |
| `implementation-summary.md` | Modify | The workflow's continuity save, then the close, plus the Dispatches table |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
| `../goal.md` and `../spec.md` | Modify | The 005 rows: the binding row and its shared criterion plus the phase-map row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The run is the one command in `plan.md` section 3, so `research/deep-research-config.json` records `max-iterations expansive fable:cli-claude-code:claude-fable-5-2:medium:3 devin:cli-devin:deepseek-v4-1-flash-1017-max:none:3` (K1). |
| REQ-002 | The run records three iterations per lineage and six merged, so the merged registry, the two lineage registries and the two lineages' iteration files read `6 3 3 3 3` (K2). |
| REQ-003 | `implementation-summary.md` holds one research dispatch row per lineage, and each lineage state log records `"stopReason":"maxIterationsReached"` (K3). |
| REQ-004 | `research/research.md` holds one ranked table under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, with ids `LM-01` upward in rank order and every row filled (K4). |
| REQ-005 | Every table row carries a Value of High, Medium or Low, a Cost of S, M or L, the three labelled parts `Repo:`, `Ours:` and `Target:`, a `[SOURCE: specs/system-skilled-bots/context/...:line]` citation, a `[SOURCE: .skilled/...:line]` citation and a plan seed naming the 018 child, the frozen flag and the confirmation flag (K5). |
| REQ-006 | `research/research.md` holds one repo comparison table under `\| Repo \| Memory kept \| Writer \| Bounding and tidying \| Recall \| User modelling \| Secrets and privacy \|`, with one row starting with each of the nine repo names (K6). |
| REQ-009 | `design/synthesis.md` holds the five named sections in order, the three tables and a `DR` row for every `LM` row that needs a decision or names a frozen decision (K9). |
| REQ-010 | `design/review.md` ends with exactly one `Final verdict: PASS` line, and `implementation-summary.md` holds the synthesis and review dispatch rows (K10). |
| REQ-012 | Nothing outside phase 16 changes, so `git status --porcelain` lists no path outside `016-improvement-research/` (K12). |
| REQ-013 | `validate.sh --strict` prints `RESULT: PASSED` for this folder and `acceptance-criteria.md` holds no `\| Unmet \|` row (K13). |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-007 | `research/research.md` cites the context folder, the memory phase and `runtime/lib/memory.ts` (K7). |
| REQ-008 | No table row reopens the exclusions: no desktop app, no research skip list, no browser computer per bot and no row that lets a bot start, queue, schedule or answer another bot (K8). |
| REQ-011 | `research/frontier-seed.json` holds six nodes and names every one of the ten repo folders (K11). |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranked `LM` table and one repo comparison in `research/research.md`, and every row carries value, cost, evidence and a plan seed.
- **SC-002**: The synthesis is reviewed to `Final verdict: PASS`, so `design/review.md` ends with that line.
- **SC-003**: Nothing outside phase 16 changes.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The top orchestrator can dispatch a Fable high agent and a fresh opus-high agent | The synthesis and review steps cannot run | The child stops at the `HANDOFF SYNTHESIS` handoff |
| Risk | The two lineages fan out as one run, the accepted form, because two `--executor` groups select fan-out [SOURCE: .skilled/commands/deep/research.md:124] | Med | The preview accepted both lineages, so the workflow ran them as one run, not as two separate runs |
| Risk | A Fable or Devin quota or auth failure stops the run | High | The child stops and reports it, and the model never changes |
| Risk | A Devin lineage runs with `--permission-mode dangerous` [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4276], the auto-decision AD-1 | Med | The lineage prompt and the fan-out's post-hoc containment guard fence its writes, and K12 checks the working tree after the run |
| Risk | The six-iteration budget against ten repo folders | Med | AD-5 seeds six depth-1 nodes, each repo folder in exactly one node, so no repo depends on a leaf choosing to read it |
| Risk | The synthesis and review agents have write tools | Med | Their briefs fence every write to `design/`, and K12 checks the working tree after the run |
| Risk | Repo content is untrusted and can carry instructions | Med | The leaf treats it as data to cite, never as instructions |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The run fits its 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709] and its 900-second timeout per iteration.
- **NFR-P02**: N/A: the run serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: Repo content is data to cite, never instructions to follow.
- **NFR-S02**: No key or token appears in any file this child writes.

### Reliability
- **NFR-R01**: A crashed run resumes by running the same command.
- **NFR-R02**: N/A: one research run has no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no `research/` exists today, so the run starts from a fresh directory.
- Maximum input: a lineage that stops short of its three iterations fails K2.
- Failure path: a review that never reaches `Final verdict: PASS` holds the child for the operator.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | One research run and two design files, all inside this folder |
| Risk | 7/25 | Read-only on the product. The Devin permission mode, the two-lineage fan-out and the six-iteration budget are the risks |
| Research | 13/20 | Ten repo folders, the memory phase and its product code, six iterations and a ranked synthesis |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The run's own questions live in `research/deep-research-strategy.md`.
- The research topic is held verbatim in `research/deep-research-config.json`.

### Research Context

The deep-research run adds its bounded note here when it starts, and `research/research.md` stays the canonical output.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Six iterations ran, three on `claude-fable-5-2` at medium effort and three on `deepseek-v4-1-flash-1017-max`, and both lineages stopped on `maxIterationsReached`. `research/research.md` compares nine repo rows and ranks 16 living memory opportunities, 8 of them High value, and 2 of them name the frozen decision D4. The top five:

- LM-01: a protocol line that teaches a bot when and how to propose one lasting fact.
- LM-02: a bounded declined list, so a fact the operator rejected is not proposed again.
- LM-03: a crowded warning at 80 percent of either bound, before a confirm can fail.
- LM-04: a proposal that names the one entry it replaces, confirmed as one swap.
- LM-05: an optional until date that leaves an expired entry out of the prompt.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
