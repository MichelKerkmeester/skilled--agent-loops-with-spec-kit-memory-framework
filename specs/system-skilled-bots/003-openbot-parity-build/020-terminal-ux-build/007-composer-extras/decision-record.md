---
title: "Decision Record: Phase 7: composer-extras"
description: "The readings the 020.007 build agent took under Q110, Q127 and Q130 while building the queued line, the external editor port and the at-sign file list, with row 0."
trigger_phrases:
  - "composer extras decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras"
    last_updated_at: "2026-12-04T23:00:00Z"
    last_updated_by: "020-007-build"
    recent_action: "Six readings recorded under Q110, Q127 and Q130"
    next_safe_action: "The operator confirms or reverses each reading"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-007-dr"
      parent_session_id: null
    completion_pct: 80
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 7: composer-extras

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The build agent wrote every row itself, on the re-anchored module layout

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.007 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-001-context -->
### Context

The unit task offers CLI workers as a D4 deviation under Q110, and the spec's Files list names `src/view/panes.rs`, which no longer exists after 020.010 cut 1. Every row touches the shared `src/state.rs` and `src/keys.rs`, so workers would have run one after another, and usage was low.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: The 020.007 build agent wrote every commit itself, with no CLI worker and no Claude sub-agent, a D4 deviation citing Q110. The rows re-anchor per 020.010's section 14.2, as 020.005's ADR-002 did: the queued line and the file list draw from `src/screens/chat.rs`, the lister sits in `src/data.rs`, the editor handoff in `src/app.rs`, `src/terminal.rs` and `src/event.rs`. Tests that keep a row honest went where its neighbours already sit: the composer-surroundings case in `tests/gallery.rs` (Q124 row 11), the changed footer expectations in `tests/chat/flow.rs` and `tests/render_keys.rs`, the lifted file in `tests/notices.rs`, so CHK-012's two-file list is wider than written.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The reading above (chosen)** | keeps the approved behaviour and the tests honest | a reading the operator may reverse | 8/10 |
| Brief pi workers per row | a closer reading of one source | each row shares the state and key files, so they would run serially, each with a diff read as large as the edit | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: one more reading for the operator to confirm.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator reads it differently | L | each reading is a small revert |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | the row tests |
| 4 | **Fits Goal?** | PASS | the unit goal's rows |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**: `src/` and `tests/` as listed above.

**How to roll back**: revert the row commits.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: A queued line stands above the composer, muted, and a failed first send sends it nowhere

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.007 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-002-context -->
### Context

TX-06 says the queued line is drawn dim under the working line; the Fable high review's plan row 11 (Q124) places queued lines directly above the input in the gray ink. The spec does not say what happens when the first send fails or times out, and the mouse task asks a click on a queued line to edit it as `Up` does, while D10 says no key edits a queued line.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: The queued line is the last row above the composer's top rule, under the notice row, drawn `queued · <first line>` in the `row_meta` role through the sheet. `Enter queue` takes footer line 1 while a send is out and no line is queued. When the first send fails, refused (exit 2 or 4) or a failed run (exit other than 0 or 5, a timeout included), the queued line is not sent: it goes back into the draft after the failed text, so nothing typed is lost and nothing goes out of order. A queued line keeps its bot and conversation even when the operator reads another one meanwhile. When the first send fails while the operator reads another bot or conversation, the queued line goes into no draft there and the status row adds `queued line to <bot> not sent`, with the line still in the history. D10 stands: a click on the queued line focuses the composer as `Enter` at rest does and leaves the line as typed; question 35 in the state folder's questions file asks whether a click should take it back, as Claude Code's `Up` does. The operator's answer Q131 (2026-12-04) kept D10: a queued line stays as typed.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The reading above (chosen)** | keeps the approved behaviour and the tests honest | a reading the operator may reverse | 8/10 |
| Send the queued line after a failed first send | a closer reading of one source | the literal reading of 'when the send returns', but it can land before the failed line is sent again and a refusal would fail it too | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: one more reading for the operator to confirm.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator reads it differently | L | each reading is a small revert |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | the row tests |
| 4 | **Fits Goal?** | PASS | the unit goal's rows |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/keys.rs`, `src/screens/chat.rs`.

**How to roll back**: revert the TX-06 commit.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: The TX-15 port replaces each dependency with std and libc and hands the terminal over as a stop does

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.007 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-003-context -->
### Context

D8 and Q120 allow the lift only as an adapted port with no new dependency. The source uses `tokio`, `tempfile`, `thiserror`, `color_eyre`, `shlex`, `which`, `dunce`, `dirs` and `codex_protocol`. The screen's own input thread reads the terminal, so an editor started under it would lose keys to the screen.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: `tokio::process::Command` became `std::process::Command`, run on the loop thread; `tempfile::Builder` became `create_new` with mode `0600` in `std::env::temp_dir()`, named `bots-ui-draft-<pid>-<n>.md`, removed by a drop guard on every path, with a start sweep of drafts whose pid fails `kill(pid, 0)` with `ESRCH`; `shlex::split` became an in-file split that keeps quoted parts whole; `which`, the Windows branches and the sandbox-policy directory with its `codex_protocol` types were dropped; `color_eyre` and `thiserror` became a hand-written error enum. Before the editor runs the input loop stops reading (a pause flag it acknowledges, up to 1.5 s), the modes go off as `Ctrl+Z` turns them off and come back on after, mouse capture, bracketed paste and keyboard flags included, and the selection is cleared. An interrupt that reached the screen while the editor ran is dropped before the screen reads keys again, since raw mode is off then and a `Ctrl+C` meant for the editor goes to the whole foreground group. An empty `VISUAL` counts as unset. The editor command is read once at start; with none the status row says `Ctrl+G: set VISUAL or EDITOR`. A file the operator emptied empties the draft, since the file is the whole draft.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The reading above (chosen)** | keeps the approved behaviour and the tests honest | a reading the operator may reverse | 8/10 |
| Suspend with SIGTSTP as Ctrl+Z does | a closer reading of one source | the editor would never run, since the stop halts the screen's whole process group | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: one more reading for the operator to confirm.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator reads it differently | L | each reading is a small revert |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | the row tests |
| 4 | **Fits Goal?** | PASS | the unit goal's rows |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**: `src/external_editor.rs`, `src/app.rs`, `src/terminal.rs`, `src/event.rs`, `src/lib.rs`, `THIRD_PARTY_NOTICES.md`.

**How to roll back**: revert the TX-15 commit.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: The file list owns its keys and draws them on its own row

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.007 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-004-context -->
### Context

The key map makes the file list an exclusive mode with `↑↓ move · Enter insert · Esc close` on footer line 1. A new key context would touch every context table and help listing of the crate; the transcript search of 020.006 (its ADR-002) already owns its keys ahead of the table and names them on its own line.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: The file list takes its keys before the table, as the transcript search does, and draws `↑↓ move · Enter insert · Esc close` on its own key row directly above the composer, under its file rows, rather than on footer line 1. Only `Ctrl+D`, `Ctrl+L` and `Ctrl+Z` pass through, so while the list is open the footer offers only those and drops `Enter send`, `Ctrl+J new line` and `Esc leave`. It shows five files on a body of 14 rows or more, two below. A repository is found by a `.git` entry in the start folder or above it, so outside one no `git` runs; `git ls-files -z` keeps spaces and non-ASCII names whole. A click on a file row is not built; Q122 names no file list. The 200 cap falls on the matches shown, not on the listing: the operator ruled in Q132 that the lister reads every path, from `git ls-files` or the four-level walk, each under the same two-second limit with an empty list past it, narrows on the typed text and shows at most 200 matches, so a file past the first 200 paths in sort order is found by typing its name. The first build took the cap before narrowing, and D9 now carries the display-cap reading.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The reading above (chosen)** | keeps the approved behaviour and the tests honest | a reading the operator may reverse | 8/10 |
| A new Context for the file list | a closer reading of one source | the footer would carry the keys, at the cost of every context match and the help tables | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: one more reading for the operator to confirm.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator reads it differently | L | each reading is a small revert |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | the row tests |
| 4 | **Fits Goal?** | PASS | the unit goal's rows |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/keys.rs`, `src/data.rs`, `src/app.rs`, `src/screens/chat.rs`.

**How to roll back**: revert the TX-28 commit.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: The review criterion takes an Opus medium row and the playbook check reads PASS and no violation

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.007 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-005-context -->
### Context

REQ-008, AC-008 and the goal demand a `fable | medium` row; Q127 ended Fable reviews and the coordinator reviews on Opus medium. REQ-007, AC-007 and the goal pin `scenarios=58`; Q130's scenarios lane raises the count (88 at the time of this build).
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: REQ-008, AC-008 and the goal's review criterion accept `rg -c '\\| (fable\|opus) \\| medium \\| pass \\|$'`, citing Q127. REQ-007, AC-007 and the goal's playbook criterion read `PASS` with `violations=0` and no fixed count, citing Q130.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The reading above (chosen)** | keeps the approved behaviour and the tests honest | a reading the operator may reverse | 8/10 |
| Keep the fixed count and Fable | a closer reading of one source | no Fable review will run and the count moves under a parallel lane | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: one more reading for the operator to confirm.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator reads it differently | L | each reading is a small revert |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | the row tests |
| 4 | **Fits Goal?** | PASS | the unit goal's rows |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**: `spec.md`, `acceptance-criteria.md`, `goal.md`.

**How to roll back**: restore the old cells.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: Row 0 carries the scenario lane's three defects and the 020.006 review's eight findings

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.007 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-006-context -->
### Context

While this unit built, the coordinator sent three defects the UI/UX scenarios lane found under tmux and the eight findings of the Opus medium Z2 review of 020.006, each to build red first in its own commit.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: Each was built as row 0 before or between the rows, with its own red test. The three chat-send defects take `tx_00_` tests, since no TX row owns them: the executor audit line is dropped from a send's stderr, a run that failed after appending puts its line back so `Enter send again` sends it, and a focused composer with an empty draft offers no resend key; an empty reply draws a muted `(empty reply)`. The 020.006 findings take the prefixes of the rows they amend (`tx_05_`, `tx_16_`, `tx_18_`, `tx_25_`) and are recorded in 020.006's own `evidence/review.md`. A tab click with the composer focused switches the tab and keeps the unsent draft, as `Alt+1..4` does. The operator ruled so in Q131 (2026-12-04) on question 36, as Q128 lists a tab click among the ways tabs switch. The tab change closes the history search with the other Chat lines and puts its draft back, so a click cannot strand it.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The reading above (chosen)** | keeps the approved behaviour and the tests honest | a reading the operator may reverse | 8/10 |
| Defer row 0 to a later unit | a closer reading of one source | the coordinator asked for it here, and the shared files would be written twice | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: one more reading for the operator to confirm.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator reads it differently | L | each reading is a small revert |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | the row tests |
| 4 | **Fits Goal?** | PASS | the unit goal's rows |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**: `src/cli.rs`, `src/state.rs`, `src/components/turn.rs`, `src/app.rs`, `tests/chat.rs`, `tests/render_keys.rs`.

**How to roll back**: revert the row 0 commits.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->
