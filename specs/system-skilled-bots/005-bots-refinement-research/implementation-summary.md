---
title: "Implementation Summary: Bots refinement research"
description: "Thirty iterations across three executor lineages found that the bots architecture holds and that the real gaps sit at seams where two parts read one outcome differently, led by a chat resend that sends a queued line twice."
trigger_phrases:
  - "bots refinement research implementation summary"
importance_tier: "normal"
contextType: "research"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research"
    last_updated_at: "2026-12-09T23:15:45Z"
    last_updated_by: "generate-context"
    recent_action: "Synthesized 30 iterations into research.md"
    next_safe_action: "Plan R1 to R8 with /speckit:plan"
    packet_purpose: "Purpose: A ranked list of recommendations, each carrying a concrete failure, `path:line` evidence, the reason the current design misses it, the smallest change and a check against the decision records, with everything short of that bar recorded as an observation."
    blockers: []
    key_files:
      - "research/research.md"
      - "scratch/research-plan.md"
      - "research/findings-registry.json"
    session_dedup:
      fingerprint: "sha256:c50c83540df6b69127aaa5343c6b9b720ed57eeed3ea2ab152e78d4827039e96"
      session_id: "scaffold-005-bots-refinement-research"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Bots refinement research

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 005-bots-refinement-research |
| **Completed** | 2026-12-09 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The skilled bots skill does not need a redesign. Thirty iterations found its core sound, and found the real gaps at seams where two parts read one outcome differently. The worst is a chat line that is already queued, which the screen offers to resend, so the bot answers it twice.

### Bots refinement research

You get `research/research.md`, which holds 13 ranked recommendations. Each one names a failure, cites the code, names the guard that misses it and gives a one-file fix. The orchestrator confirmed each top-tier item in the code. The report also carries ten observations, thirteen ruled-out directions and five open questions. A Fable 5.2 medium planner scoped the run. Luna at max effort, OpenCode DeepSeek V4.1 Flash max and Vibe DeepSeek Flash ran it as three parallel lineages.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/research-plan.md` | Created | The planner's lenses, 20 questions, seeds, lineage split and recommendation bar |
| `research/` | Created | Lineage state, 30 iterations, merged registry, resource map and `research.md` |
| `research_archive/20261209T213942Z-vibe-readonly-abort/` | Created | The aborted first attempt, kept for audit |
| `spec.md`, `plan.md`, `tasks.md` | Modified | Packet docs, plus the generated findings fence in `spec.md` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The run took six steps:

1. A dry run with `fanout-run.cjs --preview` built all three lineage commands.
2. `frontier-admit.cjs seed` admitted six depth-1 nodes.
3. The first live attempt was stopped after about three minutes, because a read-only sandbox on the Vibe lineage denied its writes.
4. The relaunch ran all three lineages to their caps: Vibe 9 in 18 minutes, OpenCode 9 in 33 and Luna 12 in 92.
5. `fanout-merge.cjs` merged the registries, and `synthesis-closeout.cjs` recorded `synthesis_complete` through the append gateway.
6. Before ranking, the orchestrator re-opened the cited code for every top-tier item.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Luna got the runtime lineage | The planner rated runtime the deepest tracing work: runner, drain and installer |
| `--stop-policy=max-iterations` | The operator asked for 30 iterations, so convergence could not stop a lineage early |
| Restart instead of letting Vibe retry | Every retry would fail the same way, and the other lineages were only minutes in |
| Vibe's `retry` duplicate claim recorded as refuted | `request-drain.ts:746-747` quarantines chat retries, so only the `lost-claim` and `not drained` branches carry the risk |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Iterations on disk | `ls research/lineages/*/iterations/iteration-*.md \| wc -l` printed 30 |
| Runner exit | `FANOUT_EXIT 0`, all three lineages `fulfilled` |
| Merge | `fanout-merge.cjs` printed `"status":"ok","merged_lineages":3` |
| Top-tier claims | 13 items checked in code. One refuted, two partial, the rest confirmed (`research/research.md` section 18) |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No live run.** No test, bot, scheduler or channel was executed, so how often R1's race happens on a real host is unmeasured. A planted lost claim in `cli-chat.vitest.ts` would prove the fix.
2. **Some observations are lineage-verified only.** O1, O2, O6 and O7 were not re-opened by the orchestrator. Open the cited lines before you plan them.
<!-- /ANCHOR:limitations -->

---
