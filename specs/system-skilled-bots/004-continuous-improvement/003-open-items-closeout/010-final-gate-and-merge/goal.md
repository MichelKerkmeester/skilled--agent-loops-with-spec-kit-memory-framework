---
title: "Goal: Phase 10: final-gate-and-merge"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "final gate and merge goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/010-final-gate-and-merge"
    last_updated_at: "2026-12-06T11:06:31Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "[SESSION-ID]"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 10: final-gate-and-merge

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Prove on the integration head that every scenario of the bots playbook holds when an external agent runs it on the stub and on a real external executor, then pass the whole gate and merge into main.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The run list is the validator's own scenario walk, and its count equals the validator's `scenarios=` count. |
| D2 | A scenario that dispatches a bot and ships no external variant runs on an adapted copy of its block (`cli-pi` on `glm-5.3-flash`, read-only), and Expected lines only the stub can produce are N/A there. |
| D3 | A scenario text defect is fixed in the scenario file and both variants rerun; a product defect is reported to the coordinator and its row stays FAIL. |
| D4 | The gate, the push, the merge and the worktree removal are the coordinator's steps, not the run lane's. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `rg -c '^\| BOT-[0-9]{3} \|' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/010-final-gate-and-merge/evidence/scenario-runs.md` prints the same number as the validator's `scenarios=` (160).
- [x] `rg -c '\| FAIL \|' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/010-final-gate-and-merge/evidence/scenario-runs.md` prints nothing once the owning lanes have fixed what the run found.
- [x] `rg -c 'LLMGATEWAY_API_KEY=[^<]' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/010-final-gate-and-merge/evidence` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/010-final-gate-and-merge --strict` prints `RESULT: PASSED`.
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
| Goal authored by `/create:goal` child | Done | `check-goal.cjs` on this child |
| Scenario list from the validator walk | Done | 160 ids, equal to `scenarios=160` |
| Full playbook run | Done | `evidence/scenario-runs.md`: 160 rows, all PASS, no FAIL row |
| Product faults found by the run and its reviews | Fixed | eight, see implementation-summary.md |
| Whole gate, push, merge | Done | Gate on `a2e0ce9a44e` at the baseline, pull request 122 merged as `1fe2078f7e8`, worktrees 638 to 657 removed (Q183) |

### Deviations and findings

| Item | Note |
|------|------|
| Adapted external runs | Scenarios without an external variant run an adapted copy of their block, see D2 |
<!-- /ANCHOR:log -->
