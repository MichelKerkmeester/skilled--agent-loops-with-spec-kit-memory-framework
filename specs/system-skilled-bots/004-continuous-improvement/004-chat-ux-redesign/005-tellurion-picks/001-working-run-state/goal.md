---
title: "Goal: Phase 1: working-run-state"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/001-working-run-state"
    last_updated_at: "2026-12-08T09:15:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Nothing left to run"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-working-run-state"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 1: working-run-state

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Show each working run's age, and whether it has gone quiet or died, on the Activity tab and in the bots column, so an operator can tell a healthy run from one that needs a look.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The runtime, the `bots` CLI and every JSON payload stay as they are. Every field this phase reads is already in the activity payload. |
| D2 | The screen reads only the activity read it already polls: a working row's `at`, its `reason` and `progress.lastOutputAt`. No new read is added. |
| D3 | A working run is called `quiet` once its last output is more than five minutes old. A run with no output yet is never called quiet. The word is `quiet`, never `stalled`. |
| D4 | A dead run that still holds its bot shows the runtime's `leftover-child` reason in the existing stale-warning ink. No scored health rating and no new colour are added. |
| D5 | A working bot's second line in the bots column states its age and no quiet word. A dead run keeps its place in the attention order. |
| D6 | When a field is missing, the screen draws the line it drew before this phase. An `at` that does not parse draws `?` in the time column. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib activity_row` prints `test result: ok`, and `rg -n '"now"' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` prints nothing.
- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib sidebar` prints `test result: ok`, covering the `Working <span>` and `Needs a look` second lines.
- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib` prints `test result: ok` with `0 failed`, and its quiet cases draw `quiet 6m` for output six minutes old and leave the progress line unchanged at the five-minute bound.
- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib detail_block` prints `test result: ok`, covering the detail column and dock line `working · <span>`.
- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | grep -E '^test result|FAILED|panicked'` prints 16 `test result: ok` lines and no `FAILED` or `panicked` line.
- [x] `cargo clippy --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings` exits 0 with no warning, and `bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh` exits 0 with no `still failing:` line.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0 warnings=0`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

The evidence is the result recorded in the phase's acceptance criteria and implementation summary, observed on 2026-12-08. No command was run again for this goal.

| Item | State | Evidence |
|------|-------|----------|
| Activity time column shows the working age, not `now` (AC-001) | Done | `acceptance-criteria.md` AC-001: `--lib activity_row` printed `test result: ok. 11 passed; 0 failed`. The `"now"` search on `activity_row.rs` printed nothing and exited 1. |
| Dead run shows its reason in place of progress (AC-002) | Done | AC-002: the same `activity_row` run, dead-run test at `activity_row.rs:498`. |
| Bots column shows `Needs a look` for a dead run (AC-003) | Done | AC-003: `--lib sidebar` printed `test result: ok. 20 passed; 0 failed`, test at `sidebar.rs:929`. |
| Bots column shows `Working <span>` (AC-004) | Done | AC-004: the same `sidebar` run, tests at `sidebar.rs:912` and `sidebar.rs:869`. |
| Quiet line past five minutes (AC-005) | Done | AC-005: `--lib` printed `test result: ok. 633 passed; 0 failed`, tests at `activity_row.rs:544`, `attention.rs:519` and `attention.rs:533`. |
| Detail column and dock date the working row (AC-006) | Done | AC-006: `--lib detail_block` printed `test result: ok. 16 passed; 0 failed`, test at `detail_block.rs:1094`. |
| Crate suite, clippy and frames pass (AC-007) | Done | AC-007 and the Verification table in `implementation-summary.md`: 16 `test result: ok` lines, clippy exit 0, `write-frames.sh` exit 0 with no `still failing:` line. |
| Playbook has no stale quote and validates (AC-008) | Done | AC-008: the stale-quote search printed nothing. The validator printed `PASS ... violations=0 warnings=0`, exit 0. |

### Deviations and findings

| Item | Note |
|------|------|
| Quiet counts stdout only | `lastOutputAt` tracks the stdout log, while the runtime's stall watchdog also counts stderr. A run that reports only on stderr can read `quiet`. The word stays `quiet` and no action follows from it (`implementation-summary.md`, Known Limitations). |
| The bots column carries no quiet word | A quiet working bot reads `Working <span>` in the column, and the Activity row carries the word. `spec.md` records that a later phase can add it. |
<!-- /ANCHOR:log -->
