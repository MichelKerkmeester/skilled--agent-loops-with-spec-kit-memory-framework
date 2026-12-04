---
title: "Acceptance Criteria: Phase 4: navigation-and-help"
description: "The criteria this packet must satisfy before it may be closed, one row per requirement of the navigation-and-help child, each naming the command that proves it."
trigger_phrases:
  - "navigation and help acceptance criteria"
  - "phase 4 navigation criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help"
    last_updated_at: "2026-12-04T11:30:00Z"
    last_updated_by: "020-004-q118"
    recent_action: "Rows 0 to 3 built; rows 4 to 7 held (ADR-015)"
    next_safe_action: "Build row 0, plan row 3, then rows 1 to 7"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-004-ac"
      parent_session_id: null
    completion_pct: 55
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 4: navigation-and-help

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/004-navigation-and-help
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given Activity at 80 by 24 with a row selected, When `d` runs, Then the detail draws over the body with its six fields, and When `Esc` runs, Then the list returns with the same row selected. From 120 columns `d` does nothing, because the detail is already drawn | `ct tx_03_` prints at least `1`. Observed at `94e23f50712`: `ct tx_03_` printed `1` (render_keys 7 passed, among them the Inbox and Routines page lines and the detail that closes with its row, fix round 1). Observed at the close-up `db698af4441`: the same test also holds that the flag clears with the row and that Alt+2 onto an Inbox item lands on its list. The Chat tab's `d` is outside REQ-001 and held (ADR-003, question #26) | Met | - |
| AC-002 | REQ-002 | Given the help panel opened on the Chat tab, When it draws, Then it holds one row per key, the key then a longer description, and the `Ctrl+J` row carries words saying it adds a new line to the draft, still grouped by context and scrolled with the same keys | `ct tx_09_` prints at least `1`. Observed at `94e23f50712`: `ct tx_09_` printed `1` (render_keys 5 passed) | Met | - |
| AC-003 | REQ-003 | Given the Inbox tab, When `Ctrl+P` opens the command menu, Then it lists `Enter open` and `r refresh` beside the five verbs of that context and no approve or deny entry, and When `Enter` runs on `Enter open`, Then the selected item's prompt opens exactly as the key does | `ct tx_14_` prints at least `1`. Observed at `94e23f50712`: `ct tx_14_` printed `1` (render_keys 6 passed). The menu lists no exit key (ADR-009) | Met | - |
| AC-004 | REQ-004 | Given the filter `pa`, When the menu draws, Then the `p` and `a` of `pause` draw bold, and ASCII and Mono keep the bold | `ct tx_20_` prints at least `1`. Observed at `94e23f50712`: `ct tx_20_` printed `1` (render_keys 3 passed) | Met | - |
| AC-005 | REQ-005 | Given a Routines row, When `Enter` opens Activity and `Esc` then runs in `main`, Then the screen returns to Routines with the same row selected, and the tab bar showed the origin as a short crumb until then. With no drill pending `Esc` does nothing | `ct tx_24_` prints at least `1`. Observed at `94e23f50712`: `ct tx_24_` printed `1` (render_keys 9 passed, among them the restored row, the `bot` command's drop and the crumb that gives way on a narrow bar) | Met | - |
| AC-006 | REQ-006 | Given `--mouse`, When a wheel-down event arrives over the transcript, Then it scrolls one step and a click selects a tab or a row, and without the flag the guard never enables capture, so native selection stays | `ct tx_26_` prints at least `1`. Observed at `94e23f50712`: `ct tx_26_` printed `5` (lib 5, chat 1, end_to_end 1, pty 1 and render_keys 7 passed). The wheel, the tab click and the capture guard are built, and without the flag a mouse report moves nothing. The click on a list row is built under Q118 (ADR-006, question #27 ruled "build it in 020.004"): each list screen exports the row it draws on each list line and the click maps through that export. Observed at `d9da6e111c1`, the row-click commit: `ct tx_26_` printed `5` (lib 5, chat 1, end_to_end 1, pty 1 and render_keys 10 passed), among them one red-first test per list screen, `tx_26_a_click_on_an_activity_row_selects_it_and_nothing_else_does`, `..._inbox_row_...` and `..._routine_...`, each also clicking the caption, a gap between groups and the row under the list, which select nothing | Met | - |
| AC-007 | REQ-007 | Given `001-key-map-delta/design/key-map.md`, When its last line is read, Then it reads `\| **Approved** \| Met \|`, so the three key-changing rows may build | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`. Observed: the check printed `1` | Met | - |
| AC-008 | REQ-008 | Given the crate, When the format check, the lint and the full test suite run through the suite lock, Then each exits 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Observed at `5ea7fb0f1d1`, the close-up: fmt exit 0, clippy exit 0 with no warning, and the locked suite exit 0 with 807 passed, 0 failed and 1 ignored | Met | - |
| AC-009 | REQ-009 | Given the manual testing playbook, When its validator runs, Then it prints `PASS` with `scenarios=58` and `violations=0` | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Observed: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58` with `violations=0` | Met | - |
| AC-010 | REQ-010 | Given the child's diff, When one Fable 5.2 medium review reads it, Then it records a pass and no open fail, with no Opus stand-in | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed at the close-up: the first printed `2` (the build row, Z2 round 1 VERDICT pass 0/0/6, and the round 2 row, pass 0/0/2) and the second printed nothing. The seven round-1 `z2-` rows read `closed`; N-1 and N-2 are fixed, N-1 waiting on the coordinator's narrow check | Met | - |
| AC-011 | REQ-011 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed at the close-up: strict validation printed `RESULT: PASSED` and `rg -c '\| Unmet \|'` printed `2`, AC-006 and this row. Observed at the Q118 close, after AC-006 turned Met with the row click (Q118, ADR-006): strict validation prints `RESULT: PASSED` and `rg -c '\| Unmet \|'` prints nothing (exit 1) | Met | - |
| AC-012 | REQ-012 | Given the Chat tab with no message typed, at 80 by 24 and at 140 by 40, When `d` runs, Then the chat fields (`conversation`, `default bot`, `messages`) dock in a panel under the transcript with `d/Esc close` on the footer, and When `d` or `Esc` runs, Then the frame drawn before returns. While a message is typed `d` is a letter of the message | `ct tx_03_` prints at least `1`. Observed at `3348c84574c`, the Chat `d` commit: `ct tx_03_` printed `1` (render_keys 8 passed), among them the red-first `tx_03_d_on_the_chat_tab_docks_the_chat_fields_and_d_or_esc_closes_them`, red before the row with `left: [Main] right: [Detail]`. Built under Q118 (ADR-010, ADR-003 superseded) | Met | - |
| AC-013 | REQ-013 | Given the reopened round, When the row is built, Then: Narrow review fixes (Q118 narrow review r1, Q122): a click keeps the drawn window so a second click on the same cell selects the same row (A-1); tests hold the click guards under a menu, prompt, detail, theme list and row filter, the first-run guard, the anchor and the dock (A-2); the routine gap with each neighbour selected (A-3); Chat `d` opens only with a bot chosen (B-1); on a short body the fields panel leaves the input its row (B-2) and a test and a golden frame hold the rows above the panel (B-3); the spec says 100 columns (C-1); two failures in one read lead with the first (D-1). | `ct tx_26_` and `ct tx_03_` print at least `1` each, with the long-list two-click test, the guard tests and the short-body panel test green | Met | `6ce7d95a94e`, `d29e5c269b5`, `df6037717a5`: tx_26_ long-list two-click, guard and D-1 tests and the surroundings test green; crate 930/0/1 through the lock |
| AC-014 | REQ-014 | Given the reopened round, When the row is built, Then: Only this repository's bots (Q125): the runtime's status payload names the checkout's identity and its defined bot ids, the screen draws Activity, Inbox, Routines and the bot picker for that identity only, Chat offers only defined bots, and with none no transcript read is issued and the no-bot state shows. | A runtime vitest with a state root of another repository's rows yields this checkout's identity and an empty bot list, and a crate `tx_26_` test draws an empty Activity, the no-bot Chat state and issues no transcript fetch | Met | `b082ed37006` (runtime vitest in status.vitest.ts, npm 1653/0) and `f11c583d928` (crate tx_26_ scope tests); crate 930/0/1 |
| AC-015 | REQ-015 | Given the reopened round, When the row is built, Then: Mouse on by default (Q122): the binary captures the mouse unless `--no-mouse` is passed, `bots ui` passes `--no-mouse` through, `--mouse` stays accepted, a piped stdout, `TERM=dumb` and a non-tty never enable capture, and help and the guides name the selection modifier per terminal. | `ct tx_26_` prints at least `1` with the default-on and `--no-mouse` cases, the `bots.cjs` vitest passes and the playbook validates at 58/0 | Met | `806a91cef31`: pty tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row and cli-ui.vitest.ts `--no-mouse` green; npm 1653/0; playbook 58 scenarios, 0 violations |
| AC-016 | REQ-016 | Given the reopened round, When the row is built, Then: Footer key hints are click targets (Q122) and the typing footer is one line, `Enter send · Ctrl+J new line · Esc leave · ? every key`, with `?` on an empty draft opening help (Q125). | `ct tx_26_` prints at least `1` with a click on each drawn footer hint at 80, 100, 120 and 140 columns running its key's action, and footer frames at 80 and 140 columns | Met | `2451641e0c5`: tx_26_ footer-hint click tests at 80, 100, 120 and 140 columns, chat flow and mockup footers updated; crate 930/0/1 |
| AC-017 | REQ-017 | Given the reopened round, When the row is built, Then: Menus and lists take clicks (Q122): a command menu entry runs through its confirm line, a theme list row picks, the help panel's close target closes, a bot picker row picks, a click outside closes nothing a key would not, and the transcript's earlier and newer markers jump to that end. | `ct tx_26_` prints at least `1` with each target, a gap, a label edge and a covered target | Met | `58a89dec69b`: tx_26_a_click_on_a_menu_entry_runs_it_through_its_confirm_line, tx_26_a_click_on_a_theme_row_keeps_it, tx_26_a_click_on_a_picker_row_picks_that_bot, tx_26_a_click_on_a_transcript_marker_jumps_to_that_end, each at four widths with a gap or title beside the target; help closes by its footer hint (ADR-013) |
| AC-018 | REQ-018 | Given the reopened round, When the row is built, Then: Ask choices take clicks (Q122): approve, deny and answer on a needs-you ask take the key's path, a click never skips a confirmation. | `ct tx_26_` prints at least `1` with each choice and its confirm step | Met | `b3856506fb5`: `tx_26_a_click_on_an_ask_choice_takes_the_key_path` at 80, 100, 120 and 140 columns, deny answers, the grant row opens its confirm line and only `Enter` accepts it (ADR-019) |
| AC-019 | REQ-019 | Given the reopened round, When the row is built, Then: Chat controls take clicks (Q122, Q125): a click in the composer focuses it and places the caret at the clicked cell, the docked fields panel's controls act as their keys, and chat failures draw on a notice row above the composer with a clickable key. | `ct tx_26_` prints at least `1` with the caret placement over wide characters and wrapped lines and the notice row at 80x24, 141x40 and 92x12 | Met | `f038714b5d4`: `tx_26_a_chat_failure_draws_on_the_notice_row` (80 to 140 columns and the 92x12 fold), `tx_26_a_composer_click_places_the_caret` (wide characters, wrapped rows), `tx_26_the_fields_panel_closes_from_its_footer_hint`; `ccd2225ef38` adds the notice case to the surroundings test at 141x40. The queued-line click waits for 020.007's queue (ADR-018) |
| AC-020 | REQ-020 | Given the reopened round, When the row is built, Then: Start on Chat (Q123): the app opens on the Chat tab with the composer focused, the bot being the last chatted with, else the only bot, else the first in the picker, and `1` to `4` and a tab click still switch tabs. | `ct tx_26_` prints at least `1` with the start tab, the focused composer and the bot choice. Z2 round 3 (Opus medium, P2-6): `9d5ee7b4b0b` keeps keys typed before the first status read as the draft, `?` and `/` on an empty draft still opening help and the menu (ADR-021); red first, `tx_26_keys_typed_before_the_first_read_land_in_the_draft` read an empty draft | Met | `3970fb9b50b` (runtime `checkout.lastBot`, status and chat vitests) and `66e0484765f`: `tx_26_the_screen_starts_on_chat_with_the_composer_focused` holds the start tab, the focused composer and the pick order; under Q128 `Alt+1` to `Alt+4` and a tab click switch tabs and a digit is text (ADR-016) |
| AC-021 | REQ-021 | Given the reopened round, When the row is built, Then: The welcome block (Q123, Q125): while the transcript is empty a centred text block names the bot, the ready count, the last run and the main keys, each key line a click target, with a form for no bot, loading and refused, always above the composer, and the empty composer's placeholder names the bot. | `ct tx_26_` prints at least `1` with frames per form at 80, 100, 120 and 140 columns and 92x12 | Met | `12d0c438f4d`: `tx_26_the_welcome_block_draws_each_form` at 80, 100, 120, 140 columns and 92x12, `tx_26_a_click_on_a_welcome_key_line_runs_its_key`, five gallery states; key labels follow Q128 (ADR-017) |
| AC-022 | REQ-022 | Given the reopened round, When the row is built, Then: Short-body panels (Q126): on a short body the fields panel, the command menu and help dock above the chat input and take only the rows left, the held input's footer stops offering `Enter type`, and the composer-surroundings test asserts the input stays with the welcome block, the notice row and the docked fields panel added. | The surroundings gallery test passes with frames at 92x12 and 80x10 | Met | `df6037717a5`, `2451641e0c5`: gallery surroundings test at 92x12 and 80x10 green, panels golden rewritten, held footer drops `Enter type` (ADR-011) |
| AC-023 | REQ-023 | Given the reopened round, When the row is built, Then: Drag to select (Q129): under capture a drag selects text anywhere in the body, the transcript and the detail panels included, a double-click selects a word, file path or URL and a triple-click the line, the selection draws in the sheet's `selection` role, and unmodified arrows, Enter and typing clear it. | `ct tx_26_` prints at least `1` with the drag, the double and triple click and the clearing keys. Observed: `a7a5c015744`: `tx_26_a_drag_selects_transcript_text_and_a_key_clears_it` (80x24, 120x40), `tx_26_a_double_click_selects_a_word_and_a_triple_click_its_line`, `tx_26_quick_presses_on_one_cell_count_as_a_double_and_a_triple_click`, `selection::tests` and the `selection_mark` gallery entry; red with the handlers neutralised (ADR-020). Z2 round 3 (Opus medium): `4c4ff90cf9b` clears a selection when a read changes the text under it (P2-1, red first `tx_26_a_read_that_moves_the_text_under_a_selection_clears_it`); `17af40973d6` holds the wheel, tab, resize and capture rules, each red under its own mutation (P2-2); `d460ccca61c` takes a word of wide text whole (P2-3, red first `selection::tests::tx_26_a_word_of_wide_text_is_taken_whole` took `中`) | Met | - |
| AC-024 | REQ-024 | Given the reopened round, When the row is built, Then: Copy on release (Q129): the release copies the selection through `pbcopy` on macOS or `wl-copy`, `xclip` or `xsel` on Linux, also the tmux paste buffer inside tmux, and OSC 52 when `SSH_CONNECTION` is set; a short toast names the path or the failure, and `Ctrl+Shift+C` copies the selection too. No crate dependency is added. | `ct tx_26_` prints at least `1` with each path planned, a fake tool, OSC 52 through the sink and a failed tool, never the real clipboard. Observed: `c39649ff90d`: `clipboard::tests` (paths per environment, OSC 52 base64, toast words, a missing tool falling to the next), `tx_26_a_release_and_ctrl_shift_c_copy_the_selection`, `tx_26_a_release_copies_through_the_local_tool_and_the_toast_names_it` (fake tool script) and `tx_26_over_ssh_the_copy_goes_out_as_osc52` (sink); `Cargo.toml` unchanged (ADR-020). Z2 round 3 (Opus medium): `aeb708572f4` copies transcript text as the message reads, wrapped lines joined and facts lines left out (P2-4, red first `tx_26_a_drag_over_wrapped_turns_copies_the_message_text`); `0dd7221f22e` loads the tmux buffer with `-w`, writes no OSC 52 inside tmux and words OSC 52 as sent (P2-5, three red-first `clipboard::tests`; the tmux behaviour is read from the tmux manual, not run, ADR-021) | Met | - |
| AC-025 | REQ-025 | Given the reopened round, When the row is built, Then: Jump to bottom (Q129): while the transcript is scrolled up a `Jump to bottom` button stands above the input, and a click on it or `End` jumps and re-pins the follow. | `ct tx_26_` prints at least `1` with the button, the click and `End`. Observed: `376fcc8c1c6`: `tx_26_a_scrolled_transcript_offers_jump_to_bottom` at 80x14 and 90x14, by one line and one page, click, `End` at rest and `End` at the draft's end; golden help and menu frames rewritten | Met | - |
| AC-026 | REQ-026 | Given the reopened round, When the row is built, Then: Open a link (Q129): Cmd-click, or Ctrl-click off macOS, on an `http` or `https` link in a reply opens it through `open` or `xdg-open`, any other scheme opens nothing, and a plain click on a link selects nothing extra. | `ct tx_26_` prints at least `1` with a faked opener, never a browser. Observed: `478949ae68a`: `tx_26_a_modified_click_opens_a_web_link_and_a_plain_click_selects_nothing` (Ctrl and Super map, `ftp` and a plain word open nothing) and `tx_26_a_ctrl_click_runs_the_opener_with_the_link` (fake opener script, then a missing one leaves `Open failed`). Z2 round 3 (Opus medium, P1-1): `75622582fae` opens a wrapped link whole from either half, read through each transcript row's wrap join; red first, `tx_26_a_modified_click_on_either_half_of_a_wrapped_link_opens_it_whole` at 80x24 opened `.../until/it/wra` | Met | - |
| AC-027 | REQ-027 | Given the reopened round, When the row is built, Then: Help and guides (Q129): help's Mouse group and the guides describe the in-app selection and copy on release, keep the native-selection key of round 2A for the terminal's own selection, and name `--no-mouse` as the way back to the terminal's copy-on-select. | `ct tx_26_` prints at least `1` with the help labels, and the playbook validates at 58/0. Observed: `916b87ea1cc`: `tx_26_help_names_the_mouse_when_the_app_starts_with_the_flag` with the six new labels, `-drag native select` and `--no-mouse`; USER-GUIDE.md, terminal-screen.md and the crate README updated; playbook PASS at 58 scenarios, 0 violations | Met | - |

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

Z2 round 3, the Opus medium review of the reopened rounds (Q127), returned REVISE with 0 P0, 1 P1 and 6 P2. All seven were fixed as new red-first commits in the 020.006 worktree (`75622582fae` to `9d5ee7b4b0b`) and recorded under AC-020, AC-023, AC-024 and AC-026 and in ADR-021. AC-026 holds again with P1-1 fixed. For the coordinator: the narrow Opus medium check of those seven commits closes this unit's review row; until it passes the round 3 rows in `evidence/review.md` read fixed, check pending.

Closed 2026-12-04 after round 2B (Q129): rows AC-023 to AC-027 add Claude Code's in-app selection set, each Met with its red-first commit, and every row reads Met. Round 2A (Q122, Q123, Q125, Q126, Q128) met AC-013 to AC-022.

Reopened 2026-12-04 for the mouse and start-up round (Q122, Q123, Q125, Q126): rows AC-013 to AC-022 are Unmet until built, so the unit is In Progress again. The first twelve rows stay Met. The operator ruled the four open questions under Q118 on 2026-12-04: the click on a list row is built here (#27, ADR-006 resolved), so AC-006 and AC-011 are Met; the Chat tab's `d` is built here with its own REQ-012 and AC-012 (#26, ADR-010, ADR-003 superseded); `d` keeps the 100-column threshold and the key map now says so (#28, ADR-002 confirmed). Z2 round 1 and round 2 both returned pass, so AC-010 is Met. The Q118 commits wait on the coordinator's narrow Fable review before the merge.
<!-- /ANCHOR:closure -->
