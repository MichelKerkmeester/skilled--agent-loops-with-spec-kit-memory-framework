---
title: "Decision Record: Phase 6: history-and-search"
description: "The readings the 020.006 build agent took under Q110 and Q127 while building the history and search rows: who wrote them and where, how the search lines and the viewer own their keys, how matches draw, the review criterion and the held print row."
trigger_phrases:
  - "history and search decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search"
    last_updated_at: "2026-12-04T20:00:00Z"
    last_updated_by: "020-006-build"
    recent_action: "Four readings recorded under Q110 and Q127"
    next_safe_action: "The operator confirms or reverses each reading"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-006-dr"
      parent_session_id: null
    completion_pct: 80
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 6: history-and-search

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
| **Deciders** | The 020.006 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-001-context -->
### Context

The unit task names CLI workers (pi-worker.sh first) as a D4 deviation under Q110 and lists `src/view/panes.rs` and `src/view/overlay.rs` as deliverables. `src/view/` no longer exists after 020.010 cut 1, and usage was low, so every brief would have cost a diff read as large as the edit.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: The 020.006 build agent wrote every commit itself, with no CLI worker and no Claude sub-agent, a deviation from D4 citing Q110, and says so in the handoff. The rows re-anchor per 020.010's section 14.2, as 020.005's ADR-002 did: the search lines and the viewer draw from `src/screens/chat.rs` and `src/screens/mod.rs`, the earlier marker from `src/components/scroll_marker.rs`, the keys in `src/keys.rs` and the state in `src/state.rs`. The row tests sit in `tests/chat.rs`, beside the transcript fixtures they reuse, rather than in `tests/render_keys.rs`.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Write it in place (chosen)** | no brief or diff round trip, shared files stay serial | no executor spread | 8/10 |
| Brief pi workers per row | the D4 executor | each row touches the shared state and key files, so they would run serially anyway | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: No worker output to verify.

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

**What changes**: `src/state.rs`, `src/keys.rs`, `src/screens/`, `src/components/scroll_marker.rs`, `tests/chat.rs`.

**How to roll back**: revert the row commits.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

<!-- ANCHOR:adr-002 -->
## ADR-002: Each search line and the viewer own their keys, drawn on their own line

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.006 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-002-context -->
### Context

The approved key map gives the history search, the transcript search and the viewer their own keys and footer labels. The key table resolves keys by context, and a new context per line would change every footer and help frame and the tests that walk them. Q123 and Q128 make every typed character text in the focused input, so `Ctrl+R`, `Ctrl+F` and `Ctrl+O` must work from it.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: The opening keys are table rows with the key map's labels, help only: `Ctrl+R search history` in chat typing, `Ctrl+F search` and `Ctrl+O transcript` in main on the Chat tab and in chat typing, and `Home End jump` in main on the Chat tab, which `End` now shares (020.004 round 2B built `End` and the `Jump to bottom` button; this builds on it). While a line or the viewer is open it takes the keys the key map lists for it before the table does, and draws them on its own line: the search line above the composer, the viewer's on the footer. The exit keys always fall through. The transcript search lets the scroll keys through to the pane. A label naming two keys with different actions is left out of the menu, so the menu no longer lists the `End` entry.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keys owned by the open line (chosen)** | no new context, frames outside the lines unchanged | the line's keys are drawn by the line rather than by the footer table | 8/10 |
| A key-table context per line | one table | every footer and help frame and its tests change | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: The footer frames outside the lines stay as they were.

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

**What changes**: `src/keys.rs`, `src/state.rs`, `src/screens/`.

**How to roll back**: revert the TX-05, TX-12, TX-16 and TX-18 commits.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

<!-- ANCHOR:adr-003 -->
## ADR-003: Search matches take the selected-row role, and the viewer copies rows as drawn

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.006 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-003-context -->
### Context

TX-16 asks that typing highlights matches, and every colour goes through `src/style/sheet.rs`. A new sheet role would need a gallery entry and its mutation check. The in-app selection of 020.004 round 2B must keep working in the viewer and with a search line open, or an ADR says why not.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: A match is patched over the drawn transcript cells in the existing `row_selected` role (bold, no ink), so it reads in colour and in Mono and leaves 020.011's surface pass free to give it a role of its own. The viewer keeps the selection: a drag, a double-click and a copy work on its cells, but copy the rows as drawn, since the wrap map the transcript copy reads describes the Chat window, not the viewer. A search line leaves selection and copy as they were.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Reuse the selected-row role (chosen)** | no sheet change, visible in Mono | a match and a selected list row share a look | 7/10 |
| A new search-match role | a look of its own | a sheet, gallery and look change inside a key row | 5/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: 020.011 can move the matches to a role of their own.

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

**What changes**: `src/screens/mod.rs`, `src/state.rs`.

**How to roll back**: revert the TX-16 commit.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

<!-- ANCHOR:adr-004 -->
## ADR-004: The review criterion accepts an Opus medium pass, and TX-25 is held at the context limit

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.006 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-004-context -->
### Context

Q127 ended Fable reviews: every review now runs on Opus 5.5 medium. REQ-010, AC-010 and the goal demand `| fable | medium | pass |`. The build agent's context ran low after row 0, five TX rows and the coordinator's extra test row.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: REQ-010, AC-010 and the goal's review criterion accept a pass from either model, checked as two commands so the escaped pipe inside a table cell cannot break an alternation, as 020.005's ADR-010 did: `rg -c '\| fable \| medium \| pass \|$'` or `rg -c '\| opus \| medium \| pass \|$'` prints at least `1`. TX-25, the `print` menu command, is held: AC-006 stays `Unmet` and the unit stays In Progress until a later round builds it with its pty test and the `tx_14_` update PD-20 names. Round 2 built TX-25 (ADR-005), so the hold has ended; the review half stands.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Hold TX-25 (chosen)** | what is committed is verified | one row open | 7/10 |
| Build TX-25 at the context limit | all six rows | an unverified pty row | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**: the row builds without reopening a frozen decision.

**What it costs**: The coordinator runs the Opus medium review of the five built rows and dispatches TX-25.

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

**What changes**: `spec.md`, `acceptance-criteria.md`, `goal.md`.

**How to roll back**: restore the fable-only check.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

<!-- ANCHOR:adr-005 -->
## ADR-005: `print` lists on the Chat tab, prints after a clean exit, and the coordinator's 020.004 items ran first

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The 020.006 build agent under Q110, unable to reach the operator; revisable by the operator |

---

<!-- ANCHOR:adr-005-context -->
### Context

Round 2 builds TX-25, which ADR-004 held. REQ-006 says `print` writes the shown conversation as plain text to the shell scrollback when the screen exits, as the sixth menu entry (D9, PD-20), and T006 leaves open which menu context lists it and what plain text means. The plan names `src/terminal.rs` for the write, but the guard is dropped in `src/lib.rs`, after the loop returns. Mid-round the coordinator ordered four items from the narrow check of 020.004's round 3 built first.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**:

1. **Context.** `print` is listed on the Chat tab when a bot is chosen, right after the five verbs, so it is the sixth entry there. Other tabs show no conversation and do not list it.
2. **When.** Running it closes the menu, arms the write and draws a toast. The text is taken at exit, so a reply that lands later is printed too. Only a clean exit (code 0) prints. A signal, a lost thread or a dead terminal does not.
3. **Where.** `app::run_to_exit` returns the code and the text, and `src/lib.rs` writes the text after the guard is dropped, so every mode is off first. The write goes to stdout, so a piped stdout gets it on the pipe after the frames. `src/terminal.rs` is not changed, a re-anchor of the plan's file list.
4. **Plain text.** Each operator line follows `> `, each reply line is written as it was sent, markdown source included, and one blank line stands between turns. The facts lines are left out. Every control character is made printable, so no escape sequence reaches the shell.
5. **Empty.** An empty conversation writes nothing on stdout and the line `bots-ui: print: the conversation holds no message` on stderr.
6. **Order.** The four 020.004 items ran first, each red first in its own commit, and the TX-25 work in progress was set aside as a patch outside the tree and put back after them.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Chat tab, clean exit, write after the guard (chosen)** | the text lands in the scrollback, not in the alternate screen | one new return type | 8/10 |
| List `print` on every tab | one entry everywhere | prints a conversation that is not shown | 4/10 |
| Write the drawn rows as they look | matches the screen | wrapped rows and marks break terminal search and copy | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest at the least change.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**: after quitting, the terminal's own search and copy work on the conversation.

**What it costs**: a quit by signal prints nothing, even after `print`.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator wants the facts lines or rendered markdown | L | the format is one function, `state::print_text` |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the context above |
| 2 | **Beyond Local Maxima?** | PASS | the alternatives above |
| 3 | **Sufficient?** | PASS | `tx_25_` in `tests/pty_smoke.rs` and `tests/render_keys.rs` |
| 4 | **Fits Goal?** | PASS | REQ-006 and D9 |
| 5 | **Open Horizons?** | PASS | revisable by the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**: `src/state.rs`, `src/app.rs`, `src/lib.rs`, `tests/render_keys.rs`, `tests/pty_smoke.rs` and the golden files.

**How to roll back**: revert the TX-25 commit `8b324817fe0`.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->
