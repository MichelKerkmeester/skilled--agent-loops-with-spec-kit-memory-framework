---
title: "Goal: Phase 7: channel-health"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "channel health goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health"
    last_updated_at: "2026-12-01T00:30:00Z"
    last_updated_by: "018-007-unit-orchestrator"
    recent_action: "Fixed every round one finding and met every criterion"
    next_safe_action: "Re-review the round one fixes, then merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-007"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 7: channel-health

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Keep channel listeners alive, show whether each is up, and print the channel signals an operator lacks, as phase 7 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | `bots schedule install listen:<channel>` renders a kept-alive job through the existing plist renderer. No new store: health is read from the listen lease. |
| D2 | `channel list`, `status` and the screen header print up-since or down. |
| D3 | Completing a link from a group prints one warning line. No rule changes. |
| D4 | A queued chat message gets one receipt line before the run's reply. A typing action is sent only where the platform has one. |
| D5 | `held` and `notApprover` with `lastAttemptAt` are additive. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in IO-13 IO-20 IO-10 IO-19 IO-35; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-13|IO-20|IO-10|IO-19|IO-35) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 017, 001 and 002 had merged at T000. 018.003 merged in as `975ec9d34d3` and 018.004 as `22207185807` |
| Build | Done | Built, pre-reviewed on Fable medium and reviewed once on Opus high under Q049, with all seven pre-review and all five round one findings fixed. `evidence/review.md` holds each finding with its commit and revert proof. The re-review of the round one fixes is pending |
| Acceptance criteria | Done | Every row of `acceptance-criteria.md` reads `Met` with the evidence observed at the close. npm 1032 passed in 60 files, cargo 352 passed, the playbook 58/0 and strict validation passed with 0 warnings |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review criterion accepts an Opus high row | Operator decision Q049 of 2026-11-30: Opus 5.5 high stands in for Fable while Fable is out until 2026-12-05 12:00 Europe/Amsterdam, and that review's rows read `opus \| high`. The pre-review rows stay `fable \| medium`. The criterion, S6 and AC-013 now accept either row |
<!-- /ANCHOR:log -->
