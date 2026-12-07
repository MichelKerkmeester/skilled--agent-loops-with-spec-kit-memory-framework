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
    recent_action: "Closed the phase"
    next_safe_action: "Start phase 002"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "b634c3f4-e652-4bd7-a4d8-75ad8e6917f3"
      parent_session_id: null
    completion_pct: 100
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

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look --strict` prints `RESULT: PASSED`.
- [x] `rg -c --include-zero '\| (Unmet|Pending) \|' specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/001-claude-code-look/acceptance-criteria.md` prints `0`.
- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0, and `cargo clippy --locked --all-targets --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- -D warnings` exits 0.
- [x] `rg -n 'COMPOSER_MAX_ROWS: usize = 6' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs` prints one line.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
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
| Palette, layout, fills | Done | `5410f26f5b3`, `6c716df5ac5`, `21db36c29b2` |
| Strip and key row on the page | Done | `1f4d9886cd8`, after the T012 capture and the operator's amendment |
| Crate gate | Done | 1248 passed 0 failed (1224 at `164d7c60536`), clippy and fmt exit 0 |
| BOT-185 on an external executor | PASS | A cli-pi DeepSeek V4.1 Flash worker ran it: stub PASS, cli-pi llmgateway `glm-5.3-flash` PASS, the model read from the pi session log (`scratch/bot-185-verdict.md`) |

### Deviations and findings

| Item | Note |
|------|------|
| Icons without the font | Without `--nerd-font` an icon draws nothing where the ASCII mockup shows `@` and `#`, because D4 keeps today's marks and today has no mark there |
| Reply mark under ASCII | The reply keeps `+` under `--ascii` |
| Two dots alike under mono | Under mono the reply `●` and the needs-you `●` are the same glyph; colour tells them apart elsewhere |
| Status keys | The status line shows each mode's real keys, not the mockup's fixed list |
| Failed turns | Only a refused send makes a failed turn |
| Pane title | The title row draws all in the accent, where the mockup dims the part after the bot name |
| Strip and key-row fills | The capture found a band on both rows and quiet chips on the inactive tabs. The operator amended the scope to add `header.rs`, `tab_bar.rs`, `footer_keys.rs` and `screens/mod.rs`, and the fills were removed |
| Air rows | C leaves a blank row under the strip and under the pane title; the screen packs them. The operator chose to log this rather than spend two transcript rows |
| Flag location | The `--nerd-font` flag is parsed in `src/lib.rs`, where every flag is, not in `app.rs` or `main.rs` as the file table guessed |
| Stale docs | The crate README and `src/components/README.md` still name the chrome fill; BOT-094 still names the chat pane's top rule. Left to the parent phase 003 docs pass and the review |
<!-- /ANCHOR:log -->
