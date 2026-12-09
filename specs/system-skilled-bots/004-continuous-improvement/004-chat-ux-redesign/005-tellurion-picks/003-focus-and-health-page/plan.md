---
title: "Implementation Plan: Phase 3: focus-and-health-page"
description: "Turn terminal focus reports on in the bots screen's guard and let the focus state gate seen marks and notices, add a health page docked like the help panel and built from the status read, and give the crate's test temp folders guards that remove them, all in the bots-tui crate from data the screen already reads."
trigger_phrases:
  - "focus and health page plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: focus-and-health-page

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021, the `bots-tui` crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui` (C below) |
| **Framework** | crossterm 0.29 for the focus-change mode and its events, ratatui for the page's lines, and the crate's own key table and reducer |
| **Storage** | None: the status read already held in `State` |
| **Testing** | `cargo test` unit tests beside the code, the integration tests under `C/tests` and `C/design/write-frames.sh` |

### Overview
The terminal guard gains one mode, focus-change reports, turned on and off by a flag the way mouse capture is, and the event source turns its two events into one message that sets a three-state focus field. The seen mark and the notice each read that field at the one place they are decided. The status row gains eight optional fields, a new state module turns them into the health page's rows, and a new component draws those rows docked like the help panel, opened by `Alt+S` and closed by Esc. The crate's two temp folder helpers return guards that remove the folder on drop, and each caller keeps its guard for the life of the test.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented: `spec.md` sections 2 and 3, with the measured lines quoted
- [x] Success criteria measurable: `spec.md` section 5 and one acceptance row per requirement
- [x] Dependencies identified: crossterm 0.29's `EnableFocusChange` and `Event::FocusGained`, the status payload's bot row fields in `runtime/lib/status.ts`, and the help panel's docking in `C/src/layout/palette.rs`

### Definition of Done
- [ ] All acceptance criteria met: every row of `acceptance-criteria.md` reads Met
- [ ] `cargo test --release --locked --manifest-path C/Cargo.toml 2>&1 | grep -E '^test result|FAILED|panicked'` prints only `ok` lines on two runs, and clippy with `-D warnings` and `cargo fmt --check` exit 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
State question, reducer action, component draw. The crate splits what the screen knows (`src/state/`), what a key or event does (`src/keys/`, `src/update/`, `src/event.rs`) and how it draws (`src/components/`, `src/screens/`), and this phase keeps that split. The terminal guard in `src/terminal.rs` owns every mode the screen sets on the terminal.

### Key Components
- **`C/src/terminal.rs`**: `Mode::FocusChange` and a `FOCUS` flag beside `MOUSE` and `SCHEME`. `install_reporting` takes the flag, so the production start turns the reports on while every existing test that installs a guard without it keeps its exact mode log. `leave_all` and `enter_all` read the flag, so every way out that undoes mouse capture undoes focus reports too.
- **`C/src/state/mod.rs`**: `Focus` with `Unknown`, `Focused` and `Unfocused`, and `State.focus` starting at `Unknown`. Three states, not a bool, because a terminal that never reports must keep today's behavior, which a two-state field would have to guess.
- **`C/src/state/attention.rs`**: `note_seen` returns early while unfocused. It runs after every reduced message, so the first message after a focus gain, the gain itself, marks the shown run seen.
- **`C/src/app.rs`**: `ring` returns early while focused. `ring_on_new` still records each item and run as named, so news that landed while focused is never posted later.
- **`C/src/model.rs`**: eight optional fields on `StatusRow` and a `LaunchdJob` with `label`, `presence` and `state`. The job's `runs` and `lastExitCode` can be a number or the word `unknown`, and the page reads neither, so neither is parsed.
- **`C/src/state/health.rs`**: `health_rows` turns the status read into the page's rows: a block per bot in the column's attention order, a line per down listener, and a calm, waiting or stale line. Every payload string goes through `printable` here, once.
- **`C/src/components/health_page.rs`**: draws those rows under the panel rule, wrapped to the panel's width, paged by the page's own scroll.
- **`C/src/keys/health.rs`**: the page's own context, `Context::Health`, with scroll, close, redraw, suspend and exit rows; `C/src/keys/shell.rs` gains the two `Alt+S health` opener rows, which the command menu lists because it lists the main and inbox keys.
- **Temp folder guards**: `test_dir` in `C/src/cli/mod.rs` returns a `TestDir` that derefs to its path and removes the folder on drop; `Fixture` in `C/tests/common/fixture.rs` carries a guard field, so a test can still move `program` out of it.

### Files Touched
The key components above, and the files that carry their wiring, their tests and their frames:

- **`C/src/lib.rs`**: the production start installs the guard with focus reports on.
- **`C/src/event.rs`** and **`C/src/state/messages.rs`**: `Msg::Focus { focused }` from the two crossterm events.
- **`C/src/update/mod.rs`**: reduces `Msg::Focus`, routes `Action::OpenHealth` and `Close`, and keeps the wheel and clicks off the page's rows.
- **`C/src/state/context.rs`**: the page's context stack.
- **`C/src/update/shell.rs`**: opens the page, scrolls whichever of help or the page is open, and closes it.
- **`C/src/layout/palette.rs`**: the page's rectangle and its share of the main pane.
- **`C/src/screens/mod.rs`**, **`body.rs`**, **`activity.rs`**, **`inbox.rs`**, **`routines.rs`** and **`C/src/update/chat.rs`**: count the open page as an open panel where help counts.
- **`C/src/keys/mod.rs`**, **`C/src/keys/tests.rs`** and **`C/tests/render_keys.rs`**: the new context, action and rows, and the tests that walk every row.
- **`C/README.md`** and the module READMEs, **`C/design/*.md`** and **`C/tests/golden/*.txt`**: the key table, the module tables and the regenerated frames.

### Data Flow
crossterm reads `ESC [ I` or `ESC [ O` from the terminal once the guard has written `ESC [ ? 1004 h`, and the event source sends `Msg::Focus`. The reducer sets `State.focus`; `update` then calls `note_seen`, which skips its mark while unfocused, and the loop's `ring_on_new` calls `ring`, which skips its write while focused. The status read lands in `State.status`; `health_rows` reads its bot rows through `bots_by_attention` and its `listeners`, and the page draws the rows while `State.health` is open.

### The focus rule

| Focus | Seen mark | Bell and notice |
|-------|-----------|-----------------|
| Unknown, before any report | lands as today | fires as today |
| Focused | lands | does not fire, and is not fired later |
| Unfocused | waits for a focus gain | fires |

Inside tmux, reports arrive only with `set -g focus-events on`; without it the state stays unknown, which is today's behavior.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `Guard` and `leave_all` / `enter_all` in `terminal.rs` | Every terminal mode on and off, on every way out | update: one more flagged mode | The focus guard test and the existing mode-log tests unchanged |
| `note_seen` in `attention.rs` | The one place a run becomes seen | update: skipped while unfocused | The seen-mark tests and the existing `note_seen_baselines_then_clears_the_shown_bot` |
| `ring` in `app.rs` | The one place a bell or notice is written | update: skipped while focused | The focus bell test and the existing bell tests |
| `StatusRow` in `model.rs` | The status row every screen reads | update: eight optional fields | The two parse tests and every existing status test |
| `test_dir` and `fixture` | Every unit and integration test's temp folder | update: return a guard | Two full suite runs and the temp folder count |
| The design frames, the goldens and the manual-testing playbook | Quote the footer, help rows and menu lists | update where a quote changes | `write-frames.sh`, the golden rewrite and the search in `tasks.md` |

Same-class producers: `rg -n 'temp_dir\(\)' C/src C/tests` lists every temp folder the crate's tests make. Consumers of the changed symbols: `rg -n 'test_dir\(|fixture\(|note_seen|fn ring|StatusRow \{' C/src C/tests`.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

Setup captures the crate suite's baseline, the temp folder count and the measured lines in `spec.md`. Implementation adds the focus mode and state with the seen and notice rules, then the status fields and the health page with its keys, then the temp folder guards, each with a test beside it. Verification runs the suite twice with the temp folder count around it, clippy, fmt and `write-frames.sh`, reads each changed frame, updates the four documents and the playbook, and validates the packet.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The guard's mode log with focus reports, the event mapping, the focus state with the seen rule, the bell rule through the loop, the two parse cases and the page's rows, each with its happy path and one edge case | `cargo test --release --locked --lib` |
| Integration | The `Alt+S` key and menu entry through the real key table, the page's close and scroll keys, and every frame and golden test that draws a footer, a help panel or a menu | `cargo test --release --locked` and `bash C/design/write-frames.sh` |
| Manual | One playbook scenario for the health page and one for focus, run against the real binary in a terminal | The two new leaves under `manual-testing-playbook/terminal-screen/` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| crossterm 0.29 focus-change command and events | External | Green: `EnableFocusChange` and `Event::FocusGained` exist in the locked version | No focus state could be read |
| The status payload's bot row fields | Internal | Green: `runtime/lib/status.ts` builds all eight, and the fixture carries them | The page would have only state words |
| `cargo` with the crate's locked dependencies | External | Green: the baseline suite ran with library `640 passed` | No verification |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a mode left on after the screen exits, a run marked seen while the terminal is unfocused, a notice while focused, a page that draws unescaped payload text, or a test that fails because its folder was removed under it.
- **Procedure**: reverse-apply this phase's own patch to the crate files and documents listed in section 3. A plain `git restore` on those paths would also drop the uncommitted work of the earlier phases, which shares several of them. No payload, state file or command changed, so nothing else needs undoing.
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
| Setup | None | Implementation, because the baseline and the folder count are the comparison for every later run |
| Implementation | Setup | Verification |
| Verification | Implementation | Closing the phase and the handoff to 004-terminal-agnostic-launch |
<!-- /ANCHOR:phase-deps -->

---
