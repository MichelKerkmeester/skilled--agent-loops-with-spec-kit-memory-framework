---
title: "Decision Record: Phase 4: navigation-and-help"
description: "The readings the unit orchestrator took under the overnight order Q110 while building the navigation and help rows: who wrote what, the detail width, the held Chat d, the menu's key entries, one level of Esc back, the wheel and the held row click, and the re-anchored files."
trigger_phrases:
  - "navigation and help decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help"
    last_updated_at: "2026-12-04T07:30:00Z"
    last_updated_by: "020-004-fix"
    recent_action: "Added ADR-009 in fix round 1"
    next_safe_action: "The operator confirms or reverses each reading"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-004-dr"
      parent_session_id: null
    completion_pct: 80
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 4: navigation-and-help

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The orchestrator wrote the crate rows and pi workers wrote the guides

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-001-context -->
### Context

D4 names Vibe `deepseek-flash` workers. The dispatch for this unit overrides it: `vibe-worker.sh` reads the keychain, which Q110 bars, so pi, GLM, SWE-2 and Codex workers stand in. The six crate rows all write `src/keys.rs` and `src/state.rs`, so two workers could never run on them at once.

### Constraints

- No two live workers write one file.
- Q110 bars the keychain.
- The 020.003 unit took the same reading (its ADR-002).
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: the orchestrator built row 0 and TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26 serially in its own hands, each with a red run in its commit body. Three pi workers wrote the three guides (T007 to T009) in parallel on disjoint files, and the orchestrator read each diff and ran its check.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Orchestrator on the crate, pi on the guides (chosen)** | no shared-file race, red runs recorded | fewer worker hours spent | 8/10 |
| One worker per crate row in series | D4's spirit | six briefs on two shared files, each needing a fix pass | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What it costs**: D4's worker rule is deviated and recorded here.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: nothing to undo: the commits stand on their tests.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: d opens the detail wherever no detail column is drawn

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted, confirmed by the operator under Q118 (question #28: "Keep 100") |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-002-context -->
### Context

The approved key map says `d` opens the detail below 120 columns and does nothing from 120. Since the redesign the list body draws its detail column from `DETAIL_FROM`, 100 columns, and beside the bots sidebar. Between 100 and 119 columns the column is already drawn.

### Constraints

- `d` must never open a second copy of a detail already on screen.
- The key map's reason is that the column already draws the detail.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: `d` binds while the body draws no detail column: below 100 columns and with no sidebar. That keeps the key map's reason and follows the layout as built. `tx_03_d_does_nothing_where_the_column_already_draws` holds 100 and 120, and 99 opens.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Bind on the column (chosen)** | matches the drawn screen | differs from the literal 120 | 9/10 |
| Bind below 120 literally | matches the text | opens a page the column already shows at 100 to 119 | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What it costs**: the guides say 100 columns, and `key-map.md` said 120 at its line 48. The reading was put to the operator as question #28 in the night's questions file, beside #26 and #27 for ADR-003 and ADR-006. Q118 confirmed it ("Keep 100"), and line 48 of `001-key-map-delta/design/key-map.md` now reads 100 in its three places.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: bind on `WIDE` instead of `detail_column()`.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: The Chat tab's d is not built here

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Superseded by Q118: the operator ruled the Chat `d` built in this unit, see ADR-010. The text below is kept as it was decided |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-003-context -->
### Context

Line 49 of the approved key map also gives TX-03 a `d` on the Chat tab that opens the chat fields as a docked panel. This unit's `spec.md` scope and REQ-001 name the list `d` only, and the docked chat panel is a new frame no REQ here checks.

### Constraints

- D2 binds only the keys the delta lists, as a ceiling.
- No REQ or AC row here covers the chat panel.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: the list `d` is built and the Chat `d` is not. Question #26 asks the operator whether the Chat `d` belongs to this unit or a later one.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Build the list d only (chosen)** | stays inside the frozen scope | the approved Chat line waits | 7/10 |
| Build both | the whole key map line lands | a new frame without a REQ or test target | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What it costs**: one approved key map line waits on the operator.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: none needed: nothing was built for it.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: The menu lists a key once, by the action it runs

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-004-context -->
### Context

TX-14 asks the menu to list the rows of its opening context and run each as its key does. Some labels name several keys with different actions, the menu's own keys would open the menu again, the existing `open` command duplicates `Enter open` on the Inbox, and a key's description is prose that matched almost any filter.

### Constraints

- Enter must run exactly what the key does.
- D10 keeps prompt rows out.
- The two-tier ranking stays.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: a key entry is listed when every row with its label resolves to one action. `Alt+1..4 tabs`, `[ ] cycle`, the arrows and `PgUp/PgDn page` are left out, and so are the keys that open the menu. `Command::Open` is removed, since `Enter open` runs the same action. A key entry matches the filter on its label alone.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One entry per single-action label (chosen)** | Enter is never ambiguous | multi-key labels have no entry | 8/10 |
| List every label and run its first row | complete list | Alt+1..4 tabs would always pick Activity | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What it costs**: eleven older palette tests were updated to the new list, named in the TX-14 commit.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: restore `Command::Open` and the old filter in `palette_keys`.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: Esc back keeps one level and a tab key drops it

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-005-context -->
### Context

TX-24 returns `Esc` to the tab and row a drill left and shows the origin as a short crumb. The row does not say how deep the way back goes, what drops it or how the crumb is drawn.

### Constraints

- `Esc` keeps one meaning per context (PD-6).
- No new mark outside the sheet.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: one origin is kept, and a second drill replaces it. A tab the operator picks (Alt+1..4, `[`, `]`, the menu's bot command) drops it, so `Esc` never jumps from an unrelated tab. The crumb is the text `from <Tab>` in the Tab role after the tabs, sized by the bar's own forms, so no glyph enters the sheet.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One level, dropped by a tab key (chosen)** | predictable, small | no history stack | 8/10 |
| A stack of origins | deep back | a second meaning for Esc that the map does not list | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What it costs**: the guides describe one level. The crumb is drawn only where the tab bar's chosen form still fits it, so on a narrow bar it gives way and the tab labels and the right-hand text stay (fix round 1, after the Z2 review found the crumb taking them below 80 columns). `Esc back` on footer line 1 still names the way back there.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: drop the `drill_origin = None` lines to keep the way back across tab keys.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: The wheel moves the open panel or the body, and a row click is held

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted; the held row click resolved by Q118 |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-006-context -->
### Context

The key map binds the wheel to the list, transcript or panel under the pointer, and a click to the tab or row under it. Every open panel is an exclusive context that covers the body below it. The list line maps in `state.rs` (`activity_line`, `inbox_line`, `routine_line`) predate the redesign's caption and group gaps and do not match the drawn rows.

### Constraints

- A click must never select a row other than the one under the pointer.
- No row may be built on a map that is wrong.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: a wheel step moves the open help, menu or prompt, or else the body's list, picker or transcript, without reading the pointer's cell. A click on a tab's digit or label selects the tab. A click on a list row is held: it needs the screens to export where each row is drawn. Question #27 asks the operator whether to build that here or later.

**Held clause resolved by Q118 (2026-12-04)**: the operator ruled "Build it in 020.004". Each list screen now builds, beside the lines it draws, the row each line belongs to, and exports it as `activity_row_at`, `inbox_row_at` and `routine_row_at`. Both the paint and the export place the list through one `list_rect`, so a click maps to the row under it, the caption, a heading, the blank rows between groups and the rows under the last row name no row, and a cell in the detail column beside the list names none either. The old line maps in `state.rs` are not read by the click. A click selects the row under it and keeps the drawn window: each list pane returns the first line it drew, the state stores that line as the tab's scroll, and the pane moves the window only when the selected row is not whole inside it. So a row clicked in a long scrolled list stays under the pointer and a second click on the same cell selects the same row (corrected after the Q118 narrow review, finding A-1; the earlier sentence said the window follows the arrow keys' scroll rule, which moved the list under the pointer).
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Wheel by context, tab click, row click held (chosen)** | no wrong selection | row click waits | 7/10 |
| Row click on the old line maps | the whole row lands | selects the wrong row on Activity | 2/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What it costs**: REQ-006's own check (wheel over the transcript, no capture without the flag) is met. The row click half of the row's target waited on question #27 and is built since Q118.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: none needed for the held half.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: Re-anchored paths and files outside the list

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-007-context -->
### Context

The plan names `view/panes.rs`, `view/mod.rs` and `view/tabs.rs`, which 020.010 cut 1 moved. CHK-010 and CHK-028 allow crate tests only in `render_keys.rs` and `pty_smoke.rs`.

### Constraints

- 020.010 design 14.2 re-anchors old paths on the new layout.
- Tests belong beside their fixtures.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: the rows land in `src/screens/{activity,inbox,routines}.rs`, `src/components/{pane_frame,palette_panel,tab_bar,help_panel}.rs`, `src/layout/palette.rs`, `src/style/metrics.rs` and `src/app.rs`, each named in its commit body. `tests/chat.rs` carries the row 0 case and the transcript wheel case, beside their chat fixtures, and `runtime/tests/cli-ui.vitest.ts` holds the `--mouse` pass-through.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Re-anchor and record (chosen)** | tests sit with their fixtures | CHK-010 and CHK-028 read two extra files | 8/10 |
| Force every test into the two named files | CHK-010 passes literally | copies the chat fixtures | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What it costs**: CHK-010 and CHK-028 list the extra files with this ADR as the reason.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**: as the decision says, in the commit that built the row.

**How to roll back**: none.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: The crate order wait is read from the dispatch

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-008-context -->
### Context

T000's crate order check needs no `Unmet` row in `003-composer-editing/acceptance-criteria.md`. At the base it prints `4`: TX-10 is held for the operator (question #20) and AC-011 is held with it. The coordinator dispatched this unit anyway, after merging 020.003's close into the integration branch.

### Constraints

- PD-1 runs the crate children in number order so no two write the crate at once.
- 020.003 has merged and writes nothing more until TX-10 is ruled, and TX-10 names files this unit does not touch.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: build, reading the dispatch as the coordinator's release of the PD-1 wait, as 020.003 read it in its own ADR-005. The literal check stays recorded as not passing under Gates.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Build on the dispatch (chosen)** | the night's order runs, no shared file is in flight | PD-1's literal check does not pass | 7/10 |
| Wait for TX-10 | PD-1 to the letter | the unit waits on an operator answer for files it never touches | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What it costs**: PD-1 stays the coordinator's to release in the record.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the rows it touches build or hold honestly |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**: nothing in the crate.

**How to roll back**: none needed.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:adr-009 -->
## ADR-009: The command menu leaves the exit keys out

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-009-context -->
### Context

ADR-004 lists the opening context's keys in the menu, and `Ctrl+C exit` and `Ctrl+D exit` were two of them. An exit quits on a second press of the same key, and a run from the menu closes the menu. The Z2 review ran each entry twice and neither quit: both returned no effect. The coordinator's ruling asked for the entries to complete an exit or to leave the menu, whichever is simpler.

### Constraints

- An entry runs what its key does there (ADR-004), so an entry that cannot do that misleads.
- The footer and help already name both exit keys on every tab.
<!-- /ANCHOR:adr-009-context -->

---

<!-- ANCHOR:adr-009-decision -->
### Decision

**We chose**: leave both exit keys out of the menu, as its own key is left out. `palette_keys` skips `Action::Exit` beside `Action::OpenPalette`, and `tx_14_the_menu_lists_no_exit_key` holds it on Routines, Activity and the empty shell.
<!-- /ANCHOR:adr-009-decision -->

---

<!-- ANCHOR:adr-009-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Leave them out (chosen)** | one line, no new path to quit | the menu no longer names how to quit | 8/10 |
| Make an entry quit at once | the entry does what its label says | a stray `Enter` in the menu quits with no second press, unlike the key | 4/10 |
| Make an entry arm the hint and keep it across the menu's close | the key's two-press rule holds | a new state the hint does not carry today, for a path the footer already covers | 5/10 |

**Why this one**: it is the simpler fix the ruling allows and it keeps the two-press rule under Q110.
<!-- /ANCHOR:adr-009-alternatives -->

---

<!-- ANCHOR:adr-009-consequences -->
### Consequences

**What it costs**: two menu rows. The golden menu frames each lose two rows, and the guides say the exit keys stay out.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | L | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-009-consequences -->

---

<!-- ANCHOR:adr-009-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the review ran both entries and neither quit |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | no entry is listed that cannot do what its key does |
| 4 | **Fits Goal?** | PASS | D10 and ADR-004 stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-009-five-checks -->

---

<!-- ANCHOR:adr-009-impl -->
### Implementation

**What changes**: `palette_keys` in `src/state.rs`, the menu tests that count entries, the golden menu frames and the two guides.

**How to roll back**: drop `Action::Exit(_)` from the skip in `palette_keys` and rewrite the golden.
<!-- /ANCHOR:adr-009-impl -->
<!-- /ANCHOR:adr-009 -->

---

<!-- ANCHOR:adr-010 -->
## ADR-010: The Chat tab's d docks the conversation's fields under the transcript

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The operator ruled the row (Q118, question #26: "Build in 020.004"). The unit orchestrator took the readings below, revisable by the operator |

---

<!-- ANCHOR:adr-010-context -->
### Context

Line 49 of the approved key map gives `d` on the Chat tab: "Open the chat fields as a docked panel at every width (PD-6). Label `d detail`, help only". PD-6 adds that the Chat tab has no side column once 020.009 merged. ADR-003 held it because no REQ covered it, and Q118 rules it built here with its own REQ (REQ-012) and a red-first test. Three readings were open: what "the chat fields" are, how the panel docks and which keys close it.

### Constraints

- The key map binds `d` in `main` on the Chat tab only, so a typed message keeps `d` as a letter.
- `Esc` keeps one meaning per context (PD-6, D8).
- No new dependency, and every colour through the sheet.
<!-- /ANCHOR:adr-010-context -->

---

<!-- ANCHOR:adr-010-decision -->
### Decision

**We chose**:
- **The fields** are the ones the Chat tab's side column drew before the redesign removed it: `detail_block::chat_detail`, which names the conversation, the default bot, the message count and then what is sending, unanswered or the last reply, with its file. It had no caller since the redesign, so the panel brings it back unchanged.
- **The panel** docks to the bottom of the main pane under one rule through `overlay::dock`, the way the theme list and help do, so the transcript and the composer keep the rows above it. Its title takes the pane title's role and its fields the detail role, both from the sheet.
- **The keys**: the open panel is the `detail` context the list's page uses, so `d` or `Esc` closes it and `Ctrl+D`, `Ctrl+L` and `Ctrl+Z` act as they do there. A separate `chat_detail` flag holds it, because the list's flag closes whenever a read leaves its tab with no selected row, which the Chat tab never has.

**How it works**: `d` in `main` with `When::ChatTab` runs `OpenDetail`, which sets `chat_detail` on the Chat tab and `detail` on a list. `CloseDetail` clears both. `detail_open` counts the Chat flag on the Chat tab only, so the wheel and a click rest under the panel as they do under the list's page.

**One label, two keys**: the key map labels both keys `d detail`, and help and the command menu read a description by label alone, from the first row that carries it. With the Chat row first, Routines' menu described its `d` as the chat fields (`palette_lists_every_binding` and `ui_23_` went red). `keys::description_in` now reads the first row with the label that is bound in the stack the panel lists, and falls back to the old lookup, so each tab describes its own key and every other help or menu line keeps its text. The golden frames that changed are `help: the keys on chat 80x24` in color, mono and ascii, where help on Chat now lists `d detail`.
<!-- /ANCHOR:adr-010-decision -->

---

<!-- ANCHOR:adr-010-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Bring back `chat_detail` in a docked panel (chosen)** | the fields the column drew, one rule like every panel | the transcript loses rows while it is open | 9/10 |
| A full-body page like the list's detail | more rows for the fields | hides the transcript the fields describe, and the key map says docked | 4/10 |
| Reuse the list's `detail` flag | one flag | a read clears it on a tab with no selected row | 2/10 |

**Why this one**: it follows the key map's words, keeps the transcript in view and reuses the one renderer of the chat fields.
<!-- /ANCHOR:adr-010-alternatives -->

---

<!-- ANCHOR:adr-010-consequences -->
### Consequences

**What improves**: the conversation's facts are one key away again at every width.

**What it costs**: while the panel is open the transcript draws in the rows above it, and help on the Chat tab lists `d detail`.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later read changes the fields under an open panel | L | the panel is rebuilt from the state on every frame |
<!-- /ANCHOR:adr-010-consequences -->

---

<!-- ANCHOR:adr-010-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q118 rules the row built here |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | `tx_03_d_on_the_chat_tab_docks_the_chat_fields_and_d_or_esc_closes_them` holds 80 and 140 columns |
| 4 | **Fits Goal?** | PASS | the key map line 49 lands as approved |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-010-five-checks -->

---

<!-- ANCHOR:adr-010-impl -->
### Implementation

**What changes**: the `d` row in `src/keys.rs`, `chat_detail` and `chat_fields_open` in `src/state.rs`, the panel in `src/screens/mod.rs`, the test, the guides and any golden frame that lists Chat's keys.

**How to roll back**: remove the `d` row and the panel, and rewrite the golden.
<!-- /ANCHOR:adr-010-impl -->
<!-- /ANCHOR:adr-010 -->

<!-- ANCHOR:adr-011 -->
## ADR-011: A short body's Chat panels dock above the input they would cover

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of the reopened round, under Q122, Q125 and Q126, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-011-context -->
### Context

Q126 rules that on a short terminal the fields panel, the command menu and help never cover the chat input: they dock above it, take the rows left and page or cut their content. The narrow review's B-2 found the fields panel taking every row at 12 rows and fewer. Docking was approved elsewhere as panel under the composer.

### Constraints

- The input is drawn in every Chat state with a bot (Q125).
- The tall-body docking the operator approved stays as it is.
<!-- /ANCHOR:adr-011-context -->

---

<!-- ANCHOR:adr-011-decision -->
### Decision

**We chose**: a panel that would leave the Chat pane no row docks above the input instead, and only then. The pane keeps its full height, the input keeps its row, and its two rules where the body holds them, and the panel docks to the bottom of the rows above. `layout::palette::panels_main` names that rectangle for the menu, help and the theme list, and the help scroll and the menu's confirm check measure from it, so a key pages what the frame draws. The theme list joins the rule because at 80x10 it also covered the input. A command menu that fills a 19-row body at 80x24 docks above the input too, because it would cover it.
<!-- /ANCHOR:adr-011-decision -->

---

<!-- ANCHOR:adr-011-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Above the input only when it would be covered (chosen)** | the input never hides, tall bodies keep the approved order | two docking orders | 9/10 |
| Always above the input | one order | changes approved tall-body frames | 5/10 |
| Cap the panel under the composer | one order | a panel of one or two rows on a short body | 4/10 |

**Why this one**: it does exactly what Q126 asks where it asks it and leaves every approved tall frame alone.
<!-- /ANCHOR:adr-011-alternatives -->

---

<!-- ANCHOR:adr-011-consequences -->
### Consequences

**What improves**: the input stays visible under every panel at every size.

**What it costs**: two docking orders, chosen by whether the panel fits under the input.

| Risk | Impact | Mitigation |
|------|--------|------------|
| An operator expects the panel at the bottom on a short body | L | the panel's rule sets it off and the input sits where it always sits |
<!-- /ANCHOR:adr-011-consequences -->

---

<!-- ANCHOR:adr-011-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | a ruling or a review finding names the row |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | the red-first tests named in the commit hold it |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-011-five-checks -->

---

<!-- ANCHOR:adr-011-impl -->
### Implementation

**What changes**: `src/layout/palette.rs`, `src/screens/mod.rs`, the help scroll in `src/state.rs`, tests and the panels golden.

**How to roll back**: drop `panels_main` and the above-input branch in `draw_shell`, and rewrite the golden.
<!-- /ANCHOR:adr-011-impl -->
<!-- /ANCHOR:adr-011 -->

<!-- ANCHOR:adr-012 -->
## ADR-012: The mouse is on by default, --mouse stays a no-op, and the selection key follows the terminal

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of the reopened round, under Q122, Q125 and Q126, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-012-context -->
### Context

Q122 turns capture on by default with `--no-mouse` to turn it off and asks whether `--mouse` stays accepted or is refused. Row 1 also asks help to name the selection modifier per terminal, verified against each terminal's docs.

### Constraints

- No network in this round.
- A script that passes `--mouse` must not break.
<!-- /ANCHOR:adr-012-context -->

---

<!-- ANCHOR:adr-012-decision -->
### Decision

**We chose**: `--mouse` is accepted and changes nothing, in the binary and in `bots ui`, so no script breaks and no message is needed. `TERM=dumb`, a piped stdout and a stdin that is not a terminal turn capture off. Help names `Fn-drag` for `TERM_PROGRAM=Apple_Terminal`, `Option-drag` for `iTerm.app` and `Shift-drag` elsewhere. The three match Claude Code's fullscreen guide (https://code.claude.com/docs/en/fullscreen, read 2026-12-04 and cited in Q128): `Fn` for Terminal.app, `Option` for iTerm2, `Shift` for VS Code, Cursor and most other terminals. Question #33 is closed by Q128.
<!-- /ANCHOR:adr-012-decision -->

---

<!-- ANCHOR:adr-012-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Accept --mouse as a no-op (chosen)** | nothing breaks | a flag that does nothing | 8/10 |
| Refuse --mouse with a message | clear | breaks every script that passes it | 4/10 |

**Why this one**: the operator's ask was the default, not removing a working flag.
<!-- /ANCHOR:adr-012-alternatives -->

---

<!-- ANCHOR:adr-012-consequences -->
### Consequences

**What improves**: clicks work without a flag.

**What it costs**: the terminal's own selection needs the modifier while the screen runs.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A modifier is wrong for one terminal | M | question #33; the guides name the per-terminal key |
<!-- /ANCHOR:adr-012-consequences -->

---

<!-- ANCHOR:adr-012-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | a ruling or a review finding names the row |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | the red-first tests named in the commit hold it |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-012-five-checks -->

---

<!-- ANCHOR:adr-012-impl -->
### Implementation

**What changes**: `src/lib.rs`, `src/main.rs`, `src/keys.rs`, `.skilled/bin/bots.cjs`, the guides and the key map.

**How to roll back**: default `mouse` to false and drop `--no-mouse`.
<!-- /ANCHOR:adr-012-impl -->
<!-- /ANCHOR:adr-012 -->

<!-- ANCHOR:adr-013 -->
## ADR-013: A footer hint runs its key, a multi-key hint runs nothing, and typing shows one line

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of the reopened round, under Q122, Q125 and Q126, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-013-context -->
### Context

Row 2 makes each drawn key hint a click target that runs that key in the current context. Some hints name several keys (`↑↓ select`, `Alt+1..4 tabs`). Plan row 8 (Q125) shortens the typing footer to `Enter send · Ctrl+J new line · Esc leave · ? every key`, with `?` opening help on an empty draft and typing on a non-empty one. Row 3 asks for a close target on help, which draws none of its own.

### Constraints

- A click must take the key's path, never a shortcut past a guard or a confirm line.
<!-- /ANCHOR:adr-013-context -->

---

<!-- ANCHOR:adr-013-decision -->
### Decision

**We chose**: a click on a hint is turned into that hint's key and fed through `update`, so every context, guard and confirm line the key meets applies. A hint whose bound rows run different actions runs nothing, since a click cannot say which key it means; a hint whose keys run one action (`d/Esc close`) runs it. `? every key` is drawn only while the draft is empty, because with text typed `?` is a letter. Help closes from its footer hint `Esc/? close`, which is its close target. The held composer drops `Enter type` (Q126).
<!-- /ANCHOR:adr-013-decision -->

---

<!-- ANCHOR:adr-013-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Feed the key itself (chosen)** | one behaviour for key and click | none found | 9/10 |
| Map hints to actions directly | no key round trip | a second path that could skip a guard | 3/10 |
| Pick the first key of a multi-key hint | every hint clicks | `↑↓` would always move up | 2/10 |

**Why this one**: the key stays the one truth of what a control does.
<!-- /ANCHOR:adr-013-alternatives -->

---

<!-- ANCHOR:adr-013-consequences -->
### Consequences

**What improves**: every footer hint is a control.

**What it costs**: multi-key hints are not clickable.

| Risk | Impact | Mitigation |
|------|--------|------------|
| An operator clicks `↑↓ select` and nothing happens | L | the wheel and a row click cover it |
<!-- /ANCHOR:adr-013-consequences -->

---

<!-- ANCHOR:adr-013-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | a ruling or a review finding names the row |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | the red-first tests named in the commit hold it |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-013-five-checks -->

---

<!-- ANCHOR:adr-013-impl -->
### Implementation

**What changes**: `src/components/footer_keys.rs`, `src/keys.rs`, `src/state.rs`, mockups, tests and golden frames.

**How to roll back**: drop the footer branch in `on_click` and restore the typing rows' lines.
<!-- /ANCHOR:adr-013-impl -->
<!-- /ANCHOR:adr-013 -->

<!-- ANCHOR:adr-014 -->
## ADR-014: Panel rows take a click through the key path

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of the reopened round, under Q122, Q125 and Q126, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-014-context -->
### Context

Row 3 asks for clicks on command menu entries (through their confirm line), theme list rows, the bot picker and, from plan row 7, the transcript's markers. The theme list, menu and ask stay exclusive.

### Constraints

- A click never skips a confirmation.
<!-- /ANCHOR:adr-014-context -->

---

<!-- ANCHOR:adr-014-decision -->
### Decision

**We chose**: a menu entry click selects the entry, arms it and runs `Enter`, so an entry with a confirm line stops there; while the confirm line is drawn an entry click does nothing, as the arrows do. A theme row click walks there with the arrows, so each theme previews as it would, and keeps it with `Enter`. A picker row click highlights the row and runs `Enter`. A marker click jumps to its end. The head, the title, the note and the body around an exclusive panel take nothing.
<!-- /ANCHOR:adr-014-decision -->

---

<!-- ANCHOR:adr-014-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Select, then the key (chosen)** | the key's own guards apply | none found | 9/10 |
| Run the entry's action directly | shorter | skips the confirm step | 1/10 |

**Why this one**: it keeps one behaviour per control.
<!-- /ANCHOR:adr-014-alternatives -->

---

<!-- ANCHOR:adr-014-consequences -->
### Consequences

**What improves**: menus, themes, the picker and the markers answer clicks.

**What it costs**: none beyond the code.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A confirm line is clicked through | L | an entry click waits while the line is drawn |
<!-- /ANCHOR:adr-014-consequences -->

---

<!-- ANCHOR:adr-014-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | a ruling or a review finding names the row |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | the red-first tests named in the commit hold it |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-014-five-checks -->

---

<!-- ANCHOR:adr-014-impl -->
### Implementation

**What changes**: `src/layout/palette.rs`, `src/screens/chat.rs`, `src/components/picker_row.rs`, `src/state.rs`, tests.

**How to roll back**: drop `click_panel` and `click_chat`.
<!-- /ANCHOR:adr-014-impl -->
<!-- /ANCHOR:adr-014 -->

<!-- ANCHOR:adr-015 -->
## ADR-015: Rows 4 to 7 are held at the context limit, and the start-on-Chat patch is kept aside

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Superseded by ADR-016 |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of the reopened round, under Q122, Q125 and Q126, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-015-context -->
### Context

Row 6 (start on Chat) was built and its unit test passes, but thirteen pseudo-terminal tests start their own screens and expect the Activity tab; four launchers need a step to Activity, and three chat cases need new flows. The round ran out of context before that was done. Row 6 also found two costs: bare `1` to `4` on an empty draft switch tabs, so a message cannot start with those digits, and Alt+1..4 had to be bound while typing; and the bot last chatted with is not in any payload the screen reads.

### Constraints

- Commit only what is verified.
<!-- /ANCHOR:adr-015-context -->

---

<!-- ANCHOR:adr-015-decision -->
### Decision

**We chose**: hold rows 4, 5, 6 and 7 and the welcome-block part of the surroundings test, keep the row 6 work as the patch `row6-start-on-chat-wip.patch` in the build state folder, and ask the operator about the digit cost (question #34). AC-015 to AC-021 stay Unmet.
<!-- /ANCHOR:adr-015-decision -->

---

<!-- ANCHOR:adr-015-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Hold and keep the patch (chosen)** | nothing unverified lands | the unit stays open | 8/10 |
| Land row 6 with the pty tests red | the start lands | a red gate | 1/10 |

**Why this one**: a red gate is not a completion.
<!-- /ANCHOR:adr-015-alternatives -->

---

<!-- ANCHOR:adr-015-consequences -->
### Consequences

**What improves**: rows 0 to 3 land verified.

**What it costs**: the operator's start-up ask waits for the next round.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The patch drifts from the head | L | it is small and names its files |
<!-- /ANCHOR:adr-015-consequences -->

---

<!-- ANCHOR:adr-015-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | a ruling or a review finding names the row |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | the red-first tests named in the commit hold it |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-015-five-checks -->

---

<!-- ANCHOR:adr-015-impl -->
### Implementation

**What changes**: none in this round.

**How to roll back**: not applicable.
<!-- /ANCHOR:adr-015-impl -->
<!-- /ANCHOR:adr-015 -->

<!-- ANCHOR:adr-016 -->
## ADR-016: The screen starts on Chat with every typed key as text, on the bot last chatted with

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of round 2A, under Q123 and Q128, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-016-context -->
### Context

Row 6 was held as a patch (ADR-015) because thirteen pseudo-terminal flows expected Activity at start, bare `1` to `4` on an empty draft switched tabs, and no payload named the bot last chatted with. Q128 ruled every typed character text, tabs by `Alt+1` to `Alt+4`, a tab click or `Esc` then the digit, and a runtime record of the last bot per repository.

### Constraints

- No new state mode or shared path (D4).
- Key behaviour stays the one truth for clicks.
<!-- /ANCHOR:adr-016-context -->

---

<!-- ANCHOR:adr-016-decision -->
### Decision

**We chose**: drop the patch's empty-draft digit rows and keep its `Alt+1` to `Alt+4` rows in `chat` typing; read `Esc` then the digit as the bytes a terminal sends for `Alt` plus the digit, which crossterm parses as one key, so no separate two-key sequence is bound; the runtime writes `last-chat.json` in the identity's owner-only folder when a chat send is queued, naming the conversation's bot (the one the screen opens), and `bots status --json` carries it as `checkout.lastBot` only while the checkout defines it; the crate picks that bot, else the only one, else the first in the picker's order. The pty flows that read the lists wait for the start composer and press `Alt+1`; the three chat flows open the picker with `Esc` then `b` in two separate writes. The fixture shim prints the canned conversation under `archive`'s id, the bot the fixture's start picks. This closes ADR-015 and questions #33 and #34.
<!-- /ANCHOR:adr-016-decision -->

---

<!-- ANCHOR:adr-016-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Alt digits, digits as text, runtime record (chosen)** | a message may start with any digit; the start lands on the operator's bot | one more state file | 9/10 |
| Digits switch tabs on an empty draft (the patch) | one key fewer | a message cannot start with `1` to `4`; Q128 refused it | 2/10 |
| Record the addressed bot instead of the conversation's | follows `@bot` routing | the screen would open a conversation other than the one the operator was in | 5/10 |

**Why this one**: it is Q128 as ruled, and the record names the conversation the screen reopens.
<!-- /ANCHOR:adr-016-alternatives -->

---

<!-- ANCHOR:adr-016-consequences -->
### Consequences

**What improves**: typing and Enter talk to a bot at once, and a digit is never swallowed.

**What it costs**: a two-key `Esc`, pause, digit is not a tab switch; only the terminal's own Alt encoding is.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A terminal without Option as Meta sends no Alt digit | M | a tab click and `[` `]` `Tab` from the main screen still switch |
| The record write fails | L | the send succeeds and stderr says the record was not written |
<!-- /ANCHOR:adr-016-consequences -->

---

<!-- ANCHOR:adr-016-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q123 and Q128 name the start |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | `tx_26_the_screen_starts_on_chat_with_the_composer_focused`, the status and chat vitests and the 18 pty flows |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-016-five-checks -->

---

<!-- ANCHOR:adr-016-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/keys.rs`, `src/model.rs`, `src/app.rs`, the runtime's `conversation.ts`, `status.ts` and `bots.cjs`, tests, the key map, the guide and the crate README.

**How to roll back**: revert the two row 6 commits; the screen then opens on Activity again.
<!-- /ANCHOR:adr-016-impl -->
<!-- /ANCHOR:adr-016 -->

<!-- ANCHOR:adr-017 -->
## ADR-017: The welcome block is centred text with one form per empty state and Q128's keys

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of round 2A, under Q123, Q125 and Q128, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-017-context -->
### Context

Row 7 asks for a centred block while the transcript is empty, with key lines `1 2 3  Activity Inbox Routines` and `/  command menu`; plan row 4 makes it plain text with a form for no bot, loading and refused, always above the composer, and the empty composer's placeholder `Message <bot>`. Q128 later made every typed key text while the composer is focused, so a bare digit and a bare `/` no longer act from the screen's start state.

### Constraints

- Key lines name keys that work from the focused composer the screen starts in.
- No fill and no border (P5, Q116, Q125).
<!-- /ANCHOR:adr-017-context -->

---

<!-- ANCHOR:adr-017-decision -->
### Decision

**We chose**: the tab line reads `Alt+1 2 3  Activity Inbox Routines` and each tab word is its own click target; the menu line reads `Esc /  command menu` and its click opens the menu; `?  every key` opens help (a `?` on an empty draft does too); the send line and the click line focus the composer on a click, and a focused composer stays as it is. The refused form drops the send line, and the no-bot forms have no composer to sit above, because there is no bot to send to: they say `No bots in this repository yet.` with `/bots:create`, or `No bot chosen.` with `b`. The block folds to `? help` below three rows or where its key column does not fit. The typing placeholder is `Message <bot>`; at rest it stays `Enter to type`, the key that focuses it. Colours and the separator come from the sheet.
<!-- /ANCHOR:adr-017-decision -->

---

<!-- ANCHOR:adr-017-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keys as they work from the focused composer (chosen)** | every line is true where the screen starts | the lines differ from the mockup's `1 2 3` and `/` | 8/10 |
| The mockup's `1 2 3` and `/` as drawn | matches the picture | both are text under Q128, so the lines would lie | 2/10 |
| Add `/` on an empty draft as the menu key | a shorter line | a message may start with `/`, which the CLI's chat reads as a command | 4/10 |

**Why this one**: a key line that does not work where it is read is worse than a longer label.
<!-- /ANCHOR:adr-017-alternatives -->

---

<!-- ANCHOR:adr-017-consequences -->
### Consequences

**What improves**: a first-time operator sees the bot, its last run and how to move, and can click every line.

**What it costs**: two labels are longer than the approved mockup.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A terminal without Option as Meta cannot send Alt digits | M | the tab words take a click and `[` `]` `Tab` still switch from the main screen |
<!-- /ANCHOR:adr-017-consequences -->

---

<!-- ANCHOR:adr-017-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q123 row 7 and plan row 4 name the block |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | `tx_26_the_welcome_block_draws_each_form` and `tx_26_a_click_on_a_welcome_key_line_runs_its_key` at 80, 100, 120 and 140 columns and 92x12, and the gallery's five welcome states |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-017-five-checks -->

---

<!-- ANCHOR:adr-017-impl -->
### Implementation

**What changes**: `src/components/welcome.rs`, `src/screens/chat.rs`, `src/components/composer.rs`, `src/state.rs`, tests, frames and the guide.

**How to roll back**: revert the row 7 commit; the pane then draws its one-line empty notes again.
<!-- /ANCHOR:adr-017-impl -->
<!-- /ANCHOR:adr-017 -->

<!-- ANCHOR:adr-018 -->
## ADR-018: Chat failures take a notice row with their key, and a composer click focuses before it places

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of round 2A, under Q122 and Q125, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-018-context -->
### Context

Row 5 asks that a composer click focus it and place the caret at the clicked cell, that the docked fields panel's controls act as their keys, and that a queued line be editable by click once 020.007's queue exists. Plan row 5 moves chat failures to a notice row above the composer's top rule with the key that acts on it, the status row keeping screen-wide notices and folding the notice in at 92x12.

### Constraints

- A click runs exactly the key's path.
- The composer is never covered (Q125).
<!-- /ANCHOR:adr-018-context -->

---

<!-- ANCHOR:adr-018-decision -->
### Decision

**We chose**: the notice row holds a chat send's line (a refused send, or the hidden-character removal notice, which has no mark and no key) and a failed transcript read, drawn only while the composer is framed; the key is `Enter send again` (at rest `Enter type`) for a refused send and `r retry` (`Esc r retry` while typing, since `r` is text there) for a read, and a click on the label runs that key's action. A composer click at rest focuses it and keeps the caret, because the resting composer does not draw the draft; in a focused composer it puts the caret on the clicked cell through `draft_index_at`, so wide characters and wrapped rows map the way the arrows walk them. The fields panel draws no control of its own, so its keys are the footer's, which row 2 already made click targets; a test pins the close hint. 020.007's queue does not exist in this crate yet, so the queued-line click is left as this note for that unit.
<!-- /ANCHOR:adr-018-decision -->

---

<!-- ANCHOR:adr-018-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Notice row with the key's label, click at rest focuses only (chosen)** | one place per failure, no stray caret | the removal notice moves off the status row | 8/10 |
| Place the caret on a click at rest too | one click | the caret lands on a cell the operator did not see | 3/10 |
| Keep chat failures on the status row | no layout change | plan row 5 asks otherwise | 1/10 |

**Why this one**: each choice keeps a click equal to the key it names and says each failure once.
<!-- /ANCHOR:adr-018-alternatives -->

---

<!-- ANCHOR:adr-018-consequences -->
### Consequences

**What improves**: a chat failure sits next to the line it affects, with the way out beside it.

**What it costs**: one transcript row while a chat failure stands.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A long failure line is clipped | L | the key label is kept whole and the line ellipsed |
<!-- /ANCHOR:adr-018-consequences -->

---

<!-- ANCHOR:adr-018-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | row 5 and plan row 5 name them |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | `tx_26_a_chat_failure_draws_on_the_notice_row`, `tx_26_a_composer_click_places_the_caret` and `tx_26_the_fields_panel_closes_from_its_footer_hint` at 80 to 140 columns, and 92x12 for the fold |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-018-five-checks -->

---

<!-- ANCHOR:adr-018-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/screens/chat.rs`, `src/components/status_line.rs`, `src/components/composer.rs`, tests, frames and the guide.

**How to roll back**: revert the row 5 commit.
<!-- /ANCHOR:adr-018-impl -->
<!-- /ANCHOR:adr-018 -->

<!-- ANCHOR:adr-019 -->
## ADR-019: An ask's choice takes a click as the arrows and Enter take it

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of round 2A, under Q122, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-019-context -->
### Context

Row 4 makes approve, deny and answer on a needs-you ask click targets that take the key's path, confirm step included. The panel lists its choices as numbered rows (approve once, the grant, deny, type an answer, or the item's own options), and `Enter` on the cursor row runs the same code a digit does.

### Constraints

- A click never skips a confirmation.
<!-- /ANCHOR:adr-019-context -->

---

<!-- ANCHOR:adr-019-decision -->
### Decision

**We chose**: a click on a list row of the open panel moves the cursor to that row and runs `Enter`'s action (`PickRow`), so a plain choice answers as its digit does, the grant row opens its confirm line and writes nothing, a row out of view pages toward it, and the type row starts the typed answer. While the confirm line is open a row click does nothing, so only `Enter` or the footer's `Enter confirm` accepts it. The question, the panel's own rule and the list under the panel pick nothing.
<!-- /ANCHOR:adr-019-decision -->

---

<!-- ANCHOR:adr-019-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Cursor then `Enter` (chosen)** | one path for every row, a row past nine included | none found | 9/10 |
| Send the digit | the digit's own words | no digit reaches a tenth row | 6/10 |

**Why this one**: `Enter` on the cursor row is the key path that holds for every row and keeps the confirm line.
<!-- /ANCHOR:adr-019-alternatives -->

---

<!-- ANCHOR:adr-019-consequences -->
### Consequences

**What improves**: an ask is answered by click as by key.

**What it costs**: none beyond the hit test.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The hit test drifts from the drawn window | M | `list_row_at` reads the same layout, rule and marker the panel draws, and the test runs at 80 to 140 columns |
<!-- /ANCHOR:adr-019-consequences -->

---

<!-- ANCHOR:adr-019-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | row 4 names it |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | `tx_26_a_click_on_an_ask_choice_takes_the_key_path` at 80, 100, 120 and 140 columns |
| 4 | **Fits Goal?** | PASS | it keeps the key's behaviour as the one truth |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-019-five-checks -->

---

<!-- ANCHOR:adr-019-impl -->
### Implementation

**What changes**: `src/layout/overlay.rs`, `src/state.rs`, tests and the guide.

**How to roll back**: revert the row 4 commit.
<!-- /ANCHOR:adr-019-impl -->
<!-- /ANCHOR:adr-019 -->


<!-- ANCHOR:adr-020 -->
## ADR-020: Claude Code's in-app selection set, read from the drawn frame

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit build agent of round 2B, under Q129, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-020-context -->
### Context

Q129 adds the selection set Claude Code's fullscreen docs describe: drag, double-click and triple-click selection, copy on release with a toast, `Ctrl+Shift+C`, a `Jump to bottom` button and Cmd-click on links. The docs leave several details open, and the crate takes no new dependency.

### Constraints

- No new crate dependency: the clipboard goes through a child process or OSC 52.
- `cli.rs` stays the one module that starts a process, and the loop thread starts none.
- No test touches the real clipboard or opens a browser.
<!-- /ANCHOR:adr-020-context -->

---

<!-- ANCHOR:adr-020-decision -->
### Decision

**We chose** these readings where the docs say nothing:

1. **What a selection is.** A run of screen cells in reading order, as a terminal's own selection is, held inside the body rectangle where the press began, so the tab bar, the status row and the footer never join it. Its text is read from the frame the screen draws, each row's trailing blanks dropped. In the transcript a copy undoes the wrap, as Claude Code's own selection does: a wrapped row joins the row above with the space the wrap dropped or with nothing where it cut a word, and the turn's mark and facts lines stay out (amended by ADR-021). A wheel step, a resize, a tab change or a read that changes the text under it clears it, since the cells it holds no longer show the same text.
2. **Words.** A double-click takes the run of cells that are not blank, a bracket, a quote or a frame line, so a file path and a URL come whole, and drops the punctuation that ends a sentence. Two presses on one cell within 500 ms count as a double-click and a third as a triple-click, counted in the app loop so the reducer stays clock-free.
3. **Copy paths.** Over SSH (`SSH_CONNECTION` set) only OSC 52, since a local tool would copy on the remote host. Otherwise `pbcopy` on macOS, and on Linux `wl-copy` under Wayland, then `xclip`, then `xsel`, the first that works. Inside tmux the tmux paste buffer as well, loaded with `-w`, and no OSC 52 there (amended by ADR-021). The toast names every path that took the copy, OSC 52 as sent, or `Copy failed:` and each reason, for three seconds on the status row.
4. **`Ctrl+Shift+C`.** Taken only when the terminal reports Shift with Ctrl, since a capital C alone is what some terminals send for a plain `Ctrl+C`. With nothing selected it does nothing, so it never falls through to the exit key.
5. **Jump to bottom.** The newer-messages marker above the input becomes the button and stands whenever the window is scrolled, also when only the newest message's own lines are hidden. `End` jumps with the composer at rest, and while typing `End` first ends the line and jumps from the draft's end.
6. **Links.** Ctrl or Super on a left press opens the link on every platform, because a terminal reports Cmd as Super where it reports it at all; help names Cmd-click on macOS and Ctrl-click elsewhere, as the docs do. Only `http` and `https` open, the link passed as one argument, never through a shell. A failed open leaves a toast.
7. **Help.** The native-selection label of round 2A reads `<key>-drag native select`, so it reads apart from the in-app drag, and its description names `--no-mouse`.
<!-- /ANCHOR:adr-020-decision -->

---

<!-- ANCHOR:adr-020-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Cells of the drawn frame (chosen)** | copies what is seen, one rule for every panel | a wrapped transcript line had to be joined back from its rows (amended by ADR-021: a copy joins the wrapped rows into the message text) | 8/10 |
| Selection over the transcript's model text | unwrapped text | a second hit-test per panel, the detail panels not covered | 6/10 |
| A clipboard crate | fewer process calls | a new dependency, which the round forbids | 2/10 |

**Why this one**: it covers every panel with one rule and needs no dependency.
<!-- /ANCHOR:adr-020-alternatives -->

---

<!-- ANCHOR:adr-020-consequences -->
### Consequences

**What improves**: text in the screen can be selected, copied and opened without leaving capture, as in Claude Code.

**What it costs**: a copy re-renders the frame once. A wrapped reply copies as the message text with its wrapped rows joined, as amended by ADR-021; rows off the transcript copy as drawn.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A terminal sends no drag reports | M | the native-selection key and `--no-mouse` stay in help and the guides |
| Ctrl-click on macOS is taken by the terminal | L | Super is taken too, and the docs' Cmd-click is what help names there |
<!-- /ANCHOR:adr-020-consequences -->

---

<!-- ANCHOR:adr-020-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q129 names the set |
| 2 | **Beyond Local Maxima?** | PASS | the options above were weighed |
| 3 | **Sufficient?** | PASS | the `tx_26_` tests of AC-023 to AC-027 |
| 4 | **Fits Goal?** | PASS | it follows the reference the operator chose |
| 5 | **Open Horizons?** | PASS | the operator can reverse any reading |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-020-five-checks -->

---

<!-- ANCHOR:adr-020-impl -->
### Implementation

**What changes**: `src/selection.rs`, `src/clipboard.rs`, `src/components/selection_mark.rs`, `src/state.rs`, `src/app.rs`, `src/event.rs`, `src/keys.rs`, `src/cli.rs`, the sheet, tests and the guides.

**How to roll back**: revert the five round 2B row commits.
<!-- /ANCHOR:adr-020-impl -->
<!-- /ANCHOR:adr-020 -->


<!-- ANCHOR:adr-021 -->
## ADR-021: The Z2 round 3 fixes: wrap joins, tmux `-w` and keys before the first read

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.006 build agent fixing row 0 (Q110, Q127), unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-021-context -->
### Context

The Opus medium review of the reopened rounds (`review-020-004-reopened-z2-r1.md`, REVISE 0/1/6) found that a wrapped link opened cut off, that a drag copied the row breaks of wrapped text, that a read could move text under a held selection, that wide text broke a double-click, that the tmux path claimed an OSC 52 tmux drops, and that keys typed before the first status read were lost. Each fix needed a reading the review left open.
<!-- /ANCHOR:adr-021-context -->

---

<!-- ANCHOR:adr-021-decision -->
### Decision

**We chose**:

1. **Wrap joins.** Every wrapped transcript line records how it joins the line above it: a new line, a dropped space or a cut word, from the reply's markdown wrap and the operator's own wrap alike. The chat screen maps each drawn row to its join and to the column its text starts on. A link lookup carries a run across rows joined by a cut word, and a copy joins a dropped space back as one space and a cut word with nothing, without the continuation indent, leaving out the turn's mark, facts lines and scroll markers. Rows off the transcript still copy as drawn. This replaces ADR-020's "copies with its row breaks", since Q129's reference is Claude Code, which copies the message text.
2. **A read under a selection.** The selected text is read before and after every read. A changed text clears the selection and the press, and an unchanged one keeps it, so a quiet refresh does not drop a drag.
3. **tmux.** Inside tmux the buffer is loaded with `tmux load-buffer -w -` and the screen writes no OSC 52. Over SSH the tmux path is named `tmux (set-clipboard on or external)`. A tmux that refuses `-w` is retried without it and named `the tmux buffer`. OSC 52 is worded as sent. Inferred from the tmux manual, not run, since no remote tmux was at hand: `-w` sends the buffer to the client's clipboard with the terminal's clipboard sequence where `set-clipboard` is `on` or `external`, `off` stops it, and `external`, the default, ignores an OSC 52 a program writes. Confirm by copying inside tmux on a remote host with default options.
4. **Keys before the first read.** While the start-up read is pending, on Chat with no panel open, a typed character waits in the draft and Backspace takes one back; the read keeps the draft when it focuses the composer. On an empty draft `?` and `/` still open help and the menu, as `?` does in a focused composer, so the first key reaches them and the existing start-up tests keep their meaning.
<!-- /ANCHOR:adr-021-decision -->

---

<!-- ANCHOR:adr-021-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **A join per wrapped line (chosen)** | one map serves the link and the copy, read from the text that was wrapped | a field on two line types | 8/10 |
| Join a link's next row when it touches the right edge | no new field | guesses the wrap column, and leaves the drag copy broken | 5/10 |
| Record in the guides that a wrap copies with its breaks | no code | departs from the reference the operator chose | 3/10 |

**Why this one**: it fixes the P1 and the copy finding at their source, the wrap.
<!-- /ANCHOR:adr-021-alternatives -->

---

<!-- ANCHOR:adr-021-consequences -->
### Consequences

**What improves**: a wrapped link opens whole and pastes whole, a copy never holds text the operator did not select, wide text selects by word, the tmux toast names only what can work, and no first keystroke is lost.

**What it costs**: a read during a held selection renders the frame twice.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A tmux setting other than the defaults read from the manual | L | the toast names the setting the path relies on |
| `?` or `/` typed first at start-up opens a panel rather than text | L | as in the focused composer; any later `?` or `/` is text |
<!-- /ANCHOR:adr-021-consequences -->

---

<!-- ANCHOR:adr-021-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the review's seven findings |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | a red-first test per finding, or a mutation run for P2-2 |
| 4 | **Fits Goal?** | PASS | Q129's reference copies message text |
| 5 | **Open Horizons?** | PASS | each reading is a small revert |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-021-five-checks -->

---

<!-- ANCHOR:adr-021-impl -->
### Implementation

**What changes**: `src/text/markdown.rs`, `src/state.rs`, `src/screens/chat.rs`, `src/selection.rs`, `src/clipboard.rs`, tests and the guides.

**How to roll back**: revert `75622582fae` to `9d5ee7b4b0b`.
<!-- /ANCHOR:adr-021-impl -->
<!-- /ANCHOR:adr-021 -->
