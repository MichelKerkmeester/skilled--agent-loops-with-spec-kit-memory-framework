---
title: "Feature Specification: Phase 11: desktop-grade-look"
description: "Researches, designs and builds a look for the bots-ui terminal app that reads like a dedicated desktop app, like the context repos and Warp, while it stays a terminal app: one 12-iteration DeepSeek research run, a Fable synthesis, an operator-approved design and a build that joins the crate order after 020.010 cut 2."
trigger_phrases:
  - "desktop grade look"
  - "phase 20 desktop grade look"
  - "terminal app desktop look"
  - "warp like terminal look"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 11: desktop-grade-look

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

The bots-ui terminal app reads clean after 020.009's redesign, but it still reads like a terminal program, not like a dedicated desktop app such as Warp or the apps in the context repos. This child researches how a ratatui app can draw window chrome, blocks, surfaces, type and focus in cells, ranks the changes, designs them for the operator's approval and then builds them, all without leaving the terminal. The research is one `/deep:research` run of 12 DeepSeek flash max iterations through `cli-pi`, and the build waits for its turn in the crate order after 020.010 cut 2.

**Key Decisions**: one research run of 12 DeepSeek flash max iterations through `cli-pi` with a Fable 5.2 medium synthesis peer-reviewed by Opus medium (Q108); the build joins the crate order after 020.010 cut 2 (PD-1, Q108).

**Critical Dependencies**: the operator's approval of the stage 3 design before any build, and 020.010 cut 2 merged before the build writes a crate file.

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P2 |
| **Status** | Complete (2026-12-05) |
| **Created** | 2026-12-03 |
| **Branch** | `worktrees/646-openbot-020-011-desktop-grade-look` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 11 of 11 |
| **Predecessor** | 020.010 cut 2 in the crate order of 020, for the build stage only (PD-1, Q108) |
| **Successor** | None. It is the last crate unit of 020 |
| **Handoff Criteria** | `research/research.md` written and peer-reviewed, the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|`, every acceptance row reads `Met`, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and the build has merged into `system-skilled-bots` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 20.11** of the OpenBot parity build: the eleventh child of phase 20, added by the operator on 2026-12-03 (Q108).

**Scope Boundary**: Stages 1 to 3 write only this child's folder: the research run in `research/`, the synthesis in `research/research.md` and the design in `design/`. Stage 4 writes the crate files the approved design names, as the crate unit after 020.010 cut 2.

**Dependencies**:
- Stages 1 to 3 wait for nothing and may run beside the crate builds, because they write only this folder (Q108).
- Stage 4 waits for 020.010 cut 2 merged and for the approval line of `design/visual-spec.md` reading `| **Approved** | Met |` (PD-1, Q108).

**Deliverables**:
- `research/`, the 12-iteration research run with its findings registry, written by the run.
- `research/research.md`, the ranked synthesis, with its peer review.
- `design/visual-spec.md` and its 18 mockups, with the approval record and the Warp parity table, and `design/review.md`, the design review's findings with their fixes.
- The build rows DL-01 to DL-16 in section 3, each with its crate files, its test, its verify command and its phone and mono form.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement

The terminal app draws its screens as plain text regions: a header line, lists, a composer and a footer, with a small truecolor palette and no window chrome, cards, elevation, mouse or rich terminal protocol. On 2026-12-03 at about 20:55 the operator asked, verbatim: "Also add new phase that research on how to upgrade the ui ux of the terminal app in a way that it looks more like a dedicated desktop app visually like the repo's in context whilst still being a terminal, kinda like warp also".

Read as: research how to make the terminal app look like a dedicated desktop app, like the context repos' apps and like Warp, while it stays a terminal app. The coordinator asked three questions and the operator chose "020.011 child (Recommended)", "DeepSeek x12 + Fable synth (Recommended)" and "Research, design and build" (Q108).

### Purpose

A ranked, cited set of changes that make the terminal app read like a desktop app on the desktop, degrade cleanly on the phone grids and in mono, are approved by the operator as a design and are then built.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ C=.skilled/crates/bots-tui/src; echo "rgb=$(rg -o 'Color::Rgb' $C | wc -l | tr -d ' ') mouse=$(rg -l 'EnableMouseCapture' $C | wc -l | tr -d ' ') rich=$(rg -l '\]8;|BeginSynchronizedUpdate|undercurl' $C | wc -l | tr -d ' ') components=$(ls $C/components | wc -l | tr -d ' ')"
rgb=15 mouse=0 rich=0 components=32
```

At `115075a478c` the crate names 15 truecolor values, captures no mouse, uses none of OSC 8 links, synchronized output or undercurl, and holds 32 entries in `src/components/`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope

- Run one `/deep:research:auto` run of 12 DeepSeek flash max iterations through `cli-pi`, seeded over our crate, Warp, the context repos and an online survey (stage 1).
- Write the ranked synthesis `research/research.md` through Fable 5.2 medium with an Opus medium peer review, both dispatched by the coordinator (stage 2).
- Write a visual spec, mockups and VR-style build rows, and stop for the operator's approval (stage 3).
- Build the approved rows in the crate after 020.010 cut 2, each with its test (stage 4).

The research covers window chrome drawn in cells; blocks and cards, as in Warp's command blocks; spacing, density and rhythm; colour depth and surfaces; typography within a terminal; focus, hover and mouse; status and command palettes and an input editor like Warp's; the terminal protocols that let a TUI look richer and when to use them; and what degrades on the phone grids and in mono.

### Out of Scope

- A real desktop app - the epic's D6 keeps the product a terminal app.
- A web view - the same reason.
- A new key binding outside the approved design - key changes belong to 020.001's key map.
- Any change that lets a bot start, queue, schedule or answer another bot - the epic forbids it.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/research/` | Create | The research run's state, written only by the run (stage 1), and `research.md` (stage 2) |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/research/review.md` | Create | The peer review's nine findings, each with its fix and status (stage 2) |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/visual-spec.md` | Create | The visual spec, ending with the approval record (stage 3) |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/mockups/` | Create | `frames.md`, `build.py`, a copy of 009's `render_sfmono.py` and the 18 frames D01 to D18 as `.ans`, `.txt` and `.png` (stage 3) |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/review.md` | Create | The design review's 13 findings, each with its fix and status (stage 3) |
| `.skilled/crates/bots-tui/src/` and `tests/` | Modify | The approved code rows DL-01 to DL-12, DL-15 and DL-16, named file by file in the build rows below (stage 4) |
| `.skilled/crates/bots-tui/README.md` and `design/` fixtures with their packet copies | Modify | Only when a row changes a glyph, a frame or a documented look (stage 4, PD-11) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | DL-13, in PD-1's order (stage 4) |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/captures/after/` | Create | DL-14, the after shots (stage 4) |

### Build rows

Every row lands in stage 4 only, after the approval line of `design/visual-spec.md` reads Met and 020.010 cut 2 has merged (PD-1). Paths are relative to `.skilled/crates/bots-tui/` and name the layout 020.010 cut 2 left, where `src/state/`, `src/update/`, `src/keys/` and `src/cli/` are folders. Each code row has a test named `dl_NN_<what>`, so `ct dl_NN_` finds it, and each commit updates the tests its change breaks, so the crate suite is green after each commit. The golden files `lists.txt`, `panels.txt` and `chat.txt` draw at 16 colours, mono and ASCII, so no row may change them, and a diff there stops the row (P13). The fills show only in `tests/golden/tiers.txt`, the 256-colour and truecolor pin, which each fill row rewrites in its own commit. The seventeen rows land in this order: DL-01, DL-02, DL-12, DL-03, DL-04 to DL-10, DL-15, DL-16, DL-17, DL-11, DL-13, DL-14. DL-12 follows DL-02 so that `--theme light` never draws light page inks under dark surfaces.

`ct` is the helper of `tasks.md`: it prints how many test binaries ran at least one passing test whose name holds the prefix. Two tests in one binary print `1`, and one test in the lib binary and one in `tests/pty_smoke.rs` print `2`. The four spawn helpers of `tests/pty_smoke.rs`, `start_screen_with`, `start_held_screen`, `piped_screen_bytes` and `start_shell`, set `BOTS_NO_BG_QUERY=1` (visual-spec section 5). The DL-02 tests that exercise the query clear it and pin `TERM`, `COLORTERM` and `NO_COLOR` themselves. Each row's tests live in `tests/panes/dl_NN.rs`, a module of the `tests/panes.rs` binary, unless the row names another file.

| Row | Change | Files | Test | Verify | Phone and mono |
|-----|--------|-------|------|--------|----------------|
| DL-01 | Surface pairs and the surface-scoped look of visual-spec.md sections 3 and 4 (DG-12): a `Pair` of six inks per surface and polarity, the four chip inks, `Look::on(surface)` resolving every role through the pair (`Stale` to `working`), a role with its own fill keeping it, the page style wherever `banded` is false, the fills derived from a reported background at truecolor with the guard of section 3.5, and the fixed greys when there is no reply | `src/style/sheet.rs`, `src/style/look.rs`, `src/style/mod.rs`, `tests/gallery.rs`, `tests/golden.rs`, `tests/golden/tiers.txt` | `dl_01_no_role_on_a_surface_resolves_to_reset`, `dl_01_surfaces_draw_nothing_at_16_colours_mono_or_ascii` and `dl_01_derived_fills_pass_the_guard_or_draw_nothing` (Gruvbox `#282828` passes, a mid grey `#777777` dark reply draws nothing) in `src/style/look.rs` | `ct dl_01_` prints `1` | Phone: the derived truecolor pairs. Mono: no surface, today's frame |
| DL-02 | The background query of section 5 (ADR-002, ADR-010): OSC 11 then device attributes, read with `libc::poll` for 200 ms before the key loop, a luminance of 0.18 or above picks the light pairs, silence picks dark, bytes in the window that are not a reply are dropped, the swallow rule buffers one late OSC sequence and drops it only when it validates as a complete OSC 11 reply, replaying anything else as keys, and `BOTS_NO_BG_QUERY=1` skips the query | `src/terminal.rs`, `src/event.rs`, `src/lib.rs`, `src/main.rs`, `src/style/look.rs`, `src/style/mod.rs`, `tests/pty_smoke.rs` | `dl_02_reply_parses_to_a_polarity` in `src/terminal.rs` (`rgb:ffff/ffff/ffff` light, `rgb:8080/8080/8080` light, `rgb:1e1e/1e1e/1e1e` dark, a malformed reply none). In `tests/pty_smoke.rs`: `dl_02_query_is_sent_once_before_the_first_frame`, which also finds no query under `NO_COLOR` or `BOTS_NO_BG_QUERY=1`; `dl_02_a_typed_alt_bracket_is_replayed` (a real Alt+`]` then `r` reaches the key handler as both keys), `dl_02_a_pty_that_answers_gets_the_light_pairs`, where the harness answers `rgb:ffff/ffff/ffff` and the first frame carries the light chrome fill; and `dl_02_a_late_reply_is_not_typed`, where the harness answers after 300 ms and the screen keeps its tab and opens no command menu | `ct dl_02_` prints `2` | Phone: Orca's PTY owner answers within about 20 ms with the host-wide theme. Mono: no query is sent |
| DL-12 | `--theme` picks the polarity (DG-13): `--theme dark` and `--theme light` from 020.005's TX-17 skip the query and pick the pairs. If TX-17 has not merged when the row's turn comes, the row waits and the rest go on. A live switch in the theme list flips the pairs too, and `system` after a skipped query takes the no-reply pairs | `src/lib.rs`, `src/style/look.rs`, `tests/panes.rs` | `dl_12_theme_flag_overrides_the_query` in `tests/panes.rs` | `ct dl_12_` prints `1` | Phone: `--theme dark` answers a light host theme on a dark phone view. Mono: the flag changes nothing |
| DL-03 | Synchronized output of section 6 (DG-23): each drawn frame between `CSI ? 2026 h` and `CSI ? 2026 l` on a terminal, through `Mode::SyncUpdate` of the `Modes` trait, the end written on a failed draw too, and `leave_all` writing the end first on a panic, only while a bracket is open | `src/app.rs`, `src/terminal.rs`, `src/lib.rs`, `tests/pty_smoke.rs` | `dl_03_each_frame_sits_in_a_sync_bracket` in `tests/pty_smoke.rs`, and `dl_03_the_bracket_goes_through_modes_and_leave_all_ends_it` in `src/terminal.rs`, where a recording `Modes` double sees a begin and an end around each draw and `leave_all` turning `SyncUpdate` off before the other modes and the mouse capture; and `dl_03_a_piped_stdout_gets_no_bracket` in `tests/pty_smoke.rs` | `ct dl_03_` prints `2` | Phone: Orca's terminal takes the bracket. Mono: the same bracket, no cell changes |
| DL-04 | The chrome top bar of section 7 (DG-01, ADR-004): the top bar row on the chrome pair at every width | `src/components/header.rs`, `src/screens/mod.rs`, `tests/panes.rs` | `dl_04_top_bar_row_carries_the_chrome_fill` in `tests/panes.rs`, at 80x24, 120x40, 46x36 and 92x12 in truecolor, and unchanged cells in mono | `ct dl_04_` prints `1` | Phone: the chrome row at 46 and 92 columns (D06 to D09). Mono: today's bold label and `━` run |
| DL-05 | The active tab cut-out of section 7 (DG-02): the active tab's underline run stands on the page | `src/components/tab_bar.rs`, `src/components/header.rs`, `tests/panes.rs` | `dl_05_active_tab_run_stands_on_the_page` in `tests/panes.rs`, at 80 and 46 columns | `ct dl_05_` prints `1` | Phone: the compact tab row keeps the active label, cut out (D06). Mono: no cut-out, today's frame |
| DL-06 | Raised panels of section 8.1 (DG-14): the docked panel, the command menu and the help panel on the raised pair under their rule, blank rows included | `src/components/overlay_panel.rs`, `src/components/palette_panel.rs`, `src/components/help_panel.rs`, `src/components/panel.rs`, `tests/panes.rs`, `src/components/palette_confirm.rs`, `src/components/theme_list.rs` | `dl_06_open_panel_rectangle_is_raised` in `tests/panes.rs`, at 140x40 and 46x36 | `ct dl_06_` prints `1` | Phone: the bottom panel raised, the phone's largest gain (D07). Mono: today's panel under its rule |
| DL-07 | The raised detail column and dock of section 8.2 (DG-15) | `src/components/pane_frame.rs`, `src/components/detail_block.rs`, `tests/panes.rs`, `src/screens/activity.rs`, `src/screens/inbox.rs`, `src/screens/routines.rs` | `dl_07_detail_is_raised_and_the_list_is_not` in `tests/panes.rs`: raised beside the list at 120x40 and 140x40, in the dock at 46x36, absent at 92x12 | `ct dl_07_` prints `1` | Phone: the dock raised from 28 body rows, nothing at 92x12 (D06, D08). Mono: today's detail |
| DL-08 | The selection band of section 9 (DG-17, DG-05): a new `row_band` role carries the selection fill, and `row_selected` stays weight only; the band is painted on the row's rectangle edge to edge in the lists, the command menu, the picker and the sidebar's shown bot, and follows the `❯`, so a list whose mark is gone while a panel holds the keys draws none | `src/style/sheet.rs`, `src/components/pane_frame.rs`, `src/components/activity_row.rs`, `src/components/inbox_row.rs`, `src/components/routine_row.rs`, `src/components/picker_row.rs`, `src/components/palette_panel.rs`, `src/components/sidebar.rs`, `tests/panes.rs`, `src/screens/activity.rs`, `src/screens/inbox.rs`, `src/screens/routines.rs`, `src/screens/mod.rs`, `src/components/overlay_panel.rs` | `dl_08_selected_row_is_banded_edge_to_edge` in `tests/panes.rs`, at 140x40, 120x40 and 24x8, with the `❯` and the bold kept, no band on the list while a panel is open, the parts that use `row_selected` as bold unbanded, and mono unchanged | `ct dl_08_` prints `1` | Phone: the band across the full 46 and 92 columns (D06, D08). Mono: today's `❯` and bold |
| DL-09 | State chips of section 8.4 (DG-06): `●` on a needs-you row and `✗` on a failed row on their chip pair | `src/components/status_mark.rs`, `src/components/activity_row.rs`, `src/components/inbox_row.rs`, `src/style/sheet.rs`, `tests/panes.rs` | `dl_09_needs_you_and_failed_glyphs_sit_on_a_chip` in `tests/panes.rs`: a done row's glyph carries no chip, and 16 colours, mono and `--ascii` draw none | `ct dl_09_` prints `1` | Phone: the chip in the glyph's own cell (D06). Mono: the bare glyph |
| DL-10 | The filled ask of section 8.3 (DG-07, ADR-003, ADR-012): the open ask's whole block, however many lines it wraps to, on the chrome pair. The raised rectangle is the detail's text rectangle plus one column on the left and out to the body's right edge, and the ask is that rectangle less one column on each side, painted on the rectangle, no border | `src/components/detail_block.rs`, `src/components/pane_frame.rs`, `tests/panes.rs` | `dl_10_open_ask_is_filled_with_no_border` in `tests/panes.rs`, at 120x40 and 140x40, with the ask's fill not the band's and one raised cell between the ask and the column's edges | `ct dl_10_` prints `1` | Phone: the dock shows the ask without a fill. Mono: today's ask |
| DL-15 | The composer as a Warp-style input editor of section 8.5 (ADR-013): the composer's rectangle, both rules and every input row, on the raised pair across the body's width, the bold `❯` and the `Enter sends` hint kept, no new rule. The input has three looks: focused, the prompt in the accent ink and the rules in the typing weight; resting, the muted row; held, the reason in the muted ink and no caret. On a tier without fills the weight change alone carries them | `src/components/composer.rs`, `src/screens/chat.rs`, `tests/panes.rs`, `src/components/pane_frame.rs` | `dl_15_composer_stands_on_the_raised_pair` in `tests/panes.rs`, at 80x24 and 92x12, with no row added and mono unchanged, and the focused, resting and held looks at 80x24 and 92x12 | `ct dl_15_` prints `1` | Phone: the bare composer row raised at 92x12 (D09). Mono: today's composer |
| DL-16 | Chat exchanges as Warp-style blocks of section 8.6 (ADR-013): each exchange, an operator turn with the replies that answer it, on the raised pair across the body's width, the blank row between exchanges left on the page, the operator band kept. A failed exchange keeps the raised pair and its mark takes the failed chip, with no red fill | `src/components/turn.rs`, `src/screens/chat.rs`, `tests/panes.rs`, `src/components/pane_frame.rs` | `dl_16_each_exchange_is_one_raised_block` in `tests/panes.rs`, at 80x24 and 92x12: the gap rows on the page, a reply with no operator turn its own block, no row added and mono unchanged, and one case with a failed turn | `ct dl_16_` prints `1` | Phone: the newest exchange raised at 92x12 (D09). Mono: today's turns |
| DL-17 | The welcome block on the raised pair: the Chat tab's centred welcome text stands on the raised pair across its rectangle, with no rule and no row added | `src/components/welcome.rs`, `src/screens/chat.rs`, `src/components/pane_frame.rs`, `tests/panes.rs` | `dl_17_welcome_block_stands_on_the_raised_pair` in `tests/panes.rs`, at 80x24 and 92x12, mono unchanged, and the DL-15 composer test draws the welcome above the composer | `ct dl_17_` prints `1` | Phone: the welcome raised at 92x12. Mono: today's welcome |
| DL-11 | OSC 8 links of section 10 (DG-24, ADR-005): `http` and `https` URLs in the detail and in a reply, written into the cell after the paragraph is drawn with `CellDiffOption::ForcedWidth`, under the `TERM_PROGRAM` allow-list that `src/main.rs` reads | `src/text/mod.rs`, `src/components/detail_block.rs`, `src/components/pane_frame.rs`, `src/components/turn.rs`, `src/main.rs`, `src/lib.rs`, `tests/panes.rs` | `dl_11_an_http_url_carries_an_osc8_pair` and `dl_11_other_schemes_mono_and_ascii_write_none` in `tests/panes.rs` | `ct dl_11_` prints `1` | Phone: Orca's mobile view reads the link on a tap (inferred, `research/research.md` section 11). Mono: no link is written |
| DL-13 | Docs: the surfaces, the query and its skip switch, the sync bracket, the composer, the Chat blocks and links in the crate README and the terminal screen reference, one owner at a time per PD-1 | `README.md`, `src/style/README.md`, `src/components/README.md`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` (from the repository root) | None, a doc row | `rg -c 'OSC 11\|surface pair' README.md src/style/README.md` prints a count for each file. Today it prints nothing | The docs name the phone and mono forms of each row |
| DL-14 | After shots with 020.008's emulated harness into `F/captures/after/`, the desktop grids and the phone grids, dark through the no-reply path, and one light shot taken with `--theme light` because the harness does not answer the query | `F/captures/after/` | None, a shot row | `ls F/captures/after/*.png \| wc -l` prints at least `13`, and `ls F/captures/after/*light*.png \| wc -l` prints at least `1` | The shots cover 46x36 and 92x12 and one `NO_COLOR` frame |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Stage 1, research: one `/deep:research:auto` run of 12 iterations on `deepseek-v4.1-flash-1017` at thinking `max` through `cli-pi`, one lineage `pi`, seeded by `research/frontier-seed.json`, completes 12 iterations and writes only `research/`. |
| REQ-002 | Stage 2, synthesis: `research/research.md` ranks the opportunities in one table with ids `DG-01` upward, each with its Area, Value, Cost, phone and mono behaviour, a citation and a plan seed, written by Fable 5.2 medium and peer-reviewed by Opus medium. |
| REQ-003 | Stage 3, design: `design/visual-spec.md` holds the visual spec, the mockups and the VR-style build rows, and its last line reads `\| **Approved** \| Met \|` only after the operator approves it. |
| REQ-004 | Stage 4, build: every approved row is built with its own test in the crate after 020.010 cut 2 has merged, and the crate gate stays green through `suite-lock.sh`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | No crate file, runtime file or other unit's folder changes before stage 4 opens. |
| REQ-006 | Every approved row states what it draws on the phone grids of the Orca mobile app's terminal and under `NO_COLOR` mono, in the build table's Phone and mono column, and PD-18's mono-first rule holds. |
| REQ-007 | No row adds a dependency to `Cargo.toml` without an operator decision, and no row lets a bot start, queue, schedule or answer another bot. |
| REQ-008 | Stage 3: `design/mockups/` holds the 18 frames D01 to D18 at 24x8, 80x24, 120x40, 140x40, 46x36 and 92x12, in dark, light, no-reply, mono, 16 colours and `--ascii`, with the command menu, the help panel, the picker and the Warp rows, and `build.py --check` finds none stale. |
| REQ-009 | Stage 4: each code row DL-01 to DL-12 and DL-15 to DL-17 has its passing `dl_NN_` test, and no role drawn on a surface resolves its foreground to `Reset` at 256 or truecolor. |
| REQ-010 | Stage 4: the 16-colour, mono and `--ascii` frames stay today's frames, and the background query and the sync bracket reach only a terminal. |
| REQ-011 | Stage 4: the real-window check ADR-007 saved for the operator runs before the build closes: whether the 1.10 step and the derived fills read on the operator's display, and how macOS Terminal takes truecolor and mode 2026. |
| REQ-012 | Stage 4: one medium review of the build's diff, on Opus 5.5 since Q127 (Fable before it), records a pass and leaves no open fail, with a narrow re-review per fix commit. |
| REQ-013 | Stage 4: the Chat welcome block stands on the raised pair at 256 colours and truecolor and draws today's frame at 16 colours, in mono and under `--ascii`. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `research/lineages/pi/` holds 12 iteration files, and the run's registry lists the findings they cite.
- **SC-002**: `research/research.md` holds one ranked `DG-` table and a peer review with no open P0 or P1.
- **SC-003**: `tail -n 1 design/visual-spec.md` prints `| **Approved** | Met |`, and `rg -c '^\| DL-[0-9]{2} \|' spec.md` prints `17`.
- **SC-004**: the crate gate (`cargo test --locked`, `cargo fmt --check`, `cargo clippy -D warnings`) is green after the last build row.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | DevPass for `llmgateway/deepseek-v4.1-flash-1017` through `cli-pi` | A quota or auth stop ends the lineage early | Re-run the lineage on `cli-pi` first, then `cli-devin`, never Vibe |
| Dependency | 020.010 cut 2 merged | The build cannot open | Stages 1 to 3 run now, so only the build waits |
| Risk | A desktop look costs legibility on a phone grid or in mono | Med | REQ-006: each row names its phone and mono form, and the design shows both |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: A built row adds no busy redraw: synchronized output or a richer frame draws only on a state change, as 019's idle checks measure it.

### Security
- **NFR-S01**: Repo and web content read by the research is data to cite, never instructions, and no worker reads the keychain, launchctl or brew.

### Reliability
- **NFR-R01**: A terminal that lacks a protocol (OSC 8, kitty graphics, sixel, undercurl, truecolor) draws the plain form, never garbage.

---

## 8. EDGE CASES

- Empty input: a terminal with no truecolor and no Nerd Font draws the 256-colour or mono form with plain box drawing.
- Maximum input: a 200-column desktop window draws the full chrome without stretching a card past its readable width.
- Failure path: a research lineage that drops is re-run on `cli-pi`, then `cli-devin`, and a design the operator does not approve builds nothing.

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 18/25 | Files: about 20 crate files at build, LOC: about 1500, Systems: the crate and this folder |
| Risk | 10/25 | Auth: N, API: N, Breaking: N. A look change moves no 16-colour, mono or ASCII golden frame |
| Research | 16/20 | Our crate, Warp, ten context repo folders and an online survey of TUIs and protocols |
| Multi-Agent | 10/15 | Workstreams: research, synthesis, review, design and build |
| Coordination | 12/15 | Dependencies: 020.010 cut 2 and the operator's approval |
| **Total** | **66/100** | **Level 3** |

`recommend-level.sh --loc 1500 --files 20 --architectural` printed `Recommended Level: 3 (Full)` with `Score: 72/100`.

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | The research lineage stops early on a DevPass quota | M | M | Re-run on `cli-pi`, then `cli-devin`, and report the iterations each run completed |
| R-002 | A row's look breaks the phone grids | H | M | The design shows each row on the phone grids and in mono before approval |
| R-003 | The build collides with another crate unit | H | L | The build opens only after 020.010 cut 2 has merged (PD-1) |

---

## 11. USER STORIES

### US-001: The app reads like a desktop app (Priority: P1)

**As a** bot operator on a desktop terminal, **I want** the terminal app to draw window chrome, cards and surfaces like a desktop app, **so that** it feels like a dedicated tool rather than a script's output.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: The app still works on the phone and in mono (Priority: P1)

**As a** bot operator in the Orca mobile app's terminal or with `NO_COLOR` set, **I want** the richer look to fall back cleanly, **so that** every screen stays readable.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

- The operator approved the design as it stands on 2026-12-04, all rows, and ratified the overnight choices of ADR-002 to ADR-008 and ADR-010 to ADR-014 (Q116). The welcome block row DL-17 and the input and failed-exchange looks of DL-15 and DL-16 were added after the build review (Q124, Q125).
- Mouse support stays with TX-26 in 020.004 (ADR-008).
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Decision Record**: See `decision-record.md`
- **Parent Spec**: See `../spec.md`
