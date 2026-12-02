---
title: "Goal: Phase 5: rendering-and-theme"
description: "The durable directive and completion criteria this packet executes against, so the three rendering and theme rows close on named tests, a green crate gate and a passing review."
trigger_phrases:
  - "rendering and theme goal"
  - "phase 5 rendering and theme goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-005-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 5: rendering-and-theme

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the three rendering and theme rows of the 016.006 terminal UX research, TX-04, TX-17 and TX-19, so a reply's markdown and a fenced block's code draw as structure in the Chat transcript and the operator picks one of four themes from a flag or a live list, as child 005 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds only TX-04, TX-17 and TX-19, as research.md section 7 states them, and opens only on the waits of section 5 of the phase plan (D2 of the phase). |
| D2 | It binds only the keys `001-key-map-delta/design/key-map.md` lists for TX-17 and TX-19, and only after its last line reads `\| **Approved** \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Both renderers are in-crate modules registered in `.skilled/crates/bots-tui/src/view/mod.rs`, and `Cargo.toml` gains no dependency (PD-3). |
| D9 | `--theme` takes `system`, `dark`, `light` or `mono` and defaults to `system`, and the four palettes are the ones PD-5 states (PD-4, PD-5). |
| D10 | TX-19 builds after TX-04, because it colours the fenced blocks TX-04 draws. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in tx_04_ tx_17_ tx_19_ mono_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme` prints `RESULT: PASSED` |
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 crate order | The coordinator's revisable choice: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order, because `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness between children is impossible |
| PD-3 in-crate renderers | The coordinator's revisable choice: TX-04's markdown subset renderer is a new module `.skilled/crates/bots-tui/src/view/markdown.rs` and TX-19's tokenizer is a new module `.skilled/crates/bots-tui/src/view/highlight.rs`, both registered in `.skilled/crates/bots-tui/src/view/mod.rs`, and `Cargo.toml` gains no dependency |
| PD-4 flag names | The coordinator's revisable choice: TX-17's theme flag is `--theme <system\|dark\|light\|mono>`, default `system`, and the `ui` verb in `.skilled/bin/bots.cjs` passes it through to `bots-ui` |
| PD-5 theme values | The coordinator's revisable choice: `system` is today's SYSTEM palette. `dark` is SYSTEM with `dim` and `stopped` set to `Color::Gray`. `light` is SYSTEM with `dim` and `stopped` set to `Color::Black`, and in `light` the `accent`, `working` and `scheduled` roles are `Color::Blue` while `stale` and `needs_you` are `Color::Magenta`. `mono` is today's MONO. Every theme keeps each glyph and label |
| PD-11 frame fixtures | The coordinator's revisable choice: a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit, because `.github/workflows/bots-runtime.yml` diffs both copies |
| PD-12 test names | The coordinator's revisable choice: each row's crate test is named `tx_NN_<what it checks>`, so a prefix match on `tx_NN_` finds it |
| REQ-005 rides in D8 | The no-new-dependency rule is a decision rather than a criterion, because its check needs the base sha that T000 records, so the goal keeps the six criteria of the phase plan |
<!-- /ANCHOR:log -->
