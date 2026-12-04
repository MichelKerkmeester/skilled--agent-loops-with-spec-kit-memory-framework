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
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. A row the operator strikes does not build, and this goal is amended to drop it (PD-17). |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-15 as an adapted port of `codex-rs/tui/src/external_editor.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` into `$CR/src/external_editor.rs`, using only std, crossterm, ratatui and libc, each other import replaced in-crate as the spec's D8 lists, with `Cargo.toml` unchanged (PD-2, PD-14). |
| D9 | File list per PD-9, amended under Q132: the list comes from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, with every path that has a component starting with `.` left out and sorted. Every path is read and the list draws at most 200 matches of the typed text. Outside a git repository the screen walks that directory four levels deep and leaves out dot entries (PD-19). The screen reads no file content. `git ls-files` and the walk run once per list open, each with a two-second limit, and on the limit or a non-zero exit the list is empty (PD-19). |
| D10 | A queued line is sent as typed and no key edits it. |
| D11 | The draft file is owner-only, deleted on every return path once the editor exits, and a crash leftover is deleted at the next start (PD-14). |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for t in tx_06_ tx_15_ tx_28_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- [x] `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0` (amended under Q130: the scenarios lane raises the count).
- [x] `rg -c '\| (fable|opus) \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/acceptance-criteria.md` prints nothing.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
- [x] `rg -c 'codex-rs/tui/src/external_editor\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1`.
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
| Build | Done | TX-06 `d5214ff8d8d`, TX-15 `e6f7fcdbf73`, TX-28 `e061e63c7d1`, with row 0. The locked crate suite passes 1012, 0 failed |
| Review and close | Done 2026-12-04 | Z2 r1 REVISE, the fix round `76c788cf0d8` to `c9df1400737`, then the Z2 r2 narrow re-check PASS with P0 0, P1 0 and P2 1 deferred. The suite passes 1020, 0 failed. Strict validation prints `RESULT: PASSED` and no acceptance row reads `Unmet`. D5's Fable-only review and D6's 58 scenarios were amended under Q127 and Q130 |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 crate order | The coordinator's revisable choice, as PD-1 in the PD table of ../spec.md states it. |
| PD-2 lift target | The coordinator's revisable choice, as PD-2 in the PD table of ../spec.md states it. |
| PD-9 file list | The coordinator's revisable choice, as PD-9 in the PD table of ../spec.md states it. |
| PD-11 frame fixtures | The coordinator's revisable choice, as PD-11 in the PD table of ../spec.md states it. |
| Q127 review criterion | The review criterion accepts a `fable` or an `opus` row at medium effort, as 020.005 ADR-010 and 020.006 do (ADR-005) |
| Q130 playbook count | The playbook criterion reads `PASS` and `violations=0` with no fixed count, since the scenarios lane raises it (ADR-005) |
| PD-13 playbook gaps | The gap goes under Known Limitations here and in the closing 020 note, never to the 018.016 sweep (PD-13). |
<!-- /ANCHOR:log -->
