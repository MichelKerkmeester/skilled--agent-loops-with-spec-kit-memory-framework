---
title: "Implementation Plan: Phase 7: composer-extras"
description: "Plans the three composer-extras rows of the terminal UX build, TX-06, TX-15 and TX-28, one crate worker per row with a test named after it, then the doc sync, one Fable review and the gates."
trigger_phrases:
  - "composer extras plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 7: composer-extras

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the `bots-tui` crate at `.skilled/crates/bots-tui`, drawn with ratatui and read with crossterm |
| **Framework** | None beyond ratatui and crossterm, and no new dependency enters `Cargo.toml` (D6). `cargo test` for the crate, with a pty smoke test for the editor round trip |
| **Storage** | None. No row writes a file under the bots state root, and the editor of TX-15 uses one temporary file it deletes |
| **Testing** | `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, every full run through `suite-lock.sh`, then `validate.sh --strict` |

### Overview
Build the three composer-extras rows in the `bots-tui` crate, so a line can be queued during a send, the draft can open in an external editor and an at sign opens a file list. The code lands in `src/keys.rs`, `src/state.rs`, `src/data.rs`, `src/view/panes.rs`, `src/terminal.rs`, `src/lib.rs` and the lifted `src/external_editor.rs`, with the crate README, the two guides and the notices file after it. No new dependency enters `Cargo.toml` (D6). Prove it with one crate test named `tx_NN_` per row, the crate gate through the suite lock, the playbook still at 88 scenarios (Q130) and one Fable 5.2 medium review.

Shorthand: `$CR` is `.skilled/crates/bots-tui`, `$SK` is `.skilled/skills/system-skilled-bots`, `$TS` is `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` is `$SK/USER-GUIDE.md`, `$TP` is `$SK/THIRD_PARTY_NOTICES.md`, `$N` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`, `$F` is `$N/007-composer-extras` and `$L` is the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] D2 of the phase holds: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight. Checked by `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, because TX-06, TX-15 and TX-28 change keys (D2)
- [ ] 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause of PD-15, and `006-history-and-search` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1)
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `tx_06_`, `tx_15_` and `tx_28_` tests each pass, so every row has a named test
- [ ] The crate's format check, lint and tests pass, every full `cargo test` through `suite-lock.sh`
- [ ] The manual testing playbook validator passes with 88 scenarios (Q130) and no violation
- [ ] `THIRD_PARTY_NOTICES.md` names `codex-rs/tui/src/external_editor.rs` and the lifted file keeps its Apache-2.0 notice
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
- **`$CR/src/keys.rs`**: Holds the key table, so the queue key of TX-06, the editor key of TX-15 and the at sign and file list keys of TX-28 are bound there and nowhere else
- **`$CR/src/state.rs`**: Holds the draft, the queued line, the editor handoff and the file list state the three rows read
- **`$CR/src/external_editor.rs`**: The TX-15 lift, an adapted port at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` with the replacements of D8 and the temp-file rule of D11 (PD-2, PD-14), keeping its Apache-2.0 header and attribution lines
- **`$CR/src/data.rs`**: Sends the queued line to the same bot and conversation when the operator's own send returns (TX-06)
- **`$CR/src/view/panes.rs`**: Draws the dim queued line under the working line and the file list (TX-06, TX-28)
- **`$CR/src/terminal.rs`**: Suspends the screen around the editor process and resumes it after (TX-15)
- **`$CR/src/lib.rs`**: Registers `external_editor` (TX-15)
- **`$CR/tests/chat.rs`**: Holds the `tx_06_` and `tx_28_` tests
- **`$CR/tests/pty_smoke.rs`**: Holds the `tx_15_` test of the editor round trip
- **`$CR/README.md`**: The licence section names the lifted file (TX-15) and the key table gains the queue, editor and file-list keys
- **`$TP`**: Names `codex-rs/tui/src/external_editor.rs` as the lifted source path (TX-15)
- **`$TS`**: The key table and the footer lines gain the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28)
- **`$UG`**: The key table and the typing steps gain the file list keys (TX-28)

### Data Flow
A key event reaches `keys.rs`, which resolves it against the context, so `Enter` during a send moves the draft into the queued line in `state.rs` rather than sending it, and `data.rs` sends that line to the same bot and conversation when the operator's own send returns. `Ctrl+G` hands the draft to `external_editor.rs`, which writes it to a temporary file, and `terminal.rs` suspends the screen around the `VISUAL` or `EDITOR` process and resumes it after, so the file's text comes back as the draft and the file is deleted. An `@` at a word start fills the file list state from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in (PD-9), once each time the list opens and never per key, with stdin closed and a two-second limit, and on the limit or a non-zero exit the list is empty and shows `no files` (PD-19), and `view/panes.rs` draws that list, so `Enter` inserts the chosen relative path as draft text with no file content read. A frame fixture changes only when a row requires it, and then the packet copy changes in the same commit (PD-11).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes the composer, so every producer of the draft, the queued line and the file list is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/keys.rs` | Owns the key table for every context | update | REQ-001 `ct tx_06_`, REQ-002 `ct tx_15_` and REQ-003 `ct tx_28_` |
| `$CR/src/state.rs` | Owns the draft, the queued line, the editor handoff and the file list state | update | REQ-001 to REQ-003 |
| `$CR/src/external_editor.rs` | New. Owns the editor round trip and the temporary file (D8) | create | REQ-002 `ct tx_15_` and REQ-005 |
| `$CR/src/data.rs` | Owns the send to a bot and conversation | update | REQ-001 `ct tx_06_` |
| `$CR/src/view/panes.rs` | Draws the composer, the working line and the file list | update | REQ-001 `ct tx_06_` and REQ-003 `ct tx_28_` |
| `$CR/src/terminal.rs` | Owns the terminal guard and the screen suspend of `Ctrl+Z` | update | REQ-002 `ct tx_15_` |
| `$CR/src/lib.rs` | Declares the crate's modules | update | REQ-002 `ct tx_15_` |
| `$CR/tests/chat.rs` | Reads the crate's draft and composer output | update | REQ-001 and REQ-003 |
| `$CR/tests/pty_smoke.rs` | Reads the terminal's escape output | update | REQ-002 `ct tx_15_` |
| `$CR/README.md` | Quotes the licence section and the key table | update | REQ-005 and the queue, editor and file-list key rows |
| `$TP` | Names each lifted source path | update | REQ-005 `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1` |
| `$TS` | Quotes the key table and the footer lines | update | REQ-001, REQ-002 and REQ-003, read by Z1 |
| `$UG` | Quotes the key table and the typing steps | update | REQ-003, read by Z1 |
| `evidence/review.md` | Holds the review rows | create | REQ-008, the file holds a `fable` `medium` `pass` row and no `fail` row |
| `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` with their packet copies, diffed by `.github/workflows/bots-runtime.yml` | Hold the frame fixtures the CI guard diffs | update only when a row changes a frame, with both copies in one commit (PD-11) | REQ-001, REQ-003 and the guard diff |
| `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` | Show how the crate's parts connect | update only when a row changes a connection | Z5's check |
| `$SK/manual-testing-playbook/` | Holds the 88 scenarios (Q130) | update only by editing an existing scenario | REQ-007 |

Required inventories:
- Same-class producers: `rg -n 'EnableBracketedPaste' $CR/src/terminal.rs` names the guard that already enables bracketed paste, and `rg -n 'VISUAL|EDITOR' $CR/src` names every place an editor variable is read.
- Consumers of changed symbols: `rg -n 'draft|composer' $CR/src/components/composer.rs $CR/src/data.rs` names every drawer and sender of the draft, and `rg -n 'external_editor' $CR/src/lib.rs` names the module registration.
- Matrix axes: the draft empty and non-empty, a send out and no send out, `VISUAL` set, `EDITOR` only and neither, plus the file list inside a git repository and outside one. The required rows are `ct tx_06_`, `ct tx_15_` and `ct tx_28_`.
- Algorithm invariant: a queued line is sent as typed and no key edits it (D10), and the file list reads no file content and attaches nothing (PD-9). The adversarial cases are an empty draft under TX-06, an `@` that is not at a word start under TX-28 and neither editor variable set under TX-15.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T003, one crate worker in sequence, one row per brief with its code and its test: TX-06, then TX-15, then TX-28 | REQ-001, REQ-002 and REQ-003 |
| W2 | up to 4 | T004 to T007, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG` and `$TP` | REQ-005 and the doc rows of REQ-001, REQ-002 and REQ-003 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-005 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-008 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-004, REQ-006, REQ-007, REQ-008 and REQ-009 |

Every brief carries one row and names the file, the edit, the test named after the row and its verify command. The worker reads the file before it edits (D4, D6).
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/chat.rs` | `tx_06_...` | `ct tx_06_` prints at least `1` |
| REQ-002 | `$CR/tests/pty_smoke.rs` | `tx_15_...` | `ct tx_15_` prints at least `1` |
| REQ-003 | `$CR/tests/chat.rs` | `tx_28_...` | `ct tx_28_` prints at least `1` |
| REQ-004 | No test. The approval line is read by a count | None | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-005 | `$TP` | No test. The lifted source path is read by a count | `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1` |
| REQ-006 | The crate | No test of its own. The gate runs the whole crate | `cargo fmt --check`, `cargo clippy -D warnings` and `bash $L "$PWD" cargo test --locked` exit 0 |
| REQ-007 | `$SK/manual-testing-playbook/` | No test. The validator reads the package | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0` |
| REQ-008 | `evidence/review.md` | No test. The review rows are read by a count | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-009 | The packet | No test. `validate.sh` reads the packet | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
| REQ-010 | None | None | `git diff <Base> -- $CR/Cargo.toml` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` (PD-14) |

The whole-gate checks the goal names, run from the repository root:

- `for t in tx_06_ tx_15_ tx_28_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| `001-key-map-delta/design/key-map.md` reading approved on its last line | Internal | Red until the operator approves | The three key-changing rows cannot build, because D2 binds only the keys the approved delta lists |
| 019.003 | Internal | Red until it closes, or until an escape clause of PD-15 holds | It and 020 both write the bots-tui crate, so each crate child waits for 019.003 closed as a whole unit, or for 019.002's approval record alone under an escape clause (PD-15) |
| `006-history-and-search` | Internal | Yellow | The crate order runs 020.002 to 020.007 in number order, so this child cannot start (PD-1) |
| `cargo` with the crate's ratatui and crossterm | Internal | Green | The crate's format check, lint and tests cannot run |
| The suite lock at `$L` | Internal | Green | No full `cargo test` runs, so the gate cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review, so REQ-008 cannot pass. A usage limit stops the review and is reported (D5) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row whose test does not pass, a failed gate, a failed review or a lifted file that loses its notice.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because no new dependency enters `Cargo.toml` and no state file changes shape, so the crate draws its previous composer again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together (PD-11).
<!-- /ANCHOR:rollback -->


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
019.003 ──► 020.002 ──► 020.003 ──► 020.004 ──► 020.005 ──► 020.006 ──► 020.007
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | D2 of the phase, the approved key map, 019.003 closed whole or released by an escape clause (PD-15) and 020.006 merged | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The merge into `system-skilled-bots` |

No 020 child follows this one, so its merge closes the crate order of PD-1 and the phase parent's handoff.
<!-- /ANCHOR:phase-deps -->

---
