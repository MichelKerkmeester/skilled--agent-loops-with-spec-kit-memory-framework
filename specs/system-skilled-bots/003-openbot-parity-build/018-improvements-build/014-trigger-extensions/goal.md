---
title: "Goal: Phase 14: trigger-extensions"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "trigger extensions goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
    last_updated_at: "2026-11-29T18:41:08Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-014"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 14: trigger-extensions

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** A polling bot resumes from its cursor, the intake reconciles by poll under one key, and a routine holds several cron starts, as phase 14 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A cron bot with `cursor: true` gets `SKILLED_BOT_CURSOR`, and its last `[CURSOR] <value>` line is stored only on a completed run. The polling bot queues nothing. |
| D2 | T001 settles the shared key before any poller: which ClickUp field identifies one entry into a status, and whether the poll can rebuild 010's key. |
| D3 | The poller runs inside the operator-side intake, never in a precheck and never in a bot. Its ClickUp API credential is a vault name, never a value in a file, argv or plist. |
| D4 | The one-start rule lifts for cron beside cron and for one cron beside one event start. Calendar entries merge into one job, and the 15-minute floor is measured over the merged slots. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in WF-15 WF-17 IO-37; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(WF-15|WF-17|IO-37) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions/acceptance-criteria.md` prints nothing.
- [x] `rg -c -i '^\| \*\*Shared key\*\* \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions/decision-record.md` prints `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017 and 018.010 are in the base `c794be3a0e7`, and 018.011 and 018.013 merged into the worktree at `0f586d11c8f` before the tasks they gate |
| Build | Done | T000 to T009 and Z1 to Z5 are committed. The round two Fable 5.2 medium review of `61ee670d17e` passed, and the round three re-check of `77c8ca77bdc` passed its three P2 fixes. The suite passes 68 files and 1438 tests, and the playbook validator prints `PASS` with `scenarios=58` and `violations=0` |
| Acceptance criteria | Met | All eleven rows of `acceptance-criteria.md` read `Met` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
