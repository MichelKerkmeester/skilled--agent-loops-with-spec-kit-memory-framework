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
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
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
| D3 | Crate order: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-01 per PD-2: `codex-rs/tui/src/notifications/osc.rs` lands as `.skilled/crates/bots-tui/src/notify_osc.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `src/lib.rs`, named in `THIRD_PARTY_NOTICES.md` and in the licence section of the crate README. |
| D9 | Spinner per PD-7: Unicode frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, ASCII frames `\| / - \` under `--ascii`, and the tick is 250 ms while any send or run is working and returns to 1 s when nothing works. |
| D10 | TX-21 per PD-10: it changes no crate file, its edit lives in 019.001's harness case table `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json`, so its task also waits for 019.001 merged, and T000 writes the exact edit into the TX-21 task before that task runs. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in tx_01_ tx_07_ tx_08_ tx_23_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/evidence/review.md` prints nothing.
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
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 crate order | The coordinator's revisable choice: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order, because `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness between children is impossible |
| PD-2 lift target | The coordinator's revisable choice: TX-01's `codex-rs/tui/src/notifications/osc.rs` lands as its own crate module `.skilled/crates/bots-tui/src/notify_osc.rs` with the Apache-2.0 header, the Codex NOTICE lines, the Ratatui attribution lines and a line saying the file was changed |
| PD-7 spinner | The coordinator's revisable choice: Unicode frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, ASCII frames `\| / - \` under `--ascii`, and a 250 ms tick while any send or run is working that returns to 1 s when nothing works |
| PD-10 startup row | The coordinator's revisable choice: TX-21 changes no crate file, its edit lives in 019.001's harness case table, so its task waits for 019.001 merged and T000 writes the exact edit into the task before it runs |
| PD-11 frame fixtures | The coordinator's revisable choice: a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit, because the CI design guard diffs both copies |
| PD-12 test names | The coordinator's revisable choice: each row's crate test is named `tx_NN_<what it checks>`, so a prefix match on `tx_NN_` finds it, and TX-21 has no crate test |
<!-- /ANCHOR:log -->
