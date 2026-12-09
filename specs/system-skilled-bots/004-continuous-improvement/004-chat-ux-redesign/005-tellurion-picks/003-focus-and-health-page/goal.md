---
title: "Goal: Phase 3: focus-and-health-page"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/003-focus-and-health-page"
    last_updated_at: "2026-12-08T10:30:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Nothing left to run"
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
# Goal: Phase 3: focus-and-health-page

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Make the bots screen mark a run seen and ring its bell only while the operator is at the terminal, and show on one health page what each bot and listener needs, using only the status read the screen already gets.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The `bots` CLI, the runtime and every JSON payload stay as they are. The health page reads only fields the status read already carries. |
| D2 | Until the first focus report the focus state is unknown. Unknown marks a run seen as a focused screen does and rings as an unfocused screen does, so a terminal that never reports focus keeps today's behavior exactly. |
| D3 | A notice skipped while the screen is focused still counts as named, so it never posts after the operator has already seen the item. |
| D4 | `Alt+S` binds on the main and inbox contexts only, never while a chat draft is being typed. |
| D5 | The health page draws a bot's fix command as text on a row of its own. The screen never runs it. |
| D6 | Every test that makes a `bots-tui-*` folder removes it through a guard when the test ends, so the `$TMPDIR` count does not grow over a suite run. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib terminal`, `--lib focus` and `--test end_to_end focus` each print `test result: ok` with `0 failed`, and their output lists `focus_reports_are_off_on_every_way_out_and_back_on_after`, `focus_a_run_that_lands_unfocused_stays_unseen_until_focus_returns` and `focus_the_bell_waits_for_the_terminal_to_lose_focus` as `ok`.
- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib model`, `--lib health` and `--test render_keys health` each print `test result: ok` with `0 failed`, and their output lists `status_row_without_health_fields_parses_empty`, `health_payload_text_passes_through_printable` and `health_alt_s_opens_the_page_and_three_keys_close_it` as `ok`.
- [x] One full `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` run leaves the `$TMPDIR/bots-tui-*` count the same or lower, and `find "$TMPDIR" -maxdepth 1 -name 'bots-tui-*' -newer` against a marker file touched before the run lists nothing.
- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib a_send_in_flight` prints `test result: ok` with `a_send_in_flight_leaves_no_stderr_file_for_a_quit_to_strand` listed as `ok`, and a full suite run leaves the `ls "$TMPDIR" | grep -c bots-ui-chat` count unchanged.
- [x] A full suite run prints 16 `test result: ok` lines and no `FAILED` or `panicked` line. From the crate folder, `cargo clippy --release --locked --all-targets -- -D warnings` and `cargo fmt --check` exit 0, `bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh` exits 0 with no `still failing:` line, and `rg -n '^//!.{98,}$' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/palette.rs` prints nothing.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0`, and `rg -c 'Alt\+S'` prints a count above zero for `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, `.skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

The evidence is the result recorded in the phase's acceptance criteria and implementation summary, observed on 2026-12-08. No suite command was run again for this goal. The palette width search was run once on 2026-12-08, read-only.

| Item | State | Evidence |
|------|-------|----------|
| Focus reports go on and off with every terminal mode (AC-001) | Done | `acceptance-criteria.md` AC-001: `--lib terminal` printed `test result: ok. 23 passed; 0 failed` with `focus_reports_are_off_on_every_way_out_and_back_on_after ... ok`. |
| Focus state and the seen rule (AC-002, AC-003) | Done | AC-002 and AC-003: `--lib focus` printed `test result: ok`, with `focus_a_run_that_lands_unfocused_stays_unseen_until_focus_returns` and `focus_unknown_and_focused_mark_the_shown_run_at_once` among its passing tests. |
| The bell waits for focus loss (AC-004) | Done | AC-004: `--test end_to_end focus` printed `test result: ok. 1 passed; 0 failed` with `focus_the_bell_waits_for_the_terminal_to_lose_focus ... ok`. |
| The eight optional status fields parse (AC-005) | Done | AC-005: `--lib model` printed `test result: ok. 15 passed; 0 failed`, with `status_row_without_health_fields_parses_empty ... ok`. |
| Alt+S opens, scrolls and closes the page (AC-006) | Done | AC-006: `--test render_keys health` printed `test result: ok. 3 passed; 0 failed`, with `health_alt_s_opens_the_page_and_three_keys_close_it ... ok`. |
| Page blocks, listener lines, calm line and printable (AC-007, AC-008) | Done | AC-007 and AC-008: `--lib health` printed `test result: ok. 9 passed; 0 failed`, with `health_payload_text_passes_through_printable ... ok`. |
| Temp folders do not grow over a suite run (AC-009) | Done | AC-009: four full runs each read 205,553 `bots-tui-*` folders before and after, and `find -newer` on a marker listed 0. |
| A pty case folder is removed after a panic (AC-013) | Done | AC-013: the throwaway panicking case left no `bots-tui-pty-*` folder under the guard, and the old `case_dir` left one. The throwaway case was then deleted. |
| A chat send leaves no stderr file (AC-015) | Done | AC-015: `a_send_in_flight_leaves_no_stderr_file_for_a_quit_to_strand` failed on the old send and passed on the fix; the `cli::` tests printed `test result: ok. 44 passed; 0 failed`. |
| Suite, clippy, fmt and frames pass (AC-010) | Done | AC-010 and the Verification table in `implementation-summary.md`: each suite run printed 16 `test result: ok` lines, clippy and fmt exited 0, and `write-frames.sh` exited 0 with no `still failing:` line. |
| palette.rs doc lines fit 100 columns (AC-014) | Done | AC-014, and a read-only `rg -n '^//!.{98,}$'` on `src/layout/palette.rs` on 2026-12-08 printed nothing and exited 1. |
| The four skill documents and the playbook (AC-011, AC-012) | Done | AC-011: `rg -c 'Alt\+S'` counts were above zero in each document. AC-012: the playbook validator printed `PASS` with `violations=0 warnings=0`. |

### Deviations and findings

| Item | Note |
|------|------|
| Review gate status conflicts | `acceptance-criteria.md` closes the phase with the review gate approved at 96/100. `implementation-summary.md` says the review gate has not run and that the orchestrator runs it. This goal ticks no review-gate criterion. The operator needs to say which record is current. |
| AC-010 count predates three later additions | AC-010 records 1,300 tests passed and library 654 on the final code. `implementation-summary.md` records 1,301 and 655 after AC-013 to AC-015 were added. Criterion 5 cites no count. |
| The focus filter count does not reconcile | The `--lib focus` run recorded 6 passed, and AC-002 and AC-003 list six tests. The terminal test `focus_reports_are_off_on_every_way_out_and_back_on_after` also contains `focus`, so the filter should match it too. Criterion 1 names tests instead of a count. |
| Bell test location | AC-004 and the plan named `--lib app`, but the test sits in `tests/end_to_end.rs` beside `ui_10`. The plan now names that command. |
| Gallery states added outside the file list | `tests/gallery.rs` and `tests/gallery/panels.rs` gained the `blocks` and `calm` states, because the gallery registers each new component's states. The spec's file list does not name them. |
| Old temp folders remain | The `bots-tui-*` entries from earlier runs stay in `$TMPDIR`. The orchestrator removes them, as the spec's out-of-scope list says. |
<!-- /ANCHOR:log -->
