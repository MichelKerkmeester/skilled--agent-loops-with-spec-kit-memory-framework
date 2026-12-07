---
title: "Feature Specification: Phase 10: ui-architecture"
description: "Researches, designs and then builds one place to style the bots-ui terminal app, a library of named visual components with a gallery, and a clear file, folder and module layout, with no drawn byte and no key changed."
trigger_phrases:
  - "ui architecture"
  - "terminal app component library"
  - "terminal app style layer"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 10: ui-architecture

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete (2026-12-05) |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build` |
| **Phase** | 10 of 10 |
| **Predecessor** | `009-visual-redesign` |
| **Successor** | None |
| **Handoff Criteria** | `research/research.md` answers the three parts with sources, then `design/ui-architecture.md` states the architecture and reads `\| **Approved** \| Met \|` on its last line before any build, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 10** of the 020 terminal UX build. The operator asked for it on 2026-12-02 late evening.

**The operator's words, verbatim**:

> Ps we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app
>
> If html / css is not
> Literally relevant still create dedicated phase that researchs and optimizes that as much as possible also really clear file names, folder structure and component / logic architecture

**Coordinator reading**: the app is a Rust ratatui crate, so there is no HTML or CSS. The request asks for the same ease: one place to change how things look, named visual parts that are reused and shown, and a layout of files and logic that a newcomer reads without a guide.

**Scope Boundary**: Stage 1 researches, stage 2 designs and stage 3 builds. Stages 1 and 2 write no product code. Stage 3 waits for the design review, for 019.003 and for the operator's word on the design and the order.

**Dependencies**:
- 019.003 closed or released by an escape clause of PD-15, before the build (PD-1).
- The operator's word on building this child before 020.009's build. The operator placed 020.009 first after 019.003 before this request existed.

**Deliverables**:
- `research/research.md`, the synthesis of the deep-research run, with a component inventory table from the real crate.
- `design/ui-architecture.md`, stage 2, ending `| **Approved** | Pending |`.
- Stage 3, in two cuts (design section 12): cut 1 writes `src/style/`, `src/components/`, `src/screens/`, `src/layout/` and `src/text/` with the golden, the import check, the gallery, the frame writer and the component reference, cut 2 splits `src/state.rs`, `src/keys.rs` and `src/cli.rs` and takes the component PNGs.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Changing how the terminal app looks means finding the drawing code: 13 lines in `view/panes.rs`, `view/tabs.rs` and `view/mod.rs` name a modifier or a colour beside the 31 in `theme.rs`. No visual part has its own file and no gallery shows the parts. `state.rs` is 6400 lines, `keys.rs` 2264, `view/panes.rs` 2051 and `cli.rs` 1497, so a newcomer needs a guide.

### Purpose
One documented place styles the app by named role, every visual part is one named component shown in a gallery, and the folders, file names and module imports follow one stated direction, with no drawn byte and no key changed.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `b4ee6a8b259`, from the repository root, with `CR=.skilled/crates/bots-tui`.

```text
$ wc -l $CR/src/state.rs $CR/src/keys.rs $CR/src/view/panes.rs $CR/src/cli.rs $CR/src/theme.rs
    6400 .skilled/crates/bots-tui/src/state.rs
    2264 .skilled/crates/bots-tui/src/keys.rs
    2051 .skilled/crates/bots-tui/src/view/panes.rs
    1497 .skilled/crates/bots-tui/src/cli.rs
     623 .skilled/crates/bots-tui/src/theme.rs
   12835 total
$ rg -c 'Modifier::|Color::' $CR/src
.skilled/crates/bots-tui/src/theme.rs:31
.skilled/crates/bots-tui/src/view/panes.rs:8
.skilled/crates/bots-tui/src/view/tabs.rs:3
.skilled/crates/bots-tui/src/view/mod.rs:2
$ ls -d $CR/src/components $CR/src/style
ls: .skilled/crates/bots-tui/src/components: No such file or directory
ls: .skilled/crates/bots-tui/src/style: No such file or directory
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Part 1, styling: research and then design the one place that decides colours, weights, spacing, glyphs and borders by named role, and how close to a stylesheet it can get inside PD-3.
- Part 2, component library: research and then design one named component with one file for every visual part the app draws, its inputs, its states and its style roles, a gallery from fixtures with PNG captures under `.skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/` and `components/mobile/`, and a short component reference.
- Part 3, names, folders and logic: research and then design the folder structure, the file names, the module graph with one direction of dependency between state, logic and drawing, the split of the four large files and a check that fails when a module breaks it.

### Research questions

| RQ | Question |
|----|----------|
| RQ1 | What is the app's full component inventory, and where does each style decision sit today, by file and line? |
| RQ2 | How do Claude Code, Orca, the context repos and the best open terminal apps and libraries organise styling, components, galleries and folders? |
| RQ3 | What carries over to ratatui 0.30 with no new dependency? |
| RQ4 | What are the ranked options for styling, with cost and risk: Rust tokens only, a style file, a per-user override, live reload, per-component style blocks? |
| RQ5 | What are the ranked options for the component library and the gallery, with cost and risk? |
| RQ6 | What are the ranked options for the folder layout and the module graph, what are the risks of splitting `state.rs`, and which tests prove that no drawn byte and no key changed? |

### Boundaries

| B | Boundary |
|---|----------|
| B1 | No new dependency in `Cargo.toml` (PD-3) |
| B2 | The restructure changes no drawn byte and no key. The frame tests, the pty tests and 020.008's captured frames prove it. The new look stays 020.009's, the keys stay 020.001's |
| B3 | TX-17 in 020.005 owns the four palettes and `--theme`. This child owns the shape they fill |
| B4 | `NO_COLOR`, `--ascii`, `TERM=dumb` and the 16, 256 and truecolor tiers keep working |
| B5 | A style file under the state root, if the design has one, is owner only (the state-root rule D4) |
| B6 | The crate is written by one unit at a time (PD-1) |
| B7 | Nothing lets a bot start, queue, schedule or answer another bot |
| B8 | No option, trait or layer without a present user |

### Out of Scope
- Product code, in stages 1 and 2. Stage 3 writes the files of `design/ui-architecture.md` section 3 and no other.
- A path or a flag that reads a style file at run time, a per-user style file and live reload (design sections 2 and 15).
- A new look, a new key or a new behaviour.
- The 020 and 003 parent docs, in stages 1 and 2, because 020.009's worktree owns the next amendment there.

### Auto-decisions

Logged under the operator's overnight order, "Im going to sleep untill 06;00 comtinue autonomously and dont stop waiting for me answering questions". Each is reversible until the build starts.

| AD | Decision | Reason |
|----|----------|--------|
| AD-1 | This is a child of 020, not a top-level phase | A new top-level phase would break the 003 goal's count of 20 phases (the Q070 precedent) |
| AD-2 | The build goes after 019.003 and before 020.009's build | Restyling on top of a component library avoids drawing the same views twice. The change is named to the operator at 06:00 |
| AD-3 | Two lineages, Vibe `deepseek-flash` and cli-pi `llmgateway/deepseek-v4.1-flash-1017` at max, five iterations each, concurrency 2, stop policy max-iterations | The DeepSeek swarm order |
| AD-4 | The build is two cuts. Cut 1 goes after 019.003 and before 020.009's build, cut 2 after 020.007 | Coordinator ruling on the review of 2026-12-03. Cut 1 holds both asked-for parts, and cut 2 after the TX rows forces none of them through a re-anchor table (design section 12.3) |
| AD-5 | The style form recommended is a readable Rust sheet, `src/style/sheet.rs`, and the JSON file stays the operator's alternative | Coordinator ruling on the review. The operator decides at approval (design section 5) |

### Files to Change

| File Path | Change Type | Stage | Description |
|-----------|-------------|-------|-------------|
| `research/` | Create | 1 | The deep-research packet and `research.md` |
| `design/ui-architecture.md` | Create | 2 | The architecture, the move map and the approval line |
| `.skilled/crates/bots-tui/src/`, `.skilled/crates/bots-tui/tests/` | Modify, Create | 3 | The tree of design section 3, by the steps of section 12 |
| `.skilled/crates/bots-tui/README.md` and the code folder READMEs | Modify, Create | 3 | The layout and the styling guide |
| `.skilled/skills/system-skilled-bots/assets/screenshots/components/` | Create | 3 | 29 PNG files in `desktop/` and `mobile/`, and `index.md` |
| `.skilled/skills/system-skilled-bots/` `README.md`, `ARCHITECTURE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md` and three playbook scenarios | Modify | 3 | Paths and lines of moved code, and one link to the component reference |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | Regenerate | 3 | Its own script, after folders change |
| `.skilled/crates/bots-tui/design/write-frames.sh` | Create | 3 | The frame writer of design section 8.2 |
| `evidence/review.md`, `scratch/gallery/`, `scratch/capture/` | Create | 3 | The build review, the renderer copy and the frame comparison |
| This folder's `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Create | 1, 2 | This child's docs. Stage 2 rewrites the build parts from the design |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files. REQ-001 to REQ-005 are the research and the design. REQ-006 to REQ-017 are the build.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `research/research.md` holds one ranked options table for each of the three parts |
| REQ-002 | `research/research.md` holds a component inventory table checked against the crate: component, file and line where drawn today, states, style decisions and where they sit |
| REQ-003 | Every citation the synthesis keeps was opened, and what stays unverified is marked |
| REQ-004 | `design/ui-architecture.md` ends with an approval line and no build starts while it reads Pending |
| REQ-005 | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads Unmet |
| REQ-006 | One file, `src/style/sheet.rs` (or `src/style/style.json` if the operator picks it), decides every colour, weight, glyph, border and column width, no file under `src/components/` or `src/screens/` holds one, and changing any one entry changes a drawn cell |
| REQ-007 | A sheet with a missing or unknown role, ink or weight or a bad hex value does not compile, and a glyph that is not exactly one cell or a stand-in that is not ASCII fails a `sheet_` test that names its key. With the JSON file the same faults are refused by name, and `bots-ui` exits 1 on its run branch only, after `--version` |
| REQ-008 | Every visual part the app draws is one named component with its own file, 29 in all, and the gallery draws each state of each |
| REQ-009 | `index.md`, the component reference, is in the skill's `assets/screenshots/components/` from cut 1 and the skill README links it once. The 29 component PNG files join it in cut 2, after 020.009's build, in `components/mobile/` when the entry's grid is a phone grid and in `components/desktop/` otherwise |
| REQ-010 | The modules import in the one direction of design section 4, a test fails when one does not, and `src/state.rs`, `src/keys.rs`, `src/cli.rs`, `src/theme.rs` and `src/view/` are gone |
| REQ-011 | Every drawn cell and the key table are as they were: the whole-cell golden taken before each cut's first move is unchanged at that cut's end |
| REQ-012 | Every test of each cut's base still runs at that cut's end with the same assertions, and the whole gate passes |
| REQ-013 | The 87 shots of 020.008's inventory draw the same text from each cut's base binary and that cut's end binary |
| REQ-014 | `Cargo.toml` and `Cargo.lock` are unchanged from each cut's base to its end, and `NO_COLOR`, `TERM=dumb`, `--mono` and `--ascii` draw as before |
| REQ-015 | No live document names a moved path, and every code folder has a README |
| REQ-016 | One Fable 5.2 medium review reads the build and records a pass with no open fail |
| REQ-017 | One command rewrites every frame row the frame tests compare in the two frame documents and their packet copies, and is never run by CI |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator can read one ranked recommendation per part, each with its cost and its source.
- **SC-002**: Every component the app draws today is in one table with its file and line.
- **SC-003**: The design waits for the operator.
- **SC-004**: The operator changes one value in one file and sees it in every component with one command.
- **SC-005**: A newcomer finds any visual part by its file name.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The operator's word on the build order | The build does not open | AD-2 is named at 06:00 and reversible |
| Dependency | 019.003 closed or released | The crate is held | PD-15 |
| Risk | Splitting `state.rs` moves code 24 of the 28 TX rows name | High | Design section 14 re-anchors 020.001 to 020.007 and 020.009, and section 12 moves the leaves first |
| Risk | The style form the operator wants differs from the one recommended | Low | Design section 5.2 is the alternative, one step that adds the JSON file and its schema |
| Risk | A lineage fails or returns thin findings | Med | Keep the finished iterations, report the counts from the state files |
| Risk | A citation does not resolve | Med | Every kept citation is opened and the rest is dropped |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The sheet is a constant. A drawn frame parses nothing, and the existing budget test of 2,000 rows passes unchanged.

### Security
- **NFR-S01**: The app reads no style file at run time. The look is compiled in, so no one changes how an approval is drawn by writing a file.

### Reliability
- **NFR-R01**: No drawn byte and no key changes.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a sheet with a missing entry does not compile, and the compiler names the field.
- Maximum input: the 24x8 floor and the 140 column layout draw as today.
- Failure path: a malformed value fails the build or a `sheet_` test before it ships, so the binary has no style failure at run time. Stage 1's text said it falls back to a built-in value. A fallback needs a second copy of every value, which is the duplication this child removes.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | Every file of the crate's drawing, state, keys and client code |
| Risk | 14/25 | The build moves the files most other units name |
| Research | 16/20 | Two lineages, five iterations each |
| **Total** | **50/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Does the operator accept the build order of AD-2? Asked at 06:00 by the coordinator. The research and the design do not wait for it.
- Which style form: the readable Rust sheet the design recommends, or the JSON file (design section 5)?
- Does cut 2 go after 020.007, as the design recommends, or straight after 020.009 (design section 12.3)?
- Is a `--style <path>` flag wanted on top? The design says no.

The generated block below is the research as it stood. It ranked the Rust sheet first, and the design recommends it too (design section 5).

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Abridged from `research/research.md`, which stays the source of truth.

- Styling: rank 1 is one Rust role sheet in `src/style/`, components name roles, and a test fails on a colour, modifier or glyph literal outside it. A JSON file with `base` and `overrides` is rank 2 and waits for the operator's word.
- Component library: rank 1 is `src/components/`, one file per part with plain functions, a gallery test over every state from fixtures and PNG by 008's renderer.
- Layout: rank 1 is `style`, `components`, `screens`, `state` and `keys` folders with one import direction and a test that reads the sources against an allow list. The cycles between state and view, state and keys, and state and model are cut first.
- The frame tests read glyphs and few colours, so a whole-cell golden is taken before the first move.
- Both lineages ran five iterations and stopped at the cap. The run did not converge by measure.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
