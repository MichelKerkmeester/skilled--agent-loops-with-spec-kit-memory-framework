---
title: "Goal: Phase 3: composer-editing"
description: "The durable directive for the five composer rows of the terminal UX build, with the criteria that decide when this child is done."
trigger_phrases:
  - "composer editing goal"
  - "phase 3 composer goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-003-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 3: composer-editing

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the five composer rows of the 016.006 terminal UX research, TX-02, TX-10, TX-11, TX-13 and TX-27, so the draft edits like a shell, a paste burst lands as one insertion, a modified Enter adds a line feed, a draft can be stashed and a long paste draws as a chip, as child 003 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds only its five rows, TX-02, TX-10, TX-11, TX-13 and TX-27, as section 7 of the 016.006 research states them, and opens only on the waits in Phase Context. |
| D2 | It binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. A row the operator strikes does not build, and this goal is amended to drop it (PD-17). |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-10 as an adapted port of `codex-rs/tui/src/bottom_pane/paste_burst.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` into `$CR/src/paste_burst.rs`, std only, with `Cargo.toml` unchanged (PD-2, PD-14). |
| D9 | Chip per PD-8: a paste over ten lines draws as the chip `[pasted N lines]` in the composer and sends in full, and with the caret just after a chip `Backspace` removes the whole chip. |
| D10 | `Ctrl+U` keeps its approved clear-draft action, and Alt keys insert as text when Option is not Meta. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in tx_02_ tx_10_ tx_11_ tx_13_ tx_27_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing` prints `RESULT: PASSED` |
| Build | Done | TX-02 `1fe6b975e5c`, TX-11 `d1955e22a38`, TX-13 `c31ef7335fc`, TX-27 `19841ba7239` and guides `dcc300cda6e` built, each ct prefix passing. TX-10 ported as `b3eef457f74` under Q113 (ADR-001, ADR-008). Z2 passed in round 2; the TX-10 round waits on the narrow Fable re-review |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1, the serial crate order | The coordinator's revisable choice, as PD-1 in the PD table of ../spec.md states it. |
| PD-2, the lift target | The coordinator's revisable choice, as PD-2 in the PD table of ../spec.md states it. |
| PD-8, the paste chip | The coordinator's revisable choice, as PD-8 in the PD table of ../spec.md states it. |
| PD-11, the frame fixtures | The coordinator's revisable choice, as PD-11 in the PD table of ../spec.md states it. |
| PD-12, the test names | The coordinator's revisable choice, as PD-12 in the PD table of ../spec.md states it. |
<!-- /ANCHOR:log -->
