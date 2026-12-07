---
title: "Implementation Plan: Phase 9: screen-commands"
description: "Built in three build waves on Vibe `deepseek-flash`: the conversation list and its tests, then the four crate rows in sequence, then the README key table, the contracts and the surface sync, with the other tail tasks after."
trigger_phrases:
  - "screen commands plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 9: screen-commands

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust in the crate `$CR`, TypeScript in the runtime under `$RT` and the Node CLI `$B` |
| **Framework** | None. The crate draws a terminal screen and the runtime change is one conversation module |
| **Storage** | None. No D row names a file under the bots state root |
| **Testing** | `cargo test` for the crate, and `vitest` with `npm run typecheck` for the runtime |

### Overview
The screen becomes a place to act: a palette that runs operator verbs, lists you can drive, a first-run page and a conversation picker. Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line, and the first-run page draws only when the repository has no bot. `bots chat <id> --list [--json]` is a read and stays open inside a bot run.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] The `io_12_`, `io_25_`, `io_30_` and `io_33_` tests each pass, so every row has a named test
- [ ] The runtime test suite and type check pass
- [ ] The screen crate's format check, lint and tests pass
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] The parity key map of `016.004` is approved, and its `design/key-map.md` replaces 009's approved delta (Q042). It is, since 016.004 merged as `7abc37ddf0d`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Key-driven state and view layers

### Key Components
- **`$CR/src/keys.rs`**: Binds the keys D1 names, as `016.004`'s `design/key-map.md` lists them (D1). It follows the approved parity key map and interaction spec of `016.004`.
- **`$CR/src/state.rs`**: Holds the palette selection, so the palette runs operator verbs (D2)
- **`$CR/src/cli.rs`**: Calls the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line (D2)
- **`$CR/src/data.rs`**: Reads a bot's conversations, so the chat tab lists them (IO-33)
- **`$CR/src/view/panes.rs`**: Draws a filtered list, so the menu command `filter pb-` on Activity draws only rows whose bot id contains `pb-` (REQ-002)
- **`$CR/src/view/footer.rs`**: Draws `?` as a help view (IO-25)
- **`$CR/src/view/mod.rs`**: Draws the check page, so a repository with no bot draws it (REQ-003)
- **`$CR/tests/render_keys.rs`**: Holds the `io_12_` tests (REQ-001)
- **`$CR/tests/panes.rs`**: Holds the `io_25_` tests (REQ-002)
- **`$CR/tests/chat.rs`**: Holds the `io_33_` tests (REQ-005)
- **`$CR/README.md`**: Quotes the key map in its key table, which lists each new key
- **`$CR/design/chat-mockups.md`**: Holds the chat frame, which changes only when a frame changes, with its 010 packet copy
- **`$B`**: Reads the conversation list through `bots chat <id> --list [--json]`, a read that stays open inside a bot run (D4)
- **`$RT/lib/conversation.ts`**: Lists a bot's conversations, so `--list --json` prints both names with their last message time (REQ-004)
- **`$RT/tests/cli-chat.vitest.ts`**: Holds the `IO-33` test, so `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004)
- **`$RT/tests/conversation.vitest.ts`**: Holds the conversation list tests, so `--list --json` prints both names with their last message time (REQ-004)
- **`$P/contracts/cli-json.md`**: Holds the `--list --json` shape (REQ-004)
- **`$F/design/key-map-delta.md`**: Left unchanged as the record of Q040. `016.004`'s `design/key-map.md` replaces it (Q042), and the crate wave opens on that map's Approved row (REQ-006)
- **The parity rows**: section 8 step 3 of `016.004`'s `design/interaction-spec.md` lands eleven rows on this child, in the order of the UI rows table in `spec.md`. They add `event.rs`, `app.rs`, `terminal.rs`, `view/overlay.rs`, `tests/chat/flow.rs` and `tests/pty_smoke.rs` to the crate files

### Data Flow
`keys.rs` binds the keys D1 names, and the crate wave opens only because the parity key map of `016.004` holds the approved row (D1), which replaces 009's approved delta (Q042). `state.rs` and `cli.rs` turn a palette selection into the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line (D2). `view/panes.rs` filters a list on the menu command `filter <text>`, `view/footer.rs` draws `?` as a help view and `view/mod.rs` draws the check page only when the repository has no bot (D3). `data.rs` lists a bot's conversations and the chat tab picks one, while `bots chat <id> --list [--json]` stays a read through `conversation.ts` and the contract page (D4).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$CR/src/keys.rs` | Owns the key map, which gains the keys D1 names | update | REQ-002 `ct io_25_` and REQ-008 to REQ-022 |
| `$CR/src/state.rs` and `$CR/src/cli.rs` | Own the palette selection and the write worker call | update | REQ-001 `ct io_12_` |
| `$CR/src/view/panes.rs` | Owns the list filter and the drill-in of `Enter` on Activity and Routines | update | REQ-002 `ct io_25_` and REQ-021 `ct io_25_drill` |
| `$CR/src/view/footer.rs` | Owns the `?` help view | update | REQ-002 `ct io_25_` |
| `$CR/src/view/mod.rs` | Owns the first-run check page | update | REQ-003 `ct io_30_` |
| `$CR/src/data.rs` | Owns the conversation list the chat tab picks from | update | REQ-005 `ct io_33_` |
| `$RT/lib/conversation.ts` | Owns the conversation list and its last message time | update | REQ-004 `vt cli-chat.vitest.ts IO-33` prints `1` |
| `$B` | Reads the conversation list through `bots chat <id> --list [--json]`, a read | update | REQ-004 `vt cli-chat.vitest.ts IO-33` prints `1` |
| `$P/contracts/cli-json.md` | Reads the `--list --json` shape | update | REQ-004 `vt cli-chat.vitest.ts IO-33` prints `1` |
| `$CR/README.md` | Reads the key map and quotes it in its key table | update | The README key table lists each new key |
| `$F/design/key-map-delta.md` | Holds the earlier approval of Q040, which `016.004`'s `design/key-map.md` replaces | unchanged | REQ-006 `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, since 016.004 merged as `7abc37ddf0d` |
| `$CR/design/chat-mockups.md` and its 010 packet copy | Reads the chat frame, diffed by `.github/workflows/bots-runtime.yml:180-189` | unchanged | REQ-005 `ct io_33_` |

Required inventories:
- Same-class producers: `rg -n 'label: "Enter' $CR/src/keys.rs` names every `Enter` binding the parity key map changes, and `rg -n 'pause|resume|enable|disable' $CR/src/cli.rs` names every existing verb the palette calls.
- Consumers of changed symbols: `rg -n 'key-map-delta|Approved' $F/design/key-map-delta.md $CR/README.md` names every page that quotes the delta, and `rg -n 'chat|--list' $B $RT/lib/conversation.ts $P/contracts/cli-json.md` names every reader of the conversation list.
- Matrix axes: the key (each key D1 names), the palette verb (`run`, `pause`, `resume`, `enable` and `disable`), the repository (no bot, at least one bot) and the conversation count (none, two named). The required rows are REQ-001 to REQ-006 and REQ-008 to REQ-022.
- Algorithm invariant: a palette verb calls an existing verb through the write worker and adds none, the first-run page draws only when the repository has no bot and `bots chat <id> --list [--json]` is a read. The adversarial cases are a repository with no bot, a filter that matches no row, a conversation list with no conversation and a bot run marker around the chat list.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 confirms that `016.004`'s `design/key-map.md` replaces 009's approved delta (Q042). T002 `conversation.ts`, `bots.cjs` and tests (IO-33) | REQ-004, REQ-006, REQ-007. REQ-006 passes today, since 016.004 merged as `7abc37ddf0d` |
| W2 | 1 | T003 to T006 and T008, one crate worker in sequence: IO-12, IO-25, IO-30, IO-33 picker, then the eleven parity rows | REQ-001, REQ-002, REQ-003, REQ-005 and REQ-008 to REQ-022 |
| W3 | 2 | T007 `$CR/README.md` and contracts. Z1 | The README key table lists each new key |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$CR/tests/render_keys.rs` | `io_12_` | `ct io_12_` |
| REQ-002 | `$CR/tests/panes.rs` | `io_25_` | `ct io_25_` |
| REQ-003 | One of the three crate test files the Files list names | `io_30_` | `ct io_30_` |
| REQ-004 | `$RT/tests/cli-chat.vitest.ts` and `$RT/tests/conversation.vitest.ts` | `describe('IO-33 ...')` in both | `vt cli-chat.vitest.ts IO-33` prints `1` |
| REQ-005 | `$CR/tests/chat.rs` | `io_33_` | `ct io_33_` |
| REQ-006 | `$P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` | No test: the check reads the approved row | `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, since 016.004 merged as `7abc37ddf0d` |
| REQ-008 | `$CR/tests/render_keys.rs` | A Rust test named `ui_02_...` | `ct ui_02_` prints at least `1` |
| REQ-009 | `$CR/tests/render_keys.rs` | A Rust test named `ui_07_...` | `ct ui_07_` prints at least `1` |
| REQ-010 | `$CR/tests/render_keys.rs` | A Rust test named `ui_17_...` | `ct ui_17_` prints at least `1` |
| REQ-011 | `$CR/tests/render_keys.rs` | A Rust test named `ui_09_...` | `ct ui_09_` prints at least `1` |
| REQ-012 | `$CR/tests/render_keys.rs` | A Rust test named `ui_26_...` | `ct ui_26_` prints at least `1` |
| REQ-013 | `$CR/tests/render_keys.rs` | A Rust test named `ui_27_...` | `ct ui_27_` prints at least `1` |
| REQ-014 | `$CR/tests/pty_smoke.rs` | A Rust test named `ui_32_...` | `ct ui_32_` prints at least `1` |
| REQ-015 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_20_...` | `ct ui_20_` prints at least `1` |
| REQ-016 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_15_...` | `ct ui_15_` prints at least `1` |
| REQ-017 | `$CR/tests/chat.rs` | A Rust test named `ui_18_...` | `ct ui_18_` prints at least `1` |
| REQ-018 | `$CR/tests/chat/flow.rs` | A Rust test named `ui_19_...` | `ct ui_19_` prints at least `1` |
| REQ-019 | `$CR/tests/render_keys.rs` | A Rust test named `io_12_read...` | `ct io_12_read` prints at least `1` |
| REQ-020 | `$CR/tests/render_keys.rs` | A Rust test named `io_25_refresh...` | `ct io_25_refresh` prints at least `1` |
| REQ-021 | `$CR/tests/render_keys.rs` | A Rust test named `io_25_drill...` | `ct io_25_drill` prints at least `1` |
| REQ-022 | `$CR/tests/render_keys.rs` | A Rust test named `io_12_confirm_y...` | `ct io_12_confirm_y` prints at least `1` |

The whole-gate checks the goal names, run from the repository root:

- `for t in io_12_ io_25_ io_30_ io_33_ ui_02_ ui_07_ ui_17_ ui_09_ ui_26_ ui_27_ ui_32_ ui_20_ ui_15_ ui_18_; do out=$(cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml "$t" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed' || echo "fail $t"; done` prints one number of at least `1` per prefix and no `fail` line.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/acceptance-criteria.md` prints nothing.
- `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, since 016.004 merged as `7abc37ddf0d`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| 018.007 | Internal | Yellow | File order only, on the crate, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the crate wave W2, the `bots.cjs` brief of T002 and T007 |
| 018.008 | Internal | Yellow | File order only, on `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the `bots.cjs` brief of T002 and T007 |
| 018.003 | Internal | Yellow | This child cannot start, because 018.003 must merge into `system-skilled-bots` first. UI-18 needs the multi-row draft of UI-06, which 018.003 builds |
| 016.004 | Internal | Green | The approved Claude Code parity key map and interaction spec, which this child's screen work follows. The child cannot start until the map is approved. Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| `npm` in `$RT` | Internal | Green | The runtime tests and the type check cannot run |
| `cargo` | Internal | Green | The crate's format check, lint and tests cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, or a key the screen no longer answers.
- **Procedure**: Revert this child's commits in reverse order, newest first. The revert is safe because the `--list --json` shape is additive under 018 D6, so `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`. `bots chat <id> --list [--json]` is a read that writes nothing (D4), and the palette adds no verb, because it calls the existing `run`, `pause`, `resume`, `enable` and `disable` (D2). `design/key-map-delta.md` is a new file, so reverting it removes nothing else.
<!-- /ANCHOR:rollback -->


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.007 ──┼──► 018.009 ──► 018.010, 018.013, 018.016
018.008 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.007 | 018.017, 018.001, 018.002 and 018.004 | 018.008, 018.009, 018.010, 018.012 and 018.018 |
| 018.008 | 018.017, 018.004 and 018.007 | 018.009, 018.010, 018.011, 018.012 and 018.013 |
| 018.009 (this child) | 018.017, 018.003, 018.007, 018.008 and 016.004 approved | 018.010, 018.013 and 018.019 |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 conversation.ts, bots.cjs and the tests
  │
  ▼
W2 the four crate rows in sequence
  │
  ▼
W3 the README key table, the contracts and Z1
  │
  ▼
Z5 the map kept current, then Z2 review
  │
  ▼
Z3 fix commits
  │
  ▼
Z4 gates
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1: `conversation.ts`, `bots.cjs` and the tests | 018.017, 018.007 and 018.008 merged, and the approved parity key map of `016.004` | The conversation list, `bots chat <id> --list [--json]` and the `cli-chat` and `conversation` tests | Wave 2 |
| Wave 2: the four crate rows in sequence | Wave 1 | The new keys, the palette verbs, the list ergonomics, the check page and the conversation picker | Wave 3 |
| Wave 3: the README key table, the contracts and Z1 | Wave 2 | The README key table, the `--list --json` shape in the contract and every page that quotes a changed line | Z5 |
| Z5: the map kept current | Wave 3 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2: the Fable review | Z5 | `evidence/review.md` | Z3 |
| Z3: the fix commits | Z2 | One commit per finding, each with a test that fails when the fix is reverted | Z4 |
| Z4: the gates | Z3 | The acceptance rows, `implementation-summary.md` and the 018 map status | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1: `conversation.ts`, `bots.cjs` and the tests** - one wave - CRITICAL
2. **W2: the four crate rows in sequence** - one wave - CRITICAL
3. **W3: the README key table, the contracts and Z1** - one wave - CRITICAL
4. **W4: Z5 then Z2, the map kept current and the Fable review** - one wave - CRITICAL
5. **W5: Z3, the fix commits** - one wave - CRITICAL
6. **W6: Z4, the gates** - one wave - CRITICAL

**Total Critical Path**: 6 waves

**Parallel Opportunities**:
- T007 and Z1 share W3, the one wave with two workers
- T003 to T006 share W2 in one crate worker, so they run in sequence and not in parallel
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-001 to REQ-005: `ct io_12_`, `ct io_25_`, `ct io_30_` and `ct io_33_` each print at least `1`, `vt cli-chat.vitest.ts IO-33` prints `1` and the README key table lists each new key. REQ-008 to REQ-018 print at least `1` through their `ct ui_` checks and REQ-019 to REQ-022 through their `ct io_` checks | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W6 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: The approved parity key map gates the crate wave

**Status**: Accepted

**Context**: The screen can be read but not acted on, because the palette is not a command surface, lists cannot be filtered or drilled into, a new repository gets no check page and the chat tab cannot list or pick a conversation. The new keys of the parity rows land on keys the crate already binds, so the crate wave cannot open until the operator has approved the key map.

**Decision**: The keys are the ones `016.004`'s `design/key-map.md` lists, and that file replaces 009's approved `design/key-map-delta.md`, which stays unchanged as the record of Q040. This child binds the keys of its parity rows: `/` and `Ctrl+P` open the command menu, `?` opens help, `j` and `k` move a list, `Ctrl+C` and `Ctrl+D` take two presses. `Ctrl+L`, `Ctrl+Z`, `Ctrl+U`, `Ctrl+J`, `Left`, `Right`, `Home` and `End` are new. It keeps every key the operator approved in 009's delta (Q040): `r` refreshes the visible tab, `Enter` drills into a row on Activity and Routines and `y` sends a menu confirm line. `/` now opens the menu, so the row filter is the menu command `filter <text>`, a changed meaning the operator is to confirm. The crate wave opens on its Approved row.

**Consequences**:
- It rules out binding a key the parity key map does not list, so the crate keeps its current key map for every other key.
- It rules out opening the crate wave before the operator approves the parity key map, so no new key lands first.
- W2 opens only once the parity key map of `016.004` is approved, which it is by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is"). Its `design/key-map.md` replaces 009's approved delta (Q042). The four crate rows and then the eleven parity rows run in sequence.

**Alternatives Considered**:
- None recorded in the 018 plan.

---
