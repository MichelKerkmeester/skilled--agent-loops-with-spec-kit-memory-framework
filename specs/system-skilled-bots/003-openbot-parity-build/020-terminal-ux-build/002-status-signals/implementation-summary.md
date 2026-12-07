---
title: "Implementation Summary"
description: "Records the build state of phase 20.2: all five rows are built and green, TX-01 from the Codex copy the operator allowed, the TX-01 narrow findings are fixed, and the unit waits on the narrow re-check of those fixes."
trigger_phrases:
  - "status signals implementation summary"
  - "phase 2 status signals summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-04T13:00:00Z"
    last_updated_by: "020-002-tx01-fix"
    recent_action: "Fixed the four TX-01 narrow findings, each red first; licence field set under Q117"
    next_safe_action: "None: the unit is closed; its three last P2s are built in 020.003 row 0"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-002-summary"
      parent_session_id: null
    completion_pct: 100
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
| **Status** | Complete |
| **Completed** | 2026-12-04 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

TX-07, TX-08, TX-21 and TX-23 are built, tested and green at `531ecf52c96`, with the crate README and `terminal-screen.md` synced to them. Z2 round 2 returned pass, and the close fixed its N1 and N2. TX-01 was held under ADR-001 while its lift source was not on disk; under Q113 the operator allowed one fetch, and TX-01 is built from that copy at `7d2058db821` and `b4e0a222e8a`. The narrow review of the port returned REVISE with 0 P0, 1 P1 and 3 P2, and the fix round answered all four at `4976ef4a1c1`, `04c15ffe07a` and `f095ea788fe`, each red first. Every acceptance row is Met. The unit stays In Progress, not Complete, until the narrow Fable re-check of the TX-01 fix commits. The Build row of `goal.md` records the same state.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$CR` for `.skilled/crates/bots-tui`, `$TP` for `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `$F` for `$N/002-status-signals` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 2: status-signals

The five status-signal rows of the 016.006 research land in the `bots-tui` crate. TX-01 posts one OSC 9 desktop notification, `bots: <n> waiting`, under `--bell` when a read raises the open count, on iTerm2, WezTerm or Ghostty, wraps it for tmux inside tmux and rings the plain bell after it there, and rings the plain bell on any other terminal or a piped stdout (ADR-011). Its writer is an adapted port of Codex's `osc.rs` in `src/notify_osc.rs`, under Apache-2.0 with its notice kept. TX-07 steps the working marker through spinner frames on a 250 ms tick only while a chat send is out, and the tick returns to one second when nothing moves (ADR-004). TX-08 draws a five-second status line naming the bot and the outcome when a working run becomes done or failed, counts the runs past the first with `+N` and draws a failed run in the failed mark and status roles (ADR-008). TX-23 draws as Mono when stdout is not a terminal, so the frames carry no SGR colour sequence while Mono's bold and dim stay (ADR-003). TX-21 records the `ui-idle` ready metric in the 019 harness and compares a later run against that baseline rather than a fixed figure.

Each crate row gets a test named after it, so `ct tx_NN_` finds it. TX-21 has no crate test, because its edits live in 019.001's harness, `cases.json` and `measure.mjs` (PD-10, PD-16).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/app.rs` | Modified | The `App` owns the working flag and stores `spinner_moving` into it after every message (TX-07), and a failed draw in the loop exits through a pending signal or the hang-up before exit 1 (close, N2) |
| `.skilled/crates/bots-tui/src/event.rs` | Modified | The 250 ms tick while a send is out, the `watch_working` hand-off and the one-step cap after an input event (TX-07), and a test that the source keeps the flag it is handed (close, N1) |
| `.skilled/crates/bots-tui/src/state.rs` | Modified | `spinner_moving`, the exit hint aged by the clock and `finished_run` with the `+N` count (TX-07, TX-08) |
| `.skilled/crates/bots-tui/src/notify_osc.rs` | Created | The adapted port of Codex's `osc.rs`: the OSC 9 writer, the tmux wrap and the terminal check, with the Apache-2.0 header, the NOTICE and Ratatui lines and a statement of changes (TX-01) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modified | `with_tty_mono(std::io::stdout().is_terminal())` (TX-23), and `notify_osc` registered (TX-01) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modified | Names the lifted source path and the pinned Codex commit, points at the Apache-2.0 text and quotes the NOTICE (TX-01) |
| `.skilled/crates/bots-tui/src/style/sheet.rs` | Modified | `SHEET.spinner` and the failed mark and status roles (TX-07, TX-08) |
| `.skilled/crates/bots-tui/src/style/look.rs` | Modified | `Look::spinner` reads the frame from the screen's clock (TX-07) |
| `.skilled/crates/bots-tui/src/components/working_line.rs` | Modified | The working mark draws the spinner frame (TX-07) |
| `.skilled/crates/bots-tui/src/components/status_line.rs` | Modified | The five-second finished line, the `+N` count and the failed roles (TX-08) |
| `.skilled/crates/bots-tui/src/style/README.md` | Modified | The sheet counts six parts, `spinner` included (fix round 1) |
| `.skilled/crates/bots-tui/src/components/README.md` | Modified | The status row's cases name the finished run (fix round 1) |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modified | The `tx_07_` and `tx_08_` pane tests, among them the 4 999 ms bound and the failed roles (TX-07, TX-08) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modified | The `tx_07_` exit-hint test through the key path (TX-07) |
| `.skilled/crates/bots-tui/tests/end_to_end.rs` | Modified | The `tx_23_` builder test (TX-23), and the four `tx_01_` notification tests (TX-01) |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modified | `tx_23_` runs the real binary with stdout on a pipe (TX-23), and a `tx_01_` test runs it under `--bell` on a listed terminal; the starter removes `TERM_PROGRAM` and `TMUX` (TX-01 fix round) |
| `.skilled/crates/bots-tui/Cargo.toml` | Modified | The `license` field reads `MIT AND Apache-2.0`; no dependency changed (operator Q117) |
| `.skilled/crates/bots-tui/tests/gallery/frame.rs` | Modified | The exit-hint frame follows the clock-aged hint (TX-07) |
| `.skilled/crates/bots-tui/tests/golden/chat.txt` and `tests/golden/lists.txt` | Modified | The frames the new draws produce (TX-07, TX-08) |
| `.skilled/crates/bots-tui/README.md` | Modified | The spinner frames, the status row order with the finished-run line and the non-tty Mono rule (TX-07, TX-08, TX-23), and the `--bell` row, the file table row and the licence section for the port (TX-01) |
| `.skilled/crates/bots-tui/design/chat-mockups.md` and its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | Modified | The frames TX-07 and TX-08 change, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modified | The five-case order, the clock-aged hint and the tick sentence (TX-07, TX-08) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | Modified | Records the `ui-idle` ready metric the compare reads (TX-21, PD-10, PD-16) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | Modified | The `--report` step prints a `ui-idle` run's ready median beside 019.001's baseline ready median (TX-21, PD-16) |
| `scratch/tx21.md` | Created | The exact TX-21 harness edit, written at T000 before that task runs (PD-10) |
| `scratch/` run records | Created | The `tx07-before`, `tx07-after` and `tx21-run` jsonl and report pairs (REQ-010, REQ-012) |
| `decision-record.md` | Created | ADR-001 to ADR-008, with ADR-009 to ADR-011 added later |
| `evidence/review.md` | Created | The review rows |
| The packet's remaining docs | Modified | `spec.md`, `tasks.md`, `goal.md`, `acceptance-criteria.md`, this summary and `graph-metadata.json` record the build, fix round 1 and the close, with `decision-record.md` ADR-009 and ADR-010 and `evidence/review.md` |

### Gates

The gate checks of the phase's section 5 for this child. T000 runs each and records its result here.

| Gate | Check | Result |
|------|-------|--------|
| D2 of the phase | `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Passed at T000 on `2613b488f3e`: each of the five `rg -c '\| Unmet \|'` checks exits 1 with no output, and the 018.019 merge `64bb8395946` is an ancestor of HEAD |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them: `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing and `git merge-base --is-ancestor <019.003 merge sha> HEAD` exits 0, or `rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md` prints `1` with escape A `rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md` prints `1`, or escape B `rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md` prints at least `1` and `rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md \| rg -c 'bots-tui'` prints nothing | Passed, the whole unit: `rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md` exits 1 with no output, and `git merge-base --is-ancestor 1107828b8a3 HEAD` exits 0 |
| Codex commit (PD-14) | `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` written after the W10 check | Not run as written. The W10 check is a `gh api` network call. Under Q113 the coordinator made the one fetch the operator allowed, of `osc.rs`, `NOTICE` and `LICENSE` at the pinned commit, and the port names `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` in its header and in `$TP` (ADR-001) |
| Cargo.toml unchanged (PD-14) | The W8 check prints nothing | Passed: git diff 2613b488f3e -- Cargo.toml prints nothing |
| Idle tick (PD-21) | The line `rg 'const TICK_INTERVAL' $CR/src/event.rs` prints, and the tx07-before and tx07-after medians with the margin (W17) | `const TICK_INTERVAL: Duration = Duration::from_secs(1);` at T000, the idle tick 019.003 left. `tx07-before` at `2613b488f3e` read cpu-pct `0, 0.1, 0.1` (median `0.1`) and idle-wakeups `8.41, 8.41, 8.41` (median `8.41`). `tx07-after` at `9ce4856e822` read cpu-pct `0.1, 0.1, 0.1` (median `0.1`) and idle-wakeups `8.46, 8.4, 8.4` (median `8.4`). The margins are `0.1` cpu-pct and `0.06` idle-wakeups, and each after median is within its before median plus the margin (`0.1 <= 0.2`, `8.4 <= 8.47`). An earlier after set at `d40d66221c9` read idle-wakeups `8.93, 9.11, 8.91` and failed, which led to the fix (ADR-004). |
| 019.001 and 019.003, for the TX-21 task only | 019.001 merged and 019.003 closed, so T000 writes the exact TX-21 edit into `scratch/tx21.md` before T005 runs (PD-16) | Passed: the 019.001 merge `33b63998f91` and the 019.003 merge `1107828b8a3` are ancestors of HEAD, and `scratch/tx21.md` holds the edit |

Base: 2613b488f3ea5c99788c26ddf75a261a3b8378c0
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

| Commit | Row | Executor | Verify |
|--------|-----|----------|--------|
| `9d87e851803` | T000 base and gates | not recorded | `Base: 2613b488f3e`, the gates recorded |
| `f7437160452` | TX-21 harness | cli-pi | `scratch/tx21-run.md` shows `ui-idle` ready `104 ms` beside the baseline `88 ms` |
| `c65f42a1274` | TX-23 | cli-pi | `ct tx_23_` prints `1` in the lib target and `1` in the panes target |
| `d40d66221c9` | TX-07 spinner and tick, three briefs | cli-pi | `ct tx_07_` prints `4` in the lib target and `1` in the panes target |
| `7c2ccb9b566` | TX-08 toast | cli-devin swe-2-max | `ct tx_08_` prints `1` in the lib target and `1` in the panes target |
| `5fdea9dab6a` | TX-07 fix, the tick only while a send is out, and `decision-record.md` ADR-001 to ADR-004 | cli-pi | `tx07-after` medians within the margins |
| `e5ad86fa3aa` | T006 README | cli-pi | the non-tty sentence landed, the TX-01 sentence held (ADR-001) |
| `9ce4856e822` | Z1 `terminal-screen.md` | cli-pi | playbook `PASS` with `scenarios=58` and `violations=0` |
| `920c371464e` | idle and startup run records | not recorded | `tx21-run.md` and the `tx07-before` and `tx07-after` records |
| `c64a42f2770` | Fix round 1: P1-1, the exit hint ages by the clock | cli-pi | the new `tx_07_the_exit_hint_stands_a_second_while_a_send_is_out` failed on the old code with "500 ms after the press cleared the hint" |
| `fb243b55a52` | Fix round 1: P2-1, the finished line bounded from below | cli-pi | `FINISHED_MS` at 4 000 and at 1 each fail `tx_08_a_finished_run_is_named_for_five_seconds` at the new 4 999 ms check |
| `702827c9267` | Fix round 1: P1-2, the `App` owns the working flag | cli-devin swe-2-max | deleting the flag store in `App::handle` fails `tx_07_a_chat_send_sets_the_working_flag_and_its_reply_clears_it`, and deleting `events.watch_working` fails `tx_07_the_loop_hands_its_working_flag_to_the_event_source` |
| `ed5d3466738` | Fix round 1: P1-2, `tx_23_` runs the real binary piped | cli-pi GLM | deleting `.with_tty_mono(std::io::stdout().is_terminal())` fails `tx_23_a_screen_whose_stdout_is_a_pipe_writes_no_colour` |
| `65c37347c39` | Fix round 1: P2-5, the failed roles and the `+N` count | cli-pi | both new pane tests failed on the old code: no `+1` on the row, and the failed mark drew in the plain ink |
| `27f9df698bf` | Fix round 1: P2-2, the pump re-reads the flag after a key | cli-devin swe-2-max | `tx_07_the_first_step_comes_a_quarter_second_after_the_key` failed three of three on the old pump |
| the docs commit of fix round 1 | Fix round 1: P2-3 stale docs and P2-4 AC rows | cli-pi and cli-devin | the docs-round `rg` checks and strict validation |
| `f382ae951c4` | Close: N1, the source keeps its flag | Claude unit agent | a no-op `watch_working` fails `tx_07_the_terminal_source_keeps_the_flag_it_is_handed` 1 of 1 in a scratch copy |
| `531ecf52c96` | Close: N2, a late draw on a hung-up terminal | Claude unit agent | under a 900 ms tick hold in a scratch copy the hang-up pty test failed 12 of 20 at the draw-failure exit unfixed and 0 of 20 fixed (ADR-009) |
| the close docs commit | Close: the review rows, the AC rows and this summary | Claude unit agent | strict validation and check-goal |
| `7d2058db821` | TX-01 port round: the OSC 9 notifier, its notices and its tests | Claude unit agent | the rise and tmux tests failed first (exit 101, 2 of 4); eight scratch mutations each turned a `tx_01_` test red, and removing the `app::run` wire did not (ADR-011) |
| `b4e0a222e8a` | TX-01 port round: the SPDX id in the licence header | Claude unit agent | `rg -c 'Apache-2.0'` on the file prints `1` |
| the TX-01 docs commit | TX-01 port round: ADR-001 and ADR-011, the AC rows, this summary and the 020 map row | Claude unit agent | strict validation and check-goal |
| `4976ef4a1c1` | TX-01 fix round: B-1, the plain bell after the tmux wrap | Claude unit agent | the tmux test asserting two bell bytes failed with 1 on the old code |
| `04c15ffe07a` | TX-01 fix round: B-2 and B-3, the pty wire test and a clean pty environment | Claude unit agent | in a scratch copy, deleting the `set_notifier` call and, with `TMUX` exported, the `TMUX` removal each turned the new pty test red |
| `f095ea788fe` | TX-01 fix round: B-4, the licence field (Q117) with REQ-011 and AC-011 amended | Claude unit agent | `tx_01_the_manifest_licence_names_this_files_licence` failed on `"MIT"` on the old manifest |
| the TX-01 fix records commit | TX-01 fix round: the review rows, this summary and the goal and map rows | Claude unit agent | strict validation and check-goal |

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
| REQ-001 `ct tx_01_` prints at least `1` | Observed at `b4e0a222e8a`: `ct tx_01_` prints `2`, lib 1 passed and end_to_end 4 passed |
| REQ-002 `ct tx_07_` prints at least `1` | Observed: `ct tx_07_` prints `8` in the lib target, `1` in the panes target and `1` in the render_keys target at `531ecf52c96` |
| REQ-003 `ct tx_08_` prints at least `1` | Observed: `ct tx_08_` prints `1` in the lib target and `3` in the panes target at `27f9df698bf` |
| REQ-004 `ct tx_23_` prints at least `1` | Observed: `ct tx_23_` prints `1` in the lib target, `1` in the end_to_end target and `1` in the pty_smoke target at `27f9df698bf`. The piped frames keep Mono's bold and dim (ADR-003) |
| REQ-005 `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Observed at `531ecf52c96`: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` both exit 0, and the full crate suite through the suite lock exits 0 with 743 passed, 0 failed and 1 ignored across 13 binaries. After the TX-01 port at `b4e0a222e8a`: fmt and clippy exit 0, the locked suite 816 passed, 0 failed and 1 ignored, npm 74 files and 1,651 tests passed, typecheck exit 0 |
| REQ-006 `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Observed: `PASS` with `scenarios=58` and `violations=0` at `531ecf52c96` |
| REQ-007 `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1` | Observed at `b4e0a222e8a`: the path check and the commit check on `$TP` each print `1` |
| REQ-008 `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Observed: Z2 round 2, Fable 5.2 medium, VERDICT pass; `evidence/review.md` holds 8 pass rows and no fail row, and the N1 and N2 rows wait on the narrow re-review |
| REQ-009 `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Observed after the TX-01 port: RESULT: PASSED, and `rg -c '\| Unmet \|'` prints nothing |
| REQ-010 A second run of the `ui-idle` case reports its ready metric beside 019.001's baseline ready median through a `measure.mjs --report` step | Observed: `scratch/tx21-run.md` shows `ui-idle` ready `104 ms` beside the baseline `88 ms` of `1c74b82d78d`, on run head `d40d66221c9` |
| REQ-011 no dependency line of `$CR/Cargo.toml` and no line of `Cargo.lock` differs from the `Base:` sha; the `license` field may (Q117) | Observed: against `2613b488f3e` the manifest filter and the `Cargo.lock` diff print nothing; the one changed line is `license = "MIT AND Apache-2.0"` |
| REQ-012 Each `tx07-after` median is at most its `tx07-before` median plus the margin | Observed: cpu-pct median `0.1` against a bar of `0.2`, and idle-wakeups median `8.4` against a bar of `8.47` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **TX-01 notifies on three named terminals and inside tmux only.** Any other terminal gets the plain bell. tmux drops the wrapped sequence unless `allow-passthrough` is on, so inside tmux the plain bell follows it. The `app::run` call that picks the notifier from the environment is held by a pty test (ADR-011).
2. **TX-21 has no crate test.** `ct tx_21_` finds nothing by design (PD-12), because the row changes no crate file. Its proof is the 019 harness comparison, a `measure.mjs --report` step. That check is set at T000 from the harness (PD-10, PD-16).
3. **The 019.001 and 019.003 waits have no command in the design sheet.** The Gates rows record the waits, and T000 proves them by writing `scratch/tx21.md` before T005 runs (PD-16).
4. **A frame fixture may change.** TX-07 changes the working marker, so its frame may change. When it does, the crate copy and the packet copy change in one commit (PD-11).
5. **A playbook gap is recorded here.** A gap a row records goes under this heading, owned by the operator. It also goes into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13). No gap is known at plan time.
6. **Activity rows keep their working glyph, and the fast tick follows only a send.** Every Working mark outside the chat working line keeps `◑`, the 250 ms tick runs only while a chat send is out (ADR-002, ADR-004), and the exit hint ages by the clock, two seconds from the tick before the press (ADR-005).
<!-- /ANCHOR:limitations -->

---
