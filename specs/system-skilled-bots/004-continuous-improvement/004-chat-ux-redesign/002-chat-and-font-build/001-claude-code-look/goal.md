---
title: "Goal: Claude Code look for the bots screen"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look"
    last_updated_at: "2026-12-07T15:40:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "b634c3f4-e652-4bd7-a4d8-75ad8e6917f3"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Claude Code look for the bots screen

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Draw the bots screen as direction C in Claude Code's colour roles on all four tabs, with Nerd Font icons behind a flag and today's marks as the fallback.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The palette lands in its own commit with its goldens before any layout change, so each golden diff carries one kind of change. |
| D2 | The branch is read with `git rev-parse --abbrev-ref HEAD`, no shell, once a read cycle, and a failure draws nothing. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look --strict` prints `RESULT: PASSED`.
- [ ] `rg -c --include-zero '\| (Unmet|Pending) \|' specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look/acceptance-criteria.md` prints `0`.
- [ ] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0, and `cargo clippy --locked --all-targets --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- -D warnings` exits 0.
- [ ] `rg -n 'COMPOSER_MAX_ROWS: usize = 6' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` prints one line.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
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
| Phase planned | Done | `validate.sh --strict` printed `RESULT: PASSED` on the plan |

### Deviations and findings

| Item | Note |
|------|------|
| None yet | None |
<!-- /ANCHOR:log -->
