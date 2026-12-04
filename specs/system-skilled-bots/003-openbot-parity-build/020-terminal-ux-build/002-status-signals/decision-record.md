---
title: "Decision Record: Phase 2: status-signals"
description: "The build-time readings the unit orchestrator took while the operator slept under Q110: TX-01 held offline, the spinner's reach and the non-tty Mono rule."
trigger_phrases:
  - "status signals decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-04T00:00:00Z"
    last_updated_by: "020-002-build"
    recent_action: "Recorded the build-time readings taken under Q110"
    next_safe_action: "The operator confirms or reverses each reading"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-002-dr"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 2: status-signals

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: TX-01 is held because its lift source cannot be read offline

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-001-context -->
### Context

D8 makes TX-01 an adapted port of `codex-rs/tui/src/notifications/osc.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from GitHub, and T000's W10 check confirms that commit with `gh api`. The unit order for this build says "No network, keychain, launchctl or brew". No copy of the file is on this machine: a search of the whole disk for `codex-rs/tui/src/notifications/osc.rs` found nothing, and the 016.006 research cites the file by URL only.

### Constraints

- A lift that was never read cannot keep its notice honestly, and `THIRD_PARTY_NOTICES.md` cannot name a source the crate did not copy.
- Writing an original OSC 9 module instead would change D8, a frozen decision, which is an amendment and the operator's to make.
- The unit order says a row that cannot be built honestly is held alone and the rest is built.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: hold TX-01 whole. T001, T007, the TX-01 sentence of T006 and the W10 check stay open, and AC-001 and AC-007 stay `Unmet`.

**How it works**: the other four rows build as planned. `Cargo.toml` stays unchanged, so REQ-011 still holds. When the operator allows the read, T001 and T007 run as written and nothing built here has to move.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Hold TX-01 (chosen)** | keeps D8 and the notices honest | the High-value row waits | 8/10 |
| Write an original OSC 9 module | the row lands tonight | changes frozen D8 without the operator | 4/10 |
| Fetch the file despite the order | follows D8 to the letter | breaks the overnight order's network bar | 2/10 |

**Why this one**: it is the only option that breaks neither a frozen decision nor the overnight order.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- no notice names code the crate never copied.

**What it costs**:
- the unit cannot close until TX-01 is built or the operator changes D8.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The hold is read as a finished unit | H | AC-001 and AC-007 stay `Unmet` and the handoff names the hold |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the source is not on disk and the network is barred |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | one row held, four built |
| 4 | **Fits Goal?** | PASS | the goal's D8 stays as written |
| 5 | **Open Horizons?** | PASS | T001 and T007 run unchanged later |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**: nothing in the crate. The Gates table of `implementation-summary.md` records the W10 check as not run.

**How to roll back**: run T001 and T007 once the operator allows the read, and mark AC-001 and AC-007 on their checks.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: The spinner moves in the chat working line, and Activity rows keep their working glyph

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-002-context -->
### Context

The 016.006 research row for TX-07 names "the working line and working Activity rows". This unit's Files to Change table names only "the spinner marker in the working line", and 020.010's re-anchor table maps that to `components/status_mark.rs` and `components/working_line.rs`. The closed 020.009 redesign draws `◑` as the Working glyph in every Activity row, the sidebar and the first-run checks, and that glyph is how a mono frame tells Working apart from the other seven states.

### Constraints

- The frozen scope is the Files to Change table.
- A spinner frame in the Activity rows would make one state draw ten different glyphs, while the closed redesign tests that the eight run states draw eight distinct glyphs.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: the chat working line draws `Look::spinner(state.now)` in the working ink, and every other Working mark keeps `◑`. The tick was first built as D9 words it, 250 ms while a send is out or a run is working. ADR-004 narrows it to a send that is out.

**How it works**: the sheet carries the frames as `spinner: Frames`, the draw loop sets the event source's working flag after every message, and the frame is read from the screen's clock, so a golden at a fixed instant draws a fixed frame.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Working line only (chosen)** | matches the frozen file list and the closed glyph set | a working run in Activity does not move | 7/10 |
| Working line and Activity rows | matches the research row's wording | breaks the eight distinct state glyphs and rewrites approved frames | 5/10 |

**Why this one**: the frozen scope and the closed redesign agree on it, and the research wording is the only source for the wider reach.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- the approved 020.009 frames keep their state glyphs.

**What it costs**:
- a working run in Activity has no moving mark. ADR-004 records the tick cost this reach first carried and how it was removed.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator wanted Activity rows to spin | M | a later row adds the spinner to `activity_row.rs` without touching the tick |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the research row and the file list disagree |
| 2 | **Beyond Local Maxima?** | PASS | two reaches were weighed |
| 3 | **Sufficient?** | PASS | one component changes |
| 4 | **Fits Goal?** | PASS | REQ-002's test reads the send line |
| 5 | **Open Horizons?** | PASS | the frames sit in the sheet for any later mark |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**: `style/look.rs`, `style/sheet.rs`, `components/working_line.rs`, `event.rs`, `app.rs` and `state.rs`.

**How to roll back**: revert the TX-07 commits.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: A piped screen draws exactly Mono, weights included

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-003-context -->
### Context

REQ-004 says a screen whose stdout is not a terminal "draws as Mono, the same as `NO_COLOR`, and the frames carry no SGR colour or style sequence". The closed 020.009 style rule keeps both weight sets under Mono, bold and dim, so a meaning survives with no colour (`src/style/README.md` section 3.3). Mono therefore writes SGR weight sequences, and the two halves of REQ-004 cannot both hold.

### Constraints

- Mono's weights are approved behaviour tested in `style/look.rs`.
- A third drawing mode with no weights would be a new option, which no row asks for.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: the piped screen takes exactly the options `NO_COLOR` gives, and the `tx_23_` test asserts that the piped frames carry no colour SGR parameter, while the same frames drawn in colour do.

**How it works**: `Args::with_tty_mono(stdout_is_terminal)` adds mono, and `main_with_env` calls it with `std::io::stdout().is_terminal()`. SGR 39 and 49, the default colours, are allowed. Bold and dim stay.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Exactly Mono (chosen)** | keeps "the same as `NO_COLOR`" and the approved weights | a piped frame still holds bold and dim | 7/10 |
| Mono with weights stripped | no SGR sequence at all | a new mode the closed rule does not have | 4/10 |

**Why this one**: it keeps both approved behaviours and the test checks what the screen really writes.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- a log of a piped screen holds no colour.

**What it costs**:
- the "no style sequence" half of REQ-004 is not met as worded.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reader of the log sees bold and dim codes | L | the operator can ask for a weightless mode as a new row |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | REQ-004 contradicts the closed Mono rule |
| 2 | **Beyond Local Maxima?** | PASS | two readings were weighed |
| 3 | **Sufficient?** | PASS | one builder method and one call |
| 4 | **Fits Goal?** | PASS | the goal's objective says "draws no colour off a terminal" |
| 5 | **Open Horizons?** | PASS | a weightless mode can still be added |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**: `src/lib.rs` and `tests/end_to_end.rs`.

**How to roll back**: revert the TX-23 commit.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: The fast tick runs only while a chat send is out

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-004-context -->
### Context

D9 says the tick is 250 ms "while any send or run is working". REQ-012 says one `ui-idle` run of three after TX-07 shows median CPU and idle wake-ups no higher than the run on the `Base:` head plus the noise margin. The `ui-idle` case draws the screen fixture, whose `payloads/activity.json` holds a run that stays working (`nightly-report`). With the tick built as D9 words it, `tx07-after` at `d40d66221c9` measured idle wake-ups 8.93, 9.11 and 8.91 against 8.41, 8.41 and 8.41 at Base, median 8.93 against a bar of 8.61, and cpu-time 630 ms against 260 ms. D9 and REQ-012 contradict each other on that fixture, whatever Activity rows draw.

### Constraints

- NFR-P01 says the faster tick runs only while something works and the idle screen keeps the idle tick.
- ADR-002 puts the only moving mark in the chat working line.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: the clock ticks every 250 ms only while a chat send is out, the one time the working mark moves, and once a second otherwise.

**How it works**: `state::spinner_moving` replaces `anything_working` and reads `chat_view.sending` alone. The draw loop sets the event source's flag from it after every message. REQ-002's test still holds: two frames 250 ms apart with a send out differ, and with nothing moving the source ticks at one second.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fast tick while a send is out (chosen)** | the tick follows what moves, REQ-012 can hold | departs from D9's "or run" wording | 8/10 |
| Keep D9's wording | matches D9 to the letter | fails REQ-012 on the fixture it names, and wakes four times a second with nothing moving | 3/10 |
| Spin Activity rows too | gives the run tick something to draw | still fails REQ-012 and breaks the closed glyph set (ADR-002) | 2/10 |

**Why this one**: it is the only reading under which REQ-012 and REQ-002 both hold, and it keeps NFR-P01's intent.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- a screen with a working run and no send out keeps the idle tick and its idle cost.

**What it costs**:
- D9's "or run" half is not built. A later row that animates a run adds it back with its own idle check.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator wanted the run half of D9 | M | the flag is one function, so widening it is one line plus a fresh idle check |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the measured wake-ups broke REQ-012 |
| 2 | **Beyond Local Maxima?** | PASS | three options were weighed |
| 3 | **Sufficient?** | PASS | one predicate changes |
| 4 | **Fits Goal?** | PASS | the goal's criteria name REQ-012 through the gates |
| 5 | **Open Horizons?** | PASS | the run half can come back with its own check |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/app.rs`, the doc comments of `src/event.rs`, `tests/panes.rs`, the crate README and `terminal-screen.md`. The idle check runs again as `tx07-after` on the fixed head.

**How to roll back**: revert the fix commit, which brings back D9's wording and the measured idle cost.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->
