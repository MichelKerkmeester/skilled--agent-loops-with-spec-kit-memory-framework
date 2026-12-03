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
- `design/visual-spec.md` and its mockups, with the approval record and the VR-style build rows.
- The build rows, each with its crate files and its test.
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
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/` | Create | The visual spec, mockups and approval record (stage 3) |
| `.skilled/crates/bots-tui/src/` and `tests/` | Modify | The approved build rows, named file by file in the design (stage 4) |
| `.skilled/crates/bots-tui/README.md` and `design/` fixtures with their packet copies | Modify | Only when a row changes a glyph, a frame or a documented look (stage 4, PD-11) |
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

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `research/lineages/pi/` holds 12 iteration files, and the run's registry lists the findings they cite.
- **SC-002**: `research/research.md` holds one ranked `DG-` table and a peer review with no open P0 or P1.
- **SC-003**: `tail -n 1 design/visual-spec.md` prints `| **Approved** | Met |`.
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

- Which ranked rows go into the design is the operator's choice at stage 3.
- Whether mouse support enters the design is open: 009 kept mouse mode out unless the operator approves it.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Decision Record**: See `decision-record.md`
- **Parent Spec**: See `../spec.md`
