---
title: "Implementation Summary"
description: "Phase 9 state: the crate wave, the surface tasks and the Z2 round one fixes are built, the re-review is next."
trigger_phrases:
  - "screen commands implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
    last_updated_at: "2026-12-01T12:00:00Z"
    last_updated_by: "018-009-unit-orchestrator"
    recent_action: "Fixed the ten Z2 round one findings in one commit each and ran Z4"
    next_safe_action: "Fable medium re-review of the round one fixes"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-009-screen-commands"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 009-screen-commands |
| **Status** | Complete |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The crate wave is built: the eleven parity rows, the command menu with the five operator verbs, the row filter, refresh and drill-in, the first-run page and the conversation list with its picker. The surface tasks are built too: `bots chat --list`, the README key table, the payload contract row, the surface sync and the architecture map. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 9: screen-commands

The screen runs operator verbs from its command menu, filters and drills into its lists and greets a new repository with a check page. It becomes a place to act: a palette that runs those verbs, lists you can drive, a first-run page and a conversation picker.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `cli.rs`, `data.rs`, `model.rs`, `event.rs`, `app.rs`, `terminal.rs`, `view/panes.rs`, `view/footer.rs`, `view/mod.rs`, `view/overlay.rs` | Modified | The new keys, the list state, the palette verbs, the conversation list payload types, the caret keys, the suspend and the check page |
| `.skilled/crates/bots-tui/tests/render_keys.rs`, `panes.rs`, `panes/filter.rs`, `panes/first_run.rs`, `panes/support.rs`, `chat.rs`, `chat/flow.rs`, `answer_flow.rs`, `answer_flow/typing.rs`, `answer_flow/no_write.rs`, `cli_client.rs`, `end_to_end.rs`, `pty_smoke.rs`, `fixtures/bots` and `fixtures/payloads/chat-list.json` | Modified | One named test per row, and the fake CLI answers for the verbs and the conversation reads |
| `.skilled/crates/bots-tui/README.md` | Modified | The key table, the chat calls and the menu verbs |
| `.skilled/crates/bots-tui/design/chat-mockups.md` and its 010 packet copy, `.skilled/crates/bots-tui/design/mockups.md` and its 003 packet copy | Modified | The footer label changes, each pair in one commit |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` and the `cli-chat` and `conversation` tests | Modified | The `chat --list` read |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modified | The `chat --list` output |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts`, `runtime/lib/installer.ts` and `runtime/tests/status.vitest.ts` | Modified | Service jobs draw no bot row and are not counted at retire |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/design/key-map-delta.md` | Unchanged | The record of the earlier approval of Q040. `016.004`'s `design/key-map.md` replaces it (Q042) |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 9f9968b1d35a9b7af0361baeac409a0ca06cfa10

T000 confirmed on 2026-11-30 that 018.017 (merge `aa8a3bbb016`) and 018.003 (merge `abbbca6e780`) are in this base, and that 016.004's key map still holds its Approved row. The Measured Behavior checks still show the gap. `rg -n 'label: "Enter' .skilled/crates/bots-tui/src/keys.rs` now prints seven lines, at 216, 292, 365, 389, 465, 489 and 553, because 018.003 added `Enter pick` to the overlay picker. No line binds `Enter` to a drill-in on Activity or Routines, no `io_` or `ui_` row test of this child exists in the crate, no `IO-33` describe exists in the runtime tests and V-012 prints `1`.

Parked at open, with the merge that frees each: the crate wave T003 to T006 and T008 waits for 018.007. The `bots.cjs` brief of T002, the `cli-chat.vitest.ts` test that runs `bots.cjs`, T007, Z1 and Z5 wait for the surface set.

### Crate wave

018.007 merged into the integration head `77a99e0e7b2`, brought in as `c5b604803a4`, which freed the crate wave. It ran on cli-pi (`llmgateway/deepseek-v4.1-flash-1017`, thinking max) as the only executor, since Vibe is out of budget and cli-devin's daily quota is spent. Crate workers ran one at a time, because two workers compiling one source tree break each other's builds. Nineteen commits landed, from `81bf4ae9c7e` to `e911977d28e`: three for IO-12, two for IO-25, one for IO-30, three for IO-33 and one per parity row in the order of section 8 step 3: UI-02, UI-07, UI-17, UI-09, UI-26, UI-27, UI-32, UI-20 (the chat draft, then the typed answer), UI-19, UI-15 and UI-18. The picker needed one cli-pi retry, a short brief that made a bot row always land on the bot's own conversation.

AUTO-DECISIONS made while briefing the wave, each where the specs left a choice open:

| # | Decision | Why |
|---|----------|-----|
| 1 | `Enter` on a needs-you Activity row opens that bot's oldest open inbox item. On a routine it selects the routine's last run on Activity and reads it | The research names the drill-in targets but not what a row without one does. A done row and a routine with no last run do nothing |
| 2 | The first-run page draws once a status read lands and names no bot, with three lines: the CLI answered, the index is built or how to build it, and no bot is installed with `/bots:create` | The page names what is present and what is missing, and each missing line carries the command that fills it |
| 3 | The conversation list read is `bots chat --list --json --repo <repo> -- <bot>`, and its payload is `{"version":1,"botId":"<id>","conversations":[{"conversationId","lastMessageAt"}]}`, newest first | It matches `listConversations` in `conversation.ts`. The parked `bots.cjs` brief and T007's contract row must use the same argv and shape, and today's `bots.cjs` refuses `--json` without `--transcript`, so that brief must allow it |
| 4 | The picker lists named conversations indented under their bot, and a bot row always returns to the bot's own conversation | The bot's own conversation is the bot row, so listing it again would draw two rows for one transcript |
| 5 | `Ctrl+Z` sends `SIGTSTP` to the screen's whole process group. When the screen's group leads its session, it stops nothing, keeps its modes and draws `Ctrl+Z: no shell to suspend to` | `bots ui` runs the screen under a node parent in the same group, so only a group stop hands the terminal back to the shell. A group that leads its session has no job control shell, and a stop there would freeze the screen with nothing to continue it. The first choice, `SIGSTOP` for a session leader, suited the test harness and was replaced after the pre-review |
| 6 | Footer label changes are copied into both crate design files and their packet copies in the same commit | CI keeps each pair byte-equal |

### Deviations in the crate wave

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Workers changed test files and `view/footer.rs` test expectations outside their named lists where a footer string or a count moved | Each such edit only follows a changed label or row count, and the whole crate suite passed through the lock after each commit. `src/model.rs` gained the conversation list payload types, which the IO-33 read needs |
| 2 | `pi-worker.sh` reported `outcome=failed` on runs that finished | Its `429` and `402` check matches test binary hashes in cargo output, such as `panes-f0429eac747875a7`. Each run was read and verified by hand. The launcher belongs to the top orchestrator and was not edited |
| 3 | The IO-30 lines were aligned by removing one space after `bots CLI` | The briefed strings started that value one column right of the other two |
| 4 | UI-17 ranks the five verbs ahead of `bot` when the filter is `bot` | Each verb's detail starts with the word `bots`, and the approved interaction spec ranks a label word match first in table order |

Open items for the surface set and the review:

- `.skilled/crates/bots-tui/README.md`, `tests/answer_flow/README.md` and `tests/chat/README.md` still describe the old palette, paste rule and test lists. T007 and Z1 own them.
- `skilled-bot-status/references/terminal-screen.md`, `USER-GUIDE.md` and the 003 and 010 key-map files still print the old footer labels. Z1 owns them.
- With a wrapped draft whose drawn row is exactly full, the composer hides the terminal cursor, as it did before the caret.
- `tests/panes/support.rs` keeps a `PANE_FRAMES` list of 16 headings that no code reads, and it does not name the redrawn filtered menu frame.

### Pre-review fixes

The Opus high pre-review (Q049) returned revise with 3 P1 and 6 P2 findings. Each was fixed in its own commit, and each code fix has a test that fails when the fix is undone:

| Finding | Commit | Revert proof |
|---------|--------|--------------|
| P1 `Ctrl+Z` stopped the screen alone and froze a session leader | `a9312c6898e` | `raise` in place of the group stop fails `ui_32_ctrl_z_stops_a_launcher_parent_with_the_screen`. The old `SIGSTOP` branch fails `ui_32_an_orphaned_screen_keeps_running_after_ctrl_z` |
| P1 `run` held the worker under the 30 second write deadline | `f8cf5a5a60a` | A deadline on the unbounded call fails `io_12_run_outlives_the_write_deadline`. Routing `run` through the worker fails `io_12_a_read_behind_a_run_is_answered_first` |
| P1 a drill-in under a hidden filter opened another bot's prompt | `18c1bc1ed4b` | Removing the two filter clears fails `io_25_drill_under_an_inbox_filter_opens_its_own_item` and `io_25_drill_from_a_routine_clears_the_activity_filter` |
| P2 the repaint asked the terminal for its cursor | `6fc0e859087` | `Terminal::clear` in place of the repaint fails `ui_32_a_terminal_that_never_answers_still_gets_its_frame_back` |
| P2 a resume lost the terminal title | `10ab712f8db` | Removing the title write fails `ui_32_ctrl_z_stops_the_screen_and_a_continue_redraws_it` |
| P2 a confirm sent while its line was clipped | `c071fd5e782` | Removing the fit guard fails `io_12_a_confirm_line_that_does_not_fit_sends_nothing`. An unwrapped panel line fails `io_12_a_long_confirm_line_wraps_in_the_full_panel` |
| P2 the list read's refusal and lenient payload had no test | `a63fe0f6685` | Dropping the status line fails `io_33_a_refused_list_draws_its_line`. Dropping either payload default fails `io_33_chat_list_tolerates_missing_and_unknown_keys` |
| P2 the filtered menu frame drew the old palette | `8352d6c3245` | The old frame fails `palette_filtered_80x24` and `palette_filtered_120x40` |
| P2 the Files Changed rows read Planned | `d1595c383f5` | Doc only |

The first four fixes ran on cli-pi. After Vibe got budget back, the rest ran on Vibe `deepseek-flash`. Two follow-up briefs added a test the first brief left out: the launcher parent case and the payload with no conversations key.

### Surface wave

018.018 merged as `37c5629df9a` and the surface set reached this unit at `1b7e97b8870`. Every brief ran on Vibe `deepseek-flash`, at most four at once, with no retry and no quota refusal:

| Task | Commit | Proof |
|------|--------|-------|
| T002, the `bots.cjs` brief | `4a3eae068ee` | Four `IO-33 chat --list` tests: two conversations newest first, an empty list that creates nothing, an unknown bot refused with exit 4 and the read open inside a bot run with its misuse exiting 2. Dropping the bot-run exemption or reversing the order fails a test |
| T007, the README and the contract | `0823ebfda41` | The README check prints `38` |
| Z5, the architecture map | `9e4aea5312c` | No `[planned: screen-commands]` tag is left and the map parses |
| Z1, the surface sync | `2f1e1b8cb10` | The playbook validator prints `PASS` with `scenarios=58` and `violations=0`, and every footer line the pages quote is in a design frame or is a narrow-width cut of one |
| Status service jobs, sent by the coordinator | `bf6d48a731a` | The installer's `isBotId` is exported and status uses it at both sites. Two tests pin that an installed `daemon:signal` and `tunnel:whatsapp` job draw no bot row and leave the retire count unchanged, and both fail with the old rule |

AUTO-DECISIONS of the surface wave: the text form of `chat --list` prints one `<conversationId>  <lastMessageAt>` line per conversation, to the second as the transcript prints times, and nothing for an empty list. `--list` refuses `--message`, `--transcript` and `--conversation` with exit 2. The service job fix exports the installer's existing rule rather than adding a second predicate, so a later job kind changes only the installer.

Orchestrator corrections, made by hand while verifying: the README's menu filter row named only the command name, the `data.rs` row and the `pty_smoke` row were out of date. The architecture page and map carried a serial comma and two stale sentences. Each is in the commit of its task.

Open notes from the workers, left for the review: section 3 of the payload contract is titled for the verbs the screen does not read, and 3.7 is one it reads. The review ruled on the other two notes, `lastMessageAt` and the command palette comments, as findings 4 and 9 below.

### Review fixes

The Fable medium Z2 review of `c0aaf753bd9` returned revise with 2 P1 and 8 P2 and no P0. Each finding is fixed in its own commit, and each code or test fix has a test that fails when the fix is undone. The full record, with the pre-review rows, is `evidence/review.md`:

| Finding | Commit | Revert proof |
|---------|--------|--------------|
| P1 `enable` and `disable` treated a service job as a bot | `f118ebf1493` | The old drain and listener test fails the `daemon:signal` and `tunnel:whatsapp` case with `no bot daemon:signal at` |
| P1 178 citations named other code | `ef73591c701` | Doc only. The review's `cite3.py` with the current changed-file list prints `stale on untouched doc lines 0`, and 211 of the 213 moved numbers name the same text they named, the other two the same statement rewritten |
| P2 a drill opened the newest open item | `ba2833c4800` | Restoring `.find` fails `io_25_drill_with_two_open_items_opens_the_oldest` |
| P2 `lastMessageAt` was the last line | `91c88e7496e` | Restoring the last-line read fails `reports the newest message by time, not the last line` |
| P2 the list's tie-break and safe-name skip had no test | `f26fea3524b` | Swapping the tie-break and removing the skip each fail their case |
| P2 the worker's named read was not pinned | `0c5487c2b59` | Reading the bot's own transcript fails `io_33_the_worker_reads_the_named_conversation` |
| P2 `first_write` and the quit-time verb were not pinned | `7fed9f64232` | Dropping `Job::Verb` from `first_write` and dropping the detached send each fail their test |
| P2 the empty-list case could not fail | `348458ec72a` | A list that makes a folder fails the new snapshot and passed the old check |
| P2 six comments said command palette | `bc8f69caed7` | Doc only. `rg 'command palette'` over the crate sources prints nothing |
| P2 three Files Changed rows read Planned | `c76c8839a27` | Doc only. Strict validation passes |

The citation commit moved numbers only, carrying each from the version its doc line was written against, plus one wording change: the architecture page's enable row now names the service ids that finding 1 routes to the job. The script that carried the numbers ran in the orchestrator's scratch space and is not committed. Running the move by hand rather than through a worker is a deviation, taken because each number had to be carried through the diff from its own blame commit. The Files Changed fix of finding 10 was also made by hand, three status cells and one new row. The other eight ran on Vibe `deepseek-flash`, at most four at once, with no retry.

Open from the review fixes: deleting the list's tie-break outright still passes its case on this file system, because the directory lists `a.jsonl` before `b.jsonl` and the sort is stable. The swapped tie-break the review named fails it.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | W1 builds IO-33 alone, and T001 waits for the parity key map | The operator answered "Approve as listed (Recommended)" on 2026-11-29 (Q040) for 009's own delta. Q042 replaced that delta with the parity key map of `016.004`, which merged as `7abc37ddf0d` and reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is"), so REQ-006 passes today |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 3 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

### Post-merge follow-up: the terminal hang-up

The operator approved this follow-up after the merge, on 2026-12-01. When the terminal went away while the screen ran, the process spun at about one core and ignored SIGTERM until a SIGKILL. A closed window or tab, a dropped SSH session or a dead pty holder each did it. The input thread stayed inside crossterm 0.29's read, which never returns on a dead terminal, so it never read the signal flag the hang-up set. The main loop blocked on its channel with no timeout, so nothing else read the flag.

The main loop now waits at most 250 ms for a message. On a quiet wait it takes a pending termination signal itself and handles it as a received terminate message, so the screen restores the terminal and quits. A closed channel still returns 1. REQ-023 and AC-028 record the behaviour. No citation into `app.rs` named a line the fix shifted, so none moved. After the review's round one fixes the screen also exits 129 when stderr is the hung-up terminal, because `lib.rs` drops ratatui's terminal only when showing the cursor succeeds and forgets it otherwise. Before that, ratatui's drop reported its failed cursor restore on the dead terminal and panicked, so the screen exited 101.

| Task | Commit | Revert proof |
|------|--------|--------------|
| T-FU1 the main loop's timed wait | `7faa5bd3dd1` | Once the case waits for the start-up reads (round one P1), undoing it fails `hangup_the_screen_exits_when_its_terminal_hangs_up` at the 3 s deadline in 6 of 6 runs, and `pgrep -lx bots-ui` prints nothing after each. With it the case passes in 6 of 6. The case as first committed hung up before the start-up reads landed and accepted any exit code, so it could pass without the fix |
| T-FU2 the hang-up case and the SIGTERM case | `f7288a48122` | The hang-up case is the proof above. The SIGTERM case passes with and without the fix, as a guard that a live signal still ends the screen with code 143 |
| T-FU3 these records | The docs commit after `f7288a48122` | Doc only. Strict validation passes |
| Round one P1, the hang-up case passed without the timed wait | `dd1ef5ad360` | The proof in the T-FU1 row |
| Round one P2-1, a hang-up exited 101 through a panic in ratatui's drop | `427b2494608` | The plain drop fails `hangup_with_stderr_on_the_terminal_still_quits_with_the_hangup_code` with exit 101 in 6 of 6 runs, and the guard passes in 6 of 6 |
| Round one P2-2, the main loop tests shared the signal flag | `274188860b4` | None, the race is latent. Both app tests that run the loop now take the crate-level `TEST_LOCK` the signal test holds |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The new keys are listed in the parity key map before the crate wave opens. It follows the approved parity key map and interaction spec of `016.004` | The crate wave opens only when the parity key map holds a row `\| **Approved** \| Met \|`. `016.004`'s `design/key-map.md` replaces 009's approved delta (Q042), and keeps every key it approved |
| Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker | Each verb sits behind a confirm line |
| The first-run page draws only when the repository has no bot | The page is for a new repository, so a repository that already has a bot does not draw it |
| `bots chat <id> --list [--json]` is a read | It stays open inside a bot run |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Crate wave rows, run with the `ct` helper of tasks.md on `e911977d28e` | `io_12_` 3, `io_12_read` 1, `io_12_confirm_y` 1, `io_25_` 2, `io_25_refresh` 1, `io_25_drill` 1, `io_30_` 1, `io_33_` 3, `ui_02_` 1, `ui_07_` 1, `ui_17_` 1, `ui_09_` 1, `ui_26_` 1, `ui_27_` 2, `ui_32_` 2, `ui_20_` 2, `ui_15_` 1, `ui_18_` 1, `ui_19_` 2 |
| `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` through `suite-lock.sh` | Exit 0, 10 suites ok after the pre-review fixes: lib 171, answer_flow 37, chat 77, cli_client 17, end_to_end 5, panes 69, pty_smoke 8, render_keys 57. Baseline on `c5b604803a4`: lib 159, answer_flow 35, chat 61, cli_client 9, end_to_end 4, panes 58, pty_smoke 3, render_keys 23 |
| `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` | Both exit 0 |
| `npm test` through `suite-lock.sh` and `npm run typecheck` | 61 files and 1083 tests pass after the merge of `384f58ee723`, typecheck exits 0. The baseline on `c5b604803a4` was 60 files and 1035 tests, and the new tests came in with that merge |
| Both design mockup pairs, crate copy against packet copy | `diff` prints nothing for either pair |
| Revert proof per commit | Each crate commit was checked by undoing its core line in place and running its row filter, which failed, then restoring the file |
| Surface tasks on `2f1e1b8cb10` | `vt cli-chat.vitest.ts IO-33` prints `1`, V-012 prints nothing, the README check prints `38`, the playbook validator prints `PASS` with `scenarios=58` and `violations=0` and the planned tag count prints nothing |
| Full suites after the surface tasks, through `suite-lock.sh` | `npm test` exit 0 with 64 files and 1163 tests, typecheck exit 0, `cargo test` exit 0 with 10 suites ok, fmt and clippy exit 0 |
| Row filters after the review fixes, with the `ct` helper on `ef73591c701` | `io_12_` 3, `io_12_read` 1, `io_12_confirm_y` 1, `io_25_` 2, `io_25_refresh` 1, `io_25_drill` 1, `io_30_` 1, `io_33_` 3, `ui_02_` 1, `ui_07_` 1, `ui_17_` 1, `ui_09_` 1, `ui_26_` 1, `ui_27_` 2, `ui_32_` 2, `ui_20_` 2, `ui_15_` 1, `ui_18_` 1, `ui_19_` 2. `vt cli-chat.vitest.ts IO-33` prints `1`, V-012 prints nothing and the key map's approval row prints `1` |
| Full suites after the review fixes, from the final state on `ef73591c701` | `npm test` through `suite-lock.sh` exit 0 with 64 files and 1167 tests, against 1163 at `c0aaf753bd9`. Typecheck exit 0. `cargo test` through `suite-lock.sh` with the absolute manifest path exit 0: lib 174, answer_flow 37, chat 77, cli_client 17, end_to_end 5, panes 69 with 1 ignored, pty_smoke 8 and render_keys 58, against lib 171 and render_keys 57 at `c0aaf753bd9`. `cargo fmt --check` exit 0 and `cargo clippy --locked --all-targets -- -D warnings` exit 0. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`, exit 0. Both mockup pairs are byte-equal |
| Acceptance rows and goal criteria | All 27 rows read `Met` with the evidence observed at the close, and every goal criterion is ticked. `check-goal.cjs` and strict validation are in the closing commit's proof |
| Post-merge follow-up gates, from the final state on `f7288a48122` | `cargo fmt --check` exit 0 and `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo test` through `suite-lock.sh` exit 0: lib 174, answer_flow 37, chat 77, cli_client 17, end_to_end 5, panes 69 with 1 ignored, pty_smoke 10 and render_keys 58, against pty_smoke 8 at `6ea1189a742`. `npm test` through `suite-lock.sh` exit 0 with 67 files and 1248 tests. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`. `ct hangup_` prints `1` |
| Follow-up round one gates, from `427b2494608` | `cargo fmt --check` exit 0 and `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo test` through `suite-lock.sh` exit 0: lib 174, answer_flow 37, chat 77, cli_client 17, end_to_end 5, panes 69 with 1 ignored, pty_smoke 11 and render_keys 58. `npm test` through `suite-lock.sh` held: four locked runs at load 8 to 15, each taking 370 to 515 s against 177 s at the earlier pass, failed 2 to 4 tests on timeouts in `chain.vitest.ts`, `race.vitest.ts` and `isolation.vitest.ts`. Those files and the rest of the runtime and `.skilled/bin` are unchanged since `6ea1189a742`, each passes alone, and the same runtime passed 67 files and 1248 tests at `f7288a48122`. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`. `ct hangup_` prints `1` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W26 bound of 2 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **A dead terminal that sends no SIGHUP still spins the input thread.** The follow-up rests on the hang-up signal. A terminal that dies without one leaves crossterm's read looping, and the screen spins until a termination signal arrives, which the timed wait now honours. The thorough fix is upstream in crossterm, or a read of our own that polls the terminal with `POLLHUP` in place of crossterm's read.
4. **A hang-up while a start-up read reply is in flight exits 1, not 129.** The late reply fails its draw on the dead terminal, so the screen quits through the draw failure before it reads the hang-up signal. It still exits within 3 s with no SIGTERM, which is what REQ-023 asks. The code 129 holds when no read reply is still in flight, and the hang-up case waits for the start-up reads for that reason.
<!-- /ANCHOR:limitations -->

---
