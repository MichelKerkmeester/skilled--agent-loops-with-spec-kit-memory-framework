---
title: "Implementation Summary"
description: "Planned state of phase 20.4: the six navigation and help rows are specified and nothing is built yet."
trigger_phrases:
  - "navigation and help implementation summary"
  - "phase 4 navigation and help summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the phase"
    next_safe_action: "Run tasks.md from T000"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-004-summary"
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
| **Spec Folder** | 004-navigation-and-help |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Built on 2026-12-04 from the base below, one commit per row, each with its red run in the commit body. The Z2 review has not run, so no acceptance row is marked yet.

### Phase 4: navigation-and-help

The six rows are built, each with tests named after it. Two parts are held for the operator: the Chat tab's `d` of the approved key map (ADR-003, question #26) and a click on a list row under `--mouse` (ADR-006, question #27). `d` opens a list row's detail wherever no detail column is drawn (ADR-002), help draws one row per key with its description, the menu lists the opening context's keys and runs each as its key does (ADR-004), the letters a filter matches draw bold, `Esc` returns from a drill with a `from <Tab>` crumb (ADR-005) and `--mouse` turns on the wheel and the tab click, passed through by `bots ui --mouse`.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The `detail` context and its rows, the `description` field, the `Esc back` rows and the mouse help labels |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The detail flag, the help key rows, the menu's key entries, the drill origin and the wheel and click messages |
| `.skilled/crates/bots-tui/src/screens/activity.rs`, `inbox.rs`, `routines.rs` | Modify | The detail page over the body (TX-03), re-anchored from `view/panes.rs` |
| `.skilled/crates/bots-tui/src/components/pane_frame.rs` | Modify | `Body::detail_page` (TX-03) |
| `.skilled/crates/bots-tui/src/components/palette_panel.rs` | Modify | The name column width (TX-14) and the bold match letters (TX-20) |
| `.skilled/crates/bots-tui/src/components/tab_bar.rs` | Modify | The `from <Tab>` crumb (TX-24) and `tab_at` (TX-26), re-anchored from `view/tabs.rs` |
| `.skilled/crates/bots-tui/src/components/help_panel.rs` | Modify | One test drawn at 80x60 for the longer help list (TX-09) |
| `.skilled/crates/bots-tui/src/layout/palette.rs` | Modify | Help rows one key per row (TX-09) |
| `.skilled/crates/bots-tui/src/style/metrics.rs` | Modify | `HELP_DESCRIPTION_MIN` (TX-09) |
| `.skilled/crates/bots-tui/src/terminal.rs`, `event.rs`, `lib.rs`, `app.rs` | Modify | Mouse capture under `--mouse`, the wheel and click events, the flag and `State::mouse` (TX-26) |
| `.skilled/bin/bots.cjs` | Modify | The `ui` verb passes `--mouse` through (PD-4) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | The `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_`, `tx_24_` and `tx_26_` state and render tests |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_26_` capture and wheel test |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | Row 0's `tx_27_` sort case and the `tx_26_` transcript wheel case (ADR-007) |
| `.skilled/crates/bots-tui/tests/golden/panels.txt`, `lists.txt` | Modify | Rewritten with `BOTS_GOLDEN_WRITE=1`, frames named per commit |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modify | The `--mouse` pass-through test |
| `.skilled/crates/bots-tui/README.md` | Modify | The `--locked` build line, the key table and the `--mouse` flag row |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The detail context, the described help, the menu's key entries, `Esc back` and the mouse |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The menu's key entries, `Esc` after a drill, `d` and `bots ui --mouse` |
| `decision-record.md` | Create | ADR-001 to ADR-008 |

### Gates

T000 ran these at the base. Each result is the command output read at `e4d7ed57a92`.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Open: each `rg -c` printed nothing |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the three key-changing rows may build (REQ-007) | Open: printed `1` |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Open by the whole-unit check: `rg -c '\| Unmet \|'` on 019.003 printed nothing |
| Crate order | No `Unmet` row in `003-composer-editing/acceptance-criteria.md`, the previous crate child (PD-1) | Not met literally: printed `4` (TX-10 held, question #20). Built on the dispatch, ADR-008 |
| Struck rows (PD-17) | The rows of this child the approval record's `Struck rows:` line names, each closed `Waived` | None: the `Struck rows:` line is empty |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $N/003-composer-editing/acceptance-criteria.md
```

Base: e4d7ed57a9202151cd368c71b6050b6ca9601d1e
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

The build runs in six waves, one crate worker in the first and up to three doc workers in the second.

| Wave | Workers | Work | Verify |
|------|---------|------|--------|
| W1 | 1 | T001 to T006, one crate worker in sequence, one row per brief with its code and its test: TX-03, then TX-09, then TX-14, then TX-20, then TX-24, then TX-26 | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005 and REQ-006 |
| W2 | up to 3 | T007 to T009, doc workers in parallel on disjoint files: `$CR/README.md`, `$TS` and `$UG` | REQ-001, REQ-002, REQ-003, REQ-005 and REQ-006, plus the doc rows of each |
| W3 | 1 | Z1 surface sync, then Z5 architecture map if a connection changed | REQ-009 |
| W4 | 1 | Z2, one Fable 5.2 medium review of the child's diff | REQ-010 |
| W5 | 1 | Z3, one fix commit per finding with a narrow Fable re-review | REQ-010 |
| W6 | 1 | Z4, the gates, the acceptance rows and the close | REQ-007, REQ-008, REQ-009, REQ-010 and REQ-011 |

### Deviations

None. The plan unit wrote these docs from the 020 plan as it stands.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: it builds only its six rows, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context | The research's review passed every row and each of the 28 rows lands in exactly one child, so a row built twice or not at all shows up on the phase map |
| D2: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` | Three of the six rows change keys, and the operator approves a key change before it ships, so the delta is the only source of a bound key |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) | `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness is impossible and one owner at a time is the only safe order |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file | A brief that holds one change is reviewable, and the cap keeps two live workers off one file |
| D5: one Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order is to review with Fable only, so a usage limit stops the review and is reported rather than swapped |
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: `Esc` per PD-6, TX-03's detail view is a new context `detail` where `d` or `Esc` closes it, and TX-24's `Esc` in `main` and `inbox` returns to the tab and row a drill left, with no drill pending `Esc` there still doing nothing | `Esc` keeps one meaning per context, so the key never closes a detail in one place and steps back in another |
| D9: `--mouse` per PD-4, off by default, it turns on capture so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and the `ui` verb in `$B` passes it through to `bots-ui` | Capture takes native selection away, so the operator asks for it with a flag and the default leaves the terminal as it was |
| D10: the palette never lists a prompt row, so approve and deny never appear in it, and a verb still waits on the confirm line | A prompt row in the palette would run an approve or a deny without the confirm line, so the palette lists only the actions of its context |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `ct tx_03_`, `ct tx_09_`, `ct tx_14_`, `ct tx_20_`, `ct tx_24_` and `ct tx_26_` | Not run. Each fails today, because no `tx_` test exists at `31e19203852`. |
| `cargo fmt --check`, `cargo clippy -D warnings` and the full `cargo test` through `suite-lock.sh` | Not run |
| The playbook validator, `scenarios=58` and `violations=0` | Not run |
| The approval line of `001-key-map-delta/design/key-map.md` | Not run. The delta does not exist yet. |
| `--mouse` in `$CR/README.md` and in `$B` | Not run |
| The Fable 5.2 medium review rows in `evidence/review.md` | Not run. `evidence/review.md` does not exist yet. |
| `validate.sh --strict` and the acceptance rows | Not run. Every acceptance row reads `Unmet`. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Built, not yet reviewed.** The acceptance rows wait for the Z2 review. Two parts are held for the operator: the Chat tab's `d` (question #26) and a click on a list row (question #27).
2. **The three key-changing rows wait on the operator.** TX-03, TX-24 and TX-26 bind no key until the last line of `001-key-map-delta/design/key-map.md` reads approved and met.
3. **The crate order is serial.** The child cannot start until 019.003 is closed whole or released by an escape clause of PD-15, and 020.003 has merged, so its six rows run one after another in one worker slot.
4. **`--mouse` is off by default.** Without the flag the guard never enables capture, so the wheel and the click do nothing and native selection stays (D9).
5. **`Esc` keeps one meaning per context.** TX-03's detail closes on `d` or `Esc` in the new `detail` context, and TX-24's `Esc` in `main` and `inbox` steps back only while a drill is pending (D8).
6. **A frame fixture changes only when a row requires it.** Then the crate copy and the packet copy change in one commit, because the CI design guard diffs them (PD-11).
7. **A playbook gap is recorded here, owned by the operator.** If a row changes a visible behaviour that no existing scenario covers, the gap goes under Known Limitations here and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13). The count stays 58.
<!-- /ANCHOR:limitations -->

---
