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
| **Status** | In Progress |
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
- `design/visual-spec.md` and its 12 mockups, with the approval record.
- The build rows DL-01 to DL-14 in section 3, each with its crate files, its test and its verify command.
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
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/mockups/` | Create | `frames.md`, `build.py`, a copy of 009's `render_sfmono.py` and the 12 frames D01 to D12 as `.ans`, `.txt` and `.png` (stage 3) |
| `.skilled/crates/bots-tui/src/` and `tests/` | Modify | The approved build rows DL-01 to DL-12, named file by file in the build rows below (stage 4) |
| `.skilled/crates/bots-tui/README.md` and `design/` fixtures with their packet copies | Modify | Only when a row changes a glyph, a frame or a documented look (stage 4, PD-11) |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | DL-13, in PD-1's order (stage 4) |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/captures/after/` | Create | DL-14, the after shots (stage 4) |

### Build rows

Every row lands in stage 4 only, after the approval line of `design/visual-spec.md` reads Met and 020.010 cut 2 has merged (PD-1). Paths are relative to `.skilled/crates/bots-tui/` and name the layout 020.010 cut 1 left; a path cut 2 moves is named moved in the row's commit. Each code row has a test named `dl_NN_<what>`, so `ct dl_NN_` finds it, and each commit updates the tests its change breaks, so the crate suite is green after each commit. A mono golden that changes stops the row, because P13 says mono draws today's frame. The fourteen rows land in this order: DL-01 to DL-14.

| Row | Change | Files | Test | Verify |
|-----|--------|-------|------|--------|
| DL-01 | Surface pairs and the surface-scoped look of visual-spec.md sections 3 and 4 (DG-12): a `Pair` of six inks per surface and polarity, the four chip inks, `Look::on(surface)` resolving every role through the pair, a role with its own fill keeping it, and the page style wherever `banded` is false | `src/style/sheet.rs`, `src/style/look.rs`, `src/style/mod.rs`, `tests/gallery.rs` | `dl_01_no_role_on_a_surface_resolves_to_reset` and `dl_01_surfaces_draw_nothing_at_16_colours_mono_or_ascii` in `src/style/look.rs` | `ct dl_01_` prints `2` passed and `0` failed |
| DL-02 | The background query of section 5 (ADR-002): OSC 11 then device attributes, read with `libc::poll` for 200 ms before the key loop, a luminance of 0.5 or above picks the light pairs, silence picks dark | `src/terminal.rs`, `src/lib.rs`, `src/style/look.rs`, `tests/pty_smoke.rs` | `dl_02_reply_parses_to_a_polarity` in `src/terminal.rs` (`rgb:ffff/ffff/ffff` light, `rgb:1e1e/1e1e/1e1e` dark, a malformed reply none) and `dl_02_query_is_sent_once_before_the_first_frame` in `tests/pty_smoke.rs`, which also finds no query under `NO_COLOR` | `ct dl_02_` prints `2` passed and `0` failed |
| DL-03 | Synchronized output of section 6 (DG-23): each drawn frame between `CSI ? 2026 h` and `CSI ? 2026 l` on a terminal, the end written on a failed draw too | `src/app.rs`, `src/terminal.rs`, `tests/pty_smoke.rs` | `dl_03_each_frame_sits_in_a_sync_bracket` in `tests/pty_smoke.rs` and `dl_03_a_test_backend_sees_no_bracket` in `src/app.rs` | `ct dl_03_` prints `2` passed and `0` failed |
| DL-04 | The chrome top bar of section 7 (DG-01, ADR-004): the top bar row on the chrome pair at every width | `src/components/header.rs`, `src/screens/mod.rs`, `tests/panes.rs` | `dl_04_top_bar_row_carries_the_chrome_fill` in `tests/panes.rs`, at 80x24, 120x40, 46x36 and 92x12 in truecolor, and unchanged cells in mono | `ct dl_04_` prints `1` passed and `0` failed |
| DL-05 | The active tab cut-out of section 7 (DG-02): the active tab's underline run stands on the page | `src/components/tab_bar.rs`, `src/components/header.rs`, `tests/panes.rs` | `dl_05_active_tab_run_stands_on_the_page` in `tests/panes.rs`, at 80 and 46 columns | `ct dl_05_` prints `1` passed and `0` failed |
| DL-06 | Raised panels of section 8.1 (DG-14): the docked panel, the command menu and the help panel on the raised pair under their rule, blank rows included | `src/components/overlay_panel.rs`, `src/components/palette_panel.rs`, `src/components/help_panel.rs`, `src/components/panel.rs`, `tests/panes.rs` | `dl_06_open_panel_rectangle_is_raised` in `tests/panes.rs`, at 140x40 and 46x36 | `ct dl_06_` prints `1` passed and `0` failed |
| DL-07 | The raised detail column and dock of section 8.2 (DG-15) | `src/components/pane_frame.rs`, `src/components/detail_block.rs`, `tests/panes.rs` | `dl_07_detail_is_raised_and_the_list_is_not` in `tests/panes.rs`: raised beside the list at 120x40, in the dock at 46x36, absent at 92x12 | `ct dl_07_` prints `1` passed and `0` failed |
| DL-08 | The selection band of section 9 (DG-17, DG-05): the selected row on the selection pair edge to edge in the lists, the command menu, the picker and the sidebar | `src/style/sheet.rs`, `src/components/activity_row.rs`, `src/components/inbox_row.rs`, `src/components/routine_row.rs`, `src/components/picker_row.rs`, `src/components/palette_panel.rs`, `src/components/sidebar.rs`, `tests/panes.rs` | `dl_08_selected_row_is_banded_edge_to_edge` in `tests/panes.rs`, at 120x40 and 24x8, with the `❯` and the bold kept and mono unchanged | `ct dl_08_` prints `1` passed and `0` failed |
| DL-09 | State chips of section 8.4 (DG-06): `●` on a needs-you row and `✗` on a failed row on their chip pair | `src/components/status_mark.rs`, `src/components/activity_row.rs`, `src/components/inbox_row.rs`, `src/style/sheet.rs`, `tests/panes.rs` | `dl_09_needs_you_and_failed_glyphs_sit_on_a_chip` in `tests/panes.rs`: a done row's glyph carries no chip, and 16 colours, mono and `--ascii` draw none | `ct dl_09_` prints `1` passed and `0` failed |
| DL-10 | The filled ask of section 8.3 (DG-07, ADR-003): the open ask's two lines on the selection pair to the detail column's width, no border | `src/components/detail_block.rs`, `tests/panes.rs` | `dl_10_open_ask_is_filled_with_no_border` in `tests/panes.rs`, at 120x40 | `ct dl_10_` prints `1` passed and `0` failed |
| DL-11 | OSC 8 links of section 10 (DG-24, ADR-005): `http` and `https` URLs in the detail and in a reply, written with `CellDiffOption::ForcedWidth` under the `TERM_PROGRAM` allow-list | `src/text/mod.rs`, `src/components/detail_block.rs`, `src/components/turn.rs`, `tests/panes.rs` | `dl_11_an_http_url_carries_an_osc8_pair` and `dl_11_other_schemes_mono_and_ascii_write_none` in `tests/panes.rs` | `ct dl_11_` prints `2` passed and `0` failed |
| DL-12 | `--theme` picks the polarity (DG-13): `--theme dark` and `--theme light` from 020.005's TX-17 skip the query and pick the pairs. If TX-17 has not merged when the row's turn comes, the row waits and the rest go on | `src/lib.rs`, `src/style/look.rs`, `tests/panes.rs` | `dl_12_theme_flag_overrides_the_query` in `tests/panes.rs` | `ct dl_12_` prints `1` passed and `0` failed |
| DL-13 | Docs: the surfaces, the query, the sync bracket and links in the crate README and the terminal screen reference, one owner at a time per PD-1 | `README.md`, `src/style/README.md`, `src/components/README.md`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` (from the repository root) | None, a doc row | `rg -c 'surface' README.md src/style/README.md` prints at least `1` per file |
| DL-14 | After shots with 020.008's emulated harness into `F/captures/after/`, the desktop grids and the phone grids | `F/captures/after/` | None, a shot row | `ls F/captures/after/*.png \| wc -l` prints at least `12` |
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
| REQ-006 | Every approved row states what it draws on the phone grids of the Orca mobile app's terminal and under `NO_COLOR` mono, and PD-18's mono-first rule holds. |
| REQ-007 | No row adds a dependency to `Cargo.toml` without an operator decision, and no row lets a bot start, queue, schedule or answer another bot. |
| REQ-008 | Stage 3: `design/mockups/` holds the 12 frames D01 to D12 at 80x24, 120x40, 140x40, 46x36 and 92x12, in dark, light, no-reply, mono, 16 colours and `--ascii`, and `build.py --check` finds none stale. |
| REQ-009 | Stage 4: each code row DL-01 to DL-12 has its passing `dl_NN_` test, and no role drawn on a surface resolves its foreground to `Reset` at 256 or truecolor. |
| REQ-010 | Stage 4: the 16-colour, mono and `--ascii` frames stay today's frames, and the background query and the sync bracket reach only a terminal. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `research/lineages/pi/` holds 12 iteration files, and the run's registry lists the findings they cite.
- **SC-002**: `research/research.md` holds one ranked `DG-` table and a peer review with no open P0 or P1.
- **SC-003**: `tail -n 1 design/visual-spec.md` prints `| **Approved** | Met |`, and `rg -c '^\| DL-[0-9]{2} \|' spec.md` prints `14`.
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
| Risk | 10/25 | Auth: N, API: N, Breaking: N. A look change touches every golden frame |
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

- The design's approval is the operator's at 07:00 on 2026-12-04 (Q110). The seven open questions of the synthesis were settled overnight under Q110 and wait for the operator's confirmation: ADR-002 to ADR-008 in `decision-record.md`.
- Mouse support stays with TX-26 in 020.004 (ADR-008).
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Decision Record**: See `decision-record.md`
- **Parent Spec**: See `../spec.md`
