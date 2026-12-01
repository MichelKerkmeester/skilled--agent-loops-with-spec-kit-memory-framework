---
title: "Decision Record: Phase 14: trigger-extensions"
description: "The key the webhook leg and the poll leg share, the second seen marker and the reconcile cadence."
trigger_phrases:
  - "trigger extensions decision record"
  - "poll reconcile shared key"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/014-trigger-extensions"
    last_updated_at: "2026-12-01T12:30:00Z"
    last_updated_by: "018-014-orchestrator"
    recent_action: "Recorded the shared key"
    next_safe_action: "Build the poll leg from ADR-001"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-014-dr"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 14: trigger-extensions

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The key the webhook leg and the poll leg share

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-01 |
| **Deciders** | the 018.014 unit orchestrator |

---

<!-- ANCHOR:adr-001-context -->
### Context

The intake's ClickUp webhook leg keys a request on `clickup:<webhook_id>:<history_item_id>`, read from the signed body fields `webhook_id` and `history_items.0.id`. That key and its seen marker are the event intake's contract and stay as they are.

A polling reconcile leg must find a status move whose webhook was lost and enqueue it under a key the webhook leg also wrote, so one status move becomes one request whichever leg sees it first.

A poll reads ClickUp's REST API. As the orchestrator knows that API, `GET /api/v2/task/{task_id}/time_in_status` returns the task's current status with `current_status.total_time.since`, the time the task entered that status in UNIX milliseconds as a string. No poll endpoint returns a webhook id or a history item id.

### Constraints

- The build runs under a host-safety rule that bars every network call, so no ClickUp page was fetched, and the facts are marked in the confirmation table below.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: a second seen marker keyed on the entry into a status, beside the event intake's key, which stays.

**How it works**: the table below is the whole contract, and both legs build the shared key from the fields it names.

| Item | Decision |
|------|----------|
| **Field that identifies one entry into a status** | The time the task entered the status, in UNIX milliseconds, beside the task id. The webhook leg reads body `task_id` and `history_items.0.date` of a `taskStatusUpdated` event whose `history_items.0.field` is `status`. The poll leg reads the task id and `current_status.total_time.since` |
| **Can the poll rebuild the event intake's key** | No. A poll returns no `webhook_id` and no history item id, so `clickup:<webhook_id>:<history_item_id>` cannot be rebuilt from it |
| **Shared key** | `clickup:status:<task_id>:<entered_ms>`. The poll leg's request uses event id `status:<task_id>:<entered_ms>`, so its idempotency key is this key, and its seen marker is the status-entry marker `eventDigest(<bot id>, <shared key>)` |
| **The event intake's key** | Stays `clickup:<webhook_id>:<history_item_id>`. The webhook leg still enqueues its request under it |
| **Second marker** | For a status entry the webhook leg first creates the status-entry marker exclusively, then enqueues under the event intake's key. A marker that already exists answers `duplicate` and enqueues nothing. The poll leg enqueues under the shared key, so in either order one status move yields one request and one duplicate |
| **Task id and time shape** | A task id is 1 to 64 letters, digits, underscores or hyphens. A time is a string of digits or a whole number. An entry outside either shape gets no status-entry marker on the webhook side and is skipped on the poll side |
| **Which bots the poll reconciles** | Only a bot whose routine holds one cron start beside one ClickUp event start. The webhook leg creates the status-entry marker for every bot the event matches, so a bot that later declares a cadence never runs an entry twice |
| **Reconcile cadence** | The cron start beside an event start is when the operator-side intake polls. It never runs the bot by itself, and the bot's trigger stays the event start |
| **Credential** | The ClickUp API token is read from the vault by name, `clickup-api` unless the operator names another. It is never a value in a file, argv or plist |

Each fact below is inferred from the orchestrator's knowledge of the ClickUp API, and no page was fetched in this build. A row marked unconfirmed stays inferred.

| Fact | Status | Source and finding |
|------|--------|--------------------|
| P1 | Unconfirmed | A `taskStatusUpdated` webhook carries `history_items.0.date`, the change time in UNIX milliseconds as a string, as the ClickUp webhook samples show it |
| P2 | Unconfirmed | `GET /api/v2/task/{task_id}/time_in_status` returns `current_status.total_time.since` in UNIX milliseconds as a string, and needs the Total time in Status ClickApp |
| P3 | Unconfirmed | `current_status.total_time.since` equals the `history_items.0.date` of the webhook for the same entry. If the two differ, both legs enqueue and the bot runs once more. No status move is ever lost |
| P4 | Unconfirmed | No ClickUp poll endpoint returns a webhook id or a history item id |

A coordinator with network access checks P1 to P4 against the live ClickUp docs before the poll leg runs against a real workspace.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **A second status-entry marker beside the event intake's key** | Both legs can build it, and the event intake's key and tests stay | It rests on P3 until a reviewer confirms it | 8/10 |
| Rebuild the event intake's key from the poll | One marker | A poll returns neither id, so it cannot be built | 1/10 |
| Key status events on the entry time instead of the history item id | One marker for status events | It changes the merged event intake contract and its key tests | 3/10 |
| A digest of the polled task | No timestamp needed | A webhook body and a poll answer differ in shape, so the digests never meet | 2/10 |

**Why this one**: the only key both legs can build without changing the event intake's contract.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- A lost webhook is recovered by the next poll and a seen one is never run twice.
- The event intake's key and its tests stay.

**What it costs**:
- One more marker file per status entry per bot, kept as the event intake keeps its ClickUp markers.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| P3 false | M | One extra run, never a lost one, and the confirmation row names the check |
| A task with no `history_items` | L | It gets no status-entry marker and keeps the event intake's dedupe |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The poll leg cannot rebuild the event intake's key, so one status move needs a second marker. |
| 2 | **Beyond Local Maxima?** | PASS | Three alternatives were scored, a rebuilt key, an entry-time key and a task digest. |
| 3 | **Sufficient?** | PASS | The shared key, the marker order and the two field shapes cover both legs. |
| 4 | **Fits Goal?** | PASS | This is the first build step the record hands to the poll leg. |
| 5 | **Open Horizons?** | PASS | A second polled field costs one more row in the table. |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `event-intake.ts` gains the poll leg, which builds `clickup:status:<task_id>:<entered_ms>` and enqueues under it.
- The webhook leg creates the status-entry marker before it enqueues under the event intake's key.

**How to roll back**: delete the poll leg and the status-entry marker write. The event intake's key and its markers stay, so nothing else needs a revert.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---
