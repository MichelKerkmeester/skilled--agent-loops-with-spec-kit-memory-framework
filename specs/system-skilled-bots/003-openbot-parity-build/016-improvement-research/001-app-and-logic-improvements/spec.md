---
title: "Feature Specification: Phase 16.1: app-and-logic-improvements"
description: "One expansive /deep:research:auto fan-out of fifteen iterations, five on Fable 5.2 medium through cli-claude-code and ten on Vibe deepseek-flash at max, started after phase 015 merges, that ranks further app UI, UX and skilled-bots logic improvements by value and cost, each with evidence and a phase-shaped plan seed. Nothing is built in this phase."
trigger_phrases:
  - "improvement research"
  - "phase 16 improvement research"
  - "skilled bots improvement research"
  - "app and logic improvements research"
importance_tier: "important"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16.1: app-and-logic-improvements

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
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | `003-synthesis-and-peer-review`, which reads this child and child 002. Child 002 runs beside this one and does not wait for it |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `research/research.md` holds the ranked table with evidence and a plan seed in every row, the merged registry `research/findings-registry.json` reads 15 iterations with 5 from the Fable lineage, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. Child 003 reads this research only after the close. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16.1** of the OpenBot parity build: the first of two research children of phase 16, the improvement research. It runs after the deep review closes and asks what to improve next in the app and the bot logic.

**Scope Boundary**: The research is read-only on the product. Its findings go only under `research/` in this folder. The deep-research workflow also makes its own bounded writes inside this folder: a pre-run note and one generated findings block in this `spec.md`, and a continuity save into `implementation-summary.md`. The fan-out writes each lineage under `research/lineages/<label>/` and the merged results at the root of `research/`.

**Dependencies**:
- Phase 015 has merged into `system-skilled-bots`, its findings registry reads `0 0` for P0 and P1 and its strict validation passes.
- The OpenBot source is linked at `specs/system-skilled-bots/context/OpenBot-main`.
- The top orchestrator's session can start a `cli-claude-code` lineage on `claude-fable-5-2` at `medium`, which T002 probes.
- `vibe` 3.1.2 is on PATH with the Vibe sign-in key in the keychain, which T005 checks.

**Deliverables**:
- `research/research.md` with one ranked table of improvement opportunities, each with value, cost, evidence and a plan seed.
- Two lineages under `research/lineages/`: `fable` with 5 iterations and `vibe` with 10, and the merged `research/findings-registry.json` reading 15.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Phases 001 to 015 build, prove, align and review the OpenBot parity surface, but no phase looks across the finished surface for what an operator would still want improved. The operator asked on 2026-11-29 for a research phase on further app UI, UX and general skilled-bots logic improvements, then widened it on the same day to fifteen iterations here, five on Fable 5.2 medium and ten on Vibe deepseek-flash at max, beside a second research child on workflows. Without it the next phases would be chosen from memory rather than from evidence.

### Purpose
The operator gets one ranked list of improvement opportunities, each with its evidence and a plan seed, so the next phases can be chosen and approved one at a time.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research: No such file or directory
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
- Run one `/deep:research:auto` with the exact command in `plan.md` section 3: an expansive fan-out with two lineages, `fable` on `cli-claude-code` with model `claude-fable-5-2` at effort `medium` for 5 iterations and `vibe` on `cli-mistral-vibe` with model `deepseek-flash` at its fixed max for 10 iterations, stop policy `max-iterations`.
- Read three sources. The first is the OpenBot source in `specs/system-skilled-bots/context/OpenBot-main`, for gaps still open after the build. The second is web search on comparable bot, agent-scheduler and terminal UI tools. The third is the 013 run results with the 015 review findings, for friction the operator met.
- Rank every improvement opportunity found by value against cost in one table in `research/research.md`, each row with evidence and a phase-shaped plan seed.
- Record the fifteen iterations in the lineages' state under `research/lineages/` and in the merged registry.

### Out of Scope
- Building any opportunity - each plan seed becomes a later phase only when the operator approves it.
- The desktop app, a research skip list and a browser computer per bot - the parent goal's frozen decision D6 keeps them out, and this phase does not reopen D1 to D6.
- Any edit to code, skills, crates, commands or workflows - the research is read-only on the product.
- Any file in `015-deep-review/` - that phase owns its own folder and this one only reads it.
- Synthesis across both research children and its peer review, which child 003 owns.
- Any file in `002-workflow-triggers-and-authoring/` or `003-synthesis-and-peer-review/`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | The root config, the merged registry, the attribution, `research.md` and one sub-packet per lineage under `research/lineages/`, all written by the workflow |
| `spec.md` | Modify | The workflow's pre-run note under Research Context and its one generated findings block after synthesis |
| `implementation-summary.md` | Modify | The workflow's continuity save, then the close, plus the Dispatches table |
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
| REQ-002 | The run is the one command in `plan.md` section 3, so its root config records stop policy `max-iterations`, depth mode `expansive` and the two-lineage matrix, and `implementation-summary.md` holds one Dispatches row per lineage with its executor, model, effort and iterations as `invocation-metadata.json` records them. A lineage replaced under the fallback in `plan.md` section 7 is recorded with its replacement. |
| REQ-003 | The run records exactly fifteen iterations: the merged `research/findings-registry.json` reads 15 in `metrics.iterationsCompleted`, the `fable` lineage's own registry reads 5 and fifteen iteration files sit across the lineages. |
| REQ-004 | `research/research.md` holds one ranked table in its Recommendations section, under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, with ids `IO-01` upward in rank order and every row filled. |
| REQ-005 | Every table row has a Value of High, Medium or Low, a Cost of S, M or L, at least one citation in its Evidence cell and a plan seed that names the phase scope, the files it touches and its first acceptance check. A product claim cites `[SOURCE: path:line]` and a web claim cites its URL. |
| REQ-006 | The research is read-only on the product: after the run, `git status --porcelain` lists no path outside `001-app-and-logic-improvements/` apart from the generated `graph-metadata.json` and `description.json` of `016-improvement-research/` and of the build parent. |
| REQ-007 | `validate.sh --strict` prints `RESULT: PASSED` for this folder after the run. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-008 | `research/research.md` cites all three sources: the OpenBot source, at least one web URL, the 013 results and the 015 review. |
| REQ-009 | No table row reopens the frozen decisions D1 to D6: no row proposes a desktop app, a research skip list or a browser computer per bot. |
| REQ-010 | No table row lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranked table of improvement opportunities in `research/research.md`, and every row carries value, cost, evidence and a plan seed.
- **SC-002**: The merged registry records fifteen iterations, five of them from the Fable lineage.
- **SC-003**: No file outside `001-app-and-logic-improvements/` changes, apart from generated metadata.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 015 merged into `system-skilled-bots` | The run would read code the review has not finished | T001 checks the registry and 015's strict validation before the run, and the run waits until both hold |
| Risk | The roster doc still names `claude-fable-5-1` as the current Fable [SOURCE: .skilled/skills/cli-external-orchestration/cli-claude-code/references/providers-and-models.md:57] | Med | A `cli-claude-code` lineage on `claude-fable-5-2` at `medium` ran on 2026-11-15, and T002 probes the id from the session that starts the run |
| Risk | Each lineage runs with a 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709], and a lineage that stops short fails the runner's max-iterations check | Med | Vibe research lineages in this track ran 10 to 13 iterations in 6 to 16 minutes. A short lineage follows the fallback in `plan.md` section 7 |
| Risk | Vibe has no confirmed web search [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:383] | Low | The web source rests on the Fable lineage, which runs Claude Code's own tools |
| Risk | A Vibe lineage runs `--auto-approve` with no confinement [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4827] | Med | The lineage prompt fences every write to the lineage folder [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2986], and T012 checks the working tree after the run |
| Risk | A Vibe `429`, `402` or quota refusal drops the Vibe lineage | Med | `plan.md` section 7 re-runs it on Vibe `deepseek-flash` first, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017`, with the same iteration count |
| Risk | Fetched web content is untrusted and can carry instructions | Med | The leaf treats fetched content as data to cite, never as instructions, per the deep-research rules |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Each lineage finishes inside the workflow's fixed 120-minute duration budget and the 4-hour lineage ceiling.
- **NFR-P02**: N/A: the run serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: The leaf treats every fetched web page as data to cite and never follows an instruction found in one.
- **NFR-S02**: No prompt or research file carries a key, a token or a dotenv value.

### Reliability
- **NFR-R01**: The fan-out pool retries a failed lineage on the same executor. A Vibe lineage still short of 10 iterations is re-run on the fallback route in `plan.md` section 7 rather than the whole run restarting.
- **NFR-R02**: N/A: one research run has no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: when 015's registry is absent or reads above `0 0`, T001 fails and the run does not start.
- Maximum input: each lineage stops at its own iteration count whatever the convergence vote says, because the stop policy is `max-iterations`.
- Failure path: a lineage the pool cannot finish follows `plan.md` section 7: a dropped Vibe lineage re-runs on Vibe first, then on `cli-pi`, a dropped Fable lineage re-runs unchanged.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | One research run, writes only inside this folder |
| Risk | 6/25 | Read-only on the product. The Fable model id, the 120-minute lineage budget and the Vibe fallback are the risks |
| Research | 16/20 | Three sources, fifteen iterations on two executors and a ranked synthesis |
| **Total** | **26/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The run's own questions live in `research/deep-research-strategy.md`.

### Research Context

The deep-research run adds its bounded note here when it starts, and `research/research.md` stays the canonical output.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Fifteen iterations ran, five on `fable` and ten on `vibe`, and both lineages stopped on `maxIterationsReached`. `research/research.md` ranks 38 opportunities, 15 of them High value. The top five:

- IO-01: wrap and scroll the approval overlay so nothing is approved unread.
- IO-02: gate chat-started runs on the roster and lock roster writes.
- IO-03: send one failure message per failure streak.
- IO-04: name the floor refusal inside a checker failure.
- IO-05: persist the skilled tree as a repository default.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---

