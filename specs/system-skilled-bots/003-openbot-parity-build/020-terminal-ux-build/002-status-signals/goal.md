---
title: "Goal: Phase 2: status-signals"
description: "The durable directive and completion criteria this packet executes against, so the five status-signal rows close on named tests, a green crate gate and a passing review."
trigger_phrases:
  - "status signals goal"
  - "phase 2 status signals goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-04T02:40:00Z"
    last_updated_by: "020-002-close"
    recent_action: "Fixed the four TX-01 narrow findings, each red first; licence field set under Q117"
    next_safe_action: "The coordinator's narrow Fable re-check of the TX-01 fix commits"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-002-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 2: status-signals

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the five status-signal rows of the 016.006 terminal UX research, TX-01, TX-07, TX-08, TX-21 and TX-23, so the screen notifies on a rising open count, moves its working marker, reports a finished run and draws no colour off a terminal, as child 002 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds only its five rows, TX-01, TX-07, TX-08, TX-21 and TX-23, as section 7 of the 016.006 research states them, and opens only on the waits of the phase. |
| D2 | No key is added. A key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-01 as an adapted port of `codex-rs/tui/src/notifications/osc.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` into `$CR/src/notify_osc.rs`, using only std, crossterm, ratatui and libc, with `NotificationCapabilities` rewritten as a `TERM_PROGRAM` check, with `Cargo.toml`'s dependencies and `Cargo.lock` unchanged and its licence field reading `MIT AND Apache-2.0` (PD-2, PD-14, epic Q117). |
| D9 | Spinner per PD-7: Unicode frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, ASCII frames `\| / - \` under `--ascii`, and the tick is 250 ms while any send or run is working and returns to the idle tick when nothing works. The idle tick stays as 019.003 leaves it (PD-21). |
| D10 | TX-21 edits `cases.json` and `measure.mjs` of 019.001's harness, the compare is a `measure.mjs --report` step, and the task waits for 019.001 merged and 019.003 closed (PD-10, PD-16). |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in tx_01_ tx_07_ tx_08_ tx_23_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/acceptance-criteria.md` prints nothing.
- [ ] `rg -c 'codex-rs/tui/src/notifications/osc\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals` prints `RESULT: PASSED` |
| Build | Done | TX-07, TX-08, TX-21 and TX-23 built; Z2 round 2 returned pass and the close fixed N1 and N2 at `531ecf52c96`. TX-01 built at `b4e0a222e8a` from the copy the operator allowed under Q113, so every acceptance row is Met; its narrow review returned 0/1/3 and the fix round answered all four at `4976ef4a1c1`, `04c15ffe07a` and `f095ea788fe`; the narrow Fable re-check passed with 0 P0, 0 P1 and 3 P2, carried into 020.003 |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 crate order | The coordinator's revisable choice, as PD-1 in the PD table of ../spec.md states it. |
| PD-2 lift target | The coordinator's revisable choice, as PD-2 in the PD table of ../spec.md states it. |
| PD-7 spinner | The coordinator's revisable choice, as PD-7 in the PD table of ../spec.md states it. |
| PD-10 startup row | The coordinator's revisable choice, as PD-10 in the PD table of ../spec.md states it. |
| PD-11 frame fixtures | The coordinator's revisable choice, as PD-11 in the PD table of ../spec.md states it. |
| PD-12 test names | The coordinator's revisable choice, as PD-12 in the PD table of ../spec.md states it. |
| ADR-001 | TX-01 was held, because the lift source was not on disk and Q110 barred network. Under Q113 it is built from the one fetched copy, and T001, T007 and the TX-01 sentence of T006 are done. |
| ADR-011 | The ported notifier posts OSC 9 on iTerm2, WezTerm or Ghostty, wraps it inside tmux and rings the bell elsewhere or off a terminal. |
| ADR-002 | The spinner moves in the chat working line only, and Activity rows keep `◑`. |
| ADR-003 | A piped screen draws exactly Mono, bold and dim included, so only the colour half of the non-tty rule holds. |
| ADR-004 | The 250 ms tick runs only while a chat send is out. An earlier build ticked for a working run and failed the idle check. |
<!-- /ANCHOR:log -->
