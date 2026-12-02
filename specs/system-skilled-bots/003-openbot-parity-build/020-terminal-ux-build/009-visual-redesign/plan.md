---
title: "Implementation Plan: Phase 9: visual-redesign"
description: "Plans the visual redesign of the bots-ui terminal app: the design and its rendered mockups first, the operator's approval, the parent amendments after 020.008 merged, then eighteen build rows in one crate slot."
trigger_phrases:
  - "visual redesign plan"
  - "phase 20 visual redesign plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 9: visual-redesign

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust crate `bots-tui` on ratatui 0.30 and crossterm 0.29, no new dependency. Phase 1a writes Markdown and a Python 3 build script that runs 020.008's `render.py` |
| **Framework** | ratatui 0.30 and crossterm 0.29, unchanged. The mockup build is a Python 3 script over 020.008's `render.py` |
| **Storage** | None. No state file, no new dependency and no data change |
| **Testing** | The `vr_NN_` frame tests, the existing frame snapshot tests, `validate.sh --strict` and the Fable review |

### Overview
This child redesigns the look of the bots-ui terminal app in the four areas the operator named, toward Orca and for the Orca mobile app's terminal. It designs first, renders the 53 mockups beside the before set, puts them to the operator, and only then builds. The build is eighteen rows, one crate unit at a time, and no row changes a key, a behaviour or a dependency.

The proof is `design/visual-spec.md` ending `| **Approved** | Met |`, `compare.html` pairing 53 targets with their before shots and the matching Orca screen in words, a `vr_NN_` test for each of VR-01 to VR-10 and VR-14 to VR-16, the frame documents matching their packet copies, and `validate.sh --strict` printing `RESULT: PASSED`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] 020.008 is merged, so its before set is readable: `ls $F/../008-screen-captures/captures/before/emulated/*.png | wc -l` prints `87`
- [ ] `Base: 5642c84f779` is written under `### Gates` in `implementation-summary.md`
- [ ] The design sheet's decisions are recorded: `rg -c '^\| DV-[0-9]{2} \|' $F/design/visual-spec.md` prints `26`
- [ ] For Phase 3 only: the last line of `design/visual-spec.md` reads `| **Approved** | Met |`, and 019.003 is closed as a whole unit or released by a PD-15 escape clause

### Definition of Done
- [ ] REQ-001 to REQ-020 of section 4 of `spec.md` each pass, each with its command output read
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
The look lives in `theme.rs` (roles and glyphs) and the `view/` modules

### Key Components
- **`design/visual-spec.md`**: the design. It holds the palette roles, the glyphs, the frame grammar, the four areas each with a Current, a Target and a Change section, DV-01 to DV-26, and the approval record whose last line reads `| **Approved** | Pending |` until the coordinator sets `Met`
- **`design/mockups/frames.md`**: the 53 tagged target frames, M01 to M53, each at its size and each naming its before shot or `none`. M29 is optional and M33 weighed
- **`design/mockups/build.py`**: the Python 3 build script. It turns each frame into `.ans`, `.txt` and `.png` through 020.008's `render.py`, and writes `compare.html`
- **`design/mockups/compare.html`**: the approval page. Each of the 53 targets sits between its before shot on the left and the matching Orca screen in words with its source path on the right, and the after shot joins at VR-13. No Orca screenshot is embedded
- **`src/theme.rs`**: the colour roles and the glyphs. `Theme::muted()` and `Theme::state_style()` carry the quiet states, and the focus mark `❯`, `━` and the rounded corners carry the framing with ASCII stand-ins
- **The `view/` modules**: `mod.rs`, `header.rs`, `tabs.rs`, `banner.rs`, `footer.rs`, `panes.rs` and `overlay.rs`. They draw the five chrome rows, the list panes, the detail card, the chat headers, the composer box and the docked panels
- **The three geometry numbers in `src/state.rs`**: body rows, composer width and panel room. `state.rs` mirrors them and the view owns them
- **The frame documents**: `design/mockups.md` and `design/chat-mockups.md` of the crate, and their two packet copies. They are the contract the frame tests compare against

### Data Flow
T002 writes the design from the sheet, and T003 writes the frames and runs `build.py`, so each frame becomes an ANSI file, a text file and a PNG, and `compare.html` pairs it with its before shot and the matching Orca screen in words. Z2 reviews the design, T010 puts `compare.html` to the operator, and the coordinator sets the approval line to `Met` on approval. Phase 3 then builds VR-01 to VR-18 in the order of section 4. A row changes `theme.rs` or a `view/` module, the view reads the three geometry numbers from `state.rs`, and the row's `vr_NN_` test draws a `TestBackend` frame and reads the cells. Each row updates its own crate frame documents with their packet copies in its own commit (PD-11), so the frame snapshot tests compare against the new frames, and VR-11 is a check only. VR-13 has 020.008's harness retake all 87 shots into `captures/after/`, and VR-17 takes the 14 phone shots into `captures/after-phone/`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes how the screen draws and nothing else, so the surfaces here are the crate's view files, its model, its tests, the frame documents, the notices and the two documents that describe the look.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `src/theme.rs` | Owns the colour roles and the glyphs | update | REQ-002, VR-01 |
| The `src/view/` modules | Own the chrome, the panes, the panels and the composer | update | REQ-008, VR-02 to VR-10, VR-14, VR-15 |
| `src/view/sidebar.rs` | Draws the bots sidebar from 132 columns | create | REQ-008, VR-14 |
| `src/state.rs` | Mirrors three geometry numbers the view owns | update, geometry only | REQ-009, VR-02, VR-09, VR-10, VR-14, VR-15 |
| `src/model.rs` | Parses the status payload | update, `lastRun` only | REQ-008, VR-14 |
| `src/lib.rs` and `src/main.rs` | Wire the modules and the theme | update, module wiring only | REQ-002, VR-01 |
| The test files that the Breaks column of `spec.md` names: `tests/panes.rs`, `tests/panes/*.rs`, `tests/chat.rs`, `tests/chat/*.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/*.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs` and `tests/pty_smoke.rs` | Hold the `vr_02_` to `vr_16_` tests and the tests the new look breaks | update, per row | REQ-008, REQ-010 |
| `design/mockups.md` and `design/chat-mockups.md` | Hold the frames the frame tests compare against | update | REQ-011 |
| The two packet copies of those documents | Hold the same frames for their packets | update | REQ-011 |
| The crate READMEs that VR-12 names and `terminal-screen.md` | Describe the glyphs, the colour roles and the bands | update | VR-12 |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Holds the third-party notices | update, the Orca section | REQ-016, VR-01 |
| `src/keys.rs` and `Cargo.toml` | Own the key map and the dependency set | not a consumer | REQ-009 |
| `F/design/visual-spec.md`, the mockups and `compare.html` | Own the design and the approval record | create | REQ-001 to REQ-006 |

Required inventories:
- Same-class producers: `rg -n 'Theme::muted|Theme::state_style' $CR/src` names every call site the role change reaches, and `rg -n '❯|━' $CR/src` names every glyph the framing change reaches.
- Consumers of changed symbols: `rg -n 'body_rows|composer|panel' $CR/src/state.rs` names the three geometry numbers and their readers in the view.
- Matrix axes: the 53 frames, each at its size, against the before set. The required rows are REQ-003 for the frame files, REQ-004 for the pairs and REQ-011 for the frame copies.
- Algorithm invariant: a row is padded to its `cols` and a frame to its `rows`, and every colour repeats a glyph or a word. The adversarial cases are the 24x8 floor, a warning flag that does not fit the top bar, a panel taller than the body and an empty pane.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Phase | Workers | Tasks | Verify |
|---|---|---|---|
| 1a design | 6 | T002 to T005, all file-disjoint: the design, the mockups and their build, `spec.md` and `plan.md`, then `tasks.md`, the acceptance rows, the goal and the summary, and T011 to T014, the version 2 rewrite | REQ-001 to REQ-005 |
| 1b parent amendments | 2 | T007 and T008, then T009, after 020.008 merged | `validate.sh --recursive --strict` on the 020 parent, `validate.sh --strict` on the 003 parent, and `rg -c '^### Q07[5-8]' $P/decision-record.md` printing `4` |
| Approval handoff | 1 | T010, the coordinator asks the operator through AskUserQuestion with `compare.html` | REQ-006 |
| 3 build | 1 | T101 to T118 in the order of visual-spec.md section 16 in one crate slot, T102 to T104 as one wave with one commit, because the rows share the frame documents and the view files | REQ-008 to REQ-014, REQ-016 to REQ-019 |

Phase 3 builds in the order below, one row per commit, except VR-02 to VR-04 as one wave in one commit:

- VR-01 Palette roles, tier rule, status shapes, tile and glyphs of visual-spec.md sections 3 and 4 as values, with an ASCII stand-in for every new glyph. Lifts Orca hue values, shapes and the tile colour, so it writes the Orca section (MIT, Copyright (c) 2026 Lovecast Inc., the pin and the lifted paths of visual-spec.md section 16)
- VR-02 Five chrome rows of visual-spec.md section 5 and `body_rows` as `rows - 5`
- VR-03 Top bar and tab underline of visual-spec.md section 7, with its narrow fitting order and the empty right side beside a sidebar. Lifts the foreground tab line
- VR-04 Status row priority, the notice `● N need you`, the working text that gives way to `Activity read <age>` and the footer's left margin of visual-spec.md section 8. Lifts the words of the needs-you line
- VR-05 Footer key and verb styling of visual-spec.md section 8, labels unchanged
- VR-06 List panes of visual-spec.md section 10: captions in counts, muted group headings, ages at the row's end, the second line of a needs-you row, the three Inbox groups, selection by bold `❯`. Lifts the row and heading anatomy
- VR-07 The card as the bot page of visual-spec.md sections 6 and 10: question first on the Inbox, now line, Needs you, This run, Activity and Upcoming on Activity, sized to its rows and beside the list from 100 columns. Lifts the section order and its words
- VR-14 Bots sidebar of visual-spec.md section 6 from 132 columns: header, two lines per bot, the six line rules, `▌`, the one-line overflow and `N more`, no sidebar without a bot and the main pane geometry. `model.rs` parses three fields of the status row's `lastRun`, which the status payload already holds. Lifts the sidebar row
- VR-08 Empty, loading, error, stale and filter bodies, centred from 20 body rows, the bots list under an empty Activity below sidebar width and the first-run card centred over the four tabs. Lifts the empty list and its words and the centred landing
- VR-09 Chat: the operator bubble with its stripe fallback, the plain reply, the folded ask and the composer box of visual-spec.md section 10, the transcript from the top of its pane on a desktop and the card with Needs you and Last run. Lifts the bubble, the folded ask and the transcript's place
- VR-10 Docked panels of visual-spec.md sections 6, 9 and 10: approval and question card, command menu and help, borderless under 6 body rows. Lifts the approval card
- VR-15 Phone grids of visual-spec.md section 11.2: the four-row docked card from 28 body rows under 100 columns, and the frame at 46x36, 92x12 and the 16 rows left above the keyboard
- VR-16 The phone key rail reaches every needed action of visual-spec.md section 11.3: the exact byte sequences the Orca app sends, through a pseudo-terminal at 46x36
- VR-11 Final sweep: confirm every frame document and packet copy pair is identical and run the whole crate gate once more. No copy work, because each row updates its packet copies in its own commit (PD-11)
- VR-12 Docs: the glyph table, the colour roles and tiers, the `NO_COLOR` line, the five bands, the sidebar, the phone grids, the top bar and the status row
- VR-13 The after set: 020.008's harness takes all 87 shots into `F/captures/after/`, and `compare.html` gains the after shot
- VR-17 The after set at the phone grids: 020.008's harness takes Activity, Inbox, Routines, Chat, an approval, the composer while typing and an empty state at 46x36 and at 92x12
- VR-18 OPTIONAL, built only when the operator approves M29: one mascot beside the first-run card on a truecolor terminal, as a constant table of colours. Lifts `src/shared/bot-mascots/A1.webp`, so it adds the path to the Orca section. Runs after VR-08

Z5 is the Fable 5.2 medium review of the build diff (REQ-007), and the architecture map does not run, because this child changes no connection between parts.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each VR row that carries a test adds one `vr_NN_` test that fails before the row and passes after it. The crate frame documents with their packet copies (PD-11), snapshots and tests a row breaks are updated in that row's commit, per the Breaks column of `spec.md`, and the full crate suite runs through `suite-lock.sh` after each commit (one commit for the wave of VR-02 to VR-04) and once more at VR-11.

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-008 | `src/theme.rs`, `tests/panes.rs`, `tests/panes/wide.rs`, `tests/render_keys.rs`, `tests/chat.rs` and `tests/pty_smoke.rs` | `vr_01_` to `vr_10_` and `vr_14_` to `vr_16_` | Each row's test fails before the row and passes after it, and `ct vr_NN_` prints at least `1` |
| REQ-010 | `tests/panes.rs` | `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` and `vr_10_ascii_draws_a_stand_in_for_every_new_glyph` | `ct` with each name prints `1`, and prints nothing at `5642c84f779` |
| REQ-011 | `design/mockups.md` and `design/chat-mockups.md` | The existing frame snapshot tests | `diff` of each crate document against its packet copy prints nothing |
| REQ-012 | The crate | `cargo fmt --check`, `cargo clippy` and `cargo test` | All exit 0 through `suite-lock.sh` |
| REQ-013 | The manual testing playbook | `validate-playbook-package.cjs` | Prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-014 | `F/captures/after/` | 020.008's harness | `ls F/captures/after/emulated/*.png \| wc -l` prints `87` |
| REQ-015 | `acceptance-criteria.md` | `validate.sh --strict` | Prints `RESULT: PASSED` and no row reads `Unmet` |
| REQ-016 | `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | The Orca section | `rg -c '^## Orca$' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints `1` and `rg -c 'Lovecast' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1` |
| REQ-017 | `tests/panes/wide.rs` | `vr_15_` | `ct vr_15_` prints at least `1` with Activity, Inbox, Routines, Chat, an approval and an empty state at 46x36 and 92x12, and the bottom 16 rows of portrait hold the selected item, the replies and the composer |
| REQ-018 | `tests/pty_smoke.rs` | `vr_16_phone_rail_bytes_reach_every_action` | `ct vr_16_` prints at least `1`, feeding the exact bytes the Orca app sends through a pseudo-terminal at 46x36 |
| REQ-019 | `F/captures/after-phone/` | 020.008's harness | `ls $F/captures/after-phone/*.png \| wc -l` prints `14` |
| REQ-020 | `implementation-summary.md` | The operator's phone check | `rg -c '^Phone check: ' $F/implementation-summary.md` prints `1`, a line under `### Gates` that states device, grid and result |

Every command runs from the repository root with the helper block of the Task Notation section of `tasks.md`, so `ct` is the crate test wrapper and `F` is this folder.

REQ-008, the `vr_NN_` tests of VR-01 to VR-10 and VR-14 to VR-16.

```bash
for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do ct vr_${n}_ >/dev/null || echo "no test vr_$n"; done
```

Prints nothing.

REQ-011, the frame documents against their packet copies.

```bash
diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md
diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md
```

Both print nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

D3 and D8, 020.008 merged for Phase 1b, and the operator's real phone check for REQ-020.

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 019.003 closed as a whole unit, or released by a PD-15 escape clause | Internal | Yellow | D3. The crate is held, so Phase 3 does not open |
| The operator's approval of the mockups | External | Red until T010 asks | D8. Phase 3 does not open, so VR-01 to VR-18 wait |
| 020.008 merged | Internal | Green | Phase 1b amends the parents against the merged head, and the before set sits at `../008-screen-captures/captures/before/emulated/` beside this folder |
| The operator's real phone check (T021) | External | Red until T021 runs | REQ-020 cannot pass, and the cell size, the glyphs and the rows above the keyboard stay an estimate |
| Fable 5.2 medium | External | Green | No review row, so REQ-007 cannot pass. A usage limit stops the review and is reported, with no Opus stand-in |
| Vibe `deepseek-flash` and its fallbacks | External | Green | No worker writes the design, a build row or a fix |
| `suite-lock.sh` and the crate gate | Internal | Green | REQ-012 cannot pass |
| `validate.sh` | Internal | Green | REQ-015 cannot pass |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a build row that changes a key, a behaviour or a dependency, a frame document that drifts from its packet copy, or an approval line set to `Met` without the operator's answer.
- **Procedure**: Phase 1a and 1b are docs only, reverted with `git revert` of their commits. Phase 3 rows are one commit each, and VR-02 to VR-04 are one commit together, so each commit reverts alone with the frame documents it carries, newest first.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
1a design ──► 1b parent amendments ──► approval ──► 3 build
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 1a design | The design sheet and 020.008's before set | 1b, the approval handoff and 3 build |
| 1b parent amendments | 020.008 merged | The approval handoff, because the parents name the child before the operator approves |
| Approval handoff | 1a design, the Fable review of Z2 and the operator's answer through AskUserQuestion | 3 build |
| 3 build | The approval line reading `Met`, and 019.003 closed as a whole unit or released by a PD-15 escape clause | 020.002, which waits for this child merged |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:waves -->
## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T002 visual-spec, T003 mockups, T004 spec and plan, T005 tasks, acceptance criteria, goal and summary, all file-disjoint | REQ-001 to REQ-005 |
| W2 | 1 | Z2, the Fable 5.2 medium review of the design, sent by the coordinator | REQ-007 |
| W3 | 2 | T007 and T008 parent amendments, T009 the Q rows, after 020.008 merged | Phase 1b gates |
| W4 | 1 | T101 to T118 in the order of visual-spec.md section 16 in one crate slot, T102 to T104 as one wave with one commit, because the rows share the frame documents and the view files | REQ-008 to REQ-014, REQ-016 to REQ-019 |
| W5 | 6 | T011 to T014, the version 2 rewrite: the design toward Orca and for the Orca mobile terminal, the 53 frames, every Orca source line the design repeats and the docs | REQ-001 to REQ-005 |
<!-- /ANCHOR:waves -->

---
