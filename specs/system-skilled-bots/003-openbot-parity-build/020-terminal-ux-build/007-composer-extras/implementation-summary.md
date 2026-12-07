---
title: "Implementation Summary"
description: "Records the build of phase 20.7: the queued line, the external editor port and the at-sign file list, with row 0, built, reviewed and closed on 2026-12-04."
trigger_phrases:
  - "composer extras implementation summary"
  - "phase 7 composer extras summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras"
    last_updated_at: "2026-12-04T22:00:00Z"
    last_updated_by: "020-007-close"
    recent_action: "Closed the child after the Z2 r2 narrow re-check passed"
    next_safe_action: "None, the child is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-007-summary"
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
| **Spec Folder** | 007-composer-extras |
| **Status** | Complete (2026-12-04) |
| **Completed** | 2026-12-04 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The three rows are built and every gate passes. The coordinator's Opus medium review (Q127) returned REVISE in round 1, the fix round landed and the round 2 narrow re-check returned PASS, so every acceptance row is Met.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$CR` for `.skilled/crates/bots-tui`, `$SK` for `.skilled/skills/system-skilled-bots`, `$TS` for `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` for `$SK/USER-GUIDE.md`, `$TP` for `$SK/THIRD_PARTY_NOTICES.md`, `$F` for `$N/007-composer-extras` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 7: composer-extras

The three composer-extras rows of the 016.006 research land in the `bots-tui` crate. TX-06 holds a draft as one queued line to the same bot and conversation when `Enter` arrives during a send, draws it muted directly above the composer (ADR-002) and sends it when the operator's own send returns, while `Up` keeps only its approved meaning and the queued line is sent as typed with no key editing it (D10). TX-15 lifts `codex-rs/tui/src/external_editor.rs` as `$CR/src/external_editor.rs` and binds `Ctrl+G` while typing, so the draft goes to a temporary file, the screen suspends the way `Ctrl+Z` does, `VISUAL` or else `EDITOR` runs on it, the file comes back as the draft and is deleted, and with neither variable set the status row says so (D8). TX-28 opens a file list on an `@` at a word start, narrows it as the operator types and inserts the chosen relative path as draft text on `Enter`, with the list from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, every path that has a component starting with `.` left out and sorted, every path read and at most 200 matches shown (Q132), and no file content read (D9).

Each crate row gets a test named after it, so `ct tx_NN_` finds it. All three rows change keys, so the build opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/external_editor.rs` | Create | The adapted Codex port of TX-15: the editor resolve, the owner-only draft file removed on every path and the start sweep (D8, D11) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | `Enter queue` while a send is out (TX-06), `Ctrl+G editor` (TX-15) and `@ file` at a word start (TX-28), with their conditions |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The queued line and its send on return, the editor handoff and its result, the file list and its keys; row 0's send outcomes, tab change and search fixes |
| `.skilled/crates/bots-tui/src/screens/chat.rs` | Modify | The queued line and the file list drawn above the composer, their click rows and the notice row's click offset (re-anchored from `view/panes.rs`, ADR-001) |
| `.skilled/crates/bots-tui/src/data.rs` | Modify | The file lister: `git ls-files` with a two-second limit or the four-level walk (TX-28) |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | The editor handoff and the listing thread; row 0's clean-exit print seam |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | `run_outside`, which turns the modes off around the editor and back on after (TX-15) |
| `.skilled/crates/bots-tui/src/event.rs` | Modify | The input pause the editor handoff waits on, so the editor gets every key (TX-15) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `external_editor` and runs the stale-draft sweep at start (D11) |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | Row 0: the executor audit line is not a send warning |
| `.skilled/crates/bots-tui/src/components/turn.rs` | Modify | Row 0: an empty reply draws a muted `(empty reply)` |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_06_`, `tx_15_` and `tx_28_` state tests and row 0's `tx_00_`, `tx_05_`, `tx_16_` and `tx_18_` cases |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_06_` held-send and `tx_15_` editor round trips |
| `.skilled/crates/bots-tui/tests/gallery.rs` | Modify | The composer-surroundings test gains the queued line and the file list (Q124 row 11) |
| `.skilled/crates/bots-tui/tests/render_keys.rs`, `tests/chat/flow.rs` | Modify | The sending footer reads `Enter queue`; row 0's `tx_25_` tab case |
| `.skilled/crates/bots-tui/tests/notices.rs` | Modify | Lists the lifted `src/external_editor.rs` |
| `.skilled/crates/bots-tui/tests/golden/chat.txt`, `lists.txt` and `design/chat-mockups.md` with its packet copy | Modify | The sending footer frames, both mockup copies in one commit (PD-11) |
| `.skilled/crates/bots-tui/README.md` | Modify | The licence section and file table name the lifted file, the key table gains the queue, editor and file-list keys |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | Names `codex-rs/tui/src/external_editor.rs` and the pinned commit with the NOTICE |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the typing footer gain the three rows |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The typing key table gains the file list, the queue and the editor |
| `decision-record.md`, `evidence/review.md` | Create | Six readings (ADR-001 to ADR-006) and the review row |
| `020-terminal-ux-build/006-history-and-search/` `implementation-summary.md` and `evidence/review.md` | Modify | Row 0: 020.006's file table and its Z2 round 1 rows |

### Gates

T000 ran on the merged head `7a7527a7b03`.

| Gate | Check | Result |
|------|-------|--------|
| D2 | The 018 units and 016.006 closed | Met: merged on `system-skilled-bots` before 020 opened, as 020.002 to 020.006 recorded |
| Approval | The last line of `001-key-map-delta/design/key-map.md` | Met: `rg -c` prints `1` |
| 019.003 wait (PD-15) | The whole unit or an escape | Met as 020.002 to 020.006 recorded it; unchanged since |
| Crate order | 006 merged | Met: `7a7527a7b03` is "Merge 020.006 round 2"; its review row is open, and its Z2 findings were built here as row 0 |
| Codex commit (PD-14) | `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` | Met: the Q120 lift source, sha256 `63d4c7a0e989ba14a9b8b4ad95185214cf8bce5feca0f12b10522b944b34cad7` checked before the port; nothing fetched |
| Cargo.toml unchanged (PD-14) | `git diff 7a7527a7b03 -- .skilled/crates/bots-tui/Cargo.toml` | Met: prints nothing |
| Struck rows (PD-17) | Rows the approval strikes | None struck |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md
rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md
```

Base: 7a7527a7b03
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The 020.007 build agent wrote every commit itself, one row at a time, new commits only (ADR-001, a D4 deviation under Q110). Row 0 came first and between the rows, as the coordinator sent it.

| Row | Commits | Red first |
|-----|---------|-----------|
| Row 0, scenario lane | `dc050492c92`, `52b8c8423c2`, `4a3fc1fbdb2`, `c67118bedbb` | three `tx_00_` tests |
| TX-06 | `d5214ff8d8d` | compile failure, then a stubbed queue in the pty test |
| Row 0, 020.006 Z2 | `b1ea7842b6e`, `a1e3a551b71`, `1a569a24188`, `e3321eed527`, `7bfc01cda87`, `90f773f9747`, `201b5312ca4`, `70ad92a5ac2` | one test per finding, six mutations for P2-6 |
| TX-15 | `e6f7fcdbf73` | a stubbed `Ctrl+G` in the pty and state tests |
| TX-28 | `e061e63c7d1` | compile failure against the sources before it |

### Deviations

ADR-001 to ADR-006 record each reading: the build agent wrote the rows itself on the re-anchored layout, the queued line stands above the composer and a failed first send sends it nowhere, the port's replacements and the terminal handoff, the file list owns its keys on its own row, the review and playbook criteria follow Q127 and Q130, and row 0's scope. Questions 35 and 36 in the state folder's questions file asked about a click on the queued line and a tab click while typing, and Q131 answered both. Z1 found no feature-catalog, playbook or contract page quoting a changed line, and Z5 found no `[planned: composer-extras]` tag, so neither the playbook nor the architecture map changed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: it builds only its three rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context | The research's review passed every row and each of the 28 rows lands in exactly one child, so a row built twice or not at all shows up on the phase map |
| D2: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` | All three rows change keys, and the operator approves a key change before it ships, so the delta is the only source of a bound key |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) | `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness is impossible and one owner at a time is the only safe order |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file | A brief that holds one change is reviewable, and the cap keeps two live workers off one file |
| D5: one Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order is to review with Fable only, so a usage limit stops the review and is reported rather than swapped |
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: lift TX-15 per PD-2, so `codex-rs/tui/src/external_editor.rs` lands as `$CR/src/external_editor.rs` with the Apache-2.0 header, the Codex NOTICE lines, the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md` | A lifted file keeps its notice and its source path is named, which is what keeps the lift lawful and traceable |
| D9: file list per PD-9, from `git ls-files --cached --others --exclude-standard` in the directory `bots ui` was started in, dot paths left out, sorted, at most 200 entries, a directory walk outside a git repository and no file content read | The cap and the dot filter keep the list short and the screen never opens a file, so the list cannot leak a secret or stall on a large tree |
| D10: a queued line is sent as typed and no key edits it | A queued line a key could edit would be a second draft, and the row states the line goes out as typed |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

Run on the build head from the worktree root; the numbers are the observed ones.

| Check | Result |
|-------|--------|
| REQ-001 `ct tx_06_` | Met: chat 5 and pty_smoke 1 `tx_06_` tests pass |
| REQ-002 `ct tx_15_` | Met: lib 4, chat 2 and pty_smoke 1 `tx_15_` tests pass; the pty case shows mode `-rw-------` while the editor runs, no draft after the edit or after an editor that exits 1, and the planted dead-pid draft gone after start |
| REQ-003 `ct tx_28_` | Met: chat 3 `tx_28_` tests pass in temporary folders they make, a failing `git ls-files` giving `no files` |
| REQ-004 key map approved | Met: `rg -c` prints `1` |
| REQ-005 notices name the path and the commit | Met: each `rg -c` prints at least `1`; `tests/notices.rs` checks the NOTICE line byte for byte |
| REQ-006 fmt, clippy, crate suite | Met: fmt and clippy `-D warnings` exit 0, and the crate suite through the lock exited 0 with 1012 passed, 0 failed, 1 ignored (the first run hit `posix_openpt` in two pty tests and was rerun once, as the rules say), and 1020 passed, 0 failed, 1 ignored at the Z2 r2 re-check |
| REQ-007 playbook | Met: `PASS ... scenarios=88 ... violations=0` after the merge into the integration branch (Q130: PASS and no violation, the count may rise) |
| REQ-008 review | Met: Z2 r1 REVISE (P0 0, P1 1, P2 6), the fix round `76c788cf0d8` to `c9df1400737`, then Z2 r2 PASS (P0 0, P1 0, P2 1 deferred), every fix test red under its mutation. The pass count prints `10` and the fail count prints nothing (Q127 amended the Fable-only wording) |
| REQ-009 strict validation, no `Unmet` | Met: `RESULT: PASSED` and the `Unmet` count prints nothing |
| REQ-010 Cargo.toml | Met: `git diff 7a7527a7b03 -- .skilled/crates/bots-tui/Cargo.toml` prints nothing |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Manual verification and CHK-020 stay open.** No manual run of the screen was made at the close, and CHK-020's regex looks for the fix sha in the first column, where the record keeps it in the Fix column.
2. **A queued line takes no edit.** D10 holds, so a click on it focuses the composer. Q131 kept D10 on question 35.
3. **The file list keys sit on the list's own row.** The key map puts them on footer line 1. ADR-004 keeps them on the list's key row, as the transcript search does, footer line 1 drops the keys the list takes, and a click on a file row is not built. The 200 cap falls on the matches shown, not the listing, as the operator ruled in Q132 (`3f51fd3e7ca`, red first `tx_28_a_file_past_the_first_200_is_found_by_its_name`). Its review row reads `open` until the coordinator re-checks it. The walk outside a repository reads every file four levels deep with no entry cap, under the same two-second limit as `git ls-files`, and a walk past it shows `no files` (`2544a689d55`, red with the limit removed `data::tests::tx_28_a_walk_past_the_limit_gives_no_files`). The goal's D9 carries the Q132 reading.
4. **A tab click while typing switches the tab.** Q131 ruled on question 36 that it does, keeping the draft as `Alt+1..4` does, and the Z2 r1 fix round built it.
5. **An editor that leaves the terminal in an odd state is not repaired beyond the modes.** The screen turns its own modes back on and repaints. A `Ctrl+C` typed into an editor that does not take raw mode no longer quits the screen, since the fix round drops that interrupt, but a `Ctrl+\` there still sends the whole group a quit signal the screen does not catch.
6. **The lifted file is a copy.** A later change in Codex does not arrive on its own (D8).
7. **No playbook gap is filed.** No existing scenario quotes the three rows; the scenarios lane (Q130) covers new UI scenarios.
8. **A line written for another conversation of the same bot.** A failed send's text still goes into the draft shown for its bot whatever the conversation, since the send result carries none, and a queued line for elsewhere survives only as the status note `queued line to <bot> not sent`. Z2 r2 recorded it as a deferred P2 for the next crate unit that touches the send path. Closed 2026-12-05 by `4a6e2dd831f`: the send result carries its conversation, and the failed line returns only to the draft it was sent from.
<!-- /ANCHOR:limitations -->

---
