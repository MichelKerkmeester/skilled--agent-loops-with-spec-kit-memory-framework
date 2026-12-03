---
title: "Goal: Phase 9: screen-commands"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "screen commands goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
    last_updated_at: "2026-11-29T18:41:04Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-009"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 9: screen-commands

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** The screen runs operator verbs from its command menu, filters and drills into its lists and greets a new repository with a check page, as phase 9 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The keys are the ones `016.004`'s `design/key-map.md` lists, and that file replaces 009's approved `design/key-map-delta.md`, which stays unchanged as the record of Q040. This child binds the keys of its parity rows: `/` and `Ctrl+P` open the command menu, `?` opens help, `j` and `k` move a list, `Ctrl+C` and `Ctrl+D` take two presses. `Ctrl+L`, `Ctrl+Z`, `Ctrl+U`, `Ctrl+J`, `Left`, `Right`, `Home` and `End` are new. It keeps every key the operator approved in 009's delta (Q040): `r` refreshes the visible tab, `Enter` drills into a row on Activity and Routines and `y` sends a menu confirm line. `/` now opens the menu, so the row filter is the menu command `filter <text>`, a changed meaning the operator is to confirm. The crate wave opens on its Approved row. |
| D2 | Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line. It follows the approved parity key map and interaction spec of `016.004`. |
| D3 | The first-run page draws only when the repository has no bot. |
| D4 | `bots chat <id> --list [--json]` is a read and stays open inside a bot run. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for t in io_12_ io_25_ io_30_ io_33_ ui_02_ ui_07_ ui_17_ ui_09_ ui_26_ ui_27_ ui_32_ ui_20_ ui_15_ ui_18_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/acceptance-criteria.md` prints nothing.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, since 016.004 merged as `7abc37ddf0d`, and it must still pass.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017, 018.003, 018.007 and 018.008 have not merged. 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is"), so the last criterion passes today. 017 merged as `e96dc2fa237`. |
| Build, review fixes and Z4 | Done | Every criterion is ticked from the final state on `ef73591c701`. The crate loop prints a count of at least `1` per prefix, npm and typecheck exit 0, fmt, clippy and cargo test exit 0, the playbook prints `PASS` with `scenarios=58` and `violations=0`, `evidence/review.md` holds 10 `fable \| medium \| pass` rows and no fail row, strict validation passes with no `Unmet` row and the key map approval row prints `1`. The Fable medium re-review of the round one fixes is next |
| Build | Pending | Nothing is built at `d90d0bcfd1f`. The row checks fail today. The regression gates pass today and must still pass |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| Eleven parity rows join on 2026-11-30 | Section 8 step 3 of `016.004`'s `design/interaction-spec.md` gives this child UI-02, UI-07, UI-17, UI-09, UI-26, UI-27, UI-32, UI-20, UI-19, UI-15 and UI-18. `016.004`'s `design/key-map.md` replaces the approved delta, and every key of that approved delta is kept. The P0 rows' tests join the crate loop of criterion 1. UI-19 is P1, because its rule lets it wait |
| The approved delta keys are restored on 2026-11-30 | The operator approved 009's delta on 2026-11-29 (Q040), so no auto-decision may drop its keys. `r`, `Enter` on Activity and Routines, `y` on a menu confirm line and the read commands `open` and `bot` stay, with REQ-019 to REQ-022. `/` and the confirm line change meaning, for the operator to confirm |
<!-- /ANCHOR:log -->
