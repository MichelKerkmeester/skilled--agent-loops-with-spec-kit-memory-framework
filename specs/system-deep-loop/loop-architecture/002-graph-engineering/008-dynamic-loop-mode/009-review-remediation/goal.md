---
title: "Goal: Phase 9: review-remediation"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "review remediation goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/009-review-remediation"
    last_updated_at: "2026-12-11T06:26:21Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "b46f323b-9cb5-4afd-827d-6163a669614c"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 9: review-remediation

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Close every finding the three read-only checks raised against the /deep:loop mode, so its runner, routing, mirrors and docs agree and the checks it broke pass again.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Code and doc edits are made by DeepSeek V4.1 Flash max workers through cli-opencode's opencode-go route, with cli-mistral-vibe DeepSeek Flash as fallback, never Claude. A change that fails on both is logged as blocked. Generator scripts and checks are run by the orchestrator, because they author nothing. |
| D2 | Scope is every row of `scratch/findings-inventory.tsv` except the five spec.md names out of scope: the operator-gated skill-graph reindex (D-10), the probes that wait on it (D-11, PRB-01, PRB-02) and the root release note entry (C-11). |
| D3 | One brief per change. The orchestrator reads each diff and reruns that change's check before the next brief. |
| D4 | A hub file change bumps the hub patch version with a changelog line. |
| D5 | Work stays uncommitted and unpushed in worktree 673-dynamic-loop-mode. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `node --test` on `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/` and on `.skilled/skills/sk-doc/sk-create-goal/scripts/tests/` both exit 0, with no test count below 51 and 47.
- [x] `node .skilled/bin/compiled-route-admission.cjs --hub system-deep-loop` exits 0, and `compiled-route.cjs --hub system-deep-loop --prompt "use the system-deep-loop skill"` returns defer.
- [x] The four dsh and Vibe prompt and skill sync `--check` runs, `check-contract-drift.cjs`, `derive-command-bridges.cjs --check` and `command-catalog-mirror-check.cjs --strict` all exit 0.
- [x] The Gate 3 classifier vitest and the advisor divergence ratchet vitest both pass.
- [x] A rerun of the failing battery rows of skilled-alignment run `20261211T050326Z` passes every row except `S7-skill-graph-freshness`, which waits on the operator reindex.
- [x] Every row of `acceptance-criteria.md` is Met, and validate.sh --strict on this folder prints RESULT: PASSED.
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
| Plan | Done | spec.md, plan.md, tasks.md and acceptance-criteria.md written, validate.sh --strict RESULT: PASSED |
| W5 + verification + step 7 reviews 1-5 | In progress | T052-T067 done (loop 72/72, goal 48/48, battery 8/9, AC 8/8 Met); review 5 REQUESTED_CHANGES, T068 + sixth review approved |
| Step 7 reviews 6-10 + closeout | Done | T068-T081; review 10 APPROVED (3 P2 follow-ups); loop tests 78/78, goal 48/48, sweep 207,656/0 and 33,792/0, workspace loop_cap 1; validate --strict 009 PASSED, --recursive 008 10x PASSED |

### Deviations and findings

| Item | Note |
|------|------|
| None yet | - |
<!-- /ANCHOR:log -->
