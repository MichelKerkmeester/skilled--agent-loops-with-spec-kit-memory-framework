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
    completion_pct: 0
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

**Objective:** The screen runs operator verbs from its palette, filters and drills into lists, and greets a new repository with a check page, as phase 9 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | New keys `/`, `r`, `j`, `k`, `?`, and `Enter` on Activity and Routines are listed in `design/key-map-delta.md`. That delta is superseded by the parity key map (Q042). It follows the approved parity key map and interaction spec of `016.004`. The crate wave opens only when the parity key map holds a row `\| **Approved** \| Met \|`. Where the parity key map differs, it wins. |
| D2 | Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line. It follows the approved parity key map and interaction spec of `016.004`. |
| D3 | The first-run page draws only when the repository has no bot. |
| D4 | `bots chat <id> --list [--json]` is a read and stays open inside a bot run. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in io_12_ io_25_ io_30_ io_33_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`.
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
| Depends on | Pending | 018.017, 018.007, 018.008 and 016.004 have not merged. 016.004 is the approved Claude Code parity key map and interaction spec, which this child's screen work follows. 017 merged as `e96dc2fa237`. |
| Build | Pending | Nothing is built at `d90d0bcfd1f`. The row checks fail today. The regression gates pass today and must still pass |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
