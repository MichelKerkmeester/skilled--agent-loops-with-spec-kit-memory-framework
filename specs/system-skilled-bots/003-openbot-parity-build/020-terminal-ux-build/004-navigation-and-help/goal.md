---
title: "Goal: Phase 4: navigation-and-help"
description: "The durable directive for the six navigation and help rows of the terminal UX build, the ten frozen decisions behind them and the six checks that decide when child 004 of phase 20 is done."
trigger_phrases:
  - "navigation and help goal"
  - "phase 4 navigation and help goal"
  - "terminal detail and help goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-004-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 4: navigation-and-help

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the six navigation and help rows of the terminal UX research, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, each with a test named after it, so a list row opens its detail at any width, help describes each key, the palette runs the actions of its context, the matching letters of a menu entry draw bold, `Esc` returns from a drill and `--mouse` turns on the wheel and the click, as child 004 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds only its six rows, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, as section 7 of the 016.006 research states them, and opens only on the waits of the phase. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file, with cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max` then cli-devin as fallback. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, none reopens the build goal's D1 to D6, and no Anthropic branding, logo or wording. |
| D8 | `Esc` per PD-6: TX-03's detail view is a new context `detail` where `d` or `Esc` closes it, and TX-24's `Esc` in `main` and `inbox` returns to the tab and row a drill left, with no drill pending `Esc` there still doing nothing. |
| D9 | `--mouse` per PD-4: off by default, it turns on capture so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and the `ui` verb in `.skilled/bin/bots.cjs` passes it through to `bots-ui`. |
| D10 | The palette never lists a prompt row, so approve and deny never appear in it, and a verb still waits on the confirm line. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in tx_03_ tx_09_ tx_14_ tx_20_ tx_24_ tx_26_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help` prints `RESULT: PASSED` |
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| PD-6, the one meaning of `Esc` | The coordinator's revisable choice: TX-03's detail is a new `detail` context and TX-24's `Esc` returns from a drill, so `Esc` keeps one meaning per context |
| PD-4, the `--mouse` flag | The coordinator's revisable choice: the flag is off by default and the `ui` verb passes it through to `bots-ui` |
| PD-1, the crate order | The coordinator's revisable choice: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order |
| PD-11, the frame fixtures | The coordinator's revisable choice: a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit |
<!-- /ANCHOR:log -->
