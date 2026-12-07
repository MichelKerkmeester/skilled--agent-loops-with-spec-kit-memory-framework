---
title: "Decision Record: Phase 2: status-signals"
description: "The readings the unit orchestrator took while the operator slept under Q110: the build-time readings of TX-01 held offline, the spinner's reach and the non-tty Mono rule, the fix-round readings that answered the Z2 round 1 review, and the close readings on the hang-up red proof and AC-009."
trigger_phrases:
  - "status signals decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-04T11:00:00Z"
    last_updated_by: "020-002-tx01"
    recent_action: "Recorded TX-01 as built under Q113 and the port readings as ADR-011"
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
## ADR-001: TX-01 was held because its lift source could not be read offline, and is now built (Q113)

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

**Update, held to built (operator Q113, 2026-12-04)**: the operator allowed one read-only fetch of the pinned Codex files, `osc.rs`, `NOTICE` and `LICENSE` at `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, and the coordinator made it. TX-01 is built from that copy as D8 states it: `$CR/src/notify_osc.rs` with the Apache-2.0 header, the NOTICE lines, the Ratatui lines and a statement of changes, registered in `$CR/src/lib.rs`, named in `$TP` and in the crate README's licence section, with `Cargo.toml` unchanged. T001 and T007 are done, and AC-001 and AC-007 are Met. The readings the port took are ADR-011.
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

**How to roll back**: run T001 and T007 once the operator allows the read, and mark AC-001 and AC-007 on their checks. Both ran under Q113; to undo the port, revert its commit, which removes `notify_osc.rs` and its two notice entries together.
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

---

<!-- ANCHOR:adr-005 -->
## ADR-005: The exit hint ages by the tick clock, two seconds from the tick before the press

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-005-context -->
### Context

The Z2 round 1 review's P1-1, "the fast tick cuts the exit hint to half a second while a send is out". The hint cleared on its second tick counted in ticks, and while a send is out a tick is 250 ms, so the hint stood 250 to 500 ms against the one to two seconds it stood before TX-07. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- The reducer only sees tick times, so the press is stamped with the last tick, which can be up to one tick old.
- A two-second threshold keeps the old one-to-two-second hint on the idle tick and gives 1.75 to 2 s during a send.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: `ExitHint` keeps the press instant as a tick time, and `on_tick` clears the hint once `now - at >= 2_000`.

**How it works**: at the idle tick the stamp is up to a second old, so the hint stands one to two seconds as before. During a send the stamp is up to 250 ms old, so the hint stands 1.75 to 2 s.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Age by the tick clock (chosen)** | one clock rule and the same bound in both tick regimes | the stamp can be up to a tick old | 8/10 |
| Count only whole-second ticks | the wording stays in ticks | a second clock rule beside the first | 4/10 |
| One second from the press | a tighter lower bound | the press time is unknown to the reducer and the hint could stand under a second | 3/10 |

**Why this one**: it holds the hint near its old span with one rule and needs no second clock.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**:
- a reader gets about two seconds to read the hint in both tick regimes, so quitting during a send is again a double press inside two seconds.

**What it costs**:
- the hint's lower bound during a send is 1.75 s against the idle floor of 1 s.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later shorter tick seems to shrink the floor again | L | the bound is in milliseconds, so a faster tick raises the floor toward 2 s, never below 2 s minus one tick |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the hint stood under half a second during a send |
| 2 | **Beyond Local Maxima?** | PASS | three bounds were weighed |
| 3 | **Sufficient?** | PASS | one stamp and one threshold |
| 4 | **Fits Goal?** | PASS | it restores the pre-TX-07 behaviour no row asked to change |
| 5 | **Open Horizons?** | PASS | a real press instant can replace the tick stamp later |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/components/status_line.rs`, `tests/render_keys.rs`, `tests/gallery/frame.rs` and `terminal-screen.md`, commit `c64a42f2770`. The new test `tx_07_the_exit_hint_stands_a_second_while_a_send_is_out` failed on the old code with "500 ms after the press cleared the hint".

**How to roll back**: revert the commit, which brings back the two-tick count and its half-second hint during a send.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: The App owns the working flag and hands it to the event source through `EventSource::watch_working`

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-006-context -->
### Context

The Z2 round 1 review's P1-2, "no test holds the wiring of TX-07 or TX-23, so each verify command passes with the row disconnected". Deleting the flag call in `App::handle` and the `with_tty_mono` call in `main_with_env` left the whole suite green. The flag was a process-wide static, and a static shared by all tests cannot be held by one test without races, so no test could cut the wire and go red. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- The review asks for a test that fails when the wire is cut.
- A flag a test holds cannot be shared with the tests that run beside it.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: the `App` owns the working flag as an `Arc<AtomicBool>` and hands it to the event source through `EventSource::watch_working`, replacing the process-wide static.

**How it works**: `app.working()` returns the flag, `App::handle` stores `spinner_moving` into it after every message, and `events.watch_working(app.working())` hands the same `Arc` to the pump in `run`. A test drives `App::handle` through a chat send and reads the flag back.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The App owns the flag (chosen)** | a test can hold the flag and cut the wire | the `App` carries one more field | 8/10 |
| A reader beside the static | the static stays | racy under parallel tests | 3/10 |
| A pty test of the spinner | no code change | slow and timing-bound | 3/10 |

**Why this one**: it is the only option that lets a test cut the wire without racing the rest of the suite.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**:
- the TX-07 wiring goes red when either call is cut: the flag store in `App::handle` and the `watch_working` hand-off in `run`.

**What it costs**:
- the flag lives a hop away from the event source, so a later consumer asks the `App` for it.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A second event source misses `watch_working` | M | `tx_07_the_loop_hands_its_working_flag_to_the_event_source` holds the hand-off |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the suite stayed green with both wires cut |
| 2 | **Beyond Local Maxima?** | PASS | three shapes were weighed |
| 3 | **Sufficient?** | PASS | one field, one store and one hand-off |
| 4 | **Fits Goal?** | PASS | the row's wiring is now testable, as D6 asks |
| 5 | **Open Horizons?** | PASS | any later consumer takes the same `Arc` |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**: `src/app.rs` and `src/event.rs`, commit `702827c9267`. Deleting the flag store in `App::handle` fails `tx_07_a_chat_send_sets_the_working_flag_and_its_reply_clears_it`, and deleting `events.watch_working(app.working())` in `run` fails `tx_07_the_loop_hands_its_working_flag_to_the_event_source`. The finding's TX-23 half takes no decision of its own: commit `ed5d3466738` adds `tx_23_a_screen_whose_stdout_is_a_pipe_writes_no_colour`, which runs the real binary with stdout on a pipe and fails when `.with_tty_mono(std::io::stdout().is_terminal())` is deleted.

**How to roll back**: revert the commit, which brings back the process-wide static and its racy reads under tests.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: The pump caps the wait after an input event at one spinner step and re-reads the flag at the tick check

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-007-context -->
### Context

The Z2 round 1 review's P2-2, "the first spinner step can lag up to a second after the send". The pump reads the flag once at the top of a pass, so a send that lands mid-pass waits out the rest of the idle second before the fast tick starts. The review suggested ticking from the draw loop's 250 ms timeout instead. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- One tick source keeps the idle behaviour already measured, and the `tx07` idle measurements stand only while a pass with no input and no change keeps its idle wait.
- NFR-P01 bars a short fixed poll, which would wake the idle screen.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: the pump caps the wait after an input event at one spinner step and re-reads the flag at the tick check, instead of the review's suggestion to tick from the draw loop's 250 ms timeout.

**How it works**: `wait = wait.min(WORKING_TICK)` after an event, and the flag is read where the tick length is decided, so the first fast tick lands about 250 ms after the key. A pass with no input and no change keeps its idle wait, so the measured idle cost is unchanged and the `tx07` idle measurements stand.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Cap the wait after input (chosen)** | one tick source, the idle measurements stand, two lines with a test that failed first | the flag is still read once per pass | 8/10 |
| Draw-loop ticks | no pump wait at all | two tick sources and a re-measure of the idle cost | 5/10 |
| A fixed short poll | simple | idle wake-ups, against NFR-P01 | 2/10 |

**Why this one**: it fixes the lag with the smallest change that keeps the idle cost the round already measured.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- the first spinner step lands about a quarter second after the send instead of up to a second late.

**What it costs**:
- nothing to the idle path, whose wait is untouched when nothing arrives.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A send that lands just after the tick check still waits one step | L | the cap is one step, 250 ms, which the new test asserts |
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the first step came about 950 ms after the key |
| 2 | **Beyond Local Maxima?** | PASS | three fixes were weighed |
| 3 | **Sufficient?** | PASS | two lines in `pump` |
| 4 | **Fits Goal?** | PASS | NFR-P01's idle rule and the measured cost both hold |
| 5 | **Open Horizons?** | PASS | draw-loop ticks stay available if a second mover needs them |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**: `src/event.rs`, commit `27f9df698bf`. The new test `tx_07_the_first_step_comes_a_quarter_second_after_the_key` failed three of three on the old pump, the step came about 950 ms after the key.

**How to roll back**: revert the commit, which brings back the once-per-pass flag read and the late first step.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: The finished-run line names the first run and adds `+N` for the rest, and a failed run draws in the failed roles

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted. Its read-order clause, the first run read leads, is superseded by Q118 (question #21): a failed run leads, see ADR-012. The `+N` count and the failed roles stand. The text below is kept as it was decided |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-008-context -->
### Context

The Z2 round 1 review's P2-5, "small behaviour notes on the finished-run line". `✗ <bot> failed` drew whole in the muted status role, mark included, so a failed run read no louder than a done one in colour, and when several runs finished in one read only the first was named. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- The line lives on one row, so rotating names needs a timer and hides names between frames.
- The failure line's convention is a mark in the failed mark role plus words in the failed status role, both through the sheet.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: the line names the first run and adds `+N` for the rest, and a failed run draws its mark in `roles.mark_failed` and its words in `roles.status_failed`.

**How it works**: naming the first and counting the rest needs no timer and fits one row. The failed pair is the one the failure line already uses, through the sheet, so a failed run reads exactly like the failure line it answers.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Name the first and count the rest (chosen)** | no timer, fits one row | the later names read as a count | 7/10 |
| Rotate the names | every name shows | needs a timer and hides names between frames | 4/10 |
| Draw the whole failed line in the mark role | louder still | breaks the failure line's convention of mark plus status text | 3/10 |

**Why this one**: it answers both notes on the one row the line has, and the failed pair matches the convention the sheet already carries.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What improves**:
- a failed run reads as loud as the failure line, and every run that finished in the read is counted.

**What it costs**:
- runs past the first read as `+N`, not names, for the five seconds the line stands.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The count grows past what the row can show | L | the row truncates as any status row does |
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | a failed run read no louder than a done one |
| 2 | **Beyond Local Maxima?** | PASS | three shapes were weighed |
| 3 | **Sufficient?** | PASS | a count and two roles |
| 4 | **Fits Goal?** | PASS | REQ-003's "names the bot and the outcome" holds on the first name |
| 5 | **Open Horizons?** | PASS | rotation can still come back with its own timer |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/components/status_line.rs` and `tests/panes.rs`, commit `65c37347c39`. Both new pane tests failed on the old code: no `+1` on the row, and the failed mark drew in the plain ink (left Reset, right Red).

**How to roll back**: revert the commit, which brings back the single name and the muted failed mark.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:adr-009 -->
## ADR-009: The hang-up red proof holds each tick 900 ms, not the reviewer's 600 ms

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-009-context -->
### Context

The Z2 round 2 review's N2: a message handled just before the terminal hangs up is drawn on the dead terminal, and the loop returned 1 where the hang-up test expects 129. The coordinator's ruling asked for the reviewer's forcing as the red proof, a 600 ms hold before each tick is handled in a scratch copy, failing 20 of 20. On this machine that forcing failed 0 of 20. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- The forcing stays out of the committed code.
- The red must be the reported symptom: exit through the in-loop draw failure, not some other failure of the same test.
<!-- /ANCHOR:adr-009-context -->

---

<!-- ANCHOR:adr-009-decision -->
### Decision

**We chose**: a 900 ms hold before each tick is handled, with the in-loop draw failure returning 77 in the scratch copy so that path can be told apart.

**How it works**: the race needs a tick handled across the hang-up. The pump sends no tick after a hang-up, so a hold only spans it when the hang-up lands inside the hold. Here the 1 s tick landed after the hang-up, so 600 ms never spanned it. A 900 ms hold covers most phases and stays under the 1 s tick, so the loop is never starved. Unfixed it failed 12 of 20, each with `Some(77)`. Fixed it failed 0 of 20, and a trace showed 9 of those 20 runs drew on the hung-up terminal and still left with 129.
<!-- /ANCHOR:adr-009-decision -->

---

<!-- ANCHOR:adr-009-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **900 ms hold (chosen)** | the reported symptom, red against green under one forcing | 12 of 20, not 20 of 20 | 8/10 |
| The reviewer's 600 ms hold | the ruling's figure | 0 of 20 on this machine, so it proves nothing here | 2/10 |
| 1 100 ms hold | spans every phase | ticks arrive faster than they are handled, so the screen never draws and the test fails for another reason | 1/10 |

**Why this one**: it is the only hold measured here that gives the reported exit path red and the fix green.
<!-- /ANCHOR:adr-009-alternatives -->

---

<!-- ANCHOR:adr-009-consequences -->
### Consequences

**What improves**:
- the fix is proved on the path it changes, with the trace counting the runs that took it.

**What it costs**:
- the red count is 12 of 20 where the ruling named 20 of 20.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The forcing's reach depends on the machine's phase | L | all three holds and their counts are in the commit body |
<!-- /ANCHOR:adr-009-consequences -->

---

<!-- ANCHOR:adr-009-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the ruling's forcing gave no red here |
| 2 | **Beyond Local Maxima?** | PASS | three holds were run |
| 3 | **Sufficient?** | PASS | 12 of 20 red at exit 77, 0 of 20 after |
| 4 | **Fits Goal?** | PASS | the forcing stays out of the committed code |
| 5 | **Open Horizons?** | PASS | the reviewer can rerun any of the three holds |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-009-five-checks -->

---

<!-- ANCHOR:adr-009-impl -->
### Implementation

**What changes**: `src/app.rs`, commit `531ecf52c96`. When a draw inside the loop fails, the loop asks for a pending signal and then for a hang-up before it falls back to exit 1.

**How to roll back**: revert the commit, which brings back exit 1 on any failed draw.
<!-- /ANCHOR:adr-009-impl -->
<!-- /ANCHOR:adr-009 -->

---

<!-- ANCHOR:adr-010 -->
## ADR-010: AC-009 stays Unmet while AC-001 and AC-007 do

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-010-context -->
### Context

The coordinator's close ruling marks every acceptance row Met except AC-001 and AC-007, which stay Unmet while TX-01 is held. AC-009's own Then asks for strict validation to pass and for no row to read `Unmet`. With AC-001 and AC-007 Unmet its check prints 2, so it cannot be Met honestly. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- A `Met` row names evidence that was actually observed.
- The TX-01 hold is the operator's to lift (question #18).
<!-- /ANCHOR:adr-010-context -->

---

<!-- ANCHOR:adr-010-decision -->
### Decision

**We chose**: AC-009 stays `Unmet`, noting that strict validation passes and that its only gap is the two held rows.

**How it works**: AC-009 turns Met on its own once AC-001 and AC-007 do, with no other change.

**Update (Q113)**: TX-01 is built, AC-001 and AC-007 are Met, and AC-009's own check now passes, so AC-009 is Met.
<!-- /ANCHOR:adr-010-decision -->

---

<!-- ANCHOR:adr-010-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep AC-009 Unmet (chosen)** | the row says what its check prints | three Unmet rows where the ruling named two | 9/10 |
| Mark AC-009 Met | matches the ruling's wording | its own check prints 2, so the evidence would be false | 1/10 |

**Why this one**: a Met row on a check that fails is the kind of claim this record exists to prevent.
<!-- /ANCHOR:adr-010-alternatives -->

---

<!-- ANCHOR:adr-010-consequences -->
### Consequences

**What improves**:
- every row reads what its check prints.

**What it costs**:
- the unit shows three Unmet rows, all from the one TX-01 hold.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reader counts three open problems where there is one | L | AC-009's cell names the hold as its only gap |
<!-- /ANCHOR:adr-010-consequences -->

---

<!-- ANCHOR:adr-010-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | AC-009's check prints 2 with the held rows |
| 2 | **Beyond Local Maxima?** | PASS | both readings were weighed |
| 3 | **Sufficient?** | PASS | one status cell |
| 4 | **Fits Goal?** | PASS | the unit stays In Progress either way |
| 5 | **Open Horizons?** | PASS | the row closes with TX-01 |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-010-five-checks -->

---

<!-- ANCHOR:adr-010-impl -->
### Implementation

**What changes**: the AC-009 cell in `acceptance-criteria.md`.

**How to roll back**: mark the row Met if the operator rules that the held rows do not count against it.
<!-- /ANCHOR:adr-010-impl -->
<!-- /ANCHOR:adr-010 -->

---

<!-- ANCHOR:adr-011 -->
## ADR-011: The ported notifier decides by `TERM_PROGRAM`, `TMUX` and a terminal stdout, and posts OSC 9 only

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under Q110, revisable by the operator |

---

<!-- ANCHOR:adr-011-context -->
### Context

D8 says the Codex file's `NotificationCapabilities`, which lives in `codex-rs/tui/src/terminal_capabilities.rs`, is not ported but rewritten in `notify_osc.rs` as a `TERM_PROGRAM` check. The one fetch under Q113 took `osc.rs`, `NOTICE` and `LICENSE` only, so that second file was never read. REQ-001 asks for OSC 9 on the terminals the lifted file supports, a tmux wrap and the bell elsewhere, and the round's test list adds a stdout that is not a terminal and a terminal off the allow-list. The lifted file also carries an OSC 777 form that posts under a `Codex` title.

### Constraints

- No second fetch and no network (Q113, the unit's build rules).
- `Cargo.toml`'s dependencies stay unchanged, so the port uses `std` and `crossterm` only. The fix round sets the `license` field to `MIT AND Apache-2.0` for this file, a metadata change the operator allowed (Q117).
- No branding of another product in what the screen writes.
<!-- /ANCHOR:adr-011-context -->

---

<!-- ANCHOR:adr-011-decision -->
### Decision

**We chose**: `NotificationCapabilities::from_env(stdout_is_terminal, TERM_PROGRAM, TMUX)` in `notify_osc.rs`, read once when the loop starts.

**How it works**:
- A stdout that is not a terminal gets no sequence, so the rise rings the plain bell as it did before.
- A non-empty `TMUX` means tmux: the OSC 9 sequence is wrapped for tmux to pass through, with no body limit, since the terminal outside tmux is not known.
- Otherwise `TERM_PROGRAM` must be `iTerm.app`, `WezTerm` or `ghostty`. Ghostty's body limit is 255 bytes, the value the lifted Ghostty test uses. Any other terminal rings the plain bell.
- Only OSC 9 is posted. The OSC 777 form and its `Codex` title are dropped.
- The body reads `bots: <n> waiting`, the count after the rise. On a listed terminal a posted notification takes the place of the bell rather than adding one.
- Inside tmux the wrapped sequence is written and then the plain bell, so `--bell` always alerts something even when tmux drops the wrap (fix round, Q110 and Q117).
<!-- /ANCHOR:adr-011-decision -->

---

<!-- ANCHOR:adr-011-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Short allow-list, tmux wrap, bell off a terminal (chosen)** | matches D8 and REQ-001, and needs no second read | a terminal that shows OSC 9 but is not listed gets the bell | 8/10 |
| Port `terminal_capabilities.rs` | follows upstream's own list | the file was not fetched, and D8 says not to port it | 2/10 |
| A longer allow-list, kitty and others | more terminals notify | each extra entry is unverified here | 5/10 |
| Under tmux, ring the bell instead | never sends a sequence tmux may drop | contradicts REQ-001's tmux wrap | 3/10 |
| Under tmux, the wrap and then the bell (taken in the fix round) | keeps REQ-001's wrap, and the bell still alerts when tmux drops the wrap | a terminal that does show the wrap also gets a bell | 9/10 |

**Why this one**: every listed terminal is one the lifted file's own tests or its tmux path cover, and the fallback is the bell the screen already rang.
<!-- /ANCHOR:adr-011-alternatives -->

---

<!-- ANCHOR:adr-011-consequences -->
### Consequences

**What improves**:
- a rise in the open count reaches the desktop on the three listed terminals and inside tmux.

**What it costs**:
- tmux drops the wrapped sequence unless its `allow-passthrough` option is on, and drops it while the pane is hidden. The first build then rang nothing. The fix round writes the plain bell after the wrap, so tmux still flags the window and the operator still hears the bell; the cost is a second alert when the wrap does pass through.
- the call in `app::run` that sets the notifier from the environment was first held by reading only. The fix round adds a pty test, `tx_01_the_binary_posts_osc9_on_a_listed_terminal_when_a_refresh_raises_the_count`, that runs the binary under `--bell` with `TERM_PROGRAM=iTerm.app`, and a scratch mutation that removes the call now turns it red. The pty starter takes `TERM_PROGRAM` and `TMUX` out of the inherited environment, so the suite reads the same in iTerm, in tmux and in CI.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A listed terminal drops OSC 9 in some version | L | the operator can trim the list; the bell path is unchanged |
| The `app::run` wire is removed unnoticed | L | the pty `tx_01_` test goes red without it |
<!-- /ANCHOR:adr-011-consequences -->

---

<!-- ANCHOR:adr-011-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | D8 asks for the rewrite and the source of the second file was not read |
| 2 | **Beyond Local Maxima?** | PASS | four options were weighed |
| 3 | **Sufficient?** | PASS | one function and one constant |
| 4 | **Fits Goal?** | PASS | REQ-001's three paths and the round's two edge paths each have a test |
| 5 | **Open Horizons?** | PASS | the list is one constant |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-011-five-checks -->

---

<!-- ANCHOR:adr-011-impl -->
### Implementation

**What changes**: `$CR/src/notify_osc.rs`, the notifier slot and its use in `$CR/src/app.rs`, the `tx_01_` tests in `notify_osc.rs`, `$CR/tests/end_to_end.rs` and `$CR/tests/pty_smoke.rs`.

**How to roll back**: edit `OSC9_TERMINALS` to change the list, or revert the TX-01 commit to return to the bell alone.
<!-- /ANCHOR:adr-011-impl -->
<!-- /ANCHOR:adr-011 -->

---

<!-- ANCHOR:adr-012 -->
## ADR-012: A failed run leads the finished-run line whatever the read order

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted. Its held clause, a later read replacing a standing failure, is resolved by Q121 (question #31: "Hold the failure 5 s"), built in the 020.005 fix round |
| **Date** | 2026-12-04 |
| **Deciders** | The operator ruled the row (Q118, question #21: "Lead with the failure"). The unit orchestrator took the reading on the read window, revisable by the operator |

---

<!-- ANCHOR:adr-012-context -->
### Context

ADR-008 named the first run in read order and counted the rest. Z2 round 2's N3 showed the cost: when a done run reads before a failed one in the same Activity read, the line says `✓ hello done +1` and the failure hides in the count. Question #21 put it to the operator, and Q118 rules that the line leads with the failure whenever a failed run finished in the same window.

### Constraints

- The line stays one row, with the `+N` count and the failed roles of ADR-008.
- REQ-003 says what the line names, not in what order, so no requirement changes.
<!-- /ANCHOR:adr-012-context -->

---

<!-- ANCHOR:adr-012-decision -->
### Decision

**We chose**: `finished_run` names the first failed run among the runs one read saw finish, and the first run read when none failed. The rest are counted as before, and a failed run draws in `roles.mark_failed` and `roles.status_failed`. `tx_08_a_failure_leads_the_line_when_a_done_run_reads_first` reads a done row first and asserts `✗ digest failed +2` in the failed roles.

**The window read as one Activity read**: the task names the case of a done row read before a failed one, which is one read. A failure standing from an earlier read is still replaced by a later read that only saw runs finish well, as before. Keeping the failure standing across reads changes how long the line stands and what `+N` counts across reads, so it is put to the operator as question #31 rather than built.

**Resolved by Q121**: the operator chose "Hold the failure 5 s". A failure on the line holds it for its full five-second window. A later read in which runs only finished well adds them to its `+N` count and does not replace it, and a newer failure does replace it. `tx_08_a_failure_holds_the_line_for_its_five_seconds` asserts `✗ digest failed +1` in the failed roles two seconds after the failure, and a done run leading a read once the window passed.
<!-- /ANCHOR:adr-012-decision -->

---

<!-- ANCHOR:adr-012-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **A failure leads within one read (chosen)** | the ruled case, no timer change | a later read can still replace a standing failure | 8/10 |
| A failure leads across reads until its five seconds end | no failure is ever replaced early | changes REQ-003's five seconds and the count's meaning without a ruling | 5/10 |
| Keep read order (ADR-008) | no change | reversed by Q118 | 1/10 |

**Why this one**: it builds what Q118 ruled for the case it names, and leaves the wider reading to the operator.
<!-- /ANCHOR:adr-012-alternatives -->

---

<!-- ANCHOR:adr-012-consequences -->
### Consequences

**What improves**: a failure that finishes with other runs is never hidden in their count.

**What it costs**: a done run read before the failure is counted, not named, for the five seconds.

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later read replaces a standing failure | L | resolved by Q121: a failure holds its window and later done runs join its count |
<!-- /ANCHOR:adr-012-consequences -->

---

<!-- ANCHOR:adr-012-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q118 rules it |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | the new `tx_08_` test and the three before it pass |
| 4 | **Fits Goal?** | PASS | REQ-003 holds as written |
| 5 | **Open Horizons?** | PASS | question #31 keeps the wider reading open |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-012-five-checks -->

---

<!-- ANCHOR:adr-012-impl -->
### Implementation

**What changes**: `finished_run` and, under Q121, the Activity read in `store_read` in `src/state.rs`, two tests in `tests/panes.rs` and the finished-line sentence in the crate README and `terminal-screen.md`.

**How to roll back**: take `finished.first()` again in `finished_run`.
<!-- /ANCHOR:adr-012-impl -->
<!-- /ANCHOR:adr-012 -->
