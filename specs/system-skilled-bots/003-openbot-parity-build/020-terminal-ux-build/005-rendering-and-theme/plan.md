---
title: "Implementation Plan: Phase 5: rendering-and-theme"
description: "Plans the three rendering and theme rows of the terminal UX build, TX-04, TX-17 and TX-19, one crate worker per row with a test named after it and TX-19 after TX-04, then the doc sync, one Fable review and the gates."
trigger_phrases:
  - "rendering and theme plan"
  - "markdown and theme plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 5: rendering-and-theme

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the `bots-tui` crate at `.skilled/crates/bots-tui`, drawn with ratatui and read with crossterm, plus the `ui` verb in `.skilled/bin/bots.cjs` |
| **Framework** | None beyond ratatui and crossterm, so no new dependency enters `Cargo.toml` (D6, D8). `cargo test` for the crate |
| **Storage** | None. No row writes a file under the bots state root, and the chosen theme, the highlight toggle and the theme list live in memory |
| **Testing** | `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, every full run through `suite-lock.sh`, then `validate.sh --strict` |

### Overview
Build the three rendering and theme rows in the `bots-tui` crate, so a reply's markdown draws as structure, a fenced block tagged TypeScript or JavaScript, Python, Rust, shell, JSON or diff draws in colour, and the operator picks one of four themes from a flag or from a live list. The code lands in the two new modules `src/view/markdown.rs` and `src/view/highlight.rs`, in `src/view/mod.rs`, `src/view/panes.rs`, `src/view/overlay.rs`, `src/state.rs`, `src/theme.rs`, `src/keys.rs` and `src/lib.rs`, with the `ui` verb in `.skilled/bin/bots.cjs`, the crate README and the two guides after it, and no new dependency in `Cargo.toml` (D6, D8). Prove it with one crate test named `tx_NN_` per row, the crate gate through the suite lock, the playbook still at 58 scenarios, one Fable 5.2 medium review and strict validation.

Shorthand: `$CR` is `.skilled/crates/bots-tui`, `$SK` is `.skilled/skills/system-skilled-bots`, `$TS` is `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` is `$SK/USER-GUIDE.md`, `$B` is `.skilled/bin/bots.cjs`, `$N` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`, `$F` is `$N/005-rendering-and-theme` and `$L` is the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] D2 of the phase holds: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight. Checked by `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, because TX-17 and TX-19 change keys (D2)
- [ ] 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause of PD-15, and `004-navigation-and-help` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1)
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `tx_04_`, `tx_17_` and `tx_19_` tests each pass, and `ct mono_` prints at least `1`, so every row has a named test (REQ-002)
- [ ] The crate's format check, lint and tests pass, every full `cargo test` through `suite-lock.sh`
- [ ] `git diff <Base> -- .skilled/crates/bots-tui/Cargo.toml` prints nothing, so no new dependency entered the crate (REQ-005)
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] `--theme` takes `system`, `dark`, `light` or `mono` with `system` as the default, and the `ui` verb in `$B` passes it through to `bots-ui` (D9)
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
- **`$CR/src/view/markdown.rs`**: New. The in-crate line renderer for bold, italic, inline code, fenced blocks, lists and headings, wrapped to the pane (TX-04, D8)
- **`$CR/src/view/highlight.rs`**: New. The in-crate tokenizer that colours keywords, strings, comments and numbers in a fenced block of one of the six tagged languages or diff (TX-19, D8)
- **`$CR/src/view/mod.rs`**: Registers both new modules and draws the theme list of TX-17
- **`$CR/src/view/panes.rs`**: Draws the Chat transcript, so a reply arrives rendered and each fenced block arrives coloured
- **`$CR/src/view/overlay.rs`**: Draws the theme list overlay of TX-17, which previews each theme as the cursor moves
- **`$CR/src/state.rs`**: Holds the chosen theme, the highlight toggle and the theme list state the three rows read
- **`$CR/src/theme.rs`**: Holds the palettes, which become the four of PD-5 beside the `SYSTEM` set at line 21 and the `MONO` set at line 38 (TX-17, D9)
- **`$CR/src/keys.rs`**: Holds the key table, so `Alt+T` in `main`, the theme list keys and `Alt+H` in `main` on the Chat tab are bound there and nowhere else (TX-17, TX-19)
- **`$CR/src/lib.rs`**: Holds the `--theme` flag in `Args` and `parse_args`, with `system` as its default (TX-17, D9)
- **`$B`**: The `ui` verb passes `--theme` through to `bots-ui` (D9, PD-4)
- **`$CR/tests/chat.rs`**: Holds the `tx_04_` and `tx_19_` tests
- **`$CR/tests/panes.rs`**: Holds the `tx_17_` tests
- **`$CR/README.md`**: The flags table gains `--theme`, and the key table gains the theme list and the highlight toggle
- **`$TS`**: The key table and the screen notes gain the theme list, `Alt+T`, `Alt+H` and the `--theme` flag
- **`$UG`**: The flags and the steps gain the theme flag and the highlight toggle
- **`evidence/review.md`**: Holds the review rows for this child

### Data Flow
A key event reaches `keys.rs`, which resolves it against the context, so `Alt+T` in `main` opens the theme list held in `state.rs` and each cursor move there previews one of the four palettes of `theme.rs`, while `Enter` keeps that theme and `Esc` restores the theme the screen opened with. A read arrives in `state.rs`, `view/panes.rs` hands a reply body to `view/markdown.rs` and each tagged fenced block to `view/highlight.rs`, and the two renderers return styled lines that the Chat transcript draws, so Mono and ASCII keep the same structure with no colour. `Alt+H` in `main` on the Chat tab flips the highlight toggle in `state.rs`, and the `--theme` value parsed in `lib.rs` picks the palette the screen opens with. A frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes how a reply draws and how the screen picks its colours, so every producer of a rendered line, a palette and a toggle is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/view/markdown.rs` | New. Owns the line renderer for a reply's markdown (D8) | create | REQ-001 `ct tx_04_` |
| `$CR/src/view/highlight.rs` | New. Owns the tokenizer that colours a tagged fenced block (D8) | create | REQ-003 `ct tx_19_` |
| `$CR/src/view/mod.rs` | Registers the view modules and draws the panels | update | REQ-002 `ct tx_17_` and REQ-003 `ct tx_19_` |
| `$CR/src/view/panes.rs` | Draws the Chat transcript, the reply text and its fenced blocks | update | REQ-001 `ct tx_04_` and REQ-003 `ct tx_19_` |
| `$CR/src/view/overlay.rs` | Draws the screen's overlays | update | REQ-002 `ct tx_17_` |
| `$CR/src/state.rs` | Owns the chosen theme, the highlight toggle and the theme list state | update | REQ-001, REQ-002 and REQ-003 |
| `$CR/src/theme.rs` | Owns the palette, with `SYSTEM` at line 21 and `MONO` at line 38 today | update | REQ-002 `ct tx_17_` and `ct mono_` |
| `$CR/src/keys.rs` | Owns the key table for every context | update | REQ-002 `ct tx_17_` and REQ-003 `ct tx_19_` |
| `$CR/src/lib.rs` | Owns `Args` and `parse_args` | update | REQ-002 `ct tx_17_` |
| `$B` | Owns the `ui` verb and the flags it passes to `bots-ui` | update | REQ-002 and the `--theme` pass-through of D9 |
| `$CR/tests/chat.rs` | Reads the crate's transcript output | update | REQ-001 and REQ-003 |
| `$CR/tests/panes.rs` | Reads the crate's palette, overlay and marker output | update | REQ-002 |
| `$CR/README.md` | Quotes the flags table and the key table | update | REQ-002 and REQ-003 |
| `$TS` | Quotes the key table and the screen notes | update | REQ-002 and REQ-003, read by Z1 |
| `$UG` | Quotes the flags and the steps | update | REQ-002 and REQ-003, read by Z1 |
| `evidence/review.md` | Holds the review rows | create | REQ-008, the file holds a `fable` `medium` `pass` row and no `fail` row |
| `$CR/design/mockups.md` and `$CR/design/chat-mockups.md` with their packet copies, diffed by `.github/workflows/bots-runtime.yml` | Hold the frame fixtures the CI guard diffs | update only when a row changes a frame, with both copies in one commit (PD-11) | REQ-001 and REQ-002, plus the guard diff |
| `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` | Show how the crate's parts connect | update only when a row changes a connection | Z5's check |
| `$SK/manual-testing-playbook/` | Holds the 58 scenarios | update only by editing an existing scenario | REQ-007 |

Required inventories:
- Same-class producers: `rg -n 'pub const SHEET' $CR/src/style/sheet.rs` names the one style sheet whose inks the four themes extend (Mono is applied after the sheet, by `Look::role`), and `rg -n 'Colors' $CR/src/style/mod.rs` names the palette type every theme is built from.
- Consumers of changed symbols: `rg -n 'pub fn draw' $CR/src/screens/mod.rs $CR/src/screens/body.rs $CR/src/components/overlay_panel.rs` names the three drawers that gain the theme list, the rendered reply and the coloured block, and `rg -n 'pub fn parse_args' $CR/src/lib.rs` names the flag parser that gains `--theme`.
- Matrix axes: the four themes `system`, `dark`, `light` and `mono`, a tagged fenced block and an untagged one, highlighting on and off, and a terminal that draws colour and one that does not. The required rows are `ct tx_04_`, `ct tx_17_` and `ct tx_19_`.
- Algorithm invariant: a reply's marker text never reaches the drawn line, so a heading draws no hash and a fenced block draws no fence backtick, and no theme drops a glyph or a label meaning. The adversarial cases are an untagged fenced block, a reply with no markdown and a light theme cell that would otherwise draw in DarkGray.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 to T003, one crate worker in sequence, one row per brief with its code and its test: TX-04, then TX-17, then TX-19, because TX-19 colours the fenced blocks TX-04 draws (D10) | REQ-001, REQ-002 and REQ-003 |
| W2 | up to 3 | T004 to T006, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS` and `$UG` | The doc rows of REQ-001, REQ-002 and REQ-003 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-001, REQ-002 and REQ-003, read by Z1 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-008 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-004, REQ-005, REQ-006, REQ-007 and REQ-009 |

Every brief carries one row and names the file, the edit, the test named after the row and its verify command. The worker reads the file before it edits (D4, D6).
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/chat.rs` | `tx_04_...` | `ct tx_04_` prints at least `1` |
| REQ-002 | `$CR/tests/panes.rs` | `tx_17_...` and `tx_17_no_color_beats_theme` | `ct tx_17_` prints at least `1`, `ct mono_` prints at least `1` and `ct tx_17_no_color_beats_theme` prints at least `1`, a test in which `NO_COLOR=1` with `--theme light` draws no cell with a colour |
| REQ-003 | `$CR/tests/chat.rs` | `tx_19_...` | `ct tx_19_` prints at least `1` |
| REQ-004 | No test. The approval line is read by a count | None | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-005 | `.skilled/crates/bots-tui/Cargo.toml` | No test. The manifest diff is read by a count | `git diff <Base> -- .skilled/crates/bots-tui/Cargo.toml` prints nothing |
| REQ-006 | The crate | No test of its own. The gate runs the whole crate | `cargo fmt --check`, `cargo clippy -D warnings` and `bash $L "$PWD" cargo test --locked` exit 0 |
| REQ-007 | `$SK/manual-testing-playbook/` | No test. The validator reads the package | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-008 | `evidence/review.md` | No test. The review rows are read by a count | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-009 | The packet | No test. `validate.sh` reads the packet | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |

The whole-gate checks the goal names, run from the repository root:

- `for t in tx_04_ tx_17_ tx_19_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml mono_ 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'` prints at least `1`, so the mono coverage still passes (REQ-002).
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && bash $L "$PWD" cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`.
- `git diff <Base> -- .skilled/crates/bots-tui/Cargo.toml` prints nothing.
- `rg -c -- '--theme' .skilled/crates/bots-tui/README.md` prints at least `1`, and `rg -c -- '--theme' .skilled/bin/bots.cjs` prints at least `1`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| `001-key-map-delta/design/key-map.md` reading approved on its last line | Internal | Red until the operator approves | The two key-changing rows cannot build, because D2 binds only the keys the approved delta lists |
| 019.003 | Internal | Red until it closes, or until an escape clause of PD-15 holds | It and 020 both write the bots-tui crate, so each crate child waits for 019.003 closed as a whole unit, or for 019.002's approval record alone under an escape clause (PD-15) |
| `004-navigation-and-help` | Internal | Yellow | The crate order runs 020.002 to 020.007 in number order, so this child cannot start (PD-1) |
| `cargo` with the crate's ratatui and crossterm | Internal | Green | The crate's format check, lint and tests cannot run |
| The suite lock at `$L` | Internal | Green | No full `cargo test` runs, so the gate cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
| Fable 5.2 medium | External | Green | No review, so REQ-008 cannot pass. A usage limit stops the review and is reported (D5) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row whose test does not pass, a failed gate, a failed review or a theme that drops a glyph or a label meaning.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because no new dependency enters `Cargo.toml` and no state file changes shape, so the crate draws its previous transcript and palettes again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together (PD-11).
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
019.003 ──► 020.002 ──► 020.003 ──► 020.004 ──► 020.005 ──► 020.006 ──► 020.007
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | D2 of the phase, the approved key map, 019.003 closed whole or released by an escape clause (PD-15) and 020.004 merged | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The merge into `system-skilled-bots` |
| 020.006 `history-and-search` | This child merged, because the crate order runs 020.002 to 020.007 in number order (PD-1) | Its own Setup |
<!-- /ANCHOR:phase-deps -->

---
