---
title: "bots-tui tests/answer_flow: the answer flow test modules"
description: "The modules of the answer_flow integration target, which prove the answer overlay's write path from the fake CLI's argv log."
trigger_phrases:
  - "bots-tui answer flow tests"
  - "answer overlay test modules"
version: 1.0.0.0
---

# bots-tui tests/answer_flow: the answer flow test modules

---

## 1. OVERVIEW

These files are modules of one integration target, `answer_flow`. The target root `../answer_flow.rs` loads each one through a `#[path = "answer_flow/..."]` line, because an integration test file is a crate root and cannot own a folder of its own. The root's doc comment states what the folder proves: the answer flow is proven from the fake CLI's argv log, so no test needs a terminal.

`support.rs` runs the shared flow and reads that log. The other modules add the cases: the in-flight lock, the paths that must write nothing, the prompt's numbered list and its wrap, the quit path, the refusals, the typed line's caret and the answers that do write. A case ends by comparing the logged `answer` lines against the exact argv the screen should have sent.

---

## 2. FILES

| File | What it proves | Tests and helpers |
|---|---|---|
| `answer_flow.rs` | The tests that sit in the crate root file: a timed-out write that names the command to re-run, a read cancelled at quit, a payload without its envelope key and the first poll that draws no foreign rows. | `io_16_f105_a_timed_out_answer_names_the_command_to_re_run`, `io_16_f030_a_read_cancelled_at_quit_is_not_a_timeout`, `io_16_f108_a_payload_without_its_envelope_key_is_an_error`, `io_16_f109_the_first_poll_draws_no_foreign_rows` |
| `support.rs` | The shared flow and the readers of the argv log. `flow` lands the first reads, switches to the inbox and asserts three rows with the open item selected before it hands the loop to the test body. | Helpers `flow`, `press`, `type_text`, `select`, `open`, `phase`, `answers`, `assert_reads_logged`, `answer_line`, `inject_inbox`, `rows_without`, `review_item`, `draw` and `assert_frame`, the constants `NOW_MS`, `HELLO`, `DIGEST`, `ARCHIVE`, `REVIEW` and `SETTLE` and the test `flow_lands_the_reads`. |
| `lock.rs` | A second press while an answer is out writes nothing, and the lock holds through a refresh that drops the row and through a close and reopen. | `second_press_writes_nothing`, `refresh_while_sending_keeps_sending`, `reopen_while_in_flight_stays_locked` |
| `no_write.rs` | Every path that must leave the log without an `answer` line: `Esc`, a closed input, `Ctrl+C`, an unbound key, a blank typed line, text mode and a paste. | `esc_closes_overlay_and_writes_nothing`, `closed_input_writes_nothing`, `ctrl_c_closes_overlay_and_writes_nothing`, `unbound_key_writes_nothing`, `blank_line_sends_nothing`, `typing_pauses_single_key_shortcuts`, `paste_never_answers` |
| `prompt_list.rs` | The prompt's numbered list, its typed-answer row and its wrap and scroll, checked from the drawn frame and the argv log. | `ui_05_enter_twice_sends_nothing_and_a_digit_picks_the_shown_row`, `ui_05_a_digit_on_a_hidden_row_moves_the_cursor_and_sends_nothing`, `ui_03_a_choice_list_ends_with_type_an_answer_and_t_sends_a_typed_line_once`, `ui_04_a_long_question_with_twelve_options_pages_and_picks_the_last_option`, `ui_04_enter_on_a_partly_shown_row_pages_and_sends_nothing`, `ui_04_paging_a_cursor_row_out_of_view_drops_the_cursor`, `io_01_a_400_character_question_draws_every_word_at_80_by_24_and_long_options_wrap` and the private helpers `long_question`, `long_item`, `land` and `frame_text` |
| `quit.rs` | A quit returns at once and never waits for the answer child, and a queued answer starts detached with its streams null. | `quit_does_not_wait_for_answer`, `quit_starts_a_queued_answer_detached` and the private `wait_for_line` poller |
| `refusal.rs` | A refusal draws the runtime's own stderr line and keeps the item open, a gone item disables every answer key and an expired item cannot be answered. | `refusal_shows_stderr_and_keeps_item`, `item_busy_refusal_keeps_the_overlay`, `gone_class_refusal_moves_to_gone`, `gone_item_disables_keys`, `expired_item_cannot_be_answered` |
| `typing.rs` | The typed line's caret: a character lands where the caret sits, a start of line `Backspace` deletes nothing, `End` reaches the length of the line and the drawn cursor follows the caret. | `ui_20_a_typed_answer_inserts_at_the_caret`, `ui_20_the_answer_cursor_follows_the_caret` and the private helpers `buffer`, `caret` and `cursor_column` |
| `writes.rs` | The answers that do write, checked argv by argv: the deny and approve words, a numbered option, a typed line, a leading `y`, a dash-led line and a review reject. | `argv_is_exactly_answer_id_text_scope`, `digit_picks_option_inside_overlay_only`, `free_text_answer_writes_typed_line`, `text_mode_accepts_a_leading_y`, `dash_led_text_follows_the_terminator`, `review_reject_records_deny` |

The two redesign tests in the crate root: `vr_10_approve_waits_until_the_ask_is_shown` makes `y` approve only while the last line of the question is in view. A question whose last line is scrolled out of the view sends nothing and the status row reads `read the ask first`, and the same key sends the approval once that line is back in view. `vr_10_a_refused_panel_never_approves_an_ask_out_of_view` holds the same rule after a refusal, whose own status line pages the panel sooner, across phone and desktop widths, heights 8 to 15 and every page step.

---

## 3. HOW A TEST RUNS

`flow` calls `fixture(name, scenario)` from `../common/fixture.rs`. That helper makes a temp folder named after the process and the test, then builds a `Program` whose `program` is `bash` and whose `leading` is the fake CLI at `../fixtures/bots` followed by `--fixture-log <log>` and `--fixture-scenario <scenario>`. The fake CLI appends its own argv to the log before it answers, so the log holds one line per call. `Fixture::logged()` reads the log back as lines, `answers` keeps the lines that start with `answer` and `answer_line` builds the exact line a test expects.

`flow` then opens a `TestBackend` terminal at 80x24, builds an `App` from `fx.program.clone()` and `Options::default()`, sends `Msg::Resize` and `Msg::Tick { now: NOW_MS }` and settles. It presses `Key::Alt('2')` to reach the inbox, settles again and asserts the row count and the selection. Only then does the test body run.

```text
test body
  -> flow(name, scenario, body)        support.rs
  -> fixture(name, scenario)           ../common/fixture.rs
  -> Program { program: bash, leading: [../fixtures/bots, --fixture-log, --fixture-scenario] }
  -> App::handle(Msg::Key)             src/app.rs
  -> update::update                    src/update/mod.rs
  -> Program::answer_argv              src/cli/argv.rs
  -> bash ../fixtures/bots answer --scope once --repo <dir> -- <id> <text>
  -> <dir>/argv.log                    one line per call
  -> Fixture::logged, answers          support.rs
```

`Program::answer_argv` puts `--` before the item id and the text, so a line that starts with a dash still reaches the CLI as text. `dash_led_text_follows_the_terminator` proves that half.

---

## 4. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test answer_flow
```

Expected result: every target prints a `test result: ok` line and cargo exits 0.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test answer_flow refusal::
```

A module path filters the run, so this one runs the tests under `refusal` only.

---

## 5. RELATED

- [`../README.md`](../README.md) the crate integration tests
- [`../common/README.md`](../common/README.md) the shared helpers
- [`../fixtures/README.md`](../fixtures/README.md) the fake bots CLI
