---
title: "Implementation Summary"
description: "Built state of phase 20.5: row 0, the three rendering and theme rows, the fix round and the close batch are built and gated, and the unit is Complete."
trigger_phrases:
  - "rendering and theme implementation summary"
  - "phase 5 rendering summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme"
    last_updated_at: "2026-12-04T18:00:00Z"
    last_updated_by: "020-005-close"
    recent_action: "Built the close batch of Z2 round 2 and closed the records"
    next_safe_action: "The coordinator merges the close batch and runs its narrow Opus medium check (Q127)"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-005-summary"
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
| **Spec Folder** | 005-rendering-and-theme |
| **Status** | Complete |
| **Completed** | 2026-12-04 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

### Phase 5: rendering-and-theme

Row 0 and the three rendering and theme rows are built, each with tests named after its row.

- **Row 0.** Keys that reach the loop together while the command menu is open land in its filter, through the same path a typed key takes, and a test now holds the overlay half of the paste scope.
- **TX-04.** A reply's heading, bold, italic, inline code, list items and fenced blocks draw as structure in the Chat transcript. No hash, asterisk, backtick or tilde that marks structure reaches a cell in the shapes the tests hold: code inside bold or italic, bold inside italic, a run of three stars closing bold and italic together (`***both***`, `*note: **important***`, `**bold *it***`), a heading's closing hashes, a `~~~` fence, and a fence under a bullet or a numbered item, also after a dedent out of a nested item. A marker with no partner stays as the character it was, and a `**` with a space on both sides is text, so `2 ** 3 ** 2` keeps its operators. Other nestings of emphasis are read as these rules give and are not claimed: an opening run of three whose bold closes first, as in `***both** it*`, still draws a star. A block keeps its order and indent and wraps hard inside the reply's column, and Mono and ASCII keep the same structure.
- **TX-19.** A fenced block tagged rust, TypeScript or JavaScript, Python, shell, JSON or diff colours its keywords, strings, comments, numbers and diff lines. An untagged block draws in one colour. `Alt+H` in `main` on the Chat tab turns the colouring off and back on.
- **Fix round, plan rows 1, 2 and 6 (Q125, ADR-009).** Plan row 1: the chat composer draws in every state with a bot, loading and failed included, and a refusal no typed line can fix (`bot-unknown`, `identity-unknown`) holds it (`fc595781cd5`). Plan row 2: a refused chat read reads as one sentence with its next step, the raw line kept for the fields panel (`db785a9f826`). Plan row 6: one test holds the composer's surroundings at four sizes, and `pane_frame::paint` no longer draws the composer over the top bar (`1d411c05a06`, ADR-009). Q121 holds a failure on the finished-run line for its five seconds (`5add30f21a1`).
- **Close batch (Z2 round 2).** Three-star runs and spaced pairs (`1d8b65ebc78`), a fence under a numbered item (`4103e7efa4e`), item columns kept on a stack after a dedent (`28a2e79b6ec`), a deep item's mark kept with its text on a narrow row (`7ec50f59437`), five behaviours held by tests (`7cf9d30ec53`), a held composer offered no typing and given its step once rows are drawn (`ee5b5b1a376`), the caret wrapped to a new row when a draft row fills (`d2176a01c39`) and the `code_spans` guide row corrected (`ca46bfdaa1e`). ADR-010 records the readings.
- **TX-17.** `--theme system|dark|light|mono` picks the theme, `system` by default, and the `ui` verb passes it through. `Alt+T` in `main` opens the theme list, whose arrows preview each theme, `Enter` keeps it and `Esc` puts back the theme it opened on. `NO_COLOR`, `TERM=dumb`, a piped stdout and `--mono` still draw without colour, and the list then offers Mono alone.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/text/markdown.rs` | Create | The markdown parser and wrap, pure, so the transcript counts what draws (ADR-002) |
| `.skilled/crates/bots-tui/src/text/highlight.rs` | Create | The per-line tokenizer for the six languages and diff (ADR-002) |
| `.skilled/crates/bots-tui/src/text/mod.rs` | Modify | Registers both |
| `.skilled/crates/bots-tui/src/components/markdown.rs` | Create | Picks the sheet role of each markdown run |
| `.skilled/crates/bots-tui/src/components/highlight.rs` | Create | Picks the sheet role of each code token |
| `.skilled/crates/bots-tui/src/components/theme_list.rs` | Create | The theme list on the panel rule |
| `.skilled/crates/bots-tui/src/components/turn.rs` and `components/mod.rs` | Modify | A reply line draws its rendered runs, and the three components are registered |
| `.skilled/crates/bots-tui/src/style/sheet.rs`, `style/look.rs` and `style/mod.rs` | Modify | The code, keyword, literal and added inks, the md_ and code_ roles, the list_bullet glyph, `DARK`, `LIGHT`, `sheet_for`, `ThemeName` and the theme on `Theme` |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | `chat_turn_lines`, the highlight toggle, the picked theme, the theme list, `colour_off` and the menu filter paste |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | `Alt+T` and `Alt+H` in `main` and the theme list's rows |
| `.skilled/crates/bots-tui/src/lib.rs`, `src/app.rs`, `src/screens/mod.rs` and `src/layout/palette.rs` | Modify | The `--theme` flag, `colour_off` at start, the picked theme in the draw and the list's dock |
| `.skilled/bin/bots.cjs` | Modify | The `ui` verb passes `--theme` through and refuses an unknown theme |
| `.skilled/crates/bots-tui/tests/chat.rs` and `tests/panes.rs` | Modify | The `tx_04_`, `tx_19_` and `tx_17_` tests |
| `.skilled/crates/bots-tui/tests/gallery.rs`, `tests/gallery/chat.rs`, `tests/gallery/panels.rs` and `tests/render_keys.rs` | Modify | The gallery names every new component and sheet key, and the key tests count the new rows (ADR-002) |
| `.skilled/crates/bots-tui/tests/golden/panels.txt` and `lists.txt` | Modify | The help and menu frames that list the two new keys |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modify | The verb's `--theme` pass-through and refusal |
| `.skilled/crates/bots-tui/README.md`, `terminal-screen.md`, `USER-GUIDE.md` and the terminal screen feature catalog entry | Modify | The flag, the list, the two keys and how a reply draws |
| `.skilled/crates/bots-tui/src/components/composer.rs` | Modify | The composer in every state, the held row (plan row 1) |
| `.skilled/crates/bots-tui/src/components/pane_frame.rs` | Modify | The composer stays inside its pane and keeps the caret's row (ADR-009) |
| `.skilled/crates/bots-tui/src/components/detail_block.rs` | Modify | The fields panel keeps a refused read's raw line (plan row 2) |
| `.skilled/crates/bots-tui/src/screens/chat.rs` | Modify | The composer in every state, the held welcome form and the held step row |
| `.skilled/crates/bots-tui/tests/fixtures/bots` | Modify | The refusing chat reads the plan row 2 tests run |
| `decision-record.md` | Create | ADR-001 to ADR-010 |
| `evidence/review.md` | Create | The two Fable rounds and the close batch's rows |

No frame fixture under `design/` changed, so no packet copy did, and no connection the architecture map shows changed, so Z5 had nothing to move.

### Gates

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units or in 016.006 | Pass: each `rg -c` printed nothing |
| Approval | The last line of the key map reads approved and met (REQ-004) | Pass: prints `1` |
| 019.003 wait (PD-15) | The whole-unit check | Pass: no `Unmet` row in 019.003 |
| Struck rows (PD-17) | The key map's `Struck rows:` line | Pass: empty, nothing struck |
| Crate order | No `Unmet` row in 020.004 | Does not pass: AC-006 and AC-011 read `Unmet`. Built on the dispatch, ADR-008 |

Base: 241727126ba
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

| Row | Commit | Executor | Verify |
|-----|--------|----------|--------|
| Row 0 (N1, N2) | `5b660f4caaf` | orchestrator | two `tx_10_` tests red first, the N2 test red with the overlay term dropped |
| TX-04 | `b0e0c84cf3d` | cli-pi for `text/markdown.rs`, orchestrator for the wrap fix and the integration. The wrap fix missed an item whose first word fills its row, which the fix round closed (P1-1) | three `tx_04_` frame tests red at the parent |
| TX-19 | `e00850bc09f` | cli-pi for `text/highlight.rs`, orchestrator for the integration | `tx_19_` red at the parent, the tab guard mutation red |
| TX-17 | `289d6874e08` | orchestrator | three mutations red, the vitest red against the parent's `bots.cjs` |
| Guides | `543216cf585` | three cli-pi workers, the two catalog lines by hand | the playbook validator |

### Deviations

- Workers per the task file rather than D4, ADR-001.
- Renderers split between `text/` and `components/`, and files beyond the Files list, ADR-002.
- Light and dark quiet inks above 16 colours, ADR-003 and question #29.
- `Esc` restores the theme the list opened on, ADR-005 and question #30.
- Built while 020.004 holds two rows, ADR-008.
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
| `ct tx_04_`, `ct tx_17_`, `ct tx_19_`, `ct mono_` and `ct tx_17_no_color_beats_theme` | Each prints at least `1` (2, 2, 2, 3 and 1) |
| `cargo fmt --check` and `cargo clippy --locked --all-targets -D warnings` | Both exit 0 |
| The full `cargo test --locked` through `suite-lock.sh` | Exit 0 at the close batch head: 946 passed, 0 failed, 1 ignored (lib 485, answer_flow 45, architecture 4, chat 119, cli_client 17, end_to_end 14, gallery 5, golden 5, notices 1, panes 112, pty_smoke 18, render_keys 121). 876 at the build, 914 at Z2 round 2 |
| `npm test` and `npm run typecheck` through `suite-lock.sh` | Exit 0 at the close batch head: 74 files, 1654 tests passed, and typecheck exits 0 |
| `git diff 241727126ba..HEAD -- .skilled/crates/bots-tui/Cargo.toml` | Prints nothing |
| The playbook validator | `PASS`, `scenarios=58`, `violations=0` |
| The review rows in `evidence/review.md` | Z2 round 1 revise, closed by the fix round; Z2 round 2 pass (Fable 5.2 medium). `rg -c '\| fable \| medium \| pass \|$'` prints `13` and no row reads `fail` |
| `validate.sh --strict` | `RESULT: PASSED` at the close batch head |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The close batch awaits its narrow check.** Its nine rows in `evidence/review.md` read `open` until the coordinator's Opus 5.5 medium check (Q127). No criterion waits on it.
2. **The markdown subset is the one the row names.** Block quotes, numbered list marks, tables and links draw as their text (PD-3). A numbered item sets the column a fence under it may stand at, and its number draws as typed.
3. **Two readings wait on the operator.** The quiet inks above 16 colours (#29) and what `Esc` restores after a kept theme (#30).
4. **PD-1's literal check does not pass.** 020.004 holds AC-006 and AC-011 (ADR-008).
5. **No playbook gap.** No existing scenario quotes a changed line, and the count stays 58.
<!-- /ANCHOR:limitations -->


---
