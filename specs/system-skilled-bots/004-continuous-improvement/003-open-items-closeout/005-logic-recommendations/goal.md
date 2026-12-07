---
title: "Goal: Phase 5: logic-recommendations"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "logic recommendations goal"
  - "run control goal"
  - "provider wait goal"
  - "drain lanes goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/005-logic-recommendations"
    last_updated_at: "2026-12-06T05:00:00Z"
    last_updated_by: "build-step"
    recent_action: "Closed review r3's three P2; every acceptance row Met"
    next_safe_action: "Coordinator merges the lane"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "build-005-logic-recommendations"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 5: logic-recommendations

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Let an operator end, explain and inspect a bot run with one command each, and let the queue wait out a provider outage, retry only what never started and run bots that cannot collide side by side.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The activity and status payload fields are additive and the payload contract major stays 1 |
| D2 | An orphaned claim counts as dispatched when a lease side file or a run record names its request |
| D3 | Only a bot in its own worktree or under a read-only sandbox gets a drain lane of its own |
| D4 | The screen halves are child 007's; this phase ships the CLI and payload fields only and never edits `runtime/bots-tui` |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `npm test` and `npm run typecheck` in `.skilled/skills/system-skilled-bots/runtime`, run through `suite-lock.sh`, both exit 0.
- [x] The deep-loop runtime's full `npm test` through `suite-lock.sh` and its `npm run typecheck` both exit 0, because `executor-audit.ts` gained `abortSignal`.
- [x] `evidence/scenario-runs.md` in this phase holds a stub row and an external row for each of BOT-140 to BOT-153.
- [x] The playbook validator run with `--package .skilled/skills/system-skilled-bots/manual-testing-playbook` prints `violations=0`.
- [x] `validate.sh` on this phase with `--strict` prints `RESULT: PASSED`, and every row of its `acceptance-criteria.md` reads Met except the review row.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Items 1.5 to 1.13 and the inherited halves | Done | Red runs in `evidence/red/`, the new test files green |
| Scenario runs | Done | `evidence/scenario-runs.md` |
| Review r3 fixes (spawn callback guard, child before token, SIGKILL survivor, leftover child in activity and stop) | Done | `evidence/r3/`, BOT-155 new, BOT-145 rerun, 4 PASS |
| Review r2 fixes (live child, recovery cap, unknown run) | Done | `evidence/r2/`, BOT-143 and BOT-154 rerun |
| Review r1 fixes and the Q156 recovery | Done | `evidence/r1/`, BOT-154, 14 rerun rows PASS |

### Deviations and findings

| Item | Note |
|------|------|
| 1.6 recovery preamble | Built opt-in in the r1 round by operator ruling Q156 |
| Payload contract | The major was not bumped, because every field is additive (D1) |
<!-- /ANCHOR:log -->
