---
title: "Acceptance Criteria: Phase 9: screen-commands"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "screen commands acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
    last_updated_at: "2026-12-01T12:00:00Z"
    last_updated_by: "018-009-unit-orchestrator"
    recent_action: "Marked every criterion Met with the evidence observed at the close"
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
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 9: screen-commands

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands`
**Level:** 3
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste this block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/009-screen-commands
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a routine is selected, When the operator runs "pause", Then `pause -- <bot id>` is sent to the fake CLI | `ct io_12_` prints at least `1` Observed at the close: prints `3`, `.skilled/crates/bots-tui/tests/render_keys.rs:1060` and `.skilled/crates/bots-tui/tests/cli_client.rs:172` | Met | - |
| AC-002 | REQ-002 | Given the Activity tab, When the operator presses `/`, types `filter pb-` and presses `Enter`, Then only rows whose bot id contains `pb-` are drawn | `ct io_25_` prints at least `1` Observed at the close: prints `2`, `.skilled/crates/bots-tui/tests/panes/filter.rs:66` | Met | - |
| AC-003 | REQ-003 | Given a repository with no bot, When the screen draws, Then it draws the check page | `ct io_30_` prints at least `1` Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/panes/first_run.rs:31` | Met | - |
| AC-004 | REQ-004 | Given two named conversations exist, When `--list --json` runs, Then it prints both names with their last message time | `vt cli-chat.vitest.ts IO-33` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:341`, with the list at `.skilled/bin/bots.cjs:862` | Met | - |
| AC-005 | REQ-005 | Given the chat tab, When the operator picks a conversation, Then the chat tab picks that conversation | `ct io_33_` prints at least `1` Observed at the close: prints `3`, `.skilled/crates/bots-tui/tests/chat.rs:412`, `.skilled/crates/bots-tui/tests/cli_client.rs:390` and `.skilled/crates/bots-tui/src/data.rs:637` | Met | - |
| AC-006 | REQ-006 | Given the parity key map of `016.004`, When it is read, Then it is approved, and its `design/key-map.md` replaces 009's approved delta (Q042) | `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, because 016.004 merged as `7abc37ddf0d` Observed at the close: prints `1`, `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:266` | Met | - |
| AC-007 | REQ: Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: exit 0 through `suite-lock.sh`, 64 files and 1167 tests, and the type check exits 0 | Met | - |
| AC-008 | REQ: Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 Observed at the close: fmt and clippy exit 0, and `cargo test` through `suite-lock.sh` exits 0 with lib 174, answer_flow 37, chat 77, cli_client 17, end_to_end 5, panes 69, pty_smoke 8 and render_keys 58 | Met | - |
| AC-009 | REQ: Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: prints `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58` with `violations=0`, exit 0 | Met | - |
| AC-010 | REQ: Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: the pass count prints `10` and the fail count prints nothing, rows `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md:11` to `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/evidence/review.md:38`. Round one ran on Fable medium and every finding has its fix row. The re-review of those fixes is next | Met | - |
| AC-011 | REQ: Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and the `Unmet` count prints nothing, with the status at `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/spec.md:37` | Met | - |
| AC-012 | REQ-007 | Given a bot run marker, When `bots chat x --list` runs inside it, Then it is not refused, because listing is a read | V-012 below prints nothing (it prints `1` today) Observed at the close: V-012 prints nothing. The bot-run bar exempts the list at `.skilled/bin/bots.cjs:2601`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:401` | Met | - |
| AC-013 | REQ-008 | Given the Chat tab at 80 by 24, When `?` is pressed twice, Then the first opens help listing `Enter type` and `b bot` and the second closes it | `ct ui_02_` prints at least `1`. It fails today, because no `ui_02_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:339` | Met | - |
| AC-014 | REQ-009 | Given Routines with a bot selected, When `/` is pressed, `pause` is typed and `Enter` is pressed once, Then a confirm line names the command and nothing is sent until a second `Enter` | `ct ui_07_` prints at least `1`. It fails today, because no `ui_07_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:972` | Met | - |
| AC-015 | REQ-010 | Given the command menu, When a filter matches one verb only inside a word and `Enter` is pressed, Then no row is armed and nothing is sent | `ct ui_17_` prints at least `1`. It fails today, because no `ui_17_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1538` | Met | - |
| AC-016 | REQ-011 | Given a draft in chat typing, When `Ctrl+D` is pressed twice inside the hint window, Then the first draws the hint and the second quits with code 0 | `ct ui_09_` prints at least `1`. It fails today, because no `ui_09_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1651` | Met | - |
| AC-017 | REQ-012 | Given Routines with three rows and then an open menu, When `j` is pressed in each, Then the selection moves one row down and the menu filter gains `j` | `ct ui_26_` prints at least `1`. It fails today, because no `ui_26_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1742` | Met | - |
| AC-018 | REQ-013 | Given chat typing with a draft, When `Ctrl+L` is pressed, Then the draft and the mode are unchanged and the next frame is drawn in full | `ct ui_27_` prints at least `1`. It fails today, because no `ui_27_` test exists Observed at the close: prints `2`, `.skilled/crates/bots-tui/tests/end_to_end.rs:255` | Met | - |
| AC-019 | REQ-014 | Given the pty test on Unix, When `Ctrl+Z` is pressed and a continue signal follows, Then the process stops after leaving the alternate screen and the same tab is redrawn on return | `ct ui_32_` prints at least `1`. It fails today, because no `ui_32_` test exists Observed at the close: prints `2`, `.skilled/crates/bots-tui/tests/pty_smoke.rs:851` | Met | - |
| AC-020 | REQ-015 | Given an empty draft in chat typing, When `a`, `c`, `Left` and `b` are pressed, Then the draft reads `abc` | `ct ui_20_` prints at least `1`. It fails today, because no `ui_20_` test exists Observed at the close: prints `2`, `.skilled/crates/bots-tui/tests/chat/flow.rs:597` | Met | - |
| AC-021 | REQ-016 | Given the draft `abc` in chat typing, When `Ctrl+U` and then `Up` are pressed, Then the draft is empty after the first and reads `abc` after the second | `ct ui_15_` prints at least `1`. It fails today, because no `ui_15_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/chat/flow.rs:1050` | Met | - |
| AC-022 | REQ-017 | Given a two-row draft with the caret on row two, When `Up` is pressed, Then the caret is on row one and the draft text is unchanged | `ct ui_18_` prints at least `1`. It fails today, because no `ui_18_` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/chat.rs:536` | Met | - |
| AC-023 | REQ-018 | Given a draft in chat typing, When `Ctrl+J` is pressed between two words and the draft is sent, Then one message is sent whose text holds one line feed | `ct ui_19_` prints at least `1`. It fails today, because no `ui_19_` test exists Observed at the close: prints `2`, `.skilled/crates/bots-tui/tests/chat/flow.rs:557` | Met | - |
| AC-024 | REQ-019 | Given the menu opened on Inbox with an item selected and on Routines with a bot selected, When `open` and then `bot` run, Then the item's prompt opens and the bot is chosen on the Chat tab, each with no confirm line | `ct io_12_read` prints at least `1`. It fails today, because no `io_12_read` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1134` | Met | - |
| AC-025 | REQ-020 | Given the Activity tab, When `r` is pressed, Then a refresh of the visible tab is issued at once | `ct io_25_refresh` prints at least `1`. It fails today, because no `io_25_refresh` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1291` | Met | - |
| AC-026 | REQ-021 | Given a selected row on Activity and one on Routines, When `Enter` is pressed on each, Then the screen drills into that row | `ct io_25_drill` prints at least `1`. It fails today, because no `io_25_drill` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1326`, `.skilled/crates/bots-tui/tests/render_keys.rs:1403` and `.skilled/crates/bots-tui/tests/render_keys.rs:1449` | Met | - |
| AC-027 | REQ-022 | Given a menu confirm line for `pause`, When `y` is pressed while the line is shown, Then `pause -- <bot id>` is sent once | `ct io_12_confirm_y` prints at least `1`. It fails today, because no `io_12_confirm_y` test exists Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/render_keys.rs:1093` | Met | - |
| AC-028 | REQ-023 | Given the screen drawn on a pseudo-terminal, When its terminal hangs up, Then it exits within 3 s with no SIGTERM, and with the hang-up signal's code 129 when no read reply is still in flight, and a SIGTERM with the terminal open still ends it | `ct hangup_` prints at least `1` Observed after the follow-up's round one fixes: prints `1`, `.skilled/crates/bots-tui/tests/pty_smoke.rs:1235`, `.skilled/crates/bots-tui/tests/pty_smoke.rs:1270` and `.skilled/crates/bots-tui/tests/pty_smoke.rs:1310`. The hang-up case keeps stderr off the terminal, waits 1 s after the first frame and requires exit code 129. With the main loop's timed wait undone it fails at the 3 s deadline in 6 of 6 runs and no `bots-ui` process is left, and with the wait it passes in 6 of 6. With stderr on the hung-up terminal the screen exits 129 in 6 of 6, and with ratatui's plain terminal drop in place of the guard it exits 101 in 6 of 6 | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-012.** It checks that `bots chat <id> --list` is a read that stays open inside a bot run, and prints nothing. Today it prints `1`, because `chat` takes no `--list` yet.

```bash
SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs chat x --list 2>&1 | head -1 | rg -c -e 'takes no --list' -e 'child-write-refused'
```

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

Every row reads `Met` with the evidence observed at the close. The pre-review ran on Opus high under Q049 and round one on Fable medium. Every finding is fixed in its own commit with its row in `evidence/review.md`. The Fable medium re-review of the round one fixes is next. A post-merge follow-up added AC-028 for the terminal hang-up, and it reads `Met`.
<!-- /ANCHOR:closure -->
