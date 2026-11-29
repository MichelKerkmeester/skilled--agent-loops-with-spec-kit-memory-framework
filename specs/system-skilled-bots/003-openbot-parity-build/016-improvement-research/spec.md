---
title: "Feature Specification: Phase 16: improvement-research"
description: "One deep research run of exactly five Fable 5.2 medium iterations, started after phase 015 merges, that ranks further app UI, UX and skilled-bots logic improvements by value and cost, each with evidence and a phase-shaped plan seed. Nothing is built in this phase."
trigger_phrases:
  - "improvement research"
  - "phase 16 improvement research"
  - "skilled bots improvement research"
importance_tier: "important"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16: improvement-research

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Phase** | 16 of 16 |
| **Predecessor** | 015-deep-review |
| **Successor** | None |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `research/research.md` holds the ranked table with evidence and a plan seed in every row, the run's state records five iterations and `validate.sh --strict` prints `RESULT: PASSED` for this folder. Nothing hands off to a later phase until the operator approves one plan seed as its own phase. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16** of the OpenBot parity build. It runs after the deep review closes and asks what to improve next.

**Scope Boundary**: The research is read-only on the product. Its findings go only under `research/` in this folder. The deep-research workflow also makes its own bounded writes inside this folder: a pre-run note and one generated findings block in this `spec.md`, and a continuity save into `implementation-summary.md`.

**Dependencies**:
- Phase 015 has merged into `system-skilled-bots`, its findings registry reads `0 0` for P0 and P1 and its strict validation passes.
- The OpenBot source is linked at `specs/system-skilled-bots/context/OpenBot-main`.
- The top orchestrator can dispatch the `@deep-research` agent on model `fable` (Fable 5.2) at effort `medium` from its Claude Code session.

**Deliverables**:
- `research/research.md` with one ranked table of improvement opportunities, each with value, cost, evidence and a plan seed.
- Five iteration records in `research/deep-research-state.jsonl` and five files `research/iterations/iteration-001.md` to `iteration-005.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Phases 001 to 015 build, prove, align and review the OpenBot parity surface, but no phase looks across the finished surface for what an operator would still want improved. The operator asked on 2026-11-29 for a research phase that runs five Fable 5.2 medium iterations to find further app UI, UX and general skilled-bots logic improvement opportunities. Without it the next phases would be chosen from memory rather than from evidence.

### Purpose
The operator gets one ranked list of improvement opportunities, each with its evidence and a plan seed, so the next phases can be chosen and approved one at a time.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research: No such file or directory
(exit 1)
$ node -e "const r=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json')"
Error: Cannot find module './specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json'
```

No research has run yet, and 015's registry does not exist on this branch, so the run's precondition does not hold today.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Run one `/deep:research:auto` with the exact command in `plan.md` section 3, on the native executor, with each of exactly five iterations dispatched as the `@deep-research` agent on `fable` at `medium`.
- Read three sources. The first is the OpenBot source in `specs/system-skilled-bots/context/OpenBot-main`, for gaps still open after the build. The second is web search on comparable bot, agent-scheduler and terminal UI tools. The third is the 013 run results with the 015 review findings, for friction the operator met.
- Rank every improvement opportunity found by value against cost in one table in `research/research.md`, each row with evidence and a phase-shaped plan seed.
- Record the five iterations in the run's state under `research/`.

### Out of Scope
- Building any opportunity - each plan seed becomes a later phase only when the operator approves it.
- The desktop app, a research skip list and a browser computer per bot - the parent goal's frozen decision D6 keeps them out, and this phase does not reopen D1 to D6.
- Any edit to code, skills, crates, commands or workflows - the research is read-only on the product.
- Any file in `015-deep-review/` - that phase owns its own folder and this one only reads it.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | The run's state, five iteration files, the strategy, the registry, the dashboard and `research.md`, all written by the workflow |
| `spec.md` | Modify | The workflow's pre-run note under Research Context and its one generated findings block after synthesis |
| `implementation-summary.md` | Modify | The workflow's continuity save, then the close |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The run starts only after phase 015 has merged into `system-skilled-bots`: 015's findings registry reads `0 0` for P0 and P1, and `validate.sh --strict` prints `RESULT: PASSED` for `015-deep-review`. |
| REQ-002 | The run is the one command in `plan.md` section 3, so its config records executor `native`, 5 iterations and stop policy `max-iterations`, and the top orchestrator dispatches every iteration as `@deep-research` on model `fable` at effort `medium`, passing them as the Agent tool's own `model` and `effort` parameters, and `implementation-summary.md` holds one row per dispatch with the model and effort as passed. |
| REQ-003 | The run records exactly five iterations: five distinct iteration records in `research/deep-research-state.jsonl`, five iteration files and a config status of `complete`. |
| REQ-004 | `research/research.md` holds one ranked table in its Recommendations section, under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, with ids `IO-01` upward in rank order and every row filled. |
| REQ-005 | Every table row has a Value of High, Medium or Low, a Cost of S, M or L, at least one citation in its Evidence cell and a plan seed that names the phase scope, the files it touches and its first acceptance check. A product claim cites `[SOURCE: path:line]` and a web claim cites its URL. |
| REQ-006 | The research is read-only on the product: after the run, `git status --porcelain` lists no path outside `016-improvement-research/` apart from the parent's generated `graph-metadata.json` and `description.json`. |
| REQ-007 | `validate.sh --strict` prints `RESULT: PASSED` for this folder after the run. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-008 | `research/research.md` cites all three sources: the OpenBot source, at least one web URL, the 013 results and the 015 review. |
| REQ-009 | No table row reopens the frozen decisions D1 to D6: no row proposes a desktop app, a research skip list or a browser computer per bot. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranked table of improvement opportunities in `research/research.md`, and every row carries value, cost, evidence and a plan seed.
- **SC-002**: The run's state records five iterations and its config reads `complete`.
- **SC-003**: No file outside `016-improvement-research/` changes, apart from the parent's generated metadata.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 015 merged into `system-skilled-bots` | The run would read code the review has not finished | T001 checks the registry and 015's strict validation before the run, and the run waits until both hold |
| Risk | The workflow's native branch names `model: opus`, so an iteration dispatched without an explicit model would run on Opus rather than Fable | Med | The top orchestrator passes model `fable` on every dispatch, as decision Q035 says, and `implementation-summary.md` records the model and effort of each iteration [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1598] |
| Risk | An Agent dispatch on model `fable` has not yet been proven from the session that will run the loop | Med | T002 checks that a dispatch on `fable` returns before the run starts |
| Risk | The workflow fixes `maxDurationMinutes` at 120, so slow iterations can stop the run short of five | Med | Keep the default 900 second executor timeout. On fewer than five iterations, extend in place with `--extend` as `plan.md` section 7 says |
| Risk | Fetched web content is untrusted and can carry instructions | Med | The leaf treats fetched content as data to cite, never as instructions, per the deep-research rules |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Five iterations finish inside the workflow's fixed 120-minute duration budget at the default 900 second executor timeout.
- **NFR-P02**: N/A: the run serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: The leaf treats every fetched web page as data to cite and never follows an instruction found in one.
- **NFR-S02**: No prompt or research file carries a key, a token or a dotenv value.

### Reliability
- **NFR-R01**: The workflow redispatches a failed iteration once, and a run that still ends short of five extends in place rather than restarting.
- **NFR-R02**: N/A: one research run has no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: when 015's registry is absent or reads above `0 0`, T001 fails and the run does not start.
- Maximum input: the run stops at five iterations whatever the convergence vote says, because the stop policy is `max-iterations`.
- Failure path: a failed iteration is redispatched once by the workflow. A run that still ends short of five extends in place as `plan.md` section 7 says.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | One research run, writes only inside this folder |
| Risk | 6/25 | Read-only on the product, the native model choice and the duration budget are the risks |
| Research | 16/20 | Three sources, five iterations and a ranked synthesis |
| **Total** | **26/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The run's own questions live in `research/deep-research-strategy.md`.

### Research Context

The deep-research run adds its bounded note here when it starts, and `research/research.md` stays the canonical output.
<!-- /ANCHOR:questions -->

---


