---
title: "Feature Specification: Phase 7: graph-teachings-research"
description: "The /deep:loop mode was designed without the graph-engineering studies or their context repos. This phase mines both for small, cited changes to the loop contract, the runner and the command."
trigger_phrases:
  - "graph teachings research"
  - "phase 7 graph teachings research"
  - "deep loop improvement research"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 7: graph-teachings-research

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 7 of 7 |
| **Predecessor** | 006-live-trials |
| **Successor** | None |
| **Handoff Criteria** | A two-wave synthesis and a draft ranking exist, and a fresh final pass can rank from them |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the dynamic loop mode packet. It is research only and changes no file outside this folder.

**Scope Boundary**: Read the loop mode and the graph-engineering sources. Write only inside `007-graph-teachings-research/`.

**Dependencies**:
- The built loop mode: `.skilled/skills/system-deep-loop/deep-loop/` and `.skilled/commands/deep/loop.md`.
- The six graph-engineering studies, `007-expansive-depth-mode` and `reference/01..05` in this worktree.
- The gitignored context repositories, which exist only in the primary checkout.

**Deliverables**:
- The design analysis and research plan in this spec.
- A 20-iteration `/deep:research` run in two waves with a steering step between them.
- A draft ranking in `implementation-summary.md` and a brief for the final synthesis pass.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The `/deep:loop` mode was designed from in-repo evidence only. Its research in `001-research` cited none of the graph-engineering studies or their context repositories, and the live trials in 006 already found two contract gaps the design cannot express.

### Purpose
Find the teachings in past graph-engineering research and its source repositories that improve the loop's operator experience, automation, reliability and effectiveness through small changes, and reject the heavy ones with a cheaper alternative.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Two scratch fixtures under the session scratchpad, run against the worktree runner on 2026-12-10.

```text
$ loop.cjs check --packet list
{"ok":false,"errors":["list shape does not allow after edges"]}
exit=1
$ loop.cjs record --packet rec --item build --status verified --verify-cmd "echo ok" --exit 0
{"ts":"2026-12-10T20:58:15.853Z",...,"item":"build","area":null,"status":"verified","verify":{"cmd":"echo ok","exit":0,"diff_read":false},...}
exit=0
$ loop.cjs status --packet rec
{"shape":"list","cap":3,"round":1,"items_done":1,"items_total":1,"stop":"done","reason":"every item is verified"}
exit=0
```

The `rec` item declares `npm test` as its verify. The runner closed it on `echo ok`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:analysis -->
## Design Analysis

### What the mode is today

`/deep:loop` builds a bounded, verified loop inside the packet that owns the work. Three files hold it:

- A `Loop:` row in the `goal.md` Decisions table names the shape (`list`, `rotation` or `graph`), a round cap and a no-progress exit.
- `loop.md` holds a six-column table (`id`, `after`, `executor`, `mutates`, `evidence bar`, `verify`) and, for a rotation, one `repeat:` line.
- `loop-state.jsonl` is append-only and written only by `loop.cjs record`.

The runner `loop.cjs` has four verbs. `check` validates the contract. `next` returns ready items and returns only one mutating item at a time. `record` appends a row and refuses a `verified` row without `--verify-cmd` and `--exit 0`. `status` picks one stop value in a fixed order: `blocked`, `done`, `no_progress`, `capped`, `continue`. The runner never spawns and never runs a verify command. The orchestrator does both and reports what it ran.

### Gaps found

| ID | Gap | Evidence |
|----|-----|----------|
| G1 | A list cannot carry a hidden prerequisite, because the list shape forbids `after` edges and a graph needs at least one. | 006 contracts-run defect 1; the measured `check` above |
| G2 | An item that is itself a convergence loop has no bound and no state. The contract has no child or nested loop. | 006 contracts-run defect 2 |
| G3 | The cap and the no-progress exit apply only to rotations. A list or graph never stops on `capped` or `no_progress`, and one `failed` row blocks the whole loop with no retry budget. | `loop.cjs` `getStatus` |
| G4 | `record` trusts the caller. `--verify-cmd` need not match the declared verify, the exit code is self-reported, and the trials wrote prose in the verify column. | measured `record` above; 006 bots trials |
| G5 | One writer per worktree holds only while one orchestrator calls `next`. Nothing records that an item was dispatched, so a crash or a second session can dispatch it again. | `loop.cjs` `getReadyItems` |
| G6 | State rows carry no contract fingerprint. Editing `loop.md` mid-run silently changes what old rows mean. | `loop-contract.md` state fields |
| G7 | The evidence bar is free text that nothing checks, and findings are only `p0`, `p1` and `fixed`, all self-reported. | `loop-contract.md`; run-2 rows |
| G8 | The only budget is a round cap. There is no per-item attempt limit and no wall-clock limit. | `loop-contract.md` |
| G9 | The operator authors the goal row and the six-column table by hand, and `status` gives counts, not the open items. | `deep-loop.yaml` `step_draft_packet` |

### Open questions the design leaves

- Should the three shapes collapse into one, items with optional `after` and an optional `repeat`?
- Should the runner run the declared verify itself, or keep "never spawns" and bind the recorded command to the declared one?
- Is a dispatched or claimed row needed, or is the single-orchestrator rule enough?
- How should a child loop report its stop to the parent item?
<!-- /ANCHOR:analysis -->

---

<!-- ANCHOR:research-plan -->
## Research Plan

### Objective
Mine the graph-engineering studies and their context repositories for teachings that improve `/deep:loop` through small changes to `loop-contract.md`, `loop.cjs` or the command, and reject heavy machinery with a named cheaper alternative.

### Operator priorities (every iteration applies them)
Weigh each candidate on four axes:
1. **Operator UX**: fewer steps, clearer output, less to author by hand.
2. **Automation**: the loop drafts, runs and stops itself with less operator effort.
3. **Reliability**: correct stops, no lost or wrong state, safe repair.
4. **Effectiveness**: real loops finish better.

**Anti-overengineering rule.** Overengineering is a reason to reject. Adopt a teaching only when a small change to the contract, the runner or the command delivers its value. A new file, layer, schema or dependency needs a concrete failure it prevents in our loops. Prefer deleting or simplifying over adding. Authority planes, event-sourced ledgers, belief settlement, policy compilers and the P1-P8 schemas are rejected by default unless a small slice of them earns its place. Every recommendation names its rough cost in lines or files.

### Sources
1. Tracked studies under `specs/system-deep-loop/loop-architecture/002-graph-engineering/`: `context-index.md`, `handover.md`, `001-agent-swarms`, `002-graphene-main`, `003-graph-arch`, `004-graph-engineering-master`, `005-noaa-paper-and-blog-theory`, `006-cross-study-integration` (each with `research/findings-plain-language.md`, `research/research.md` and, from 002, `research/verification-deepseek-v4-pro.md`), `007-expansive-depth-mode` and `reference/01..05`.
2. Context repositories, read in place by absolute path: `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/` with `agent-swarms`, `blog-posts`, `graph-arch`, `graph-engineering-master`, `graphene-main` and `research-paper`.

### Questions

| ID | Question | Gap | Primary sources |
|----|----------|-----|-----------------|
| Q1 | How do graph engines model a node that is itself a loop or sub-run, and what is the smallest contract change that bounds a child loop and closes the parent item on the child's stop? | G2 | `graphene-main`, `agent-swarms` repo, studies 001 and 002 |
| Q2 | Should list, rotation and graph collapse into one shape with optional `after` and `repeat`, and how do the sources express prerequisites and rotations? | G1 | `reference/02`, `reference/05`, blog posts, study 003 |
| Q3 | Which stop and convergence rules in the sources beat our five stop values, including no-progress and caps for lists and graphs and a retry budget before `blocked`? | G3, G8 | study 005, `research-paper`, blog posts on self-correcting loops, `007-expansive-depth-mode` |
| Q4 | What does event-sourced state with replay buy over our latest-row-wins jsonl, and what minimal fields (contract fingerprint, run id, schema version) prevent wrong state after a `loop.md` edit or restart? | G6 | study 002, `graphene-main` repo |
| Q5 | How do claim-and-fence and leases compare with our one-writer rule, and is a dispatched row the cheapest fix for double dispatch after a crash? | G5 | study 002, study 003, `graph-arch` repo |
| Q6 | How do typed iteration returns and checked evidence bars apply to `record`, and how should "a proposal is never permission" bind the recorded verify to the declared one? | G4, G7 | study 005, study 006, eval-engineering blog post |
| Q7 | Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop? | G8 | study 003, `graph-arch` repo, study 006 |
| Q8 | Which contract validations and mutant tests from governance and harness research would catch bad contracts at `check` time, such as prose verify cells or a cap that does nothing? | G4, G9 | study 003, study 005, `graph-arch` bench |
| Q9 | How do the sources let an operator author and run a loop with less effort: generated loop tables, templates, compact status with open items, resume? | G9 | blog posts, `agent-swarms` repo, `graph-engineering-master` repo, `reference/04` |
| Q10 | Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? | all | study 004, study 006, `reference/01` and `reference/02`, `context-index.md`, `handover.md` |

### Run shape
- Wave 1: `/deep:research:auto`, 10 iterations, `--stop-policy=max-iterations`, executor `cli-opencode` with `opencode-go/deepseek-v4.1-flash` at effort max.
- Steering: the orchestrator copies the wave 1 synthesis to `research/synthesis-wave-1.md` and writes `research/steering-wave-2.md` with the settled points, the gaps and a supplementary question list.
- Wave 2: the same lineage extended with `--extend=10`, steered by `steering-wave-2.md`.
- Wave 1 and wave 2 together cite every one of the six studies and the context repositories.
<!-- /ANCHOR:research-plan -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Analyze the current loop mode and record its gaps and open questions.
- Run the 20-iteration two-wave research with DeepSeek V4.1 Flash on the opencode-go route.
- Spot-check cited path and line claims in the synthesis and correct wrong ones.
- Draft a ranked improvement list with cost, four-axis rating and verdict.

### Out of Scope
- Editing the loop skill, runner or command - this phase only recommends; a later phase builds.
- Editing other 008 phases or the run-2 trial - another session owns them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `007-graph-teachings-research/spec.md` | Modify | Analysis and research plan |
| `007-graph-teachings-research/research/` | Create | Research run state, iterations and syntheses |
| `007-graph-teachings-research/implementation-summary.md` | Modify | Draft ranked recommendations |
| `007-graph-teachings-research/tasks.md`, `plan.md` | Modify | Tasks and plan with evidence |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Twenty iterations run on the opencode-go DeepSeek route | `research/deep-research-state.jsonl` holds 20 iteration records with that executor |
| REQ-002 | Each recommendation has a source, a cost and a verdict | Every ranked entry in `implementation-summary.md` names a path and line, a cost and adopt-now, adopt-later or reject |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | The two waves cite all six studies and the context repositories | `rg` over the iterations finds a citation for each study folder and the context path |
| REQ-004 | Cited lines are spot-checked | At least five path and line claims are checked against the files and wrong ones are corrected |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `research/synthesis-wave-1.md`, `research/steering-wave-2.md`, `research/synthesis-initial-final.md` and `research/final-pass-brief.md` exist.
- **SC-002**: `validate.sh --strict` on this folder prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The opencode-go route for DeepSeek V4.1 Flash | No iterations run | A one-turn smoke test passed before the run. On an auth, quota or access error the run stops and reports instead of switching provider |
| Risk | The workflow's 120-minute duration budget ends a wave early | Med | Wave 2 uses `--extend`, which raises the budget, and the iteration count is checked before steering |
| Risk | Workers cite lines that do not exist | Med | The orchestrator spot-checks citations before the ranking |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None blocking. The ten questions in the Research Plan are the scope of this phase.
- Research topic: graph-engineering teachings that improve the deep loop mode through small changes.

### Research Context
Deep research for this topic is complete, and `research/research.md` is the canonical final synthesis.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Findings synced from `research/research.md`, which remains the source of truth.

- No graph runtime is adopted. The P1-P8 artifacts are unimplemented, and the runner's serial `graph` shape is a staged loop, not graph engineering.
- Adopt now, each preventing a failure seen in a 006 trial: a verify must exit nonzero when its evidence bar is unmet, the command never writes a missing findings count as zero, one rotation-iff-repeat rule replaces five shape branches, `--diff-read` is deleted, and a cycle inside one item becomes a child loop closed by `status` piped to `grep -q '"stop":"done"'`.
- Adopt later, each with the failure that would promote it: `next` printing `reason`, open items in `status`, `status --expect`, one retry before `blocked`, a warn-only contract digest, a claim marker, a derived verify command, intake questions and the remaining contract sentences.
- Rejected: verify equality, an optional cap for lists and graphs, a `Within:` deadline, and the heavy graph machinery listed in `research/research.md` section 7.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
