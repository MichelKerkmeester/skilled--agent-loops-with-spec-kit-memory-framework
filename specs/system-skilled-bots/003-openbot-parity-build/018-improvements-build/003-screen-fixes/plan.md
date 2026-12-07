---
title: "Implementation Plan: Phase 3: screen-fixes"
description: "Built in W1 by two Vibe `deepseek-flash` workers at max, one on the crate fixes in sequence and one on the README table and the comment, then in W2 to W5 by one worker on the tail tasks."
trigger_phrases:
  - "screen fixes plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: screen-fixes

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the crate `$CR`, and TypeScript in the runtime under `$RT` |
| **Framework** | None. The crate draws a terminal screen and the runtime change is one comment |
| **Storage** | None. No D row names a file under the bots state root |
| **Testing** | `cargo test` for the crate, and `vitest` with `npm run typecheck` for the runtime |

### Overview
Close the eleven deferred screen findings, so the screen holds its place and never draws wrong data. The picker selects by bot id and an in-flight send stays bound to the bot and conversation it was sent to. A payload without its envelope key is an error rather than an empty list, `--ascii` draws only bytes below 0x80 and the README flags table lists all five flags.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit in "Depends on" has merged into `system-skilled-bots`
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `io_06_`, `io_16_` and `io_32_` tests each pass, and the `ui_` test of each of the sixteen parity rows passes, so every row has a named test
- [ ] The runtime test suite and type check pass
- [ ] The screen crate's format check, lint and tests pass
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] The README flags table lists all six flags, `--bell` among them
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Model, state and view layers

### Key Components
- **`$CR/src/state.rs`**: Holds the picker selection by bot id and the in-flight send's bound bot and conversation
- **`$CR/src/cli.rs`**: Classifies a read cancelled at quit, which must not be a timeout (D3)
- **`$CR/src/model.rs`**: Reads the payload, and a payload without its envelope key is an error rather than an empty list
- **`$CR/src/theme.rs`**: Holds the theme, so `--ascii` draws only bytes below 0x80
- **`$CR/src/view/panes.rs`**: Draws the picker window and places the composer cursor
- **`$CR/src/view/overlay.rs`**: Draws the timed-out answer with the exact `bots answer` command to re-run. It follows the approved parity key map and interaction spec of `016.004`.
- **`$CR/src/view/mod.rs`**: Draws the frame between the size floor and the mockup size, so no frame part hides between 24 by 8 and 80 by 24
- **`$CR/src/view/footer.rs`**: Draws the re-run line after a timed-out answer
- **`$CR/tests/chat.rs`**: Holds the `io_06_` tests
- **`$CR/tests/answer_flow.rs`**: Holds the `io_16_` tests
- **`$CR/tests/panes.rs`**: Holds the `io_32_` tests
- **`$CR/README.md`**: Quotes the six flags in its flags table, `--bell` among them
- **`$RT/lib/channel-whatsapp.ts`**: Holds the stale comment that goes
- **The parity rows**: section 8 step 2 of `016.004`'s `design/interaction-spec.md` lands sixteen rows on this child, in the order of the UI rows table in `spec.md`. They add `keys.rs`, `lib.rs`, `main.rs`, `app.rs` and `terminal.rs` to the crate files and add no key

### Data Flow
`state.rs` holds the picker selection by bot id and the send's bound bot and conversation, and `view/panes.rs` draws the picker window and the composer caret from that state. `model.rs` turns a payload without its envelope key into an error, so `view/overlay.rs` and `view/footer.rs` draw the re-run line rather than an empty list. `theme.rs` keeps every byte below 0x80 under `--ascii`, `cli.rs` never shows a read cancelled at quit as a timeout, and `view/mod.rs` draws the frame between the size floor and the mockup size. A frame fixture changes only when a finding requires it, and then the packet copy changes in the same commit.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This phase closes eleven deferred screen findings, so every producer of the screen's state, payload and frame is named here beside the surface that reads it.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/state.rs` | Owns the picker selection and the in-flight send's bot and conversation | update | REQ-001 `ct io_06_f107` |
| `$CR/src/model.rs` | Owns the payload read and its envelope key | update | REQ-004 `ct io_16_f030` |
| `$CR/src/cli.rs` | Owns the read cancelled at quit, which must not be a timeout (D3) | update | REQ-004 |
| `$CR/src/theme.rs` | Owns the `--ascii` byte set | update | REQ-005 `ct io_32_f114` |
| `$CR/src/view/mod.rs` | Owns the frame parts between the size floor and the mockup size | update | REQ-005 `ct io_32_f113` |
| `$CR/src/view/panes.rs` | Draws the picker window and the composer caret | update | REQ-002 `ct io_06_f110` and `ct io_06_f112` |
| `$CR/src/view/overlay.rs` and `$CR/src/view/footer.rs` | Draw the timed-out answer and its re-run line | update | REQ-003 `ct io_16_f105` |
| `$RT/lib/channel-whatsapp.ts` | Holds the stale comment | update | REQ-007, the stale comment count prints nothing |
| `$CR/tests/chat.rs`, `$CR/tests/answer_flow.rs` and `$CR/tests/panes.rs` | Read the crate's state and view output | update | REQ-001 to REQ-005 |
| `$CR/README.md` | Quotes the six flags | update | REQ-006, the flags count prints `6` |
| The packet copy of the crate frame fixtures, diffed by `.github/workflows/bots-runtime.yml:180-189` | Reads the crate fixtures | update only when a parity rule changes a frame, with the crate copy in the same commit | REQ-005 `ct io_32_f113`, and the `ui_` checks of UI-25, UI-06, UI-12, UI-11, UI-29 and UI-23 |
| `$CR/src/keys.rs`, `lib.rs`, `main.rs`, `app.rs` and `terminal.rs` | Own the menu entries, the footer order, the flags, the bell and the title | update | REQ-008 to REQ-023, `ct ui_08_`, `ct ui_24_`, `ct ui_28_`, `ct ui_10_` and `ct ui_16_` |

Required inventories:
- Same-class producers: `rg -n 'ascii' $CR/src/theme.rs` names every place the `--ascii` byte set is chosen, and `rg -n 'envelope' $CR/src/model.rs` names the payload read that decides an error from an empty list.
- Consumers of changed symbols: `rg -n 'picker|selected' $CR/src/state.rs $CR/src/view/panes.rs` names every reader of the picker selection, and `rg -n 'This build sends nothing' $RT/lib/channel-whatsapp.ts` names the stale comment.
- Matrix axes: the terminal size from 24 by 8 up to 80 by 24, the `--ascii` flag on and off and the payload with and without its envelope key. The required rows are `ct io_32_f113`, `ct io_32_f114` and `ct io_16_f030`.
- Algorithm invariant: a payload without its envelope key is an error rather than an empty list, a read cancelled at quit is not a timeout and the first poll draws no other checkout's rows. The adversarial cases are a payload missing its envelope key, a read cancelled at quit and a first poll that returns another checkout's rows.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001 to T003 and T005, one crate worker in sequence: IO-06, then IO-16, then the IO-32 code, then the sixteen parity rows. T004 README table and the comment, ahead of T005's README rows | REQ-001 to REQ-023 |
| W2 to W5 | 1 | Z1, Z5, Z2, Z3, Z4. Z1 and Z5 start only after 018.002 has merged | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/chat.rs` | `io_06_f107` | `ct io_06_f107` |
| REQ-002 | `$CR/tests/chat.rs` | `io_06_f106`, `io_06_f110` and `io_06_f112` | `ct io_06_f106`, `ct io_06_f110`, `ct io_06_f112` |
| REQ-003 | `$CR/tests/answer_flow.rs` | `io_16_f105` | `ct io_16_f105` |
| REQ-004 | `$CR/tests/answer_flow.rs` | `io_16_f030`, `io_16_f109` and `io_16_f108` | `ct io_16_f030`, `ct io_16_f109`, `ct io_16_f108` |
| REQ-005 | `$CR/tests/panes.rs` | `io_32_f114` and `io_32_f113` | `ct io_32_f114`, `ct io_32_f113` |
| REQ-006 | `$CR/README.md` | No test. The flags table is read by a count | V-006 in `acceptance-criteria.md` prints `6` |
| REQ-007 | `$RT/lib/channel-whatsapp.ts` | No test. The comment is read by a count | `rg -c 'This build sends nothing' $RT/lib/channel-whatsapp.ts` prints nothing |
| REQ-008 | the unit tests of `$CR/src/view/overlay.rs` | A Rust test named `ui_21_...` | `ct ui_21_` prints at least `1` |
| REQ-009 | `$CR/tests/panes.rs` | A Rust test named `ui_25_...` | `ct ui_25_` prints at least `1` |
| REQ-010 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_06_...` | `ct ui_06_` prints at least `1` |
| REQ-011 | `$CR/tests/chat.rs` | A Rust test named `ui_22_...` | `ct ui_22_` prints at least `1` |
| REQ-012 | `$CR/tests/chat.rs` | A Rust test named `ui_01_...` | `ct ui_01_` prints at least `1` |
| REQ-013 | `$CR/tests/render_keys.rs` | A Rust test named `ui_29_...` | `ct ui_29_` prints at least `1` |
| REQ-014 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_13_...` | `ct ui_13_` prints at least `1` |
| REQ-015 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_12_...` | `ct ui_12_` prints at least `1` |
| REQ-016 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_11_...` | `ct ui_11_` prints at least `1` |
| REQ-017 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_14_...` | `ct ui_14_` prints at least `1` |
| REQ-018 | `$CR/tests/render_keys.rs` | A Rust test named `ui_08_...` | `ct ui_08_` prints at least `1` |
| REQ-019 | `$CR/tests/render_keys.rs` | A Rust test named `ui_23_...` | `ct ui_23_` prints at least `1` |
| REQ-020 | `$CR/tests/render_keys.rs` | A Rust test named `ui_24_...` | `ct ui_24_` prints at least `1` |
| REQ-021 | `$CR/tests/cli_client.rs` | A Rust test named `ui_28_...` | `ct ui_28_` prints at least `1` |
| REQ-022 | `$CR/tests/end_to_end.rs` | A Rust test named `ui_10_...` | `ct ui_10_` prints at least `1` |
| REQ-023 | `$CR/tests/pty_smoke.rs` | A Rust test named `ui_16_...` | `ct ui_16_` prints at least `1` |

The whole-gate checks the goal names, run from the repository root:

- `for t in io_06_ io_16_ io_32_ ui_21_ ui_25_ ui_06_ ui_22_ ui_01_ ui_29_ ui_13_ ui_12_ ui_11_ ui_14_ ui_08_ ui_23_ ui_24_ ui_28_ ui_10_ ui_16_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/acceptance-criteria.md` prints nothing.
- `rg -c '^\| `--(repo|skilled-tree|mono|ascii|version|bell)' .skilled/crates/bots-tui/README.md` prints `6`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds. Without it the child cannot start |
| 018.001 | Internal | Yellow | Supplies the crate order and the `channel-whatsapp.ts` order. Without it the child cannot start, because 018.001 owns `view/overlay.rs`, `keys.rs` and `channel-whatsapp.ts` in file order |
| 016.004 | Internal | Green | The approved Claude Code parity key map and interaction spec, which this child's screen work follows. Without it the child cannot start. Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| `npm` in `$RT` | Internal | Green | The runtime suite and the type check cannot run |
| `cargo` | Internal | Green | The crate's format check, lint and tests cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A frame fixture changes without a finding or parity rule that requires it, or a payload without its envelope key draws an empty list instead of an error.
- **Procedure**: Revert this child's commits in reverse order, newest first. The revert is safe because no key is added and no stored data changes shape, so the crate draws its previous output again. A frame fixture change is undone by reverting the one commit that changed the crate copy and the packet copy together.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.003 screen-fixes | 018.017, 018.001 and 016.004 approved | 018.004 |
<!-- /ANCHOR:phase-deps -->

---
