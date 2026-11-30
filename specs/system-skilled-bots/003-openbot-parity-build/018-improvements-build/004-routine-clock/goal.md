---
title: "Goal: Phase 4: routine-clock"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "routine clock goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock"
    last_updated_at: "2026-11-30T22:10:00Z"
    last_updated_by: "018-004-unit-orchestrator"
    recent_action: "Fixed every round one finding and met every criterion"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-004"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 4: routine-clock

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Each routine shows its next fire, last run and missed slots, sends one failure notice per streak and can be previewed before it is live, as phase 4 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A failure message goes out only when the failure streak is one. A local-only bot gets one inbox notice. |
| D2 | The routine state file records the last run id, instant and outcome. A skipped slot is reported as missed and never fired. |
| D3 | `nextFireAt`, `lastRun`, `lastFire` and `missed` are additive on each routines row. |
| D4 | `bots schedule preview <id>` is a pure read. `schedule` stays in `CHILD_REFUSED_VERBS`. |
| D5 | `fatigueThreshold` defaults to 10. The fatigue question names the most frequent failure reason. |
| D6 | The text row prints `what`. The streak is computed from one records read per call. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in IO-03 IO-11 IO-08 IO-18 IO-21 IO-24; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-03|IO-11|IO-08|IO-18|IO-21|IO-24) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `bash -c 'for v in "run x" drain "schedule preview x"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `3`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017 (`e96dc2fa237`) and 018.002 (`ba90ffa9651`) merged before W1. 018.003 was brought in as `d9bae33f707` and 018.006 as `8eda72c9d43` |
| Build | Done | Built, pre-reviewed on Fable medium and reviewed once on Opus high under Q049, with all eight pre-review and all ten round one findings fixed. `evidence/review.md` holds each finding with its commit and revert proof. The narrow round two on Opus high passed with 1 P2, fixed in `14e291702ae` |
| Acceptance criteria | Done | Every row of `acceptance-criteria.md` reads `Met` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review criterion accepts an Opus high row | Operator decision Q049 of 2026-11-30: Opus 5.5 high stands in for Fable while Fable is out until 2026-12-05 12:00 Europe/Amsterdam, and that review's rows read `opus \| high`. The pre-review rows stay `fable \| medium`. tasks.md S6 and AC-014 accept either form, AC-014 through the V-S6 fence because a table cell cannot hold the alternation |
<!-- /ANCHOR:log -->
