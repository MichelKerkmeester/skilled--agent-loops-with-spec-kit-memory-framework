---
title: "Implementation Summary"
description: "Planned state of phase 20.3: the five composer rows are specified and nothing is built yet."
trigger_phrases:
  - "composer editing implementation summary"
  - "phase 3 composer summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing"
    last_updated_at: "2026-12-02T02:30:35Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the phase"
    next_safe_action: "Run tasks.md from its first task"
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
| **Status** | In Progress |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Four of the five rows are built and committed on branch `worktrees/649-openbot-020-003-composer-editing`, each with a test named after it: TX-02 (`1fe6b975e5c`), TX-11 (`d1955e22a38`), TX-13 (`c31ef7335fc`) and TX-27 (`19841ba7239`), with the guides in `dcc300cda6e`. Row 0 carried from 020.002 landed first as `6b40694b11d`: a lib test in `src/app.rs` that holds the loop's draw-failure exit through a pending SIGTERM. TX-10 is held (ADR-001), so this unit is not closed. The Fable review has not run.

### Phase 3: composer-editing

The five composer rows are built, each with a test named after it. The draft edits like a shell, a paste burst lands as one insertion, a modified Enter adds a line feed, a draft can be stashed and a long paste draws as a chip. Four of the five rows change keys, so the build opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/paste_burst.rs` | Create | The lifted paste-burst module of TX-10, with its Apache-2.0 header and attribution lines (D8) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The readline keys of TX-02, the modified Enter of TX-11, the stash key of TX-13 and the chip Backspace of TX-27 |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The draft edits, the stash field, the chip and the paste-burst insertion the five rows read |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | Routes a character burst through the lifted paste-burst module (TX-10) |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | Pushes the keyboard enhancement flags and pops them on exit (TX-11) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `paste_burst` (TX-10) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The dim `stash` mark in the composer frame title and the paste chip (TX-13, TX-27) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_02_`, `tx_10_`, `tx_13_` and `tx_27_` tests |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The `tx_02_` test of the typed answer |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_11_` test of the enhanced `Shift+Enter` sequence and the flag pop on exit |
| `.skilled/crates/bots-tui/README.md` | Modify | The licence section names the lifted file (TX-10) and the key table gains the stash key (TX-13) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | Names `codex-rs/tui/src/bottom_pane/paste_burst.rs` as the lifted source path (TX-10) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the footer lines gain the readline keys, the modified Enter and the stash key (TX-02, TX-11, TX-13) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The key table and the typing steps gain the stash key (TX-13) |
| `evidence/review.md` | Create | The review rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | Only when a row changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | Only by updating an existing scenario, so the count stays 58 |

### Gates

T000 runs these before the first write. Each reads `Not run` until then.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Passed: each `rg -c` printed nothing on the integration head `6a2cd6c9b1f` |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the four key-changing rows may build (REQ-006) | Passed: the check printed `1` |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Passed on the whole unit: `rg -c '\| Unmet \|'` on 019.003 printed nothing |
| Crate order | No `Unmet` row in `002-status-signals/acceptance-criteria.md`, the previous crate child (PD-1) | Read from the coordinator's dispatch: 020.002 still holds 3 `Unmet` rows for its held TX-01 (ADR-005) |
| Codex commit (PD-14) | `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` written after the W10 check | Not run: `gh api` is a network call the overnight order bars, and TX-10 is held (ADR-001, ADR-005) |
| Cargo.toml unchanged (PD-14) | The W8 check prints nothing | Passed: `git diff 6a2cd6c9b1f -- .skilled/crates/bots-tui/Cargo.toml` printed nothing |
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

- TX-10 is held, with REQ-002, REQ-007 and REQ-012 left `Unmet` (ADR-001, question #20).
- The crate rows were written by the orchestrator, not by workers (ADR-002).
- Help lists `Shift+Enter new line` without a terminal support query (ADR-003, question #22).
- Files beyond the Files list: `src/components/composer.rs` stands in for `view/panes.rs`, plus `src/event.rs`, `src/app.rs`, `tests/fixtures/bots` and `tests/golden/panels.txt` (ADR-004).
- The crate order wait was read from the coordinator's dispatch (ADR-005).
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
| `ct tx_02_`, `ct tx_10_`, `ct tx_11_`, `ct tx_13_` and `ct tx_27_` | `2`, `fail` (held), `2`, `1` and `1` at `19841ba7239` |
| `cargo fmt --check`, `cargo clippy -D warnings` and the full `cargo test` through `suite-lock.sh` | Exit 0, 0 and 0, with 755 passed and 0 failed at `19841ba7239` |
| The playbook validator, `scenarios=58` and `violations=0` | `PASS`, `scenarios=58`, `violations=0` |
| `THIRD_PARTY_NOTICES.md` naming the lifted source path | Held with TX-10 (ADR-001) |
| The Fable 5.2 medium review rows in `evidence/review.md` | Not run. The coordinator runs the Z2 review. |
| `validate.sh --strict` and the acceptance rows | AC-002, AC-007, AC-012 (held), AC-010 and AC-011 read `Unmet` |
| N6 watch: `flow::worker_send_has_no_deadline_and_its_own_group` | Passed in all 6 full locked suite runs of this unit, so no isolation run was needed |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **TX-10 is held.** No paste-burst module exists until the operator allows the read of the pinned Codex file (question #20).
2. **N5 stays a known limit.** `TerminalEvents::run` hands `&self.working` to the pump and no test holds that. `run` needs a real terminal, and the TX-11 pty test drives the screen but does not observe the tick rate, so no cheap test fell out of this unit.
3. **The paste-burst thresholds are the lifted file's.** TX-10 keeps the thresholds of `codex-rs/tui/src/bottom_pane/paste_burst.rs` rather than a value this child picks.
4. **The Alt keys depend on the terminal.** TX-02's `Alt+B`, `Alt+F` and `Alt+D` arrive only when the terminal sends Option as Meta, and otherwise macOS inserts a plain character such as ∫ or ƒ as draft text.
5. **A playbook gap is recorded here, owned by the operator.** If a row changes a visible behaviour that no existing scenario covers, the gap goes under Known Limitations here, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13). The count stays 58.
6. **The crate order is serial.** The child cannot start until 019.003 is closed as a whole unit or released by an escape clause of PD-15, and 020.002 has merged, so its five rows run one after another in one worker slot.
7. **The stash mark needs a framed composer.** The mark sits in the composer's top rule, which a short body does not draw.
<!-- /ANCHOR:limitations -->

---
