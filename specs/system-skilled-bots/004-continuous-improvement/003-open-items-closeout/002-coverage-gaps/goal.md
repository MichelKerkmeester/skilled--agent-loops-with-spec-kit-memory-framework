---
title: "Goal: Phase 2: coverage-gaps"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "coverage gaps goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/002-coverage-gaps"
    last_updated_at: "2026-12-05T21:00:00Z"
    last_updated_by: "closeout-002-r1"
    recent_action: "Closed the child after review r2 PASS"
    next_safe_action: "None, the child is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "closeout-002"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 2: coverage-gaps

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Fill the coverage gaps the parity build left, so every component has a picture, every comparison shot settles on its own text, every manual check is a runnable scenario and every fixture conversation is drawn and read by a crate test.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No file under the crate's `src/` or the runtime's `lib/` changes here. The fixtures reach crate tests only after the crate lane has merged, and those tests pin today's behaviour. |
| D2 | Every shot comes from the real release binary through the capture harness copy in `scratch/capture/`, never drawn by hand. |
| D3 | A real-window turn is the operator's alone. An agent runner records it SKIP with the blocker and runs the headless part. |
| D4 | Each new or changed scenario runs twice through an external DeepSeek worker, with the stub executor and with cli-pi on llmgateway glm-5.3-flash (Q146). |
| D5 | This child's scenarios are BOT-094 and BOT-095, because child 001 holds BOT-089 and BOT-090. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `ls .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png | wc -l` prints `35` and `components/index.md` holds rows 30 to 35.
- [x] `bash evidence/cut2/equality.sh evidence/cut2/frames/base evidence/cut2/frames/end` prints `ages=83/86 all=84/86`, and the 86-row cut 2 list records no shot at the timeout on either binary.
- [x] `rg -c '^\| 1(0[5-9]|1[01]) \|' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `7`, and `cargo test --locked --test conversations` in the bots-tui crate passes over the six fixture conversations.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0`, and BOT-094 and BOT-095 are indexed.
- [x] `rg -c '^\| BOT-09[45] \|' evidence/scenario-runs.md` prints `4`, one row per scenario and executor.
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
| Q144 reference pack | Done | `8ee500f55ff` |
| Six component pictures | Done | `be8948ef239` |
| Fixture conversation shots 105 to 111 | Done | `eaaa9b8c279` |
| Cut 2 retake | Done | `1fe76738e86`, the 86-row list settles 86 of 86 on each binary, none at the timeout |
| Q148 polish mockups | Done | `b18b7c058e4` |
| BOT-094 and BOT-095 with their Q146 runs | Done | `evidence/scenario-runs.md`, four rows, rerun after the r1 changes |
| Review r2 PASS 0/0/2, both P2s fixed | Done | the wrap check in `tests/conversations.rs` now fails on truncation, shown red in `evidence/mutations.txt`; this progress row and the acceptance completion field corrected |
| Review r1 fix round | Done | shot 29 dropped as unreachable, equality script and frames committed, BOT-095 shot 15 check, BOT-094 replies per executor, ids renumbered, fixture crate tests |

### Deviations and findings

| Item | Note |
|------|------|
| Links, block quotes, tables and rules draw as raw markdown text | Shots 105 and 111, and pinned as today's behaviour by `tests/conversations.rs`. `src/text/markdown.rs` has no table, quote or link handling. A finding for child 006 or 007, not fixed here. |
| Cut 2 shot 29, `chat-no-bot`, dropped | Start-up always chooses a bot, so the `No bot chosen` welcome (`components/empty_state.rs`, `components/welcome.rs`) cannot be reached from start-up. Whether a later path reaches it is untraced. Handed to child 009's screenshot refresh, or child 007 if the state is to be removed. |
<!-- /ANCHOR:log -->
