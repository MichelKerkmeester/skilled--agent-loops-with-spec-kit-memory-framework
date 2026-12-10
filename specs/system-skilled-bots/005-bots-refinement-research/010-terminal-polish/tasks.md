---
title: "Tasks: Phase 10: terminal-polish"
description: "Ordered tasks for Phase 10: one verification task per observation, then eight builds with a test each, the golden and frame regeneration, then the full check."
trigger_phrases:
  - "terminal polish tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 10: terminal-polish

<!-- SPECKIT_LEVEL: 1 -->

This list orders the work for Phase 10. Setup checks the eight builds against the current code. Implementation makes each build test first. Verification runs the full suite, the scope check and the strict validator.

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

`TUI` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`, and `BOTS` is `.skilled/bin/bots.cjs`. Both are relative to the repository root, which is the working directory for every Verify command. The commands spell out full paths, so each one runs as written.

**Task Format**: one task ID, one action, the file in parentheses, then a Verify clause that names the command and the output it must print.
<!-- /ANCHOR:notation -->


<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

Tasks T001 to T015 re-check one observation each, against the current code, before any edit. A verdict that no longer holds stops that item's build, and spec.md changes first. The verdicts and their evidence are in spec.md section 3. The operator decisions are numbered as the brief numbered them: 1 is O13, 2 is O17, 3 is the parked-run follow-up of O3, and 4 is R24.

- [ ] T001 Re-check O3 in the CLI emitter (`BOTS`), verdict build (operator decision 3). Verify: `rg -n 'answer it with' .skilled/bin/bots.cjs` prints one line that starts with `1584:`.
- [ ] T002 Re-check O3 in the screen path (`TUI/src/cli/write.rs`), where exit 5 passes the CLI line on as the warning. Verify: `rg -nF '0 | 5 | 6 => Ok' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` prints one line that reads `0 | 5 | 6 => Ok(ChatOk { code, warning: cli })`.
- [ ] T003 Re-check O9 against the goldens and the reducer tests (`TUI/tests/golden/lists.txt`, `TUI/src/update/overlay.rs`), verdict drop as a separate item. Verify: `rg -c 'The last read failed' .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/lists.txt` prints a count above 0, and `rg -n 'FailKind::Exit\(4\)' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs` prints at least one line numbered above 510.
- [ ] T004 Re-check O11 in the pty shims (`TUI/tests/pty_smoke.rs`), where every shim bakes in `ok`. Verify: `rg -nF "'--fixture-scenario', 'ok'" .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` prints three lines, numbered 221, 249 and 2898, which belong to `write_shim`, `write_held_shim` and `write_holding_shim`.
- [ ] T005 Re-check O13 in the status row clip (`TUI/src/components/footer_keys.rs`, `TUI/src/components/mod.rs`), verdict build (operator decision 1). Verify: `rg -n 'clip_spans\(' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` prints one line numbered 308, and `rg -n 'pub fn clip_spans' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/mod.rs` prints one line numbered 96.
- [ ] T006 Re-check O14 in the chat notice rule (`TUI/src/layout/chat.rs`, `TUI/src/components/status_line.rs`), verdict build. Verify: `rg -nF 'chat_notice(state).is_none()' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` prints one line numbered 145, and `rg -n 'pub fn chat_notice' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` prints one line numbered 168.
- [ ] T007 Re-check O15 in the guide (`SKILL/USER-GUIDE.md`), verdict build as a doc change. Verify: `rg -n 'A last pass over the frame replaces whatever is left' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints one line numbered 1479.
- [ ] T008 Re-check O16 in the too-small line (`TUI/src/layout/frame.rs`, `TUI/src/components/too_small.rs`), verdict build. Verify: `rg -n 'TOO_SMALL' .skilled/skills/system-skilled-bots/runtime/bots-tui/src --glob '!*.md'` prints lines 15 and 26 in `components/too_small.rs`. It also prints line 25 in `layout/frame.rs` and lines 447 and 483 in `screens/mod.rs`.
- [ ] T009 Re-check O17 in the composer key rows (`TUI/src/keys/chat.rs`, `TUI/src/state/context.rs`), verdict build (operator decision 2). Verify: `rg -n "Key::Alt\\('t'\\)|Key::Alt\\('s'\\)|Key::Ctrl\\('p'\\)" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` prints nothing, and `rg -nF 'ChatMode::Typing | ChatMode::Picking => vec![Context::Chat]' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs` prints one line numbered 105.
- [ ] T010 Re-check O18 against 003 K2 (`TUI/src/keys`, `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`), verdict open question, out of scope. Verify: `rg -n -B3 "Key::Ctrl\\('c'\\)" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys` prints context lines that name Chat, Health, Overlay, Main, Inbox, Palette and Help, and `rg -n 'stays unbound in the new modes' specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` prints one line numbered 1953.
- [ ] T011 Re-check O19 in the next-waiting jump (`TUI/src/update/lists.rs`), verdict drop as deliberate. Verify: `rg -n 'A row filter could hide the item' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs` prints one line numbered 348.
- [ ] T012 Re-check O20 against the usage writer (`BOTS`), verdict drop. Verify: `rg -nF 'usageExit(' .skilled/bin/bots.cjs` prints 14 lines, the definition at 349 and 13 call sites, including 1106, 1127, 1241, 1487, 1495, 3196 and 3901. The count changed from the planning pass, which read 8, and the verdict rests on the read verbs that reach the screen.
- [ ] T013 Re-check O21 against the tick and the fetch rule (`TUI/src/event.rs`, `TUI/src/update/reads.rs`), verdict drop. Verify: `rg -n 'const TICK_INTERVAL' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` prints one line numbered 29, and `rg -nF 'set_in_flight(state, surface, false)' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs` prints one line numbered 132.
- [ ] T014 Re-check O22 in the timeout and exit lines (`TUI/src/cli/read.rs`, `TUI/src/cli/write.rs`, `TUI/src/cli/parse.rs`), verdict drop. Verify: `rg -n 'timed out after' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` prints four lines, numbered 78 and 179 in `read.rs` and 86 and 96 in `write.rs`, and `rg -nF 'bots: {call} exited' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs` prints one line numbered 149.
- [ ] T015 Re-check R24 in the read label (`TUI/src/components/header.rs`, `TUI/tests/golden/lists.txt`), verdict build (operator decision 4). Verify: `rg -n 'let newest' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` prints one line numbered 190, and `rg -c 'read 0s ago' .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/lists.txt` prints a count above 0.
<!-- /ANCHOR:phase-1 -->


<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

Each build writes its test first, runs it red, then makes the change and runs it green. The red step is part of the Verify clause. The goldens and the frame documents are regenerated last (T033 and T034), after every visual build is in.

- [ ] T016 O3 test first: in `TUI/src/cli/mod.rs`, `chat_send_routes_each_code` expects exit 5 to return the warning `This run waits on you: Alt+N opens the next waiting item.` in place of `None`. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib chat_send_routes_each_code` prints `test result: FAILED` before T017.
- [ ] T017 O3: in `TUI/src/cli/write.rs`, the exit 5 arm returns that sentence from a constant as the warning, and exits 0 and 6 keep `warning: cli` at line 456. Verify: the command in T016 prints `test result: ok`, and `rg -nF '0 | 6 => Ok(ChatOk { code, warning: cli })' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` prints one line.
- [ ] T018 O3 waiting test first: in `TUI/tests/chat/flow.rs`, `exit_5_reads_the_parked_reply` expects `state.last_error` to be `Some(StatusLine { source: Source::ChatWaiting, text })` with the sentence from T017, and it keeps the transcript fetch effect. The test expected `None` before this phase. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test chat exit_5_reads_the_parked_reply` prints `test result: FAILED` before T019.
- [ ] T019 O3 source: in `TUI/src/update/chat.rs` line 991, `if ok.code == 6` becomes `if matches!(ok.code, 5 | 6)`, and in `TUI/src/update/README.md` line 87 the note names a code of 5 or 6 as `Source::ChatWaiting`. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test chat exit_5_reads_the_parked_reply` prints `test result: ok`, and `rg -nF 'matches!(ok.code, 5 | 6)' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` prints one line numbered 991.
- [ ] T020 O11 test first: add `a_refused_chat_send_draws_the_cli_line` to `TUI/tests/pty_smoke.rs`. It writes `chat-refuse-quota-spent` into the `scenario` file, sends one line and asserts that the drawn notice row holds `bots: quota-spent`. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test pty_smoke a_refused_chat_send_draws_the_cli_line` prints `test result: FAILED` before T021.
- [ ] T021 O11: in `TUI/tests/pty_smoke.rs`, `write_shim` (line 215), `write_held_shim` (line 238) and `write_holding_shim` (line 2878) read a `scenario` file beside their log through one helper and pass it to the fixture as `--fixture-scenario`, with `ok` used when the file is absent. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test pty_smoke` prints `test result: ok`, and `rg -nF "'--fixture-scenario', 'ok'" .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` prints nothing.
- [ ] T022 O14 refactor: move the resend key rule of `chat_notice` in `TUI/src/layout/chat.rs` into a helper that `chat_notice` calls, with no change in behaviour. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib` prints `test result: ok` with `0 failed`.
- [ ] T023 O14 test first: add two cases to `TUI/src/components/status_line.rs`. A short body with a failed chat send names the resend label, and a framed body with the same failure does not add it on the status row. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib status_line` prints `test result: FAILED` before T024.
- [ ] T024 O14: in `lead_parts` of `TUI/src/components/status_line.rs`, a chat send failure with no notice row takes the helper's label when the whole line fits the room, the same way `with_rerun` treats the re-run command. Verify: the command in T023 prints `test result: ok`.
- [ ] T025 O16 test first: add a case to `TUI/src/components/too_small.rs` that draws a 48 by 6 terminal and finds `48x6` and `24x8`. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib too_small` prints `test result: FAILED` before T026.
- [ ] T026 O16: in `TUI/src/components/too_small.rs`, draw `Too small {cols}x{rows} · needs {MIN_COLS}x{MIN_ROWS} · Ctrl+D exit` from the frame area, using `MIN_COLS` and `MIN_ROWS` from `TUI/src/style/metrics.rs`. Remove `TOO_SMALL` from `TUI/src/layout/frame.rs`, drop its name from the `frame.rs` row of `TUI/src/layout/README.md`, and point the `too_small_row` helper in `TUI/src/screens/mod.rs` at the new line. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib` prints `test result: ok` with `0 failed`, and `rg -n 'TOO_SMALL' .skilled/skills/system-skilled-bots/runtime/bots-tui/src` prints nothing.
- [ ] T027 O13 test first: in `TUI/src/components/footer_keys.rs`, add `a_narrow_status_row_drops_the_speaker`. A status row too narrow for `bots-ui: answer timed out after 1s, it may have landed` draws `answer timed out` and no `bots-ui:`, and a wide row keeps `bots-ui:`. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib footer_keys` prints `test result: FAILED` before T028.
- [ ] T028 O13: in `TUI/src/components/status_line.rs`, add `pub fn without_speaker` that drops a leading `bots-ui: ` from the first span when the line is wider than the room. In `TUI/src/components/footer_keys.rs`, compute `room` before `status_width` (line 295 and line 302 swap places), then call the helper with `room`, and measure the result. Verify: the command in T027 prints `test result: ok`, and `rg -n 'without_speaker' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` prints one line.
- [ ] T029 O17 test first: in `TUI/src/keys/tests.rs`, add `the_composer_binds_theme_health_and_palette_keys`. With the Chat context alone on the stack, Alt+T resolves to `OpenThemes`, Alt+S to `OpenHealth` and Ctrl+P to `OpenPalette`. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib the_composer_binds_theme_health_and_palette_keys` prints `test result: FAILED` before T030.
- [ ] T030 O17: in `TUI/src/keys/chat.rs`, after the Alt+N row at line 527, add three rows with `context: Context::Chat`, `when: &[]` and `line: FooterLine::Help`: Alt+T with `Action::OpenThemes` and label `Alt+T theme`, Alt+S with `Action::OpenHealth` and label `Alt+S health`, and Ctrl+P with `Action::OpenPalette` and label `Ctrl+P commands`. Verify: the command in T029 prints `test result: ok`, and `rg -n "Key::Alt\\('t'\\)|Key::Alt\\('s'\\)|Key::Ctrl\\('p'\\)" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` prints 3 lines.
- [ ] T031 R24 test first: in `TUI/src/components/header.rs`, add `the_label_reads_the_shown_tabs_own_read`. With the Activity tab shown, an Activity read 12 seconds old and a status read 0 seconds old draw `read 12s ago`. With the Chat tab shown and no chat read, the label is empty. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib header` prints `test result: FAILED` before T032.
- [ ] T032 R24: in `read_label` of `TUI/src/components/header.rs` (lines 189 to 198), read the shown tab's own field: `state.activity.last_ok_at` for Activity, `state.inbox.last_ok_at` for Inbox, `state.routines.last_ok_at` for Routines and `state.chat.last_ok_at` for Chat. Rewrite the doc comment at lines 186 to 188 to name the shown tab's own last good read. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib header` prints `test result: ok` with `0 failed`, and `rg -n 'status.last_ok_at' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` prints nothing outside the tests.
- [ ] T033 Golden regeneration: run `BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden`, then read the diff. Verify: `git diff -U0 -- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden | grep -E '^[-+][^-+]' | grep -vcE 'Too small|read [0-9]+s ago|Alt\+T theme|Alt\+S health|Ctrl\+P commands'` prints 0, and `git diff --name-only -- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden` names only `lists.txt`, plus any of `chat.txt`, `keys.txt`, `panels.txt` or `tiers.txt` that changed.
- [ ] T034 Frame regeneration: run `BOTS_FRAMES_WRITE=1 cargo test --locked --no-fail-fast --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes --test chat --test answer_flow --test end_to_end`. Do not run `design/write-frames.sh`. Then check by eye that the failure mockups at `TUI/design/mockups.md` lines 543 to 546 and 847 to 850 show the shown tab's own read. Verify: `git diff -U0 -- .skilled/skills/system-skilled-bots/runtime/bots-tui/design | grep -E '^[-+][^-+]' | grep -vcE 'read [0-9]+s ago|Too small|Alt\+T theme|Alt\+S health|Ctrl\+P commands'` prints 0, and `git diff --name-only -- specs/system-skilled-bots/003-openbot-parity-build` prints nothing.
- [ ] T035 O15: add one sentence to `SKILL/USER-GUIDE.md` after the `--ascii` rule at line 1479. It says that `--ascii` replaces the user's own non-ASCII text with `?`, and that `--mono` keeps that text and drops only the colour. Verify: `rg -c 'own non-ASCII text' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 1.
<!-- /ANCHOR:phase-2 -->


<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T036 Full suite: run every bots-tui target. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | grep -c 'test result: FAILED'` prints 0, and the last `test result` line reads `test result: ok`.
- [ ] T037 Scope: confirm that only the Files to Change rows changed. Verify: `git diff --name-only -- .skilled/skills/system-skilled-bots | wc -l` prints 19, plus one for each conditional file (`tests/golden` files other than `lists.txt`, and `design/chat-mockups.md`) that the regeneration changed, and the names match the table in spec.md section 3.
- [ ] T038 Packet validation: run the strict validator once after the last edit. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/010-terminal-polish --strict` prints `RESULT: PASSED`. If it reports a derived-metadata error, run `node .skilled/skills/system-spec-kit/runtime/cli/spec/repair-derived.cjs --folder specs/system-skilled-bots/005-bots-refinement-research/010-terminal-polish --apply`, then run the validator again.
- [ ] T039 Implementation summary: fill `implementation-summary.md` with the files that changed, the verdicts and the check results, then confirm that no placeholder token is left. Verify: `rg -o '\[YOUR_[V]ALUE_HERE:' specs/system-skilled-bots/005-bots-refinement-research/010-terminal-polish/*.md | wc -l` prints 0.
<!-- /ANCHOR:phase-3 -->


<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] `validate.sh` prints `RESULT: PASSED` with `--strict` (T038)
- [ ] Each open question in spec.md section 7 has its operator decision recorded, and O18 stays open and out of the build
<!-- /ANCHOR:completion -->


<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` (verdicts in section 3, requirements in section 4, open questions in section 7)
- **Plan**: `plan.md`
- **Implementation summary**: `implementation-summary.md`
<!-- /ANCHOR:cross-refs -->

---
