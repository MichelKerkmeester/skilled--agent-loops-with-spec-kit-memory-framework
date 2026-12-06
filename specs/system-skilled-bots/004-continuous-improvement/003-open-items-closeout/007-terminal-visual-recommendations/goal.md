---
title: "Goal: Phase 7: terminal-visual-recommendations"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "terminal visual recommendations goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/007-terminal-visual-recommendations"
    last_updated_at: "2026-12-06T09:30:00Z"
    last_updated_by: "closeout-007-crate"
    recent_action: "Fixed review r3 N1 and closed the child"
    next_safe_action: "None: the child is Complete; the coordinator merges it"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "closeout-007"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 7: terminal-visual-recommendations

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Let the operator read the terminal screen as titled panes, find what needs them on one screen at any common size, and read a bot's reply as laid out text.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Only the crate side is built here: direction B with the Q149 polish, fable items 3.1 to 3.5, Q154 and the markdown blocks child 006 handed over. The runtime's `reason` and `detail` fields and `bots ui --no-motion` forwarding go to child 005. |
| D2 | The quiet Activity groups fold only when the whole list is taller than its pane, and a folded group opens while its heading or one of its rows is selected. |
| D3 | The compact bots column draws from 107 to 131 columns, six cells wide with its rule, so the detail pane still stands beside the list; 100 to 106 columns keep the earlier layout. |
| D4 | The column lists every bot the checkout defines, and a bot that never ran stands last with an idle mark. |
| D5 | This child's scenarios are BOT-120 to BOT-126. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`, run through `suite-lock.sh`, ends with every target `ok` and 0 failed.
- [x] `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` in the bots-tui crate both exit 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package .skilled/skills/system-skilled-bots/manual-testing-playbook` prints `PASS` with `scenarios=137` and `violations=0`.
- [x] `evidence/scenario-runs.md` holds, for each of BOT-120 to BOT-130, a latest stub row and a latest external row that read PASS, or SKIP with a named blocker.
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
| Step 1: direction B and the polish pass | Done | `75b3b13a07b`, `b16676a1ced`, `462051ae830`; `evidence/screens/step-1/` |
| Step 2: fold, compact column, every defined bot | Done | `775d76dc1a2`; `evidence/screens/step-2/` |
| Step 3: reasons, fresh weight, no motion, markdown blocks | Done | `6045d0e01d4`; `evidence/screens/step-3/`; suite 1122 passed |
| Scenario runs | Done | `evidence/scenario-runs.md`; BOT-129 last passed on the review r2 build |
| Q163: mode-2031 follow through the crate's own parser, r1 F5 and F6 | Done, reader replaced by Q164 | `evidence/red/scheme-report-*.txt`, `scheme-reports-guard.txt`, `waiting-count-overflow.txt` |
| Q164: pseudo-terminal interposer in front of crossterm, r1 F1 | Done | `evidence/red/interposer-*.txt`, `osc11-upper-case-late-answer.txt` |
| Review r2: Esc written alone, late pause, panic while lent, pause prefix, tests | Done | `a13cac19da9`; `evidence/red/r2-*.txt`; suite 1169 passed |
| Review r3 N1 and close: a pause drops a held report prefix | Done | `evidence/red/r3-pause-drops-prefix.txt`; suite 1169 passed; child Complete |

### Deviations and findings

| Item | Note |
|------|------|
| 3.6 theme follow | Built under Q158 as an OSC 11 re-probe, replaced under Q163 by mode-2031 reports read through the crate's own reader with a lifted copy of crossterm's parser, and replaced again under Q164 by a pseudo-terminal interposer in front of crossterm's own, unmodified reader. |
| BOT-066 and BOT-076 external runs | Those scenarios define no external variant, so they record SKIP with that blocker. |
| Suite count | 1122 against 1123 at `a727f995f8c`: 27 tests added, 28 removed with the retired frame, banner and status row. |
<!-- /ANCHOR:log -->
