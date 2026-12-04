---
title: "Implementation Summary"
description: "Records the planned state of phase 20.6: the six history and search rows are planned and nothing is built yet."
trigger_phrases:
  - "history and search implementation summary"
  - "phase 6 history and search summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search"
    last_updated_at: "2026-12-02T02:30:38Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the child"
    next_safe_action: "Run tasks.md from its first task"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-006-summary"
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
| **Spec Folder** | 006-history-and-search |
| **Status** | In Progress |
| **Completed** | Not yet: all six rows built, the Opus medium review pending |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Built on 2026-12-04 by the 020.006 build agent (ADR-001): row 0, which fixes the seven findings of the Opus medium review of 020.004's reopened rounds (`75622582fae` to `9d5ee7b4b0b`, records `464e5965a55`), then TX-12 (`f5092e3568e`), TX-18 with the carried F-1 (`801522ac772`), TX-05 (`56616d258c8`), TX-16 (`f5755d4eb41`) and TX-22 (`a28d9836fbf`), each red first, and the coordinator's extra row that narrows `chat_send_leaves_no_stderr_file` to its own file (`da40db094c0`). Round 2 first built the coordinator's four items from the narrow check of 020.004's round 3, each red first: the start-up typing window ends when the first status read lands (`2e5743cf3f9`), `?` and `/` as the first key are held by a test (`ae5a87dd755`), a link glued to CJK text opens (`a41b263d28e`), and ADR-020 and the selection module's doc match the copy (`cd3d593d7e5`), recorded in 020.004's review log (`999c0e84d10`). Then TX-25, the `print` menu command (`8b324817fe0`, ADR-005), a golden frame of the transcript viewer (`9d53cf5a614`) and the three guides (`6d38f15138a`). The unit stays In Progress until the coordinator's Opus medium review. The keys of each open line are owned by that line (ADR-002), and search matches take the `row_selected` role (ADR-003). The plan text below is kept as written.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$CR` for `.skilled/crates/bots-tui`, `$SK` for `.skilled/skills/system-skilled-bots`, `$TS` for `$SK/skilled-bot-status/references/terminal-screen.md`, `$UG` for `$SK/USER-GUIDE.md`, `$F` for `$N/006-history-and-search` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 6: history-and-search

The six history and search rows of the 016.006 research land in the `bots-tui` crate. TX-05 opens a reverse search over the seeded in-memory history on `Ctrl+R`, narrows to the newest line holding the typed text, steps to older matches on a second `Ctrl+R`, puts the match in the draft on `Enter` and restores the draft on `Esc`. TX-12 jumps to the first message on `Home` and to the newest on `End`, pins the follow again and names `End` in the newer marker in place of `PgDn`. TX-16 opens a search line on `Ctrl+F`, highlights the matches, jumps to the nearest on `Enter` and steps through them with `n` and `N`. TX-18 opens the whole transcript full screen on `Ctrl+O` with its own scroll. TX-22 names the newest operator line above a scrolled window, dimmed and clipped. TX-25 writes the shown conversation to the shell scrollback as plain text when the screen exits, as the menu command `print` and not a key (D9).

Each crate row gets a test named after it, so `ct tx_NN_` finds it. Four of the six rows change keys, so the build opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | `Ctrl+R` in chat typing and the keys inside the history search, `Home` and `End` in `main` on the Chat tab, `Ctrl+F`, `n` and `N` in `main` and the search line and `Ctrl+O` with the viewer keys (TX-05, TX-12, TX-16, TX-18) |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The history search, the transcript search, the viewer scroll, the jump to either end and the `print` state (TX-05, TX-12, TX-16, TX-18, TX-25) |
| `.skilled/crates/bots-tui/src/screens/chat.rs` | Modify | The history search line, the transcript search line, the viewer body and the operator line named above a cut window (TX-05, TX-16, TX-18, TX-22) |
| `.skilled/crates/bots-tui/src/screens/mod.rs` | Modify | The transcript search's match marks and the full-screen viewer with its footer (TX-16, TX-18) |
| `.skilled/crates/bots-tui/src/components/scroll_marker.rs` | Modify | The earlier marker naming the newest operator line above the window, clipped by display width (TX-22) |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | The `print` command's write of the shown conversation when the screen exits cleanly (TX-25) |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | The exit path that writes the armed conversation to stdout, or one line to stderr when it is empty (TX-25) |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | The chat send test reads only its own stderr file |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_05_`, `tx_12_`, `tx_16_`, `tx_18_` and `tx_22_` tests |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | The `tx_25_` test of the `print` menu command and its text |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_25_` test of `print` and the second `Ctrl+D` |
| `.skilled/crates/bots-tui/tests/golden.rs` and `tests/golden/chat.txt`, `lists.txt`, `panels.txt` | Modify | The golden frames of the changed footers, the named operator line and the transcript viewer |
| `.skilled/crates/bots-tui/design/chat-mockups.md` | Modify | The chat frames the named operator line changed (PD-11) |
| `.skilled/crates/bots-tui/README.md` | Modify | The history search, the transcript search and viewer, the `print` command and their keys |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the menu entries gain the six rows' keys, the two search lines, the viewer and `print` |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The searching steps and the `print` menu entry |
| `evidence/review.md` | Create | The review rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | Only when a row changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | Only by updating an existing scenario, so the count stays 88 (Q130) |

### Gates

T000 runs these before the first write. Each reads `Not run` until then.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Not run |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the four key-changing rows may build (REQ-007) | Not run |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Not run |
| Crate order | No `Unmet` row in `005-rendering-and-theme/acceptance-criteria.md`, the previous crate child (PD-1) | Not run |
| Struck rows (PD-17) | The rows of this child the approval record's `Struck rows:` line names, each closed `Waived` | Not run |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $N/005-rendering-and-theme/acceptance-criteria.md
rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md
git merge-base --is-ancestor <019.003 merge sha> HEAD
rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md
rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md
rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md
rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'
```

Base: (written at T000)
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

The build runs in six waves, one crate worker in the first and three doc workers in the second.

| Wave | Workers | Work | Verify |
|------|---------|------|--------|
| W1 | 1 | T000, then T001 to T006, one crate worker in sequence, one row per brief with its code and its test: TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25 | REQ-001 to REQ-008 |
| W2 | 3 | T007, T008 and T009 in parallel on disjoint files: `$CR/README.md`, `$TS` and `$UG` | The doc rows of REQ-001, REQ-003, REQ-004 and REQ-006 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-009, REQ-011 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-010 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-008, REQ-009, REQ-011 |

### Deviations

None. The plan unit wrote these docs from the 020 plan as it stands.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: it builds only its six rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context | The research's review passed every row and each of the 28 rows lands in exactly one child, so a row built twice or not at all shows up on the phase map |
| D2: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` | Four of the six rows change keys, and the operator approves a key change before it ships, so the delta is the only source of a bound key |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) | `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness is impossible and one owner at a time is the only safe order |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file | A brief that holds one change is reviewable, and the cap keeps two live workers off one file |
| D5: one Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order is to review with Fable only, so a usage limit stops the review and is reported rather than swapped |
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 88 scenarios (Q130) | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: history search covers only the seeded in-memory history, with no history file | The screen already holds the seeded history in memory, so a file on disk would add a second source of truth and a write path the rows do not need |
| D9: `print` is a menu command, not a key | The key map has no free key for it, and a menu command keeps the key table as the approved delta wrote it |
| T006's open question: `print` is listed on the Chat tab when a bot is chosen, sixth after the five verbs, and prints only after a clean exit (ADR-005) | Only the Chat tab shows a conversation, and only the operator's own quit should write to the shell |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| REQ-001 `ct tx_05_` prints at least `1` | Not run. No `tx_05_` test exists at `31e19203852` |
| REQ-002 `ct tx_12_` prints at least `1` | Not run. No `tx_12_` test exists at `31e19203852` |
| REQ-003 `ct tx_16_` prints at least `1` | Not run. No `tx_16_` test exists at `31e19203852` |
| REQ-004 `ct tx_18_` prints at least `1` | Not run. No `tx_18_` test exists at `31e19203852` |
| REQ-005 `ct tx_22_` prints at least `1` | Not run. No `tx_22_` test exists at `31e19203852` |
| REQ-006 `ct tx_25_` prints at least `1` | Not run. No `tx_25_` test exists at `31e19203852` |
| REQ-007 `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` | Not run. `001-key-map-delta/design/key-map.md` does not exist yet |
| REQ-008 `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Not run. Nothing has changed in the crate |
| REQ-009 `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` (Q130) and `violations=0` | Not run. Z1 runs it after the code |
| REQ-010 `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Not run. `evidence/review.md` does not exist yet |
| REQ-011 `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Not run. Every acceptance row reads `Unmet` at plan time |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing is built.** Every row of `acceptance-criteria.md` reads `Unmet` and every task of `tasks.md` reads `[ ]`.
2. **The four key-changing rows wait on the operator.** TX-05, TX-12, TX-16 and TX-18 bind no key until the last line of `001-key-map-delta/design/key-map.md` reads approved and met.
3. **The `print` menu context is answered.** `print` lists on the Chat tab only (ADR-005, Key Decisions). A quit by signal prints nothing, even after `print`.
4. **History search reads memory only.** TX-05 covers the seeded in-memory history, with no history file on disk (D8), so a line from an earlier screen session is not searchable.
5. **The crate order is serial.** The child cannot start until 019.003 is closed as a whole unit or released by an escape clause of PD-15, and 020.005 has merged, so its six rows run one after another in one worker slot.
6. **A frame fixture may change.** TX-12 changes the newer marker and TX-22 adds a top row, so a frame may change. When it does, the crate copy and the packet copy change in one commit (PD-11).
7. **A playbook gap is recorded here, owned by the operator.** If a row changes a visible behaviour that no existing scenario covers, the gap goes under Known Limitations here, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13). The count stays 88 (Q130). No gap is known at plan time.
<!-- /ANCHOR:limitations -->

---
