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
    recent_action: "Recorded the ClickUp docs check of P1 to P9"
    next_safe_action: "Read X-RateLimit-Reset and send Content-Type in the fetcher"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-014-dr"
      parent_session_id: null
    completion_pct: 100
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

On 2026-12-01 a coordinator's agent checked each fact against the public ClickUp developer docs. It made no API call. No fact is contradicted. A row that is not confirmed stays inferred, and the fallback it names covers it.

| Fact | Status | Source and finding |
|------|--------|--------------------|
| P1 | Confirmed | https://developer.clickup.com/docs/webhooktaskpayloads says `date` is "The date and time when the event ocurred, displayed in Unix time in milliseconds", and its `taskStatusUpdated` example shows `"field": "status"` with `"date": "1642734631523"` as a string |
| P2 | Confirmed for path and shape | https://developer.clickup.com/reference/gettaskstimeinstatus gives `since` as a string, for example `"1604004423494"`, and says the Total time in Status ClickApp must be enabled. The docs do not state that the unit is milliseconds |
| P3 | Not documented | Neither time-in-status page says what `since` means or that it equals the webhook's `date`. If the two differ, both legs enqueue and the bot runs once more, and no status move is lost. An operator compares one real webhook with its poll `since` before relying on the dedupe |
| P4 | Not documented | The bulk time-in-status answer holds `current_status` and `status_history` with no id, and https://developer.clickup.com/docs/webhooks names `{{webhook_id}}:{{history_item_id}}` as the webhook's own idempotency key. A docs page cannot prove a negative, so the second marker stays the design |

P3 is the one fact the shared key rests on that no page states, and its failure costs one extra run, never a lost move.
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

<!-- ANCHOR:adr-002 -->
## ADR-002: The ClickUp poll fetcher

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-01 |
| **Deciders** | the operator, who asked for the fetcher in this phase (2026-12-01), and the 018.014 unit orchestrator |

---

<!-- ANCHOR:adr-002-context -->
### Context

ADR-001 built a poll leg that takes the status entries a fetch returns, but no code read them from ClickUp. The operator chose on 2026-12-01 to build the real fetcher and its cron wiring in this phase. The poller still runs inside the operator-side intake job and never in a bot or a precheck.

### Constraints

- The host-safety rule bars every network call in the build, so every request goes through a fetch the caller passes in and the tests drive it with recorded-shape answers.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: a separate module, `event-poll-clickup.ts`, that reads the workspace's updated tasks and the time each entered its current status, then hands the entries to the poll leg.

| Item | Decision |
|------|----------|
| **Requests** | `GET <base>/team/<team_id>/task` with `page`, `order_by=updated`, `reverse=true`, `subtasks=true`, `include_closed=true` and `date_updated_gt=<cursor>`, then `GET <base>/task/bulk_time_in_status/task_ids` with up to 100 `task_ids`. The base is `https://api.clickup.com/api/v2`. The bulk request also sends `Content-Type: application/json` |
| **Token** | Read from the vault by name, `clickup-api` unless the operator names another, and sent only as the `Authorization` header. It never reaches a file, argv, plist, install record, log line or refusal. The vault entry must hold a personal token that starts `pk_`, because an OAuth token would need a `Bearer` word this header does not send |
| **Team id** | Digits only, 1 to 20 of them. Any other value is refused `intake-poll-team-invalid` before any request |
| **Paging** | At most 5 pages of 100 tasks a pass. A page ends the list when `last_page` is true, or when `last_page` is absent and the page held fewer than 100 tasks. A list still open after 5 pages fails the pass. `last_page` is documented only on the List endpoint, so the short page is the stop signal the team endpoint gives |
| **Timeout and backoff** | Each request has 10 seconds. A 429 is retried up to 3 times. Each wait runs until `X-RateLimit-Reset` when that time lies in the future, at most 60 seconds, else for `Retry-After` seconds, at most 60, else 1, 2 and 4 seconds. On a plan limited to 100 requests a minute a pass that still meets a 429 fails closed and keeps its cursor |
| **Fail closed** | A non-2xx answer, a 429 past the retries, a body that does not parse or has an unexpected shape, a task with no time in status and a failed request all answer `intake-poll-failed` with no detail. Nothing is queued |
| **Cursor** | The largest `date_updated` the pass read, stored per team under the identity's state folder. It is written only after the whole pass succeeded. A first pass with no cursor only records the current time, so a first poll never replays the workspace's history |
| **Where it runs** | Inside the `intake:clickup` job's process, on the cron start that sits beside the bot's event start. That wiring lands with the installer task and the surface turn |

| Fact | Status | Source and finding |
|------|--------|--------------------|
| P5 | Confirmed for path, `page` from 0, 100 a page and `date_updated_gt` in milliseconds | https://developer.clickup.com/reference/getfilteredteamtasks: "Responses are limited to 100 tasks per page." and "Filter by date updated greater than Unix time in milliseconds." Its answer lists only `tasks`. `last_page` is documented only on the List endpoint, https://developer.clickup.com/reference/gettasks, so on the team endpoint a page of fewer than 100 tasks is the real end of the list and `last_page` is read only when present. A last page of exactly 100 costs one more empty page request |
| P6 | Confirmed for shape | https://developer.clickup.com/reference/getfilteredteamtasks gives `id` and `date_updated` as strings, for example `"1567780450202"`. The unit of `date_updated` is not stated, and it matches the milliseconds of the `date_updated_gt` filter |
| P7 | Confirmed | https://developer.clickup.com/reference/getbulktaskstimeinstatus: "You can include up to 100 task ids per request", one `task_ids` parameter per id, and the answer is keyed by task id with `current_status.status` and `current_status.total_time.since`. The page marks `Content-Type: application/json` as a required header, so the bulk request sends it |
| P8 | Confirmed | https://developer.clickup.com/docs/authentication: "Add the token to the header: `Authorization: {personal_token}`", while an OAuth token needs `Bearer`. So the `clickup-api` vault entry must hold a personal token that starts `pk_`, never an OAuth access token |
| P9 | 429 confirmed, `Retry-After` not documented | https://developer.clickup.com/docs/rate-limits: "If you exceed the rate limit, the API returns a `HTTP 429` status code", with the headers `X-RateLimit-Limit`, `X-RateLimit-Remaining` and `X-RateLimit-Reset`, the reset "in Unix timestamp format". The limit is per token per minute: 100 on the Free, Unlimited and Business plans, 1,000 on Business Plus and 10,000 on Enterprise. So a 429 first waits until `X-RateLimit-Reset` when it lies in the future, at most 60 seconds, then `Retry-After`, then 1, 2 and 4 seconds |

The same docs check covered P5 to P9 on 2026-12-01 and contradicted none.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **A separate fetcher module behind an injected fetch** | Every test drives it with recorded shapes, and no test can reach the network | The provider shapes stay inferred until checked | 8/10 |
| One time-in-status request per task | Simpler requests | Up to 500 requests a pass against ClickUp's rate limit | 3/10 |
| Polling inside the bot as a precheck | No intake change | The bot would hold the token and poll, which the phase bars | 1/10 |

**Why this one**: it keeps the token and the network inside the intake and keeps every test offline.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- A lost webhook is found by the next pass without a new actor.
- A failed pass loses nothing because the cursor stays.

**What it costs**:
- At most 10 requests a pass, five list pages and five bulk requests.
- One cursor file per team.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A provider shape differs from P5 to P9 | M | The pass fails closed with `intake-poll-failed`, so nothing runs on a misread answer |
| More than 500 tasks change between two passes | L | The pass fails and the cursor stays, so the operator sees the refusal rather than a silent gap |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | ADR-001's poll leg takes the status entries a fetch returns, and no code read them from ClickUp, so the fetcher is what makes the leg run. |
| 2 | **Beyond Local Maxima?** | PASS | Three alternatives were scored, a per-task time-in-status request, polling inside the bot and the injected-fetch module. |
| 3 | **Sufficient?** | PASS | The request shapes, the paging bound, the retry rule, the fail-closed answer and the cursor cover one pass end to end. |
| 4 | **Fits Goal?** | PASS | The poller runs inside the operator-side intake and its token is a vault name, which is what the phase requires. |
| 5 | **Open Horizons?** | PASS | A second provider field costs one more confirmation row and no new module. |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `event-poll-clickup.ts` is the new module, and its test file drives it with recorded-shape answers.
- The `intake:clickup` job's cron wiring lands later, with the installer task and the surface turn.

**How to roll back**: delete the module and its tests. The poll leg and its key stay, so nothing else needs a revert.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---
