---
title: "Goal: Phase 1: deferred-review-findings"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings"
    last_updated_at: "2026-12-05T16:20:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "89ccf26b-46fe-4aad-ab79-61aad588531b"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Phase 1: deferred-review-findings

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Close the deferred review findings of the terminal UX build in the crate lane (the OSC 8 cost of long links, a failed line landing in another conversation's draft, the packager's crate walk, the stale `crates/` redirect and the Q143 visibility narrowing) and tick the open checklist rows of 020.006 and 020.007 on honest checks, so that `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` through `suite-lock.sh` exits 0; `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml dl_11_a_long_link_costs_one_pair_per_row` and `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` each print `1 passed`; `python3 -m pytest -q .skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py` exits 0; `rg -c '^- \[ \] CHK-[0-9]+ \[P0\]' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/tasks.md specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/tasks.md` prints nothing; `rg -c '^\| BOT-(089|090) \|' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings/evidence/scenario-runs.md` prints `4`; and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings --strict` prints `RESULT: PASSED`.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Each link cell keeps its whole OSC 8 pair in the buffer, and only the backend wrapper joins neighbouring same-target cells of one draw, so the split-link fix stays as built. |
| D2 | The chat send's reply names its conversation inside the crate, so no runtime TypeScript file changes. |
| D3 | The narrowing keeps an item `pub(crate)` only when the compiler refuses the narrower visibility. |
| D4 | History is never rewritten: commit `9f18a27505c`'s message is recorded only. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` through `suite-lock.sh` exits 0
- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml dl_11_a_long_link_costs_one_pair_per_row` and `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` each print `1 passed`
- [x] `python3 -m pytest -q .skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py` exits 0
- [x] `rg -c '^- \[ \] CHK-[0-9]+ \[P0\]' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/tasks.md specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/tasks.md` prints nothing
- [x] `rg -c '^\| BOT-(089|090) \|' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings/evidence/scenario-runs.md` prints `4`
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/001-deferred-review-findings --strict` prints `RESULT: PASSED`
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
| Baseline | Done | `cargo test --locked` through `suite-lock.sh`: 1090 passed, 0 failed, 1 ignored, exit 0 |
| Fixes and narrowing | Done | `tasks.md` T003 to T011 |
| Scenario runs | Done | `evidence/scenario-runs.md`: four PASS rows |
| Final gate | Done | suite 1092 passed, 0 failed, 1 ignored, exit 0; fmt 0; clippy 0; pytest 49 passed |
| Review r1 fixes | Done | opus medium PASS 0/0/4; the four P2s fixed; suite 1093 passed, 0 failed, 1 ignored, exit 0 |

### Deviations and findings

| Item | Note |
|------|------|
| Behaviour fixes and docs written by the orchestrator | Each fix needed a red run and judgement on the result, so cli-pi workers took the mechanical narrowing and every scenario run, as the operator's Q146 and the coordinator asked |
<!-- /ANCHOR:log -->
