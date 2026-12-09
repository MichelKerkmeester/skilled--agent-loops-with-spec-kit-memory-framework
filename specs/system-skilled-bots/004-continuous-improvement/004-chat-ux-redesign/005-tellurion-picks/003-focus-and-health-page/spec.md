---
title: "Feature Specification: Phase 3: focus-and-health-page"
description: "The bots screen marks runs seen and rings its bell whether or not anyone is at the terminal, and the fix commands, holders and launchd state the status read carries are shown nowhere. This phase turns terminal focus reports on so seen marks wait for the operator and notices wait for their absence, adds a health page built from the status read, and makes the crate's tests remove the temp folders they create."
trigger_phrases:
  - "focus and health page"
  - "phase 3 focus and health page"
  - "terminal focus seen marks"
  - "bots screen health page"
  - "bots-tui temp folder cleanup"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: focus-and-health-page

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 4 |
| **Predecessor** | 002-menu-and-failure-draft |
| **Successor** | 004-terminal-agnostic-launch |
| **Handoff Criteria** | The crate suite passes twice, clippy and `cargo fmt --check` pass, `write-frames.sh` exits 0 with no `still failing:` line, the playbook package validates, the `$TMPDIR/bots-tui-*` count does not grow over a suite run, and `validate.sh --strict` on this folder prints `RESULT: PASSED` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the Tellurion picks: six terminal UI and UX improvements for the bots screen specification. It carries picks 4 and 5 of that list.

**Scope Boundary**: The `bots-tui` crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui` (called C below), its design frames and goldens, the four skill documents that list the screen's keys or pages, and the playbook leaves the change makes wrong plus two new ones. The `bots` CLI, the runtime and every JSON payload producer stay as they are.

**Dependencies**:
- crossterm 0.29's focus-change command and its `FocusGained` and `FocusLost` events.
- The fields the status payload already carries on each bot row, as `runtime/lib/status.ts` builds them, and its `listeners` list.

**Deliverables**:
- Focus-aware seen marks and notices, with today's behavior kept exactly on a terminal that never reports focus
- A health page, opened by `Alt+S` or its command-menu entry, built from the status read
- Crate tests that remove every `bots-tui-*` and `bots-tui-it-*` folder they create
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The screen never turns terminal focus reports on, so it marks the shown bot's last run seen and rings the bell or posts a desktop notice whether or not the operator is looking: a run that lands while the operator is in another window reads as seen, and a notice fires while they watch the screen. The status read carries a fix command, a holder, the path state, reinstall reasons and launchd presence for each bot, but the screen parses none of them, so the operator has to leave for `bots status` to learn what a bot needs. Separately, the crate's tests create a `bots-tui-*` or `bots-tui-it-*` folder under `$TMPDIR` per case and never remove it, so every suite run adds about 175 folders to a temp folder that already holds over 200,000.

### Purpose
The screen marks a run seen only when the operator could have seen it, notifies only when they are away, and shows on one page what each bot needs, using only data it already reads; and a suite run leaves the temp folder as it found it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run from the repository root at the start of this phase, before any code change, with `C` standing for the crate path and `T` for `cargo test --release --locked` in `C`.

```text
$ rg -n -i 'focus(change|gained|lost)' C/src
(exit 1)
$ rg -n 'pub (fix|reinstall|path_state|previous_path|held_by|installed|launchd|flags):' C/src/model.rs
(exit 1)
$ rg -n '"(fix|reinstall|pathState|previousPath|heldBy|installed|launchd|flags)"' C/tests/fixtures/payloads/status.json | wc -l
      32
$ rg -n 'fn note_seen|fn ring\(' C/src
C/src/app.rs:610:    fn ring(&mut self, text: &str) {
C/src/state/attention.rs:241:pub fn note_seen(state: &mut State) {
$ rg -n "Key::Alt\('s'\)" C/src/keys
(exit 1)
$ find "$TMPDIR" -maxdepth 1 -name 'bots-tui-*' | wc -l
  204788
$ T 2>&1 | grep -E '^test result' | head -1; find "$TMPDIR" -maxdepth 1 -name 'bots-tui-*' | wc -l
test result: ok. 640 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.15s
  204963
```

The first search shows no focus event is read or enabled anywhere. The second shows `StatusRow` declares none of the eight fields, while the fixture carries them 32 times. `note_seen` and `ring` are the two places the seen mark and the notice are decided, and `Alt+S` is bound nowhere, so it is free. One baseline suite run at the start commit `cd94e5bc204` printed 16 `test result: ok` lines, the library line `640 passed`, and grew the `bots-tui-*` count from 204,788 to 204,963, 175 folders.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Turn crossterm's focus-change reports on with the other terminal modes, and off on every way out the same way mouse capture is undone: a quit, a panic, a stop, the editor and a failed start
- Track the terminal's focus as unknown until the first report, then focused or unfocused, and apply seen marks only while it is focused or unknown and notices only while it is unfocused or unknown, so a terminal that never reports keeps today's behavior exactly
- Parse `flags`, `pathState`, `previousPath`, `installed`, `launchd[]`, `reinstall`, `fix` and `heldBy` on a status row as optional fields
- Add a health page, opened by `Alt+S` and its command-menu entry, docked like the help panel, with one block per bot that has something to say, one line per down listener and a calm line otherwise, every payload string through `printable`, closed by Esc
- Make every place in `C/src` and `C/tests` that makes a `bots-tui-*` or `bots-tui-it-*` folder remove it when its test ends
- Update the tests, the regenerated frames and goldens, the four skill documents that list keys or pages, the playbook leaves the change makes wrong, and add one playbook scenario each for the health page and for focus

### Additions on "leave nothing open" (2026-12-08)

Added after the review gate approved the phase, on the operator's instruction "leave nothing open".

- Make `case_dir` in `C/tests/pty_smoke.rs` return a drop guard shaped like `Scratch` in `C/tests/chat.rs`, so its callers and the hand-rolled `suspend`, `silent` and `launcher` cases remove their `bots-tui-pty-*` folder on a panic as well as a pass
- Wrap the 114-column `//!` line in `C/src/layout/palette.rs` at 100 columns
- Stop the production chat send in `C/src/cli/write.rs` stranding its `bots-ui-chat-*.err` stderr file when the screen quits mid-send, keeping the file as the capture the progress line and the notice read, with a test that fails on the leak
- Make the health page read a bot's state word as calm by the same set the bots column uses, `ok`, `held`, `never-run`, `completed` and the empty word, from one shared definition in `C/src/model.rs`, so a bot that has never run gets no block and a fresh world reads `Nothing needs a look.`; a bot with a detail still gets its block whatever its word. A live run of BOT-190 drew `pb-ask · never-run` on the page that should read calm
- Correct BOT-190's turn 3 in `P/terminal-screen/health-page.md` to quote the line `bots run` really prints when a run parks, and read the whole leaf against the fixed code

### Out of Scope
- Any change to the `bots` CLI, the runtime or a JSON payload producer - every field the page reads is already in the payload
- The header's `listener down` flag - it stays as it is; the page adds the per-listener lines beside it
- Running the fix command - the page shows it as text to copy, because a repair the operator did not type is a write the screen must not make
- Deleting the folders already in `$TMPDIR` - the orchestrator clears them
- Binding `Alt+S` while a chat draft is being typed - it binds where `Alt+T theme` and `a ask` bind, the main and inbox contexts

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `C/src/terminal.rs`, `C/src/lib.rs` | Modify | The focus-change mode, on with the other modes and off on every way out |
| `C/src/event.rs`, `C/src/state/messages.rs` | Modify | The two focus events become one message |
| `C/src/state/mod.rs`, `C/src/state/attention.rs`, `C/src/update/mod.rs`, `C/src/app.rs` | Modify | The focus state, the seen rule and the notice rule |
| `C/src/model.rs` | Modify | The eight optional status row fields and the launchd job; the shared fixture stays as it is, because it already carries a held bot and a job not loaded, and tests build their own rows for the rest |
| `C/src/state/health.rs`, `C/src/components/health_page.rs` | Create | The health page's rows and its drawing |
| `C/src/keys/mod.rs`, `C/src/keys/shell.rs`, `C/src/keys/health.rs`, `C/src/state/context.rs`, `C/src/update/shell.rs`, `C/src/layout/palette.rs`, `C/src/screens/*.rs`, `C/src/update/chat.rs` | Modify and Create | The `Alt+S` key, the page's own context and keys, its place in the main pane and the guards that treat it as an open panel |
| `C/src/cli/mod.rs`, `C/tests/common/fixture.rs` and their callers | Modify | The temp folder guards |
| `C/tests/pty_smoke.rs` | Modify | The `CaseDir` guard `case_dir` returns, used by its callers and the `suspend`, `silent` and `launcher` cases |
| `C/src/cli/write.rs`, `C/src/cli/mod.rs` | Modify | The chat send's stderr file loses its name once both handles hold it, with the test that fails on the leak |
| `C/src/model.rs`, `C/src/state/health.rs`, `C/src/components/sidebar.rs` | Modify | `calm_state_word`, the one set of calm state words the page and the bots column read, with the test that fails on a `never-run` block |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/health-page.md`, its root entry | Modify | BOT-190's quoted park line, its calm wording and a triage step |
| `C/tests/render_keys.rs`, `C/src/keys/tests.rs` | Modify | Tests beside the existing ones |
| `C/design/mockups.md`, `C/design/chat-mockups.md`, `C/tests/golden/*.txt` | Modify | Regenerated where a frame now draws differently |
| `C/README.md`, `C/src/*/README.md` | Modify | The key table and the module tables |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` | Modify | The `Alt+S` key, the health page and the focus rule |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify and Create | Leaves the change makes wrong, and one new scenario each for the health page and focus |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The production guard turns focus-change reports on after mouse capture and before colour-scheme reports, and turns them off before mouse capture on a quit, a panic, a stop, the editor and a failed start, and on again after a return; a guard installed without them never names the mode |
| REQ-002 | `FocusGained` and `FocusLost` reach the reducer as one message that sets the focus state to focused or unfocused; the focus state is unknown until the first one |
| REQ-003 | While the terminal is unfocused the shown bot's new last run stays unseen; when focus returns and the bot is still shown, that run is marked seen; while focused or unknown the mark lands as today |
| REQ-004 | The bell and the desktop notice fire only while the terminal is unfocused or unknown; while focused the same news posts nothing and is not posted later |
| REQ-005 | A status row parses `flags`, `pathState`, `previousPath`, `installed`, `launchd[]`, `reinstall`, `fix` and `heldBy` when present, and a row without any of them parses with each one empty |
| REQ-006 | `Alt+S` on the main and inbox contexts and its `Alt+S health` command-menu entry open the health page; Esc, `Alt+S` and `Ctrl+C` close it; the arrows and Page keys scroll it |
| REQ-007 | The page lists, for each bot whose state word is not `ok` (narrowed to the calm set by REQ-016) or that carries a detail, a block with its shown name and state word, its other flags, a missing, unreadable or moved path, its reinstall reasons, its fix command as text, who holds it and each launchd job not loaded; one line per down listener; and the line `Nothing needs a look.` when it lists neither |
| REQ-008 | Every payload string the page draws passes through `printable` |
| REQ-009 | Every place in `C/src` and `C/tests` that makes a `bots-tui-*` or `bots-tui-it-*` folder removes it when its test ends, and the `$TMPDIR/bots-tui-*` count does not grow over one full suite run |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-010 | The crate suite passes twice, clippy with `-D warnings` and `cargo fmt --check` exit 0, and `bash C/design/write-frames.sh` exits 0 with no `still failing:` line |
| REQ-011 | `USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` and the crate README describe `Alt+S`, the health page and the focus rule as the code behaves |
| REQ-012 | No playbook leaf quotes a key list, menu list or count the change makes wrong, one new scenario covers the health page and one covers focus, and the playbook package validates |
| REQ-013 | `case_dir` in `C/tests/pty_smoke.rs` returns a guard that removes its `bots-tui-pty-*` folder when the case ends, whether it passes or panics, and the `suspend`, `silent` and `launcher` cases make their folder through it instead of removing it only on a pass |
| REQ-014 | No `//!` line in `C/src/layout/palette.rs` is wider than 100 columns |
| REQ-015 | A chat send's stderr file has no name in `$TMPDIR` while the send runs or after it ends, so a screen that quits or dies mid-send leaves no `bots-ui-chat-*.err` file, and the send still reads its steps and the CLI's line from that file |
| REQ-016 | The health page and the bots column read a state word as calm from one shared definition, `ok`, `held`, `never-run`, `completed` and the empty word; a bot with a calm word and no detail gets no block, so a fresh world of bots that never ran reads `Nothing needs a look.`, and a bot with a detail gets its block whatever its word |
| REQ-017 | BOT-190 quotes the line `bots run` prints when a run parks as the CLI code writes it, with placeholders for the ids, and every other line of the leaf matches the fixed code |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: With focus lost, a status read that brings the shown bot a new failed run leaves it unseen and rings once; a focus gain then marks it seen; the same sequence on a focused terminal marks it seen and rings nothing; with no focus report it marks and rings as today.
- **SC-002**: Against the fixture status payload, `Alt+S` draws one block for each bot with something to say and no block for `nightly-report`, and a payload of `ok` bots with every listener up draws `Nothing needs a look.`
- **SC-003**: `find "$TMPDIR" -maxdepth 1 -name 'bots-tui-*' | wc -l` prints the same number or less after a full `cargo test --release --locked` as before it.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | A terminal or multiplexer that never sends focus reports, such as tmux without `focus-events on` | The screen never learns focus | Unknown keeps today's seen and notice behavior exactly, and a test holds that |
| Risk | A temp folder guard dropped while a test still uses the folder, for example one made inside a helper that returns without it | High | Every helper that makes a folder hands its guard back to the test, and the suite runs twice green |
| Risk | The focus state goes stale while the editor or a stop holds the terminal, because reports are off then | Low | The state is kept across the leave: the operator was at the terminal to open the editor or type `fg`, so focused is the true state on return |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The page's rows are built from the status read already in memory when it draws, with no new read.
- **NFR-P02**: A focus report costs one state change; it starts no read and no write.

### Security
- **NFR-S01**: Every payload string the page draws, a path, a label, a reason, a fix command or a holder, goes through `printable`, so a control character or direction override never reaches the terminal.
- **NFR-S02**: The page runs nothing: the fix command is drawn as text, and no key on the page writes.

### Reliability
- **NFR-R01**: A terminal that never reports focus behaves exactly as before, seen marks and notices alike.
- **NFR-R02**: Every mode the guard turns on is off again on every way out, focus reports included.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: an older payload with none of the new fields parses and the page lists only bots whose state word is not calm (REQ-016); no status read yet draws `No status read has landed yet.` rather than the calm line.
- Maximum input: a page taller than the main pane scrolls with the arrows and Page keys as help does; a long path or command wraps inside the panel.
- Failure path: a status read that failed after an earlier one draws the earlier read with a line saying the newest read failed; a focus report that arrives with no status read changes only the focus state.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | About twenty Rust files in one crate, near 450 lines of code and 400 of tests, plus four documents and three playbook leaves |
| Risk | 8/25 | One new terminal mode on every way out, and a test-only cleanup across many call sites; no payload, command or state file changes |
| Research | 6/20 | crossterm's focus events, tmux's `focus-events` option and the help panel's docking pattern |
| **Total** | **28/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Which bots get a block? Decision: every bot whose state word is not `ok`, and every bot with a detail line, so a held bot names its holder and a `never-run` bot shows its state word. Amended on "leave nothing open" (REQ-016): the calm words are the bots column's set, so a `never-run`, `held` or `completed` bot with no detail gets no block, and a held bot with its holder still does.
- Is the focus state kept across the editor and a stop, when reports are off? Decision: yes, kept; the operator was at the terminal to leave and is at it to return.
- None block this phase.
<!-- /ANCHOR:questions -->

---
