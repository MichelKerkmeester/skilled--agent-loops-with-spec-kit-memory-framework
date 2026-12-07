---
title: "Goal: Phase 6: history-and-search"
description: "The durable directive and completion criteria this packet executes against, so the six history and search rows close on named tests, a green crate gate, an approved key map and a passing review."
trigger_phrases:
  - "history and search goal"
  - "phase 6 history and search goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search"
    last_updated_at: "2026-12-04T12:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Closed the child with every criterion met"
    next_safe_action: "None, the child is Complete"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-006-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 6: history-and-search

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the six history and search rows of the 016.006 terminal UX research, TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25, so the operator can search the seeded history and the transcript, jump to either end of it, read it full screen and print it to the shell scrollback, as child 006 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds only its six rows, TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25, as section 7 of the 016.006 research states them, and opens only on the waits of the phase. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. A row the operator strikes does not build, and this goal is amended to drop it (PD-17). |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | History search covers only the seeded in-memory history, with no history file. |
| D9 | `print` is a menu command, not a key. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for t in tx_05_ tx_12_ tx_16_ tx_18_ tx_22_ tx_25_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line. Met 2026-12-04: prints `1` per prefix, no `fail` line.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0. Met 2026-12-04: exits 0, the locked suite 1012 passed and 0 failed.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`. Met 2026-12-04: `PASS` with `scenarios=88` and `violations=0`.
- [x] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/evidence/review.md` or, under Q127, `rg -c '\| opus \| medium \| pass \|$'` on the same file prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/evidence/review.md` prints nothing. Met 2026-12-04 under Q127: the opus count prints `9`, the fail count prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/acceptance-criteria.md` prints nothing. Met 2026-12-04: `RESULT: PASSED`, the `Unmet` count prints nothing.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`. Met 2026-12-04: prints `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search` prints `RESULT: PASSED` |
| Build | Done | Six rows built and tested, Opus medium Z2 and its eight fixes passed (Q127), closed 2026-12-04 at `8d0e8867f45` |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 crate order | The coordinator's revisable choice, as PD-1 in the PD table of ../spec.md states it. |
| PD-11 frame fixtures | The coordinator's revisable choice, as PD-11 in the PD table of ../spec.md states it. |
| PD-12 test names | The coordinator's revisable choice, as PD-12 in the PD table of ../spec.md states it. |
<!-- /ANCHOR:log -->
