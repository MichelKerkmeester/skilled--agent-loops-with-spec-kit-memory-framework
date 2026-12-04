---
title: "Decision Record: Phase 3: composer-editing"
description: "The readings the unit orchestrator took under the overnight order Q110 while building the composer rows: TX-10 held offline and then ported under Q113, who wrote what, the Shift+Enter help label, the re-anchored files, the crate order wait, the chip as one unit, AC-011 held with TX-10 and how the burst is fed."
trigger_phrases:
  - "composer editing decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing"
    last_updated_at: "2026-12-04T08:30:00Z"
    last_updated_by: "020-003-tx10"
    recent_action: "ADR-001 built under Q113; ADR-008 records how the burst is fed"
    next_safe_action: "The operator confirms or reverses each reading"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-003-dr"
      parent_session_id: null
    completion_pct: 80
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 3: composer-editing

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: TX-10 was held while its lift source could not be read, and is built under Q113

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted; the hold ended under Q113 |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110; the operator lifted the hold with Q113 |

---

<!-- ANCHOR:adr-001-context -->
### Context

D8 makes TX-10 an adapted port of `codex-rs/tui/src/bottom_pane/paste_burst.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from GitHub. The overnight order Q110 bars network calls, and no copy of the file is on this machine. Question #20 in the 07:00 file asks the operator for the read.

### Constraints

- A lift that was never read cannot keep its notice honestly.
- Writing a paste-burst module from memory would change frozen D8.
- The unit order holds a row that cannot be built honestly and builds the rest.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: hold TX-10 whole. No `paste_burst.rs` is written and `THIRD_PARTY_NOTICES.md` is untouched. REQ-002, REQ-007 and REQ-012 and AC-002, AC-007 and AC-012 stay `Unmet` with the note held: needs the pinned Codex source (question #20). TX-27's chip works from bracketed paste alone, so nothing built here waits on TX-10.

**Built under Q113**: at about 06:50 on 2026-12-04 the operator allowed one read-only fetch of the pinned Codex source (Q113). The file was read from that fetch, at commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, with no other network call. TX-10 landed as `b3eef457f74`: `src/paste_burst.rs` keeps the Apache-2.0 header, the NOTICE lines, the Ratatui lines and a statement of changes, and `THIRD_PARTY_NOTICES.md` and the crate README name it. AC-002, AC-007 and AC-012 turned Met, and AC-011 with them (ADR-007). ADR-008 records how the loop feeds the detector.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Hold TX-10 (chosen)** | keeps D8 and the notices honest | the row waits | 8/10 |
| Write a burst module fresh | the row lands tonight | changes frozen D8 without the operator | 4/10 |
| Fetch the file anyway | follows D8 to the letter | breaks the network bar | 2/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What it costs**: the unit cannot close until TX-10 is built or the operator changes D8.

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

**What changes**: while held, nothing in the crate for TX-10. Under Q113, `b3eef457f74` adds `src/paste_burst.rs` and feeds it from `src/app.rs`.

**How to roll back**: revert `b3eef457f74`; the `tx_10_` tests leave with it.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: The orchestrator wrote the crate rows and the CLI workers wrote the guides

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-002-context -->
### Context

D4 names Vibe `deepseek-flash` workers. `vibe-worker.sh` reads the keychain and is barred tonight, so the task names `pi-worker.sh` first with GLM, SWE-2 and Luna as retries. The plan runs W1 as one crate worker slot in sequence, because every row touches `keys.rs` and `state.rs`.

### Constraints

- W1 is serial on two shared files, so it gains nothing from parallel workers.
- Each row needs a red run, a golden rewrite and a full locked suite before its commit.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: the orchestrator wrote row 0 and the four crate rows itself, one commit each, and ran every red run and gate. The three guide edits went to three cli-pi workers at once, one file each, and their diffs were read line by line before the commit.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Orchestrator on W1, workers on W2 (chosen)** | one serial slot with every gate read first hand | fewer worker runs than the pool allows | 7/10 |
| cli-pi workers on W1 | follows D4's intent | each row needs several literal briefs and a full verify anyway | 5/10 |
| Vibe as D4 names | D4 to the letter | barred: it reads the keychain | 1/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What it costs**: the crate rows carry no worker run to cite.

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

**What changes**: no file. The executor column of the handoff names each row's writer.

**How to roll back**: re-run any row on a worker, and the tests decide.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: Shift+Enter is listed in help without asking the terminal for support

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-003-context -->
### Context

The key map says help lists `Shift+Enter new line` only when the terminal granted the keyboard enhancement flags. Knowing that needs crossterm's support query. In crossterm 0.29.0 (`src/terminal/sys/unix.rs`) the query sends the flags query and the primary device attributes query together, and returns on whichever reply comes first. A terminal emulator answers the device attributes query, tmux without extended-keys included, so a real terminal pays a round trip, not a wait. Only a pty with no emulator behind it, as in the pty tests, waits out the two second timeout. This reading comes from the source; no timed call inside tmux was run. Question #22 in the 07:00 file asks the operator.

### Constraints

- The query costs one round trip on a real terminal and a two second wait on an emulator-less pty, so the tests would need a way to skip it.
- A terminal that does not support the flags ignores the push and the pop.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: push the disambiguate flag without a query and pop it on every way out, and list `Shift+Enter new line` in the chat typing help group always. Where the flag is not granted, `Shift+Enter` still arrives as `Enter` and sends, as the key map says.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Push without a query, list always (chosen)** | no startup wait and a stable help panel | help names a key some terminals cannot send | 7/10 |
| Query at startup | help is exact | a round trip at startup, a help fact to carry, and a two second wait in every pty test unless they skip it | 5/10 |
| Leave the label out of help | no false promise | hides the key where it works | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What it costs**: help names Shift+Enter on terminals that cannot send it.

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

**What changes**: `src/terminal.rs` gains the `KeyboardEnhancement` mode, and `src/keys.rs` the help-only row.

**How to roll back**: add the query and a help fact, and filter the label on it.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: Re-anchored paths and files beyond the Files list

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-004-context -->
### Context

The spec's Files list predates the 020.010 module layout and names `view/panes.rs`. Some row checks also need files the list does not name.

### Constraints

- Section 14.2 of the 020.010 design re-anchors old paths on the new layout.
- REQ-005 asks that the fake CLI receive all 30 lines, and it read only the first line.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: the stash mark lands in `src/components/composer.rs`, where the composer rules are drawn. `src/event.rs` maps the two modified Enter keys, because it owns the crossterm key mapping. `tests/fixtures/bots` logs each further stdin line of a chat message. `src/app.rs` holds the row 0 lib test. `tests/golden/panels.txt` takes the help frame rewrites. Each commit body names its re-anchor.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Re-anchor and widen the list (chosen)** | each row lands where the code lives | CHK-010 and CHK-029 list more files | 8/10 |
| Keep to the listed paths | matches the old list | `view/panes.rs` does not exist | 1/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What it costs**: CHK-010 and CHK-029 read against a wider file set.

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

**What changes**: the files named above.

**How to roll back**: none needed, since the files hold the rows.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: The crate order wait is read from the coordinator's dispatch

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-005-context -->
### Context

PD-1 opens this child when `002-status-signals` has no `Unmet` row. At the integration head `6a2cd6c9b1f` that file still has 3 `Unmet` rows, held by its own ADR-001 on TX-01 and question #18. The coordinator merged 020.002's review close and dispatched this unit under Q110. The T000 Codex pin check is `gh api`, a network call the overnight order bars.

### Constraints

- The coordinator owns the crate order.
- The network bar holds for the pin check.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: treat the dispatch as the release of the crate order, record the 3 held rows, and leave the Codex pin gate `Not run`, since TX-10 is held anyway.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Build on the dispatch (chosen)** | the unit moves while 020.002 waits on the same block | PD-1's literal check does not pass | 7/10 |
| Wait for 020.002 to close | PD-1 to the letter | both units wait on one network read | 3/10 |

**Why this one**: it keeps the approved behaviour and the tests honest under Q110.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What it costs**: the T000 gate shows one literal check failing for a recorded reason.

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

**What changes**: the Gates table of `implementation-summary.md`.

**How to roll back**: none. Once 020.002 closes, the check passes.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: A chip is one unit and the paste store lives while anything holds its chip

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-006-context -->
### Context

The Z2 review found four ordinary paths on which a chip sent its own label instead of the paste: a send while the chip sat in the stash, `Ctrl+W` cutting into the chip, a caret left inside the chip before typing, and `Ctrl+U` keeping the chip label as the history line. The chip is plain draft text joined to the paste by its exact text, and the send emptied the whole store. PD-8 and REQ-005 say a chip sends in full. The fix round asks for one rule, applied everywhere.

### Constraints

- A chip must never reach the bot as its label.
- `readline_edit` is shared with the typed answer, which holds no chips.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: a chip is one unit while a chat draft is typed. After every typed action one step runs: a delete (`Backspace`, `Ctrl+W`, `Alt+D`, `Ctrl+K`) whose range cuts into a chip takes the whole chip, and `Ctrl+W` and `Ctrl+K` keep it for `Ctrl+Y`; a caret left inside a chip moves to the edge the key was heading for, or the nearer edge for the other keys. The store keeps a paste while the draft, the stash, the saved draft or the put back text holds its chip, so a send no longer empties it. `Ctrl+U` keeps the full paste as the history line, as a send already did, and the send expands every copy of a chip. The send finds the chips in the draft alone and fills them in one pass, so a paste whose own text quotes another chip's label reaches the bot as pasted.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Chip as one unit (chosen)** | the draft never shows a broken chip, and one step covers every key | a delete takes more than its word when it touches a chip | 8/10 |
| Expand a chip to its full text before any edit that would break it | nothing is ever cut | a thirty-line paste floods the composer after one stray key, and the caret position inside the expanded text is a guess | 5/10 |
| Keep the paste in a side field joined by position | no text match | every edit would have to shift the positions, a wider change | 4/10 |

**Why this one**: it is the review's recommended rule, it lives in one place, and it leaves the shared `readline_edit` alone.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What it costs**: `Alt+D` over a chip deletes the whole paste with no put back, as `Backspace` after a chip already did. A text typed by hand that reads exactly like a live chip counts as that chip.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the four paths lost the paste with no notice |
| 2 | **Beyond Local Maxima?** | PASS | the options were weighed |
| 3 | **Sufficient?** | PASS | one `tx_27_` test per path, each red on the build head |
| 4 | **Fits Goal?** | PASS | PD-8 and REQ-005 read as written |
| 5 | **Open Horizons?** | PASS | the operator can pick the expand rule instead |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**: `src/state.rs` gains `keep_chips_whole` and `chip_spans`, run by `on_chat_action` after a typed action, and `Ctrl+U` and the send change as above. `tests/chat.rs` gains four `tx_27_` tests.

**How to roll back**: revert the fix commit; the four tests then fail.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: AC-011 stays Unmet while AC-002, AC-007 and AC-012 do

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-007-context -->
### Context

The coordinator's close ruling says AC-010 and AC-011 become Met on the Z2 round 2 pass, while AC-002, AC-007 and AC-012 stay Unmet for TX-10. AC-011's own Then asks for strict validation to pass and for no row to read `Unmet`. With the three held rows Unmet its second check prints 4, so it cannot be Met honestly. 020.002 met the same case with its ADR-010. The operator is asleep and the order Q110 asks for the sound option.

### Constraints

- A `Met` row names evidence that was actually observed.
- The TX-10 hold is the operator's to lift (question #20).
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: AC-010 turns Met on the round 2 pass, and AC-011 stays `Unmet`, noting that strict validation passes and that its only gap is the three held rows.

**How it works**: AC-011 turns Met on its own once AC-002, AC-007 and AC-012 do, with no other change.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep AC-011 Unmet (chosen)** | the row says what its check prints, as 020.002 did | four Unmet rows where the ruling named three | 9/10 |
| Mark AC-011 Met | matches the ruling's wording | its own check prints 4, so the evidence would be false | 1/10 |

**Why this one**: a Met row on a check that fails is the claim this record exists to prevent.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- every row reads what its check prints.

**What it costs**:
- the unit shows four Unmet rows, all from the one TX-10 hold.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reader counts four open problems where there is one | L | AC-011's cell names the hold as its only gap |
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | AC-011's check prints 4 with the held rows |
| 2 | **Beyond Local Maxima?** | PASS | both readings were weighed |
| 3 | **Sufficient?** | PASS | one status cell |
| 4 | **Fits Goal?** | PASS | the unit stays In Progress either way |
| 5 | **Open Horizons?** | PASS | the row closes with TX-10 |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**: the AC-011 cell in `acceptance-criteria.md`.

**How to roll back**: mark the row Met if the operator rules that the held rows do not count against it.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: The loop feeds the burst detector while a typed line holds the keys, and holds a run from its first fast key

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-04 |
| **Deciders** | The unit orchestrator under the overnight order Q110, revisable by the operator |

---

<!-- ANCHOR:adr-008-context -->
### Context

D8 lifts Codex's `PasteBurst`, a pure state machine its own composer feeds. This crate keeps the draft in the reducer (`src/state.rs`), and T002 names `app.rs` as the place to route a burst. The lifted machine asks its caller for three things this crate has to supply: a clock, a wake one window after the last key, and, in one branch, a retro grab of keys already typed out of the draft. That branch is reached by every run that opens with two characters the machine never holds (non-ASCII), since those land in the draft at once. Unlike the source's composer, most screens here bind their keys and take no text, and the reducer drops a paste there. The crate also builds on the 2021 edition, and the manifest's `license` field changed under Q117 after REQ-012 was written.

### Constraints

- The lifted logic and thresholds stay as the source has them (D8, REQ-002).
- No dependency is added (PD-14, REQ-012).
- A burst must take the chip path of ADR-006, and a lone key must still act as that key.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: `App::feed(msg, now)` in `src/app.rs` runs a message through the detector only while a typed line holds the keys: the chat draft while typing, or an open overlay or menu (the answer draft, the filter, the confirm line). Anywhere else it lets go of anything held, clears the window and hands the message straight to the reducer, so keys that reach the loop together on a list each act. Inside a typed line, a plain character is held or buffered as the lifted decisions say. An Enter inside a run, inside its 120 ms window, or within 8 ms of a plain character (the source's `direct_insert_newline_should_insert`, since a non-ASCII character is in the draft at once) becomes a line feed of the paste. Any other key, a bracketed paste and a non-ASCII character the machine does not hold let the held text go first, so a run keeps its order. A run that falls due reaches the reducer as one `Msg::Paste`, so it is one draft edit, takes the chip path past ten lines and acts as no shortcut or confirm. A lone held key reaches the reducer as that key. While the detector holds something the loop waits one window (9 ms) rather than 250 ms. Each message is stamped with the time the loop took it from its channel, not the time the key was read, so messages queued behind a slow draw share one time. Where the machine asks for a retro grab (`BeginBuffer`), the run is held from that key on and the keys before it stay typed, because only the reducer holds the draft. `App::handle` is unchanged, so tests that drive the reducer key by key keep doing so.

**Also**: the `if let ... &&` chain became a nested `if` for the 2021 edition, and the lifted items became `pub` so an unused one raises no dead-code warning; the file's statement of changes names both. REQ-012 and AC-012 read the freeze as covering dependencies, since the operator set the `license` field under Q117, as 020.002 did for its REQ-011.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Feed in the loop, paste on flush (chosen)** | one place, the reducer stays pure, the chip and the confirm line need no change | a held key waits 9 ms | 8/10 |
| Feed in the event source thread | the clock sits next to the read | the source would need its own timer and send a paste, a wider change to `src/event.rs` | 5/10 |
| Retro grab through the reducer | follows the lifted contract in every branch | a new message that edits the draft from the loop, for the branch a run that opens with non-ASCII characters reaches | 4/10 |
| Feed on every screen (the first build) | one rule everywhere | a run is dropped where no text is taken: keys batched by a link, `tmux send-keys` or a loop behind a draw are lost with no notice (the TX-10 narrow re-review, F2) | 3/10 |

**Why this one**: it keeps the lifted file as it is and changes one caller, and it feeds the detector only where a run can land as text. The narrow re-review's recommended option, taken under Q110.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What it costs**: inside a typed line, a key and a return sent within 8 ms of each other join as a pasted run, as the source has it. On a list they do not: `answers_one_item_in_a_pseudo_terminal` presses `]` and its return together and passes with its original wait. The caller skips the source's `decide_begin_buffer`, so a three-character input-method commit counts as a run and an Enter within 120 ms of it adds a line feed rather than sending. The loop's wake after a batch is held by `tx_10_the_loop_lets_a_lone_held_key_go_on_its_own`.

| Risk | Impact | Mitigation |
|------|--------|------------|
| The reading is taken as the operator's | M | It cites Q110 and the handoff names it |
| A tool that types into a typed line faster than 8 ms a key sees its keys as a paste | L | Only typed lines feed the detector; bracketed paste and slow typing are unchanged |
| Keys batched by a slow link land late or together in a typed line | L | They land as text there, which is what the line takes; on every other screen they pass straight through |
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | the lifted machine needs a caller, and REQ-002 asks for one edit |
| 2 | **Beyond Local Maxima?** | PASS | three placements were weighed |
| 3 | **Sufficient?** | PASS | thirteen lib `tx_10_` tests and one pty test; the fix round's five behaviour tests red first, the two loop and paste guards red under mutation |
| 4 | **Fits Goal?** | PASS | D8, D9 and REQ-012 read as written, REQ-012 as amended under Q117 |
| 5 | **Open Horizons?** | PASS | the retro grab can be added later through the reducer |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**: `src/paste_burst.rs` (new), `src/lib.rs`, `src/app.rs` (`feed`, `flush_burst` and the loop's wait), `tests/pty_smoke.rs` (one `tx_10_` test), `README.md` and `THIRD_PARTY_NOTICES.md`, in `b3eef457f74`. The fix round of the TX-10 narrow re-review adds the release before a non-ASCII character, the typed-line gate (`takes_text`), the direct-insert return check and their tests, and puts the approve pty test's wait back.

**How to roll back**: revert the fix round's commits, then `b3eef457f74`.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->
