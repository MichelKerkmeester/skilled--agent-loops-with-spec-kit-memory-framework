---
title: "Feature Specification: Phase 2: menu-and-failure-draft"
description: "A waiting question is reached only by cycling Alt+N, the command menu matches one run of letters and never initials, and a failed run offers no quick way to ask its bot what went wrong. This phase lists each waiting item in the command menu, adds initials matching with every matched letter drawn bold, and adds one key that turns a failed run into an unsent chat draft."
trigger_phrases:
  - "menu and failure draft"
  - "phase 2 menu and failure draft"
  - "waiting items in the command menu"
  - "command menu initials matching"
  - "failed run chat draft"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: menu-and-failure-draft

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
| **Phase** | 2 of 4 |
| **Predecessor** | 001-working-run-state |
| **Successor** | 003-focus-and-health-page |
| **Handoff Criteria** | The crate suite and clippy pass, `write-frames.sh` exits 0 with no `still failing:` line, the playbook package validates, and `validate.sh --strict` on this folder prints `RESULT: PASSED` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the Tellurion picks: six terminal UI and UX improvements for the bots screen specification. It carries picks 3 and 6 of that list.

**Scope Boundary**: The `bots-tui` crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui` (called C below), its design frames and goldens, and the playbook leaves that quote the command menu's list, its match highlighting, the footer key row or the help rows. The runtime, the `bots` CLI, every JSON payload and `runtime/lib/ui-window.ts` stay as they are.

**Dependencies**:
- The open inbox items and their attention order, as `waiting_items` in `C/src/state/attention.rs` already gives them.
- The reason fields a failed run already carries: `reason` and `detail` on an Activity row, `exitReason` and `exitClass` on a status row's last run.

**Deliverables**:
- A command menu that lists each waiting item and matches initials, with every matched letter drawn bold
- One key, `a`, that turns a failed run into an unsent chat draft to its bot
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A question waiting on the operator is reached only by cycling `Alt+N` from the oldest, because the command menu lists verbs, bots, filters, print and keys but no inbox item. The menu matches one contiguous run of letters, so typing `nw` finds nothing for `Alt+N next waiting`, and the bold it draws marks one span. A failed run shows its reason on the Activity tab, but asking its bot what went wrong means switching to Chat, choosing the bot and typing the run id by hand.

### Purpose
From the command menu an operator reaches any waiting question and any key by its initials, and from a failed run one key leaves an unsent question about that run in the bot's chat composer.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run from the repository root at the start of this phase, before any code change, with `C` standing for the crate path.

```text
$ rg -n '^    (Verb\(Verb\)|Key\(&.static str\)|Bot|Filter|Print),$' C/src/state/palette.rs
50:    Verb(Verb),
52:    Key(&'static str),
54:    Bot,
56:    Filter,
58:    Print,
(exit 0)
$ rg -n -B2 'action: Action::NextNeedsYou' C/src/keys
C/src/keys/chat.rs-527-        key: KeyMatch::Exact(Key::Alt('n')),
C/src/keys/chat.rs-528-        when: &[],
C/src/keys/chat.rs:529:        action: Action::NextNeedsYou,
--
C/src/keys/overlay.rs-336-        key: KeyMatch::Exact(Key::Alt('n')),
C/src/keys/overlay.rs-337-        when: &[],
C/src/keys/overlay.rs:338:        action: Action::NextNeedsYou,
--
C/src/keys/shell.rs-535-        key: KeyMatch::Exact(Key::Alt('n')),
C/src/keys/shell.rs-536-        when: &[],
C/src/keys/shell.rs:537:        action: Action::NextNeedsYou,
--
C/src/keys/shell.rs-562-        key: KeyMatch::Exact(Key::Alt('n')),
C/src/keys/shell.rs-563-        when: &[],
C/src/keys/shell.rs:564:        action: Action::NextNeedsYou,
(exit 0)
$ rg -n 'fn match_span|Some\(\(at, at \+ needle.len\(\)\)\)' C/src/components/palette_panel.rs
178:fn match_span(name: &[char], needle: &str) -> Option<(usize, usize)> {
194:    Some((at, at + needle.len()))
(exit 0)
$ rg -n 'partition|filter\(\|entry\| entry_inside_word' C/src/state/palette.rs
181:        .partition(|entry| entry_at_word_start(entry, &needle));
187:                .filter(|entry| entry_inside_word(entry, &needle)),
(exit 0)
$ rg -n "Key::Char\('a'\)" C/src/keys
(exit 1)
```

Lines 50 to 58 are every command the menu can list, none of them an inbox item. The four `NextNeedsYou` rows are all bound to `Alt+N`, the only way to a waiting item from another tab. Lines 178 and 194 show the matcher returns one span of `needle.len()` letters. Lines 181 and 187 are the menu's two ranking tiers, word start then inside a word, with no third. The last search shows the `a` key is bound nowhere, so it is free on every screen. The crate suite at the start commit `cd94e5bc204` printed 16 `test result: ok` lines, the library line `633 passed`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- List one `answer` entry per waiting item in the command menu, its detail `<bot shown name>: <question>` through `printable`, in `waiting_items` order, after the menu's commands and before its keys
- Land a chosen `answer` entry where `Alt+N` would: the Inbox tab, that item's row and its prompt, with nothing sent
- Match a needle against the first letters of a name's words in order when no contiguous run matches, rank those hits after every substring hit, and draw every matched letter in the menu's bold
- Bind `a ask` on every tab outside typing, while a failed run of a chat bot is in reach, to open the Chat tab on that bot with the draft `Run <run id> failed: <reason>. What went wrong?`, set aside a draft already there the way `Ctrl+S` does, and send nothing until Enter
- Update the tests, the regenerated frames and goldens, and every playbook leaf whose quote the change makes wrong

### Added on the operator's "leave nothing open" (2026-12-08)

These three items were added after the review gate returned APPROVED with one suggestion. They widen the write scope to the files the last table rows name.

- Arm Enter on an `answer` entry only when the needle starts a word of its bot's shown name. A word of its question that starts with the needle lists the entry among the inside-a-word matches, so typing `ref` ranks and arms `r refresh` above an answer whose question reads `refresh the docs?`, with a test for that case
- Add the `a ask` key, the `answer` menu entries and initials matching to every skill document that lists keys or describes the command menu: `USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` and the crate README's key table
- Find and remove what makes three tests fail under load: `cli::tests::pf_06_refresh_timeout_still_reads_the_inbox`, `pty_smoke` `dl_03_a_piped_stdout_gets_no_bracket` and `pty_smoke` `tx_06_a_line_queued_during_a_held_send_goes_out_after_it`. A real race is fixed in the code, a wall-clock wait that could wait on a condition waits on it, and no bound is raised without a stated reason

### Out of Scope
- Any change to the `bots` CLI, the runtime, a JSON payload or `runtime/lib/ui-window.ts` - every field this phase reads is already on the screen, and another phase owns the window file
- Arming a row for Enter on an initials hit - the menu arms a row only on a word-start match so a near match never runs a command, and an initials hit ranks below a near match
- Matching initials inside a command's detail - the bold is drawn on the name alone, so a detail hit could not show why it matched
- `USER-GUIDE.md` and `skilled-bot-status/references/terminal-screen.md` key lists - out of scope when the phase was planned; the operator's addition above brought them in

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `C/src/state/palette.rs` | Modify | The `Answer` command and its entries, the initials matcher and the third ranking tier |
| `C/src/components/palette_panel.rs` | Modify | The matcher returns every matched position and the entry line bolds each one |
| `C/src/update/shell.rs` | Modify | Choosing an `answer` entry lands on its item |
| `C/src/update/lists.rs` | Modify | The landing `Alt+N` does, split out so the menu lands on a named item |
| `C/src/keys/mod.rs`, `C/src/keys/shell.rs` | Modify | The `AskFailed` action, the `FailedRun` condition and the `a ask` rows |
| `C/src/state/attention.rs`, `C/src/state/context.rs`, `C/src/state/mod.rs` | Modify | The failed run in reach and its draft, and the condition the key rows read |
| `C/src/update/chat.rs`, `C/src/update/mod.rs` | Modify | The draft lands in the composer under the set-aside rule |
| `C/src/update/attention_tests.rs`, `C/tests/render_keys.rs` | Modify | Tests for each behavior beside the existing ones |
| `C/design/mockups.md`, `C/tests/golden/*.txt` | Modify | Regenerated where a fixture's footer, help or menu now draws differently |
| `C/src/state/README.md`, `C/src/update/README.md` | Modify | Name the new exports and tests in the module tables |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` leaves | Modify | Only the leaves whose quote the change makes wrong |
| `C/src/state/palette.rs`, `C/src/update/attention_tests.rs`, `C/tests/render_keys.rs` | Modify | Added: an `answer` entry starts a word only on its bot's name, the `ref` test, the empty-question edge and the ranking test's fixture |
| `C/src/lib.rs`, `C/tests/pty_smoke.rs` | Modify | Added: the stale-draft sweep runs on its own thread, and the two cases that read a file another process writes wait for it |
| `C/src/cli/mod.rs`, `C/tests/fixtures/bots` | Modify | Added: the refresh fallback case keeps the suite's read deadline and the fixture holds the refresh until that deadline kills it |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md`, `C/README.md` | Modify | Added: the `a ask` key, the `answer` entries and initials matching |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | With waiting items, `palette_listed` holds one entry per item named `answer` with the detail `<bot shown name>: <question>` passed through `printable`, in `waiting_items` order, after every command entry and before the first key entry; with none it holds no `answer` entry |
| REQ-002 | Choosing an `answer` entry closes the menu, selects the Inbox tab and that item's row, opens its prompt as `Alt+N` does, and returns no `Effect::Answer` |
| REQ-003 | A needle that matches no contiguous run in a name but matches the first letters of the name's words in order lists the entry after every substring hit, and a contiguous hit always ranks above an initials hit |
| REQ-004 | The menu draws every letter the needle matched in its bold style: each initial for an initials hit, the one run for a contiguous hit |
| REQ-005 | On a selected failed Activity row, or on another tab whose shown bot's last run failed, `a` opens the Chat tab on that bot with the draft `Run <run id> failed: <reason>. What went wrong?` in the composer in typing mode, where `<reason>` is the run's reason with its detail in parentheses when it carries one, and returns no effect that sends |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | A non-empty draft is never overwritten: with nothing set aside it moves to the stash as `Ctrl+S` would and a notice says so; with a stash already held the composer is left as it was and a notice says so |
| REQ-007 | The footer, the help panel and the command menu list `a ask` only while a failed run of a chat bot is in reach, and `a` does nothing where none is |
| REQ-008 | The crate suite and clippy pass, and `bash C/design/write-frames.sh` exits 0 with no `still failing:` line |
| REQ-009 | No playbook leaf quotes a command menu list, a match highlight, a footer key row or a help row that the change makes wrong, and the playbook package validates |
| REQ-010 | An `answer` entry arms Enter only when the needle starts a word of its bot's shown name; with the question `refresh the docs?` waiting, typing `ref` lists `r refresh` first and armed, the answer still listed below it, and Enter refreshes and opens no prompt |
| REQ-011 | `USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` and the crate README each describe the `a ask` key, the `answer` entries and initials matching as the code behaves |
| REQ-012 | Each of the three load flakes has a named cause and a fix at that cause, and the crate suite passes three runs in a row |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: With two items waiting, the menu opened on the Chat tab lists `answer` twice, oldest question first, and choosing the second leaves the Inbox tab with that item's prompt open and no answer effect.
- **SC-002**: Typing `nw` in the menu lists `Alt+N next waiting` and draws its `n` and `w` bold, and a name that holds `nw` in a run ranks above it.
- **SC-003**: On a failed Activity row, `a` leaves the Chat tab on that bot with `Run <run id> failed: <reason>. What went wrong?` in the composer and no send effect, and `cargo test --release --locked` reports every suite `ok`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The failed run's reason fields on an Activity row and a status row's last run | A payload missing them leaves a draft with less in it | The draft drops a missing reason or run id and keeps its question, and a test covers the bare case |
| Risk | A new conditional footer row changes the frames of every fixture that selects a failed run | Med | `write-frames.sh` and the golden rewrite show each changed line, and each one is read before the task is ticked |
| Risk | An initials hit armed for Enter could run a command the operator did not mean | Low | An initials hit never arms a row; an arrow arms it, as for every near match |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The initials check walks each entry name's words once per keystroke, the same order of cost as the substring checks it follows.
- **NFR-P02**: No new read: the waiting items, the failed runs and their reasons come from reads the screen already polls.

### Security
- **NFR-S01**: Every payload string the menu entries and the draft carry goes through `printable`, so a control character or a direction override in a question or a reason never reaches the terminal or the composer.
- **NFR-S02**: Nothing sends without an Enter: choosing an `answer` entry and pressing `a` each return no effect that writes.

### Reliability
- **NFR-R01**: A draft already in the composer is never lost: it is set aside or left in place.
- **NFR-R02**: The crate suite stays green, with only the tests this phase adds or rewrites changing.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no waiting item lists no `answer` entry; an empty needle lists every entry in table order and bolds nothing; a failed run with no reason drafts `Run <run id> failed. What went wrong?`.
- Maximum input: a long question is cut at the menu's width like every other detail; a needle longer than a name's word count matches no initials.
- Failure path: a bot that is not a chat bot, or a tab with no failed run in reach, leaves `a` unbound; a composer holding both a draft and a stash is left as it was, with a notice.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | About ten Rust files in one crate, near 200 lines of code and 250 of tests |
| Risk | 6/25 | Drawing and one local draft; no payload, command or state file changes, and nothing sends |
| Research | 5/20 | The menu's ranking, the `Alt+N` landing and the stash rule read from the crate |
| **Total** | **21/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should an initials hit arm a row for Enter? Decision for this phase: no, it ranks below a near match and arms nothing, as every near match does.
- On the Activity tab, does a bot whose last run failed but whose selected row did not fail offer `a`? Decision: no, on the Activity tab the selected row decides, so the draft never names a run the row does not show; the other tabs read the shown bot's last run.
- None block this phase.
<!-- /ANCHOR:questions -->

---
