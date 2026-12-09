---
title: "Implementation Plan: Phase 2: menu-and-failure-draft"
description: "List each waiting item in the bots screen's command menu, add an initials fallback to its matcher with every matched letter drawn bold, and bind one key that turns a failed run into an unsent chat draft, all in the bots-tui crate from data the screen already reads."
trigger_phrases:
  - "menu and failure draft plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: menu-and-failure-draft

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021, the `bots-tui` crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui` (C below) |
| **Framework** | ratatui for the lines and spans each component returns, and the crate's own key table and reducer |
| **Storage** | None: the inbox, activity and status reads already held in `State` |
| **Testing** | `cargo test` unit tests beside the code, the integration tests under `C/tests` and `C/design/write-frames.sh` |

### Overview
The menu's state module gains an `answer` command per waiting item, an initials matcher and a third ranking tier, and the menu panel draws every matched letter bold. The key table gains an `a ask` row on the main and inbox contexts, held by a new condition that is true while a failed run of a chat bot is in reach, and the reducer lands its draft in the chat composer under the stash's set-aside rule. Reducer and render tests prove each behavior and its edge, and the regenerated frames prove the footer and help rows.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented: `spec.md` sections 2 and 3, with the measured lines quoted
- [x] Success criteria measurable: `spec.md` section 5 and one acceptance row per requirement
- [x] Dependencies identified: `waiting_items` in `C/src/state/attention.rs`, the `reason` and `detail` fields of `ActivityRow` and the `exit_reason` and `exit_class` fields of `StatusLastRun` in `C/src/model.rs`

### Definition of Done
- [ ] All acceptance criteria met: every row of `acceptance-criteria.md` reads Met
- [ ] `cargo test --release --locked --manifest-path C/Cargo.toml 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines, and clippy with `-D warnings` exits 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
State question, reducer action, component draw. The crate splits what the screen knows (`src/state/`), what a key does (`src/keys/`, `src/update/`) and how it draws (`src/components/`), and this phase keeps that split.

### Key Components
- **`C/src/state/palette.rs`**: `Command::Answer(ItemId)` names the item an entry lands on, because no existing command carries an item. `palette_listed` adds the entries after the commands and before the keys, and ranks word start, then inside a word, then initials. `initials_at` returns the matched positions so the ranking and the bold read one matcher.
- **`C/src/components/palette_panel.rs`**: the matcher returns every matched position, a contiguous run first and the initials second, and `entry_line` draws each position in the menu's bold.
- **`C/src/update/lists.rs`**: `open_waiting` is the landing `open_waiting_after` already does, split out so the menu lands on a named item instead of a copy of that landing.
- **`C/src/state/attention.rs`**: `failed_draft` answers which failed run is in reach and the draft that names it. The key condition and the reducer both read it, so the footer offers the key exactly when the key acts.
- **`C/src/keys/mod.rs`**, **`C/src/keys/shell.rs`**: `Action::AskFailed`, `When::FailedRun` and two `a ask` rows, on the main and inbox contexts, so the key reaches every tab outside typing.
- **`C/src/update/chat.rs`**: `draft_failed_run` chooses the bot, opens the Chat tab, and puts the draft in the composer, setting a draft already there aside as `Ctrl+S` does.

### Files Touched
The key components above, and the files that carry their wiring, their tests and their frames:

- **`C/src/update/shell.rs`**: `PaletteRun` runs `Command::Answer`.
- **`C/src/update/mod.rs`**: routes `Action::AskFailed` to `draft_failed_run`.
- **`C/src/state/context.rs`**: `cond_with` fills `failed_run` from `failed_draft`.
- **`C/src/state/mod.rs`**: re-exports `failed_draft` beside `failed_runs`.
- **`C/src/update/attention_tests.rs`** and **`C/tests/render_keys.rs`**: the menu, landing, ranking, draft, set-aside and key-reach tests.
- **`C/src/state/README.md`** and **`C/src/update/README.md`**: the module tables name the new export and tests.
- **`C/design/mockups.md`**, its packet copy and **`C/tests/golden/*.txt`**: regenerated where a fixture now draws `a ask`.

### Data Flow
The inbox read lands in `State.inbox`; `waiting_items` orders its open items oldest first, and `palette_listed` turns each into an `answer` entry named with `bot_name`. Choosing one calls `open_waiting` with its id, which selects the Inbox tab and row and opens the prompt. The activity and status reads land in `State.activity` and `State.status`; `failed_draft` reads the selected failed Activity row, or on another tab the shown bot's failed last run, and builds the draft. `cond_with` turns its presence into the `failed_run` fact the `a ask` rows hold on, and the reducer writes the draft into `chat_view.draft`.

### The set-aside rule
`Ctrl+S` moves a draft into the empty stash, brings the stash back into an empty composer, and swaps the two when both hold text. The failure draft follows the first case: a draft in the composer with an empty stash goes to the stash and a notice says `Ctrl+S` brings it back. With both full, a swap would push the stash's text out of reach, so the composer is left as it was and a notice says why. A composer already holding exactly the failure draft is left alone, so a second press stashes nothing.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `palette_listed` in `palette.rs` | Producer of the menu's entries and their order, read by the panel, the reducer and the menu layout | update | `rg -n 'palette_listed' C/src C/tests` lists every reader, and the existing render_keys menu tests stay green |
| `Command` in `palette.rs` | The command an entry runs, matched in `update/shell.rs` and compared in `tests/render_keys.rs` | update: gains `Answer(ItemId)` and is no longer `Copy` | `cargo build` and the render_keys tests |
| `match_span` in `palette_panel.rs` | The bold the menu draws | update: returns every matched position | The bold-letters test |
| `open_waiting_after` in `update/lists.rs` | The landing `Alt+N` does | unchanged behavior, now built on `open_waiting` | The existing `alt_n` tests stay green |
| The key table and `Cond` | Decide which keys bind and which labels the footer, help and menu draw | update: one action, one condition, two rows | The key-reach test and the frame regeneration |
| The design frames, the goldens and the manual-testing playbook | Quote the footer, help rows and menu lists | update where a quote changes | `write-frames.sh`, the golden rewrite and the search in `tasks.md` T013 |

Same-class producers: `rg -n 'fn match_span|entry_at_word_start|entry_inside_word' C/src` lists every matcher. Consumers of the changed symbols: `rg -n 'Command::|palette_listed|open_waiting_after' C/src C/tests`.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

Setup captures the crate suite's baseline and the measured lines in `spec.md`. Implementation adds the menu entries and their landing, the initials matcher with its bold and ranking, then the failure draft with its key, each with a test beside it. Verification runs `write-frames.sh` and the golden rewrite, reads each changed frame, searches the playbook and runs the crate suite and clippy.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The bold positions in `palette_panel.rs`; the menu entries, their landing, the failure draft, the set-aside rule and the key's reach as reducer tests in `update/attention_tests.rs`, each with its happy path and one edge case | `cargo test --release --locked --lib` |
| Integration | The initials ranking through the real key table in `tests/render_keys.rs`, and every frame and golden test that draws a footer, a help panel or a menu | `cargo test --release --locked` and `bash C/design/write-frames.sh` |
| Manual | The playbook leaves that quote the menu list, its highlight, the footer row or the help rows | The `rg` search in `tasks.md` T013 |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The inbox, activity and status reads already parsed into `State` | Internal | Green: `waiting_items`, `ActivityRow.reason` and `StatusLastRun.exit_reason` exist in `C/src` | No entry or draft could be built |
| `cargo` with the crate's locked dependencies | External | Green: the baseline suite ran with library `633 passed` | No verification |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the menu lists or lands on a wrong item, an initials hit runs a command, the `a` key overwrites a draft or sends, or a frame test cannot be brought green.
- **Procedure**: reverse-apply this phase's own patch to the crate files listed in section 3 and the regenerated frame documents. A plain `git restore` on those paths would also drop the uncommitted work of the phase before this one, which shares several of them. No payload, state file or command changed, so nothing else needs undoing.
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
| Setup | None | Implementation, because the baseline is the comparison for every later run |
| Implementation | Setup | Verification |
| Verification | Implementation | Closing the phase and the handoff to 003-focus-and-health-page |
<!-- /ANCHOR:phase-deps -->

---
