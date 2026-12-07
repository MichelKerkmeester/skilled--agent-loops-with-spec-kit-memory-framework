---
title: "Implementation Plan: Phase 4: navigation-and-help"
description: "Plans the six navigation and help rows of the terminal UX build, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, one crate worker per row with a test named after it, then the doc sync, one Fable review and the gates."
trigger_phrases:
  - "navigation and help plan"
  - "terminal detail and help plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: navigation-and-help

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the `bots-tui` crate at `.skilled/crates/bots-tui`, drawn with ratatui and read with crossterm, plus the `ui` verb in `.skilled/bin/bots.cjs` |
| **Framework** | None beyond ratatui and crossterm. `cargo test` for the crate, with a pty smoke test for the mouse capture |
| **Storage** | None. No row writes a file under the bots state root, and the drill origin and the mouse state live in memory |
| **Testing** | `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, every full run through `suite-lock.sh`, then `validate.sh --strict` |

### Overview
Build the six navigation and help rows in the `bots-tui` crate, so a list row opens its detail at any width, help describes each key, the palette runs the actions of its context, the matching letters of a menu entry draw bold, `Esc` returns from a drill and `--mouse` turns on the wheel and the click. The code lands in `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `src/view/mod.rs`, `src/view/tabs.rs`, `src/terminal.rs`, `src/event.rs` and `src/lib.rs`, with the `ui` verb in `.skilled/bin/bots.cjs`, the crate README and the two guides after it. Prove it with one crate test named `tx_NN_` per row, the crate gate through the suite lock, the playbook still at 58 scenarios and one Fable 5.2 medium review.

Shorthand: `$CR` is `.skilled/crates/bots-tui`, `$SK` is `.skilled/skills/system-skilled-bots`, `$TS` is `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` is `$SK/USER-GUIDE.md`, `$B` is `.skilled/bin/bots.cjs`, `$N` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`, `$F` is `$N/004-navigation-and-help` and `$L` is the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] D2 of the phase holds: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight. Checked by `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, because TX-03, TX-24 and TX-26 change keys (D2)
- [ ] 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause of PD-15, and `003-composer-editing` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1)
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_`, `tx_24_` and `tx_26_` tests each pass, so every row has a named test
- [ ] The crate's format check, lint and tests pass, every full `cargo test` through `suite-lock.sh`
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] `--mouse` is off by default and the `ui` verb in `$B` passes it through to `bots-ui` (D9)
- [ ] One Fable 5.2 medium review records a pass and no open failure
- [ ] `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met` or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Key-driven state and view layers

### Key Components
- **`$CR/src/keys.rs`**: Holds the key table and its seven contexts, so the `d` key of TX-03, the `description` field of TX-09, the context rows of TX-14 and the `Esc` of TX-24 are bound there and nowhere else
- **`$CR/src/state.rs`**: Holds the `detail` context, the drill origin, the palette selection and the mouse state the six rows read
- **`$CR/src/view/panes.rs`**: Draws the list, the body and the detail over it at any width (TX-03)
- **`$CR/src/view/mod.rs`**: Draws the described help rows of TX-09, the palette of TX-14 and the bold match of TX-20
- **`$CR/src/view/tabs.rs`**: Draws the tab bar and the short crumb of the drill origin (TX-24)
- **`$CR/src/terminal.rs`**: Enables and disables mouse capture under `--mouse`, and the guard never enables it without the flag (TX-26, D9)
- **`$CR/src/event.rs`**: Routes the wheel and click events of TX-26, which `map_event` does not read today
- **`$CR/src/lib.rs`**: Holds the `--mouse` flag in `Args` and `parse_args` (TX-26, PD-4)
- **`$B`**: The `ui` verb passes `--mouse` through to `bots-ui` (PD-4)
- **`$CR/tests/render_keys.rs`**: Holds the `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_` and `tx_24_` tests
- **`$CR/tests/pty_smoke.rs`**: Holds the `tx_26_` test of the wheel and the capture guard
- **`$CR/README.md`**: The key table gains the detail key and the back key, and the flags table gains `--mouse`
- **`$TS`**: The key table and the screen notes gain the detail context, the described help, the palette, the back key and the mouse flag
- **`$UG`**: The key table and the steps gain the palette and the mouse flag

### Data Flow
A key event reaches `keys.rs`, which resolves it against the context, so `d` in a list opens the `detail` context in `state.rs` and `d` or `Esc` there closes it, while `Esc` in `main` or `inbox` returns to the drill origin the state holds. `view/panes.rs` draws the detail over the body at any width, `view/tabs.rs` draws the origin as a short crumb and `view/mod.rs` draws the help rows from the `description` field, the palette from the rows of the context it was opened from and the bold match of TX-20. `terminal.rs` enables mouse capture only when `--mouse` parsed in `lib.rs`, `event.rs` turns a wheel or click event into a message and the guard disables capture on every exit. A frame fixture changes only when a row requires it, and then the packet copy changes in the same commit (PD-11).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes navigation and help, so every producer of the detail context, the help text, the palette rows and the mouse state is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/keys.rs` | Owns the key table, its seven contexts and each row's label | update | REQ-001 `ct tx_03_`, REQ-002 `ct tx_09_`, REQ-003 `ct tx_14_` and REQ-005 `ct tx_24_` |
| `$CR/src/state.rs` | Owns the `detail` context, the drill origin, the palette selection and the mouse state | update | REQ-001 to REQ-006 |
| `$CR/src/view/panes.rs` | Draws the list, the body and the detail over it | update | REQ-001 `ct tx_03_` |
| `$CR/src/view/mod.rs` | Draws the help panel, the palette and the menu entries | update | REQ-002 `ct tx_09_`, REQ-003 `ct tx_14_` and REQ-004 `ct tx_20_` |
| `$CR/src/view/tabs.rs` | Draws the tab bar and its segments | update | REQ-005 `ct tx_24_` |
| `$CR/src/terminal.rs` | Owns the terminal guard and the escape sequences it writes | update | REQ-006 `ct tx_26_` |
| `$CR/src/event.rs` | Owns `map_event`, which reads a key, a paste and a resize today | update | REQ-006 `ct tx_26_` |
| `$CR/src/lib.rs` | Owns `Args` and `parse_args` | update | REQ-006 `ct tx_26_` |
| `$B` | Owns the `ui` verb and the flags it passes to `bots-ui` | update | REQ-006 and the `--mouse` pass-through of D9 |
| `$CR/tests/render_keys.rs` | Reads the crate's key table and view output | update | REQ-001, REQ-002, REQ-003, REQ-004 and REQ-005 |
| `$CR/tests/pty_smoke.rs` | Reads the terminal's escape output | update | REQ-006 `ct tx_26_` |
| `$CR/README.md` | Quotes the key table and the flags table | update | REQ-001, REQ-005 and REQ-006 |
| `$TS` | Quotes the key table and the screen notes | update | REQ-001, REQ-002, REQ-003, REQ-005 and REQ-006, read by Z1 |
| `$UG` | Quotes the key table and the steps | update | REQ-003 and REQ-006, read by Z1 |
| The packet copy of the crate frame fixtures, diffed by `.github/workflows/bots-runtime.yml:186-187` | Reads the crate fixtures | update only when a row changes a frame, with the crate copy in the same commit (PD-11) | REQ-001 and REQ-005, plus the frame diff |
| `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` | Show how the crate's parts connect | update only when a row changes a connection | Z5's check |
| `$SK/manual-testing-playbook/` | Holds the 58 scenarios | update only by editing an existing scenario | REQ-009 |

Required inventories:
- Same-class producers: `rg -n 'const WIDE' $CR/src/style/metrics.rs` names the width the detail draws from today, and `rg -n 'label:' $CR/src/keys.rs` names every key row that gains a `description` field.
- Consumers of changed symbols: `rg -n 'draw_help|draw_palette' $CR/src/components/help_panel.rs $CR/src/components/palette_panel.rs` names the two drawers the help and palette rows change, and `rg -n 'map_event' $CR/src/event.rs` names the router that gains the wheel and the click.
- Matrix axes: the terminal width at 80 by 24 and from 120 columns, the context the palette was opened from (`main`, `inbox` and `list`) and `--mouse` on and off. The required rows are `ct tx_03_`, `ct tx_14_` and `ct tx_26_`.
- Algorithm invariant: `Esc` keeps one meaning per context, so it closes the `detail` context and otherwise returns to the drill origin, and mouse capture is enabled only when `--mouse` parsed and is disabled on every exit path. The adversarial cases are `Esc` with no drill pending, `d` from 120 columns where the detail is already drawn and an exit while capture is on.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T006, one crate worker in sequence, one row per brief with its code and its test: TX-03, then TX-09, then TX-14, then TX-20, then TX-24, then TX-26 | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005 and REQ-006 |
| W2 | up to 3 | T007 to T009, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS` and `$UG` | REQ-001, REQ-002, REQ-003, REQ-005 and REQ-006, plus the doc rows of each |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-010 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-007, REQ-008, REQ-009, REQ-010 and REQ-011 |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/render_keys.rs` | `tx_03_...` | `ct tx_03_` prints at least `1` |
| REQ-002 | `$CR/tests/render_keys.rs` | `tx_09_...` | `ct tx_09_` prints at least `1` |
| REQ-003 | `$CR/tests/render_keys.rs` | `tx_14_...` | `ct tx_14_` prints at least `1` |
| REQ-004 | `$CR/tests/render_keys.rs` | `tx_20_...` | `ct tx_20_` prints at least `1` |
| REQ-005 | `$CR/tests/render_keys.rs` | `tx_24_...` | `ct tx_24_` prints at least `1` |
| REQ-006 | `$CR/tests/pty_smoke.rs` | `tx_26_...` | `ct tx_26_` prints at least `1` |
| REQ-007 | No test. The approval line is read by a count | None | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-008 | The crate | No test of its own. The gate runs the whole crate | `cargo fmt --check`, `cargo clippy -D warnings` and `bash $L "$PWD" cargo test --locked` exit 0 |
| REQ-009 | `$SK/manual-testing-playbook/` | No test. The validator reads the package | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-010 | `evidence/review.md` | No test. The review rows are read by a count | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | The packet | No test. `validate.sh` reads the packet | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |

The whole-gate checks the goal names, run from the repository root:

- `for t in tx_03_ tx_09_ tx_14_ tx_20_ tx_24_ tx_26_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- `rg -c -- '--mouse' .skilled/crates/bots-tui/README.md` prints at least `1`, and `rg -c -- '--mouse' .skilled/bin/bots.cjs` prints at least `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| `001-key-map-delta/design/key-map.md` reading approved on its last line | Internal | Red until the operator approves | The three key-changing rows cannot build, because D2 binds only the keys the approved delta lists |
| 019.003 | Internal | Red until it closes, or until an escape clause of PD-15 holds | It and 020 both write the bots-tui crate, so each crate child waits for 019.003 closed as a whole unit, or for 019.002's approval record alone under an escape clause (PD-15) |
| `003-composer-editing` | Internal | Yellow | The crate order runs 020.002 to 020.007 in number order, so this child cannot start (PD-1) |
| `cargo` with the crate's ratatui and crossterm | Internal | Green | The crate's format check, lint and tests cannot run |
| The suite lock at `$L` | Internal | Green | No full `cargo test` runs, so the gate cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review, so REQ-010 cannot pass. A usage limit stops the review and is reported (D5) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row whose test does not pass, a failed gate, a failed review or a `--mouse` that turns capture on without the flag.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because no new dependency enters `Cargo.toml` and no state file changes shape, so the crate draws its previous screen again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together (PD-11).
<!-- /ANCHOR:rollback -->


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
019.003 ──► 020.002 ──► 020.003 ──► 020.004 ──► 020.005 ──► 020.006 ──► 020.007
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | D2 of the phase, the approved key map, 019.003 closed whole or released by an escape clause (PD-15) and 020.003 merged | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The merge into `system-skilled-bots` |
| 020.005 `rendering-and-theme` | This child merged, because the crate order runs 020.002 to 020.007 in number order (PD-1) | Its own Setup |
<!-- /ANCHOR:phase-deps -->

---
