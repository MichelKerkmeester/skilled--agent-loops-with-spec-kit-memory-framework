---
title: "Acceptance Criteria: Phase 3: focus-and-health-page"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "focus and health page acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/003-focus-and-health-page"
    last_updated_at: "2026-12-08T13:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Set every criterion Met with observed evidence"
    next_safe_action: "Run the review gate, then start 004-terminal-agnostic-launch"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-focus-and-health-page"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 3: focus-and-health-page

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `003-focus-and-health-page`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-08
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a recording guard installed with focus reports, When it is dropped, panics, stops, lends the terminal and fails a later mode, Then focus reports go on after mouse capture and before the scheme reports, go off before mouse capture on each way out and on again after a return, and a guard without them never names the mode | `cargo test --release --locked --manifest-path C/Cargo.toml --lib terminal` passes the focus guard test. Observed 2026-12-08: `test result: ok. 23 passed; 0 failed` with `terminal::tests::focus_reports_are_off_on_every_way_out_and_back_on_after ... ok`, which checks the reports on after mouse and before the scheme, off before mouse on exit, a lent terminal, a panic and a drop, on again after a return, a refused focus mode and `install_following` never naming the mode | Met | - |
| AC-002 | REQ-002 | Given crossterm's `FocusGained` and `FocusLost`, When they are mapped and reduced, Then each becomes `Msg::Focus` with the matching flag and sets the state to focused or unfocused, and a fresh state reads unknown | `cargo test --release --locked --manifest-path C/Cargo.toml --lib focus` passes the mapping and state tests. Observed 2026-12-08: `test result: ok. 6 passed; 0 failed` with `event::tests::focus_reports_map_to_the_focus_message`, `event::tests::focus_a_report_inside_a_held_answer_passes_and_the_answer_is_still_dropped` and the two reducer tests that start from a default state, whose focus is `Unknown` | Met | - |
| AC-003 | REQ-003 | Given the shown bot and a status read that brings it a new last run, When the terminal is unfocused, Then the run stays unseen, and a focus gain with the bot still shown marks it seen; focused and unknown mark it at once | `cargo test --release --locked --manifest-path C/Cargo.toml --lib focus` passes the seen-mark tests. Observed 2026-12-08: `update::attention_tests::focus_a_run_that_lands_unfocused_stays_unseen_until_focus_returns ... ok`, which also returns the focus with another bot shown and keeps the run unseen, and `update::attention_tests::focus_unknown_and_focused_mark_the_shown_run_at_once ... ok` | Met | - |
| AC-004 | REQ-004 | Given `--bell` and a new waiting question, When the loop handles the read focused, unfocused and with no report, Then it posts nothing focused and posts as today unfocused and unknown, and a focus loss after a focused read posts nothing late | `cargo test --release --locked --manifest-path C/Cargo.toml --test end_to_end focus` passes the focus bell test. The test stands in `tests/end_to_end.rs` beside `ui_10`, the bell test that counts what the loop posts over the fake CLI, so the planned `--lib app` cell was corrected to this command. Observed 2026-12-08: `test result: ok. 1 passed; 0 failed` with `focus_the_bell_waits_for_the_terminal_to_lose_focus ... ok`: 0 bells focused, still 0 after a focus loss, 1 bell for a new item while unfocused and 1 with no report | Met | - |
| AC-005 | REQ-005 | Given the fixture status payload and an older row with none of the eight fields, When each is parsed, Then the fixture's `digest` row carries `heldBy`, `launchd` and `flags`, and the older row parses with every new field empty | `cargo test --release --locked --manifest-path C/Cargo.toml --lib model` passes both parse tests. Observed 2026-12-08: `test result: ok. 15 passed; 0 failed` with `model::tests::status_health_fields_parse ... ok`, which reads `digest`'s `flags` `["held"]`, its `heldBy` and its loaded `launchd` job and a row whose job counts are the word `unknown`, and `model::tests::status_row_without_health_fields_parses_empty ... ok` | Met | - |
| AC-006 | REQ-006 | Given the Activity tab, When `Alt+S` or the menu's `Alt+S health` entry is chosen, Then the health page opens; Esc, `Alt+S` and `Ctrl+C` close it; and the arrows and Page keys move its scroll | `cargo test --release --locked --manifest-path C/Cargo.toml --test render_keys health` passes the open, close and scroll tests. Observed 2026-12-08: `test result: ok. 3 passed; 0 failed` with `health_alt_s_opens_the_page_and_three_keys_close_it`, `health_the_menu_entry_opens_the_page` and `health_the_arrows_and_page_keys_scroll_a_long_page`, each `ok` | Met | - |
| AC-007 | REQ-007 | Given rows that hold each detail, When the page's rows are built, Then each bot with something to say gets its block with every detail line, an `ok` bot with no detail gets none, a down listener gets one line, and with nothing to say the page reads `Nothing needs a look.` | `cargo test --release --locked --manifest-path C/Cargo.toml --lib health` passes the block, listener and calm tests. Observed 2026-12-08: `test result: ok. 9 passed; 0 failed` with `state::health::tests::health_each_bot_with_something_to_say_gets_its_block`, `health_down_listeners_get_a_line_and_a_quiet_read_is_calm`, `health_no_read_a_failed_read_and_an_older_read_each_say_so`, `health_an_older_payload_names_only_its_state_words` and the two `components::health_page` draw tests, each `ok` | Met | - |
| AC-008 | REQ-008 | Given a path, a reason and a fix command holding an escape character, When the page's rows are built, Then each draws `?` in its place | `cargo test --release --locked --manifest-path C/Cargo.toml --lib health` passes the printable test. Observed 2026-12-08: `state::health::tests::health_payload_text_passes_through_printable ... ok`, which puts escape, bell and direction-override characters in a bot id, a state word, a path, a reason, a fix, a holder, a job label and a listener and finds `?` in each place and no control character on any row | Met | - |
| AC-009 | REQ-009 | Given the count of `$TMPDIR/bots-tui-*` before a full suite run, When the suite has run, Then the count is the same or lower, and no folder the run made remains | `find "$TMPDIR" -maxdepth 1 -name 'bots-tui-*' \| wc -l` before and after `cargo test --release --locked --manifest-path C/Cargo.toml`. Observed 2026-12-08: the baseline run took the count from 204,788 to 204,963, 175 more. After the guards, four full runs each read 205,553 before and 205,553 after, and `find -newer` on a marker touched before each run listed 0 `bots-tui-*` folders. No folder is kept on purpose: no test reads its folder after it ends | Met | - |
| AC-010 | REQ-010 | Given the finished change, When the gates run, Then two suite runs print only `ok` result lines, clippy and fmt exit 0, and `write-frames.sh` exits 0 with no `still failing:` line | The suite twice, `cargo clippy --release --locked --all-targets -- -D warnings`, `cargo fmt --check` and `bash C/design/write-frames.sh`. Observed 2026-12-08 on the final code: two runs each printed 16 `test result: ok` lines of 16, 1,300 passed in all, library `654 passed`, and exited 0; clippy exit 0; fmt exit 0; write-frames exit 0, no `still failing:` line and no `copied` line | Met | - |
| AC-011 | REQ-011 | Given the four skill documents, When each is searched, Then each names `Alt+S`, the health page and the focus rule, and each sentence matches the code | `rg -c 'Alt\+S'` and `rg -c 'focus'` over the four documents, then a read against the code. Observed 2026-12-08: `USER-GUIDE.md` 3 and 3, `skilled-bot-status/references/terminal-screen.md` 5 and 12, `feature-catalog/terminal-screen/terminal-screen.md` 2 and 3, the crate README 2 and 5; each sentence was read against `health_rows`, `health_page_rows`, `HEALTH_ROWS`, `note_seen`, `ring` and `install_reporting` | Met | - |
| AC-012 | REQ-012 | Given the playbook, When it is searched for quoted key lists, menu counts and help rows, Then none is made wrong, the two new scenarios exist, and the package validates | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS`. Observed 2026-12-08: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=167 categories=19 operator=161 routing_gold_excluded=6 violations=0 warnings=0`, exit 0, after BOT-190 and BOT-191 were added and BOT-065, BOT-070 and BOT-103 were corrected | Met | - |
| AC-013 | REQ-013 | Given a pty case whose folder comes from `case_dir`, When it panics after writing into the folder, Then the folder is gone once the case ends, and two full suite runs leave no new `bots-tui-pty-*` folder | A throwaway `#[should_panic]` case in `C/tests/pty_smoke.rs` wrote a marker into `case_dir("throwaway-panic")`, asserted it existed and panicked; `ls -d "$TMPDIR"/bots-tui-pty-throwaway-panic-*` after `cargo test --release --locked --manifest-path C/Cargo.toml --test pty_smoke throwaway`. Observed 2026-12-08: on the old `case_dir` the run printed `test result: ok. 1 passed` and `ls` listed `bots-tui-pty-throwaway-panic-57658`; on the guard the run printed `test result: ok. 1 passed` and `ls` matched nothing. The throwaway case was then deleted, and `grep -c throwaway` on the file prints 0. Both full runs read 577 `bots-tui-pty-*` entries before and after | Met | - |
| AC-014 | REQ-014 | Given the module doc of `C/src/layout/palette.rs`, When each `//!` line is measured in characters, Then none is wider than 100 | A character count of each `//!` line. Observed 2026-12-08: the one 114-column line is now three lines of 94, 95 and 15 columns, and `cargo fmt --check` exits 0 | Met | - |
| AC-015 | REQ-015 | Given a chat send whose child is still running, When a step reaches the caller, Then the send's stderr file has no name in `$TMPDIR`, every step still arrives, and a screen that quits mid-send leaves no `bots-ui-chat-*.err` file | `cargo test --release --locked --manifest-path C/Cargo.toml --lib a_send_in_flight` runs `cli::tests::a_send_in_flight_leaves_no_stderr_file_for_a_quit_to_strand`, and `ls "$TMPDIR" \| grep -c bots-ui-chat` is read around `cargo test --release --locked --manifest-path C/Cargo.toml --test chat quit_does_not_wait`. Observed 2026-12-08: on the old send the new test printed `test result: FAILED. 1 passed; 1 failed` with the file's path standing at each of the four steps, and `quit_does_not_wait_for_a_chat_send` took the count from 1,662 to 1,663; on the fix the `cli::` tests printed `test result: ok. 44 passed; 0 failed`, the quit test left the count at 1,663, and each of the two full runs read 1,662 before and 1,662 after | Met | - |
| AC-016 | REQ-016 | Given a status read whose bots are `never-run`, `completed`, `held` and `ok` with no detail, and a `held` bot with `heldBy`, When the page's rows are built, Then the first read draws only `Nothing needs a look.`, the second draws only the held bot's block with `held by <item id>`, and the bots column reads the same `calm_state_word` | `cargo test --release --locked --manifest-path C/Cargo.toml --lib health` runs `state::health::tests::health_the_calm_words_of_the_bots_column_leave_the_page_calm`, written before the fix. Observed 2026-12-08: on the old code it printed `test result: FAILED. 0 passed; 1 failed` with `left: [Bot { name: "fresh", state: "never-run" }, Gap, Bot { name: "done", state: "completed" }, Gap, Bot { name: "paused", state: "held" }]` against `right: [Note("Nothing needs a look.")]`; on the fix `test result: ok. 10 passed; 0 failed` with the new test `ok`, and `--lib sidebar` printed `test result: ok. 20 passed; 0 failed` with `a_status_word_of_its_own_takes_the_second_line ... ok`. `rg -n calm_state_word C/src` lists the definition in `model.rs` and its two readers in `state/health.rs` and `components/sidebar.rs`. `health_an_older_payload_names_only_its_state_words` now pins `launchd-failed` named and `never-run` not | Met | - |
| AC-017 | REQ-017 | Given `bots run` on a bot that parks a question, When BOT-190's turn 3 quotes its last line, Then the quote is the line the CLI code writes, with placeholders for the ids | A read of `.skilled/bin/bots.cjs`: `describeOutcome` returns `` bots: ${id} run ${outcome.runId} is waiting on a decision: item ${outcome.itemId}. See bots inbox. `` for `awaiting-decision`, and the `run` verb writes that line to stdout for `completed` and `awaiting-decision` and to stderr otherwise. The leaf now quotes `bots: pb-ask run <run id> is waiting on a decision: item <item id>. See bots inbox.` as the last line of output on stdout, and `bots: answer it with:` is the `chat` verb's line, not `run`'s. The leaf's calm wording and a never-run triage step were brought in line with REQ-016. Observed 2026-12-08: `validate-playbook-package.cjs --package system-skilled-bots` printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=170 categories=19 operator=164 routing_gold_excluded=6 violations=0 warnings=0`. The quote rests on the code read; no live park was run here | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Every criterion is Met with the evidence observed on 2026-12-08 on the final code, and no row is waived or superseded. The review gate approved the phase at 96/100. AC-013 to AC-017 were added afterwards on the operator's instruction "leave nothing open" and are Met on the same final code.
<!-- /ANCHOR:closure -->
