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
