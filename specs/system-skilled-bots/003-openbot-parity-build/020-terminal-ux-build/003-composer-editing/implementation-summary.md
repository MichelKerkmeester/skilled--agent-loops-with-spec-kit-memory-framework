---
title: "Implementation Summary"
description: "Phase 20.3: all five composer rows are built, TX-10 as a port of the pinned Codex file under Q113; the Z2 review passed in round 2, and the TX-10 fix round waits on its narrow re-check."
trigger_phrases:
  - "composer editing implementation summary"
  - "phase 3 composer summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing"
    last_updated_at: "2026-12-04T09:20:00Z"
    last_updated_by: "020-003-tx10-fix"
    recent_action: "Fixed the seven TX-10 re-review findings"
    next_safe_action: "None: the unit is closed; the last check's two P2s are built in 020.005 row 0"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-003-summary"
      parent_session_id: null
    completion_pct: 0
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
| **Spec Folder** | 003-composer-editing |
| **Status** | Complete |
| **Completed** | 2026-12-04 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Four of the five rows are built and committed on branch `worktrees/649-openbot-020-003-composer-editing`, each with a test named after it: TX-02 (`1fe6b975e5c`), TX-11 (`d1955e22a38`), TX-13 (`c31ef7335fc`) and TX-27 (`19841ba7239`), with the guides in `dcc300cda6e`. Row 0 carried from 020.002 landed first as `6b40694b11d`: a lib test in `src/app.rs` that holds the loop's draw-failure exit through a pending SIGTERM. TX-10 was held (ADR-001) until the operator allowed one read of the pinned Codex file (Q113); it is built as `b3eef457f74`, after a row 0 that carries three P2s of the 020.002 TX-01 re-review: `a3bb106855f` (N-1, N-2) and `c58d7238b99` (N-3). The Fable Z2 review returned REVISE with 0 P0, 1 P1 and 6 P2, and fix round 1 answers every finding in new commits on the integration head `d69bb25f9fc` (see `evidence/review.md`). Z2 round 2 read fix round 1 and returned PASS with 0 P0, 0 P1 and 2 P2. The close answers both in `167e1dec116`: the send fills the chips in one pass over the draft, so a paste that quotes another chip's label reaches the bot as pasted, and two cases hold the saved draft clause and the every-copy clause of ADR-006. The narrow re-review of the TX-10 round returned REVISE with 0 P0, 2 P1 and 5 P2, and the TX-10 fix round answers all seven in new commits `815af9b9edb` to `1410aa72e22` (see `evidence/review.md`): a held key goes before a non-ASCII character, the detector is fed only while a typed line holds the keys, the NOTICE line is quoted byte for byte, a short non-ASCII pasted line no longer sends, and the loop's flush, the release before a paste and the `--bell` call each have a test. Every acceptance row is Met. The unit stays In Progress until the coordinator's narrow Fable re-check of the fix round.

### Phase 3: composer-editing

All five composer rows are built, each with a test named after it. The draft and the typed answer edit like a shell (TX-02), a modified or escaped Enter adds a line feed (TX-11), a draft can be set aside with `Ctrl+S` (TX-13) and a paste of more than ten lines draws as one chip that sends in full (TX-27). After fix round 1 the chip is one unit: the caret steps over it, a delete that touches it takes it whole, and its paste is kept while the draft, the stash, the saved draft or the put back text holds it (ADR-006). A terminal that sends a paste as a fast run of keys has the run taken as one paste (TX-10): `src/paste_burst.rs` is the lifted Codex detector and the loop feeds it while a typed line holds the keys, so a run is one draft edit, takes the chip path and acts as no shortcut or confirm; on a list, keys that arrive together each act (ADR-008). The key-changing rows were built after `001-key-map-delta/design/key-map.md` read approved on its last line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The readline keys of TX-02, the modified and escaped Enter of TX-11 and the stash key of TX-13, each with its help label |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The draft edits, the modified Enter fallback, the stash and the chip, the chip rule of fix round 1 and the exit hint naming a stash |
| `.skilled/crates/bots-tui/src/event.rs` | Modify | Maps `Shift+Enter` and `Alt+Enter` (TX-11); fix round 1 puts the pump loop tests under the test lock |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | Pushes the keyboard enhancement flag and pops it on every way out (TX-11) |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | Row 0: the lib test that holds the draw-failure exit through a pending SIGTERM. TX-10 round: the notifier detection only under `--bell`, and `feed` and `flush_burst`, which run a message through the burst detector, with the loop's shorter wait while it holds a key. TX-10 fix round: the typed-line gate `takes_text`, the release before a non-ASCII character, the direct-insert return check, `run_with_detect` and their tests |
| `.skilled/crates/bots-tui/src/paste_burst.rs` | Create | The lifted Codex paste-burst detector, Apache-2.0, with its header, NOTICE lines and statement of changes (TX-10, D8) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `paste_burst` |
| `.skilled/crates/bots-tui/src/notify_osc.rs` | Modify | The changed-file statement names the two tests the crate wrote into the file (TX-01 row 0) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | The paste-burst entry with its source path, the pinned commit and the pointer to the Apache-2.0 text, and the two tests named in the notification entry; the TX-10 fix round quotes the NOTICE line with its two U+00A0 |
| `.skilled/crates/bots-tui/src/components/composer.rs` | Modify | The `stash` mark in the composer's top rule (TX-13), standing in for `view/panes.rs` (ADR-004) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_02_`, `tx_11_`, `tx_13_` and `tx_27_` tests, and the fix round cases |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The `tx_02_` test of the typed answer |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_11_` test of `Shift+Enter`, `Alt+Enter` and the flag pop on exit; the TX-10 round adds the `tx_10_` pty test and waits for the held notice in the TX-01 test; the TX-10 fix round puts the approve test's original wait back |
| `.skilled/crates/bots-tui/tests/notices.rs` | Create | Holds the Codex NOTICE line byte for byte in both lifted files and both notices entries (TX-10 fix round) |
| `.skilled/crates/bots-tui/tests/fixtures/bots` | Modify | The fake CLI logs further stdin lines, so the chip test sees all thirty (ADR-004) |
| `.skilled/crates/bots-tui/tests/golden/panels.txt` | Modify | The help frames that gained the new labels |
| `.skilled/crates/bots-tui/README.md` | Modify | The chat key table gains the stash, readline and new-line keys, and the paste paragraph names the chip and the burst; the licence section and module table name `src/paste_burst.rs`, and the read of `TERM_PROGRAM` and `TMUX` is said to happen only under `--bell`; the TX-10 fix round says only a typed line, a menu or a prompt holds a fast run |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table gains the composer keys, and the paste paragraph describes the chip |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The chat and answer key tables gain the composer keys, and the paste paragraph names the chip |
| `decision-record.md`, `acceptance-criteria.md`, `tasks.md`, `implementation-summary.md`, `evidence/review.md` | Modify or Create | The unit records |

No mockup, architecture, golden or playbook file changed in the TX-10 round. `Cargo.toml` and `Cargo.lock` were not touched by this unit; the `license` line came with the merged 020.002 fix round (Q117).

### Gates

T000 runs these before the first write. Each reads `Not run` until then.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Passed: each `rg -c` printed nothing on the integration head `6a2cd6c9b1f` |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the four key-changing rows may build (REQ-006) | Passed: the check printed `1` |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Passed on the whole unit: `rg -c '\| Unmet \|'` on 019.003 printed nothing |
| Crate order | No `Unmet` row in `002-status-signals/acceptance-criteria.md`, the previous crate child (PD-1) | Read from the coordinator's dispatch: 020.002 still holds 3 `Unmet` rows for its held TX-01 (ADR-005) |
| Codex commit (PD-14) | `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` written after the W10 check | Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc. Not checked with `gh api`: the operator allowed one read-only fetch of the file at that commit (Q113), made by the coordinator, and no other network call |
| Cargo.toml unchanged (PD-14) | The W8 check prints nothing, amended under Q117 to the dependency lines | Passed in the TX-10 round: the dependency filter on `git diff 6a2cd6c9b1f -- .skilled/crates/bots-tui/Cargo.toml` printed nothing and the `Cargo.lock` diff 0 lines; the one changed line is the `license` field (Q117) |
| Struck rows (PD-17) | The rows of this child the approval record's `Struck rows:` line names, each closed `Waived` | Passed: the approval record strikes none of this child's rows |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $N/002-status-signals/acceptance-criteria.md
rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md
git merge-base --is-ancestor <019.003 merge sha> HEAD
rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md
rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md
rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md
rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'
```

Base: 6a2cd6c9b1f
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Row 0 and the four crate rows were built in order by the unit orchestrator, one commit each, every one with a red run recorded in its commit body, a golden rewrite where a frame changed and a locked full suite before the commit (ADR-002). The three guide edits ran as three cli-pi workers at once, one file each, and their diffs were read before the commit. Vibe was not used: its launcher reads the keychain.

The build runs in six waves, one crate worker in the first and up to four doc workers in the second.

| Wave | Workers | Work | Verify |
|------|---------|------|--------|
| W1 | 1 | T001 to T005, one crate worker in sequence, one row per brief with its code and its test: TX-02, TX-10, TX-11, TX-13 and TX-27 | REQ-001 to REQ-005 |
| W2 | up to 4 | T006 to T009, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG` and `$TP` | REQ-007 and the doc rows of REQ-001, REQ-003 and REQ-004 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-010 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-006, REQ-008, REQ-009, REQ-010 and REQ-011 |

### Deviations

- TX-10 was held until Q113 and then built as `b3eef457f74` (ADR-001). The loop feeds the lifted detector, and a retro grab is replaced by holding the run from that key (ADR-008).
- REQ-012 and AC-012 read the dependency freeze as amended under Q117: only the `license` field may differ (ADR-008).
- `answers_one_item_in_a_pseudo_terminal` sent its return within 8 ms of a held `]`, which the lifted machine joined as a pasted run, so the TX-10 round made it wait for the Inbox underline. The fix round feeds the detector only while a typed line holds the keys, and the test has its original wait back (ADR-008).
- The TX-10 fix round started on its own head `14d95dc19f6`: the coordinator's merge of it into `origin/system-skilled-bots` had not landed after 20 minutes of fetching every minute, so `origin/system-skilled-bots` is merged after the fix commits.
- The subject of `c58d7238b99` is 82 characters, over the 80 the brief sets. Commits are never amended, so it stays.
- The crate rows were written by the orchestrator, not by workers (ADR-002).
- Help lists `Shift+Enter new line` without a terminal support query (ADR-003, question #22).
- Files beyond the Files list: `src/components/composer.rs` stands in for `view/panes.rs`, plus `src/event.rs`, `src/app.rs`, `tests/fixtures/bots` and `tests/golden/panels.txt` (ADR-004).
- The crate order wait was read from the coordinator's dispatch (ADR-005).
- The TX-02 commit `1fe6b975e5c` names the golden frame "help: the keys on a short inbox 80x24 mono", but the ascii frame of the same name changed too. The rewrite matches the code; only the commit body leaves the ascii frame out.
- Fix round 1 chose the chip-as-one-unit rule over expanding a chip before an edit (ADR-006).
- AC-011 stays Unmet with the three TX-10 rows, where the close ruling named it Met, because its own check counts the Unmet rows (ADR-007).
- The docs commit `dcc300cda6e` states `rg -c 'Ctrl\+W'` and `rg -c 'Ctrl\+S'` counts of 16 and 1 for `terminal-screen.md`. The observed counts were 4 and 2. The checks still pass, but the commit body's numbers are wrong.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: it builds only its five rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context | The research's review passed every row and each of the 28 rows lands in exactly one child, so a row built twice or not at all shows up on the phase map |
| D2: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` | Four of the five rows change keys, and the operator approves a key change before it ships, so the delta is the only source of a bound key |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) | `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness is impossible and one owner at a time is the only safe order |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file | A brief that holds one change is reviewable, and the cap keeps two live workers off one file |
| D5: one Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order is to review with Fable only, so a usage limit stops the review and is reported rather than swapped |
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: lift TX-10 per PD-2, `codex-rs/tui/src/bottom_pane/paste_burst.rs` lands as `$CR/src/paste_burst.rs` with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md` | The lifted file keeps its notice and its source path is named, so the licence stays clean |
| D9: chip per PD-8, a paste over ten lines draws as the chip `[pasted N lines]` in the composer and sends in full, and with the caret just after a chip `Backspace` removes the whole chip | The chip keeps a long paste from filling the composer while the send still carries every line |
| D10: `Ctrl+U` keeps its approved clear-draft action, and Alt keys insert as text when Option is not Meta | `Ctrl+U` is already approved in the key map, and a terminal that does not send Option as Meta must still type a character |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `ct tx_02_`, `ct tx_10_`, `ct tx_11_`, `ct tx_13_` and `ct tx_27_` | `2`, `fail` (held), `2`, `1` and `1` at `19841ba7239`; `ct tx_10_` `2` at `b3eef457f74` (lib 6, pty_smoke 1) |
| `cargo fmt --check`, `cargo clippy -D warnings` and the full `cargo test` through `suite-lock.sh` | Exit 0, 0 and 0, with 755 passed and 0 failed at `19841ba7239` |
| The playbook validator, `scenarios=58` and `violations=0` | `PASS`, `scenarios=58`, `violations=0` |
| `THIRD_PARTY_NOTICES.md` naming the lifted source path | At `b3eef457f74`: the source path `1`, the pinned commit `2`; the file's `OpenAI Codex` and `Copyright 2025 OpenAI` `2` each |
| The Fable 5.2 medium review rows in `evidence/review.md` | Z2 round 1 returned REVISE 0/1/6 and fix round 1 answered all seven. Z2 round 2 returned PASS 0/0/2, so each `z2-` row reads `pass`. The two `z2r2-` rows read `open` until the coordinator's narrow Fable check of `167e1dec116` |
| Fix round 1 at `39db9e8b300`: `cargo fmt --check`, clippy `-D warnings` and the full `cargo test` through `suite-lock.sh` | Exit 0, 0 and 0, with 760 passed, 0 failed and 1 ignored (lib 406, answer_flow 45, architecture 4, chat 98, cli_client 17, end_to_end 7, gallery 4, golden 5, panes 99, pty_smoke 15, render_keys 60) |
| Fix round 1: the npm suite through `suite-lock.sh` | Exit 0, 1628 passed (1628) at `39db9e8b300` |
| Fix round 1: the playbook validator | `PASS`, `scenarios=58`, `violations=0` |
| Close at `167e1dec116`: `cargo fmt --check`, clippy `-D warnings` and the full `cargo test` through `suite-lock.sh` | Exit 0, 0 and 0, with 763 passed, 0 failed and 1 ignored (lib 406, answer_flow 45, architecture 4, chat 101, cli_client 17, end_to_end 7, gallery 4, golden 5, panes 99, pty_smoke 15, render_keys 60) |
| Close: the npm suite through `suite-lock.sh` | Exit 0, 1628 passed (1628), 73 files |
| Close: the playbook validator | `PASS`, `scenarios=58`, `violations=0` |
| `validate.sh --strict` and the acceptance rows | AC-002, AC-007 and AC-012 (held) and AC-011 (ADR-007) read `Unmet`; AC-010 reads `Met` on the round 2 pass |
| TX-10 round at `b3eef457f74`: `cargo fmt --check`, clippy `-D warnings` and the full `cargo test` through `suite-lock.sh` | Exit 0, 0 and 0, with 831 passed, 0 failed and 1 ignored. Row 0 at `c58d7238b99`: 819 passed, 0 failed, 1 ignored |
| TX-10 round: the npm suite through `suite-lock.sh` | Exit 0, 1651 passed (1651), 74 files |
| TX-10 fix round at `1410aa72e22`: `cargo fmt --check`, clippy `--locked --all-targets -D warnings`, the full `cargo test --locked` and the npm suite, each suite through `suite-lock.sh` | Exit 0, 0, 0 and 0: 840 passed, 0 failed and 1 ignored (lib 435, notices 1), and 1651 passed in 74 files. Playbook `PASS`, `scenarios=58`, `violations=0`; strict `RESULT: PASSED` after `repair-derived.cjs --apply`; check-goal 5/5 |
| TX-10 round: the playbook validator | `PASS`, `scenarios=58`, `violations=0` |
| TX-10 round: `validate.sh --strict` and the acceptance rows | `RESULT: PASSED` after `repair-derived.cjs --apply` re-derived `graph-metadata.json`; `rg -c '\| Unmet \|'` prints nothing, so all twelve rows are Met |
| N6 watch in the TX-10 round | `flow::worker_send_has_no_deadline_and_its_own_group` passed in the two full locked suite runs whose logs were kept, row 0 and the TX-10 head. A third run, stopped by the `answers_one_item_in_a_pseudo_terminal` wait that ADR-008 records, was overwritten before it was read for this test |
| N6 watch: `flow::worker_send_has_no_deadline_and_its_own_group` | Passed in all 8 full locked suite runs of this unit, the close run included. The close spent its bounded look on it: 0 of 20 alone, 0 of 24 whole chat binaries four at a time and 0 of 40 ten at a time. Known Limitations row 9 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Inside a typed line, a key and a return within 8 ms join as a paste.** The lifted detector holds a lone key one window there, and a return in that window joins it as a pasted run. On a list the detector is not fed, so keys that arrive together each act. The caller skips the source's `decide_begin_buffer`, so a three-character input-method commit counts as a run and an Enter within 120 ms of it adds a line feed (ADR-008).
2. **N5 stays a known limit.** `TerminalEvents::run` hands `&self.working` to the pump and no test holds that. `run` needs a real terminal, and the TX-11 pty test drives the screen but does not observe the tick rate, so no cheap test fell out of this unit.
3. **The paste-burst thresholds are the lifted file's.** TX-10 keeps the thresholds of `codex-rs/tui/src/bottom_pane/paste_burst.rs` rather than a value this child picks. The burst stamp is the time the loop took a message from its channel, so messages queued behind a slow draw share one time; stamping in the event thread would be a wider change to `src/event.rs`.
4. **The Alt keys depend on the terminal.** TX-02's `Alt+B`, `Alt+F` and `Alt+D` arrive only when the terminal sends Option as Meta, and otherwise macOS inserts a plain character such as ∫ or ƒ as draft text.
5. **A playbook gap is recorded here, owned by the operator.** If a row changes a visible behaviour that no existing scenario covers, the gap goes under Known Limitations here, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13). The count stays 58.
6. **The crate order is serial.** The child cannot start until 019.003 is closed as a whole unit or released by an escape clause of PD-15, and 020.002 has merged, so its five rows run one after another in one worker slot.
7. **The stash mark needs a framed composer.** The mark sits in the composer's top rule, which a short body does not draw.
8. **The push after a `Ctrl+Z` continue has no test.** `suspend` stops the whole process group with SIGTSTP behind the process-wide guard and a session check, so a lib test would stop the test runner. The re-push is read in code only.
9. **One send test has failed twice under load and was not reproduced.** `flow::worker_send_has_no_deadline_and_its_own_group` (`tests/chat/flow.rs`) failed once in the 020.002 round 3 review, where the fake CLI logged `fixture-chat-fds stdout=open` instead of `stdout=null`, and once in this unit's round 2 review, in a mutation run beside a full suite, with no message kept. It holds no fixed sleep or deadline of its own: the two second floor is the fake CLI's own `sleep 2`, which the send waits out with no deadline. The close ran it 0 failed of 20 alone, 0 of 24 whole chat binaries four at a time and 0 of 40 ten at a time, so no cause was confirmed and the test is unchanged. The one captured failure points at the fake CLI's `[ /dev/fd/1 -ef /dev/null ]` probe rather than at the send, which opens stdout on `/dev/null` with `Stdio::null()`. That reading is inferred; a captured failure with the whole fake CLI log would confirm or refute it.
<!-- /ANCHOR:limitations -->

---
