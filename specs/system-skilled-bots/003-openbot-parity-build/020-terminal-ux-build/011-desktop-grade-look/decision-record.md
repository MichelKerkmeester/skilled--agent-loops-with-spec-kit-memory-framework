---
title: "Decision Record: Phase 11: desktop-grade-look"
description: "Why the research runs as one pi lineage of the fan-out runner and stops before the workflow's own synthesis, and the operator's Q108 that set the unit's shape."
trigger_phrases:
  - "desktop grade look decision record"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look"
    last_updated_at: "2026-12-03T20:00:00Z"
    last_updated_by: "020-011-stage-1"
    recent_action: "Recorded the one-lineage research run and Q108"
    next_safe_action: "Add the design's decisions at stage 3"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-011-stage-1"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Phase 11: desktop-grade-look

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The research runs as one `pi` lineage of the fan-out runner

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The unit orchestrator, on the coordinator's order to follow 019.001's fan-out and lineage pattern with one lineage `pi` at 12 |

---

<!-- ANCHOR:adr-001-context -->
### Context

The operator chose 12 DeepSeek flash max iterations through `cli-pi` and a Fable synthesis (Q108). The coordinator's order asks for 019.001's fan-out and lineage pattern with one lineage `pi` at 12, and stops this stage before the synthesis. The `/deep:research` command runs a matrix that expands to one lineage on its single-executor path, and `fanout-run.cjs` refuses a one-lineage matrix unless `--only-lineage` names the lineage, the flag a rerun of one lineage uses.

### Constraints

- The run writes only this child's `research/` folder.
- Fable writes the synthesis at stage 2, so this stage must not run the workflow's synthesis or save phases.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: the workflow's fan-out steps (root config, expansive frontier seed and `fanout-run.cjs`) with the matrix `{"kind":"cli-pi","model":"deepseek-v4.1-flash-1017","reasoningEffort":"max","iterations":12,"label":"pi"}` and `--only-lineage pi`, stopping before `phase_synthesis`.

**How it works**: `fanout-run.cjs --preview --only-lineage pi` printed the lineage command `pi -p --offline --model llmgateway/deepseek-v4.1-flash-1017 --thinking max`, so the matrix's bare roster literal reaches the operator's named route. The lineage runs every iteration in one `pi` process under `research/lineages/pi/`, with `PI_BLACKHOLE_PASSIVE=true` set as the cli-pi skill asks.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fan-out runner, one lineage `pi`, `--only-lineage`** | 019.001's layout, one command to re-run a dropped lineage, no synthesis to skip by hand | Passes the runner's one-lineage guard through its rerun flag | 8/10 |
| Single-executor `/deep:research` workflow with a `cli-pi` executor | The command's own path for one executor | No lineage folder, and the orchestrator drives each of 12 iterations by hand through its loop steps | 6/10 |

**Why this one**: it gives the coordinator the lineage layout it asked for, and the guard's stated reason, that a one-lineage run skips the synthesis and save phases, is what this stage is ordered to do.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- The run's state sits at `research/lineages/pi/`, the same layout as 019.001 and 016.006.
- A dropped lineage re-runs with the same command on `cli-pi`, then with a `cli-devin` matrix.

**What it costs**:
- The seeded six nodes fill the run's node cap of six at 12 iterations, so the frontier cannot grow past depth 1. Mitigation: each node is broad enough for about two iterations, and leaves can still record follow-up questions.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A DevPass quota or auth stop ends the lineage early | M | Re-run on `cli-pi`, then `cli-devin`, and report the iterations each run completed |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The operator asked for the research (Q108) |
| 2 | **Beyond Local Maxima?** | PASS | The single-executor path was weighed above |
| 3 | **Sufficient?** | PASS | One lineage of 12 iterations is the operator's choice |
| 4 | **Fits Goal?** | PASS | Stage 1 of the four stages in `spec.md` |
| 5 | **Open Horizons?** | PASS | The synthesis stage reads the run's registry unchanged |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `research/deep-research-config.json`, `fanout-config.json`, `fanout-research-topic.txt` and `frontier-seed.json`, written before the spawn.
- `research/lineages/pi/`, written by the run.

**How to roll back**: revert the commit that adds `research/`. No file outside this folder changes.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q108 | A new child `020-terminal-ux-build/011-desktop-grade-look` researches how to make the terminal app look like a dedicated desktop app, like the context repos and Warp, while it stays a terminal app, then writes a design for the operator to approve and builds it. The research is 12 DeepSeek flash max iterations through `cli-pi`, then a Fable 5.2 medium synthesis peer-reviewed by Opus medium. The build joins the crate order after 020.010 cut 2. | The operator asked on 2026-12-03 at about 20:55 and chose the three recommended answers the coordinator offered. The epic decision record holds the full row. | None | `spec.md`, REQ-001 to REQ-004, the 020 parent's phase map and PD-1 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q108
<!-- source: the epic decision record's Q108 row and appendix entry at 115075a478c -->

Request:
```text
Also add new phase that research on how to upgrade the ui ux of the terminal app in a way that it looks more like a dedicated desktop app visually like the repo's in context whilst still being a terminal, kinda like warp also
```

Questions and answers:
```text
Where should the new research phase live? -> 020.011 child (Recommended)
How should the research run? -> DeepSeek x12 + Fable synth (Recommended)
What should the phase deliver? -> Research, design and build
```

Options not chosen:
```text
Epic phase 021, which would amend goal criterion 2, or a separate packet. DeepSeek x20 + Fable x5, or DeepSeek x6 quick. Research and mockups only, or research and design only
```
<!-- /ANCHOR:operator-answers-verbatim -->
