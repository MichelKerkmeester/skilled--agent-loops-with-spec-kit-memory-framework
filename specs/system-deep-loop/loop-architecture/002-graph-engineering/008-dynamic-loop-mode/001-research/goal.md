---
title: "Goal: Phase 1: research"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research"
    last_updated_at: "2026-12-10T17:31:03Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "claude-opus-2026-12-10"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Phase 1: research

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Answer the ten dynamic-loop research questions with checked evidence and turn the answers into a ranked recommendation list, a loop-spec contract and a later-phase proposal.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The research runs through /deep:research as one fan-out of two five-iteration lineages, a-opencode-go and b-vibe. |
| D2 | A recommendation needs all five parts of the evidence bar: a concrete failure, path:line evidence, why the current guard misses it, the smallest change, and a check against the decision records. Anything less is recorded as an observation. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] research/lineages holds iteration files from both lineages, 10 in total.
- [x] research/research.md answers all ten research questions, each with at least one cited path:line.
- [x] implementation-summary.md holds the ranked recommendations, the loop-spec contract with the bots open-work loop example and the later-phase proposal.
- [x] validate.sh --strict on this folder prints RESULT: PASSED.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Fan-out run | Done | 10 iteration files across research/lineages, both exits 0 |
| Synthesis | Done | research/research.md answers all ten questions with checked path:line evidence |
| Summary | Done | implementation-summary.md holds the ranked list, the loop spec contract with the bots 005/011 example and the phase proposal |
| Validation | Done | validate.sh --strict printed RESULT: PASSED (errors=0 warnings=0) |

### Deviations and findings

| Item | Note |
|------|------|
| Citations | The orchestrator corrected three worker citations: fanout-run.cjs:885, git-worktree-guard/README.md:23, and the write-set graph being unwired |
<!-- /ANCHOR:log -->
