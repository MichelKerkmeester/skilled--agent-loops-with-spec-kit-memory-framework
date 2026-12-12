---
title: "Implementation Summary: Phase 1: research"
description: "Ten DeepSeek Flash max iterations over two lineages answered all ten dynamic-loop questions. The orchestrator checked the evidence, reconciled the one split, and produced a ranked list, a loop spec contract with the bots open-work loop written in it, and a phase proposal."
trigger_phrases:
  - "dynamic loop mode research summary"
  - "loop spec contract"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research"
    last_updated_at: "2026-12-10T17:58:49Z"
    last_updated_by: "generate-context"
    recent_action: "Research synthesized and evidence checked; phase proposal written"
    next_safe_action: "Await operator answers and approval of the later phases"
    packet_purpose: "Purpose: Answer the ten research questions with evidence so the operator can approve a design and build plan for a dynamic loop mode that composes existing primitives instead of adding a framework."
    blockers: []
    key_files:
      - "research/research.md"
      - "implementation-summary.md"
    session_dedup:
      fingerprint: "sha256:58606ee7fd2c8db995f2c062c677cc772703a151ab451bb6d019c603b566ea4f"
      session_id: "claude-opus-2026-12-10"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Phase 1: research

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-research |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You now have an evidence-checked answer on how to add a dynamic loop mode without repeating the cost of the retired improvement modes. The answer is one `/deep:loop` command with a small loop spec. It reuses goals, phase children, fan-out and `validate.sh` instead of adding a framework. Nothing was built. Building waits for your approval of the phases below.

### Phase 1: research

Two DeepSeek V4.1 Flash max lineages ran five iterations each through `/deep:research`: `a-opencode-go` on cli-opencode and `b-vibe` on cli-mistral-vibe. They agreed on the mode, the routing class, bounding, verification ownership, packet binding and keeping research and review separate. They split only on where the contract lives, and the recommendation below resolves that split.

### Ranked recommendations

Full five-part evidence for each is in `research/research.md` §12.

1. **R1.** Require a `Loop:` Decision row naming the shape, round cap, no-progress exit and scope, and widen `lint-goal-criteria.cjs` to block on it. Today the lint only fires on "until clean" wording (`lint-goal-criteria.cjs:61-62`).
2. **R2.** Close a node only on an orchestrator verify row. The completion-evidence hook never blocks (`completion-evidence/README.md:78`).
3. **R3.** Bind loop state to the packet and worktree. Goal state is keyed by `[workspace, runtime, sessionId]` (`goal-core.cjs:231`).
4. **R4.** Allow one writer per worktree, declared by a per-item `mutates`. Fan-out refuses wave assignment (`fanout-run.cjs:885`), and the worktree guard only warns.
5. **R5.** Register `/deep:loop` as `metadata` with a null `runtimeLoopType` on nine surfaces, then replay both routing stages.
6. **R6.** Make the 007 bounds required fields with defaults: a 3-round cap and loop records excluded from review scope.
7. **R7.** Keep `/deep:research` and `/deep:review` separate, and let loop items call them as executors.
8. **R8.** Record a repaired verify check as its own row: old command, reason, new command.
9. **R9.** Brief workers by symbol, not line number.
10. **R10.** Prove the contract on bots 004 (rotation), 005 (graph) and 005-011 (list) before calling the mode done.

### Proposed loop spec contract

Bounds are frozen and linted, so they sit in `goal.md`. Items can change between rounds, so they sit in `loop.md`. Round state is machine-written, so it sits in `loop-state.jsonl`.

The bots 005/011 open-work loop written in it:

`goal.md`, one Decision row:

```markdown
| D3 | Loop: rotation after a list. Round cap: 3 rotations. No-progress exit: one full rotation with no evidence-bar fix, or two consecutive cycles with no P0 or P1, and the open findings are kept as follow-ups. Scope excludes loop.md, loop-state.jsonl and cycles.md. |
```

`loop.md`:

```markdown
| id | after | executor | mutates | evidence bar | verify |
|----|-------|----------|---------|--------------|--------|
| close-open-records | | cli-codex Luna max fast | yes | five-part bar | each task's Verify command, then validate.sh --strict |
| refresh-catalog-playbook | close-open-records | cli-codex Luna max fast | yes | every scenario row has command, output and verdict | orchestrator reads the diff and reruns the changed scenarios |
| run-scenarios | refresh-catalog-playbook | orchestrator | no | scenario passes in a disposable checkout | export or exit status read |
| review-area | run-scenarios | /deep:review fan-out, DeepSeek Flash max | no | P0 or P1 with path:line | orchestrator confirms each finding against code or a failing test |
| fix-area | review-area | cli-mistral-vibe deepseek-flash, write-run shape | yes | five-part bar | tests, diff read, comment hygiene, validate.sh --strict |

repeat: review-area, fix-area over [runtime, docs, commands, cli-ux, tests, terminal-ui]
```

`loop-state.jsonl`, one row per verified item or cycle:

```json
{"packet_path":"specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop","worktree":"worktrees/671-bots-refinement-research","round":1,"item":"fix-area","area":"runtime","status":"verified","verify":{"cmd":"npm test","exit":0,"diff_read":true},"findings":{"p0":0,"p1":2,"fixed":2}}
```

The same contract expresses the other two shapes. Bots 004 is the `review-area` and `fix-area` pair alone under `repeat`. The bots 005 build is eight items with `after:` only on the file-sharing pairs (010 after 006 and 009), run in waves with writers serialized.

### Proposed later phases

| Phase | Deliverable | Recommendation |
|---|---|---|
| 002-contract | `Loop:` row standard, widened lint, `loop.md` and `loop-state.jsonl` schema and validator | Build first |
| 003-runner | List, rotation and graph runner, verify stage, `mutates` isolation, packet binding, reap and retention defaults | Build second |
| 004-wiring | `/deep:loop` command and assets, metadata registration on nine surfaces, mirrors, routing replay | Build third |
| 005-docs-playbook | Hub `SKILL.md`, feature catalog and playbook entries | With or right after wiring |
| 006-live-trials | Bots 004, 005 and 005-011 expressed, two run for real with recorded stop reasons | Required before "done" |
| deferred | Research and review presets, retiring hand-rolled `cycles.md` loops | Wait until the mode has run twice |

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `research/` | Created | Fan-out state, two lineage syntheses, merged registry, resource map and the consolidated `research.md` |
| `spec.md`, `plan.md`, `tasks.md`, `goal.md` | Created | Phase scope, plan, tasks and goal |
| `scratch/bots-loops/` | Created | Read-only copies of the bots 004, 005 and 005-011 loops from worktree 671 |
| `implementation-summary.md` | Created | This summary |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

A `--preview` dry run of `fanout-run.cjs` showed both lineages before the real run. The real run took 24 minutes and both lineages exited 0. `fanout-merge.cjs` merged 93 key findings. The orchestrator then reopened the load-bearing citations, corrected three wrong line references, wrote the consolidated synthesis, recorded `synthesis_complete` and the spec write-back through the append gateway, and synced the findings fence into `spec.md`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Two lineages, one per route | The operator asked for the iterations to be spread over routes, and cli-mistral-vibe runs only as a fan-out lineage |
| Bounds in `goal.md`, items in `loop.md`, state in `loop-state.jsonl` | It splits the lineages' disagreement by volatility: frozen bounds get the existing lint, and items can change without a goal amendment |
| Bots loops copied into `scratch/` | Workers run inside this checkout and could not be relied on to read worktree 671 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Iteration route proof | PASS. 10 of 10 records carry `target_agent: deep-research`, `agent_definition_loaded: true` and the resolved route |
| Lineage exits | PASS. Both exited 0, `maxIterationsReached` at 5 each |
| Evidence spot-check | PASS after three corrections (`fanout-run.cjs:885`, `git-worktree-guard/README.md:23`, write-set graph unwired) |
| Targeted spec validation after write-back | PASS. `RESULT: PASSED`, 0 errors |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The re-queue guard defect is unverified.** The bots build-wave log is not in the copied corpus. One read in worktree 671 would confirm it.
2. **Convergence was not reached.** Both lineages stopped at their 5-iteration cap with new-information ratios still near 0.8. More rounds would need a new fan-out child, because fan-out refuses `--extend`.
<!-- /ANCHOR:limitations -->

---
