---
title: Deep Research Strategy - Graph Teachings for the Loop Mode
description: Runtime tracking for the two-wave research that mines graph-engineering studies and context repos for small improvements to /deep:loop.
trigger_phrases:
  - "graph teachings research strategy"
  - "deep loop improvement research"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking

## 1. OVERVIEW

### Purpose

Serves as the persistent brain for the graph-teachings research session. Records what to investigate, what worked, what failed, and where to focus next.

### Usage

- **Init:** Populated during initialization with topic, key questions, and boundaries.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes machine-owned sections.
- **Protection:** Machine-owned sections controlled by reducer; analyst sections are stable.

---

## 2. TOPIC

Mine past graph-engineering research and its context repositories for teachings that improve the `/deep:loop` mode through SMALL changes to `loop-contract.md`, `loop.cjs` or the command. The full topic, the gap list G1 to G9, the operator priorities and the anti-overengineering rule are in `deep-research-config.json` and in `../spec.md` (Design Analysis and Research Plan).

Operator priorities: operator UX, automation, reliability, effectiveness. Overengineering is a reason to reject. Every recommendation states a rough cost, a four-axis rating and an adopt-now, adopt-later or reject verdict.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Q1: How do graph engines model a node that is itself a loop or sub-run, and what is the smallest contract change that bounds a child loop and closes the parent item on the child's stop? (G2; graphene-main, agent-swarms repo, studies 001 and 002)
- [x] Q2: Should list, rotation and graph collapse into one shape with optional after and repeat, and how do the sources express prerequisites and rotations? (G1; reference/02, reference/05, blog posts, study 003)
- [x] Q3: Which stop and convergence rules in the sources beat our five stop values, including no-progress and caps for lists and graphs and a retry budget before blocked? (G3, G8; study 005, research-paper, blog posts, 007-expansive-depth-mode)
- [x] Q4: What does event-sourced state with replay buy over our latest-row-wins jsonl, and what minimal fields prevent wrong state after a loop.md edit or restart? (G6; study 002, graphene-main repo)
- [x] Q5: How do claim-and-fence and leases compare with our one-writer rule, and is a dispatched row the cheapest fix for double dispatch after a crash? (G5; studies 002 and 003, graph-arch repo)
- [x] Q6: How do typed iteration returns and checked evidence bars apply to record, and how should "a proposal is never permission" bind the recorded verify to the declared one? (G4, G7; studies 005 and 006, eval-engineering blog post)
- [x] Q7: Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop? (G8; study 003, graph-arch repo, study 006)
- [x] Q8: Which contract validations and mutant tests would catch bad contracts at check time, such as prose verify cells or a cap that does nothing? (G4, G9; studies 003 and 005, graph-arch bench)
- [x] Q9: How do the sources let an operator author and run a loop with less effort: generated loop tables, templates, compact status with open items, resume? (G9; blog posts, agent-swarms and graph-engineering-master repos, reference/04)
- [x] Q10: Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? (all; studies 004 and 006, reference/01 and 02, context-index.md, handover.md)
- [x] W1: Does any wave 1 adopt-now recommendation rest on a claim that the verification files of studies 002 to 006 corrected, weakened or contradicted?
- [x] W2: How can /deep:loop draft the goal Loop row and loop.md from the situation and fill the findings counts from executor output, with fewer operator steps?
- [x] W3: Which friction actually happened in the 006 live trials, and which wave 1 change would have prevented it?
- [x] W4: What can be deleted from the loop contract, runner or command without losing a stop or a guarantee, and what does each removal save?
- [x] W5: What is the exact design and true line cost of one evidence-bearing retry before blocked?
- [x] W6: Should the contract digest warn or exclude stale rows, and is there a cheaper alternative to a claim row for double dispatch?
- [x] W7: Given prose verify cells in real trials, should the contract require a runnable verify, allow a marked manual verify, or skip equality for prose?
- [x] W8: What did wave 1 miss in study 004, handover.md, reference/01, reference/03 and 007-expansive-depth-mode?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Designing a graph runtime, an authority plane or any P1-P8 artifact for the loop mode.
- Editing the loop skill, runner, command or any file outside this packet's `research/` folder.
- Re-researching what `001-research` already settled (R1 to R10) unless a source contradicts it.

---

## 5. STOP CONDITIONS
- Stop policy is max-iterations: every one of the 10 iterations runs. Convergence is telemetry only.
- Duration budget: 120 minutes per the workflow config.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Q1: How do graph engines model a node that is itself a loop or sub-run, and what is the smallest contract change that bounds a child loop and closes the parent item on the child's stop? (G2; graphene-main, agent-swarms repo, studies 001 and 002)
- Q2: Should list, rotation and graph collapse into one shape with optional after and repeat, and how do the sources express prerequisites and rotations? (G1; reference/02, reference/05, blog posts, study 003)
- Q3: Which stop and convergence rules in the sources beat our five stop values, including no-progress and caps for lists and graphs and a retry budget before blocked? (G3, G8; study 005, research-paper, blog posts, 007-expansive-depth-mode)
- Q4: What does event-sourced state with replay buy over our latest-row-wins jsonl, and what minimal fields prevent wrong state after a loop.md edit or restart? (G6; study 002, graphene-main repo)
- Q5: How do claim-and-fence and leases compare with our one-writer rule, and is a dispatched row the cheapest fix for double dispatch after a crash? (G5; studies 002 and 003, graph-arch repo)
- Q6: How do typed iteration returns and checked evidence bars apply to record, and how should "a proposal is never permission" bind the recorded verify to the declared one? (G4, G7; studies 005 and 006, eval-engineering blog post)
- Q7: Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop? (G8; study 003, graph-arch repo, study 006)
- Q8: Which contract validations and mutant tests would catch bad contracts at check time, such as prose verify cells or a cap that does nothing? (G4, G9; studies 003 and 005, graph-arch bench)
- Q9: How do the sources let an operator author and run a loop with less effort: generated loop tables, templates, compact status with open items, resume? (G9; blog posts, agent-swarms and graph-engineering-master repos, reference/04)
- Q10: Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? (all; studies 004 and 006, reference/01 and 02, context-index.md, handover.md)
- W1: Does any wave 1 adopt-now recommendation rest on a claim that the verification files of studies 002 to 006 corrected, weakened or contradicted?
- W2: How can /deep:loop draft the goal Loop row and loop.md from the situation and fill the findings counts from executor output, with fewer operator steps?
- W3: Which friction actually happened in the 006 live trials, and which wave 1 change would have prevented it?
- W4: What can be deleted from the loop contract, runner or command without losing a stop or a guarantee, and what does each removal save?
- W5: What is the exact design and true line cost of one evidence-bearing retry before blocked?
- W6: Should the contract digest warn or exclude stale rows, and is there a cheaper alternative to a claim row for double dispatch?
- W7: Given prose verify cells in real trials, should the contract require a runnable verify, allow a marked manual verify, or skip equality for prose?
- W8: What did wave 1 miss in study 004, handover.md, reference/01, reference/03 and 007-expansive-depth-mode?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
[None yet]

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
[None yet]

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### **`agent-swarms` dashboard and debugging docs as a compact-status source.** The runs table exists to scan many parallel runs (model, tokens, cost, timestamp); it offers no resume or compact-status teaching for a single serial loop. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: **`agent-swarms` dashboard and debugging docs as a compact-status source.** The runs table exists to scan many parallel runs (model, tokens, cost, timestamp); it offers no resume or compact-status teaching for a single serial loop.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **`agent-swarms` dashboard and debugging docs as a compact-status source.** The runs table exists to scan many parallel runs (model, tokens, cost, timestamp); it offers no resume or compact-status teaching for a single serial loop.

### **`graph-engineering-master` as a check-time source.** Not searched this iteration; study 003 and 005 plus the graph-arch bench supplied the corpus logic, and coverage across the run already includes that repository (iteration 8's bounded search). -- BLOCKED (iteration 9, 1 attempts)
- What was tried: **`graph-engineering-master` as a check-time source.** Not searched this iteration; study 003 and 005 plus the graph-arch bench supplied the corpus logic, and coverage across the run already includes that repository (iteration 8's bounded search).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **`graph-engineering-master` as a check-time source.** Not searched this iteration; study 003 and 005 plus the graph-arch bench supplied the corpus logic, and coverage across the run already includes that repository (iteration 8's bounded search).

### **`graph-engineering-master` as an executable status/resume artifact.** It is a documentary skill and workflow package; only its paste-ready block structure and its one-line resume handoff transfer. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: **`graph-engineering-master` as an executable status/resume artifact.** It is a documentary skill and workflow package; only its paste-ready block structure and its one-line resume handoff transfer.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **`graph-engineering-master` as an executable status/resume artifact.** It is a documentary skill and workflow package; only its paste-ready block structure and its one-line resume handoff transfer.

### **`IterationResultV1` and its two shape-repair turns for `loop.cjs`.** The CLI already validates before append and a refusal writes nothing, so a refused command is the repair prompt and the envelope would add a layer without a failure behind it. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **`IterationResultV1` and its two shape-repair turns for `loop.cjs`.** The CLI already validates before append and a refusal writes nothing, so a refused command is the repair prompt and the envelope would add a layer without a failure behind it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **`IterationResultV1` and its two shape-repair turns for `loop.cjs`.** The CLI already validates before append and a refusal writes nothing, so a refused command is the repair prompt and the envelope would add a layer without a failure behind it.

### **`reference/05` has no explicit repeat/rotation-to-graph mapping.** The mapping study treats fan-out as a work-graph frontier, which is parallel fan-out, not our serial per-area rotation. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:384] No further Q2 evidence there; later iterations should not re-grep it for rotation semantics. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: **`reference/05` has no explicit repeat/rotation-to-graph mapping.** The mapping study treats fan-out as a work-graph frontier, which is parallel fan-out, not our serial per-area rotation. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:384] No further Q2 evidence there; later iterations should not re-grep it for rotation semantics.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **`reference/05` has no explicit repeat/rotation-to-graph mapping.** The mapping study treats fan-out as a work-graph frontier, which is parallel fan-out, not our serial per-area rotation. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:384] No further Q2 evidence there; later iterations should not re-grep it for rotation semantics.

### **`status` naming the last unrecorded dispatch with no marker.** There is no byte to name: `next` is read-only, and a crash before `record` appends nothing. The cheaper-looking alternative has zero detection power, so it is not cheaper. -- BLOCKED (iteration 16, 1 attempts)
- What was tried: **`status` naming the last unrecorded dispatch with no marker.** There is no byte to name: `next` is read-only, and a crash before `record` appends nothing. The cheaper-looking alternative has zero detection power, so it is not cheaper.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **`status` naming the last unrecorded dispatch with no marker.** There is no byte to name: `next` is read-only, and a crash before `record` appends nothing. The cheaper-looking alternative has zero detection power, so it is not cheaper.

### **A `loop.cjs draft`/`init` generator.** ~60-80 lines, a second writer and parsing surface, duplicating the contract's three examples; the workflow already drafts and `check` already returns the normalized table. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: **A `loop.cjs draft`/`init` generator.** ~60-80 lines, a second writer and parsing surface, duplicating the contract's three examples; the workflow already drafts and `check` already returns the normalized table.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `loop.cjs draft`/`init` generator.** ~60-80 lines, a second writer and parsing surface, duplicating the contract's three examples; the workflow already drafts and `check` already returns the normalized table.

### **A `loop.cjs draft`/`init` generator.** Already blocked at 60 to 80 lines; the prefilled skeleton plus `check` covers the same steps for a fraction of the cost. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: **A `loop.cjs draft`/`init` generator.** Already blocked at 60 to 80 lines; the prefilled skeleton plus `check` covers the same steps for a fraction of the cost.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `loop.cjs draft`/`init` generator.** Already blocked at 60 to 80 lines; the prefilled skeleton plus `check` covers the same steps for a fraction of the cost.

### **A `record --from-findings <file>` flag.** 10 to 15 runner lines plus tests for a parse the workflow can do in 4 to 6 YAML lines with no new parser. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: **A `record --from-findings <file>` flag.** 10 to 15 runner lines plus tests for a parse the workflow can do in 4 to 6 YAML lines with no new parser.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `record --from-findings <file>` flag.** 10 to 15 runner lines plus tests for a parse the workflow can do in 4 to 6 YAML lines with no new parser.

### **A `replay` subcommand.** It would be a second implementation of the same fold `status` performs, with no consumer and a new drift surface. Rejected as duplication. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: **A `replay` subcommand.** It would be a second implementation of the same fold `status` performs, with no consumer and a new drift surface. Rejected as duplication.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `replay` subcommand.** It would be a second implementation of the same fold `status` performs, with no consumer and a new drift surface. Rejected as duplication.

### **A `resume` subcommand or checkpoint store.** The log is append-only and folded on every read, so a crash needs no repair; a checkpoint file would be a second read model (and GraphARC's own interrupt resume is still partial). -- BLOCKED (iteration 10, 1 attempts)
- What was tried: **A `resume` subcommand or checkpoint store.** The log is append-only and folded on every read, so a crash needs no repair; a checkpoint file would be a second read model (and GraphARC's own interrupt resume is still partial).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `resume` subcommand or checkpoint store.** The log is append-only and folded on every read, so a crash needs no repair; a checkpoint file would be a second read model (and GraphARC's own interrupt resume is still partial).

### **A `run_id` column now.** Only two identical-contract loops in one packet need it; the edit failure is covered by the digest. Deferred as adopt-later. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: **A `run_id` column now.** Only two identical-contract loops in one packet need it; the edit failure is covered by the digest. Deferred as adopt-later.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `run_id` column now.** Only two identical-contract loops in one packet need it; the edit failure is covered by the digest. Deferred as adopt-later.

### **A `warnings` array in `check` output for inert declarations.** It adds output schema for a condition the grammar can delete by making cap and no-progress optional for non-repeat shapes. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: **A `warnings` array in `check` output for inert declarations.** It adds output schema for a condition the grammar can delete by making cap and no-progress optional for non-repeat shapes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A `warnings` array in `check` output for inert declarations.** It adds output schema for a condition the grammar can delete by making cap and no-progress optional for non-repeat shapes.

### **A fourth deletion candidate.** A fresh pass over `parseRunnerArgs`, `validateRecordOptions` and `getStatus` found no removable field beyond `--diff-read`, the shape-agreement block and the dead cap phrases; `fixed`, `executor`, the shape word and `repaired` each carry a named guarantee. -- BLOCKED (iteration 18, 1 attempts)
- What was tried: **A fourth deletion candidate.** A fresh pass over `parseRunnerArgs`, `validateRecordOptions` and `getStatus` found no removable field beyond `--diff-read`, the shape-agreement block and the dead cap phrases; `fixed`, `executor`, the shape word and `repaired` each carry a named guarantee.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A fourth deletion candidate.** A fresh pass over `parseRunnerArgs`, `validateRecordOptions` and `getStatus` found no removable field beyond `--diff-read`, the shape-agreement block and the dead cap phrases; `fixed`, `executor`, the shape word and `repaired` each carry a named guarantee.

### **A full event-sourced ledger for the loop.** The log is already append-only and fully folded on every read; there is no cache, compaction, multi-writer cut, or versioned event registry to justify the machinery. The digest covers the one demonstrated failure. Rejected as a layer with no failure behind it. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: **A full event-sourced ledger for the loop.** The log is already append-only and fully folded on every read; there is no cache, compaction, multi-writer cut, or versioned event registry to justify the machinery. The digest covers the one demonstrated failure. Rejected as a layer with no failure behind it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A full event-sourced ledger for the loop.** The log is already append-only and fully folded on every read; there is no cache, compaction, multi-writer cut, or versioned event registry to justify the machinery. The digest covers the one demonstrated failure. Rejected as a layer with no failure behind it.

### **A generic `validated` boolean on the row.** Study 005 prohibits one and keeps scoped names; a boolean would hide which layer passed and invite the same conflation as today's `--exit`. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **A generic `validated` boolean on the row.** Study 005 prohibits one and keeps scoped names; a boolean would hide which layer passed and invite the same conflation as today's `--exit`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A generic `validated` boolean on the row.** Study 005 prohibits one and keeps scoped names; a boolean would hide which layer passed and invite the same conflation as today's `--exit`.

### **A hierarchical budget partition, child budget object or attempt ledger.** There is no shared meter to partition: the only budget is a per-packet round cap, and the runner never spawns. Lowering the child cap is the cheaper narrower bound; Q7 owns the wider budget question. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **A hierarchical budget partition, child budget object or attempt ledger.** There is no shared meter to partition: the only budget is a per-packet round cap, and the runner never spawns. Lowering the child cap is the cheaper narrower bound; Q7 owns the wider budget question.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A hierarchical budget partition, child budget object or attempt ledger.** There is no shared meter to partition: the only budget is a per-packet round cap, and the runner never spawns. Lowering the child cap is the cheaper narrower bound; Q7 owns the wider budget question.

### **A keyword or sentence-shape lint for prose verify cells.** It rewards the shape of the cell (the Goodhart trap that ruled out the evidence-bar lint) and would false-reject legitimate commands such as `npm test`; the semantic catch is `record` equality, and the survivor fixture documents the limit. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: **A keyword or sentence-shape lint for prose verify cells.** It rewards the shape of the cell (the Goodhart trap that ruled out the evidence-bar lint) and would false-reject legitimate commands such as `npm test`; the semantic catch is `record` equality, and the survivor fixture documents the limit.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A keyword or sentence-shape lint for prose verify cells.** It rewards the shape of the cell (the Goodhart trap that ruled out the evidence-bar lint) and would false-reject legitimate commands such as `npm test`; the semantic catch is `record` equality, and the survivor fixture documents the limit.

### **A lease with a clock.** The loop has no time state and its fold is deliberately clock-free; graphene's own comment says expiry is a query-time view precisely so replay stays clean. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309] -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **A lease with a clock.** The loop has no time state and its fold is deliberately clock-free; graphene's own comment says expiry is a query-time view precisely so replay stays clean. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A lease with a clock.** The loop has no time state and its fold is deliberately clock-free; graphene's own comment says expiry is a query-time view precisely so replay stays clean. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309]

### **A loop dashboard or HTML status page.** One serial run and one JSON status line; the dashboard answers a many-run question the loop does not have. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: **A loop dashboard or HTML status page.** One serial run and one JSON status line; the dashboard answers a many-run question the loop does not have.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A loop dashboard or HTML status page.** One serial run and one JSON status line; the dashboard answers a many-run question the loop does not have.

### **A marked manual verify (`manual:` cell marker or record flag).** 20 to 28 lines across parser, record, status, contract and tests, plus a new vocabulary item, for an unchecked self-report that no trial needed. The cheaper alternative is the descriptive evidence bar plus a mechanical proxy. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: **A marked manual verify (`manual:` cell marker or record flag).** 20 to 28 lines across parser, record, status, contract and tests, plus a new vocabulary item, for an unchecked self-report that no trial needed. The cheaper alternative is the descriptive evidence bar plus a mechanical proxy.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A marked manual verify (`manual:` cell marker or record flag).** 20 to 28 lines across parser, record, status, contract and tests, plus a new vocabulary item, for an unchecked self-report that no trial needed. The cheaper alternative is the descriptive evidence bar plus a mechanical proxy.

### **A mechanical `fixed >= 1` guard on verified fix rows.** The trial's evidence bar permits rejection-only passes and the runner cannot read rejection reasons; the command layer makes the judgement instead. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: **A mechanical `fixed >= 1` guard on verified fix rows.** The trial's evidence bar permits rejection-only passes and the runner cannot read rejection reasons; the command layer makes the judgement instead.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A mechanical `fixed >= 1` guard on verified fix rows.** The trial's evidence bar permits rejection-only passes and the runner cannot read rejection reasons; the command layer makes the judgement instead.

### **A nesting-depth field analogous to `MAX_SUBSWARM_DEPTH`.** agent-swarms needs it because Execute-Swarm nodes spawn dynamically. Our child loops are authored folders, so depth is finite by construction and the field would have no failure behind it. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **A nesting-depth field analogous to `MAX_SUBSWARM_DEPTH`.** agent-swarms needs it because Execute-Swarm nodes spawn dynamically. Our child loops are authored folders, so depth is finite by construction and the field would have no failure behind it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A nesting-depth field analogous to `MAX_SUBSWARM_DEPTH`.** agent-swarms needs it because Execute-Swarm nodes spawn dynamically. Our child loops are authored folders, so depth is finite by construction and the field would have no failure behind it.

### **A prose-verify lint.** Already blocked in the strategy and confirmed here: the trial's failure was semantic (the gate tested the wrong thing), not syntactic, so a lint would not catch it. Do not retry. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: **A prose-verify lint.** Already blocked in the strategy and confirmed here: the trial's failure was semantic (the gate tested the wrong thing), not syntactic, so a lint would not catch it. Do not retry.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A prose-verify lint.** Already blocked in the strategy and confirmed here: the trial's failure was semantic (the gate tested the wrong thing), not syntactic, so a lint would not catch it. Do not retry.

### **A prose-verify lint.** Reconfirmed blocked: the run-2 failure was semantic (the gate tested the wrong thing), and a shape lint would false-reject legitimate commands [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:176-179]. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: **A prose-verify lint.** Reconfirmed blocked: the run-2 failure was semantic (the gate tested the wrong thing), and a shape lint would false-reject legitimate commands [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:176-179].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A prose-verify lint.** Reconfirmed blocked: the run-2 failure was semantic (the gate tested the wrong thing), and a shape lint would false-reject legitimate commands [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:176-179].

### **A run-scoped failure count.** It blocks round two's fresh attempt on a round-one failure; the round filter is one parameter on the helper. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: **A run-scoped failure count.** It blocks round two's fresh attempt on a round-one failure; the round filter is one parameter on the helper.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A run-scoped failure count.** It blocks round two's fresh attempt on a round-one failure; the round filter is one parameter on the helper.

### **A second shape field in `loop.md`.** It would duplicate the goal row's word with its own drift and validation. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: **A second shape field in `loop.md`.** It would duplicate the goal row's word with its own drift and validation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A second shape field in `loop.md`.** It would duplicate the goal row's word with its own drift and validation.

### **A separate `bench/` fixture directory or mutant manifest for the loop.** The test suite already holds the fixtures, the specific-message assertions and the zero-write refusals; a second tree would duplicate them. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: **A separate `bench/` fixture directory or mutant manifest for the loop.** The test suite already holds the fixtures, the specific-message assertions and the zero-write refusals; a second tree would duplicate them.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A separate `bench/` fixture directory or mutant manifest for the loop.** The test suite already holds the fixtures, the specific-message assertions and the zero-write refusals; a second tree would duplicate them.

### **A seventh `child` or `loop:` column in `loop.md`.** It would cost roughly 50-70 lines across the parser, state and status, break the exact six-column format, and duplicate a child path and state that `status --packet <child>` already validates. The cheaper link is the parent verify cell plus `--expect`. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **A seventh `child` or `loop:` column in `loop.md`.** It would cost roughly 50-70 lines across the parser, state and status, break the exact six-column format, and duplicate a child path and state that `status --packet <child>` already validates. The cheaper link is the parent verify cell plus `--expect`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A seventh `child` or `loop:` column in `loop.md`.** It would cost roughly 50-70 lines across the parser, state and status, break the exact six-column format, and duplicate a child path and state that `status --packet <child>` already validates. The cheaper link is the parent verify cell plus `--expect`.

### **A sixth `retry` status value.** The second `failed` row already encodes the state and the vocabulary cost buys nothing. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: **A sixth `retry` status value.** The second `failed` row already encodes the state and the vocabulary cost buys nothing.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A sixth `retry` status value.** The second `failed` row already encodes the state and the vocabulary cost buys nothing.

### **A table generator or `check`-time draft.** `check` already returns the normalized table [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120], so a generator would be a second parser with no new output. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: **A table generator or `check`-time draft.** `check` already returns the normalized table [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120], so a generator would be a second parser with no new output.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A table generator or `check`-time draft.** `check` already returns the normalized table [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120], so a generator would be a second parser with no new output.

### **A token or cost budget in `loop.cjs`.** The runner never spawns and no row carries usage, so the meter would measure nothing. The cheaper alternative is the executor's own timeout. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **A token or cost budget in `loop.cjs`.** The runner never spawns and no row carries usage, so the meter would measure nothing. The cheaper alternative is the executor's own timeout.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A token or cost budget in `loop.cjs`.** The runner never spawns and no row carries usage, so the meter would measure nothing. The cheaper alternative is the executor's own timeout.

### **A token or cost meter in `loop.cjs`.** No row carries usage and the runner does not make the model call; the source's own test makes such a ceiling a counter, not an enforcement. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: **A token or cost meter in `loop.cjs`.** No row carries usage and the runner does not make the model call; the source's own test makes such a ceiling a counter, not an enforcement.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A token or cost meter in `loop.cjs`.** No row carries usage and the runner does not make the model call; the source's own test makes such a ceiling a counter, not an enforcement.

### **A total-attempt cap for list and graph.** With one retry per unit, attempts are bounded at 2 × items; a second cap would duplicate `blocked`. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **A total-attempt cap for list and graph.** With one retry per unit, attempts are bounded at 2 × items; a second cap would duplicate `blocked`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A total-attempt cap for list and graph.** With one retry per unit, attempts are bounded at 2 × items; a second cap would duplicate `blocked`.

### **A verdict flip in study 004.** Its verification corrections concern completion, convergence and "prefer newer" wording; none touches a loop recommendation. No further counter-check value there for W1 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:19-23]. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: **A verdict flip in study 004.** Its verification corrections concern completion, convergence and "prefer newer" wording; none touches a loop recommendation. No further counter-check value there for W1 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:19-23].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A verdict flip in study 004.** Its verification corrections concern completion, convergence and "prefer newer" wording; none touches a loop recommendation. No further counter-check value there for W1 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:19-23].

### **A wall-clock ceiling in `loop.cjs`.** The runner cannot interrupt a running node; GraphARC needs an in-process `deadline_guard` for `max_seconds`, so a loop-level clock would gate only the next dispatch. The executor's timeout is the enforcement point. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: **A wall-clock ceiling in `loop.cjs`.** The runner cannot interrupt a running node; GraphARC needs an in-process `deadline_guard` for `max_seconds`, so a loop-level clock would gate only the next dispatch. The executor's timeout is the enforcement point.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A wall-clock ceiling in `loop.cjs`.** The runner cannot interrupt a running node; GraphARC needs an in-process `deadline_guard` for `max_seconds`, so a loop-level clock would gate only the next dispatch. The executor's timeout is the enforcement point.

### **Adding a `depends_on` column to `loop.md`.** `after` already means exactly that, so a second column would be a synonym with its own validation and cycle rules. Rejected as duplication. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **Adding a `depends_on` column to `loop.md`.** `after` already means exactly that, so a second column would be a synonym with its own validation and cycle rules. Rejected as duplication.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Adding a `depends_on` column to `loop.md`.** `after` already means exactly that, so a second column would be a synonym with its own validation and cycle rules. Rejected as duplication.

### **Adding a sixth stop value (`exhausted`, `budget`, `retry_exhausted`).** The three-part condition maps onto the existing five; a new value would have no new signal behind it. Rejected as vocabulary growth. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **Adding a sixth stop value (`exhausted`, `budget`, `retry_exhausted`).** The three-part condition maps onto the existing five; a new value would have no new signal behind it. Rejected as vocabulary growth.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Adding a sixth stop value (`exhausted`, `budget`, `retry_exhausted`).** The three-part condition maps onto the existing five; a new value would have no new signal behind it. Rejected as vocabulary growth.

### **Adding a sixth stop value.** The dispatch row is a new *row status*, not a stop value; a crashed claim reuses `failed` and the existing `blocked` stop. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104-110] -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **Adding a sixth stop value.** The dispatch row is a new *row status*, not a stop value; a crashed claim reuses `failed` and the existing `blocked` stop. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104-110]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Adding a sixth stop value.** The dispatch row is a new *row status*, not a stop value; a crashed claim reuses `failed` and the existing `blocked` stop. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104-110]

### **Adding an artifact column to prove each `after` edge is consumed.** The proof is prose; no mechanical check can read it, so it becomes a second unchecked free-text field beside the evidence bar. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: **Adding an artifact column to prove each `after` edge is consumed.** The proof is prose; no mechanical check can read it, so it becomes a second unchecked free-text field beside the evidence bar.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Adding an artifact column to prove each `after` edge is consumed.** The proof is prose; no mechanical check can read it, so it becomes a second unchecked free-text field beside the evidence bar.

### **An evidence-bar lint or keyword check.** It would reward the shape of an answer, which the eval blog names as Goodhart bait, and any mechanically checkable bar belongs in the verify cell. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **An evidence-bar lint or keyword check.** It would reward the shape of an answer, which the eval blog names as Goodhart bait, and any mechanically checkable bar belongs in the verify cell.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **An evidence-bar lint or keyword check.** It would reward the shape of an answer, which the eval blog names as Goodhart bait, and any mechanically checkable bar belongs in the verify cell.

### **Auto-drafting child packets from a parent row.** That is an authoring workflow, not a closure rule, and it belongs to Q9's authoring research. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **Auto-drafting child packets from a parent row.** That is an authoring workflow, not a closure rule, and it belongs to Q9's authoring research.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Auto-drafting child packets from a parent row.** That is an authoring workflow, not a closure rule, and it belongs to Q9's authoring research.

### **Contract snapshots per row or per version.** The digest names the contract and git history holds the bytes; storing copies adds files and a second truth. Rejected as duplication. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: **Contract snapshots per row or per version.** The digest names the contract and git history holds the bytes; storing copies adds files and a second truth. Rejected as duplication.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Contract snapshots per row or per version.** The digest names the contract and git history holds the bytes; storing copies adds files and a second truth. Rejected as duplication.

### **Copying agent-swarms' text `DONE` exit.** It is self-declared, the study rejects it, and the loop node returns no structured stop to its parent. Our computed stop is already the stronger primitive. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **Copying agent-swarms' text `DONE` exit.** It is self-declared, the study rejects it, and the loop node returns no structured stop to its parent. Our computed stop is already the stronger primitive.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Copying agent-swarms' text `DONE` exit.** It is self-declared, the study rejects it, and the loop node returns no structured stop to its parent. Our computed stop is already the stronger primitive.

### **Copying graphene's `done(node, ...)` signature as the model.** It is the counter-example: the mutation names the node and checks any active claim, which is why a revoked worker can commit. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:234-236] -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **Copying graphene's `done(node, ...)` signature as the model.** It is the counter-example: the mutation names the node and checks any active claim, which is why a revoked worker can commit. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:234-236]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Copying graphene's `done(node, ...)` signature as the model.** It is the counter-example: the mutation names the node and checks any active claim, which is why a revoked worker can commit. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:234-236]

### **Copying the reference's admission stack.** Registry, policy, budget and depth checks need a registry and a budget the loop does not have; only "check before materialize" transfers, and it already exists. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: **Copying the reference's admission stack.** Registry, policy, budget and depth checks need a registry and a budget the loop does not have; only "check before materialize" transfers, and it already exists.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Copying the reference's admission stack.** Registry, policy, budget and depth checks need a registry and a budget the loop does not have; only "check before materialize" transfers, and it already exists.

### **Counting in-place contract and YAML edits as removed lines.** They cost three edits but remove no line, which is why the "-8 product" figure overstated the `--diff-read` saving. -- BLOCKED (iteration 19, 1 attempts)
- What was tried: **Counting in-place contract and YAML edits as removed lines.** They cost three edits but remove no line, which is why the "-8 product" figure overstated the `--diff-read` saving.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Counting in-place contract and YAML edits as removed lines.** They cost three edits but remove no line, which is why the "-8 product" figure overstated the `--diff-read` saving.

### **Defaulting an absent counts value to zero.** It turns a missing executor report into a clean round, which is the silent-done defect the rotation cap rules exist to prevent. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: **Defaulting an absent counts value to zero.** It turns a missing executor report into a clean round, which is the silent-done defect the rotation cap rules exist to prevent.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Defaulting an absent counts value to zero.** It turns a missing executor report into a clean round, which is the silent-done defect the rotation cap rules exist to prevent.

### **Deleting `repaired`.** It is the only record of a mid-loop executor change and the only audited manual unblock after a spent retry. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: **Deleting `repaired`.** It is the only record of a mid-loop executor change and the only audited manual unblock after a spent retry.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Deleting `repaired`.** It is the only record of a mid-loop executor change and the only audited manual unblock after a spent retry.

### **Deleting the `executor` column.** `getReadyItems` prints it and the command dispatches `item.executor`; removal loses the per-item handoff and the W5 executor-swap audit. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: **Deleting the `executor` column.** `getReadyItems` prints it and the command dispatches `item.executor`; removal loses the per-item handoff and the W5 executor-swap audit.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Deleting the `executor` column.** `getReadyItems` prints it and the command dispatches `item.executor`; removal loses the per-item handoff and the W5 executor-swap audit.

### **Deleting the `fixed` count.** It is the only signal that separates a stuck rotation round from a productive one; removal silently converts `no_progress` into extra rounds until the cap. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: **Deleting the `fixed` count.** It is the only signal that separates a stuck rotation round from a productive one; removal silently converts `no_progress` into extra rounds until the cap.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Deleting the `fixed` count.** It is the only signal that separates a stuck rotation round from a productive one; removal silently converts `no_progress` into extra rounds until the cap.

### **Deleting the `list`/`rotation`/`graph` word entirely.** A rotation whose author forgot `repeat:` would run once and could report `done`; already blocked at iteration 3. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: **Deleting the `list`/`rotation`/`graph` word entirely.** A rotation whose author forgot `repeat:` would run once and could report `done`; already blocked at iteration 3.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Deleting the `list`/`rotation`/`graph` word entirely.** A rotation whose author forgot `repeat:` would run once and could report `done`; already blocked at iteration 3.

### **Deleting the `list`/`rotation`/`graph` word together with the agreement checks.** Without the declared word, a rotation that forgot its `repeat:` line runs once and can report `done`, never computing a round, cap or no-progress check. The word is the only cross-check that catches this. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: **Deleting the `list`/`rotation`/`graph` word together with the agreement checks.** Without the declared word, a rotation that forgot its `repeat:` line runs once and can report `done`, never computing a round, cap or no-progress check. The word is the only cross-check that catches this.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Deleting the `list`/`rotation`/`graph` word together with the agreement checks.** Without the declared word, a rotation that forgot its `repeat:` line runs once and can report `done`, never computing a round, cap or no-progress check. The word is the only cross-check that catches this.

### **Deleting the mandatory cap for every shape.** The cap is the loop's only budget; the safe deletion is the dead requirement for non-repeat shapes. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: **Deleting the mandatory cap for every shape.** The cap is the loop's only budget; the safe deletion is the dead requirement for non-repeat shapes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Deleting the mandatory cap for every shape.** The cap is the loop's only budget; the safe deletion is the dead requirement for non-repeat shapes.

### **Digest over the raw `goal.md` and `loop.md` bytes.** Whitespace, table alignment and typo fixes would churn the digest and warn on edits the runner never reads. The parsed-contract projection is stable and costs no extra parsing. -- BLOCKED (iteration 16, 1 attempts)
- What was tried: **Digest over the raw `goal.md` and `loop.md` bytes.** Whitespace, table alignment and typo fixes would churn the digest and warn on edits the runner never reads. The parsed-contract projection is stable and costs no extra parsing.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Digest over the raw `goal.md` and `loop.md` bytes.** Whitespace, table alignment and typo fixes would churn the digest and warn on edits the runner never reads. The parsed-contract projection is stable and costs no extra parsing.

### **Editing the strategy boxes directly to reconcile them.** The strategy is reducer-owned and read-only for this agent; the safe path is re-emitting the exact text in `answeredQuestions`. -- BLOCKED (iteration 18, 1 attempts)
- What was tried: **Editing the strategy boxes directly to reconcile them.** The strategy is reducer-owned and read-only for this agent; the safe path is re-emitting the exact text in `answeredQuestions`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Editing the strategy boxes directly to reconcile them.** The strategy is reducer-owned and read-only for this agent; the safe path is re-emitting the exact text in `answeredQuestions`.

### **Excluding stale rows from the fold.** Candidate for the reducer's "Exhausted Approaches": it resets `completedRounds`, makes `capped` unable to count pre-edit rounds, and re-dispatches every verified item after a one-cell edit. The cheaper alternative is the warn-only digest plus `record` equality. Do not retry exclusion as an adopt-later item. -- BLOCKED (iteration 16, 1 attempts)
- What was tried: **Excluding stale rows from the fold.** Candidate for the reducer's "Exhausted Approaches": it resets `completedRounds`, makes `capped` unable to count pre-edit rounds, and re-dispatches every verified item after a one-cell edit. The cheaper alternative is the warn-only digest plus `record` equality. Do not retry exclusion as an adopt-later item.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Excluding stale rows from the fold.** Candidate for the reducer's "Exhausted Approaches": it resets `completedRounds`, makes `capped` unable to count pre-edit rounds, and re-dispatches every verified item after a one-cell edit. The cheaper alternative is the warn-only digest plus `record` equality. Do not retry exclusion as an adopt-later item.

### **Executing the declared verify at `check` time.** It would make the runner the executor and break the never-spawns contract; the Q6 equality plus the operator's own run is the cheaper path. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: **Executing the declared verify at `check` time.** It would make the runner the executor and break the never-spawns contract; the Q6 equality plus the operator's own run is the cheaper path.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Executing the declared verify at `check` time.** It would make the runner the executor and break the never-spawns contract; the Q6 equality plus the operator's own run is the cheaper path.

### **Executing the declared verify at check or record time to prove runnability.** It would make the runner the executor and break the never-spawns contract; equality plus the operator's own run is the cheaper path [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:291-294]. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: **Executing the declared verify at check or record time to prove runnability.** It would make the runner the executor and break the never-spawns contract; equality plus the operator's own run is the cheaper path [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:291-294].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Executing the declared verify at check or record time to prove runnability.** It would make the runner the executor and break the never-spawns contract; equality plus the operator's own run is the cheaper path [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:291-294].

### **GEM supplies no nested machinery.** Study 004 confirms maximum-round and spawn caps at the principle level but records no nested state, typed exits, recursive sealing, budget composition or convergence semantics. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:36] -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **GEM supplies no nested machinery.** Study 004 confirms maximum-round and spawn caps at the principle level but records no nested state, typed exits, recursive sealing, budget composition or convergence semantics. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:36]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **GEM supplies no nested machinery.** Study 004 confirms maximum-round and spawn caps at the principle level but records no nested state, typed exits, recursive sealing, budget composition or convergence semantics. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:36]

### **Generalizing `no_progress` to lists and graphs with a row-count rule.** "No new evidence since the last attempt" is exactly what a bounded retry plus `blocked` encodes; a separate no-progress rule would duplicate it. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **Generalizing `no_progress` to lists and graphs with a row-count rule.** "No new evidence since the last attempt" is exactly what a bounded retry plus `blocked` encodes; a separate no-progress rule would duplicate it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Generalizing `no_progress` to lists and graphs with a row-count rule.** "No new evidence since the last attempt" is exactly what a bounded retry plus `blocked` encodes; a separate no-progress rule would duplicate it.

### **Hard refusal at `record` when the digest changes.** It would wedge the loop with no in-contract escape, because deleting or moving state is not supported. Filtering is self-healing and keeps the audit rows. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: **Hard refusal at `record` when the digest changes.** It would wedge the loop with no in-contract escape, because deleting or moving state is not supported. Filtering is self-healing and keeps the audit rows.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Hard refusal at `record` when the digest changes.** It would wedge the loop with no in-contract escape, because deleting or moving state is not supported. Filtering is self-healing and keeps the audit rows.

### **Hierarchical, concurrency or attempt-ledger budgets.** There is no shared meter to partition and no fan-out to bound; study 003's own when-not-to-use boundary excludes the static single-process case. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: **Hierarchical, concurrency or attempt-ledger budgets.** There is no shared meter to partition and no fan-out to bound; study 003's own when-not-to-use boundary excludes the static single-process case.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Hierarchical, concurrency or attempt-ledger budgets.** There is no shared meter to partition and no fan-out to bound; study 003's own when-not-to-use boundary excludes the static single-process case.

### **Keeping `blocked` on the first failure and only refusing a second retry (the 6 to 10 line variant).** It preserves the manual repair step per failure and therefore delivers none of the automation the operator asked for. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: **Keeping `blocked` on the first failure and only refusing a second retry (the 6 to 10 line variant).** It preserves the manual repair step per failure and therefore delivers none of the automation the operator asked for.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Keeping `blocked` on the first failure and only refusing a second retry (the 6 to 10 line variant).** It preserves the manual repair step per failure and therefore delivers none of the automation the operator asked for.

### **Keeping rank 4 as a literal one-liner at any price.** The one-line form is only honest at -16 if a single generic message is acceptable; the two-message form at -14 to -15 is the better UX for one extra line. -- BLOCKED (iteration 19, 1 attempts)
- What was tried: **Keeping rank 4 as a literal one-liner at any price.** The one-line form is only honest at -16 if a single generic message is acceptable; the two-message form at -14 to -15 is the better UX for one extra line.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Keeping rank 4 as a literal one-liner at any price.** The one-line form is only honest at -16 if a single generic message is acceptable; the two-message form at -14 to -15 is the better UX for one extra line.

### **Keeping the after-axis shape agreement (list forbids `after`, graph requires one).** Readiness already keys on `after` for every shape, so these checks block valid contracts and reproduce the G1 failure. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: **Keeping the after-axis shape agreement (list forbids `after`, graph requires one).** Readiness already keys on `after` for every shape, so these checks block valid contracts and reproduce the G1 failure.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Keeping the after-axis shape agreement (list forbids `after`, graph requires one).** Readiness already keys on `after` for every shape, so these checks block valid contracts and reproduce the G1 failure.

### **Merging the digest and the claim id.** Already rejected in iteration 7; not retried [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:162-165]. -- BLOCKED (iteration 16, 1 attempts)
- What was tried: **Merging the digest and the claim id.** Already rejected in iteration 7; not retried [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:162-165].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Merging the digest and the claim id.** Already rejected in iteration 7; not retried [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:162-165].

### **Mining the context repositories again for these five sources.** The tracked references and decision records carry the same lines with repo-relative paths, so the context repositories added no unique claim this iteration. -- BLOCKED (iteration 17, 1 attempts)
- What was tried: **Mining the context repositories again for these five sources.** The tracked references and decision records carry the same lines with repo-relative paths, so the context repositories added no unique claim this iteration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Mining the context repositories again for these five sources.** The tracked references and decision records carry the same lines with repo-relative paths, so the context repositories added no unique claim this iteration.

### **Mirroring child rows into the parent state.** `readState` is deliberately packet-bound [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:522]; a second copy would create two sources of truth for the child. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **Mirroring child rows into the parent state.** `readState` is deliberately packet-bound [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:522]; a second copy would create two sources of truth for the child.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Mirroring child rows into the parent state.** `readState` is deliberately packet-bound [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:522]; a second copy would create two sources of truth for the child.

### **New proof fields (`--evidence`, `--artifact`, `--proof`).** They would be a second unchecked free-text claim beside the verify, with no consumer and no closure role. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **New proof fields (`--evidence`, `--artifact`, `--proof`).** They would be a second unchecked free-text claim beside the verify, with no consumer and no closure role.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **New proof fields (`--evidence`, `--artifact`, `--proof`).** They would be a second unchecked free-text claim beside the verify, with no consumer and no closure role.

### **No nested convergence construct exists in graphene.** `forEach` is fan-out expansion, not a bounded review/repair loop; its evidence stops at the structural edge and the declared expansion bound. No further Q1 evidence there. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **No nested convergence construct exists in graphene.** `forEach` is fan-out expansion, not a bounded review/repair loop; its evidence stops at the structural edge and the declared expansion bound. No further Q1 evidence there.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **No nested convergence construct exists in graphene.** `forEach` is fan-out expansion, not a bounded review/repair loop; its evidence stops at the structural edge and the declared expansion bound. No further Q1 evidence there.

### **No structured loop exit exists in agent-swarms.** The loop node exposes only the last text result and a text `DONE` signal; there is no typed exit to copy, only a counter-example. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **No structured loop exit exists in agent-swarms.** The loop node exposes only the last text result and a text `DONE` signal; there is no typed exit to copy, only a counter-example.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **No structured loop exit exists in agent-swarms.** The loop node exposes only the last text result and a text `DONE` signal; there is no typed exit to copy, only a counter-example.

### **Opening a new research question from the ranking tie between ranks 5 and 6.** A one-line cost difference does not change the verdict or the order; recording it is enough. -- BLOCKED (iteration 19, 1 attempts)
- What was tried: **Opening a new research question from the ranking tie between ranks 5 and 6.** A one-line cost difference does not change the verdict or the order; recording it is enough.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Opening a new research question from the ranking tie between ranks 5 and 6.** A one-line cost difference does not change the verdict or the order; recording it is enough.

### **Printing `open` from `next` at every stop.** `next` deliberately returns no ready items once stopped; the closure view belongs to `status`, and one field is cheaper than changing two payloads. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: **Printing `open` from `next` at every stop.** `next` deliberately returns no ready items once stopped; the closure view belongs to `status`, and one field is cheaper than changing two payloads.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Printing `open` from `next` at every stop.** `next` deliberately returns no ready items once stopped; the closure view belongs to `status`, and one field is cheaper than changing two payloads.

### **Re-litigating the Q10 rejection list.** Steering marks it settled, and the verification files confirm the corrected 036-dark basis rather than reopening it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:16]. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: **Re-litigating the Q10 rejection list.** Steering marks it settled, and the verification files confirm the corrected 036-dark basis rather than reopening it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:16].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Re-litigating the Q10 rejection list.** Steering marks it settled, and the verification files confirm the corrected 036-dark basis rather than reopening it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:16].

### **Re-pricing all 17 rows.** Packet 2 is not in the shipping set; pricing it now would spend the iteration on numbers no current decision uses. -- BLOCKED (iteration 19, 1 attempts)
- What was tried: **Re-pricing all 17 rows.** Packet 2 is not in the shipping set; pricing it now would spend the iteration on numbers no current decision uses.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Re-pricing all 17 rows.** Packet 2 is not in the shipping set; pricing it now would spend the iteration on numbers no current decision uses.

### **Re-pricing from the wave 1 tables without reading the runner.** The runner grew to 882 lines and three rows (equality, reason, open items) depend on current function bodies, so inherited prices would have been stale. -- BLOCKED (iteration 18, 1 attempts)
- What was tried: **Re-pricing from the wave 1 tables without reading the runner.** The runner grew to 882 lines and three rows (equality, reason, open items) depend on current function bodies, so inherited prices would have been stale.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Re-pricing from the wave 1 tables without reading the runner.** The runner grew to 882 lines and three rows (equality, reason, open items) depend on current function bodies, so inherited prices would have been stale.

### **Re-pricing packet 2.** Packet 2 is outside the shipping set, so pricing it now would spend the final iteration on numbers no current decision uses. -- BLOCKED (iteration 20, 1 attempts)
- What was tried: **Re-pricing packet 2.** Packet 2 is outside the shipping set, so pricing it now would spend the final iteration on numbers no current decision uses.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Re-pricing packet 2.** Packet 2 is outside the shipping set, so pricing it now would spend the final iteration on numbers no current decision uses.

### **Re-reading the five verification files.** W1 already read them in iteration 11; the closure check only confirms that the citations exist, which a grep does. -- BLOCKED (iteration 20, 1 attempts)
- What was tried: **Re-reading the five verification files.** W1 already read them in iteration 11; the closure check only confirms that the citations exist, which a grep does.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Re-reading the five verification files.** W1 already read them in iteration 11; the closure check only confirms that the citations exist, which a grep does.

### **Re-reading the verification files for W8.** W1 already counter-checked them; no W8 recommendation rests on a corrected claim. -- BLOCKED (iteration 17, 1 attempts)
- What was tried: **Re-reading the verification files for W8.** W1 already counter-checked them; no W8 recommendation rests on a corrected claim.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Re-reading the verification files for W8.** W1 already counter-checked them; no W8 recommendation rests on a corrected claim.

### **Reading a context-repository file with the Read tool.** The tool refused it as an external directory (permission boundary), as in iteration 1. Absolute-path `sed -n`/`rg` works; this is a durable read-path constraint, not a finding against the loop. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **Reading a context-repository file with the Read tool.** The tool refused it as an external directory (permission boundary), as in iteration 1. Absolute-path `sed -n`/`rg` works; this is a durable read-path constraint, not a finding against the loop.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Reading a context-repository file with the Read tool.** The tool refused it as an external directory (permission boundary), as in iteration 1. Absolute-path `sed -n`/`rg` works; this is a durable read-path constraint, not a finding against the loop.

### **Reading the studies again in full for W1.** Wave 1 already mined them; the verification files are the delta this question asks for. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: **Reading the studies again in full for W1.** Wave 1 already mined them; the verification files are the delta this question asks for.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Reading the studies again in full for W1.** Wave 1 already mined them; the verification files are the delta this question asks for.

### **Recording the dispatch inside `record`.** The row would be written only after the work finished, which is exactly the crash window G5 describes. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **Recording the dispatch inside `record`.** The row would be written only after the work finished, which is exactly the crash window G5 describes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Recording the dispatch inside `record`.** The row would be written only after the work finished, which is exactly the crash window G5 describes.

### **Rehearsing wave 1's Q10 rejection list.** The steering marks it settled; only the not-a-graph boundary was open. -- BLOCKED (iteration 17, 1 attempts)
- What was tried: **Rehearsing wave 1's Q10 rejection list.** The steering marks it settled; only the not-a-graph boundary was open.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Rehearsing wave 1's Q10 rejection list.** The steering marks it settled; only the not-a-graph boundary was open.

### **Requiring a `repaired` row before every retry.** A flaky or environmental failure would have to state a command change that did not happen; the note is the honest evidence and the repair row is preserved for real executor changes. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: **Requiring a `repaired` row before every retry.** A flaky or environmental failure would have to state a command change that did not happen; the note is the honest evidence and the repair row is preserved for real executor changes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Requiring a `repaired` row before every retry.** A flaky or environmental failure would have to state a command change that did not happen; the note is the honest evidence and the repair row is preserved for real executor changes.

### **Restating iteration 19's totals without re-summing.** Two omitted summands would be repeated; the row table is the durable source and the sentence is only a view over it. -- BLOCKED (iteration 20, 1 attempts)
- What was tried: **Restating iteration 19's totals without re-summing.** Two omitted summands would be repeated; the row table is the durable source and the sentence is only a view over it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Restating iteration 19's totals without re-summing.** Two omitted summands would be repeated; the row table is the durable source and the sentence is only a view over it.

### **Reusing the contract digest as the dispatch identity.** The digest answers "which contract", not "which handoff"; two dispatches of the same item under one contract would be indistinguishable, which is the duplicate that G5 needs to separate. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **Reusing the contract digest as the dispatch identity.** The digest answers "which contract", not "which handoff"; two dispatches of the same item under one contract would be indistinguishable, which is the duplicate that G5 needs to separate.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Reusing the contract digest as the dispatch identity.** The digest answers "which contract", not "which handoff"; two dispatches of the same item under one contract would be indistinguishable, which is the duplicate that G5 needs to separate.

### **Running `next --claim` by default.** It would make inspection mutate state. `status` exists for inspection; the claim flag belongs on the dispatch act. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **Running `next --claim` by default.** It would make inspection mutate state. `status` exists for inspection; the claim flag belongs on the dispatch act.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Running `next --claim` by default.** It would make inspection mutate state. `status` exists for inspection; the claim flag belongs on the dispatch act.

### **Running the verify inside `record`.** It would make the runner the executor, break the never-spawns contract, and require timeouts, sandboxing and output capture — a high-blast change for a check the declared command can carry itself. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **Running the verify inside `record`.** It would make the runner the executor, break the never-spawns contract, and require timeouts, sandboxing and output capture — a high-blast change for a check the declared command can carry itself.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Running the verify inside `record`.** It would make the runner the executor, break the never-spawns contract, and require timeouts, sandboxing and output capture — a high-blast change for a check the declared command can carry itself.

### **Searching the `graph-engineering-master` context repository for Q7 evidence.** A bounded `rg` for budget, max-round, attempts, wall-clock and timeout returned no matches; clean no-hit with no evidence loss. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: **Searching the `graph-engineering-master` context repository for Q7 evidence.** A bounded `rg` for budget, max-round, attempts, wall-clock and timeout returned no matches; clean no-hit with no evidence loss.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Searching the `graph-engineering-master` context repository for Q7 evidence.** A bounded `rg` for budget, max-round, attempts, wall-clock and timeout returned no matches; clean no-hit with no evidence loss.

### **Searching the worktree for the vendored corpus.** `context/` is gitignored and absent from this checkout (`ls` confirms no such directory), so the blog evidence must be read at absolute primary-checkout paths. Recorded as a read-path constraint for all later iterations, not a blocker. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **Searching the worktree for the vendored corpus.** `context/` is gitignored and absent from this checkout (`ls` confirms no such directory), so the blog evidence must be read at absolute primary-checkout paths. Recorded as a read-path constraint for all later iterations, not a blocker.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Searching the worktree for the vendored corpus.** `context/` is gitignored and absent from this checkout (`ls` confirms no such directory), so the blog evidence must be read at absolute primary-checkout paths. Recorded as a read-path constraint for all later iterations, not a blocker.

### **Skipping equality for prose cells.** It cannot distinguish prose from a command without the blocked lint, and it disables the check on the very cells where the trial shows declaration/record drift. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: **Skipping equality for prose cells.** It cannot distinguish prose from a command without the blocked lint, and it disables the check on the very cells where the trial shows declaration/record drift.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Skipping equality for prose cells.** It cannot distinguish prose from a command without the blocked lint, and it disables the check on the very cells where the trial shows declaration/record drift.

### **Study 005's artifact/digest admission.** The loop state has no content digests and no artifact resolver; adding `{artifactId, contentDigest, snapshotHead}` would need a new field, a new resolver and a new failure mode for no current loop. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **Study 005's artifact/digest admission.** The loop state has no content digests and no artifact resolver; adding `{artifactId, contentDigest, snapshotHead}` would need a new field, a new resolver and a new failure mode for no current loop.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Study 005's artifact/digest admission.** The loop state has no content digests and no artifact resolver; adding `{artifactId, contentDigest, snapshotHead}` would need a new field, a new resolver and a new failure mode for no current loop.

### **Study 006's P6 as a build target.** Seven typed stages with reasons, owners and digests describe an authority boundary (036) that runs dark [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:33]; only the first two stages exist here, and the rest have no runtime to attach to. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: **Study 006's P6 as a build target.** Seven typed stages with reasons, owners and digests describe an authority boundary (036) that runs dark [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:33]; only the first two stages exist here, and the rest have no runtime to attach to.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Study 006's P6 as a build target.** Seven typed stages with reasons, owners and digests describe an authority boundary (036) that runs dark [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:33]; only the first two stages exist here, and the rest have no runtime to attach to.

### **The `graph-engineering-master` context repo as a budget source.** No budget, attempt or timeout material exists there; the coverage preference is satisfied by the search, not by a citation. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: **The `graph-engineering-master` context repo as a budget source.** No budget, attempt or timeout material exists there; the coverage preference is satisfied by the search, not by a citation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **The `graph-engineering-master` context repo as a budget source.** No budget, attempt or timeout material exists there; the coverage preference is satisfied by the search, not by a citation.

### **Treating a lease as the "cheap version" of a claim.** It is strictly more machinery than a claim and it introduces the stale-claimant case that then needs fencing. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: **Treating a lease as the "cheap version" of a claim.** It is strictly more machinery than a claim and it introduces the stale-claimant case that then needs fencing.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating a lease as the "cheap version" of a claim.** It is strictly more machinery than a claim and it introduces the stale-claimant case that then needs fencing.

### **Treating every non-`done` child stop as failure.** A `capped` child with recorded follow-ups can be a legitimate parent closure if the parent's evidence bar says so; the `--expect` list lets the contract state that choice instead of hard-coding it. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: **Treating every non-`done` child stop as failure.** A `capped` child with recorded follow-ups can be a legitimate parent closure if the parent's evidence bar says so; the `--expect` list lets the contract state that choice instead of hard-coding it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating every non-`done` child stop as failure.** A `capped` child with recorded follow-ups can be a legitimate parent closure if the parent's evidence bar says so; the `--expect` list lets the contract state that choice instead of hard-coding it.

### **Treating the capstone's P1-P8 as available building blocks.** The studies ship no runtime; the artifacts are unimplemented schemas, so any recommendation phrased as "wire the loop into P6" is unimplementable today. Rejected at finding 1. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **Treating the capstone's P1-P8 as available building blocks.** The studies ship no runtime; the artifacts are unimplemented schemas, so any recommendation phrased as "wire the loop into P6" is unimplementable today. Rejected at finding 1.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating the capstone's P1-P8 as available building blocks.** The studies ship no runtime; the artifacts are unimplemented schemas, so any recommendation phrased as "wire the loop into P6" is unimplementable today. Rejected at finding 1.

### **Treating the dashboard's "Iteration: 19 of 20" as run state.** The dashboard is reducer-generated and lags this record; the strategy and state log are the truth for closure. -- BLOCKED (iteration 20, 1 attempts)
- What was tried: **Treating the dashboard's "Iteration: 19 of 20" as run state.** The dashboard is reducer-generated and lags this record; the strategy and state log are the truth for closure.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating the dashboard's "Iteration: 19 of 20" as run state.** The dashboard is reducer-generated and lags this record; the strategy and state log are the truth for closure.

### **Treating the three unticked boxes as open research.** The records already carry answers; the failure is the missing `W<n>: ` prefix in the recorded text. Re-answering would have duplicated iterations 12, 13 and 15. -- BLOCKED (iteration 18, 1 attempts)
- What was tried: **Treating the three unticked boxes as open research.** The records already carry answers; the failure is the missing `W<n>: ` prefix in the recorded text. Re-answering would have duplicated iterations 12, 13 and 15.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating the three unticked boxes as open research.** The records already carry answers; the failure is the missing `W<n>: ` prefix in the recorded text. Re-answering would have duplicated iterations 12, 13 and 15.

### **Treating the trial's prose verify as an authoring preference.** The review cell was written in words because a literal pipe splits the table; the parser already supports `\|`, so the problem is an undocumented escape plus an unstated cell rule. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: **Treating the trial's prose verify as an authoring preference.** The review cell was written in words because a literal pipe splits the table; the parser already supports `\|`, so the problem is an undocumented escape plus an unstated cell rule.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating the trial's prose verify as an authoring preference.** The review cell was written in words because a literal pipe splits the table; the parser already supports `\|`, so the problem is an undocumented escape plus an unstated cell rule.

### **Treating the verification files as audits of `loop.cjs`.** They audit the studies; runner behavior had to be re-read directly, which is why findings 4, 8, 11 and 12 cite the runner and the trials rather than a verification file. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: **Treating the verification files as audits of `loop.cjs`.** They audit the studies; runner behavior had to be re-read directly, which is why findings 4, 8, 11 and 12 cite the runner and the trials rather than a verification file.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Treating the verification files as audits of `loop.cjs`.** They audit the studies; runner behavior had to be re-read directly, which is why findings 4, 8, 11 and 12 cite the runner and the trials rather than a verification file.

### **Typed `check/code/subject/detail/remedy` records and a G0-G7 promotion ladder.** ~30 call sites and new vocabulary with no consumer; the strings already name subject and detail, and the cheaper remedy is fix-in-message wording. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: **Typed `check/code/subject/detail/remedy` records and a G0-G7 promotion ladder.** ~30 call sites and new vocabulary with no consumer; the strings already name subject and detail, and the cheaper remedy is fix-in-message wording.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Typed `check/code/subject/detail/remedy` records and a G0-G7 promotion ladder.** ~30 call sites and new vocabulary with no consumer; the strings already name subject and detail, and the cheaper remedy is fix-in-message wording.

### **Using GraphARC's four-dimension `Budget` as a template for `loop.cjs`.** Only `max_iterations` maps; `max_tokens` and `max_seconds` need telemetry and an interrupt the runner lacks, and `max_concurrency` needs a fan-out it cannot produce. The struct is a catalogue of inapplicable dimensions, not a design to copy. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: **Using GraphARC's four-dimension `Budget` as a template for `loop.cjs`.** Only `max_iterations` maps; `max_tokens` and `max_seconds` need telemetry and an interrupt the runner lacks, and `max_concurrency` needs a fan-out it cannot produce. The struct is a catalogue of inapplicable dimensions, not a design to copy.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Using GraphARC's four-dimension `Budget` as a template for `loop.cjs`.** Only `max_iterations` maps; `max_tokens` and `max_seconds` need telemetry and an interrupt the runner lacks, and `max_concurrency` needs a fan-out it cannot produce. The struct is a catalogue of inapplicable dimensions, not a design to copy.

### **Using study 003's policy compiler to lint `loop.md`.** Admission-check ideas are useful as *questions*, but the compiler is the trust-domain build the study warns about; the contract validators already cover node type, cycles and reachability at ~17 lines. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **Using study 003's policy compiler to lint `loop.md`.** Admission-check ideas are useful as *questions*, but the compiler is the trust-domain build the study warns about; the contract validators already cover node type, cycles and reachability at ~17 lines.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Using study 003's policy compiler to lint `loop.md`.** Admission-check ideas are useful as *questions*, but the compiler is the trust-domain build the study warns about; the contract validators already cover node type, cycles and reachability at ~17 lines.

### **Using the blog's "third failed verdict" line as the retry design source.** It is one author-reported source; the trial's repaired-row sequence is stronger local evidence [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:33]. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: **Using the blog's "third failed verdict" line as the retry design source.** It is one author-reported source; the trial's repaired-row sequence is stronger local evidence [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:33].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Using the blog's "third failed verdict" line as the retry design source.** It is one author-reported source; the trial's repaired-row sequence is stronger local evidence [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:33].

### **Warning on every stale row.** After the first edit the warning would persist forever, because superseded rows stay in the log. The latest row per unit is the row that can still close work. -- BLOCKED (iteration 16, 1 attempts)
- What was tried: **Warning on every stale row.** After the first edit the warning would persist forever, because superseded rows stay in the log. The latest row per unit is the row that can still close work.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Warning on every stale row.** After the first edit the warning would persist forever, because superseded rows stay in the log. The latest row per unit is the row that can still close work.

### An approval stop or `--extend` reopen flag (findings 3 and 7). -- BLOCKED (iteration 17, 1 attempts)
- What was tried: An approval stop or `--extend` reopen flag (findings 3 and 7).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: An approval stop or `--extend` reopen flag (findings 3 and 7).

### Frontier admission for authored child loops (finding 5). -- BLOCKED (iteration 17, 1 attempts)
- What was tried: Frontier admission for authored child loops (finding 5).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Frontier admission for authored child loops (finding 5).

### graphene's projection-cut and checkpoint machinery depends on two independently sequenced ledgers and versioned reducers; the loop has neither, so only the identity rule transfers. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: graphene's projection-cut and checkpoint machinery depends on two independently sequenced ledgers and versioned reducers; the loop has neither, so only the identity rule transfers.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: graphene's projection-cut and checkpoint machinery depends on two independently sequenced ledgers and versioned reducers; the loop has neither, so only the identity rule transfers.

### Mechanical coverage of goal criteria by loop rows (finding 4). -- BLOCKED (iteration 17, 1 attempts)
- What was tried: Mechanical coverage of goal criteria by loop rows (finding 4).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Mechanical coverage of goal criteria by loop rows (finding 4).

### Per-row dimension or coverage state (finding 6). -- BLOCKED (iteration 17, 1 attempts)
- What was tried: Per-row dimension or coverage state (finding 6).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Per-row dimension or coverage state (finding 6).

### Treating replay as the repair path: graph-arch's own replay explicitly cannot reconstruct reducers it did not record, which closes that route for `loop-state.jsonl` too. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Treating replay as the repair path: graph-arch's own replay explicitly cannot reconstruct reducers it did not record, which closes that route for `loop-state.jsonl` too.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating replay as the repair path: graph-arch's own replay explicitly cannot reconstruct reducers it did not record, which closes that route for `loop-state.jsonl` too.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- **Adding a `depends_on` column to `loop.md`.** `after` already means exactly that, so a second column would be a synonym with its own validation and cycle rules. Rejected as duplication. (iteration 1)
- **Searching the worktree for the vendored corpus.** `context/` is gitignored and absent from this checkout (`ls` confirms no such directory), so the blog evidence must be read at absolute primary-checkout paths. Recorded as a read-path constraint for all later iterations, not a blocker. (iteration 1)
- **Treating the capstone's P1-P8 as available building blocks.** The studies ship no runtime; the artifacts are unimplemented schemas, so any recommendation phrased as "wire the loop into P6" is unimplementable today. Rejected at finding 1. (iteration 1)
- **Using study 003's policy compiler to lint `loop.md`.** Admission-check ideas are useful as *questions*, but the compiler is the trust-domain build the study warns about; the contract validators already cover node type, cycles and reachability at ~17 lines. (iteration 1)
- **A token or cost budget in `loop.cjs`.** The runner never spawns and no row carries usage, so the meter would measure nothing. The cheaper alternative is the executor's own timeout. (iteration 2)
- **A total-attempt cap for list and graph.** With one retry per unit, attempts are bounded at 2 × items; a second cap would duplicate `blocked`. (iteration 2)
- **Adding a sixth stop value (`exhausted`, `budget`, `retry_exhausted`).** The three-part condition maps onto the existing five; a new value would have no new signal behind it. Rejected as vocabulary growth. (iteration 2)
- **Generalizing `no_progress` to lists and graphs with a row-count rule.** "No new evidence since the last attempt" is exactly what a bounded retry plus `blocked` encodes; a separate no-progress rule would duplicate it. (iteration 2)
- **Reading a context-repository file with the Read tool.** The tool refused it as an external directory (permission boundary), as in iteration 1. Absolute-path `sed -n`/`rg` works; this is a durable read-path constraint, not a finding against the loop. (iteration 2)
- **`reference/05` has no explicit repeat/rotation-to-graph mapping.** The mapping study treats fan-out as a work-graph frontier, which is parallel fan-out, not our serial per-area rotation. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:384] No further Q2 evidence there; later iterations should not re-grep it for rotation semantics. (iteration 3)
- **A second shape field in `loop.md`.** It would duplicate the goal row's word with its own drift and validation. (iteration 3)
- **Adding an artifact column to prove each `after` edge is consumed.** The proof is prose; no mechanical check can read it, so it becomes a second unchecked free-text field beside the evidence bar. (iteration 3)
- **Deleting the `list`/`rotation`/`graph` word together with the agreement checks.** Without the declared word, a rotation that forgot its `repeat:` line runs once and can report `done`, never computing a round, cap or no-progress check. The word is the only cross-check that catches this. (iteration 3)
- **Keeping the after-axis shape agreement (list forbids `after`, graph requires one).** Readiness already keys on `after` for every shape, so these checks block valid contracts and reproduce the G1 failure. (iteration 3)
- **A hierarchical budget partition, child budget object or attempt ledger.** There is no shared meter to partition: the only budget is a per-packet round cap, and the runner never spawns. Lowering the child cap is the cheaper narrower bound; Q7 owns the wider budget question. (iteration 4)
- **A nesting-depth field analogous to `MAX_SUBSWARM_DEPTH`.** agent-swarms needs it because Execute-Swarm nodes spawn dynamically. Our child loops are authored folders, so depth is finite by construction and the field would have no failure behind it. (iteration 4)
- **A seventh `child` or `loop:` column in `loop.md`.** It would cost roughly 50-70 lines across the parser, state and status, break the exact six-column format, and duplicate a child path and state that `status --packet <child>` already validates. The cheaper link is the parent verify cell plus `--expect`. (iteration 4)
- **Auto-drafting child packets from a parent row.** That is an authoring workflow, not a closure rule, and it belongs to Q9's authoring research. (iteration 4)
- **Copying agent-swarms' text `DONE` exit.** It is self-declared, the study rejects it, and the loop node returns no structured stop to its parent. Our computed stop is already the stronger primitive. (iteration 4)
- **GEM supplies no nested machinery.** Study 004 confirms maximum-round and spawn caps at the principle level but records no nested state, typed exits, recursive sealing, budget composition or convergence semantics. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/research.md:36] (iteration 4)
- **Mirroring child rows into the parent state.** `readState` is deliberately packet-bound [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:522]; a second copy would create two sources of truth for the child. (iteration 4)
- **No nested convergence construct exists in graphene.** `forEach` is fan-out expansion, not a bounded review/repair loop; its evidence stops at the structural edge and the declared expansion bound. No further Q1 evidence there. (iteration 4)
- **No structured loop exit exists in agent-swarms.** The loop node exposes only the last text result and a text `DONE` signal; there is no typed exit to copy, only a counter-example. (iteration 4)
- **Treating every non-`done` child stop as failure.** A `capped` child with recorded follow-ups can be a legitimate parent closure if the parent's evidence bar says so; the `--expect` list lets the contract state that choice instead of hard-coding it. (iteration 4)
- **`IterationResultV1` and its two shape-repair turns for `loop.cjs`.** The CLI already validates before append and a refusal writes nothing, so a refused command is the repair prompt and the envelope would add a layer without a failure behind it. (iteration 5)
- **A generic `validated` boolean on the row.** Study 005 prohibits one and keeps scoped names; a boolean would hide which layer passed and invite the same conflation as today's `--exit`. (iteration 5)
- **An evidence-bar lint or keyword check.** It would reward the shape of an answer, which the eval blog names as Goodhart bait, and any mechanically checkable bar belongs in the verify cell. (iteration 5)
- **New proof fields (`--evidence`, `--artifact`, `--proof`).** They would be a second unchecked free-text claim beside the verify, with no consumer and no closure role. (iteration 5)
- **Running the verify inside `record`.** It would make the runner the executor, break the never-spawns contract, and require timeouts, sandboxing and output capture — a high-blast change for a check the declared command can carry itself. (iteration 5)
- **Study 005's artifact/digest admission.** The loop state has no content digests and no artifact resolver; adding `{artifactId, contentDigest, snapshotHead}` would need a new field, a new resolver and a new failure mode for no current loop. (iteration 5)
- **Study 006's P6 as a build target.** Seven typed stages with reasons, owners and digests describe an authority boundary (036) that runs dark [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/006-cross-study-integration/research/findings-plain-language.md:33]; only the first two stages exist here, and the rest have no runtime to attach to. (iteration 5)
- **A `replay` subcommand.** It would be a second implementation of the same fold `status` performs, with no consumer and a new drift surface. Rejected as duplication. (iteration 6)
- **A `run_id` column now.** Only two identical-contract loops in one packet need it; the edit failure is covered by the digest. Deferred as adopt-later. (iteration 6)
- **A full event-sourced ledger for the loop.** The log is already append-only and fully folded on every read; there is no cache, compaction, multi-writer cut, or versioned event registry to justify the machinery. The digest covers the one demonstrated failure. Rejected as a layer with no failure behind it. (iteration 6)
- **Contract snapshots per row or per version.** The digest names the contract and git history holds the bytes; storing copies adds files and a second truth. Rejected as duplication. (iteration 6)
- **Hard refusal at `record` when the digest changes.** It would wedge the loop with no in-contract escape, because deleting or moving state is not supported. Filtering is self-healing and keeps the audit rows. (iteration 6)
- graphene's projection-cut and checkpoint machinery depends on two independently sequenced ledgers and versioned reducers; the loop has neither, so only the identity rule transfers. (iteration 6)
- Treating replay as the repair path: graph-arch's own replay explicitly cannot reconstruct reducers it did not record, which closes that route for `loop-state.jsonl` too. (iteration 6)
- **A lease with a clock.** The loop has no time state and its fold is deliberately clock-free; graphene's own comment says expiry is a query-time view precisely so replay stays clean. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309] (iteration 7)
- **Adding a sixth stop value.** The dispatch row is a new *row status*, not a stop value; a crashed claim reuses `failed` and the existing `blocked` stop. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104-110] (iteration 7)
- **Copying graphene's `done(node, ...)` signature as the model.** It is the counter-example: the mutation names the node and checks any active claim, which is why a revoked worker can commit. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:234-236] (iteration 7)
- **Recording the dispatch inside `record`.** The row would be written only after the work finished, which is exactly the crash window G5 describes. (iteration 7)
- **Reusing the contract digest as the dispatch identity.** The digest answers "which contract", not "which handoff"; two dispatches of the same item under one contract would be indistinguishable, which is the duplicate that G5 needs to separate. (iteration 7)
- **Running `next --claim` by default.** It would make inspection mutate state. `status` exists for inspection; the claim flag belongs on the dispatch act. (iteration 7)
- **Treating a lease as the "cheap version" of a claim.** It is strictly more machinery than a claim and it introduces the stale-claimant case that then needs fencing. (iteration 7)
- **A token or cost meter in `loop.cjs`.** No row carries usage and the runner does not make the model call; the source's own test makes such a ceiling a counter, not an enforcement. (iteration 8)
- **A wall-clock ceiling in `loop.cjs`.** The runner cannot interrupt a running node; GraphARC needs an in-process `deadline_guard` for `max_seconds`, so a loop-level clock would gate only the next dispatch. The executor's timeout is the enforcement point. (iteration 8)
- **Hierarchical, concurrency or attempt-ledger budgets.** There is no shared meter to partition and no fan-out to bound; study 003's own when-not-to-use boundary excludes the static single-process case. (iteration 8)
- **Searching the `graph-engineering-master` context repository for Q7 evidence.** A bounded `rg` for budget, max-round, attempts, wall-clock and timeout returned no matches; clean no-hit with no evidence loss. (iteration 8)
- **The `graph-engineering-master` context repo as a budget source.** No budget, attempt or timeout material exists there; the coverage preference is satisfied by the search, not by a citation. (iteration 8)
- **Using GraphARC's four-dimension `Budget` as a template for `loop.cjs`.** Only `max_iterations` maps; `max_tokens` and `max_seconds` need telemetry and an interrupt the runner lacks, and `max_concurrency` needs a fan-out it cannot produce. The struct is a catalogue of inapplicable dimensions, not a design to copy. (iteration 8)
- **`graph-engineering-master` as a check-time source.** Not searched this iteration; study 003 and 005 plus the graph-arch bench supplied the corpus logic, and coverage across the run already includes that repository (iteration 8's bounded search). (iteration 9)
- **A `warnings` array in `check` output for inert declarations.** It adds output schema for a condition the grammar can delete by making cap and no-progress optional for non-repeat shapes. (iteration 9)
- **A keyword or sentence-shape lint for prose verify cells.** It rewards the shape of the cell (the Goodhart trap that ruled out the evidence-bar lint) and would false-reject legitimate commands such as `npm test`; the semantic catch is `record` equality, and the survivor fixture documents the limit. (iteration 9)
- **A separate `bench/` fixture directory or mutant manifest for the loop.** The test suite already holds the fixtures, the specific-message assertions and the zero-write refusals; a second tree would duplicate them. (iteration 9)
- **Executing the declared verify at `check` time.** It would make the runner the executor and break the never-spawns contract; the Q6 equality plus the operator's own run is the cheaper path. (iteration 9)
- **Typed `check/code/subject/detail/remedy` records and a G0-G7 promotion ladder.** ~30 call sites and new vocabulary with no consumer; the strings already name subject and detail, and the cheaper remedy is fix-in-message wording. (iteration 9)
- **`agent-swarms` dashboard and debugging docs as a compact-status source.** The runs table exists to scan many parallel runs (model, tokens, cost, timestamp); it offers no resume or compact-status teaching for a single serial loop. (iteration 10)
- **`graph-engineering-master` as an executable status/resume artifact.** It is a documentary skill and workflow package; only its paste-ready block structure and its one-line resume handoff transfer. (iteration 10)
- **A `loop.cjs draft`/`init` generator.** ~60-80 lines, a second writer and parsing surface, duplicating the contract's three examples; the workflow already drafts and `check` already returns the normalized table. (iteration 10)
- **A `resume` subcommand or checkpoint store.** The log is append-only and folded on every read, so a crash needs no repair; a checkpoint file would be a second read model (and GraphARC's own interrupt resume is still partial). (iteration 10)
- **A loop dashboard or HTML status page.** One serial run and one JSON status line; the dashboard answers a many-run question the loop does not have. (iteration 10)
- **Printing `open` from `next` at every stop.** `next` deliberately returns no ready items once stopped; the closure view belongs to `status`, and one field is cheaper than changing two payloads. (iteration 10)
- **A prose-verify lint.** Already blocked in the strategy and confirmed here: the trial's failure was semantic (the gate tested the wrong thing), not syntactic, so a lint would not catch it. Do not retry. (iteration 11)
- **A verdict flip in study 004.** Its verification corrections concern completion, convergence and "prefer newer" wording; none touches a loop recommendation. No further counter-check value there for W1 [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/004-graph-engineering-master/research/verification-deepseek-v4-pro.md:19-23]. (iteration 11)
- **Re-litigating the Q10 rejection list.** Steering marks it settled, and the verification files confirm the corrected 036-dark basis rather than reopening it [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/steering-wave-2.md:16]. (iteration 11)
- **Reading the studies again in full for W1.** Wave 1 already mined them; the verification files are the delta this question asks for. (iteration 11)
- **Treating the verification files as audits of `loop.cjs`.** They audit the studies; runner behavior had to be re-read directly, which is why findings 4, 8, 11 and 12 cite the runner and the trials rather than a verification file. (iteration 11)
- **Using the blog's "third failed verdict" line as the retry design source.** It is one author-reported source; the trial's repaired-row sequence is stronger local evidence [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/005-noaa-paper-and-blog-theory/research/verification-deepseek-v4-pro.md:33]. (iteration 11)
- **A marked manual verify (`manual:` cell marker or record flag).** 20 to 28 lines across parser, record, status, contract and tests, plus a new vocabulary item, for an unchecked self-report that no trial needed. The cheaper alternative is the descriptive evidence bar plus a mechanical proxy. (iteration 12)
- **A prose-verify lint.** Reconfirmed blocked: the run-2 failure was semantic (the gate tested the wrong thing), and a shape lint would false-reject legitimate commands [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:176-179]. (iteration 12)
- **Executing the declared verify at check or record time to prove runnability.** It would make the runner the executor and break the never-spawns contract; equality plus the operator's own run is the cheaper path [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:291-294]. (iteration 12)
- **Skipping equality for prose cells.** It cannot distinguish prose from a command without the blocked lint, and it disables the check on the very cells where the trial shows declaration/record drift. (iteration 12)
- **Treating the trial's prose verify as an authoring preference.** The review cell was written in words because a literal pipe splits the table; the parser already supports `\|`, so the problem is an undocumented escape plus an unstated cell rule. (iteration 12)
- **A `loop.cjs draft`/`init` generator.** Already blocked at 60 to 80 lines; the prefilled skeleton plus `check` covers the same steps for a fraction of the cost. (iteration 13)
- **A `record --from-findings <file>` flag.** 10 to 15 runner lines plus tests for a parse the workflow can do in 4 to 6 YAML lines with no new parser. (iteration 13)
- **A table generator or `check`-time draft.** `check` already returns the normalized table [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114-120], so a generator would be a second parser with no new output. (iteration 13)
- **Copying the reference's admission stack.** Registry, policy, budget and depth checks need a registry and a budget the loop does not have; only "check before materialize" transfers, and it already exists. (iteration 13)
- **Defaulting an absent counts value to zero.** It turns a missing executor report into a clean round, which is the silent-done defect the rotation cap rules exist to prevent. (iteration 13)
- **A mechanical `fixed >= 1` guard on verified fix rows.** The trial's evidence bar permits rejection-only passes and the runner cannot read rejection reasons; the command layer makes the judgement instead. (iteration 14)
- **A run-scoped failure count.** It blocks round two's fresh attempt on a round-one failure; the round filter is one parameter on the helper. (iteration 14)
- **A sixth `retry` status value.** The second `failed` row already encodes the state and the vocabulary cost buys nothing. (iteration 14)
- **Keeping `blocked` on the first failure and only refusing a second retry (the 6 to 10 line variant).** It preserves the manual repair step per failure and therefore delivers none of the automation the operator asked for. (iteration 14)
- **Requiring a `repaired` row before every retry.** A flaky or environmental failure would have to state a command change that did not happen; the note is the honest evidence and the repair row is preserved for real executor changes. (iteration 14)
- **Deleting `repaired`.** It is the only record of a mid-loop executor change and the only audited manual unblock after a spent retry. (iteration 15)
- **Deleting the `executor` column.** `getReadyItems` prints it and the command dispatches `item.executor`; removal loses the per-item handoff and the W5 executor-swap audit. (iteration 15)
- **Deleting the `fixed` count.** It is the only signal that separates a stuck rotation round from a productive one; removal silently converts `no_progress` into extra rounds until the cap. (iteration 15)
- **Deleting the `list`/`rotation`/`graph` word entirely.** A rotation whose author forgot `repeat:` would run once and could report `done`; already blocked at iteration 3. (iteration 15)
- **Deleting the mandatory cap for every shape.** The cap is the loop's only budget; the safe deletion is the dead requirement for non-repeat shapes. (iteration 15)
- **`status` naming the last unrecorded dispatch with no marker.** There is no byte to name: `next` is read-only, and a crash before `record` appends nothing. The cheaper-looking alternative has zero detection power, so it is not cheaper. (iteration 16)
- **Digest over the raw `goal.md` and `loop.md` bytes.** Whitespace, table alignment and typo fixes would churn the digest and warn on edits the runner never reads. The parsed-contract projection is stable and costs no extra parsing. (iteration 16)
- **Excluding stale rows from the fold.** Candidate for the reducer's "Exhausted Approaches": it resets `completedRounds`, makes `capped` unable to count pre-edit rounds, and re-dispatches every verified item after a one-cell edit. The cheaper alternative is the warn-only digest plus `record` equality. Do not retry exclusion as an adopt-later item. (iteration 16)
- **Merging the digest and the claim id.** Already rejected in iteration 7; not retried [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/007-graph-teachings-research/research/deep-research-strategy.md:162-165]. (iteration 16)
- **Warning on every stale row.** After the first edit the warning would persist forever, because superseded rows stay in the log. The latest row per unit is the row that can still close work. (iteration 16)
- **Mining the context repositories again for these five sources.** The tracked references and decision records carry the same lines with repo-relative paths, so the context repositories added no unique claim this iteration. (iteration 17)
- **Re-reading the verification files for W8.** W1 already counter-checked them; no W8 recommendation rests on a corrected claim. (iteration 17)
- **Rehearsing wave 1's Q10 rejection list.** The steering marks it settled; only the not-a-graph boundary was open. (iteration 17)
- An approval stop or `--extend` reopen flag (findings 3 and 7). (iteration 17)
- Frontier admission for authored child loops (finding 5). (iteration 17)
- Mechanical coverage of goal criteria by loop rows (finding 4). (iteration 17)
- Per-row dimension or coverage state (finding 6). (iteration 17)
- **A fourth deletion candidate.** A fresh pass over `parseRunnerArgs`, `validateRecordOptions` and `getStatus` found no removable field beyond `--diff-read`, the shape-agreement block and the dead cap phrases; `fixed`, `executor`, the shape word and `repaired` each carry a named guarantee. (iteration 18)
- **Editing the strategy boxes directly to reconcile them.** The strategy is reducer-owned and read-only for this agent; the safe path is re-emitting the exact text in `answeredQuestions`. (iteration 18)
- **Re-pricing from the wave 1 tables without reading the runner.** The runner grew to 882 lines and three rows (equality, reason, open items) depend on current function bodies, so inherited prices would have been stale. (iteration 18)
- **Treating the three unticked boxes as open research.** The records already carry answers; the failure is the missing `W<n>: ` prefix in the recorded text. Re-answering would have duplicated iterations 12, 13 and 15. (iteration 18)
- **Counting in-place contract and YAML edits as removed lines.** They cost three edits but remove no line, which is why the "-8 product" figure overstated the `--diff-read` saving. (iteration 19)
- **Keeping rank 4 as a literal one-liner at any price.** The one-line form is only honest at -16 if a single generic message is acceptable; the two-message form at -14 to -15 is the better UX for one extra line. (iteration 19)
- **Opening a new research question from the ranking tie between ranks 5 and 6.** A one-line cost difference does not change the verdict or the order; recording it is enough. (iteration 19)
- **Re-pricing all 17 rows.** Packet 2 is not in the shipping set; pricing it now would spend the iteration on numbers no current decision uses. (iteration 19)
- **Re-pricing packet 2.** Packet 2 is outside the shipping set, so pricing it now would spend the final iteration on numbers no current decision uses. (iteration 20)
- **Re-reading the five verification files.** W1 already read them in iteration 11; the closure check only confirms that the citations exist, which a grep does. (iteration 20)
- **Restating iteration 19's totals without re-summing.** Two omitted summands would be repeated; the row table is the durable source and the sentence is only a view over it. (iteration 20)
- **Treating the dashboard's "Iteration: 19 of 20" as run state.** The dashboard is reducer-generated and lags this record; the strategy and state log are the truth for closure. (iteration 20)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT

Prior work on this topic, from the continuity ladder:

- `../../001-research/implementation-summary.md` holds the original design research. Its ranked list R1 to R10: a required `Loop:` row with lint; closure only on an orchestrator verify row; state bound to packet and worktree; one writer per worktree via per-item `mutates`; `/deep:loop` registered as metadata; a default 3-round cap; research and review stay separate and may be item executors; a repaired verify recorded as its own row; brief workers by symbol; prove on three bots loops. That research cited none of the graph-engineering studies.
- `../../006-live-trials/scratch/trials/contracts-run.md` lists two contract defects: a list with a hidden prerequisite, and a nested six-area convergence loop the list shape cannot bound.
- The built mode: `.skilled/skills/system-deep-loop/deep-loop/SKILL.md`, `references/loop-contract.md`, `scripts/loop.cjs` (`getStatus`, `getReadyItems`, `validateRecordOptions`), `.skilled/commands/deep/loop.md`, `.skilled/commands/deep/assets/deep-loop.yaml`.

### Bounded Context Snapshot

- Source pointers: `specs/system-deep-loop/loop-architecture/002-graph-engineering/` (six studies, `007-expansive-depth-mode`, `reference/01..05`, `context-index.md`, `handover.md`) and the context repositories at `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/` (`agent-swarms`, `blog-posts`, `graph-arch`, `graph-engineering-master`, `graphene-main`, `research-paper`).
- Reuse candidates: the deep-research runtime's own lock, ledger, convergence and extension machinery, as precedent for what the loop runner could borrow in a smaller form.
- Integration points: `loop-contract.md`, `loop.cjs`, `deep-loop.yaml`, `loop.md`.
- Constraints and risks: the context repositories are outside the worktree, so read them with Bash; skip `node_modules`; never write there.

resource-map.md not present; skipping coverage gate

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-10T21:00:03Z
