---
title: "Decision Record: Phase 5: rendering-and-theme"
description: "The readings the unit orchestrator took under the overnight order Q110 while building the rendering and theme rows: who wrote what, where the renderers live, the palette values, the --theme refusal, what Esc restores, the menu rows and --mono."
trigger_phrases:
  - "rendering and theme decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme"
    last_updated_at: "2026-12-04T10:00:00Z"
    last_updated_by: "020-005-build"
    recent_action: "Seven readings recorded under Q110"
    next_safe_action: "The operator confirms or reverses each reading"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-005-dr"
      parent_session_id: null
    completion_pct: 80
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 5: rendering-and-theme

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: Workers wrote the two pure renderers and the guides, and the orchestrator wrote the shared files

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-001-context -->
### Context

D4 names Vibe `deepseek-flash` workers, at most 4. The task file replaces that with `pi-worker.sh` first, then `pi-glm-worker.sh` or `devin-swe-worker.sh` as retries and `codex-worker.sh` for a hard row, never `vibe-worker.sh`, at most 6 live under a load cap of 9. Every row also touches `state.rs`, `keys.rs` and `sheet.rs`, which only one writer may hold at a time.

### Constraints

- The two renderers are new files with no shared writer.
- The shared files carry every row and must stay serial.
- Each row needs a red run, a golden rewrite and a locked suite before its commit.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: two cli-pi workers (DeepSeek V4.1 Flash, max) wrote `src/text/markdown.rs` and `src/text/highlight.rs` in parallel, and three more wrote the README, `terminal-screen.md` and `USER-GUIDE.md`. The orchestrator wrote row 0, each row's integration in the shared files and its tests, ran every red run and gate, and fixed one worker defect by hand: the markdown wrap hung a list item's continuation lines after wrapping at the full width, so they drew past the pane, and the worker's own test had pinned the overflow. That fix was not complete: an item whose first word filled its row still carried one cell too many onto the hung row, so the pane clipped a character. The Z2 review found it (P1-1) and the fix round made the width check a loop that reads the row again after each carry.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Workers on the new files, orchestrator on the shared ones (chosen)** | parallel where files are disjoint, serial where they are shared | fewer worker runs than the cap allows | 8/10 |
| Workers on every row | D4's intent | five briefs per row on shared files, each verified anyway | 5/10 |
| Vibe as D4 names | D4 to the letter | barred by the task file | 1/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What it costs**: the integration rows carry no worker run to cite.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**: no file. The handoff names each row's executor.

**How to roll back**: re-run any row on a worker, and the tests decide.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: The renderers sit in `src/text/` and `src/components/`, and the row files are re-anchored

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-002-context -->
### Context

D8 and the Files table name `src/view/mod.rs`, `view/markdown.rs`, `view/highlight.rs`, `view/panes.rs`, `view/overlay.rs` and `theme.rs`. 020.010 cut 1 removed `src/view/` and `theme.rs`, and its design section 14.2 maps TX-04 to `components/markdown.rs` and `components/turn.rs`, TX-17 to `style/sheet.rs`, `style/look.rs` and a new `components/theme_list.rs`, and TX-19 to `components/highlight.rs`. The transcript counts each turn's lines in `state.rs`, which the scroll reads, so the count must come from what draws.

### Constraints

- `text/` may not name ratatui, so a parser there can be read by `state.rs` without reaching the frame.
- `tests/architecture.rs` keeps every colour in the sheet.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: each renderer is split in two. The pure parser and wrap are `src/text/markdown.rs` and `src/text/highlight.rs`, and the roles are picked in `src/components/markdown.rs` and `src/components/highlight.rs`. `state::chat_turn_lines` builds a reply's lines from the parser, so the scroll counts what draws. The theme list is `src/components/theme_list.rs`, docked by `layout/palette.rs`, and the palettes are `DARK` and `LIGHT` in `src/style/sheet.rs` with `ThemeName` in `src/style/look.rs`. Beyond the Files list the rows also change `src/app.rs`, `src/screens/mod.rs`, `src/layout/palette.rs`, `src/style/mod.rs`, `tests/gallery.rs` with `tests/gallery/chat.rs` and `tests/gallery/panels.rs`, `tests/render_keys.rs`, `tests/golden/` and the runtime's `tests/cli-ui.vitest.ts`, because the gallery names every component and sheet key, the key tests count rows and the menu, and the verb's pass-through is new behaviour.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Parser in `text/`, roles in `components/` (chosen)** | the scroll counts what draws and no colour leaves the sheet | two files per renderer | 8/10 |
| Everything in `components/` | the 14.2 path to the letter | `state.rs` would reach a drawing module to count lines | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What it costs**: CHK-010 and CHK-028 name a narrower file set than the build touched.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**: the files above, one row per commit.

**How to roll back**: revert the row's commit.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: The light and dark quiet inks keep a grey at the 256-colour and RGB tiers

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-003-context -->
### Context

PD-5 sets `dark`'s `dim` and `stopped` to `Color::Gray` and `light`'s to `Color::Black`. It was written before 020.009 gave each ink three tiers and set the system `dim` to 244 and `#808080`. Black at every tier would draw quiet text the same as ordinary text on a light terminal, and Q082 asks `light` to vary its roles readably.

### Constraints

- No cell of `light` may draw in DarkGray.
- Every theme keeps each glyph and label meaning.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: at the 16-colour tier the inks are PD-5's words, `Gray` for `dark` and `Black` for `light`. At 256 colours and RGB `dark` takes 248 and `#a8a8a8` and `light` takes 241 and `#636363`, the light mark grey of the visual spec. `light` also follows PD-5 and Q082: accent and working blue, stale magenta, needs-you kept orange, no quiet state blue, and the band pair 234, 241 and 253. Question #29 asks the operator to confirm.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **PD-5 words at 16 colours, greys above (chosen)** | quiet text stays quieter than text on both backgrounds | reads PD-5 by intent at the richer tiers | 8/10 |
| PD-5 words at every tier | PD-5 to the letter | light's quiet text draws as plain black | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What it costs**: the richer tiers differ from PD-5's words until the operator rules on #29.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**: `DARK` and `LIGHT` in `src/style/sheet.rs`.

**How to roll back**: change the two `tiers(...)` lines per theme and rewrite no golden, since no golden frame draws a named theme.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: An unknown `--theme` value is refused as a usage error

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-004-context -->
### Context

The spec's open question says what the screen does with a `--theme` value outside the four is not decided, and that the row's task records the answer before the flag lands.

### Constraints

- A typo must not open a screen in a theme the operator did not ask for.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: `bots-ui --theme pink` exits 2 with `unknown theme: pink (system, dark, light or mono)` and the usage line, and `bots ui --theme pink` exits 2 with `--theme takes system, dark, light, mono` before it starts the binary.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Refuse with exit 2 (chosen)** | the same class as every other bad flag | none found | 9/10 |
| Fall back to `system` with a warning | the screen still opens | a typo hides behind a working screen | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What it costs**: none beyond a refused start.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**: `parse_args` in `src/lib.rs` and `parseArgs` in `.skilled/bin/bots.cjs`.

**How to roll back**: drop the refusal and fall back to `system`.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: `Esc` puts back the theme the list opened on

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-005-context -->
### Context

The key map says `Esc` restores "the theme the screen opened with". On the first open that is the launch theme. After `Enter` keeps a theme, a later `Esc` could mean either the launch theme or the kept one.

### Constraints

- `Esc` must undo only the preview it closes.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: `Esc` restores the theme in force when the list opened, which is the launch theme until `Enter` keeps another. `tx_17_alt_t_previews_each_theme_and_esc_restores` holds both cases. Question #30 asks the operator to confirm.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The theme the list opened on (chosen)** | `Esc` undoes only the preview | differs from a literal reading after a kept theme | 8/10 |
| The launch theme always | the literal words | `Esc` after a kept theme throws the kept theme away | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What it costs**: one reading of the key map's words is taken before the operator rules.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**: `Action::ThemeRestore` in `src/state.rs`.

**How to roll back**: store the launch theme instead of `state.theme` in `ThemeList::opened_with`.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: `Alt+T` and `Alt+H` are listed in the command menu as well as in help

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-006-context -->
### Context

The key map gives both labels as help only. The command menu lists every binding of the stack it opens over, which is approved behaviour from an earlier unit, and it already lists the help-only `Ctrl+L redraw` and `Ctrl+Z suspend`.

### Constraints

- The footer must not gain either label.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: both rows are `FooterLine::Help`, so no footer line draws them, and the menu lists `Alt+T theme` on every `main` tab and `Alt+H highlight` on the Chat tab. Running either from the menu runs its action. The routines menu, help and two palette sweeps were rewritten in the golden.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep the menu's rule (chosen)** | one rule for every binding, and a way to the theme list without Option as Meta | the menu grows by one row | 8/10 |
| Hide the two rows from the menu | the key map's words read narrowly | a special case in the menu's listing | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What it costs**: the routines menu now lists 14 commands.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**: none beyond the two key rows.

**How to roll back**: filter the two actions out of `palette_keys`.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: `--mono` also limits the theme list to Mono

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-007-context -->
### Context

PD-18 says `NO_COLOR`, `TERM=dumb` and a stdout that is not a terminal force Mono first and the theme list then shows Mono only. The binary folds all three into `mono` before the screen starts, together with `--mono`.

### Constraints

- A theme picked from the list must never put colour back on a screen that asked for none.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: `State::colour_off` is set from that one `mono`, so `--mono` limits the list the same way, and `Theme::draws_mono` keeps a forced mono over any named theme.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One flag for all four sources (chosen)** | one rule, the one the draw already reads | `--mono` is not named in PD-18 | 8/10 |
| Track the environment sources apart from `--mono` | PD-18 to the letter | a second flag through `Options` with no visible difference | 4/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What it costs**: none: `--mono` asks for no colour in its own words.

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
| 3 | **Sufficient?** | PASS | the row it touches builds and its tests pass |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the operator can reverse it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**: `App::new` in `src/app.rs` and `Theme::draws_mono` in `src/style/mod.rs`.

**How to roll back**: pass a separate flag for the three environment sources.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: The crate order is read from the dispatch while 020.004 holds two rows

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-008-context -->
### Context

PD-1 and T000 open this child when `004-navigation-and-help/acceptance-criteria.md` holds no `Unmet` row. At `241727126ba` it holds two: AC-006, the list row click that question #27 and Q118 send back to 020.004, and AC-011, the strict close that waits on it. The coordinator dispatched this unit on the 020.004 close that the integration head carries.

### Constraints

- Only one crate unit may write a shared file at a time.
- The held row click writes `state.rs` and the screens, which this child also writes.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: to build on the dispatch and record that PD-1's literal check does not pass. Every 020.002, 020.003 and 020.004 test passes at this child's head, so nothing they built regressed. The coordinator orders the 020.004 row click against this child's commits when it merges either.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Build on the dispatch (chosen)** | the unit the coordinator released moves | the held row click may meet this child's `state.rs` lines at merge | 7/10 |
| Wait for 020.004's last two rows | PD-1 to the letter | the dispatch names this unit now | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What it costs**: a possible merge overlap in `src/state.rs` with the 020.004 row click.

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
| 3 | **Sufficient?** | PASS | the full crate suite passes at this child's head |
| 4 | **Fits Goal?** | PASS | the goal's decisions stay as written |
| 5 | **Open Horizons?** | PASS | the coordinator orders the merges |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**: no file. The gate table in `implementation-summary.md` records the check.

**How to roll back**: hold this child's merge until 020.004 closes whole.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:adr-009 -->
## ADR-009: The composer stays inside its pane, and a short body's exclusive panels may cover it

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator in the fix round, under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-009-context -->
### Context

The fix round's plan row 6 asks for one test that draws the Chat composer with every neighbour it has today, at 80x24, 92x12, 46x36 and 141x40. Written, it found two things the row did not name. First, a docked panel that leaves the pane fewer rows than the framed composer needs made `pane_frame::paint` draw the composer's rules and prompt above the pane, over the top bar: the command menu at 80x24 did it on a loaded conversation before this round, and once plan row 1 drew the composer while loading, the golden frame "help: the keys on chat" at 80x24 recorded it too. Second, on a body under the composer's framed height, 92x12, the fields panel, the command menu and help take every row of the body, so the composer at rest is covered. The theme list leaves the composer its row.

### Constraints

- A row that draws over the top bar is a defect on any reading of the design.
- Changing how the three exclusive panels dock is layout work of other units, and the operator approved their docking.
<!-- /ANCHOR:adr-009-context -->

---

<!-- ANCHOR:adr-009-decision -->
### Decision

**We chose**: to fix the first in this round and pin the second. `paint` now draws the composer's rows alone, without its rules, when the pane cannot hold the rules, and never more rows than the pane holds, keeping the caret's row. The surroundings test asserts that nothing of the composer lands on the top bar or the rule under it at any size, that every neighbour keeps its order and the cursor stands on the prompt while typing, and that a docked panel stands under the composer wherever the composer still shows. Where an exclusive panel fills a short body the test reads only the top bar, and it requires the theme list never to hide the composer. Whether the fields panel, the menu and help should leave the composer a row on a short body is question #32.
<!-- /ANCHOR:adr-009-decision -->

---

<!-- ANCHOR:adr-009-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fix the overdraw, pin the short-body cover (chosen)** | removes a visible defect, keeps approved docking | the composer is still covered by three panels at 92x12 | 8/10 |
| Make every panel leave the composer a row | the composer always shows | changes the approved docking of three panels without a ruling | 5/10 |
| Pin both as they are | no product change beyond the rows | ships a frame that draws over the top bar | 2/10 |

**Why this one**: it fixes what is wrong on any reading and leaves the reading that needs a ruling to the operator.
<!-- /ANCHOR:adr-009-alternatives -->

---

<!-- ANCHOR:adr-009-consequences -->
### Consequences

**What improves**: no panel can push the composer onto the top bar. The golden frame "help: the keys on chat" at 80x24 draws its top bar again.

**What it costs**: at rest on a 7-row body the fields panel, the menu and help still cover the composer. The held composer still shows `Enter type` in the footer, although `Enter` does nothing there.

| Risk | Impact | Mitigation |
|------|--------|------------|
| An operator on a phone opens help and loses sight of the input | L | the panels are exclusive and close on `Esc`; question #32 |
<!-- /ANCHOR:adr-009-consequences -->

---

<!-- ANCHOR:adr-009-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the surroundings test found the overdraw |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the test goes red with the paint change removed |
| 4 | **Fits Goal?** | PASS | the composer is drawn where Q125 puts it |
| 5 | **Open Horizons?** | PASS | question #32 keeps the docking open |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-009-five-checks -->

---

<!-- ANCHOR:adr-009-impl -->
### Implementation

**What changes**: `paint` in `src/components/pane_frame.rs`, the surroundings test in `tests/gallery.rs` and three frames of `tests/golden/panels.txt`.

**How to roll back**: drop the two lines that bound the composer's rows by the pane in `paint` and rewrite the golden.
<!-- /ANCHOR:adr-009-impl -->
<!-- /ANCHOR:adr-009 -->

---

<!-- ANCHOR:adr-010 -->
## ADR-010: Four readings in the close batch of Z2 round 2

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The build agent of the close batch, under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-010-context -->
### Context

The close batch builds the five P2 items and O-1 of Z2 round 2 and three trial-review findings. Four of them left a choice the task did not make. Round 2A of 020.004 had already moved the empty chat body to a welcome block and the read failure to a notice row above the composer, so the review's "empty hint" now lives in the welcome block, and the review's footer item was already conditioned on the hold. The task asked for the Z2 round 1 row to read `| fable | medium | fail |`, while AC-008 and the goal require that no row ends in `| fail |`.

### Constraints

- The transcript window, the notice row and the composer's rules share the body's rows, so a new row must be counted where the state counts the head rows.
- No criterion may be loosened to fit a record.
<!-- /ANCHOR:adr-010-context -->

---

<!-- ANCHOR:adr-010-decision -->
### Decision

**We chose**:
1. **The held step.** With an empty conversation the welcome block gives the refusal's step in place of its send line. Once turns are drawn the step stands on its own row under the notice row, counted in `chat_head_rows`, so the transcript window gives it the row. The held composer's own row still names the reason, as plan row 1 ruled.
2. **The caret at a full row.** `wrap_draft` and the caret walk add an empty row after the draft's last row when the width fills it, starting where its line ends. The caret lands on that row's first cell, as a terminal's own line editor does, and the composer draws one row more while the row is full. An earlier line the width fills gets no empty row, since the next line's row already follows it: a caret at its end stands on its last cell, as a terminal's pending wrap shows it, and no blank row appears between two lines of text.
3. **`code_spans` stays.** It has no screen caller, but the gallery draws single lines of each language with it. It stays as that helper, and its guide row, tree line and doc comment say so.
4. **The round 1 verdict reads `revise`.** The review returned VERDICT revise, and 001 to 003 record a first round as `revise`, so the row reads `| fable | medium | revise |`. The task's `fail` would break AC-008's own check.
<!-- /ANCHOR:adr-010-decision -->

---

<!-- ANCHOR:adr-010-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The four readings above (chosen)** | each keeps the approved behaviour and the checks honest | one more body row while held with turns, one more composer row while a row is full | 8/10 |
| Put the step on the notice row | no new row | clipped at 80 columns beside the sentence and the `r retry` key | 4/10 |
| Show the step in the held composer row | no new row | drops the reason plan row 1 put there | 4/10 |
| Delete `code_spans` and move the gallery to `token_style` | one fewer public function | the gallery repeats the tokenize-and-style walk | 6/10 |
| Write the round 1 row as `fail` | the task's literal words | AC-008 and the goal criterion then fail | 1/10 |

**Why this one**: it closes each finding without undoing an earlier ruling or a criterion.
<!-- /ANCHOR:adr-010-alternatives -->

---

<!-- ANCHOR:adr-010-consequences -->
### Consequences

**What improves**: a held composer is never offered typing, its step stays on screen in every state on a body tall enough for the welcome block or the step row (at 24x8 neither fits, so the step is not drawn there and nothing offers typing), and the cursor stays drawn at any width.

**What it costs**: the transcript gives up one row while a held refusal stands over turns.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The extra draft row reads as a blank line to type on | L | it holds the caret only while the row before it is full, and typing fills it |
<!-- /ANCHOR:adr-010-consequences -->

---

<!-- ANCHOR:adr-010-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | each reading answers a review or trial finding |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | each code change has a test red first |
| 4 | **Fits Goal?** | PASS | the criteria stand unchanged apart from the Q127 amendment |
| 5 | **Open Horizons?** | PASS | each is small enough to revisit on a ruling |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-010-five-checks -->

---

<!-- ANCHOR:adr-010-impl -->
### Implementation

**What changes**: `src/state.rs` (`chat_held_step`, `wrap_draft`, `draft_rows`), `src/screens/chat.rs` (the held welcome form and step row), `src/components/highlight.rs` and `src/components/README.md`, and `evidence/review.md`.

**How to roll back**: revert `ee5b5b1a376`, `d2176a01c39` and `ca46bfdaa1e`.
<!-- /ANCHOR:adr-010-impl -->
<!-- /ANCHOR:adr-010 -->
