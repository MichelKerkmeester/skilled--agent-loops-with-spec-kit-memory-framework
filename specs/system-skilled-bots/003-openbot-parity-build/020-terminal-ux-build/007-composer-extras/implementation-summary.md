---
title: "Implementation Summary"
description: "Records the planned state of phase 20.7: the three composer-extras rows are planned and nothing is built yet."
trigger_phrases:
  - "composer extras implementation summary"
  - "phase 7 composer extras summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras"
    last_updated_at: "2026-12-02T02:30:39Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the child"
    next_safe_action: "Run tasks.md from its first task"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-007-summary"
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
| **Spec Folder** | 007-composer-extras |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing yet. The plan is written.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$CR` for `.skilled/crates/bots-tui`, `$SK` for `.skilled/skills/system-skilled-bots`, `$TS` for `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` for `$SK/USER-GUIDE.md`, `$TP` for `$SK/THIRD_PARTY_NOTICES.md`, `$F` for `$N/007-composer-extras` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 7: composer-extras

The three composer-extras rows of the 016.006 research land in the `bots-tui` crate. TX-06 holds a draft as one queued line to the same bot and conversation when `Enter` arrives during a send, draws it dim under the working line and sends it when the operator's own send returns, while `Up` keeps only its approved meaning and the queued line is sent as typed with no key editing it (D10). TX-15 lifts `codex-rs/tui/src/external_editor.rs` as `$CR/src/external_editor.rs` and binds `Ctrl+G` while typing, so the draft goes to a temporary file, the screen suspends the way `Ctrl+Z` does, `VISUAL` or else `EDITOR` runs on it, the file comes back as the draft and is deleted, and with neither variable set the status row says so (D8). TX-28 opens a file list on an `@` at a word start, narrows it as the operator types and inserts the chosen relative path as draft text on `Enter`, with the list from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, every path that has a component starting with `.` left out, sorted and capped at 200 entries, and no file content read (D9).

Each crate row gets a test named after it, so `ct tx_NN_` finds it. All three rows change keys, so the build opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/external_editor.rs` | Create | The lifted external-editor module of TX-15, with its Apache-2.0 header and attribution lines (D8) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The queue key of TX-06, the editor key of TX-15 and the at sign and file list keys of TX-28 |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The queued line, the editor handoff and the file list state the three rows read |
| `.skilled/crates/bots-tui/src/data.rs` | Modify | The queued line's send to the same bot and conversation (TX-06) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The dim queued line under the working line (TX-06) and the file list (TX-28) |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | The screen suspend and resume around the editor (TX-15) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | Registers `external_editor` (TX-15) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_06_` and `tx_28_` tests |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_15_` test of the editor round trip |
| `.skilled/crates/bots-tui/README.md` | Modify | The licence section names the lifted file (TX-15) and the key table gains the queue, editor and file-list keys |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | Names `codex-rs/tui/src/external_editor.rs` as the lifted source path (TX-15) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the footer lines gain the queue key, the editor key and the file list keys (TX-06, TX-15, TX-28) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The key table and the typing steps gain the file list keys (TX-28) |
| `evidence/review.md` | Create | The review rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | Only when a row changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | Only by updating an existing scenario, so the count stays 88 (Q130) |

### Gates

T000 runs these before the first write. Each reads `Not run` until then.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Not run |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the three key-changing rows may build (REQ-004) | Not run |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Not run |
| Crate order | No `Unmet` row in `006-history-and-search/acceptance-criteria.md`, the previous crate child (PD-1) | Not run |
| Codex commit (PD-14) | `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` written after the W10 check | Not run |
| Cargo.toml unchanged (PD-14) | The W8 check prints nothing | Not run |
| Struck rows (PD-17) | The rows of this child the approval record's `Struck rows:` line names, each closed `Waived` | Not run |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md
rg -c '\| Unmet \|' $N/006-history-and-search/acceptance-criteria.md
```

Base: (written at T000)
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

The build runs in six waves, one crate worker in the first and up to four doc workers in the second.

| Wave | Workers | Work | Verify |
|------|---------|------|--------|
| W1 | 1 | T000, then T001 to T003, one crate worker in sequence, one row per brief with its code and its test: TX-06, TX-15 and TX-28 | REQ-001, REQ-002 and REQ-003 |
| W2 | up to 4 | T004 to T007 in parallel on disjoint files: `$CR/README.md`, `$TS`, `$UG` and `$TP` | REQ-005 and the doc rows of REQ-001, REQ-002 and REQ-003 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-007 and REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-008 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-004, REQ-006, REQ-007, REQ-008 and REQ-009 |

### Deviations

None. The plan unit wrote these docs from the 020 plan as it stands. The child carries PD-1 (the crate order), PD-2 (the lift target), PD-9 (the file list), PD-11 (a frame fixture changes with its packet copy) and PD-13 (a playbook gap goes under Known Limitations here, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts).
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
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 88 scenarios (Q130) | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: lift TX-15 per PD-2, so `codex-rs/tui/src/external_editor.rs` lands as `$CR/src/external_editor.rs` with the Apache-2.0 header, the Codex NOTICE lines, the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md` | A lifted file keeps its notice and its source path is named, which is what keeps the lift lawful and traceable |
| D9: file list per PD-9, from `git ls-files --cached --others --exclude-standard` in the directory `bots ui` was started in, dot paths left out, sorted, at most 200 entries, a directory walk outside a git repository and no file content read | The cap and the dot filter keep the list short and the screen never opens a file, so the list cannot leak a secret or stall on a large tree |
| D10: a queued line is sent as typed and no key edits it | A queued line a key could edit would be a second draft, and the row states the line goes out as typed |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| REQ-001 `ct tx_06_` prints at least `1` | Not run. No `tx_06_` test exists at `31e19203852` |
| REQ-002 `ct tx_15_` prints at least `1` | Not run. No `tx_15_` test exists at `31e19203852` |
| REQ-003 `ct tx_28_` prints at least `1` | Not run. No `tx_28_` test exists at `31e19203852` |
| REQ-004 `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` | Not run. `001-key-map-delta/design/key-map.md` does not exist yet |
| REQ-005 `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1` | Not run. `THIRD_PARTY_NOTICES.md` does not name the path yet |
| REQ-006 `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Not run. Nothing has changed in the crate |
| REQ-007 `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0` | Not run. Z1 runs it after the code |
| REQ-008 `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Not run. `evidence/review.md` does not exist yet |
| REQ-009 `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Not run. Every acceptance row reads `Unmet` at plan time |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing is built.** Every row of `acceptance-criteria.md` reads `Unmet` and every task of `tasks.md` reads `[ ]`.
2. **The three key-changing rows wait on the operator.** TX-06, TX-15 and TX-28 bind no key until the last line of `001-key-map-delta/design/key-map.md` reads approved and met.
3. **The key that closes the file list is an open question.** TX-28's Target names `@`, typing and `Enter` and no key that closes the list without inserting, so `001-key-map-delta/design/key-map.md` decides it and this child binds only what it lists (D2).
4. **The crate order is serial.** The child cannot start until 019.003 is closed as a whole unit or released by an escape clause of PD-15, and 020.006 has merged, so its three rows run one after another in one worker slot.
5. **The lifted file is a copy.** TX-15 lands as a crate module with the Apache-2.0 header, the Codex NOTICE lines, the Ratatui attribution lines and a line saying the file was changed, so a later change in Codex does not arrive on its own (D8, PD-2).
6. **A frame fixture may change.** TX-06 draws a dim queued line under the working line and TX-28 draws a file list, so a frame may change. When it does, the crate copy and the packet copy change in one commit (PD-11).
7. **The file list is capped.** TX-28 lists at most 200 entries from `git ls-files` in the directory `bots ui` was started in, so a path outside that directory or past the cap is not offered (D9, PD-9).
8. **A playbook gap is recorded here, owned by the operator.** If a row changes a visible behaviour that no existing scenario covers, the gap goes under this section, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts, and the count stays 88 (Q130) (PD-13). No gap is known at plan time.
<!-- /ANCHOR:limitations -->

---
