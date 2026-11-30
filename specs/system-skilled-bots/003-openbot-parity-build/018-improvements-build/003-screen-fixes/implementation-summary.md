---
title: "Implementation Summary"
description: "Built state of phase 3: the eleven screen findings and the sixteen parity rows are fixed and reviewed."
trigger_phrases:
  - "screen fixes implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes"
    last_updated_at: "2026-11-30T18:00:00Z"
    last_updated_by: "018-003-orchestrator"
    recent_action: "Closed the phase after three review rounds"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-screen-fixes"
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
| **Spec Folder** | 003-screen-fixes |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The phase is built on branch `worktrees/610-openbot-018-003-screen-fixes` from Base `1f9668be83d` and closed after three review rounds.

### Phase 3: screen-fixes

This phase closes the eleven deferred screen findings, so the chat tab holds its place and the screen never draws wrong data. The caret, the picker window, the picker's bot id and the send's conversation are fixed, a screen failure gives the operator a next step, and a small or plain terminal keeps every frame part.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/state.rs`, `cli.rs`, `model.rs`, `theme.rs`, `view/panes.rs`, `view/overlay.rs`, `view/mod.rs`, `view/footer.rs` | Modified | Picker, payload error, `--ascii` bytes and frame parts |
| `.skilled/crates/bots-tui/tests/chat.rs`, `answer_flow.rs`, `panes.rs` | Modified | One named test per row |
| `.skilled/crates/bots-tui/src/keys.rs`, `lib.rs`, `main.rs`, `app.rs`, `terminal.rs`, the two mockups with their packet copies and the `ui_` test files | Modified | The sixteen parity rows |
| `.skilled/crates/bots-tui/README.md` | Modified | The flags table lists all six flags, `--bell` among them |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts` | Modified | The stale comment goes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

W1 built the eleven findings and the sixteen parity rows on Vibe workers, one brief per row, each verified by its row test and committed on its own (`0195b9dfe20`). After 018.002 merged (`7788c4ffebe`), Z1 synced the surface pages and Z5 the architecture map (`3319487fdc8`). Three Fable medium review rounds followed. Round 1 found 2 P1 and 7 P2, round 2 found 2 P1 and 4 P2, and round 3 passed with 5 P2. Every finding has its own commit and, where it changed behaviour, a test that fails when the fix is reverted, as `evidence/review.md` records.

The work ran on three executors. Vibe with DeepSeek Flash took the build, the review fixes and most docs. cli-devin and cli-pi, both on DeepSeek V4.1 Flash at max, took the file-disjoint doc tasks of the last two rounds. At the last review fix the phase's own commits held 1,715 added and 311 removed lines under `src` and 4,371 added and 533 removed lines across the crate, the CLI and the runtime with tests.

Base: 1f9668be83d948eb9bcb7e33b76e5948fa90cbc3

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | `tests/chat/support.rs` changed, a test file outside the Files list | Holding the picker selection as a `BotId` and the send as a `ChatSending` stopped that support file compiling, so it took the smallest edit with the same intent |
| 4 | The packet copy of `design/mockups.md` now matches the crate copy in full | It was already behind the crate copy at the base, carrying the numbered prompt list of the trust-gates phase. The first frame this phase changed was synced by copying the whole crate file over it |
| 5 | The pty title test asserts the waiting count the fixture lists, which is 2 | The fixture prints the same inbox payload on every read, so no read lists one open item. The unit test of `title_text` covers the `1` case |
| 6 | The compact panel form of the parity design is not built | No compact form exists in the crate yet, so the palette stays bordered at every height and its border carries the count |
| 7 | The palette frame and the chat frame grammar in the design files were redrawn by a docs-only worker, and the palette now blanks the whole body behind it | No test read either part, so both still showed the old screen, and the taller palette let the pane title leak beside its border |
| 8 | `tests/chat/README.md` and `tests/answer_flow/README.md` changed, outside the Files list | Both list each test file's test names, so Z1 added the new `io_` and `ui_` tests and a row for each crate root file |
| 9 | `tests/fixtures/bots` and one unit test in `src/cli.rs` changed for the cli clarity phase | The stand-in CLI printed the old item warning, so both now read `bots: read failed: item <id>` as `bots.cjs` prints it |
| 10 | `USER-GUIDE.md` changed, outside the Z1 search list | Its terminal screen section said a timed-out answer names no command and gave the old composer row, both false after this phase |
| 11 | `.skilled/bin/bots.cjs` and `runtime/tests/cli-ui.vitest.ts` changed, outside the Files list | The review found `bots ui` could not turn on the bell this phase added, and the coordinator ruled the one-line forward and its usage text belong to this unit, with a CLI test |
| 12 | The start title has two commits, the fix and a pty test | The end-to-end test calls the title writer directly, so a second test was needed to fail when the loop skips the start write |
| 13 | The short-window rule for the chat transcript has three commits | The review asked that every window from one to eight rows draw a message text at every scroll step. The first rule covered windows with three rows of room or fewer, the sweep at eight rows then found scrolled windows ending on a label, and moving the end to the nearest text hid the working line, so the end now moves up only past labels and blanks |
| 14 | `ARCHITECTURE.md`, `USER-GUIDE.md` and the status mode's `terminal-screen.md` changed again after the review | The review fixes moved cited lines and the re-run command is no longer part of the timed-out line, so each page now says where the prompt draws it |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| No key is added. It follows the approved parity key map and interaction spec of `016.004` | Every finding fixes what the screen already draws, and section 7 of `016.004`'s `design/interaction-spec.md` gives this child only rows that add no key |
| The picker selects by bot id, and an in-flight send stays bound to its bot and conversation | Reordering status rows moves the highlight, so a picker keyed by position chooses the wrong bot, and a send that follows the highlight lands in the wrong conversation |
| A payload without its envelope key is an error, a cancelled read is not a timeout, and the first poll draws no foreign rows | An empty list hides a broken payload, a cancelled read is not a failure, and another checkout's rows are not this screen's data |
| `--ascii` draws only bytes below 0x80 | The flag is named `--ascii`, so it draws only the bytes an ASCII terminal can show |
| A frame fixture changes only when a finding or a parity rule requires it, and then the packet copy changes in the same commit | The CI design guard diffs the crate fixtures against their packet copies, so both copies change in one commit |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` | Exit 0 |
| `cargo test --locked` | lib 158, answer_flow 35, chat 61, cli_client 9, end_to_end 4, panes 56 with 1 ignored, pty_smoke 3, render_keys 22, 0 failed. Base had lib 152 and answer_flow 31 |
| `npm test` and `npm run typecheck` in the runtime | 58 files and 885 tests passed, typecheck exit 0. Base had 57 files and 844 tests |
| Playbook validator | `PASS` with `scenarios=58` and `violations=0` |
| Row tests | Every `ct` prefix of the goal prints at least `1` |
| Child-write bar | Prints `2` |
| Review | `evidence/review.md` round 3 reads `pass` and no row reads `fail` |
| Strict validation | `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 2 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. At close the phase measured 1,715 added source lines and 4,371 added lines with tests, well above the estimate, so the level rests on the file count and risk more than on the line estimate.
2. **The W21 bound of 2 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **Two lib tests have each failed once under load and never since.** `cli::tests::chat_send_leaves_no_stderr_file` and `cli::tests::chat_send_writes_the_draft_on_stdin` each failed once during this phase. Neither failed in 20 later runs of the lib tests with the output piped, five on HEAD, five on Base `1f9668be83d` in a scratch copy and five of each run side by side. The chat send code and the stand-in CLI's chat block are unchanged since Base, so the timing sensitivity predates this phase. A third test of the send path, `flow::worker_send_has_no_deadline_and_its_own_group`, failed once at `tests/chat/flow.rs:330` while two doc workers ran beside the test suite, and passed in five reruns of its own and in every full run after. At close the runtime test `keeps a dirty, modified, unmerged or stashed tree and names why` in `tests/isolation.vitest.ts` timed out at 30 seconds twice with the machine's load average between 12 and 19, passed in 20 seconds alone and passed in the next full run of 885 tests. This phase did not change `lib/isolation.ts` or that test file. A run that fails one of them again would confirm the cause.
4. **A short chat window can draw the working line or the stale note without message text.** While a send is in flight or the transcript is stale, the last lines are a blank and that line, so a window with one or two rows of room draws them and no message text. While a send is in flight and the transcript is stale at the same time, a window of three rows draws `Working | Blank | StaleNote` at scroll 0, and a window of three or four rows scrolled one or two lines draws only the blank, the working line and the newer marker. The unit base drew the same lines or no fewer at one and two rows, and drew the earlier marker, a blank and a label in the send plus stale case, so none of this is a regression. Dropping the blanks between the status lines in a short window would close it and was not trialled.
5. **A message taller than the window cannot be read past its first lines.** The window draws the label and the first lines of such a message at every scroll step. A bot reply of 30 lines shows lines 1 to 7 at 80x24 and never lines 8 to 30, and 23 of 30 at 120x40. The unit base showed 10 of 30 at 80x24 and 26 at 120x40. The three lines went to the composer frame and the two rows of the newer marker. Reading on inside a message needs a design decision, so it is a follow-up for a scroll that moves inside a message taller than the window, not part of this phase.
<!-- /ANCHOR:limitations -->

---
