---
title: "Goal: Phase 6: declared-workflows"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "declared workflows goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows"
    last_updated_at: "2026-11-30T21:30:00Z"
    last_updated_by: "018-006-unit-orchestrator"
    recent_action: "Met every completion criterion at the close"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-006"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 6: declared-workflows

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Declare and check a workflow file, its steps and an event start through the one checker, with no step starting a run, as phase 6 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | This child owns the whole workflow file shape, `needs` included. `needs` is parsed and checked here and has no runtime effect until 011. |
| D2 | `bots workflow check` is a pure read through the existing checker. There is no second checker. |
| D3 | No step starts a run. A step names a bot and the precheck that bot's `BOT.md` declares. |
| D4 | `TRIGGER_KINDS` gains `event`. An event start is the routine's one start, renders no launchd job and is fed by the queue. An unknown source is refused `routine-event-source-unknown`. |
| D5 | Hard ids: `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle`, `workflow.event-source-unknown`. Advisory ids: `workflow.quarantined-events`, `workflow.seen-folder-large`. |
| D6 | Each hard id has a defect fixture. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in WF-05 WF-07 WF-03 WF-08; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(WF-05|WF-07|WF-03|WF-08) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows/acceptance-criteria.md` prints nothing.
- [x] `ls -d .skilled/skills/system-skilled-bots/scripts/fixtures/workflow-*/ | rg -c .` prints at least `7`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/006-declared-workflows` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017, 018.001 and 018.002 merged before W1, and 018.005 merged as `84336640200`, brought in as `d94aef618c7` |
| Build | Done | Built, pre-reviewed and reviewed once, with every finding fixed. `evidence/review.md` holds each finding with its commit |
| Acceptance criteria | Done | Every row of `acceptance-criteria.md` reads `Met` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review criterion accepts an Opus high row | Operator decision Q049 of 2026-11-30: Opus 5.5 high stands in for Fable when Fable usage runs out, and that review's rows read `opus \| high`. The pre-review and r1 rows stay `fable \| medium` |
<!-- /ANCHOR:log -->
