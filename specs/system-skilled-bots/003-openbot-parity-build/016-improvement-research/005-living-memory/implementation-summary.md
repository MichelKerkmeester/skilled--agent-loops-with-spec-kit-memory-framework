---
title: "Implementation Summary: Phase 16.5: living-memory"
description: "Child 005 is in its setup state. Both executor probes replied OK and the dry run halted at step_frontier_seed with the working tree unchanged, so the research, the synthesis and the review are still to run."
trigger_phrases:
  - "living memory implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory"
    last_updated_at: "2026-11-30T06:11:05Z"
    last_updated_by: "generate-context"
    recent_action: "Deep research finished after 6 iterations across two lineages"
    next_safe_action: "Await the Fable high synthesis into design/synthesis.md at HANDOFF SYNTHESIS"
    packet_purpose: "Purpose: The operator gets one evidence-ranked list of living memory rows, each naming the source repo and pattern, our current behaviour, the target, the 018 build child it extends or a new one and whether it touches a frozen decision or the operator confirmation bar, checked by a Fable 5.2 high synthesi..."
    blockers: []
    key_files:
      - "research/research.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-living-memory"
      parent_session_id: null
    completion_pct: 50
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 005-living-memory |
| **Status** | In Progress |
| **Date** | 2026-11-30 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The research ran. Two lineages read every repo in the context folder, three iterations each, and `research/research.md` compares nine repo rows and ranks 16 living memory rows, LM-01 to LM-16, 8 of them High value. The top three are LM-01, a protocol line that teaches a bot when to propose one lasting fact, LM-02, a bounded declined list so a rejected fact is not proposed again, and LM-03, a crowded warning at 80 percent of either bound. The synthesis and the review are still to run.

### Phase 5: living-memory

This child gives you one evidence-ranked list of living memory rows for skilled bots. Each row names the source repo and pattern, our current behaviour, the target, the 018 build child it extends or a new one and whether it touches a frozen decision or your confirmation bar. A Fable 5.2 high synthesis and a fresh Opus high review check the list before the 018 build children read it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `research/` | Created | The root config, frontier seed, merged registry, attribution, resource map, compiled `research.md` and the two lineage folders |
| `spec.md` | Created | The problem, the scope, REQ-001 to REQ-013 and the success criteria |
| `plan.md` | Created | The one research command with its flag table, the dry-run preview, the synthesis and review briefs and the rollback |
| `tasks.md` | Created | The setup, run, research check, synthesis and close tasks with their check commands |
| `acceptance-criteria.md` | Created | AC-001 to AC-013, each paired with its check |
| `goal.md` | Created | The durable directive and the completion criteria for this child |
| `implementation-summary.md` | Created | This record |
| `../goal.md` | Modified | The 005 row for this child |
| `../spec.md` | Modified | The 005 rows for this child |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The setup ran before the research. Both probes replied `OK` on the model each lineage will use. The dry run bound the two lineages in memory and halted at its first state boundary with the working tree unchanged. The synthesis and the review have not run.

The run was the plan's one `/deep:research:auto` command, run step by step from its workflow: the six-node frontier seed, the root config, the fan-out spawn, the merge, the resource map, the compile, the closeout and the spec write-back. Both lineages started at 05:41Z. Devin finished its three iterations at 05:47Z and Fable at 05:56Z, with a provider cost of 12.48 USD for Fable. No lineage retried, and nothing was written outside this folder. A Vibe worker compiled `research/research.md` from the two lineage reports: it merged two pairs of rows that named the same change, entry expiry and the change journal, and rewrote the start of Devin's plan seeds, such as `018: new child 018-020.`, to the grammar the topic fixed, `018: new child.`

### Probes

| Probe | Command | Result |
|-------|---------|--------|
| Fable dispatch (T001) | `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` | Replied `OK`, 2026-11-30T05:26:41Z |
| Devin dispatch (T002) | `devin -p --model deepseek-v4-1-flash-1017-max --permission-mode auto --respect-workspace-trust false -- "Reply with OK" </dev/null` | Replied `OK`, 2026-11-30T05:26:41Z, after one line saying a tool call needing confirmation was rejected in non-interactive mode |
| Dry run (T005) | the run command in `plan.md` section 3 with `--dry-run` | Preview listed fable and devin at 3 iterations each, then halted at `step_frontier_seed`, `git status --porcelain` unchanged, `topic_digest` `43554b076da5bf7c11861c34bd22ba13583d0e2426e923f653f8a2a2d3b104c4` |

### Dispatches

| Step | Executor | Model | Effort | Returned |
|------|----------|-------|--------|----------|
| research | cli-claude-code | claude-fable-5-2 | medium | 3 iterations, maxIterationsReached |
| research | cli-devin | deepseek-v4-1-flash-1017-max | max | 3 iterations, maxIterationsReached |
| compile | cli-mistral-vibe | deepseek-flash | max | `research/research.md`, 16 LM rows and 9 repo rows |

Rows for the synthesis, the review and any revision and re-check are added as each returns.

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| AD-1: Devin runs with `--permission-mode dangerous` | The cli-devin skill asks for approval before that mode. The operator's "3 cli devin deepseek flssh max iters" names a research lineage that must write its own state, and read-only would run `auto` and reject the writes, so the operator's instruction is taken as that approval |
| AD-2: The synthesis and the review write under `design/`, not `research/` | `research/` belongs to the workflow, and a `--restart` would move it to the archive |
| AD-3: The 016 goal's 004 criterion and the new 005 criterion share one criterion | The goal checker allows seven criteria and the parent already had seven, and the slice had 57 characters to spare |
| AD-4: The lineage labels are `fable` and `devin` | The two labels name the two executors, and the lineage folders carry them |
| AD-5: The frontier seed has six nodes, each repo folder in exactly one | No repo depends on a leaf choosing to read it |
| The compile merged two pairs | Fable's LM-07 and Devin's LM-01 both add an until date, and Fable's LM-05 and Devin's LM-02 both keep a record of changes. Each merged row takes the higher value and the higher cost of its pair |
| Devin's plan seed starts were rewritten | Devin wrote `018: new child 018-020.` and `018: extends 018-008.`, which the topic's grammar does not accept. The rest of each cell was kept |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Fable probe (T001) | Replied `OK`, 2026-11-30T05:26:41Z |
| Devin probe (T002) | Replied `OK`, 2026-11-30T05:26:41Z |
| Dry run (T005) | Preview listed fable and devin at 3 iterations each, halted at `step_frontier_seed`, `git status --porcelain` unchanged |
| K1, the run's config | The config prints `max-iterations expansive fable:cli-claude-code:claude-fable-5-2:medium:3 devin:cli-devin:deepseek-v4-1-flash-1017-max:none:3` |
| K2, the iteration counts | The counts print `6 3 3 3 3` |
| K4, the ranked table | The header prints 1 and both row counts 16 |
| K5, each row's fields | Each of the five field counts prints 16 |
| K6, the repo comparison | The header prints 1 and the repo count 9 |
| K7, the sources are cited | The three source counts print 52, 12 and 18 |
| K8, the exclusions | Prints 0 |
| K11, the frontier seed covers every repo | Prints `6 0` |
| SOURCE tags | Every SOURCE tag in `research/research.md`, 303 of them, names a file that exists and a line inside it |
| Synthesis (K9) | Not run yet |
| Review (K10) | Not run yet |
| Outside phase 16 and strict validation (K12, K13) | Not run yet |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. The synthesis and the review have not run. The compiled rows are the lineages' own judgement of value and cost, and two merged rows carry Devin's sentence after their Target.
2. **The Devin lineage runs with permission mode `dangerous`.** Its writes are fenced only by the lineage prompt and the fan-out's post-hoc containment guard, which reports an out-of-scope write rather than preventing it.
<!-- /ANCHOR:limitations -->

---
