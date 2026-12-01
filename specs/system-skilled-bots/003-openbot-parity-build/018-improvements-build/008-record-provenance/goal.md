---
title: "Goal: Phase 8: record-provenance"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "record provenance goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
    last_updated_at: "2026-12-01T03:00:00Z"
    last_updated_by: "018-008-unit-orchestrator"
    recent_action: "Met every completion criterion at the close"
    next_safe_action: "Re-review the round one fixes, then merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-008"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 8: record-provenance

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Records name the surface, run, event and workflow they came from, and runs and lost events are listed by a verb, as phase 8 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A stored answer gains optional `surface`: `terminal` or `channel:<name>`. The screen answers through the CLI and reads `terminal`. |
| D2 | `bots runs` is a pure read over `run-history.ts`, newest first. |
| D3 | `status` lists quarantined requests by reason. The intake's 2xx half is 010's. |
| D4 | A memory entry gains optional `runId` as a sixth field. A five-field line still reads. |
| D5 | A status row gains `durationMinutes`, null when none was measured. |
| D6 | The run record gains nullable `workflow` and `request.eventKey`. `workflow` stays null until 011 sets it. |
| D7 | `status --unregister` prints the count of rows it hid. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in IO-14 IO-15 WF-11 IO-22 IO-23 WF-14 IO-34; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-14|IO-15|WF-11|IO-22|IO-23|WF-14|IO-34) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/acceptance-criteria.md` prints nothing.
- [x] `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs runs 2>&1 | head -1 | rg -c -e 'unknown verb' -e 'child-write-refused'` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017 merged as `e96dc2fa237`, 018.004 reached this worktree as `4ffd7620fba` and 018.007 as `0de205e0022` |
| Build | Done | Built, pre-reviewed on Fable medium and reviewed once on Opus high under Q049, with all eleven pre-review findings fixed and five of the seven round one findings fixed here. The coordinator took the routing finding to the integration branch. `evidence/review.md` holds each finding with its commit and revert proof. The re-review of the round one fixes is pending |
| Acceptance criteria | Done | Every row of `acceptance-criteria.md` reads `Met` with the evidence observed at the close. npm 1080 passed in 61 files through `suite-lock.sh` with exit 0, typecheck exit 0, the playbook 58/0 and strict validation passed with 0 warnings |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review criterion accepts an Opus high row | Operator decision Q049 of 2026-11-30: Opus 5.5 high stands in for Fable while Fable is out until 2026-12-05 12:00 Europe/Amsterdam, and that review's rows read `opus \| high`. The pre-review rows stay `fable \| medium`. The criterion, S6, CHK-034 and AC-013 now accept either row |
| The routing finding of round one is the coordinator's | Round one asked for STATUS keywords for `bots runs` in `ROUTER.md`. A router edit moves the compiled routes this child may not commit, so the coordinator lands it on the integration branch after the merge, and its review row reads `deferred` |
<!-- /ANCHOR:log -->
