---
title: "Feature Specification: Phase 2: status-signals"
description: "Plans the five status-signal rows of the terminal UX build, TX-01, TX-07, TX-08, TX-21 and TX-23, each with a test named after it, so the screen notifies on a rising open count, moves its working marker, reports a finished run and draws no colour off a terminal."
trigger_phrases:
  - "status signals"
  - "phase 2 status signals"
  - "terminal status signals"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: status-signals

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 2 of 10 |
| **Predecessor** | `001-key-map-delta` |
| **Successor** | `003-composer-editing` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, the crate gate passes through `suite-lock.sh`, the playbook still validates with 58 scenarios and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the 020 terminal UX build, a phase parent with ten children, seven of them themed.

**Scope Boundary**: The five status-signal rows of the 016.006 research, TX-01, TX-07, TX-08, TX-21 and TX-23, so the screen notifies on a rising open count, moves its working marker, reports a finished run and draws no colour off a terminal. No key changes, so this child does not wait for `001-key-map-delta`.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- 019.003 closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case this child waits only for 019.002's approval record, its `Approved rows:` line (PD-15).
- 020.009 merged, the crate unit before this one, which itself follows 020.010 cut 1 (PD-1, Q084).
- 019.001 merged for the TX-07 idle check of PD-21 and the TX-21 task, because both run its harness, and 019.003 closed for the TX-21 task in every case, because 019.003 measures with that harness (PD-16).

**Deliverables**:
- `.skilled/crates/bots-tui/src/notify_osc.rs`, the lifted OSC 9 module of TX-01, and the crate source files the five rows land in: `app.rs`, `lib.rs`, `event.rs`, `theme.rs`, `state.rs`, `view/panes.rs` and `view/footer.rs`.
- `.skilled/crates/bots-tui/tests/end_to_end.rs` and `tests/panes.rs`, the two crate tests that hold the `tx_01_`, `tx_07_`, `tx_08_` and `tx_23_` rows.
- `.skilled/crates/bots-tui/README.md`, whose licence section names the lifted file and whose glyph table lists the spinner frames.
- `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, which names the lifted source path and the pinned Codex commit.
- `scratch/tx21.md`, the exact TX-21 harness edit, `scratch/tx21-run.md`, the compare report, `scratch/tx07-before.md` and `scratch/tx07-after.md`, the idle check reports, and `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows that bring the terminal app closer to Claude Code, its review ended `Final verdict: PASS`, and none is built. This child's five rows are the status signals: the screen never notifies the operator when the open count rises, its working marker never moves, a run that finishes or fails leaves no trace, the startup ready metric has no baseline to compare against, and a stdout that is not a terminal still draws colour.

### Purpose
Build the five status-signal rows so the screen tells the operator what changed, what is working and what finished, and draws plain text when it is not on a terminal.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `P=specs/system-skilled-bots/003-openbot-parity-build`, `CR=.skilled/crates/bots-tui`, `TP=.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `F=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals` and `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.

```text
$ rg -c 'fn tx_(01|07|08|21|23)_' $CR/tests
(exit 1)
$ rg -n 'const TICK_INTERVAL' $CR/src/event.rs
27:const TICK_INTERVAL: Duration = Duration::from_secs(1);
```

No `tx_` test exists at `31e19203852`, so every row's check fails today, and the event source ticks once a second whether or not any send or run is working.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- TX-01: Post an OSC 9 desktop notification naming the open count when it rises under `--bell`, wrapped for tmux, with BEL elsewhere.
- TX-07: Cycle the working marker through spinner frames on a 250 ms tick that returns to the idle tick 019.003 leaves when nothing works (PD-21).
- TX-08: Draw a five-second status line naming the bot and the outcome when a working run becomes done or failed.
- TX-21: Record the `ui-idle` ready metric in the 019 harness and compare a later run against that baseline rather than a fixed figure.
- TX-23: Draw as Mono when stdout is not a terminal, so the frames carry no SGR colour or style sequence.

### Rows

| Row | Opportunity | Value | Cost | Key map |
|-----|-------------|-------|------|---------|
| TX-01 | Desktop notification for a rising open count | High | S | unchanged |
| TX-07 | Spinner | Medium | S | unchanged |
| TX-08 | Finish and fail toast | Medium | S | unchanged |
| TX-21 | Startup regression baseline | Low | S | unchanged |
| TX-23 | Non-tty colour off | Low | S | unchanged |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds only its five rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context above. |
| D2 | No key is added. A key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-01 as an adapted port (PD-2, PD-14): `codex-rs/tui/src/notifications/osc.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/codex-rs/tui/src/notifications/osc.rs`, lands as `$CR/src/notify_osc.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. It uses only `std`, `crossterm`, `ratatui` and `libc`: `ratatui::crossterm::execute` becomes `crossterm::execute`. The second Codex file it needs, `codex-rs/tui/src/terminal_capabilities.rs`, is not ported: its `NotificationCapabilities` is rewritten in `notify_osc.rs` as a `TERM_PROGRAM` check, and if any line of that file is copied, `$TP` names that path too. Upstream tests that use `pretty_assertions` use `assert_eq!`. |
| D9 | Spinner per PD-7: Unicode frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, ASCII frames `\| / - \` under `--ascii`, and the tick is 250 ms while any send or run is working and returns to the idle tick when nothing works. TX-07 keeps the idle tick 019.003 leaves and changes only the tick while a send or run is working (PD-21). |
| D10 | TX-21 per PD-10 and PD-16: it changes no crate file, its edits live in 019.001's harness, `cases.json` and `measure.mjs`, the compare is a `measure.mjs --report` step and not a crate test, the task waits for 019.001 merged and for 019.003 closed, and T000 writes the exact edit into the TX-21 task before that task runs. |

### Out of Scope
- Any row the other six 020 children own - each of the 28 rows lands in exactly one child.
- Any key change - no key is added (D2).
- Any new dependency in `Cargo.toml` - D6 bars it.
- Any change that lets a bot start, queue, schedule or answer another bot - D7 bars it.
- A frame fixture change that no row requires - a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/notify_osc.rs` | Create | The lifted OSC 9 module of TX-01, with its Apache-2.0 header and attribution lines (D8) |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | Posts the OSC 9 notification when a read raises the open count (TX-01) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `notify_osc` and draws Mono when stdout is not a terminal (TX-01, TX-23) |
| `.skilled/crates/bots-tui/src/event.rs` | Modify | The 250 ms tick while a send or run is working, back to the idle tick when nothing works (TX-07) |
| `.skilled/crates/bots-tui/src/theme.rs` | Modify | The spinner frames of TX-07 (D9) |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The working-to-done or failed transition the toast reads (TX-08) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The spinner marker in the working line (TX-07) |
| `.skilled/crates/bots-tui/src/view/footer.rs` | Modify | The five-second finish or fail line on the status row (TX-08) |
| `.skilled/crates/bots-tui/tests/end_to_end.rs` | Modify | The `tx_01_` and `tx_23_` tests |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | The `tx_07_` and `tx_08_` tests |
| `.skilled/crates/bots-tui/README.md` | Modify | The licence section names the lifted file, the glyph table lists the spinner frames, and the line that says the screen reads `NO_COLOR` and `TERM` names the non-tty rule (TX-01, TX-07, TX-23) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | Names `codex-rs/tui/src/notifications/osc.rs` as the lifted source path with the pinned Codex commit (TX-01, PD-14) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | Modify | Records the `ui-idle` ready metric the compare reads (TX-21, PD-10, PD-16) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | Modify | The `--report` step prints a `ui-idle` run's ready median beside 019.001's baseline ready median (TX-21, PD-16) |
| `scratch/tx21.md` | Create | The exact TX-21 harness edit, written at T000 before that task runs (PD-10) |
| `scratch/tx21-run.md` | Create | The TX-21 compare report (PD-16) |
| `scratch/tx07-before.md` and `scratch/tx07-after.md` | Create | The idle check reports of REQ-012 (PD-21) |
| `evidence/review.md` | Create | The review rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | Only when a row changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | Only by updating an existing scenario, so the count stays 58 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | TX-01 | Under `--bell` the screen posts an OSC 9 notification naming the count on terminals the lifted file supports, found by `TERM_PROGRAM`, wraps it for tmux and falls back to BEL elsewhere. A read that raises the open count writes one sequence and a second read at the same count writes nothing. | `ct tx_01_` prints at least `1`. It fails today, because no `tx_01_` test exists. The test shows that a read that raises the open count writes one OSC 9 sequence and a second read at the same count writes nothing |
| REQ-002 | TX-07 | While any send or run is working the marker cycles through the spinner frames of D9 on a 250 ms tick that returns to the idle tick 019.003 leaves when nothing works (PD-21). | `ct tx_07_` prints at least `1`. It fails today, because no `tx_07_` test exists. The test shows that two frames drawn 250 ms apart with a send out show different markers, and with nothing working the event source ticks at the idle tick |
| REQ-003 | TX-08 | When a read sees a working run become done or failed, the status row shows a transient line naming the bot and the outcome for five seconds, behind any failure line or exit hint. | `ct tx_08_` prints at least `1`. It fails today, because no `tx_08_` test exists. The test shows that two Activity reads in which one row goes from working to done draw the bot name and done on the status row, and a tick five seconds later draws the working count again |
| REQ-004 | TX-23 | With stdout not a terminal the screen draws as Mono, the same as `NO_COLOR`, and the frames carry no SGR colour or style sequence, while alternate-screen and cursor sequences stay allowed. | `ct tx_23_` prints at least `1`. It fails today, because no `tx_23_` test exists. The test shows that with stdout not a terminal the screen writes no SGR sequence |
| REQ-005 | All | The crate gate passes: `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, with every full `cargo test` through `suite-lock.sh`. | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-006 | All | The manual testing playbook still validates with 58 scenarios and no violation. | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-007 | TX-01 | The lifted file keeps its MIT or Apache-2.0 notice and `THIRD_PARTY_NOTICES.md` names its source path. The `$TP` entry also names the pinned commit and points at the Apache-2.0 text in the 008-vault section. | `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1` |
| REQ-008 | All | One Fable 5.2 medium review of the child's diff records a pass and no open fail, with no Opus stand-in (D5). | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-009 | All | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
| REQ-011 | TX-01 | `Cargo.toml` dependencies are unchanged: the adapted port adds no dependency (PD-14). The freeze covers the dependency tables and `Cargo.lock`. The `license` field may change to name the ported file's licence, `MIT AND Apache-2.0` (operator Q117). | `git diff <Base> -- $CR/Cargo.toml | grep '^[-+][^-+]' | grep -v '^[-+]license = '` prints nothing and `git diff <Base> -- $CR/Cargo.lock` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` |

### P1 - Required (complete OR user-approved deferral)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-010 | TX-21 | The 019 harness records the `ui-idle` ready metric through `cases.json`, and a `measure.mjs --report` step prints a later run's ready median beside 019.001's baseline ready median, not a fixed figure. The compare is a harness report step, not a crate test (PD-10, PD-16). | Set at T000 from the harness, then `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx21-run` and `--report` with the same `--out` and `--name` write `$F/scratch/tx21-run.md`, whose `ui-idle` ready row shows the run's median beside the `ui-idle` ready median of `$P/019-performance-audit/001-measure-and-audit/scratch/baseline.md` |
| REQ-012 | TX-07 | One `ui-idle` run of three after TX-07 shows median CPU and idle wake-ups no higher than a run of three on the `Base:` head before TX-07 plus the noise margin of 019.003's verdict rule, the larger max-minus-min spread of the two sets (PD-21). | `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx07-before` on the `Base:` head and the same with `--name tx07-after` after TX-07, each followed by `--report` with the same `--out` and `--name`. `measure.mjs` takes the suite lock around each run itself. Both medians and the margin go under `### Gates` in `implementation-summary.md`, and each after median is at most its before median plus the margin. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `tx_01_`, `tx_07_`, `tx_08_` and `tx_23_` tests each pass, so every crate row has a named test.
- **SC-002**: The crate's format check, lint and tests pass, every full `cargo test` through the suite lock.
- **SC-003**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-004**: `THIRD_PARTY_NOTICES.md` names the lifted source path and the lifted file keeps its notice.
- **SC-005**: One Fable 5.2 medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: A `measure.mjs --report` run prints the `ui-idle` ready median beside 019.001's baseline ready median.
- **SC-008**: `Cargo.toml` is unchanged from the `Base:` sha.
- **SC-009**: TX-07 adds no idle CPU or idle wake-ups past the noise margin.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | The child cannot start, because a shared file with a unit in flight would be written twice | T000 checks each merge sha with `git merge-base --is-ancestor` before the first write |
| Dependency | 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause (PD-15) | The child cannot start, because 019.003 and 020 both write the bots-tui crate | T000 runs the PD-15 checks: the whole-unit check, or the approval record with escape A or escape B |
| Dependency | 019.001 merged, for the TX-07 idle check and the TX-21 task, and 019.003 closed for the TX-21 task | The idle check and the TX-21 task cannot run, because both use 019.001's harness and 019.003 measures with it (PD-16, PD-21) | The other rows build first, and T000 writes the exact edit into the TX-21 task once 019.001 has merged and 019.003 has closed |
| Risk | A Vibe worker invents a key or a flag | High | No key and no flag is added by this child (D2), the briefs name the exact REQ text, and the row tests hold each behaviour |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml` diffs `.skilled/crates/bots-tui/design/mockups.md` against `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `design/chat-mockups.md` against `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`, so both copies change in one commit (PD-11) |
| Risk | 019.003 holds a shared file | Med | The whole-unit wait of PD-15, and one crate worker slot inside this child |
| Risk | A Codex lift pulls in a crate Cargo.toml lacks | High | The adapted port of D8 replaces each import with std, crossterm, ratatui or libc, and REQ-011 checks Cargo.toml's dependencies and Cargo.lock are unchanged (PD-14) |
| Risk | Fable usage runs out | Med | D5: the review stops and is reported. No Opus stand-in |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: TX-07's faster tick runs only while a send or run is working, and the event source returns to the idle tick when nothing works.
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No row makes a network call.
- **NFR-S02**: No file carries a credential or a token.

### Reliability
- **NFR-R01**: The terminal guard restores the terminal on every exit, including the non-tty path of TX-23.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: TX-01 writes nothing when a read leaves the open count where it was, and TX-08 draws no toast when no run changes state.
- Maximum input: TX-07's 250 ms tick holds while many sends or runs are working, and TX-23 draws every cell in the reset colour when stdout is not a terminal.
- Failure path: TX-08 draws the finish or fail line behind any failure line or exit hint, so a failed read still shows its own error first.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 12/25 | Fifteen files across the crate, one lifted module and two test files, plus the 019 harness case table and the child's own docs |
| Risk | 8/25 | One lifted file with its notice, a tick change and a non-tty colour rule, with no key and no flag added |
| Research | 4/20 | The 016.006 research holds the row facts, and the crate's existing event, theme and footer code is the only read outside the docs |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- The seven AUTO-DECISIONs of the phase are the coordinator's, taken while the operator slept (Q058), and are revisable.
- PD-1 to PD-13 are the coordinator's plan decisions and are revisable.
<!-- /ANCHOR:questions -->

---
