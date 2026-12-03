---
title: "Implementation Summary"
description: "Records the planned state of phase 20.2: the five status-signal rows are planned and nothing is built yet."
trigger_phrases:
  - "status signals implementation summary"
  - "phase 2 status signals summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-02T02:30:34Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the child"
    next_safe_action: "Run tasks.md from its first task"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-002-summary"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-status-signals |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing yet. The plan is written.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$CR` for `.skilled/crates/bots-tui`, `$TP` for `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `$F` for `$N/002-status-signals` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 2: status-signals

The five status-signal rows of the 016.006 research land in the `bots-tui` crate. TX-01 posts an OSC 9 desktop notification naming the open count when it rises under `--bell`, wrapped for tmux and falling back to BEL elsewhere. TX-07 cycles the working marker through spinner frames on a 250 ms tick that returns to the idle tick when nothing works. TX-08 draws a five-second status line naming the bot and the outcome when a working run becomes done or failed. TX-23 draws as Mono when stdout is not a terminal, so the frames carry no SGR colour or style sequence. TX-21 records the `ui-idle` ready metric in the 019 harness and compares a later run against that baseline rather than a fixed figure.

Each crate row gets a test named after it, so `ct tx_NN_` finds it. TX-21 has no crate test, because its edits live in 019.001's harness, `cases.json` and `measure.mjs` (PD-10, PD-16).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/notify_osc.rs` | Created | The lifted OSC 9 module of TX-01, with its Apache-2.0 header and attribution lines (D8) |
| `.skilled/crates/bots-tui/src/app.rs` | Modified | Posts the OSC 9 notification when a read raises the open count (TX-01) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modified | Registers `notify_osc` and draws Mono when stdout is not a terminal (TX-01, TX-23) |
| `.skilled/crates/bots-tui/src/event.rs` | Modified | The 250 ms tick while a send or run is working, back to the idle tick when nothing works (TX-07) |
| `.skilled/crates/bots-tui/src/theme.rs` | Modified | The spinner frames of TX-07 (D9) |
| `.skilled/crates/bots-tui/src/state.rs` | Modified | The working-to-done or failed transition the toast reads (TX-08) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modified | The spinner marker in the working line (TX-07) |
| `.skilled/crates/bots-tui/src/view/footer.rs` | Modified | The five-second finish or fail line on the status row (TX-08) |
| `.skilled/crates/bots-tui/tests/end_to_end.rs` | Modified | The `tx_01_` and `tx_23_` tests |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modified | The `tx_07_` and `tx_08_` tests |
| `.skilled/crates/bots-tui/README.md` | Modified | The licence section names the lifted file, the glyph table lists the spinner frames, and the line that says the screen reads `NO_COLOR` and `TERM` names the non-tty rule (TX-01, TX-07, TX-23) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modified | Names `codex-rs/tui/src/notifications/osc.rs` as the lifted source path (TX-01) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | Modified | Records the `ui-idle` ready metric the compare reads (TX-21, PD-10, PD-16) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | Modified | The `--report` step prints a `ui-idle` run's ready median beside 019.001's baseline ready median (TX-21, PD-16) |
| `scratch/tx21.md` | Created | The exact TX-21 harness edit, written at T000 before that task runs (PD-10) |
| `evidence/review.md` | Created | The review rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modified | Only when a row changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modified | Only when a row changes how parts connect |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modified | Only by updating an existing scenario, so the count stays 58 |

### Gates

The gate checks of the phase's section 5 for this child. T000 runs each and records its result here.

| Gate | Check | Result |
|------|-------|--------|
| D2 of the phase | `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Passed at T000 on `2613b488f3e`: each of the five `rg -c '\| Unmet \|'` checks exits 1 with no output, and the 018.019 merge `64bb8395946` is an ancestor of HEAD |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them: `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, or `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` with escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, or escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md \| rg -c 'bots-tui'` prints nothing | Passed, the whole unit: `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` exits 1 with no output, and `git merge-base --is-ancestor 1107828b8a3 HEAD` exits 0 |
| Codex commit (PD-14) | `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` written after the W10 check | Not run. The W10 check is a `gh api` network call and the overnight order Q110 bars network, so TX-01 is held (ADR-001) |
| Cargo.toml unchanged (PD-14) | The W8 check prints nothing | Pending until the close |
| Idle tick (PD-21) | The line `rg 'const TICK_INTERVAL' $CR/src/event.rs` prints, and the tx07-before and tx07-after medians with the margin (W17) | `const TICK_INTERVAL: Duration = Duration::from_secs(1);` at T000, the idle tick 019.003 left. Medians pending |
| 019.001 and 019.003, for the TX-21 task only | 019.001 merged and 019.003 closed, so T000 writes the exact TX-21 edit into `scratch/tx21.md` before T005 runs (PD-16) | Passed: the 019.001 merge `33b63998f91` and the 019.003 merge `1107828b8a3` are ancestors of HEAD, and `scratch/tx21.md` holds the edit |

Base: 2613b488f3ea5c99788c26ddf75a261a3b8378c0
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

### Waves to Come

| Wave | Workers | Tasks | Verify |
|------|---------|-------|--------|
| W1 | 1 | T001 to T005, one crate worker in sequence: TX-01, TX-07, TX-08, TX-23, then TX-21 once 019.001 has merged and 019.003 has closed (PD-16) | REQ-001 to REQ-004 and REQ-010 |
| W2 | 2 | T006 on `$CR/README.md` and T007 on `$TP`, disjoint files, after the code | REQ-007 |
| W3 | 1 | Z1 surface sync, then Z5 if a connection changed | Playbook 58 and the architecture map |
| W4 | 1 | Z2, the Fable 5.2 medium review | `$F/evidence/review.md` exists |
| W5 | 1 | Z3, one fix commit per finding with its Fable re-review | No `fail` row |
| W6 | 1 | Z4, the gates and the close | `RESULT: PASSED` |

### Deviations

The plan unit recorded these deviations from the phase's default shape, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | TX-01 lifts Codex's `osc.rs` as a crate module rather than writing a new one | PD-2, and D8 of `spec.md` |
| 2 | TX-21 changes no crate file, so its edits land in 019.001's harness, `cases.json` and `measure.mjs` | PD-10, PD-16 and D10 of `spec.md` |
| 3 | The spinner tick is 250 ms only while a send or run is working | PD-7, and D9 of `spec.md` |
| 4 | A frame fixture changes only when a row requires it, and then both copies change in one commit | PD-11 |
| 5 | A playbook gap is recorded under Known Limitations here, owned by the operator and copied into the closing `### Playbook gaps` note of 020's parent `spec.md`, rather than adding a scenario | PD-13, and AUTO-DECISION 7 |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| D | Decision | Why |
|---|----------|-----|
| D1 | It builds only its five rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context above. | The other six children own the other 23 rows, and each of the 28 rows lands in exactly one child. |
| D2 | No key is added. A key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. | No row of this child changes a key, so it waits for D2 of the phase alone and never for the key-map approval. |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). | 019.003 and 020 both write the `bots-tui` crate, so each shared file has one owner at a time, 019.003 first. |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. | One change per brief and one worker per file keeps two live workers off the same file. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. | The operator's standing order is to review with Fable only, and a usage limit stops the review rather than swapping in Opus. |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. | A test named after its row is what `ct tx_NN_` finds, and the playbook count never changes (AUTO-DECISION 7). |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. | The build goal's D1 to D6 stay closed, so no row widens what a bot may do. |
| D8 | Lift TX-01 per PD-2: `codex-rs/tui/src/notifications/osc.rs` lands as `$CR/src/notify_osc.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. | PD-2 keeps the lifted file's notice and names its source path in `THIRD_PARTY_NOTICES.md`. |
| D9 | Spinner per PD-7: Unicode frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, ASCII frames `\| / - \` under `--ascii`, and the tick is 250 ms while any send or run is working and returns to the idle tick when nothing works. | PD-7 fixes the frames and the two tick lengths, so the marker moves only while work is out. |
| D10 | TX-21 per PD-10 and PD-16: it changes no crate file. Its edits live in 019.001's harness, `cases.json` and `measure.mjs` at `$P/019-performance-audit/001-measure-and-audit/scratch/harness/`. The compare is a `measure.mjs --report` step, and its task waits for 019.001 merged and 019.003 closed. T000 writes the exact edit into the TX-21 task before that task runs. | PD-10 and PD-16 put the TX-21 edits in 019.001's harness, so the row changes no crate file, the compare is a report step and its task waits for 019.001 merged and 019.003 closed. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| REQ-001 `ct tx_01_` prints at least `1` | Not run. No `tx_01_` test exists at `31e19203852` |
| REQ-002 `ct tx_07_` prints at least `1` | Not run. No `tx_07_` test exists at `31e19203852` |
| REQ-003 `ct tx_08_` prints at least `1` | Not run. No `tx_08_` test exists at `31e19203852` |
| REQ-004 `ct tx_23_` prints at least `1` | Not run. No `tx_23_` test exists at `31e19203852` |
| REQ-005 `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Not run. Nothing has changed in the crate |
| REQ-006 `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Not run. Z1 runs it after the code |
| REQ-007 `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1` | Not run. T007 writes the notice line |
| REQ-008 `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Not run. `evidence/review.md` does not exist yet |
| REQ-009 `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Not run. Every acceptance row reads `Unmet` at plan time |
| REQ-010 A second run of the `ui-idle` case reports its ready metric beside 019.001's baseline ready median through a `measure.mjs --report` step | Not run. The check is set at T000 from the harness (PD-10, PD-16) |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing is built.** Every check in this file reads "Not run" until T000 and the waves run, and the `Base:` line reads `(written at T000)` until T000 replaces it with a sha.
2. **TX-21 has no crate test.** `ct tx_21_` finds nothing by design (PD-12), because the row changes no crate file. Its proof is the 019 harness comparison, a `measure.mjs --report` step. That check is set at T000 from the harness (PD-10, PD-16).
3. **The 019.001 and 019.003 waits have no command in the design sheet.** The Gates rows record the waits, and T000 proves them by writing `scratch/tx21.md` before T005 runs (PD-16).
4. **A frame fixture may change.** TX-07 changes the working marker, so its frame may change. When it does, the crate copy and the packet copy change in one commit (PD-11).
5. **A playbook gap is recorded here.** A gap a row records goes under this heading, owned by the operator. It also goes into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13). No gap is known at plan time.
<!-- /ANCHOR:limitations -->

---
