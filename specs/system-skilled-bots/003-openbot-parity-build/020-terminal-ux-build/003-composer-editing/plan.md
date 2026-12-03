---
title: "Implementation Plan: Phase 3: composer-editing"
description: "Plans the five composer rows of the terminal UX build, TX-02, TX-10, TX-11, TX-13 and TX-27, one crate worker per row with a test named after it, then the doc sync, one Fable review and the gates."
trigger_phrases:
  - "composer editing plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: composer-editing

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the `bots-tui` crate at `.skilled/crates/bots-tui`, drawn with ratatui and read with crossterm |
| **Framework** | None beyond ratatui and crossterm, and no new dependency enters `Cargo.toml` (D6). `cargo test` for the crate, with a pty smoke test for the terminal flags |
| **Storage** | None. No row writes a file under the bots state root, and the lifted paste-burst module keeps its window in memory |
| **Testing** | `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, every full run through `suite-lock.sh`, then `validate.sh --strict` |

### Overview
Build the five composer rows in the `bots-tui` crate, so the draft edits like a shell, a paste burst lands as one insertion, a modified Enter adds a line feed, a draft can be stashed and a long paste draws as a chip. The code lands in `src/keys.rs`, `src/state.rs`, `src/app.rs`, `src/terminal.rs`, `src/lib.rs`, `src/view/panes.rs` and the lifted `src/paste_burst.rs`, with the crate README, the two guides and the notices file after it. No new dependency enters `Cargo.toml` (D6). Prove it with one crate test named `tx_NN_` per row, the crate gate through the suite lock, the playbook still at 58 scenarios and one Fable 5.2 medium review.

Shorthand: `$CR` is `.skilled/crates/bots-tui`, `$SK` is `.skilled/skills/system-skilled-bots`, `$TS` is `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` is `$SK/USER-GUIDE.md`, `$TP` is `$SK/THIRD_PARTY_NOTICES.md`, `$N` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`, `$F` is `$N/003-composer-editing` and `$L` is the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] D2 of the phase holds: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight. Checked by `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, because TX-02, TX-11, TX-13 and TX-27 change keys (D2)
- [ ] 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause of PD-15, and `002-status-signals` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1)
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `tx_02_`, `tx_10_`, `tx_11_`, `tx_13_` and `tx_27_` tests each pass, so every row has a named test
- [ ] The crate's format check, lint and tests pass, every full `cargo test` through `suite-lock.sh`
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] `THIRD_PARTY_NOTICES.md` names `codex-rs/tui/src/bottom_pane/paste_burst.rs` and the lifted file keeps its Apache-2.0 notice
- [ ] One Fable 5.2 medium review records a pass and no open failure
- [ ] `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Key-driven state and view layers

### Key Components
- **`$CR/src/keys.rs`**: Holds the key table, so the readline keys of TX-02, the modified Enter of TX-11, the stash key of TX-13 and the chip Backspace of TX-27 are bound there and nowhere else
- **`$CR/src/state.rs`**: Holds the draft, the stash field, the paste chips and the paste-burst insertion the five rows read
- **`$CR/src/paste_burst.rs`**: The lifted paste-burst module of TX-10, an adapted port at the pinned Codex commit (PD-14), with its Apache-2.0 header and attribution lines (D8)
- **`$CR/src/app.rs`**: Routes a character burst through the lifted paste-burst module (TX-10)
- **`$CR/src/terminal.rs`**: Pushes the keyboard enhancement flags and pops them on exit (TX-11)
- **`$CR/src/lib.rs`**: Registers `paste_burst` (TX-10)
- **`$CR/src/view/panes.rs`**: Draws the dim `stash` mark in the composer frame title and the paste chip (TX-13, TX-27)
- **`$CR/tests/chat.rs`**: Holds the `tx_02_`, `tx_10_`, `tx_13_` and `tx_27_` tests
- **`$CR/tests/answer_flow.rs`**: Holds the `tx_02_` test of the typed answer
- **`$CR/tests/pty_smoke.rs`**: Holds the `tx_11_` test of the enhanced `Shift+Enter` sequence and the flag pop on exit
- **`$CR/README.md`**: The licence section names the lifted file (TX-10) and the key table gains the stash key (TX-13)
- **`$TP`**: Names `codex-rs/tui/src/bottom_pane/paste_burst.rs` as the lifted source path (TX-10)
- **`$TS`**: The key table and the footer lines gain the readline keys, the modified Enter and the stash key (TX-02, TX-11, TX-13)
- **`$UG`**: The key table and the typing steps gain the stash key (TX-13)

### Data Flow
A key event reaches `keys.rs`, which resolves it against the context, so a readline key edits the draft in `state.rs` and `Ctrl+S` moves that draft to the stash field. A character burst reaches `app.rs`, which hands it to `paste_burst.rs`, and the module returns one insertion for `state.rs`. `terminal.rs` pushes the keyboard enhancement flags at startup, so a disambiguated `Shift+Enter` arrives as its own key rather than a plain `Enter`, and the guard pops the flags on exit. `view/panes.rs` draws the composer from that state, with the dim `stash` mark in the frame title and one chip per long paste. A frame fixture changes only when a row requires it, and then the packet copy changes in the same commit (PD-11).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes the composer, so every producer of the draft, the stash and the paste chip is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/keys.rs` | Owns the key table for every context | update | REQ-001 `ct tx_02_`, REQ-003 `ct tx_11_`, REQ-004 `ct tx_13_` and REQ-005 `ct tx_27_` |
| `$CR/src/state.rs` | Owns the draft, the stash field and the paste chips | update | REQ-001 to REQ-005 |
| `$CR/src/paste_burst.rs` | New. Owns the burst window and the coalesced insertion (D8) | create | REQ-002 `ct tx_10_` and REQ-007 |
| `$CR/src/app.rs` | Routes a character burst to the paste-burst module | update | REQ-002 `ct tx_10_` |
| `$CR/src/terminal.rs` | Owns the terminal guard and the keyboard enhancement flags | update | REQ-003 `ct tx_11_` |
| `$CR/src/lib.rs` | Declares the crate's modules | update | REQ-002 `ct tx_10_` |
| `$CR/src/view/panes.rs` | Draws the composer frame title and the composer text | update | REQ-004 `ct tx_13_` and REQ-005 `ct tx_27_` |
| `$CR/tests/chat.rs` | Reads the crate's draft and composer output | update | REQ-001, REQ-002, REQ-004 and REQ-005 |
| `$CR/tests/answer_flow.rs` | Reads the typed answer's draft | update | REQ-001 `ct tx_02_` |
| `$CR/tests/pty_smoke.rs` | Reads the terminal's escape output | update | REQ-003 `ct tx_11_` |
| `$CR/README.md` | Quotes the licence section and the key table | update | REQ-007 and the stash key row of the key table |
| `$TP` | Names each lifted source path | update | REQ-007 `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1` |
| `$TS` | Quotes the key table and the footer lines | update | REQ-001, REQ-003 and REQ-004, read by Z1 |
| `$UG` | Quotes the key table and the typing steps | update | REQ-004, read by Z1 |
| `evidence/review.md` | Holds the review rows | create | REQ-010, the file holds a `fable` `medium` `pass` row and no `fail` row |
| `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` with their packet copies, diffed by `.github/workflows/bots-runtime.yml` | Hold the frame fixtures the CI guard diffs | update only when a row changes a frame, with both copies in one commit (PD-11) | REQ-004, REQ-005 and the guard diff |
| `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` | Show how the crate's parts connect | update only when a row changes a connection | Z5's check |
| `$SK/manual-testing-playbook/` | Holds the 58 scenarios | update only by editing an existing scenario | REQ-009 |

Required inventories:
- Same-class producers: `rg -n 'Ctrl\+J new line|Ctrl\+U clear' $CR/src/keys.rs` names the two composer keys the rows sit beside, and `rg -n 'draft' $CR/src/state.rs` names every reader of the draft field.
- Consumers of changed symbols: `rg -n 'draft|composer' $CR/src/components/composer.rs $CR/src/app.rs` names every drawer and router of the draft, and `rg -n 'EnableBracketedPaste' $CR/src/terminal.rs` names the guard that gains the keyboard enhancement flags.
- Matrix axes: the draft empty and non-empty, the stash empty and holding text, a paste of ten lines or fewer and one over ten, plus Option sent as Meta and not sent. The required rows are `ct tx_02_`, `ct tx_13_` and `ct tx_27_`.
- Algorithm invariant: a paste burst inserts once, so the draft holds the burst's characters in order and no character twice, and the keyboard enhancement flags are popped on every exit path. The adversarial cases are a burst split across two ticks, a paste chip with the caret just after it and an exit while the flags are pushed.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T005, one crate worker in sequence, one row per brief with its code and its test: TX-02, then TX-10, then TX-11, then TX-13, then TX-27 | REQ-001, REQ-002, REQ-003, REQ-004 and REQ-005 |
| W2 | up to 4 | T006 to T009, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG` and `$TP` | REQ-007 and the doc rows of REQ-001, REQ-003 and REQ-004 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-010 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-006, REQ-008, REQ-009, REQ-010 and REQ-011 |

Every brief carries one row and names the file, the edit, the test named after the row and its verify command. The worker reads the file before it edits (D4, D6).
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/chat.rs` and `$CR/tests/answer_flow.rs` | `tx_02_...` in both files | `ct tx_02_` prints at least `1` |
| REQ-002 | `$CR/tests/chat.rs` | `tx_10_...` | `ct tx_10_` prints at least `1` |
| REQ-003 | `$CR/tests/pty_smoke.rs` | `tx_11_...` | `ct tx_11_` prints at least `1` |
| REQ-004 | `$CR/tests/chat.rs` | `tx_13_...` | `ct tx_13_` prints at least `1` |
| REQ-005 | `$CR/tests/chat.rs` | `tx_27_...` | `ct tx_27_` prints at least `1` |
| REQ-006 | No test. The approval line is read by a count | None | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-007 | `$TP` | No test. The lifted source path is read by a count | `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1` |
| REQ-008 | The crate | No test of its own. The gate runs the whole crate | `cargo fmt --check`, `cargo clippy -D warnings` and `bash $L "$PWD" cargo test --locked` exit 0 |
| REQ-009 | `$SK/manual-testing-playbook/` | No test. The validator reads the package | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-010 | `evidence/review.md` | No test. The review rows are read by a count | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | The packet | No test. `validate.sh` reads the packet | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
| REQ-012 | None | None | `git diff <Base> -- $CR/Cargo.toml` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` |

The whole-gate checks the goal names, run from the repository root:

- `for t in tx_02_ tx_10_ tx_11_ tx_13_ tx_27_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| `001-key-map-delta/design/key-map.md` reading approved on its last line | Internal | Red until the operator approves | The four key-changing rows cannot build, because D2 binds only the keys the approved delta lists |
| 019.003 | Internal | Red until it closes, or until an escape clause of PD-15 holds | It and 020 both write the bots-tui crate, so each crate child waits for 019.003 closed as a whole unit, or for 019.002's approval record alone under an escape clause (PD-15) |
| `002-status-signals` | Internal | Yellow | The crate order runs 020.002 to 020.007 in number order, so this child cannot start (PD-1) |
| `cargo` with the crate's ratatui and crossterm | Internal | Green | The crate's format check, lint and tests cannot run |
| The suite lock at `$L` | Internal | Green | No full `cargo test` runs, so the gate cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review, so REQ-010 cannot pass. A usage limit stops the review and is reported (D5) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row whose test does not pass, a failed gate, a failed review or a lifted file that loses its notice.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because no new dependency enters `Cargo.toml` and no state file changes shape, so the crate draws its previous composer again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together (PD-11).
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
| Setup | D2 of the phase, the approved key map, 019.003 closed whole or released by an escape clause (PD-15) and 020.002 merged | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The merge into `system-skilled-bots` |
| 020.004 `navigation-and-help` | This child merged, because the crate order runs 020.002 to 020.007 in number order (PD-1) | Its own Setup |
<!-- /ANCHOR:phase-deps -->

---
