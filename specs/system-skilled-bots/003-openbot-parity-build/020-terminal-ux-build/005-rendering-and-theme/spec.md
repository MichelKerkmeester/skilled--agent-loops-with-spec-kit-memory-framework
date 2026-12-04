---
title: "Feature Specification: Phase 5: rendering-and-theme"
description: "Renders a reply's markdown and a fenced block's code in the Chat transcript, and adds four themes with a live theme list, so a reply reads as structure rather than raw markers and a light terminal stays readable."
trigger_phrases:
  - "rendering and theme"
  - "phase 5 rendering and theme"
  - "markdown replies and themes"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: rendering-and-theme

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 5 of 10 |
| **Predecessor** | `004-navigation-and-help` |
| **Successor** | `006-history-and-search` |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, every `ct tx_NN_` check prints at least `1`, the crate gate passes through `suite-lock.sh`, the playbook validator still prints `scenarios=58`, one Fable 5.2 medium review records a pass, `validate.sh --strict` prints `RESULT: PASSED` for this folder and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the 020 terminal UX build, the fourth of the six children that build TX rows.

**Scope Boundary**: The three rows that change how the Chat transcript draws a reply and how the screen picks its colours: TX-04, TX-17 and TX-19. It writes no key that `001-key-map-delta/design/key-map.md` does not list for TX-17 and TX-19.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- `001-key-map-delta/design/key-map.md` reading `| **Approved** | Met |` on its last line, because TX-17 and TX-19 change keys.
- 019.003 closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case this child waits only for 019.002's approval record, its `Approved rows:` line (PD-15).
- 020.004 merged, because the crate takes one unit at a time (PD-1).

**Deliverables**:
- `$CR/src/view/markdown.rs` and `$CR/src/view/highlight.rs`, the two new in-crate renderers of PD-3.
- The theme work in `$CR/src/theme.rs`, `$CR/src/keys.rs`, `$CR/src/lib.rs`, `$CR/src/view/overlay.rs` and `$CR/src/state.rs`.
- `$CR/tests/chat.rs` and `$CR/tests/panes.rs`, which hold the `tx_04_`, `tx_17_` and `tx_19_` tests.
- `$CR/README.md`, `$TS` and `$UG`, and `$B` for the `--theme` pass-through.
- `evidence/review.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The Chat transcript draws a reply's markdown as raw text, so a heading arrives as a hash, a bullet as an asterisk and a fenced block as a wall of backticks, and a code block carries no colour at all. The screen also offers one palette pair, System and Mono, so a light terminal draws dim text in DarkGray and an operator cannot pick a theme without restarting.

### Purpose
Render a reply's markdown and a fenced block's code in the transcript, and let the operator pick one of four themes from a flag or from a live list, so a reply reads as structure and a light terminal stays readable.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs`, `TS=.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, `UG=.skilled/skills/system-skilled-bots/USER-GUIDE.md` and `N=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`.

```text
$ rg -c 'fn tx_(04|17|19)_' $CR/tests
(exit 1)

$ rg -n 'pub const SHEET' $CR/src/style/sheet.rs
7:pub const SHEET: Sheet = Sheet {

$ rg -n -- '--theme|Alt\+T|Alt\+H' $CR/src $B
(exit 1)
```

Re-pointed after 020.010 cut 1, which moved `src/theme.rs` and `src/view/` into `src/style/`, `src/layout/`, `src/components/` and `src/screens/`: the check that read a moved path reads its new home and was re-run at `c705341a768`.

No `tx_04_`, `tx_17_` or `tx_19_` test exists, so none of the three rows is built. `theme.rs` holds one System palette and one Mono palette, and the third command prints nothing, so the screen has no theme flag, no theme list and no highlight toggle.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- TX-04: render a reply's markdown in the Chat transcript with an in-crate line renderer for bold, italic, inline code, fenced code blocks, lists and headings, wrapped to the pane, with no new dependency (PD-3).
- TX-17: add `--theme <system|dark|light|mono>` with `system` as the default, the four palettes of PD-5, the `ui` verb pass-through, and `Alt+T` in `main` opening a theme list that previews each theme as the cursor moves (PD-4, PD-5).
- TX-19: colour a fenced block tagged TypeScript or JavaScript, Python, Rust, shell, JSON or diff with an in-crate tokenizer, and toggle highlighting with `Alt+H` in `main` on the Chat tab (PD-3).
- Keep every glyph and label meaning in every theme, and draw the same structure without colour under Mono and ASCII.

### Rows

| Row | Opportunity | Value | Cost | Key map |
|-----|-------------|-------|------|---------|
| TX-04 | Render a reply's markdown in the Chat transcript with an in-crate line renderer for bold, italic, inline code, fenced code blocks, lists and headings, wrapped to the pane, with no new dependency | High | M | unchanged |
| TX-17 | Add `--theme <system\|dark\|light\|mono>` with `system` as the default, the four palettes of PD-5, the `ui` verb pass-through, and `Alt+T` in `main` opening a theme list that previews each theme as the cursor moves | Medium | M | changes: `Alt+T` in `main`, the theme list keys and the `--theme` flag |
| TX-19 | Colour a fenced block tagged TypeScript or JavaScript, Python, Rust, shell, JSON or diff with an in-crate tokenizer, and toggle highlighting with `Alt+H` in `main` on the Chat tab | Medium | M | changes: `Alt+H` in `main` on the Chat tab |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds only TX-04, TX-17 and TX-19, as research.md section 7 states them, and opens only on the waits of section 5 of the phase plan (D2 of the phase) |
| D2 | It binds only the keys `001-key-map-delta/design/key-map.md` lists for TX-17 and TX-19, and only after its last line reads `\| **Approved** \| Met \|`. A row whose keys the operator strikes from the delta does not build: the child skips it, closes its REQ and AC rows `Waived` against the approval Q row, records the skip in `implementation-summary.md`, and its goal is amended to drop the row (PD-17) |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording |
| D8 | Both renderers are in-crate modules registered in `$CR/src/view/mod.rs`, and `Cargo.toml` gains no dependency (PD-3) |
| D9 | `--theme` takes `system`, `dark`, `light` or `mono` and defaults to `system`, and the four palettes are the ones PD-5 states (PD-4, PD-5). `NO_COLOR`, `TERM=dumb` and a stdout that is not a terminal each force Mono first, whatever `--theme` says, and the theme list then shows Mono only. Only then does `--theme` pick the theme (PD-18) |
| D10 | TX-19 builds after TX-04, because it colours the fenced blocks TX-04 draws |

### Out of Scope
- Any row the other six 020 children own, because each row lands in exactly one child.
- A new dependency for markdown or syntax highlighting, because PD-3 keeps both renderers in the crate.
- A lifted Codex file, because TX-04 uses `markdown_render.rs` as a pattern only and lifts no code.
- A frame fixture change that no row requires, because a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).
- A new manual testing scenario, because the playbook count stays at 58.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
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
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | TX-04 | A fixture reply with a heading, a bullet list and a fenced block draws no hash, asterisk or backtick, and keeps the block's lines in order and indented | `ct tx_04_` prints at least `1`. It fails today, because no `tx_04_` test exists |
| REQ-002 | TX-17 | With the light theme no cell draws in DarkGray, and the mono tests pass unchanged | `ct tx_17_` prints at least `1` and `ct mono_` prints at least `1`. It fails today, because no `tx_17_` test exists. `ct tx_17_no_color_beats_theme` prints at least `1`, a test in which `NO_COLOR=1` with `--theme light` draws no cell with a colour |
| REQ-003 | TX-19 | A rust fenced block draws keywords and strings in two colours, and `Alt+H` draws it in one | `ct tx_19_` prints at least `1`. It fails today, because no `tx_19_` test exists |
| REQ-004 | Gate | The key-map delta reads approved before the first key write | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-005 | Gate | `Cargo.toml` gains no dependency | `git diff <Base> -- .skilled/crates/bots-tui/Cargo.toml` prints nothing |
| REQ-006 | Gate | The crate gate passes | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and the full `cargo test --locked` through `suite-lock.sh` all exit 0 |
| REQ-007 | Gate | The manual testing playbook still validates with 58 scenarios | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-008 | Gate | One Fable 5.2 medium review of the child's diff records a pass and no open fail | `rg -c '\| fable \| medium \| pass \|$' evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' evidence/review.md` prints nothing |
| REQ-009 | Gate | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' acceptance-criteria.md` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `tx_04_`, `tx_17_` and `tx_19_` tests each pass, so every row has a named test.
- **SC-002**: A reply's markdown draws as structure in the transcript and a tagged fenced block draws in colour, with no new dependency.
- **SC-003**: `--theme` picks one of four palettes, `Alt+T` previews them in a list, and every theme keeps each glyph and label meaning.
- **SC-004**: The crate's format check, lint and tests pass through `suite-lock.sh`.
- **SC-005**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-006**: One Fable 5.2 medium review records a pass and no open failure.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | The child cannot start, because a shared file could be in flight | T000 checks each merge before the first write |
| Dependency | `001-key-map-delta/design/key-map.md` reading `\| **Approved** \| Met \|` | TX-17 and TX-19 change keys, so neither can be built | T000 runs the approval check and stops on anything but `1` |
| Dependency | 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause (PD-15) | The child cannot start, because 019.003 and 020 both write the bots-tui crate | T000 runs the PD-15 checks: the whole-unit check, or the approval record with escape A or escape B |
| Dependency | 020.004 merged | The crate takes one unit at a time (PD-1) | T000 runs the crate-order check and the child waits |
| Risk | A Vibe worker invents a key or a flag | High | Z2 and each row's test. Briefs name the exact REQ text |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml` diffs the crate fixtures against their packet copies, so both copies change in one commit (PD-11) |
| Risk | Fable usage runs out | Med | The review stops and is reported. No Opus stand-in (D5) |
| Risk | A theme change drops a glyph or a label meaning | Med | TX-17's test checks the light theme draws no DarkGray, and the mono tests pass unchanged |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: no row changes a tick or a frame budget. TX-17's preview redraws one frame per cursor move and reads no data.
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No row opens a network connection.
- **NFR-S02**: No file carries a key or a token.

### Reliability
- **NFR-R01**: The terminal guard restores the terminal on every exit, including the theme list and the highlight toggle.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a reply with no markdown draws as plain text, and an untagged or other fenced block draws plain (TX-04, TX-19).
- Maximum input: a fenced block longer than the pane wraps to the pane width and keeps its line order (TX-04).
- Failure path: a terminal that draws no colour, or `--theme mono`, draws the same structure with no colour (TX-04, TX-19).
- `NO_COLOR`, `TERM=dumb` or a stdout that is not a terminal with `--theme light`: Mono wins and the theme list shows Mono only (PD-18).
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | Sixteen files across the screen crate, two new modules, three docs and the `ui` verb, about 200 lines with tests |
| Risk | 10/25 | Two new renderers, four palettes and two new keys, with no new dependency |
| Research | 4/20 | The 016.006 research holds the rows, and the crate's existing theme and view code is the only read outside the docs |
| **Total** | **28/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- What the screen does with a `--theme` value outside `system`, `dark`, `light` and `mono` is not decided. The row's task records the answer before the flag lands.
- The build timing, after 020.004 and 019.003, is the coordinator's reading of Q058 and PD-1.
<!-- /ANCHOR:questions -->

---
