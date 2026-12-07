---
title: "Feature Specification: Phase 7: composer-extras"
description: "Plans the three composer-extras rows of the terminal UX build, TX-06, TX-15 and TX-28, each with a test named after it, so a line can be queued during a send, the draft can open in an external editor and an at sign opens a file list."
trigger_phrases:
  - "composer extras"
  - "phase 7 composer extras"
  - "queue a line during a send"
  - "at sign file list"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 7: composer-extras

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete (2026-12-04) |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 7 of 10 |
| **Predecessor** | `006-history-and-search` |
| **Successor** | `008-screen-captures` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, the crate gate passes through `suite-lock.sh`, the playbook still validates with 58 scenarios and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the 020 terminal UX build, a phase parent with ten children, seven of them themed.

**Scope Boundary**: The three composer-extras rows of the 016.006 research, TX-06, TX-15 and TX-28, so a line can be queued during a send, the draft can open in an external editor and an at sign opens a file list. All three change keys, so this child waits for `001-key-map-delta` to be approved.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- `001-key-map-delta/design/key-map.md` reading `| **Approved** | Met |` on its last line, because TX-06, TX-15 and TX-28 change keys (D2).
- 019.003 closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case this child waits only for 019.002's approval record, its `Approved rows:` line (PD-15).
- `006-history-and-search` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1), so 002 to 005 have merged by then too.

**Deliverables**:
- `.skilled/crates/bots-tui/src/external_editor.rs`, the lifted external-editor module of TX-15, and the crate source files the three rows land in: `keys.rs`, `state.rs`, `data.rs`, `view/panes.rs`, `terminal.rs` and `lib.rs`.
- `.skilled/crates/bots-tui/tests/chat.rs` and `tests/pty_smoke.rs`, the two crate tests that hold the `tx_06_`, `tx_15_` and `tx_28_` rows.
- `.skilled/crates/bots-tui/README.md`, whose licence section names the lifted file and whose key table gains the queue, editor and file-list keys.
- `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, which names the lifted source path.
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` and `USER-GUIDE.md`, the two guides that list the composer keys.
- `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows that bring the terminal app closer to Claude Code, its review ended `Final verdict: PASS`, and none is built. This child's three rows are the composer extras. `Enter` while a send is out returns nothing, so a second line waits in the composer and cannot go out until the first send returns. `Ctrl+G` is unbound, so a long draft can only be edited in the one-line composer. An `@` is inserted as plain text, so naming a file in the draft means typing its path from memory.

### Purpose
Build the three composer-extras rows so a line can be queued during a send, the draft can open in an external editor and an at sign opens a file list.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `P=specs/system-skilled-bots/003-openbot-parity-build`, `N=$P/020-terminal-ux-build`, `CR=.skilled/crates/bots-tui`, `TP=.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `F=$N/007-composer-extras` and `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.

```text
$ rg -c 'fn tx_(06|15|28)_' $CR/tests
(exit 1)
$ rg -n 'EnableBracketedPaste' $CR/src/terminal.rs
80:                crossterm::execute!(std::io::stdout(), crossterm::event::EnableBracketedPaste)
```

No `tx_` test exists at `31e19203852`, so every row's check fails today, and the terminal guard enables bracketed paste on entry, so a paste already reaches the composer as one event.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- TX-06: `Enter` during a send holds the draft as one queued line to the same bot and conversation, drawn dim under the working line, and the screen sends it when the operator's own send returns, while `Up` keeps only its approved meaning.
- TX-15: `Ctrl+G` while typing writes the draft to a temporary file, suspends the screen the way `Ctrl+Z` does, runs `VISUAL` or else `EDITOR` on it, reads the file back as the draft and deletes it, and with neither variable set the status row says so.
- TX-28: An `@` at a word start opens a file list that narrows as the operator types, and `Enter` inserts the chosen relative path as text in the draft, with no file content read and nothing attached.

### Rows

| Row | Opportunity | Value | Cost | Key map |
|-----|-------------|-------|------|---------|
| TX-06 | Queue a line during a send | High | M | changes: Enter in chat typing while a send is out |
| TX-15 | External editor | Medium | M | changes: Ctrl+G in chat typing |
| TX-28 | At-sign file list | Low | M | changes: @ at a word start in chat typing and the file list keys |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds only its three rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context above. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | Lift TX-15 as an adapted port (PD-2, PD-14): `codex-rs/tui/src/external_editor.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/codex-rs/tui/src/external_editor.rs`, lands as `$CR/src/external_editor.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. It uses only `std`, `crossterm`, `ratatui` and `libc`, and each import outside those is replaced in-crate: `tokio::process::Command` by `std::process::Command`, `tempfile::Builder` by a file made with `std::fs::OpenOptions` `create_new` and mode `0o600` under `std::env::temp_dir()`, `shlex::split` by an in-crate split of the editor command on whitespace that keeps single-quoted and double-quoted parts whole, `which::which` by the PATH lookup `std::process::Command` already does, `color_eyre`'s `Report` and `Result` by `std::io::Error` and `std::io::Result`, `thiserror::Error` by a hand-written error enum with `std::fmt::Display` and `std::error::Error`, and the three `codex_protocol::permissions` types by nothing, because the sandbox-policy code they serve is not ported. In the tests `pretty_assertions` becomes `assert_eq!`, `serial_test` a static `std::sync::Mutex` that each test setting an environment variable holds, `tempfile::tempdir` a directory under `std::env::temp_dir()` named with the process id and removed at the test's end, and `#[tokio::test]` becomes `#[test]`. |
| D9 | File list per PD-9: the list comes from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, with every path that has a component starting with `.` left out and sorted. Every path is read, and the list shows at most 200 matches of the typed text, so a file past the first 200 paths is found by typing its name (Q132, amended from a cap on the listing). Outside a git repository the screen walks that directory and leaves out dot entries. The screen reads no file content. `git ls-files` runs under PD-19: once each time the at-sign list opens, never per key, with stdin closed and a two-second limit, and on the limit or a non-zero exit the list is empty, shows `no files` and the screen stays up. Outside a git repository the screen walks the start directory and runs no `git`. The walk stops four levels deep (PD-19), with no entry cap since Q132, and runs under the same two-second limit as `git ls-files`, a walk past it giving an empty list that shows `no files`. The `tx_28_` test runs in a temporary directory it makes itself. |
| D10 | A queued line is sent as typed and no key edits it. |
| D11 | TX-15's temporary file is named `bots-ui-draft-<pid>-<n>.md`, made owner-only with mode `0o600`, and deleted on every return path once the editor exits, a non-zero exit and a read error included. On start the screen deletes each `bots-ui-draft-<pid>-*` file in `std::env::temp_dir()` whose pid is not a live process (`libc::kill(pid, 0)` fails with `ESRCH`), so a crash leaves no draft past the next start (PD-14). Its test: `ct tx_15_` covers a file of mode `600` while the editor runs, no file after an editor that exits 1, and a planted `bots-ui-draft-<dead pid>-0.md` gone after start. |

### Out of Scope
- Any row the other six 020 children own - each of the 28 rows lands in exactly one child.
- Any key the approved delta does not list for these rows - D2 binds only those keys.
- Any new dependency in `Cargo.toml` - D6 bars it.
- Any file content read or attachment by the file list - PD-9 reads no file content and attaches nothing.
- Any change that lets a bot start, queue, schedule or answer another bot - D7 bars it.
- A frame fixture change that no row requires - a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/external_editor.rs` | Create | The lifted external-editor module of TX-15, with its Apache-2.0 header and attribution lines (D8) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The queue key of TX-06, the editor key of TX-15 and the at sign and file list keys of TX-28 |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The queued line, the editor handoff and the file list state the three rows read |
| `.skilled/crates/bots-tui/src/data.rs` | Modify | The queued line's send to the same bot and conversation (TX-06) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The dim queued line under the working line (TX-06) and the file list (TX-28) |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | The screen suspend and resume around the editor (TX-15) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `external_editor` and runs its stale-draft sweep at start (TX-15, D11) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_06_` and `tx_28_` tests |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_15_` test of the editor round trip |
| `.skilled/crates/bots-tui/README.md` | Modify | The licence section names the lifted file (TX-15) and the key table gains the queue, editor and file-list keys |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | Names `codex-rs/tui/src/external_editor.rs` as the lifted source path with the pinned Codex commit (TX-15, PD-14) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the footer lines gain the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The key table and the typing steps gain the file list keys (TX-28) |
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
| REQ-001 | TX-06 | `Enter` during a send holds the draft as one queued line to the same bot and conversation, drawn dim under the working line, and the screen sends it when the operator's own send returns. `Up` keeps only its approved meaning, and the queued line is sent as typed with no key editing it (D10). | `ct tx_06_` prints at least `1`, with the row's check: with the fake CLI holding a send open, `Enter` on a second draft draws it dim and sends nothing, and the fake CLI reads it on stdin only after the first send exits. It fails today, because no `tx_06_` test exists |
| REQ-002 | TX-15 | `Ctrl+G` while typing writes the draft to a temporary file, suspends the screen the way `Ctrl+Z` does, runs `VISUAL` or else `EDITOR` on it, reads the file back as the draft and deletes it, and with neither variable set the status row says so. | `ct tx_15_` prints at least `1`, with the row's check: with `EDITOR` set to a script that appends a line, `Ctrl+G` returns to the screen with that line in the draft and leaves no temporary file, and the test shows the draft file has mode 600 while the editor runs, no file is left after an editor that exits 1, and a planted `bots-ui-draft-<dead pid>-0.md` is gone after start (D11). It fails today, because no `tx_15_` test exists |
| REQ-003 | TX-28 | An `@` at a word start opens a file list that narrows as the operator types, and `Enter` inserts the chosen relative path as text in the draft. The screen reads no file content and attaches nothing (D9). | `ct tx_28_` prints at least `1`, with the row's check: an `@` at a word start opens a file list, typing narrows it, and `Enter` inserts the highlighted relative path as draft text with no attachment, and the test runs in a temporary directory it makes itself and shows `no files` when `git ls-files` exits non-zero (D9, PD-19). It fails today, because no `tx_28_` test exists |
| REQ-004 | All | The child opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line, because all three rows change keys (D2). | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-005 | TX-15 | The lifted file keeps its Apache-2.0 notice and `THIRD_PARTY_NOTICES.md` names its source path (D8), and the `$TP` entry also names the pinned commit and points at the Apache-2.0 text in the 008-vault section. | `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1` |
| REQ-006 | All | The crate gate passes: `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, with every full `cargo test` through `suite-lock.sh`. | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-007 | All | The manual testing playbook still validates with no violation. Amended under Q130: the scenarios lane raises the count, so the check reads `PASS` and `violations=0` and no fixed count (ADR-005). | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0` |
| REQ-008 | All | One medium-effort review of the child's diff records a pass and no open fail. Amended under Q127: no more Fable reviews, so a `fable` or an `opus` row at medium effort counts (ADR-005). | `rg -c '\| (fable\|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-009 | All | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
| REQ-010 | TX-15 | `Cargo.toml` dependencies are unchanged: the adapted port adds no dependency (PD-14). | `git diff <Base> -- $CR/Cargo.toml` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `tx_06_`, `tx_15_` and `tx_28_` tests each pass, so every row has a named test.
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
| Dependency | `001-key-map-delta/design/key-map.md` reading `\| **Approved \| Met \|` | The three key-changing rows cannot build, because D2 binds only the keys the approved delta lists | The child waits at T000, and the approval is the operator's through AskUserQuestion |
| Dependency | 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause (PD-15) | The child cannot start, because 019.003 and 020 both write the bots-tui crate | T000 runs the PD-15 checks: the whole-unit check, or the approval record with escape A or escape B |
| Dependency | `006-history-and-search` merged | The child cannot start, because the crate order runs 020.002 to 020.007 in number order (PD-1) | T000 checks that `rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md` prints nothing |
| Risk | A Vibe worker invents a key or a flag | High | The briefs name the exact REQ text, D2 binds only the approved keys and the row tests hold each behaviour |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml` diffs `.skilled/crates/bots-tui/design/mockups.md` against `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `design/chat-mockups.md` against `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`, so both copies change in one commit (PD-11) |
| Risk | 019.003 holds a shared file | Med | The whole-unit wait of PD-15, and one crate worker slot inside this child |
| Risk | Fable usage runs out | Med | D5: the review stops and is reported. No Opus stand-in |
| Risk | A Codex lift pulls in a crate Cargo.toml lacks | High | The adapted port of D8 replaces each import with std, crossterm, ratatui or libc, and REQ-010 checks Cargo.toml is unchanged (PD-14) |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: no row sets a timing target, and the file list of TX-28 shows at most 200 matches (PD-9 as Q132 reads it).
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No row makes a network call, and the file list of TX-28 reads no file content (PD-9).
- **NFR-S02**: No file carries a credential or a token, and the editor of TX-15 runs only the `VISUAL` or `EDITOR` the operator already set.

### Reliability
- **NFR-R01**: The terminal guard restores the terminal on every exit, including the suspend and resume TX-15 wraps around the editor.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: TX-06 with an empty draft queues nothing, and TX-28 with no `@` at a word start opens no file list.
- Maximum input: TX-28 shows at most 200 matches of a listing it reads whole (Q132), and TX-15 reads back a draft of any length the editor wrote.
- Failure path: TX-15 with neither `VISUAL` nor `EDITOR` set leaves the draft as it was and the status row says so.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | Fourteen files across the crate, one lifted module and two test files, plus the two guides and the child's own docs |
| Risk | 9/25 | Three key-changing rows behind the operator's approval, one lifted file with its notice and a screen suspend around an external process |
| Research | 4/20 | The 016.006 research holds the row facts, and the crate's existing key, state and terminal code is the only read outside the docs |
| **Total** | **27/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- TX-28's Target names `@`, typing and `Enter` and no key that closes the file list without inserting. `001-key-map-delta/design/key-map.md` is where that key is decided, and this child binds only what it lists (D2).
- The seven AUTO-DECISIONs of the phase are the coordinator's, taken while the operator slept (Q058), and are revisable.
- PD-1 to PD-13 are the coordinator's plan decisions and are revisable.
<!-- /ANCHOR:questions -->

---

