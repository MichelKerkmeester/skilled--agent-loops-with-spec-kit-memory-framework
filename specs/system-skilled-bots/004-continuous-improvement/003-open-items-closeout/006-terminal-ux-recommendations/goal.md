---
title: "Goal: Phase 6: terminal-ux-recommendations"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "terminal ux recommendations goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/006-terminal-ux-recommendations"
    last_updated_at: "2026-12-05T19:00:00Z"
    last_updated_by: "closeout-006-crate"
    recent_action: "Closed after review r2; every completion criterion holds"
    next_safe_action: "Coordinator merges the crate lane at the close commit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "closeout-006"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 6: terminal-ux-recommendations

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Let the operator reach, read and answer what needs them from any tab of the terminal screen, one key per step, with the screen saying which bot needs them and why.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Only the crate side of items 2.1, 2.4, 2.5, 2.6 and 2.7 and the markdown link drawing are built here. The runtime halves of 2.2, 2.3 and 2.8 go to child 005, and quotes, tables, rules and task items go to child 007. |
| D2 | A prompt moves on to the next waiting item after a landed answer only when `Alt+N` opened it, so an `Enter` on one row never chains into answering another. |
| D3 | Waiting items walk oldest first by the time each was asked, whatever order the inbox read lists them in. |
| D4 | A failure notice rings as `bots: <bot> run failed`, never as a question, and `--bell-failed` shares that one notice per failed run. |
| D5 | This child's scenarios are BOT-100 to BOT-105. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`, run through `suite-lock.sh`, ends with every target `ok` and more than 1101 tests passed.
- [x] `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` in the bots-tui crate both exit 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=98` and `violations=0`.
- [x] `rg -c '^\| BOT-10[0-5] \|.*\| PASS \|' evidence/scenario-runs.md` prints `12`, one PASS row per scenario and executor.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this child> --strict` prints `RESULT: PASSED`.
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
| Fast-forward to `5b3abed93dd` | Done | `git merge --ff-only system-skilled-bots` |
| Red runs for links, attention and notices | Done | `evidence/red-runs.md` |
| Items built with their unit tests | Done | `cargo test --locked --lib` 561 passed |
| Items built with the scenario-found fixes | Done | suite 1116 passed, 0 failed, 1 ignored, `EXIT 0` |
| Scenario runs | Done | `evidence/scenario-runs.md`, 12 PASS rows |
| Finish line on every tab, BOT-070 and BOT-075 on both executors | Done | coordinator ruling; 4 PASS rows, suite 1118 passed |

### Deviations and findings

| Item | Note |
|------|------|
| The first stub runs of BOT-100, BOT-102 and BOT-103 failed | The walk followed the newest-first inbox order, a bot a later read added never read as unseen, and a failure notice rang as a question. A second BOT-103 run then rang one failure twice across two reads. Each was fixed with a test and the scenario rerun. |
| BOT-101's world gave `pb-alpha` no status row | The column lists only bots a run or install has named, so the block now runs `pb-alpha` once. Listing never-run bots is handed on. |
| BOT-070 and BOT-075 | Their first reruns failed on the Chat tab's blank finish line and on their worlds. On the coordinator's ruling both were fixed here and pass on both executors. |
<!-- /ANCHOR:log -->
