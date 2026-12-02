---
title: "Feature Specification: Phase 9: visual-redesign"
description: "Redesigns the look of the bots-ui terminal app in the four areas the operator named, with rendered mockups beside the 020.008 before set and an approval gate before any build, so the screen reads clean, calm and clear without changing a key."
trigger_phrases:
  - "visual redesign"
  - "phase 20 visual redesign"
  - "bots ui look redesign"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 9: visual-redesign

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-02 |
| **Branch** | `worktrees/639-openbot-020-009-visual-redesign` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 9 of 9 |
| **Predecessor** | None in the crate order of 020. 019.003 holds the crate before it (PD-15) |
| **Successor** | `002-status-signals`, the next crate unit |
| **Handoff Criteria** | The last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|` with the operator's answer recorded as a Q row, every acceptance row reads `Met`, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots` before 020.002 opens |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 20.9** of the OpenBot parity build: the ninth child of phase 20 and the first crate unit of it in the crate order (Q077).

**Scope Boundary**: It writes the design in Phase 1a, the parent amendments after 020.008 merges in Phase 1b, and the build of VR-01 to VR-13 after the approval line reads Met in Phase 3.

**Dependencies**:
- 019.003 closed as a whole unit or released by an escape clause of PD-15, so the crate is free (D3).
- The approval line of `design/visual-spec.md` reading `| **Approved** | Met |`, which only the coordinator sets after the operator approves the mockups through AskUserQuestion (D8).
- 020.008 merged, so Phase 1b can amend the parents and the before shots are in the repository.

**Deliverables**:
- `design/visual-spec.md`, holding the four areas, the palette roles, the glyphs, the frame grammar, the 18 mockups and the approval record.
- `design/mockups/frames.md`, `build.py`, the 18 `M01-*` to `M18-*` frames and `compare.html`, holding the rendered mockups beside the before set.
- `evidence/review.md`, holding the Fable 5.2 medium review rows of the design and of the build.
- The build rows VR-01 to VR-13, each with its files and its `vr_NN_` test.
- `captures/after/`, the after set of 87 shots from 020.008's harness.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator, looking at the 020.008 before set on 2026-12-02, said the terminal UI "looks pretty bad" and named all four of layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing as the worst parts. The 28 TX rows of 020 change behaviour, and only 005 touches the look (markdown, `--theme`, code colour). No row targets layout, framing, palette, header, tab bar or footer design.

### Purpose
Redesign the look in those four areas, approved by the operator from rendered mockups before any build, so the screen reads clean, calm and clear without changing a key.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `ce58a78e8d9`, from the repository root, with `CR=.skilled/crates/bots-tui`.

```text
$ rg -n 'Color::(Blue|Magenta|DarkGray)' $CR/src/theme.rs
23:    dim: Color::DarkGray,
29:    scheduled: Color::Blue,
31:    stopped: Color::DarkGray,
33:    recurring: Color::Magenta,
$ rg -n 'saturating_sub\(7\)' $CR/src/state.rs $CR/src/view/mod.rs
.skilled/crates/bots-tui/src/view/mod.rs:91:            h.saturating_sub(7),
.skilled/crates/bots-tui/src/state.rs:858:        usize::from(self.size.rows).saturating_sub(7)
$ rg -c 'Modifier::REVERSED' $CR/src/view
.skilled/crates/bots-tui/src/view/mod.rs:2
.skilled/crates/bots-tui/src/view/tabs.rs:3
.skilled/crates/bots-tui/src/view/panes.rs:7
$ rg -n 'BorderType|fn vr_' $CR/src $CR/tests
(exit 1)
```

Quiet states draw in blue, magenta and DarkGray, the chrome takes seven rows, selection and the active tab are reverse video, no card is rounded and no `vr_` test exists.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The design: `design/visual-spec.md`, the 18 mockups and `design/mockups/compare.html` (Phase 1a).
- The parent amendments after 020.008 merges: the 020 parent's phase map, children count, PD-1 crate order, shared-files rows, goal objective and 020.002's Waits for line, the 003 parent's row 20 and BUILD ORCHESTRATION waits, and Q075 to Q078 in the 003 decision record (Phase 1b).
- The build of VR-01 to VR-13 after the approval line reads Met (Phase 3).

### Out of Scope
- Any key change. `src/keys.rs` is not edited, because a key change belongs to 020.001's key map.
- Any new dependency in `Cargo.toml` (PD-3).
- Any behaviour or data change. The redesign changes how the screen draws, not what it does.
- Fewer footer labels, because that is a key-map amendment (S15).
- Any row of 020.002 to 020.007.
- Any Anthropic branding, logo or wording.

### Build rows

Each row builds in Phase 3 only, after the approval line of `design/visual-spec.md` reads Met. A row's test is named `vr_NN_` so `ct vr_NN_` finds it.

| Row | Change | Files | Test | After shots |
|-----|--------|-------|------|-------------|
| VR-01 | Palette roles and glyphs of S2 and S3: quiet states muted, `Theme::muted()`, `Theme::state_style()`, focus mark `❯`, `━` and rounded corners with ASCII stand-ins | `src/theme.rs` | `vr_01_quiet_states_draw_dim_in_the_default_colour` in `tests/panes.rs`, and the theme unit tests updated for `❯` | 05, 81, 83 |
| VR-02 | Five chrome rows of S4 and `body_rows` as `rows - 5` | `src/view/mod.rs`, `src/state.rs`, `src/view/banner.rs` | `vr_02_bands_give_the_body_every_row_the_chrome_leaves` in `tests/panes.rs`: body `(0,2,80,19)` at 80x24, `(0,2,140,35)` at 140x40 and `(0,2,24,3)` at 24x8 | 75, 77 |
| VR-03 | Top bar and tab underline of S6, with its narrow fitting order | `src/view/header.rs`, `src/view/tabs.rs`, `src/view/mod.rs` | `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` in `tests/panes.rs`, at 140, 100 and 24 columns and with Mono | 17, 18, 19, 20, 21, 77 to 80 |
| VR-04 | Status row priority and the notice of S7 | `src/view/footer.rs`, `src/view/banner.rs` | `vr_04_status_row_holds_the_notice_beside_the_working_count` in `tests/panes.rs` | 22, 61 to 65 |
| VR-05 | Footer key and verb styling of S7, labels unchanged | `src/view/footer.rs` | `vr_05_footer_keeps_every_label_and_mutes_the_verbs` in `tests/render_keys.rs` | 66 to 73 |
| VR-06 | List panes of S9: margins, captions, group headings, row columns, selection by `❯` | `src/view/panes.rs` | `vr_06_selected_row_reads_by_its_mark_not_reverse_video` in `tests/panes.rs` | 05, 10, 15, 74 |
| VR-07 | Detail card of S5 and S9, sized to its fields, with human labels | `src/view/panes.rs` | `vr_07_detail_card_is_as_tall_as_its_fields` in `tests/panes.rs` | 05, 10, 15, 27, 59, 60 |
| VR-08 | Empty, loading, error, stale and filter bodies and the first-run card of S9 | `src/view/panes.rs` | `vr_08_first_run_card_names_the_next_command` in `tests/panes.rs` | 01 to 04, 06 to 09, 11 to 14, 16, 58 |
| VR-09 | Chat headers and the composer box of S9 | `src/view/panes.rs`, `src/state.rs` | `vr_09_composer_box_turns_accent_while_typing` in `tests/chat.rs` | 23 to 39, 64, 72, 80, 86 |
| VR-10 | Docked panels of S5 and S9: overlay, command menu, help | `src/view/overlay.rs`, `src/view/mod.rs`, `src/state.rs` | `vr_10_panels_dock_to_the_bottom_and_fit_their_content` in `tests/panes.rs` | 40 to 47, 52 to 57, 69, 70, 73, 87 |
| VR-11 | Frame fixtures regenerated for the new frames, both packet copies in the same commit (PD-11) | `design/mockups.md`, `design/chat-mockups.md`, `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | The existing frame snapshot tests pass, and `diff` of each crate document against its packet copy prints nothing | None |
| VR-12 | Docs: the glyph table, the colour roles and the `NO_COLOR` line | `README.md` of the crate, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | `rg -c '❯' README.md` and `rg -c '━' README.md` each print at least `1` | None |
| VR-13 | The after set: 020.008's harness takes all 87 shots into `F/captures/after/` and `compare.html` gains the after shot as a third column | `F/captures/after/`, `F/design/mockups/compare.html` | `ls F/captures/after/emulated/*.png \| wc -l` prints `87` | All |

### Decisions

| D | Decision |
|---|---|
| D1 | The redesign covers the four areas the operator named (Q076) and nothing else, as `design/visual-spec.md` states them |
| D2 | No key change: `src/keys.rs` is not edited, and every footer label keeps its text, line and priority |
| D3 | Crate order: after 019.003 closes as a whole unit or is released by an escape clause of PD-15, and before 020.002 (Q077). The 020 parent's PD-1 states it once Phase 1b lands |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin |
| D5 | One Fable 5.2 medium review of the design before the approval handoff, one of the build diff before merge, and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported |
| D6 | Each build row has a test named `vr_NN_` in the crate's `tests/`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios |
| D7 | No change lets a bot start, queue, schedule or answer another bot. No Anthropic branding, logo or wording |
| D8 | Phase 3 opens only when the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|`, which only the coordinator sets after the operator approves the mockups through AskUserQuestion |

### Files to Change

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `F/design/visual-spec.md` | Create | 1a | The design, ending with the approval record |
| `F/design/mockups/frames.md`, `build.py`, `M01-*` to `M18-*` (`.ans`, `.txt`, `.png`), `before/*.png` and `compare.html` | Create | 1a | The mockups and the before and after page |
| `F/evidence/review.md` | Create | 1a, 3 | The Fable 5.2 medium review rows |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md`, `goal.md` and `002-status-signals/spec.md` | Modify | 1b | Phase map row 9, nine children, PD-1 order, shared-files rows, objective, 002's wait |
| `specs/system-skilled-bots/003-openbot-parity-build/spec.md` and `decision-record.md` | Modify | 1b | Row 20, the waits rows, Q075 to Q078 |
| `.skilled/crates/bots-tui/src/theme.rs`, `src/state.rs`, `src/view/mod.rs`, `view/header.rs`, `view/tabs.rs`, `view/banner.rs`, `view/footer.rs`, `view/panes.rs` and `view/overlay.rs` | Modify | 3 | VR-01 to VR-10 |
| `.skilled/crates/bots-tui/tests/panes.rs`, `tests/render_keys.rs` and `tests/chat.rs` | Modify | 3 | The `vr_NN_` tests and the frame tests the new look changes |
| `.skilled/crates/bots-tui/design/mockups.md`, `design/chat-mockups.md` and their two packet copies | Modify | 3 | VR-11, both copies in one commit (PD-11) |
| `.skilled/crates/bots-tui/README.md` and `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | 3 | VR-12 |
| `F/captures/after/` | Create | 3 | VR-13, the after set from 020.008's harness |
| This folder's `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Modify | All | This child's docs |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance check |
|----|-------------|------------------|
| REQ-001 | `design/visual-spec.md` covers the four areas, each with a Current, a Target and a Change section | `rg -c '^## [6-9]\. (LAYOUT AND EMPTY SPACE\|HEADER AND TAB BAR\|FOOTER AND KEY HINTS\|COLOUR, BORDERS AND FRAMING)$' $F/design/visual-spec.md` prints `4` and `rg -c '^### (Current\|Target\|Change)$' $F/design/visual-spec.md` prints `12` |
| REQ-002 | Colours are named roles mapped to 16-colour, 256-colour and truecolor values | `rg -c '^[\|] (text\|muted\|accent\|attention\|working\|done\|error) [\|]' $F/design/visual-spec.md` prints `7` |
| REQ-003 | The 18 mockups exist as ANSI files and are rendered to PNG with 020.008's `render.py` | `ls $F/design/mockups/M*.ans \| wc -l` and `ls $F/design/mockups/M*.png \| wc -l` each print `18` |
| REQ-004 | `compare.html` puts each target beside its before shot, before on the left | `rg -c 'class="pair"' $F/design/mockups/compare.html` prints `18`, and `rg -o 'src="[^"]+"' $F/design/mockups/compare.html \| sed 's/^src="//;s/"$//' \| while read p; do test -f "$F/design/mockups/$p" \|\| echo "missing $p"; done` prints nothing |
| REQ-005 | `spec.md` lists the build rows VR-01 to VR-13, each naming its files and a test | `rg -c '^[\|] VR-[0-9]{2} [\|]' $F/spec.md` prints `13` |
| REQ-006 | The design waits for the operator: the last line of `design/visual-spec.md` reads `\| **Approved** \| Pending \|` until the coordinator sets `Met` after the operator approves through AskUserQuestion, with the answer as a Q row | `tail -n 1 $F/design/visual-spec.md` prints `\| **Approved** \| Met \|` |
| REQ-007 | A Fable 5.2 medium review of the design and one of the build record a pass and no open fail | `rg -c '[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `2` and `rg -c '[\|] fail [\|]$' $F/evidence/review.md` prints nothing |
| REQ-008 | Every build row VR-01 to VR-10 has its passing `vr_NN_` test | `for n in 01 02 03 04 05 06 07 08 09 10; do ct vr_${n}_ >/dev/null \|\| echo "no test vr_$n"; done` prints nothing |
| REQ-009 | No key change and no new dependency | `BB=$(sed -n 's/^Build base: //p' $F/implementation-summary.md); test -n "$BB" && git diff "$BB" -- $CR/src/keys.rs $CR/Cargo.toml` prints nothing |
| REQ-010 | `NO_COLOR` and `--ascii` still draw every meaning | `ct mono_` and `ct ascii_` each print at least `1`, and `vr_03_` checks the active tab under Mono |
| REQ-011 | The frame fixtures match their packet copies (PD-11) | `diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` print nothing |
| REQ-012 | The crate gate passes | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and the full `cargo test --locked` through `suite-lock.sh` all exit 0 |
| REQ-013 | The manual testing playbook still validates with 58 scenarios | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-014 | 020.008's harness takes the after set | `ls $F/captures/after/emulated/*.png \| wc -l` prints `87` |
| REQ-015 | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '[\|] Unmet [\|]' $F/acceptance-criteria.md` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The four areas are designed with Current, Target and Change.
- **SC-002**: The operator approves the mockups and the approval line reads Met.
- **SC-003**: Every build row has its passing `vr_` test.
- **SC-004**: No key, no dependency and no behaviour changes.
- **SC-005**: The crate gate and the playbook validator pass.
- **SC-006**: The after set exists.
- **SC-007**: Strict validation passes and no acceptance row reads Unmet.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The operator's approval of the mockups | Phase 3 cannot open | D8. The coordinator asks with `compare.html`, a change request revises the sheet and the mockups and asks again |
| Dependency | 019.003 closed or released (PD-15) | The crate is held | D3, the same wait as every crate child |
| Dependency | 020.008 merged | Phase 1b cannot amend the parents, and the before shots live only in WT 638 | `compare.html` uses local copies of the before PNGs, so it works now |
| Risk | The frame fixtures change everywhere | High: every frame snapshot test moves | VR-11 regenerates both documents and their packet copies in one commit |
| Risk | The redesign collides with 020.002 to 020.007 | Med | It builds first, and S11 of the sheet places every later row in the new look |
| Risk | A light terminal with xterm's palette draws yellow and cyan faintly | Med | P2: every colour repeats a glyph or a word, attention is bold, and 005's `light` theme moves attention to magenta |
| Risk | Fable usage runs out | Med | D5 stops the review and reports it |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A for Phase 1a, and in Phase 3 the draw path gains no allocation per row beyond today's (a card is one `Block`).

### Security
- **NFR-S01**: N/A: no network and no credential.

### Reliability
- **NFR-R01**: The key map and every behaviour stay as they are, so only frame tests move.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: an empty pane draws no card.
- Maximum input: the 24x8 floor draws 3 body rows and one list row, and a panel taller than the body is capped at the body and pages as today.
- Failure path: a warning flag that does not fit the top bar moves to the status row.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | The design, the parent amendments and the build of VR-01 to VR-13, across `design/`, `evidence/`, the crate `src/` and `tests/`, the two frame documents and their packet copies |
| Risk | 12/25 | The frame fixtures change everywhere, so every frame snapshot test moves, and the redesign collides with 020.002 to 020.007 |
| Research | 6/20 | Every design choice is the orchestrator's, recorded as DV-01 to DV-18 in the design |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- Every design choice is the orchestrator's, recorded as DV-01 to DV-18 in the design, and revisable by the operator at the approval.
<!-- /ANCHOR:questions -->

---
