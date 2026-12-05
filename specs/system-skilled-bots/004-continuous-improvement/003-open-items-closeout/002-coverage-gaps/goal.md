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
    last_updated_at: "2026-12-05T17:30:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "closeout-002"
      parent_session_id: null
    completion_pct: 0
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

**Objective:** Fill the coverage gaps the parity build left, so every component has a picture, every comparison shot settles on its own text, every manual check is a runnable scenario and every fixture conversation is drawn.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No file under the crate's `src/` or the runtime's `lib/` changes here. The fixtures reach crate tests only after the crate lane has merged and the coordinator says so. |
| D2 | Every shot comes from the real release binary through the capture harness copy in `scratch/capture/`, never drawn by hand. |
| D3 | A real-window turn is the operator's alone. An agent runner records it SKIP with the blocker and runs the headless part. |
| D4 | Each new scenario runs twice through an external DeepSeek worker, with the stub executor and with cli-pi on llmgateway glm-5.3-flash (Q146). |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `ls .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png | wc -l` prints `35` and `components/index.md` holds rows 30 to 35.
- [ ] `evidence/cut2/README.md` records the new shot list settling at least 86 of 87 shots on both cut 2 binaries, with the masked equality count.
- [ ] `rg -c '^\| 1(0[5-9]|1[01]) \|' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `7`.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=90` and `violations=0`.
- [ ] `rg -c '^\| BOT-09[0-9]|^\| BOT-089' evidence/scenario-runs.md` prints `4`, one row per scenario and executor.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this child> --strict` prints `RESULT: PASSED`.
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
| Cut 2 retake | Done | `b72e9eb09bb`, 86 of 87 settle on each binary |
| Q148 polish mockups | Done | `b18b7c058e4` |
| BOT-089 and BOT-090 with their Q146 runs | In Progress | `evidence/scenario-runs.md` |

### Deviations and findings

| Item | Note |
|------|------|
| Links, block quotes, tables and rules draw as raw markdown text | Shots 105 and 111. `src/text/markdown.rs` has no table, quote or link handling. A finding for child 006 or 007, not fixed here. |
<!-- /ANCHOR:log -->
