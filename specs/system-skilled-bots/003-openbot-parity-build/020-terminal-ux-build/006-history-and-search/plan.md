---
title: "Implementation Plan: Phase 6: history-and-search"
description: "Plans the six history and search rows of the terminal UX build, TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25, one crate worker per row with a test named after it, then three doc workers, one Fable review and the gates."
trigger_phrases:
  - "history and search plan"
  - "transcript search plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: history-and-search

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the `bots-tui` crate `$CR`, with ratatui and crossterm, and Markdown in the crate README and the two guides |
| **Framework** | `cargo test`, with ratatui and crossterm already in `Cargo.toml`. No new dependency enters it (D6) |
| **Storage** | None. The history search reads only the seeded in-memory history (D8), and `print` writes to the shell scrollback rather than to a file |
| **Testing** | `cargo test --locked` for the crate, `cargo fmt --check` and `cargo clippy -D warnings`, every full `cargo test` through `suite-lock.sh`, the playbook validator and `validate.sh --strict` |

### Overview
This phase builds the six history and search rows of the 016.006 research, so the operator can search the seeded history and the transcript, jump to either end of it, read it full screen and print it to the shell scrollback. One crate worker builds the rows one after another in `$CR`, each with a test named `tx_NN_`, and three doc workers then update the crate README and the two guides. The proof is six `ct tx_NN_` checks that print at least `1`, the crate gate through the suite lock, the playbook still at 88 scenarios (Q130), one Fable 5.2 medium review pass and `validate.sh --strict` printing `RESULT: PASSED`.

Paths: `$P` is `specs/system-skilled-bots/003-openbot-parity-build`, `$N` is `$P/020-terminal-ux-build`, `$F` is `$N/006-history-and-search`, `$CR` is `.skilled/crates/bots-tui`, `$SK` is `.skilled/skills/system-skilled-bots`, `$TS` is `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` is `$SK/USER-GUIDE.md` and `$L` is `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] D2 of the phase holds: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, checked by `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, because TX-05, TX-12, TX-16 and TX-18 change keys (D2)
- [ ] 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause of PD-15, and `rg -c '\| Unmet \|' $N/005-rendering-and-theme/acceptance-criteria.md` prints nothing (PD-1)
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `tx_05_`, `tx_12_`, `tx_16_`, `tx_18_`, `tx_22_` and `tx_25_` tests each pass, so every row has a named test
- [ ] `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and every full `cargo test` runs through `suite-lock.sh`
- [ ] The manual testing playbook validator prints `PASS` with `scenarios=88` (Q130) and `violations=0`
- [ ] One Fable 5.2 medium review records a pass and no open fail in `evidence/review.md`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
- [ ] `$CR/README.md`, `$TS` and `$UG` name the six rows' keys, the two search lines, the viewer and the `print` command
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Key-driven state and view layers

### Key Components
- **`$CR/src/keys.rs`**: Holds the key rows for `Ctrl+R` in chat typing and the keys inside the history search, `Home` and `End` in `main` on the Chat tab, `Ctrl+F`, `n` and `N` in `main` and the search line, and `Ctrl+O` with the viewer keys. It binds only the keys the approved delta lists (D2)
- **`$CR/src/state.rs`**: Holds the history search, the transcript search, the viewer scroll, the sticky header line, the jump to either end and the `print` state
- **`$CR/src/view/panes.rs`**: Draws the history search line, the transcript search line and its match highlight, the newer marker naming `End` and the sticky header row
- **`$CR/src/view/overlay.rs`**: Draws the full-screen transcript viewer of TX-18
- **`$CR/src/app.rs`**: Runs the `print` command's write of the shown conversation when the screen exits (TX-25)
- **`$CR/src/terminal.rs`**: Writes the scrollback of TX-25 after the guard restores the terminal
- **`$CR/tests/chat.rs`**: Holds the `tx_05_`, `tx_12_`, `tx_16_` and `tx_22_` tests
- **`$CR/tests/render_keys.rs`**: Holds the `tx_18_` test
- **`$CR/tests/pty_smoke.rs`**: Holds the `tx_25_` test of `print` and the second `Ctrl+D`
- **`$CR/README.md`**: Names the history search, the transcript search and viewer, the `print` command and their keys
- **`$TS`**: The key table and the menu entries gain the six rows' keys, the two search lines, the viewer and `print`
- **`$UG`**: The searching steps and the `print` menu entry
- **`evidence/review.md`**: The review rows

### Data Flow
`keys.rs` turns a key press into an action, `state.rs` holds the search text, the match list, the viewer scroll and the sticky header line, and `view/panes.rs` and `view/overlay.rs` draw them. `Ctrl+R` narrows the seeded in-memory history and `Enter` puts the match in the draft, while `Esc` restores the draft. `Ctrl+F` scans the transcript in memory on each keystroke, `n` and `N` step through the matches, and `Home` and `End` move the window to either end. `Ctrl+O` opens the viewer over the whole transcript with its own scroll, and `Esc` or `Ctrl+O` closes it and restores the Chat scroll. `print` sets a state flag that `app.rs` reads at exit, and `terminal.rs` writes the shown conversation to the scrollback after the guard restores the terminal. No row reads a file or opens a connection.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This phase changes six crate source files, three crate test files, the crate README and two guides, so every producer of the search, viewer and `print` state is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/keys.rs` | Owns the key rows and the context each one binds in | update | REQ-001, REQ-002, REQ-003 and REQ-004, `ct tx_05_`, `ct tx_12_`, `ct tx_16_` and `ct tx_18_` |
| `$CR/src/state.rs` | Owns the search text, the match list, the viewer scroll, the sticky header line and the `print` flag | update | REQ-001 to REQ-006 |
| `$CR/src/view/panes.rs` | Draws the two search lines, the match highlight, the newer marker and the sticky header row | update | REQ-001, REQ-002, REQ-003 and REQ-005, `ct tx_05_`, `ct tx_12_`, `ct tx_16_` and `ct tx_22_` |
| `$CR/src/view/overlay.rs` | Draws the full-screen transcript viewer | update | REQ-004 `ct tx_18_` |
| `$CR/src/app.rs` | Runs the `print` write when the screen exits | update | REQ-006 `ct tx_25_` |
| `$CR/src/terminal.rs` | Writes the scrollback after the guard restores the terminal | update | REQ-006 `ct tx_25_` |
| `$CR/tests/chat.rs`, `$CR/tests/render_keys.rs` and `$CR/tests/pty_smoke.rs` | Read the crate's state and view output | update, and 004's `tx_14_` test in `$CR/tests/render_keys.rs` updated for the sixth menu entry `print` (TX-25, PD-20) | REQ-001 to REQ-006 |
| `$CR/README.md` | Names the keys, the two search lines, the viewer and `print` | update | REQ-001 to REQ-006, read by a count |
| `$TS` | Lists the keys and the menu entries | update | REQ-001 to REQ-006, read by a count |
| `$UG` | Lists the searching steps and the `print` menu entry | update | REQ-001 to REQ-006, read by a count |
| The packet copy of the crate frame fixtures, diffed by `.github/workflows/bots-runtime.yml` | Reads the crate fixtures | update only when a row changes a frame, with the crate copy in the same commit (PD-11) | REQ-002 and REQ-005, `ct tx_12_` and `ct tx_22_` |
| `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` | Show how the parts connect | update only when a row changes a connection | Z5, read by the reviewer |

Required inventories:
- Same-class producers: `rg -n 'PgDn' $CR/src/components/scroll_marker.rs` names the newer marker TX-12 changes, and `rg -n 'search|history' $CR/src/state.rs` names every place a search state is held.
- Consumers of changed symbols: `rg -n 'scroll|follow' $CR/src/state.rs $CR/src/screens/chat.rs $CR/src/components/scroll_marker.rs` names every reader of the transcript scroll that TX-12, TX-16 and TX-18 move.
- Matrix axes: the terminal width from 80 by 24 up, the Chat tab against the other tabs, typing against not typing, and a transcript with a match against one without. The required rows are `ct tx_05_`, `ct tx_12_`, `ct tx_16_`, `ct tx_18_`, `ct tx_22_` and `ct tx_25_`.
- Algorithm invariant: a search never changes the transcript, `Esc` restores the draft or the scroll it started from, and `print` writes only after the guard restores the terminal. The adversarial cases are a search with no match, a viewer opened on an empty transcript and a `print` with no shown conversation.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T006, one crate worker in sequence, one row per brief, code then its test: TX-05, TX-12, TX-16, TX-18, TX-22, TX-25 | REQ-001 `$CR/tests/chat.rs` `tx_05_` `ct tx_05_`, REQ-002 `$CR/tests/chat.rs` `tx_12_` `ct tx_12_`, REQ-003 `$CR/tests/chat.rs` `tx_16_` `ct tx_16_`, REQ-004 `$CR/tests/render_keys.rs` `tx_18_` `ct tx_18_`, REQ-005 `$CR/tests/chat.rs` `tx_22_` `ct tx_22_`, REQ-006 `$CR/tests/pty_smoke.rs` `tx_25_` `ct tx_25_` |
| W2 | up to 3 | T007 to T009, one doc worker per file in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG`. `$TP` is not named, because no row of this child lifts a file | REQ-001 to REQ-006, each file names the six rows' keys, the two search lines, the viewer and `print` |
| W3 | 1 | Z1 surface sync, then Z5 architecture map only if a row changed how parts connect | REQ-007 to REQ-011 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010, no test file, `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` |
| W5 | 1 | Z3, one Vibe fix per finding with a narrow Fable 5.2 medium re-review per fix commit | REQ-010, no test file, `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| W6 | 1 | Z4, the gates, the ticks, the Met rows and the close | REQ-007 no test file, `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`. REQ-008 no test file, `cargo fmt --check` and `cargo clippy` exit 0 with every full `cargo test` through `suite-lock.sh`. REQ-009 no test file, the playbook validator prints `PASS` with `scenarios=88` (Q130). REQ-010 no test file, the review pass row. REQ-011 no test file, `validate.sh --strict` prints `RESULT: PASSED` with no `Unmet` row |

### Worker brief rules

Every brief carries these rules, and the orchestrator refuses a brief that breaks one.

- One change per brief, and the brief names the file, the edit, the row's REQ id, the test named after the row and its verify command.
- The worker reads the file before it edits.
- No em dash in any file the worker writes.
- No spec path, packet number or task id in a code comment.
- No dispatch of another CLI or agent.
- No commit.
- Every full suite runs through the suite lock.
- No network call in a test.
- Never two live workers on one file, and at most 4 at once (D4).
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/chat.rs` | `tx_05_...` | `ct tx_05_` prints at least `1` |
| REQ-002 | `$CR/tests/chat.rs` | `tx_12_...` | `ct tx_12_` prints at least `1` |
| REQ-003 | `$CR/tests/chat.rs` | `tx_16_...` | `ct tx_16_` prints at least `1` |
| REQ-004 | `$CR/tests/render_keys.rs` | `tx_18_...` | `ct tx_18_` prints at least `1` |
| REQ-005 | `$CR/tests/chat.rs` | `tx_22_...` | `ct tx_22_` prints at least `1` |
| REQ-006 | `$CR/tests/pty_smoke.rs` | `tx_25_...` | `ct tx_25_` prints at least `1` |
| REQ-007 | No test file. The approval is read by a count | No test | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-008 | No test file. The crate gate is the check | No test | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-009 | No test file. The playbook validator is the check | No test | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0` |
| REQ-010 | `evidence/review.md` | No test. The review row is the check | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | No test file. `validate.sh` is the check | No test | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |

The whole-gate checks the goal names, run from the repository root:

- `for t in tx_05_ tx_12_ tx_16_ tx_18_ tx_22_ tx_25_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/acceptance-criteria.md` prints nothing.
- `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| `001-key-map-delta/design/key-map.md` reading approved on its last line | Internal | Red until the operator approves | The four key-changing rows cannot build, because D2 binds only the keys the approved delta lists |
| 019.003 | Internal | Red until it closes, or until an escape clause of PD-15 holds | It and 020 both write the `bots-tui` crate, so each crate child waits for 019.003 closed as a whole unit, or for 019.002's approval record alone under an escape clause (PD-15) |
| `005-rendering-and-theme` | Internal | Red until it merges | The crate order runs 020.002 to 020.007 in number order (PD-1) |
| `cargo` and the suite lock | Internal | Green | The crate gate cannot run, so no row can be proven |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review pass, so the child cannot merge (D5) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row whose `ct tx_NN_` check does not print at least `1`, a failed gate, or a review fail that a fix commit does not clear.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because no new dependency enters `Cargo.toml`, no state file is written and the history search reads only the seeded in-memory history (D8), so the crate draws its previous output again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together (PD-11).
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup --> W1 --> W2 --> W3 --> W4 --> W5 --> W6
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup (T000) | D2 merged, 001 approved, 019.003 closed whole or released by an escape clause (PD-15) and 020.005 merged | W1 |
| W1 the six rows | Setup | W2 |
| W2 the three doc files | W1 | W3 |
| W3 to W6 | W2 | The merge into `system-skilled-bots` |
| 020.006 history-and-search | 020.005 rendering-and-theme | 020.007 composer-extras |
<!-- /ANCHOR:phase-deps -->

---
