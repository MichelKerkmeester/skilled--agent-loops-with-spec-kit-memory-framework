---
title: "Implementation Plan: Phase 2: status-signals"
description: "Plans the five status-signal rows of the terminal UX build, TX-01, TX-07, TX-08, TX-21 and TX-23, one crate worker per row with a test named after it, then the README and notice docs, one Fable review and the gates."
trigger_phrases:
  - "status signals plan"
  - "phase 2 status signals plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: status-signals

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the crate `$CR` and JSON in 019.001's harness case table |
| **Framework** | `cargo test` with ratatui and crossterm. No new dependency |
| **Storage** | None. No row writes a state file, and the only data file is 019.001's `cases.json` |
| **Testing** | `cargo test` for the crate, `cargo fmt --check` and `cargo clippy -D warnings`, every full `cargo test` through `suite-lock.sh` and `validate.sh --strict` |

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$CR` for `.skilled/crates/bots-tui`, `$TP` for `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `$F` for `$N/002-status-signals` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Overview
This child builds the five status-signal rows of the 016.006 research in the `bots-tui` crate, so the screen posts an OSC 9 notification when the open count rises, moves its working marker on a 250 ms tick, draws a five-second line when a run finishes or fails, and draws Mono when stdout is not a terminal. TX-01 lifts Codex's `osc.rs` as an adapted port at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, landing as `$CR/src/notify_osc.rs` with its notice and with `NotificationCapabilities` rewritten as a `TERM_PROGRAM` check (PD-14). TX-21 changes no crate file because its edit lives in 019.001's harness, `cases.json` and `measure.mjs`. The proof is one crate test named `tx_NN_` per crate row, the crate gate through `suite-lock.sh`, the playbook still at 58 scenarios, one Fable 5.2 medium review and `validate.sh --strict` printing `RESULT: PASSED`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] D2 of the phase holds: 016 with its child 006 merged, plus 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, checked by `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha
- [ ] 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause of PD-15, so no file is written twice
- [ ] 019.001 merged for the TX-07 idle check and the TX-21 task, and 019.003 closed for the TX-21 task (PD-16, PD-21)
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `tx_01_`, `tx_07_`, `tx_08_` and `tx_23_` tests each pass, so every crate row has a named test
- [ ] The crate's format check, lint and tests pass, every full `cargo test` through `suite-lock.sh`
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] `THIRD_PARTY_NOTICES.md` names `codex-rs/tui/src/notifications/osc.rs` and the lifted file keeps its notice
- [ ] One Fable 5.2 medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] A second run of the `ui-idle` case reports its ready metric beside 019.001's baseline ready median, through a `measure.mjs --report` step and not a crate test
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Key-driven state and view layers. This child adds no key, so the layers it changes are the state layer and the view layer.

### Key Components
- **`$CR/src/notify_osc.rs`**: The adapted port of Codex's OSC 9 module for TX-01, at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, with its Apache-2.0 header, the Codex NOTICE lines and the Ratatui attribution lines, and with `NotificationCapabilities` rewritten as a `TERM_PROGRAM` check (D8, PD-14)
- **`$CR/src/app.rs`**: Posts the OSC 9 notification when a read raises the open count (TX-01)
- **`$CR/src/lib.rs`**: Registers `notify_osc` and draws Mono when stdout is not a terminal (TX-01, TX-23)
- **`$CR/src/event.rs`**: The 250 ms tick while a send or run is working, back to the idle tick when nothing works (TX-07)
- **`$CR/src/theme.rs`**: The spinner frames of TX-07 (D9)
- **`$CR/src/state.rs`**: The working-to-done or failed transition the toast reads (TX-08)
- **`$CR/src/view/panes.rs`**: The spinner marker in the working line (TX-07)
- **`$CR/src/view/footer.rs`**: The five-second finish or fail line on the status row (TX-08)
- **`$CR/tests/end_to_end.rs`**: Holds the `tx_01_` and `tx_23_` tests
- **`$CR/tests/panes.rs`**: Holds the `tx_07_` and `tx_08_` tests
- **`$CR/README.md`**: The licence section names the lifted file, the glyph table lists the spinner frames and the line that says the screen reads `NO_COLOR` and `TERM` names the non-tty rule (TX-01, TX-07, TX-23)
- **`$TP`**: Names `codex-rs/tui/src/notifications/osc.rs` as the lifted source path (TX-01)
- **`$P/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json`**: Records the `ui-idle` ready metric the compare reads (TX-21, PD-10, PD-16)
- **`$P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs`**: The `--report` step that prints a `ui-idle` run's ready median beside 019.001's baseline ready median. The compare is a harness report step, not a crate test (TX-21, PD-16)
- **`scratch/tx21.md`**: The exact TX-21 harness edit, written at T000 before that task runs (PD-10)
- **`evidence/review.md`**: The review rows

### Data Flow
`app.rs` reads the open count and, when it rises under `--bell`, hands the count to `notify_osc.rs`, which writes one OSC 9 sequence on a terminal it supports, wraps it for tmux and falls back to BEL elsewhere. `event.rs` ticks at 250 ms while any send or run is working and at the idle tick when nothing works, `theme.rs` holds the frames the tick advances and `view/panes.rs` draws the current frame in the working line. `state.rs` keeps the working-to-done or failed transition, and `view/footer.rs` draws the five-second line naming the bot and the outcome behind any failure line or exit hint. `lib.rs` picks Mono when stdout is not a terminal, so the frames carry no SGR colour or style sequence. TX-21 reads and writes only 019.001's harness, `cases.json` and `measure.mjs`, and its compare is a `measure.mjs --report` step, not a crate test, so no crate file changes for it.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes the screen's status signals, so every producer of the open count, the tick, the run state and the colour choice is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/notify_osc.rs` | Owns the OSC 9 sequence, its tmux wrap and its BEL fallback | create | REQ-001 `ct tx_01_` and REQ-007, the notice count prints at least `1` |
| `$CR/src/app.rs` | Owns the read that raises the open count | update | REQ-001 `ct tx_01_` |
| `$CR/src/lib.rs` | Owns the module list and the colour choice | update | REQ-001 `ct tx_01_` and REQ-004 `ct tx_23_` |
| `$CR/src/event.rs` | Owns the tick interval | update | REQ-002 `ct tx_07_` |
| `$CR/src/theme.rs` | Owns the spinner frames | update | REQ-002 `ct tx_07_` |
| `$CR/src/state.rs` | Owns the run state the toast reads | update | REQ-003 `ct tx_08_` |
| `$CR/src/view/panes.rs` | Draws the working line | update | REQ-002 `ct tx_07_` |
| `$CR/src/view/footer.rs` | Draws the status row | update | REQ-003 `ct tx_08_` |
| `$CR/tests/end_to_end.rs` | Reads the crate's output on a terminal and off one | update | REQ-001 and REQ-004 |
| `$CR/tests/panes.rs` | Reads the drawn frame | update | REQ-002 and REQ-003 |
| `$CR/README.md` | Quotes the licence section, the glyph table and the line that says the screen reads `NO_COLOR` and `TERM` | update | REQ-007, plus the glyph table lists the spinner frames |
| `$TP` | Names each lifted source path | update | REQ-007, the notice count prints at least `1` |
| `$P/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | Records the `ui-idle` ready metric the compare reads (TX-21, PD-10, PD-16) | update | REQ-010, the check set at T000 from the harness |
| `$P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | Owns the `--report` step that prints a run's ready median | update | REQ-010, the W18 check: the `--report` step prints a `ui-idle` run's ready median beside 019.001's baseline ready median (TX-21, PD-16) |
| `scratch/tx21.md` | Holds the exact TX-21 harness edit | create | REQ-010, the edit is read at T000 and applied by the TX-21 task |
| `evidence/review.md` | Holds the review rows | create | REQ-008, the file holds a `fable` `medium` `pass` row and no `fail` row |
| `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` with their packet copies | Read by the CI design guard | update only when a row changes a frame, both copies in one commit (PD-11) | REQ-002 `ct tx_07_`, plus the guard diff in `.github/workflows/bots-runtime.yml` |

Required inventories:
- Same-class producers: `rg -n 'const TICK_INTERVAL' $CR/src/event.rs` names the one tick interval TX-07 changes, and `rg -n 'pub const SHEET' $CR/src/style/sheet.rs` names the style sheet the spinner frames join.
- Consumers of changed symbols: `rg -n 'TICK_INTERVAL' $CR/src` names every reader of the tick, and `rg -n 'NO_COLOR' $CR/src` names the colour choice TX-23 extends.
- Matrix axes: stdout a terminal and stdout not a terminal, `--bell` on and off and a send or run working and nothing working. The required rows are `ct tx_01_`, `ct tx_07_` and `ct tx_23_`.
- Algorithm invariant: a read that leaves the open count where it was writes no sequence, the tick returns to the idle tick when nothing works and a non-tty stdout draws no SGR sequence. The adversarial cases are a second read at the same count, a run that fails rather than finishes and a tmux terminal.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T005, one crate worker in sequence: TX-01, then TX-07, then TX-08, then TX-23, then TX-21. One row per brief, code then its test. TX-21 changes no crate file and waits for 019.001 merged | REQ-001 to REQ-004 and REQ-010 |
| W2 | 2 | T006 and T007, doc workers in parallel on disjoint files: `$CR/README.md` and `$TP` | REQ-007 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | The affected surfaces above |
| W4 | 1 | Z2 one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3 fixes, each with a narrow Fable 5.2 medium re-review | REQ-008 |
| W6 | 1 | Z4 the gates, the ticks, the Met rows and the close | REQ-005, REQ-006 and REQ-009 |

Every brief carries one row and names the file, the edit, the test named after the row and its verify command. The worker reads the file before it edits (D4, D6).
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/end_to_end.rs` | `tx_01_osc9_names_the_open_count` | `ct tx_01_` prints at least `1` |
| REQ-002 | `$CR/tests/panes.rs` | `tx_07_...` | `ct tx_07_` prints at least `1` |
| REQ-003 | `$CR/tests/panes.rs` | `tx_08_...` | `ct tx_08_` prints at least `1` |
| REQ-004 | `$CR/tests/end_to_end.rs` | `tx_23_...` | `ct tx_23_` prints at least `1` |
| REQ-005 | The whole crate suite | No test of its own. The gate is the three commands | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0 and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-006 | `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | No test. The validator reads the package | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-007 | `$TP` | No test. The notice is read by a count | `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1` |
| REQ-008 | `evidence/review.md` | No test. The review row is read by a count | The file holds a `fable` `medium` `pass` row and no `fail` row |
| REQ-009 | `acceptance-criteria.md` | No test. Strict validation reads the packet | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no row reads `Unmet` |
| REQ-010 | `$P/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` and `$P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | No crate test. The compare is a `measure.mjs --report` step | Set at T000 from the harness, then `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx21-run` and `--report` with the same `--out` and `--name` write `$F/scratch/tx21-run.md`, whose `ui-idle` ready row shows the run's median beside the `ui-idle` ready median of `$P/019-performance-audit/001-measure-and-audit/scratch/baseline.md` |
| REQ-011 | `$CR/Cargo.toml` | No test. The dependency list is read by a diff; the `license` field may differ (Q117) | `git diff <Base> -- $CR/Cargo.toml | grep '^[-+][^-+]' | grep -v '^[-+]license = '` prints nothing and `git diff <Base> -- $CR/Cargo.lock` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` |
| REQ-012 | `$P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | No test. The idle tick is read by a harness run | `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx07-before` on the `Base:` head and the same with `--name tx07-after` after TX-07, each followed by `--report` with the same `--out` and `--name`. `measure.mjs` takes the suite lock around each run itself. Both medians and the margin go under `### Gates` in `implementation-summary.md`, and each after median is at most its before median plus the margin |

The whole-gate checks the goal names, run from the repository root:

- `for t in tx_01_ tx_07_ tx_08_ tx_23_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c 'codex-rs/tui/src/notifications/osc\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| D2 of the phase: 016 with its child 006 merged, plus 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| 019.003 | Internal | Red until it closes, or until an escape clause of PD-15 holds | It and 020 both write the `bots-tui` crate, so each crate child waits for 019.003 closed as a whole unit, or for 019.002's approval record alone under an escape clause (PD-15) |
| 019.001 | Internal | Red until it merges | The TX-21 task cannot run, because its edit lives in 019.001's harness, and the TX-07 idle check runs `measure.mjs` from that harness (PD-10, PD-16, PD-21) |
| `cargo` with ratatui and crossterm | Internal | Green | The crate's format check, lint and tests cannot run |
| The suite lock | Internal | Green | No full `cargo test` runs, so the gate cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review, so REQ-008 cannot pass. A usage limit stops the review and is reported (D5) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row whose test does not pass, a failed gate, a failed review or a frame fixture that changed without a row that requires it.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because no new dependency enters `Cargo.toml` and no state file changes shape, so the crate draws its previous output again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together (PD-11). The TX-21 edit is undone by reverting the one commit that changed 019.001's `cases.json`.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
019.003 ──► 020.002 ──► 020.003 ──► 020.004 ──► 020.005 ──► 020.006 ──► 020.007
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 019.003 improvements-build | Nothing in 020 | 020.002, which waits for 019.003 closed whole or released by an escape clause (PD-15) |
| 020.002 status-signals | 019.003 closed whole or released by an escape clause (PD-15), D2 of the phase and 019.001 for the TX-07 idle check and the TX-21 task, and 019.003 closed for the TX-21 task | 020.003 composer-editing |
| 020.003 to 020.007 | The child before it in the crate order | The child after it and the phase close |
<!-- /ANCHOR:phase-deps -->

---
