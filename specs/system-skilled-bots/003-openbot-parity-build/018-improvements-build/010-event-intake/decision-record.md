---
title: "Decision Record: Phase 10: event-intake"
description: "The adapter table for the ClickUp, GitHub and Linear intake, and the event key, seen marker and answer shapes the build fixed."
trigger_phrases:
  - "event intake decision record"
  - "intake adapter table"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
    last_updated_at: "2026-12-01T09:00:00Z"
    last_updated_by: "018-010-orchestrator"
    recent_action: "Recorded the adapter table and the intake shapes"
    next_safe_action: "Build event-adapters.ts from ADR-001"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-010-dr"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 10: event-intake

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The adapter table for the three providers

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-01 |
| **Deciders** | the 018.010 unit orchestrator |

---

<!-- ANCHOR:adr-001-context -->
### Context

The intake serves three providers from one listener. It verifies each provider's signature over the raw bytes, checks a signed timestamp where the provider sends one and dedupes on a domain-event key. The plan required the three signing docs and GitHub's redelivery doc to be read first. Those pages decide the header names, the id that survives a redelivery and the payload cap.

### Constraints

- The build runs under a host-safety rule that bars every network call, so no provider page was fetched in this build.
- The table recorded each provider's documented webhook contract as the orchestrator knew it. On 2026-12-01 the coordinator checked the facts against the live provider docs, and the confirmation table under the adapter table marks each one confirmed or unconfirmed. The workers stayed offline.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: one adapter row per provider, so the intake reads a provider's event name, event id, signature header, timestamp rule, body limit and prompt fields from a single table entry.

**How it works**: the table below is the whole contract, and every provider-specific path the intake reads comes from it.

| Provider | Event name | Event id | Signature header | Signed timestamp and tolerance | Body limit | Prompt fields |
|----------|------------|----------|------------------|-------------------------------|------------|---------------|
| clickup | body field `event`, such as `taskStatusUpdated` | `<webhook_id>:<history_item_id>`, from body fields `webhook_id` and `history_items.0.id` | `X-Signature`, the lower-case hex HMAC-SHA256 of the raw body under the webhook secret | none, so the seen marker is the replay defence | 1048576 bytes | `event`, `task_id` |
| github | header `X-GitHub-Event`, such as `pull_request` | header `X-GitHub-Delivery`, a GUID that a redelivery keeps | `X-Hub-Signature-256`, `sha256=` then the lower-case hex HMAC-SHA256 of the raw body | none, so the seen marker is the replay defence | 1048576 bytes | `event`, `action` |
| linear | body field `type`, such as `Issue`. The `Linear-Event` header is not signed, so it is ignored | header `Linear-Delivery` | `Linear-Signature`, the lower-case hex HMAC-SHA256 of the raw body | body field `webhookTimestamp` in UNIX milliseconds, inside the signed body, refused `intake-timestamp-stale` when it is more than 60 seconds from the listener's clock either way | 1048576 bytes | `event`, `action`, `url` |

The request's idempotency key is `<provider>:<event id>`, so a ClickUp key reads `clickup:<webhook_id>:<history_item_id>`. The prompt fields are top-level fields of the parsed body plus `event`, which holds the event name, and they reach the request prompt only through `renderEventFields`. GitHub documents a 25 MB payload cap, and the intake refuses anything over 1048576 bytes with HTTP 413, a deliberate tighter limit for a bot trigger.

Each fact below was checked by the coordinator against the live provider docs on 2026-12-01. A row marked unconfirmed stays inferred. The coordinator passed the page names and quotes, not full URLs, so the source names the host and page.

| Fact | Status | Source and finding |
|------|--------|--------------------|
| G1 | Confirmed | docs.github.com, Best practices for using webhooks: "If you request a redelivery, the `X-GitHub-Delivery` header will be the same as in the original delivery." |
| G2 | Confirmed | docs.github.com, Validating webhook deliveries: `X-Hub-Signature-256` is `sha256=` and an HMAC-SHA256 hex digest. The docs do not say lower case, and the adapter accepts either case |
| G3 | Unconfirmed | The docs do not say whether the event name ever appears in the body |
| G4 | Unconfirmed | The docs do not say whether a redelivery's body is byte-identical to the original |
| C1 | Confirmed | ClickUp developer docs, webhook signature: `X-Signature` is the hex HMAC-SHA256 of the raw body |
| C2 | Confirmed | ClickUp developer docs, webhooks: "If available, a `history_items` array will describe the event", and ClickUp's own idempotency key is `{{webhook_id}}:{{history_item_id}}`. The event id here holds both parts, and dropping `webhook_id` fails `WF-09 clickup` |
| C3 | Unconfirmed | The docs do not say which events, such as `taskDeleted`, carry no `history_items` |
| C4 | Unconfirmed | The docs do not state the retry policy or whether repeated 4xx answers suspend a webhook |
| L1 | Confirmed | Linear developer docs, webhooks: `Linear-Signature` is the hex HMAC-SHA256 of the raw body |
| L2 | Confirmed | Linear developer docs, webhooks: `webhookTimestamp` is in milliseconds, and the docs recommend checking it is within a minute |
| L3 | Partly confirmed | Linear developer docs, webhooks: the `Linear-Delivery` and `Linear-Event` header names are confirmed. Whether a retry keeps `Linear-Delivery` is not stated. Linear's own sample shows the header `Issue` over a body with `type: Comment`, so the two can differ. The adapter reads the event name from the signed body `type`, so a bot's Linear event names must match the body `type` |
| L4 | Confirmed | Linear developer docs, webhooks: `url` and `action` are top-level body fields |

**The GitHub gate (Q050)**: `github` may not join `EVENT_SOURCES` until its dedupe key includes a digest of the signed body. G3 and G4 are not stated, so the digest is the only key part the signature protects.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One adapter table, marked inferred until a reviewer checks the live pages** | Every provider's contract sits in one place and the open gap is visible | The table carries known risk until a reviewer confirms it | 8/10 |
| Fetching the pages at build time | The table would be confirmed on the day it was written | The host-safety rule bars network calls | 2/10 |
| A hash of the body as the key | No per-provider id parsing | A re-sent event with a changed body would run twice | 3/10 |

**Why this one**: fetching was impossible under the host-safety rule, and a body hash breaks dedupe for any event whose body changes. The parked check sits on the table itself, so a reviewer closes it before the adapters ship.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- Every provider's contract sits in one table, so the adapter file is a direct transcription of it.
- The two open questions carry an impact grade and a closing check, so neither is lost.

**What it costs**:
- G3, G4, C3, C4 and the retry half of L3 stay unconfirmed. Mitigation: each is marked in the confirmation table, and each fails closed or costs at most one duplicate run.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| GitHub's redelivery keeps `X-GitHub-Delivery` | L | Confirmed by G1, so an honest redelivery meets its marker |
| GitHub's and Linear's delivery id and event name are unsigned headers, so a holder of one signed body can replay it under a fresh delivery id. GitHub's seen marker stops an honest redelivery and nothing more, and Linear's 60 second signed timestamp bounds its replay window. ClickUp's name and id both come from the signed body, so its marker is a real replay defence (Q050) | H | `github` stays out of `EVENT_SOURCES` until its key includes a digest of the signed body, and Linear reads its event name from the signed body |
| Linear may give a retry a new `Linear-Delivery` | L | The 60 second window refuses a late replay, and a retry inside it is rare |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The intake cannot read a provider event without these paths. |
| 2 | **Beyond Local Maxima?** | PASS | Two alternatives were scored, page fetching and a body hash. |
| 3 | **Sufficient?** | PASS | Seven columns cover the signature, the timestamp, the event id and the prompt fields. |
| 4 | **Fits Goal?** | PASS | This is the first build step the record hands to the implementation. |
| 5 | **Open Horizons?** | PASS | A fourth provider costs one more row. |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `event-adapters.ts` holds one row per provider, in the table's order and with the table's values.
- The signature check, the timestamp check and the id read each take their path from the row.

**How to roll back**: delete `event-adapters.ts`. The rows live only there, so nothing else needs a revert.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: The event key, the seen marker and the intake answers

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-01 |
| **Deciders** | the 018.010 unit orchestrator |

---

<!-- ANCHOR:adr-002-context -->
### Context

The build fixed the key, the seen marker and every listener answer. A wrong marker shape loses dedupe across a restart, and a wrong answer shape breaks a caller that reads it. The retention knob had no owner before this record.

### Constraints

- The seen marker is the replay defence for `clickup`, whose event name and id come from the signed body. For `github` it stops an honest redelivery and nothing more, because its delivery id is an unsigned header (Q050).
- A marker written by an older build has to stay readable, so an upgrade needs no migration.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: the five shapes below, each fixed for this build.

- The adapter row builds the event id, so `request-record.ts` keeps deriving the key as `<source>:<event id>` and gains no key function of its own.
- The seen marker file stays named by `eventDigest(workflowId, idempotencyKey)` under `requests/seen/`. Its text becomes one JSON object `{"requestId", "source", "seenAt"}` and a newline, where `seenAt` is the request's `enqueuedAt`. A marker in the older form, one request id line, reads as source unknown and is never pruned.
- `retention.seenMarkerDays` in `bots/config.json` is a positive integer and defaults to null. Null keeps every marker. A prune removes only a marker whose source signs a timestamp, today `linear`, and whose `seenAt` is older than that many days.
- The prune runs once, when the listener starts. A kept-alive listener therefore prunes again only when it restarts, which is safe because a pruned `linear` marker is older than its 60 second replay window.
- The listener binds 127.0.0.1 only. `GET /healthz` answers 200 `{"ok":true}`. A handled event answers 200 `{"ok":true,"provider","event","bots":[{"botId","outcome","requestId"}]}`, where `outcome` is `enqueued`, `duplicate`, `paused` or `disabled`, and an empty `bots` list means the event was filtered. A refusal answers `{"ok":false,"reason"}`: 413 `intake-body-too-large`, 401 `intake-signature-invalid`, 401 `intake-timestamp-stale`, 400 `intake-body-invalid`, 400 `intake-event-invalid`, 404 `intake-not-found`, 405 `intake-method-not-allowed` and 500 `intake-enqueue-failed`.
- Only `clickup` is an event start source a bot can declare today, so a GitHub or Linear event is verified and then answered as filtered until a later phase adds those sources.

**How it works**: the adapter hands over the event id and everything downstream derives from it. The marker writer records the source beside the request id, and the listener maps each intake outcome to the reason string above.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One marker folder with a source field** | One prune reads every marker | Each marker carries three fields instead of one | 8/10 |
| A second marker folder per source | The source is visible in the path | One prune has to read every folder | 5/10 |

**Why this one**: a second marker folder per source was rejected, because one folder and a source field let one prune read every marker.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- One prune pass reads every marker and skips the sources that sign no timestamp.
- Every listener answer is fixed, so a caller can rely on `ok`, `reason` and `bots`.

**What it costs**:
- Older markers are never pruned. Mitigation: they read as source unknown and stay until an operator deletes them.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A prune on a clock that jumps removes a marker inside the window | L | Only `linear` markers are pruned, and a lost marker costs one duplicate run |
| A caller reads `bots` as always non-empty | M | An empty list is documented here as filtered |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Dedupe, retention and the caller contract all need one fixed shape. |
| 2 | **Beyond Local Maxima?** | PASS | The second marker folder was scored and rejected. |
| 3 | **Sufficient?** | PASS | Three marker fields and one retention knob cover the replay and prune needs. |
| 4 | **Fits Goal?** | PASS | The shapes bound the listener, which is the last build step. |
| 5 | **Open Horizons?** | PASS | A source that later signs a timestamp joins the prune without a format change. |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `request-record.ts` keeps its key derivation, and the seen marker writer emits the three-field object.
- `bots/config.json` gains `retention.seenMarkerDays`, and the listener returns the answers listed above.

**How to roll back**: restore the one request id line marker text and remove `retention.seenMarkerDays` from `bots/config.json`. Markers already on disk in either form keep reading, so no data change is needed.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---
