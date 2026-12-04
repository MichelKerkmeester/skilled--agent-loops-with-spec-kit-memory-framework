---
title: "Feature Specification: Phase 3: composer-editing"
description: "Plans the five composer rows of the terminal UX build, TX-02, TX-10, TX-11, TX-13 and TX-27, each with a test named after it, so the draft edits like a shell, a paste burst lands as one insertion, a modified Enter adds a line feed, a draft can be stashed and a long paste draws as a chip."
trigger_phrases:
  - "composer editing"
  - "phase 3 composer editing"
  - "terminal composer keys"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: composer-editing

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
| **Phase** | 3 of 10 |
| **Predecessor** | `002-status-signals` |
| **Successor** | `004-navigation-and-help` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, the crate gate passes through `suite-lock.sh`, the playbook still validates with 58 scenarios and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the 020 terminal UX build, a phase parent with ten children, seven of them themed.

**Scope Boundary**: The five composer rows of the 016.006 research, TX-02, TX-10, TX-11, TX-13 and TX-27, so the draft edits like a shell, a paste burst lands as one insertion, a modified Enter adds a line feed, a draft can be stashed and a long paste draws as a chip. Four of the five change keys, so this child waits for `001-key-map-delta` to be approved.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- `001-key-map-delta/design/key-map.md` reading `| **Approved** | Met |` on its last line, because TX-02, TX-11, TX-13 and TX-27 change keys (D2).
- 019.003 closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case this child waits only for 019.002's approval record, its `Approved rows:` line (PD-15).
- `002-status-signals` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1).

**Deliverables**:
- `.skilled/crates/bots-tui/src/paste_burst.rs`, the lifted paste-burst module of TX-10, and the crate source files the five rows land in: `keys.rs`, `state.rs`, `app.rs`, `terminal.rs`, `lib.rs` and `view/panes.rs`.
- `.skilled/crates/bots-tui/tests/chat.rs`, `tests/answer_flow.rs` and `tests/pty_smoke.rs`, the three crate tests that hold the `tx_02_`, `tx_10_`, `tx_11_`, `tx_13_` and `tx_27_` rows.
- `.skilled/crates/bots-tui/README.md`, whose licence section names the lifted file and whose key table gains the stash key.
- `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, which names the lifted source path.
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` and `USER-GUIDE.md`, the two guides that list the composer keys.
- `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows that bring the terminal app closer to Claude Code, its review ended `Final verdict: PASS`, and none is built. This child's five rows are the composer. A draft is edited with `Left`, `Right`, `Home`, `End` and `Backspace` only. A terminal without bracketed paste delivers a paste as a burst of key events. `Ctrl+J` is the only key that adds a line feed. One draft field is kept, so there is no way to set a draft aside and write a second one. A long paste fills the composer.

### Purpose
Build the five composer rows so the draft edits like a shell, a paste burst lands as one insertion, a modified Enter adds a line feed, a draft can be stashed and a long paste draws as a chip.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `P=specs/system-skilled-bots/003-openbot-parity-build`, `N=$P/020-terminal-ux-build`, `CR=.skilled/crates/bots-tui`, `TP=.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `F=$N/003-composer-editing` and `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.

```text
$ rg -c 'fn tx_(02|10|11|13|27)_' $CR/tests
(exit 1)
$ rg -n 'Ctrl\+J new line|Ctrl+U clear' $CR/src/keys.rs
785:        label: "Ctrl+U clear",
793:        label: "Ctrl+J new line",
```

No `tx_` test exists at `31e19203852`, so every row's check fails today, and `Ctrl+J` is the only key that adds a line feed while `Ctrl+U` is the only key that clears the draft.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- TX-02: Bind the readline keys `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F` and `Alt+D` in the chat draft and the typed answer, while `Ctrl+U` keeps its approved clear-draft action.
- TX-10: Coalesce a burst of character events that arrive within a short window into one insertion, with the thresholds of the lifted file.
- TX-11: Ask for disambiguated keys through crossterm's keyboard enhancement flags, so `Shift+Enter` and `Alt+Enter` add a line feed, a backslash before `Enter` does the same in every terminal and `Ctrl+J` stays.
- TX-13: Bind `Ctrl+S` to a draft stash that moves, restores or swaps the draft, with a dim `stash` mark in the composer frame title while the stash holds text.
- TX-27: Draw a paste over ten lines as the chip `[pasted N lines]` in the composer, send it in full and remove the whole chip when `Backspace` follows it.

### Rows

| Row | Opportunity | Value | Cost | Key map |
|-----|-------------|-------|------|---------|
| TX-02 | Readline keys | High | S | changes: Ctrl+A, Ctrl+E, Ctrl+W, Ctrl+K, Ctrl+Y, Alt+B, Alt+F, Alt+D |
| TX-10 | Paste burst | Medium | S | unchanged |
| TX-11 | Modified Enter | Medium | S | changes: Shift+Enter, Alt+Enter, backslash then Enter |
| TX-13 | Draft stash | Medium | S | changes: Ctrl+S |
| TX-27 | Paste chip | Low | M | changes: Backspace just after a paste chip |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds only its five rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context above. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. A row whose keys the operator strikes from the delta does not build: the child skips it, closes its REQ and AC rows `Waived` against the approval Q row, records the skip in `implementation-summary.md`, and its goal is amended to drop the row (PD-17). |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-10 as an adapted port (PD-2, PD-14): `codex-rs/tui/src/bottom_pane/paste_burst.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/codex-rs/tui/src/bottom_pane/paste_burst.rs`, lands as `$CR/src/paste_burst.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. The module imports only `std` (`std::time::Duration` and `std::time::Instant`), so it needs no replacement. Upstream tests that use `pretty_assertions` use `assert_eq!`. |
| D9 | Chip per PD-8: a paste over ten lines draws as the chip `[pasted N lines]` in the composer and sends in full, and with the caret just after a chip `Backspace` removes the whole chip. |
| D10 | `Ctrl+U` keeps its approved clear-draft action, and Alt keys insert as text when Option is not Meta. |

### Out of Scope
- Any row the other six 020 children own - each of the 28 rows lands in exactly one child.
- Any key the approved delta does not list for these rows - D2 binds only those keys.
- Any new dependency in `Cargo.toml` - D6 bars it.
- Any change that lets a bot start, queue, schedule or answer another bot - D7 bars it.
- A frame fixture change that no row requires - a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/paste_burst.rs` | Create | The lifted paste-burst module of TX-10, with its Apache-2.0 header and attribution lines (D8) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The readline keys of TX-02, the modified Enter of TX-11, the stash key of TX-13 and the chip Backspace of TX-27 |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The draft edits, the stash field, the chip and the paste-burst insertion the five rows read |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | Routes a character burst through the lifted paste-burst module (TX-10) |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | Pushes the keyboard enhancement flags and pops them on exit (TX-11) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `paste_burst` (TX-10) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The dim `stash` mark in the composer frame title and the paste chip (TX-13, TX-27) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_02_`, `tx_10_`, `tx_13_` and `tx_27_` tests |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The `tx_02_` test of the typed answer |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_11_` test of the enhanced `Shift+Enter` sequence and the flag pop on exit |
| `.skilled/crates/bots-tui/README.md` | Modify | The licence section names the lifted file (TX-10) and the key table gains the stash key (TX-13) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | Names `codex-rs/tui/src/bottom_pane/paste_burst.rs` as the lifted source path with the pinned Codex commit (TX-10, PD-14) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the footer lines gain the readline keys, the modified Enter and the stash key (TX-02, TX-11, TX-13) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The key table and the typing steps gain the stash key (TX-13) |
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
| REQ-001 | TX-02 | The readline keys: `Ctrl+A` and `Ctrl+E` move to the line start and end, `Ctrl+W` deletes the word before the caret, `Ctrl+K` deletes to the line end, `Ctrl+Y` puts back the text the last `Ctrl+K` or `Ctrl+W` removed, `Alt+B` and `Alt+F` move by word and `Alt+D` deletes the word after the caret, in the chat draft and the typed answer, while `Ctrl+U` keeps its approved clear-draft action. Alt keys arrive only when the terminal sends Option as Meta, and otherwise macOS inserts a plain character such as ∫ or ƒ as text. | `ct tx_02_` prints at least `1`, with the row's three checks: with the draft `run the report` and the caret at its end, `Ctrl+W` leaves `run the ` and then `Alt+B` and `Ctrl+K` leave `run `. With Option not sent as Meta, Option+B and Option+F insert ∫ and ƒ as draft text. With the caret after `run`, `Ctrl+K` leaves `run` and `Ctrl+Y` puts ` the report` back, and with the caret before `report`, `Alt+D` leaves `run the ` . It fails today, because no `tx_02_` test exists |
| REQ-002 | TX-10 | A burst of character events that arrive within a short window is coalesced into one insertion, with the thresholds of the lifted file. | `ct tx_10_` prints at least `1`, with the row's check: a burst of forty characters arriving in one tick inserts as one draft edit. It fails today, because no `tx_10_` test exists |
| REQ-003 | TX-11 | The screen asks for disambiguated keys through crossterm's keyboard enhancement flags where the terminal supports them, so `Shift+Enter` and `Alt+Enter` add a line feed while typing, a backslash before `Enter` does the same in every terminal and `Ctrl+J` stays. The guard pops the flags on exit. | `ct tx_11_` prints at least `1`, with the row's check: in the pty smoke run the enhanced sequence for `Shift+Enter` adds a line feed and sends nothing, and the guard pops the flags on exit. It fails today, because no `tx_11_` test exists |
| REQ-004 | TX-13 | `Ctrl+S` while typing: with no stash it moves the draft to the stash and empties the composer, with a stash and an empty draft it restores it, with a stash and a non-empty draft it swaps the two. A dim `stash` mark shows in the composer frame title while the stash holds text. | `ct tx_13_` prints at least `1`, with the row's check: with no stash, `Ctrl+S` empties the composer and draws the stash mark, and a second `Ctrl+S` puts the text back and drops the mark. It fails today, because no `tx_13_` test exists |
| REQ-005 | TX-27 | A paste over ten lines draws as the chip `[pasted N lines]` in the composer and sends in full, and with the caret just after a chip `Backspace` removes the whole chip (D9). | `ct tx_27_` prints at least `1`, with the row's check: a 30-line bracketed paste draws one chip naming 30 lines and the fake CLI receives all 30 lines on send. It fails today, because no `tx_27_` test exists |
| REQ-006 | All | The child opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line, because TX-02, TX-11, TX-13 and TX-27 change keys (D2). | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-007 | TX-10 | The lifted file keeps its Apache-2.0 notice and `THIRD_PARTY_NOTICES.md` names its source path (D8). The `$TP` entry also names the pinned commit and points at the Apache-2.0 text in the 008-vault section. | `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1` |
| REQ-008 | All | The crate gate passes: `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, with every full `cargo test` through `suite-lock.sh`. | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-009 | All | The manual testing playbook still validates with 58 scenarios and no violation. | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-010 | All | One Fable 5.2 medium review of the child's diff records a pass and no open fail, with no Opus stand-in (D5). | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | All | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
| REQ-012 | TX-10 | `Cargo.toml` dependencies are unchanged: the adapted port adds no dependency (PD-14). Only the `license` field may differ, which the operator set to `MIT AND Apache-2.0` for the Apache-2.0 files (Q117). | `git diff <Base> -- $CR/Cargo.toml \| grep '^[-+][^-+]' \| grep -v '^[-+]license = '` prints nothing and `git diff <Base> -- $CR/Cargo.lock` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `tx_02_`, `tx_10_`, `tx_11_`, `tx_13_` and `tx_27_` tests each pass, so every row has a named test.
- **SC-002**: The crate's format check, lint and tests pass, every full `cargo test` through the suite lock.
- **SC-003**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-004**: `THIRD_PARTY_NOTICES.md` names the lifted source path and the lifted file keeps its notice.
- **SC-005**: One Fable 5.2 medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The key map of `001-key-map-delta` reads approved before the first key-changing row builds.
- **SC-008**: `Cargo.toml` is unchanged from the `Base:` sha.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | The child cannot start, because a shared file with a unit in flight would be written twice | T000 checks each merge sha with `git merge-base --is-ancestor` before the first write |
| Dependency | `001-key-map-delta/design/key-map.md` reading `\| **Approved** \| Met \|` | The four key-changing rows cannot build, because D2 binds only the keys the approved delta lists | The child waits at T000, and the approval is the operator's through AskUserQuestion |
| Dependency | 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause (PD-15) | The child cannot start, because 019.003 and 020 both write the bots-tui crate | T000 runs the PD-15 checks: the whole-unit check, or the approval record with escape A or escape B |
| Dependency | `002-status-signals` merged | The child cannot start, because the crate order runs 020.002 to 020.007 in number order (PD-1) | T000 checks that `rg -c '\| Unmet \|' $N/002-status-signals/acceptance-criteria.md` prints nothing |
| Risk | A Vibe worker invents a key or a flag | High | The briefs name the exact REQ text, D2 binds only the approved keys and the row tests hold each behaviour |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml` diffs `.skilled/crates/bots-tui/design/mockups.md` against `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `design/chat-mockups.md` against `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`, so both copies change in one commit (PD-11) |
| Risk | 019.003 holds a shared file | Med | The whole-unit wait of PD-15, and one crate worker slot inside this child |
| Risk | A Codex lift pulls in a crate Cargo.toml lacks | High | The adapted port of D8 imports only std, and REQ-012 checks Cargo.toml is unchanged (PD-14) |
| Risk | Fable usage runs out | Med | D5: the review stops and is reported. No Opus stand-in |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: no row sets a timing target, and the paste-burst window of TX-10 is the lifted file's own threshold.
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No row makes a network call.
- **NFR-S02**: No file carries a credential or a token.

### Reliability
- **NFR-R01**: The terminal guard restores the terminal on every exit, including the keyboard enhancement flags TX-11 pushes.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: TX-13 with no stash and an empty draft leaves the composer empty and draws no stash mark, and TX-27 draws no chip for a paste of ten lines or fewer.
- Maximum input: TX-10 coalesces a burst of forty characters into one insertion, and TX-27 sends a 30-line paste in full behind one chip.
- Failure path: TX-11 pops the keyboard enhancement flags on exit, so a terminal that never supported them is left as it was.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | Fifteen files across the crate, one lifted module and three test files, plus the two guides and the child's own docs |
| Risk | 9/25 | Four key-changing rows behind the operator's approval, one lifted file with its notice and a terminal flag push and pop |
| Research | 4/20 | The 016.006 research holds the row facts, and the crate's existing key, state and terminal code is the only read outside the docs |
| **Total** | **27/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- The seven AUTO-DECISIONs of the phase are the coordinator's, taken while the operator slept (Q058), and are revisable.
- PD-1 to PD-13 are the coordinator's plan decisions and are revisable.
<!-- /ANCHOR:questions -->

---
