---
title: "Goal: Phase 7: composer-extras"
description: "The durable directive and completion criteria this packet executes against, so the three composer-extras rows close on named tests, a green crate gate, an approved key map, a named lift notice and a passing review."
trigger_phrases:
  - "composer extras goal"
  - "phase 7 composer extras goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-007-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 7: composer-extras

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the three composer-extras rows of the 016.006 terminal UX research, TX-06, TX-15 and TX-28, so a line can be queued during a send, the draft can open in an external editor and an at sign opens a file list, as child 007 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds only its three rows, TX-06, TX-15 and TX-28, as section 7 of the 016.006 research states them, and opens only on the waits of the phase. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-15 per PD-2: `codex-rs/tui/src/external_editor.rs` lands as `.skilled/crates/bots-tui/src/external_editor.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `src/lib.rs`, named in `THIRD_PARTY_NOTICES.md` and in the licence section of the crate README. |
| D9 | File list per PD-9: the list comes from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, with every path that has a component starting with `.` left out, sorted, at most 200 entries. Outside a git repository the screen walks that directory and leaves out dot entries. The screen reads no file content. |
| D10 | A queued line is sent as typed and no key edits it. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for t in tx_06_ tx_15_ tx_28_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [ ] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/acceptance-criteria.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] `rg -c 'codex-rs/tui/src/external_editor\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras` prints `RESULT: PASSED` |
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 crate order | The coordinator's revisable choice: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order, because `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness between children is impossible |
| PD-2 lift target | The coordinator's revisable choice: TX-15's `codex-rs/tui/src/external_editor.rs` lands as its own crate module with the Apache-2.0 header, the Codex NOTICE lines, the Ratatui attribution lines and a line saying the file was changed, registered in `src/lib.rs`, named in `THIRD_PARTY_NOTICES.md` and in the licence section of the crate README |
| PD-9 file list | The coordinator's revisable choice: the list comes from `git ls-files --cached --others --exclude-standard` in the directory `bots ui` was started in, with dot paths left out, sorted, at most 200 entries, and no file content read |
| PD-11 frame fixtures | The coordinator's revisable choice: a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit, because the CI design guard diffs both copies |
<!-- /ANCHOR:log -->
