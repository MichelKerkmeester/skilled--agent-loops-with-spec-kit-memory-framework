---
title: "Implementation Summary"
description: "Planned state of phase 20.5: the three rendering and theme rows are specified and nothing is built yet."
trigger_phrases:
  - "rendering and theme implementation summary"
  - "phase 5 rendering summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme"
    last_updated_at: "2026-12-02T02:30:37Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the phase"
    next_safe_action: "Run tasks.md from its first task"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-005-summary"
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
| **Spec Folder** | 005-rendering-and-theme |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 020 plan unit wrote this folder's docs on 2026-12-02.

### Phase 5: rendering-and-theme

The three rendering and theme rows are built, each with a test named after it. A reply's markdown draws as structure in the Chat transcript, a tagged fenced block draws in colour and the operator picks one of four themes from `--theme` or from a live list. Two of the three rows change keys, so the build opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/view/markdown.rs` | Create | The in-crate line renderer for bold, italic, inline code, fenced blocks, lists and headings (PD-3) |
| `.skilled/crates/bots-tui/src/view/highlight.rs` | Create | The in-crate tokenizer for the six tagged languages and diff (PD-3) |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | Registers both new modules and draws the theme list |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The transcript draws a rendered reply and a coloured fenced block |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | The theme list overlay of TX-17 |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The chosen theme, the highlight toggle and the theme list state |
| `.skilled/crates/bots-tui/src/theme.rs` | Modify | The four palettes of PD-5 |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | `Alt+T` in `main`, the theme list keys and `Alt+H` in `main` on the Chat tab |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | The `--theme` flag and its default |
| `.skilled/bin/bots.cjs` | Modify | The `ui` verb passes `--theme` through to `bots-ui` (PD-4) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `tx_04_` and `tx_19_` tests |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | The `tx_17_` tests |
| `.skilled/crates/bots-tui/README.md` | Modify | The `--theme` flag, the theme list and the highlight toggle |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The theme list, `Alt+T`, `Alt+H` and the `--theme` flag |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The theme flag and the highlight toggle |
| `.skilled/crates/bots-tui/design/chat-mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | Modify | Only when TX-04 or TX-19 changes a chat frame, both copies in one commit (PD-11) |
| `.skilled/crates/bots-tui/design/mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | Modify | Only when TX-17 changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `evidence/review.md` | Create | The review rows for this child |

### Gates

T000 runs these before the first write. Each reads `Not run` until then.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Not run |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the two key-changing rows may build (REQ-004) | Not run |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Not run |
| Struck rows (PD-17) | The rows of this child the approval record's `Struck rows:` line names, each closed `Waived` | Not run |
| Crate order | No `Unmet` row in `004-navigation-and-help/acceptance-criteria.md`, the previous crate child (PD-1) | Not run |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $P/019-performance-audit/003-improvements-build/acceptance-criteria.md
git merge-base --is-ancestor <019.003 merge sha> HEAD
rg -c '^Approved rows: ' $P/019-performance-audit/002-synthesis/research/research.md
rg -c '^Approved rows: none$' $P/019-performance-audit/002-synthesis/research/research.md
rg -c '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md
rg '^- \[[ x]\] T1[0-9]{2} ' $P/019-performance-audit/003-improvements-build/tasks.md | rg -c 'bots-tui'
rg -c '\| Unmet \|' $N/004-navigation-and-help/acceptance-criteria.md
```

Base: (written at T000)
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

The build runs in six waves, one crate worker in the first and up to three doc workers in the second.

| Wave | Workers | Work | Verify |
|------|---------|------|--------|
| W1 | 1 | T001 to T003, one crate worker in sequence, one row per brief with its code and its test: TX-04, then TX-17, then TX-19, because TX-19 colours the fenced blocks TX-04 draws (D10) | REQ-001, REQ-002 and REQ-003 |
| W2 | up to 3 | T004 to T006, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS` and `$UG` | The doc rows of REQ-002 and REQ-003 |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-007 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-008 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-008 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-004, REQ-005, REQ-006, REQ-007 and REQ-009 |

### Deviations

None. The plan unit wrote these docs from the 020 plan as it stands.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: it builds only TX-04, TX-17 and TX-19, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context | The research's review passed every row and each of the 28 rows lands in exactly one child, so a row built twice or not at all shows up on the phase map |
| D2: it binds only the keys `001-key-map-delta/design/key-map.md` lists for TX-17 and TX-19, and only after its last line reads `\| **Approved** \| Met \|` | Two of the three rows change keys, and the operator approves a key change before it ships, so the delta is the only source of a bound key |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) | `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness is impossible and one owner at a time is the only safe order |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file | A brief that holds one change is reviewable, and the cap keeps two live workers off one file |
| D5: one Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order is to review with Fable only, so a usage limit stops the review and is reported rather than swapped |
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: both renderers are in-crate modules registered in `$CR/src/view/mod.rs`, and `Cargo.toml` gains no dependency (PD-3) | A markdown crate or a syntax-highlighting crate would add a dependency the build goal bars, and a line renderer over the pane width is enough for the subset the row names |
| D9: `--theme` takes `system`, `dark`, `light` or `mono` and defaults to `system`, and the four palettes are the ones PD-5 states (PD-4, PD-5) | `system` keeps today's palette as the default, so an operator who passes no flag sees no change, and `light` swaps the dim and accent colours for ones readable on a light background |
| D10: TX-19 builds after TX-04, because it colours the fenced blocks TX-04 draws | The tokenizer has no block to colour until the markdown renderer draws one, so the two rows run in that order in one worker slot |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `ct tx_04_`, `ct tx_17_` and `ct tx_19_` | Not run. Each fails today, because no `tx_` test exists at `31e19203852`. |
| `ct mono_`, so the mono coverage still passes unchanged | Not run |
| `cargo fmt --check`, `cargo clippy -D warnings` and the full `cargo test` through `suite-lock.sh` | Not run |
| `git diff <Base> -- .skilled/crates/bots-tui/Cargo.toml` prints nothing, so no dependency entered | Not run. `Base:` is written at T000. |
| The playbook validator, `scenarios=58` and `violations=0` | Not run |
| The Fable 5.2 medium review rows in `evidence/review.md` | Not run. `evidence/review.md` does not exist yet. |
| `validate.sh --strict` and the acceptance rows | Not run. Every acceptance row reads `Unmet`. |
| The key-map approval check | Not run. `001-key-map-delta/design/key-map.md` does not exist yet. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing is built.** Every row of `acceptance-criteria.md` reads `Unmet` and every task of `tasks.md` reads `[ ]`.
2. **The two key-changing rows wait on the operator.** TX-17 and TX-19 bind no key until the last line of `001-key-map-delta/design/key-map.md` reads approved and met.
3. **Both renderers are hand-written in the crate.** TX-04 covers bold, italic, inline code, fenced blocks, lists and headings, and TX-19 covers seven tagged languages, so a markdown feature or a language outside those sets draws plain (PD-3).
4. **TX-19 builds after TX-04.** It colours the fenced blocks TX-04 draws, so the two rows run in that order in one worker slot (D10).
5. **A frame fixture changes only when a row requires it.** The CI design guard diffs the crate fixtures against their packet copies, so both copies change in one commit (PD-11).
6. **A `--theme` value outside the four is not decided.** The row's task records the answer before the flag lands.
7. **A playbook gap is recorded here and owned by the operator.** If a row changes a visible behaviour that no existing scenario covers, the gap goes under Known Limitations here and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts, and the count stays 58 (PD-13).
8. **The crate order is serial.** The child cannot start until 019.003 is closed whole or released by an escape clause (PD-15) and 020.004 has merged, so its three rows run one after another in one worker slot.
<!-- /ANCHOR:limitations -->

---
