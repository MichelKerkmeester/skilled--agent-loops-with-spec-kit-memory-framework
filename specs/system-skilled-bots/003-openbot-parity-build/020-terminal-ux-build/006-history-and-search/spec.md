---
title: "Feature Specification: Phase 20.6: history-and-search"
description: "Plans the six history and search rows of the terminal UX build, TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25, each with a test named after it, so the operator can search the seeded history and the transcript, jump to either end of it, read it full screen and print it to the shell scrollback."
trigger_phrases:
  - "history and search"
  - "phase 6 history and search"
  - "transcript search and viewer"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 20.6: history-and-search

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-02 |
| **Completed** | 2026-12-04 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 6 of 10 |
| **Predecessor** | `005-rendering-and-theme` |
| **Successor** | `007-composer-extras` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, every `ct tx_NN_` check prints at least `1`, the crate gate passes through `suite-lock.sh`, the playbook validator still prints `scenarios=58`, one Fable 5.2 medium review records a pass, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the 020 terminal UX build, the fifth of the six children that build TX rows.

**Scope Boundary**: The six rows that move the operator through history and search it: TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25. Four of the six change keys, so this child waits for `001-key-map-delta` to be approved.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- `001-key-map-delta/design/key-map.md` reading `| **Approved** | Met |` on its last line, because TX-05, TX-12, TX-16 and TX-18 change keys (D2).
- 019.003 closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case this child waits only for 019.002's approval record, its `Approved rows:` line (PD-15).
- `005-rendering-and-theme` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1).

**Deliverables**:
- `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `src/view/overlay.rs`, `src/app.rs` and `src/terminal.rs`, the six crate source files the six rows land in.
- `.skilled/crates/bots-tui/tests/chat.rs`, `tests/render_keys.rs` and `tests/pty_smoke.rs`, the three crate tests that hold the `tx_05_`, `tx_12_`, `tx_16_`, `tx_18_`, `tx_22_` and `tx_25_` rows.
- `.skilled/crates/bots-tui/README.md`, which gains the history search, the transcript search and viewer, and the `print` command.
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` and `USER-GUIDE.md`, the two guides that list the keys, the search lines and the menu entries.
- `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows that bring the terminal app closer to Claude Code, its review ended `Final verdict: PASS`, and none is built. This child's six rows are history and search. The draft cannot be searched backwards, the Chat transcript cannot be searched, jumped to either end or read full screen, a scrolled window does not name the operator line above it, and the shown conversation cannot reach the shell scrollback.

### Purpose
Build the six history and search rows so the operator can search the seeded history and the transcript, jump to either end of it, read it full screen and print it to the shell scrollback.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `P=specs/system-skilled-bots/003-openbot-parity-build`, `N=$P/020-terminal-ux-build`, `CR=.skilled/crates/bots-tui`, `TS=.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, `UG=.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `F=$N/006-history-and-search` and `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.

```text
$ rg -c 'fn tx_(05|12|16|18|22|25)_' $CR/tests
(exit 1)
$ rg -n 'PgDn' $CR/src/components/scroll_marker.rs
30:        "  {down} {} {separator} PgDn",
36:    let short = format!("  {down} {n} newer {separator} PgDn");
```

Re-pointed after 020.010 cut 1, which moved `src/theme.rs` and `src/view/` into `src/style/`, `src/layout/`, `src/components/` and `src/screens/`: the check that read a moved path reads its new home and was re-run at `c705341a768`.

No `tx_` test exists at `31e19203852`, so every row's check fails today, and the only newer-messages hint the transcript draws names `PgDn`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- TX-05: Reverse history search. `Ctrl+R` while typing opens a search over the seeded in-memory history, typing narrows to the newest line holding the text, `Ctrl+R` again steps to older matches, `Enter` puts the match in the draft and `Esc` restores the draft.
- TX-12: Transcript jumps. `Home` jumps to the first message and `End` to the newest on the Chat tab outside typing, `End` pins the follow again, and the newer marker names `End` in place of `PgDn`.
- TX-16: Transcript search. `Ctrl+F` on the Chat tab outside typing opens a search line, typing highlights matches, `Enter` jumps to the nearest, `n` and `N` move to the next and previous match while the search is open, and `Esc` closes it and restores the scroll.
- TX-18: Transcript viewer. `Ctrl+O` opens a full-screen read-only view of the whole transcript with its own scroll, `Up`, `Down`, `PgUp`, `PgDn`, `Home` and `End` scroll it, and `Esc` or `Ctrl+O` closes it and restores the Chat scroll.
- TX-22: Sticky header. A scrolled window's top row also names the newest operator line above the window, dimmed and clipped.
- TX-25: Print to scrollback. A menu command `print` writes the shown conversation as plain text to the shell scrollback when the screen exits, so terminal search and copy work on it (D9).
- Search only the seeded in-memory history, with no history file on disk (D8).

### Rows

| Row | Opportunity | Value | Cost | Key map |
|-----|-------------|-------|------|---------|
| TX-05 | Reverse history search | High | M | changes: Ctrl+R in chat typing and the keys inside the search |
| TX-12 | Transcript jumps | Medium | S | changes: Home and End in main on the Chat tab |
| TX-16 | Transcript search | Medium | M | changes: Ctrl+F in main on the Chat tab, n, N, Enter and Esc in the search line |
| TX-18 | Transcript viewer | Medium | M | changes: Ctrl+O and the viewer keys |
| TX-22 | Sticky header | Low | S | unchanged |
| TX-25 | Print to scrollback | Low | M | unchanged, a menu command |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds only its six rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context above. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. A row whose keys the operator strikes from the delta does not build: the child skips it, closes its REQ and AC rows `Waived` against the approval Q row, records the skip in `implementation-summary.md`, and its goal is amended to drop the row (PD-17). |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | History search covers only the seeded in-memory history, with no history file. |
| D9 | `print` is a menu command, not a key. |

### Out of Scope
- Any row the other six 020 children own - each of the 28 rows lands in exactly one child.
- Any key the approved delta does not list for these rows - D2 binds only those keys.
- A history file on disk - D8 keeps the search over the seeded in-memory history.
- A new dependency in `Cargo.toml` - D6 bars it.
- Any change that lets a bot start, queue, schedule or answer another bot - D7 bars it.
- A frame fixture change that no row requires - a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).
- A new manual testing scenario - the playbook count stays at 58.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | `Ctrl+R` in chat typing and the keys inside the history search, `Home` and `End` in `main` on the Chat tab, `Ctrl+F`, `n` and `N` in `main` and the search line, and `Ctrl+O` with the viewer keys |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The history search, the transcript search, the viewer scroll, the sticky header line, the jump to either end and the `print` state |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The history search line, the transcript search line and its match highlight, the newer marker naming `End` and the sticky header row of TX-05, TX-12, TX-16 and TX-22 |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | The full-screen transcript viewer of TX-18 |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | The `print` command's write of the shown conversation when the screen exits (TX-25) |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | The scrollback write of TX-25 |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_05_`, `tx_12_`, `tx_16_` and `tx_22_` tests |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | The `tx_18_` test and 004's tx_14_ test updated for the sixth menu entry print (TX-25, PD-20) |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_25_` test of `print` and the second `Ctrl+D` |
| `.skilled/crates/bots-tui/README.md` | Modify | The history search, the transcript search and viewer, the `print` command and their keys |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the menu entries gain the six rows' keys, the two search lines, the viewer and `print` |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The searching steps and the `print` menu entry |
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
| REQ-001 | TX-05 | `Ctrl+R` while typing opens a search over the seeded in-memory history, typing narrows to the newest line holding the text, `Ctrl+R` again steps to older matches, `Enter` puts the match in the draft and `Esc` restores the draft (D8). | `ct tx_05_` prints at least `1`, with the row's check: with the history lines `status`, `run triage` and `run digest`, `Ctrl+R` then `run` shows `run digest` and a second `Ctrl+R` shows `run triage`. It fails today, because no `tx_05_` test exists |
| REQ-002 | TX-12 | `Home` jumps to the first message and `End` to the newest on the Chat tab outside typing, `End` pins the follow again, and the newer marker names `End` in place of `PgDn`. | `ct tx_12_` prints at least `1`, with the row's check: scrolled to the top of a 40-message transcript, `End` draws the newest message on the last transcript row and no newer marker. It fails today, because no `tx_12_` test exists |
| REQ-003 | TX-16 | `Ctrl+F` on the Chat tab outside typing opens a search line, typing highlights matches, `Enter` jumps to the nearest, `n` and `N` move to the next and previous match while the search is open, and `Esc` closes it and restores the scroll. | `ct tx_16_` prints at least `1`, with the row's check: in a transcript with three lines holding `deploy`, `Ctrl+F` then `deploy` then `Enter` brings the newest match into view and `n` moves to the next older one. It fails today, because no `tx_16_` test exists |
| REQ-004 | TX-18 | `Ctrl+O` opens a full-screen read-only view of the whole transcript with its own scroll, `Up`, `Down`, `PgUp`, `PgDn`, `Home` and `End` scroll it, and `Esc` or `Ctrl+O` closes it and restores the Chat scroll. | `ct tx_18_` prints at least `1`, with the row's check: `Ctrl+O` opens the whole transcript, `End` draws the newest message, and `Esc` returns to the chat pane at the same scroll. It fails today, because no `tx_18_` test exists |
| REQ-005 | TX-22 | A scrolled window's top row also names the newest operator line above the window, dimmed and clipped. | `ct tx_22_` prints at least `1`, with the row's check: scrolled up past the line `run triage`, the top row draws the earlier count and `run triage` dimmed. It fails today, because no `tx_22_` test exists |
| REQ-006 | TX-25 | A menu command `print` writes the shown conversation as plain text to the shell scrollback when the screen exits, so terminal search and copy work on it. It is a menu command, not a key (D9). `print` is the sixth menu entry, so the TX-25 brief also updates 004's `tx_14_` test, which asserts the five verbs (PD-20). | `ct tx_25_` prints at least `1`, with the row's check: after `print` and a second `Ctrl+D` the shell output holds the transcript's last message text. It fails today, because no `tx_25_` test exists |
| REQ-007 | All | The child opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line, because TX-05, TX-12, TX-16 and TX-18 change keys (D2). | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-008 | All | The crate gate passes: `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, with every full `cargo test` through `suite-lock.sh`. | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-009 | All | The manual testing playbook still validates with 88 scenarios (Q130) and no violation. | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0` |
| REQ-010 | All | One Fable 5.2 medium review of the child's diff records a pass and no open fail (D5); under Q127 an Opus 5.5 medium review takes its place (ADR-004). | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` or `rg -c '\| opus \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | All | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `tx_05_`, `tx_12_`, `tx_16_`, `tx_18_`, `tx_22_` and `tx_25_` tests each pass, so every row has a named test.
- **SC-002**: `Ctrl+R` searches the seeded history and puts a match in the draft, and `Esc` restores the draft.
- **SC-003**: `Ctrl+F` searches the transcript, `n` and `N` step through the matches, and `Home` and `End` reach either end with the newer marker naming `End`.
- **SC-004**: `Ctrl+O` opens the whole transcript full screen and `Esc` returns to the chat pane at the same scroll.
- **SC-005**: A scrolled window names the operator line above it, and `print` writes the shown conversation to the shell scrollback.
- **SC-006**: The crate's format check, lint and tests pass, every full `cargo test` through the suite lock.
- **SC-007**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-008**: One Fable 5.2 medium review records a pass and no open failure.
- **SC-009**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-010**: The key map of `001-key-map-delta` reads approved before the first key-changing row builds.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | The child cannot start, because a shared file with a unit in flight would be written twice | T000 checks each merge sha with `git merge-base --is-ancestor` before the first write |
| Dependency | `001-key-map-delta/design/key-map.md` reading `\| **Approved** \| Met \|` | The four key-changing rows cannot build, because D2 binds only the keys the approved delta lists | The child waits at T000, and the approval is the operator's through AskUserQuestion |
| Dependency | 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause (PD-15) | The child cannot start, because 019.003 and 020 both write the bots-tui crate | T000 runs the PD-15 checks: the whole-unit check, or the approval record with escape A or escape B |
| Dependency | `005-rendering-and-theme` merged | The child cannot start, because the crate order runs 020.002 to 020.007 in number order (PD-1) | T000 checks that `rg -c '\| Unmet \|' $N/005-rendering-and-theme/acceptance-criteria.md` prints nothing |
| Risk | A Vibe worker invents a key or a menu entry | High | The briefs name the exact REQ text, D2 binds only the approved keys and the row tests hold each behaviour |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml` diffs `.skilled/crates/bots-tui/design/mockups.md` against `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `design/chat-mockups.md` against `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`, so both copies change in one commit (PD-11) |
| Risk | 019.003 holds a shared file | Med | The whole-unit wait of PD-15, and one crate worker slot inside this child |
| Risk | Fable usage runs out | Med | D5: the review stops and is reported. No Opus stand-in |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: no row sets a timing target. The transcript search re-scans the transcript in memory on each keystroke (TX-16).
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No row opens a network connection.
- **NFR-S02**: No file carries a key or a token, and the history search reads only the in-memory history (D8).

### Reliability
- **NFR-R01**: The terminal guard restores the terminal on every exit, including the full-screen viewer and the `print` write after it.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a history with no line holding the typed text draws no match and `Enter` leaves the draft as it was (TX-05), and a transcript with no line holding the search text draws the search line with no highlight (TX-16).
- Maximum input: a 40-message transcript reaches its newest message on the last transcript row with `End` (TX-12), and the viewer scrolls the whole transcript, not only the window (TX-18).
- Failure path: `Esc` in the history search restores the draft it started from, and `Esc` in the search line or the viewer closes it and restores the scroll (TX-05, TX-16, TX-18).
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | Thirteen files across the screen crate, three test files, two guides and the child's own docs, about 180 lines with tests |
| Risk | 9/25 | Four key-changing rows behind the operator's approval, and a `print` command that writes after the screen exits |
| Research | 4/20 | The 016.006 research holds the row facts, and the crate's existing key, state and view code is the only read outside the docs |
| **Total** | **27/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- Which menu context lists the `print` command is not stated in the phase plan, and the TX-25 task records the answer before that row lands.
- The seven AUTO-DECISIONs of the phase are the coordinator's, taken while the operator slept (Q058), and are revisable.
- PD-1 to PD-13 are the coordinator's plan decisions and are revisable.
<!-- /ANCHOR:questions -->

---
