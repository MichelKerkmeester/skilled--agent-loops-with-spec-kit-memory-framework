---
title: "Goal: Phase 3: screen-fixes"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "screen fixes goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes"
    last_updated_at: "2026-11-29T18:40:58Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-003"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 3: screen-fixes

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Close the eleven deferred screen findings so the chat tab holds its place and the screen never draws wrong data, as phase 3 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No key is added. That holds for the sixteen parity rows too, as section 7 of `016.004`'s `design/interaction-spec.md` confirms. |
| D2 | The picker selects by bot id. An in-flight send stays bound to the bot and conversation it was sent to. |
| D3 | A payload without its envelope key is an error, never an empty list. A read cancelled at quit is not a timeout. The first poll draws no other checkout's rows. |
| D4 | `--ascii` draws only bytes below 0x80. It follows the approved parity key map and interaction spec of `016.004`. |
| D5 | A frame fixture changes only when a finding or a parity rule requires it, and then the packet copy changes in the same commit. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for t in io_06_ io_16_ io_32_ ui_21_ ui_25_ ui_06_ ui_22_ ui_01_ ui_29_ ui_13_ ui_12_ ui_11_ ui_14_ ui_08_ ui_23_ ui_24_ ui_28_ ui_10_ ui_16_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/acceptance-criteria.md` prints nothing.
- [x] `rg -c '^\| `--(repo|skilled-tree|mono|ascii|version|bell)' .skilled/crates/bots-tui/README.md` prints `6`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Met | 018.017 and 018.001 merged before the base `1f9668be83d`, and 016.004 merged as `7abc37ddf0d` |
| Build | W1 done | Every `io_` and `ui_` prefix of criterion 1 prints `1` or more, and the crate gate, `npm test` (844) and the playbook (58/0) pass. Z1, Z5 and the review wait for 018.002 |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` |
| Phase closed | Done | 2026-11-30, after three Fable medium review rounds, the third a pass. Every criterion met at HEAD and strict validation PASSED with 0 warnings |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| Sixteen parity rows join on 2026-11-30 | Section 8 step 2 of `016.004`'s `design/interaction-spec.md` gives this child UI-21, UI-25, UI-06, UI-22, UI-01, UI-29, UI-13, UI-12, UI-11, UI-14, UI-08, UI-23, UI-24, UI-28, UI-10 and UI-16. Their tests join the crate loop of criterion 1, and `--bell` makes the README list six flags |
<!-- /ANCHOR:log -->
