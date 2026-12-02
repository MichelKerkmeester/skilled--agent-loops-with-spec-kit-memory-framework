---
title: "Implementation Plan: Phase 9: visual-redesign"
description: "Plans the visual redesign of the bots-ui terminal app: the design and its rendered mockups first, the operator's approval, the parent amendments after 020.008 merges, then thirteen build rows in one crate slot."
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
This child redesigns the look of the bots-ui terminal app in the four areas the operator named. It designs first, renders the 24 mockups beside the before set, puts them to the operator, and only then builds. The build is thirteen rows, one crate unit at a time, and no row changes a key, a behaviour or a dependency.

The proof is `design/visual-spec.md` ending `| **Approved** | Met |`, `compare.html` pairing 24 targets with their before shots, one `vr_NN_` test per build row, the frame documents matching their packet copies, and `validate.sh --strict` printing `RESULT: PASSED`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] 020.008's before set is readable: `ls /Users/michelkerkmeester/worktrees/public/638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/emulated/*.png | wc -l` prints `87`
- [ ] `Base: ce58a78e8d9` is written under `### Gates` in `implementation-summary.md`
- [ ] The design sheet's decisions are recorded: `rg -c '^\| DV-[0-9]{2} \|' $F/design/visual-spec.md` prints `19`
- [ ] For Phase 3 only: the last line of `design/visual-spec.md` reads `| **Approved** | Met |`, and 019.003 is closed as a whole unit or released by a PD-15 escape clause

### Definition of Done
- [ ] REQ-001 to REQ-015 of section 4 of `spec.md` each pass, each with its command output read
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
The look lives in `theme.rs` (roles and glyphs) and the `view/` modules

### Key Components
- **`design/visual-spec.md`**: the design. It holds the palette roles, the glyphs, the frame grammar, the four areas each with a Current, a Target and a Change section, DV-01 to DV-19, and the approval record whose last line reads `| **Approved** | Pending |` until the coordinator sets `Met`
- **`design/mockups/frames.md`**: the 24 tagged target frames, M01 to M24, each at its size and each naming its before shot or `none`
- **`design/mockups/build.py`**: the Python 3 build script. It turns each frame into `.ans`, `.txt` and `.png` through 020.008's `render.py`, and writes `compare.html`
- **`design/mockups/compare.html`**: the approval page. Each of the 24 targets sits beside its before shot, or a note where the set has none, before on the left, and the after shot joins as a third column at VR-13
- **`src/theme.rs`**: the colour roles and the glyphs. `Theme::muted()` and `Theme::state_style()` carry the quiet states, and the focus mark `❯`, `━` and the rounded corners carry the framing with ASCII stand-ins
- **The `view/` modules**: `mod.rs`, `header.rs`, `tabs.rs`, `banner.rs`, `footer.rs`, `panes.rs` and `overlay.rs`. They draw the five chrome rows, the list panes, the detail card, the chat headers, the composer box and the docked panels
- **The three geometry numbers in `src/state.rs`**: body rows, composer width and panel room. `state.rs` mirrors them and the view owns them
- **The frame documents**: `design/mockups.md` and `design/chat-mockups.md` of the crate, and their two packet copies. They are the contract the frame tests compare against

### Data Flow
T002 writes the design from the sheet, and T003 writes the frames and runs `build.py`, so each frame becomes an ANSI file, a text file and a PNG, and `compare.html` pairs it with its before shot. Z2 reviews the design, T010 puts `compare.html` to the operator, and the coordinator sets the approval line to `Met` on approval. Phase 3 then builds VR-01 to VR-13 in order. A row changes `theme.rs` or a `view/` module, the view reads the three geometry numbers from `state.rs`, and the row's `vr_NN_` test draws a `TestBackend` frame and reads the cells. VR-11 copies each crate frame document over its packet copy in one commit, so the frame snapshot tests compare against the new frames. VR-13 has 020.008's harness retake all 87 shots into `captures/after/`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child changes how the screen draws and nothing else, so the surfaces here are the crate's view files, its tests, the frame documents and the two documents that describe the look.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `src/theme.rs` | Owns the colour roles and the glyphs | update | REQ-002, VR-01 |
| The `src/view/` modules | Own the chrome, the panes, the panels and the composer | update | REQ-008, VR-02 to VR-10 |
| `src/state.rs` | Mirrors three geometry numbers the view owns | update, geometry only | REQ-009, VR-02, VR-09, VR-10 |
| The test files that the Breaks column of `spec.md` names: `tests/panes.rs`, `tests/panes/*.rs`, `tests/chat.rs`, `tests/chat/*.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/*.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs` and `tests/pty_smoke.rs` | Hold the `vr_02_` to `vr_10_` tests and the tests the new look breaks | update, per row | REQ-008, REQ-010 |
| `design/mockups.md` and `design/chat-mockups.md` | Hold the frames the frame tests compare against | update | REQ-011 |
| The two packet copies of those documents | Hold the same frames for their packets | update | REQ-011 |
| The crate READMEs that VR-12 names and `terminal-screen.md` | Describe the glyphs, the colour roles and the bands | update | VR-12 |
| `src/keys.rs` and `Cargo.toml` | Own the key map and the dependency set | not a consumer | REQ-009 |
| `F/design/visual-spec.md`, the mockups and `compare.html` | Own the design and the approval record | create | REQ-001 to REQ-006 |

Required inventories:
- Same-class producers: `rg -n 'Theme::muted|Theme::state_style' $CR/src` names every call site the role change reaches, and `rg -n '❯|━' $CR/src` names every glyph the framing change reaches.
- Consumers of changed symbols: `rg -n 'body_rows|composer|panel' $CR/src/state.rs` names the three geometry numbers and their readers in the view.
- Matrix axes: the 24 frames, each at its size, against the before set. The required rows are REQ-003 for the frame files, REQ-004 for the pairs and REQ-011 for the frame copies.
- Algorithm invariant: a row is padded to its `cols` and a frame to its `rows`, and every colour repeats a glyph or a word. The adversarial cases are the 24x8 floor, a warning flag that does not fit the top bar, a panel taller than the body and an empty pane.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Phase | Workers | Tasks | Verify |
|---|---|---|---|
| 1a design | 4 | T002 to T005, all file-disjoint: the design, the mockups and their build, `spec.md` and `plan.md`, then `tasks.md`, the acceptance rows, the goal and the summary | REQ-001 to REQ-005 |
| 1b parent amendments | 2 | T007 and T008, then T009, after 020.008 merges | `validate.sh --recursive --strict` on the 020 parent, `validate.sh --strict` on the 003 parent, and `rg -c '^### Q07[5-8]' $P/decision-record.md` printing `4` |
| Approval handoff | 1 | T010, the coordinator asks the operator through AskUserQuestion with `compare.html` | REQ-006 |
| 3 build | 1 | T101 to T113 in VR order in one crate slot, T102 to T104 as one wave with one commit, because the rows share the frame documents and the view files | REQ-008 to REQ-014 |

Phase 3 builds in VR order, one row per commit:

- VR-01 Palette roles and glyphs of visual-spec.md sections 3 and 4 as values: quiet states at the default colour, `Theme::muted()`, `Theme::state_style()`, focus mark `❯`, `━` and rounded corners with ASCII stand-ins
- VR-02 Five chrome rows of visual-spec.md section 5 and `body_rows` as `rows - 5`
- VR-03 Top bar and tab underline of visual-spec.md section 7, with its narrow fitting order
- VR-04 Status row priority, the notice and the footer's left margin of visual-spec.md section 8
- VR-05 Footer key and verb styling of visual-spec.md section 8, labels unchanged
- VR-06 List panes of visual-spec.md section 10: margins, captions, group headings, row columns, an unselected routine name in plain text, quiet markers drawn through `Theme::state_style()`, selection by `❯`
- VR-07 Detail card of visual-spec.md sections 6 and 10, sized to its fields, with human labels
- VR-08 Empty, loading, error, stale and filter bodies and the first-run card of visual-spec.md section 10
- VR-09 Chat headers and the composer box of visual-spec.md section 10
- VR-10 Docked panels of visual-spec.md sections 6, 9 and 10: overlay, command menu, help
- VR-11 Final sweep: confirm every frame document and packet copy pair is identical and run the whole crate gate once more. No copy work, because each row updates its packet copies in its own commit (PD-11)
- VR-12 Docs: the glyph table, the colour roles, the `NO_COLOR` line, the five bands, the top bar and the status row
- VR-13 The after set: 020.008's harness takes all 87 shots into `F/captures/after/` and `compare.html` gains the after shot as a third column

Z5, the architecture map, does not run, because this child changes no connection between parts.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each VR row adds one `vr_NN_` test that fails before the row and passes after it. The crate frame documents with their packet copies (PD-11), snapshots and tests a row breaks are updated in that row's commit, per the Breaks column of `spec.md`, and the full crate suite runs through `suite-lock.sh` after each commit (one commit for the wave of VR-02 to VR-04) and once more at VR-11.

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-008 | `src/theme.rs`, `tests/panes.rs`, `tests/render_keys.rs` and `tests/chat.rs` | `vr_01_` to `vr_10_` | Each row's test fails before the row and passes after it, and `ct vr_NN_` prints at least `1` |
| REQ-010 | `tests/panes.rs` | `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` and `vr_10_ascii_draws_a_stand_in_for_every_new_glyph` | `ct` with each name prints `1`, and prints nothing at `ce58a78e8d9` |
| REQ-011 | `design/mockups.md` and `design/chat-mockups.md` | The existing frame snapshot tests | `diff` of each crate document against its packet copy prints nothing |
| REQ-012 | The crate | `cargo fmt --check`, `cargo clippy` and `cargo test` | All exit 0 through `suite-lock.sh` |
| REQ-013 | The manual testing playbook | `validate-playbook-package.cjs` | Prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-014 | `F/captures/after/` | 020.008's harness | `ls F/captures/after/emulated/*.png \| wc -l` prints `87` |
| REQ-015 | `acceptance-criteria.md` | `validate.sh --strict` | Prints `RESULT: PASSED` and no row reads `Unmet` |

Every command runs from the repository root with the helper block of the Task Notation section of `tasks.md`, so `ct` is the crate test wrapper and `F` is this folder.

REQ-008, the `vr_NN_` tests of VR-01 to VR-10.

```bash
for n in 01 02 03 04 05 06 07 08 09 10; do ct vr_${n}_ >/dev/null || echo "no test vr_$n"; done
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

D3 and D8, and 020.008 merged for Phase 1b.

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 019.003 closed as a whole unit, or released by a PD-15 escape clause | Internal | Yellow | D3. The crate is held, so Phase 3 does not open |
| The operator's approval of the mockups | External | Red until T010 asks | D8. Phase 3 does not open, so VR-01 to VR-13 wait |
| 020.008 merged | Internal | Yellow | Phase 1b cannot amend the parents, and the before shots live only in WT 638. `compare.html` uses local copies of the before PNGs, so Phase 1a works now |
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
| W3 | 2 | T007 and T008 parent amendments, T009 the Q rows, after 020.008 merges | Phase 1b gates |
| W4 | 1 | T101 to T113 in VR order in one crate slot, T102 to T104 as one wave with one commit, because the rows share the frame documents and the view files | REQ-008 to REQ-014 |
<!-- /ANCHOR:waves -->

---
