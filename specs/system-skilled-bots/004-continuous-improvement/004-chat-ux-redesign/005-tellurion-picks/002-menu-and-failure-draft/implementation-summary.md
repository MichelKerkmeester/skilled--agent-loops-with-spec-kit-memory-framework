---
title: "Implementation Summary: Phase 2: menu-and-failure-draft"
description: "The bots screen's command menu now lists every waiting question and matches a name's first letters, and one key turns a failed run into an unsent question to its bot. The close-out also fixed the menu arming an answer from a word of its question and removed three tests' failures under load."
trigger_phrases:
  - "menu and failure draft implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/002-menu-and-failure-draft"
    last_updated_at: "2026-12-08T12:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Fixed the review gate's suggestion, the docs and three load flakes, and closed the phase"
    next_safe_action: "Start 003-focus-and-health-page"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-menu-and-failure-draft"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-menu-and-failure-draft |
| **Completed** | 2026-12-08 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The command menu now lists each question that waits on you as an `answer` entry, and choosing one lands where `Alt+N` would without sending anything. Typing `nw` in the menu now finds `Alt+N next waiting` by its first letters, and every letter the filter matched draws bold. On a failed run of a chat bot, `a` opens the Chat tab with `Run <run id> failed: <reason>. What went wrong?` waiting in the composer.

### Phase 2: menu-and-failure-draft

You no longer have to cycle `Alt+N` from the oldest question to reach the one you want: open the menu, type part of the bot's name, and press `Enter`. The menu ranks a word-start match first, a match inside a word second and a first-letters match last, and it arms `Enter` only on a word-start match, so a loose guess never runs a command. For an `answer` entry only the bot's name counts as a word start. A word of the question still lists the entry, below a key the same letters name, so typing `ref` refreshes rather than opening a prompt whose question reads `refresh the docs?`.

When a run fails, `a` asks its bot what went wrong in one key. On the Activity tab the selected failed row decides which run, and on the other tabs the shown bot's last run does. A draft you were writing is set aside as `Ctrl+S` sets one aside, and when one is set aside already the composer is left alone and the status bar says why. Nothing sends until you press `Enter`.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs` | Modified | `Command::Answer`, the `answer` entries, `initials_at` and the third ranking tier; an `answer` entry starts a word only on its bot's name |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | Modified | The matcher returns every matched position and the entry line bolds each one |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs`, `src/update/lists.rs` | Modified | Choosing an `answer` entry runs the landing `Alt+N` does, split out as `open_waiting` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs`, `src/keys/shell.rs` | Modified | `Action::AskFailed`, `When::FailedRun` and the two `a ask` rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs`, `src/state/context.rs`, `src/state/mod.rs` | Modified | `failed_draft`, its line and the condition the key rows read |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs`, `src/update/mod.rs` | Modified | `draft_failed_run` puts the line in the composer under the set-aside rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs`, `tests/render_keys.rs` | Modified | The listing, landing, ranking, draft, set-aside and key-reach tests, the `ref` test and the empty-question edge |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/README.md`, `src/update/README.md` | Modified | The module tables name the new export and tests |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`, its packet copy and `tests/golden/*.txt` | Modified | Regenerated where a fixture draws `a ask` or `answer` rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | Modified | The stale-draft sweep runs on its own thread instead of before the first frame |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` | Modified | Two cases wait for a file another process writes instead of reading it at one instant |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs`, `tests/fixtures/bots` | Modified | The refresh fallback case keeps the suite's read deadline, and the fixture holds the refresh until that deadline kills it |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md`, `runtime/bots-tui/README.md` | Modified | The `a` key, the `answer` entries and first-letters matching |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The baseline suite ran green first (library `633 passed`). The build added the menu entries and their landing, the initials matcher with its bold and ranking, then the failure draft with its key, each with a test beside it, then regenerated the frames and goldens, searched the playbook and ran the suite and clippy. The review gate returned APPROVED at 93/100 with one P2 suggestion. The operator then said "leave nothing open" (2026-12-08), which added three items, recorded in `spec.md` section 3 and as REQ-010 to REQ-012.

**The review suggestion.** `entry_at_word_start` read every word of an `answer` entry's detail, the question included. With the question `refresh the docs?` waiting, typing `ref` ranked the answer above the `r refresh` key, because answers stand earlier in the table, and armed `Enter` on it, so `Enter` opened a prompt instead of refreshing. The fix in `src/state/palette.rs` at line 298 reads an answer's detail only up to its first `: `, the bot's shown name. The question still matches inside a word, so the answer stays listed as a near match that only an arrow arms. A new test, `a_question_word_never_arms_its_answer` in `src/update/attention_tests.rs` at line 783, failed against the old matcher with `left: Some(Answer(ItemId("i1")))` and `right: Some(Key("r refresh"))` and passes now. One ranking test, `tests/render_keys.rs` line 4978, had built its word-start row from a question word, so its row now comes from a bot named `nwdesk`.

**The three load flakes.**

1. `dl_03_a_piped_stdout_gets_no_bracket` drew no first frame within 10 seconds. Sampling a stalled screen during two `pty_smoke` copies run at once put 690 of 696 samples inside `sweep_stale_drafts`, in `readdir` over the user's temp folder, which held 466,440 entries and took about 15 seconds to list. Every screen ran that sweep before its first frame, so a start under load waited on the list. This was a real cost in the code, not in the test: `src/lib.rs` now runs the sweep on a named thread, since nothing waits on it and it removes only drafts of screens that are gone. `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file`, which checked the stale draft gone at one instant after start-up, now waits for the file to go. Before the fix, two copies at once failed 18 and then 1 of 37 cases, `dl_03` in each. After it, two copies and then three copies each passed 37 of 37.
2. `tx_06_a_line_queued_during_a_held_send_goes_out_after_it` counted the fake CLI's `starts.log` lines right after the screen drew `queued`. The screen draws its queue key once it starts the send, before the Node shim has logged its own start, so a slow shim counted no send. The case now waits for the first start line before it types the second line. Under load it also hit the same start-up sweep stall, at `pty_smoke.rs:484`, which the fix above removes.
3. `pf_06_refresh_timeout_still_reads_the_inbox` gave the whole case a 1-second read deadline because the fixture's merged refresh slept a fixed 2 seconds, so the deadline had to sit under that sleep. The plain inbox read the fallback runs is the one read that must answer, and it got the same 1 second, which a loaded bash fixture can miss. The fixture now holds the merged refresh until the read deadline kills its process group, so no fixture sleep caps the bound. The case keeps `test_program`'s 10-second deadline, the one every answering read in the suite already gets, and the expected line reads that deadline from the program. This one bound is wider for a stated reason, and the case now takes about 10 seconds.

**The docs.** `USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` and the crate README's key table now name the `a` key with its reach and its set-aside rule, the `answer` entries with their order and landing, the three ranking tiers with `nw` as the example, and the rule that an answer starts a word only on its bot's name. Each sentence was checked against `failed_draft`, `draft_failed_run`, `palette_listed` and `palette_armed`.

Deviation from the plan: the planned files are as listed in `plan.md` section 3, and the operator's additions widened the write scope to the files the added rows of `spec.md` section 3 name. No playbook leaf needed a change: the search found three menu or key quotes, and none of them is made wrong. The screen is a terminal UI, so there is no browser test; the frame tests, the regenerated frames and the pseudo-terminal suite stand in for it. Next: 003-focus-and-health-page.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| An `answer` entry starts a word only on its bot's name, and its question still matches inside a word | A question is free text whose words can open with any command's letters, so a word in it must never outrank or arm a key the operator is typing. Keeping the inside-a-word match leaves every question reachable from the menu with one arrow press. |
| An initials hit ranks last and arms nothing | A first-letters guess is looser than letters typed in a run, so it waits for an arrow as every near match does. |
| `a` reads the selected row on the Activity tab and the shown bot's last run elsewhere | The line must never name a run the screen does not show. |
| The sweep moved to a thread rather than to a smaller folder | It is the one start-up step that grows with a folder other programs fill, and nothing the screen does needs its result. A dedicated drafts folder would have moved every draft path for the same gain. |
| The refresh fallback case keeps the 10-second deadline | The bound now only has to cover the one read that must answer, and 10 seconds is the deadline every other answering read in the suite runs under. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Review gate (post-execution) | APPROVED, advisory score 93/100, no P0 or P1; the one P2 suggestion is fixed as described above |
| `cargo test --release --locked --manifest-path C/Cargo.toml`, three runs in a row on the final code | PASS: each run printed 16 `test result: ok` lines, library `640 passed; 0 failed`, `pty_smoke` `37 passed`, `render_keys` `129 passed`, and no `FAILED` or `panicked` line; each exited 0 |
| `cargo clippy --release --locked --manifest-path C/Cargo.toml --all-targets -- -D warnings` | PASS: exit 0, no warning or error line |
| `cargo fmt --check` | PASS: exit 0 |
| `bash C/design/write-frames.sh` | PASS: exit 0, no `still failing:` line, and both mockups.md copies byte-identical to the copies taken before the run |
| Two and three `pty_smoke` copies run at once, after the sweep fix | PASS: every copy printed `test result: ok. 37 passed; 0 failed`; before the fix two copies failed 18 and 1 cases |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS: `scenarios=165 ... violations=0 warnings=0`, exit 0 |
| `acceptance-criteria.md` | 12 criteria, 12 Met, none waived or superseded; tasks.md checklist P0 12/12, P1 13/13, P2 1/1 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The temp folder stays large.** The user's temp folder held 466,440 entries, among them 109,043 `bots-tui-it-*` and 93,855 `bots-tui-*` folders that earlier runs of this crate's tests left behind (`tests/common/fixture.rs` and `src/cli/mod.rs` `test_dir` create them and do not remove them). The screen no longer waits on it, but the sweep still lists it on every start and the crate's integration tests still leave such folders. Clearing old `bots-tui-*` folders from `$TMPDIR` while no test runs takes the cost away.
2. **Two sibling timing checks remain.** `read_past_timeout_is_killed` asserts under 1.9 seconds and `pf_06_refresh_timeout_fails_every_surface` under 2.9 seconds against 1-second deadlines. Neither failed in any run here, and both test how long a kill takes, so their bounds are the claim under test; a slow machine can still trip them.
3. **An initials hit never runs on Enter alone.** Typing `nw` lists `Alt+N next waiting` but arms nothing, so it needs `Down` before `Enter`.
<!-- /ANCHOR:limitations -->
