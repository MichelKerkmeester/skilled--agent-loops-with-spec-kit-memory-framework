---
title: "Decision Record: Phase 4: channel-history-system"
description: "The design of the channel history system: the conversation key, storage, render at dispatch, the cut, memory, reset, retention, listing, search, groups, isolation and what each reference contributes."
trigger_phrases:
  - "channel history decision record"
  - "channel conversation key"
  - "render at dispatch"
  - "conversation reset keeps memory"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/004-channel-history-system"
    last_updated_at: "2026-12-05T17:40:00Z"
    last_updated_by: "design-step"
    recent_action: "Recorded the eleven design decisions of the channel history system"
    next_safe_action: "Write the red test per transport (tasks.md T005 to T009)"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/conversation.ts"
      - ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "design-004-channel-history-system"
      parent_session_id: null
    completion_pct: 10
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 4: channel-history-system

<!-- SPECKIT_LEVEL: 3 -->
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

Paths below are relative to `.skilled/skills/system-skilled-bots/` unless they start with `specs/` or `.skilled/`. Every `file:line` in our code was read on 2026-12-05 at commit `6d3dd09fd12`. Reference paths are under `specs/system-skilled-bots/context/`. The operator's ruling is Q141 in the parent `decision-record.md`: "yes we need a proper history system similar to openbots, grokbot, codex dots, hermes, etc".

---

<!-- ANCHOR:adr-001 -->
## ADR-001: One conversation per chat, keyed by channel, chat id and thread id

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004, against Q141 |

---

<!-- ANCHOR:adr-001-context -->
### Context

A network chat has no conversation today. The four transports render the inbound text alone with `renderChannelBlock(CHANNEL, rest)` (`runtime/lib/channel-telegram.ts:582`, `runtime/lib/channel-slack.ts:593`, `runtime/lib/channel-signal.ts:463`, `runtime/lib/channel-whatsapp.ts:497`) and enqueue with `delivery` but no `conversationId` (`runtime/lib/channel-telegram.ts:585-597`). A conversation file id must be a safe path segment, `^[A-Za-z0-9][A-Za-z0-9._-]*$` without `..` (`runtime/lib/state-root.ts:105`, `runtime/lib/state-root.ts:285-287`, enforced at `runtime/lib/conversation.ts:102`). Raw chat ids do not fit it: a Signal group id carries the `group:` prefix (`runtime/lib/channel-signal.ts:71`) and a phone number starts with `+` (`runtime/lib/channel-whatsapp.ts:1008`).

### Constraints

- The id must pass `isSafeSegment`, so it can be a file name, and the same chat must always map to the same id.
- Two chats must never map to one id, even when their ids differ only in characters the segment rule forbids.
- Slack threads exist on the platform, and the Slack transport already threads a run's own messages with `thread_ts` (`runtime/lib/channel-slack.ts:21`, `runtime/lib/channel-slack.ts:948`), but its inbound mapping reads no `thread_ts` (`runtime/lib/channel-slack.ts:648-662`).
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: the conversation id is `<channel>-<readable chat part>-<hash>`, built from the channel, the chat id and, on Slack and Telegram, the thread id of the inbound message.

**How it works**: the readable part is the chat id, then `-t` and the thread id when one is present, with every character outside `[A-Za-z0-9._-]` written as `_` and the result cut to 48 characters. The hash is the first 10 hex characters of the SHA-256 of `channel`, `chatId` and `threadId` joined by a NUL byte, so two chats that sanitize alike still get two ids. Slack reads `thread_ts` from the inbound event and Telegram reads `message_thread_id` when the message is a topic message. Signal and WhatsApp have no threads, so their id is channel plus chat. The terminal keeps `terminal-<osUser>` (`runtime/lib/channel-terminal.ts:143-145`) and `bots chat --conversation <name>` keeps its name, so no stored conversation moves. The reply to a threaded message is delivered into the same thread, so the history and what the person sees agree; the reply target is the request's `delivery` (`runtime/lib/runner.ts:1050`), which gains the thread.

**Amendment at build review**: one Slack case maps a thread back to the chat. When a person replies under a message this host posted in the chat itself (a receipt, a reply or a run's first message), the reply continues the chat, so it is stored in the chat's own conversation and still answered in that thread (`runtime/lib/channel-queue.ts` `postedOutsideThread`, `runtime/lib/channel-slack.ts`). The host knows its own posts from the send queue, so a queue entry pruned since the send makes the reply a thread conversation of its own again. A thread a person starts under their own message stays its own conversation.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Readable part plus hash** | A listing names the chat; no collision; no lookup table | Ids are long | 9/10 |
| Hash only | Short, collision-free | A listing shows nothing a person recognises | 6/10 |
| Sanitized chat id only | Readable | `group:a+b` and `group_a_b` collide into one file | 3/10 |
| A side table mapping chat to a minted UUID (OpenBot destination row, Codex UUIDv7) | Stable even if the chat id changes | A second file to keep in step with the first; a lost table orphans every conversation | 5/10 |

**Why this one**: the id is computed from the event alone, so no second record can drift from the file, and the readable part lets `--list` name the chat.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- Every inbound message of one chat or one thread lands in one file, and two chats never share one.

**What it costs**:
- Slack and Telegram inbound parsing grows a thread field, and the delivery string grows a thread part. Mitigation: a conformance test per transport pins the inbound field and the outbound thread.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A platform changes a chat id (Telegram moves a group to a supergroup and gives it a new id) | M | The old file stays readable and listed; the chat starts a new conversation, which is the honest result |
| A thread reply without a thread in the delivery lands in the channel root | M | The Slack and Telegram tests assert the reply carries the inbound thread |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | No key exists for a network chat today (`runtime/lib/channel-telegram.ts:585-597`) |
| 2 | **Beyond Local Maxima?** | PASS | Four options weighed above |
| 3 | **Sufficient?** | PASS | One pure function of the event, no table |
| 4 | **Fits Goal?** | PASS | Q141 asks for history per chat |
| 5 | **Open Horizons?** | PASS | A new transport adds a channel name and nothing else |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: one exported function that builds the id from channel, chat and thread.
- `runtime/lib/channel-slack.ts` and `runtime/lib/channel-telegram.ts`: read the inbound thread and pass it to the id and to the delivery.

**How to roll back**: revert the commit; the files written under the new ids stay on disk and are listed, and no run reads them.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: Store channel history on the terminal chat's append path

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-002-context -->
### Context

The terminal already stores a conversation: `prepareHumanMessage` checks the address, the secret and the prompt bound without writing (`runtime/lib/conversation.ts:576-629`), the transport appends the human line (`runtime/lib/channel-terminal.ts:353-357`) and enqueues with `conversationId` (`runtime/lib/channel-terminal.ts:360-372`), and the drain appends the one bot reply for any request that carries a `conversationId` (`runtime/lib/request-drain.ts:216-234`). The file is one JSON message per line at mode 0600, never rewritten, read by skipping and counting bad lines (`runtime/lib/conversation.ts:1-11`, `runtime/lib/conversation.ts:283-362`).

### Constraints

- The nine-key message record and its schema version 1 stay as they are (`runtime/lib/conversation.ts:57-67`, `runtime/lib/conversation.ts:85`); an unknown key is refused (`runtime/lib/conversation.ts:196-197`).
- A message that holds a stored secret literal must never reach the file (`runtime/lib/conversation.ts:563-574`).
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: the four network transports take the terminal's path unchanged: `prepareHumanMessage`, `appendMessage`, then `enqueueFromCheckout` with `conversationId`, so the drain's existing `appendReply` stores the reply.

**How it works**: only an addressed message that starts a run is stored, with its `@bot` prefix kept as the terminal keeps it (`runtime/lib/conversation.ts:444-451`) and `by` set to the linked actor. The human message id is `<channel>:<platform message id>` and the request's event id is that message id, so the request's idempotency key `chat:<message id>` (`runtime/lib/request-record.ts:123-126`) names the message it answers and no request field is added. A message the secret check refuses gets the refusal as its reply and leaves no line. Unaddressed chatter, a stranger's message and an approval answer are never stored, because each leaves the pipeline before the run branch (`runtime/lib/channel-telegram.ts:571-580`, `runtime/lib/channel-signal.ts:331-340`).

**Amendment at build**: the design named the message id `msg-<channel>-<platform message id>`. The build uses `<channel>:<platform message id>` (`storeChannelMessage` in `runtime/lib/conversation.ts`) because that string is the event id each transport already sent, so the idempotency key stays `chat:<channel>:<platform id>`, existing request ids and the redelivery dedupe are unchanged, and the drain still finds the message from the key.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **The terminal's append path** | No new store, format or reader; the reply append already exists | Each transport takes three more calls | 9/10 |
| SQLite thread index beside the files (Codex `state_5.sqlite`, Hermes `state.db`) | Fast search and listing | A second store that can disagree with the file; a native dependency | 3/10 |
| One file per participant inside a conversation folder (the per-person split `history-openbot.md` proposes) | Group view is a merge | A group chat is one shared room on the platform, so splitting it hides what everyone can see; OpenBot itself answers a group with one shared transcript (`OpenBot-main/api/openapi/conversations.yaml:684-687`) | 4/10 |

**Why this one**: the store, its reader and the reply append already exist and are tested (`runtime/tests/conversation.vitest.ts:150-211`); the gap is only that four callers never call them.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- A network chat exchange can be read back with `bots chat <id> --transcript --conversation <id>`.
- A channel request carries `conversationId`, so the dispatch budget gives way from its oldest message instead of refusing it as `prompt-over-budget` (`runtime/lib/runner.ts:1470`, `runtime/lib/dispatch.ts:412-442`).

**What it costs**:
- A channel message now passes the secret check and the prompt bound before it is queued. Mitigation: the refusal is the chat's reply, as the terminal prints it.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A redelivered event appends a second human line | M | The seen record is written before acknowledge (`runtime/lib/channel-telegram.ts:610`) and the request is idempotent by message id; a test sends one event twice and counts one line |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | `grep -c 'appendMessage('` prints 0 for all four transports (spec Measured Behavior) |
| 2 | **Beyond Local Maxima?** | PASS | A second store and a per-person split were weighed |
| 3 | **Sufficient?** | PASS | Reuses existing exports only |
| 4 | **Fits Goal?** | PASS | Fable item 1.3 names exactly this path |
| 5 | **Open Horizons?** | PASS | Compaction or an index can be added over the same file later |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- The run branch of each network transport calls `prepareHumanMessage` and `appendMessage` and passes `conversationId` to `enqueueFromCheckout`.

**How to roll back**: revert the transport commits; stored files stay readable and nothing appends to them.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: Render the conversation block at dispatch, in the drain, just before the run

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-003-context -->
### Context

The terminal renders the block when the message arrives, inside `prepareHumanMessage` (`runtime/lib/conversation.ts:613-615`), and that string becomes the request prompt (`runtime/lib/channel-terminal.ts:367`), which the drain passes straight to the run (`runtime/lib/request-drain.ts:399-408`). The reply lands later, in the same drain pass (`runtime/lib/request-drain.ts:216-234`). So a message queued behind a running one carries a block frozen before that run's reply existed. A network chat makes this common: a person sends two messages while the first run works.

### Constraints

- A run answers its own message, so its block must end with that message.
- A run must not see a message sent after its own, or it answers a question it was not asked.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: the drain renders the block from the file immediately before `run(...)` at `runtime/lib/request-drain.ts:399`, for every queued request with a `conversationId`; the send-time block stays in the request as the record of what was asked and as the fallback.

**How it works**: the drain reads the conversation file, finds the request's own message by id, and builds the block from every message before it in file order, plus every bot message after it, then the request's message last. Human messages after it are left out. In a file `h1, h2, b1`, the run for `h2` sees `h1, b1, h2`. When the message is no longer in the file, because a reset or a delete removed it, the run uses the stored send-time block and the drain appends no reply, so a cleared conversation does not regain a line. The terminal moves to the same rule, so both paths behave alike. A resumed request keeps its parked prompt (`runtime/lib/runner.ts:1490-1492`).
**Amendment at build review**: the order rule needs the drain to run a conversation's requests in send order. It takes the inbox by `enqueuedAt` and breaks a same-millisecond tie by each message's place in the conversation file. A conversation with an earlier request that is running, not yet due or deferred in the current pass holds every later request of it in the inbox, so a line never runs before an earlier line of its chat. A reply is appended only while the run's own message still stands, checked again just before the append, and that append never creates the file.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Render in the drain, target last, later humans excluded** | A queued message sees every reply that landed before its dispatch; no future text leaks back | One extra file read per chat run | 9/10 |
| Render at send (today) | No change | A queued message never sees the reply ahead of it (Fable 1.3) | 2/10 |
| Park mid-run messages and run them as one follow-up turn (OpenBot `queue.ts:12-16`) | Three quick corrections become one run | Breaks the one-message-one-run contract (`ARCHITECTURE.md:87`) and the per-event idempotency of requests | 4/10 |
| Steer a running turn (Codex `turn_input.rs:336-355`) | The running reply hears the correction | A headless CLI run takes its prompt once; there is no channel into it | 1/10 |

**Why this one**: it is the smallest change that makes a queued message see the run ahead of it, and it keeps one run per message.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- The second of two quick messages is answered with the first answer in view.

**What it costs**:
- When two bots answer in one chat at once, a run sees only the replies already appended at its own dispatch. Mitigation: documented as the guarantee; nothing waits on another run.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The order rule puts a late bot reply before an earlier human line | L | A test pins `h1, h2, b1` rendering as `h1, b1, h2` for the run of `h2` |
| A file read fails at dispatch | M | The stored send-time block is used, as on a reset |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | `runtime/lib/request-drain.ts:408` passes the send-time prompt |
| 2 | **Beyond Local Maxima?** | PASS | Park, steer and send-time weighed |
| 3 | **Sufficient?** | PASS | One render call in one place |
| 4 | **Fits Goal?** | PASS | Named in the 004 brief and in Fable 1.3 |
| 5 | **Open Horizons?** | PASS | A later compaction would render at the same point |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: a render function that takes the file's messages and the target message id.
- `runtime/lib/request-drain.ts`: call it before `run(...)` and pass the block as the queued prompt; skip `appendReply` when the target is gone.

**How to roll back**: revert the drain change; requests still carry the send-time block, so the old behaviour returns with no data change.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: Keep the 40 message and 8,000 character cut, and say what was left out

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-004-context -->
### Context

The block holds the newest 40 messages within 8,000 characters of rendered lines (`runtime/lib/conversation.ts:34-38`, `runtime/lib/conversation.ts:494-510`), keeps the end of a cut message (`runtime/lib/conversation.ts:468-487`) and the dispatch budget of 32,000 characters cuts the oldest line first (`runtime/lib/dispatch.ts:371`, `runtime/lib/dispatch.ts:412-442`). Fable advised fixing item 1.3 first and measuring whether the cut hurts before adding compaction (`specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/fable-review.md:146`). The block says nothing when older messages were cut, so a bot asked about one may invent it.

### Constraints

- No second model call per chat run.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: keep both bounds, and when the cut leaves out older messages, the line after the label reads `[N earlier messages not shown. If asked about one, say you can no longer see it.]`.

**How it works**: the count is the messages in the file before the target that the bound dropped. The pattern is OpenBot's honest truncation note (`OpenBot-main/agent-claude-sdk/src/replay.py:159-167`), written fresh in our own words, so nothing is lifted.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keep the cut, add the note** | Deterministic; the bot knows it lacks context | Older context is still lost | 8/10 |
| Token-budget replay of the whole thread with the first message pinned (OpenBot `replay.py:56`, `replay.py:270-280`) | Much more context | A chat channel runs for months, so its first message is not the task; 100,000 tokens exceeds our 32,000 character prompt budget | 3/10 |
| Compaction appended as a record (Codex `rollout_reconstruction.rs:62-70`) | Long memory in a bounded block | A second model call per long chat; not measured as needed | 4/10 |

**Why this one**: it fixes the confabulation failure for a line of text, and leaves compaction to a measured need.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- A bot whose earlier messages were cut says so instead of guessing.

**What it costs**:
- The block gains one optional line, which the conversation and dispatch tests must allow. Mitigation: the line counts toward neither bound and is placed before the first message line.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The dispatch cut removes the note with the oldest lines | L | The dispatch cut splices `<human>` and `<bot>` lines only (`runtime/lib/dispatch.ts:412-442`), and the note starts with `[` |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A channel chat passes 40 messages in normal use |
| 2 | **Beyond Local Maxima?** | PASS | Replay and compaction weighed |
| 3 | **Sufficient?** | PASS | One line |
| 4 | **Fits Goal?** | PASS | The brief names the cut |
| 5 | **Open Horizons?** | PASS | Compaction can replace the note later |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: the dispatch render adds the note when it drops messages.

**How to roll back**: remove the note line; the bounds are unchanged.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: Memory stays apart from the log

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-005-context -->
### Context

A bot's memory is its own file, `memory/<botId>.md` under the identity (`runtime/lib/memory.ts:76-77`), written by `bots remember` and forgotten entry by entry (`runtime/lib/memory.ts:301`, `runtime/lib/memory.ts:337`), and it reaches a run as its own block (`runtime/lib/runner.ts:1479`). The conversation is `conversations/<id>.jsonl` under the same identity (`runtime/lib/state-root.ts:152`). Every reference splits the two: OpenBot has a separate memory resource with its own forget (`OpenBot-main/api/openapi/memory.yaml:185-193`), Codex keeps memory in files outside the rollout (`codex-main/codex-rs/memories/write/src/lib.rs:25`), and Grok Bot's docs say a reset keeps memory.

### Constraints

- No conversation operation may write to a memory file, and no memory operation may write to a conversation file.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: keep the two stores and their blocks separate; nothing in this child writes memory, and nothing promotes a conversation line into memory automatically.

**How it works**: a bot that wants to keep a fact from a chat writes it with `bots remember`, as today. Reset, delete and prune touch only `conversations/`.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Separate stores, explicit remember** | Reset is safe; memory stays curated | A bot must choose to remember | 9/10 |
| Automatic summaries into memory (Codex stage-1 memories, Grok "summaries from its work") | Long-term recall without effort | A second model call; a chat's text leaks into every later conversation of that bot | 3/10 |

**Why this one**: an automatic promotion would carry one chat's text into other chats of the same bot, against ADR-010.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**:
- A reset never loses what a bot was told to remember.

**What it costs**:
- Nothing new is built. Mitigation: none needed.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later change wires reset to memory | L | A reset test asserts the memory file's bytes are unchanged |
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The brief asks for memory kept apart |
| 2 | **Beyond Local Maxima?** | PASS | Automatic promotion weighed |
| 3 | **Sufficient?** | PASS | Builds nothing |
| 4 | **Fits Goal?** | PASS | Q141 references all split the two |
| 5 | **Open Horizons?** | PASS | A promotion verb could come later as its own decision |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**:
- No code. The reset test of ADR-006 asserts memory is untouched.

**How to roll back**: nothing to roll back.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: Reset clears the log and keeps memory, from the chat and from the CLI

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-006-context -->
### Context

No reset exists: the module exports no delete, archive or truncate (`runtime/lib/conversation.ts:101-678`) and no verb removes a conversation (`ARCHITECTURE.md:75-125`). Grok Bot's reset starts the history over and keeps memory; OpenBot resets a bot page by minting a new thread (`OpenBot-main/app/src/lib/copilot/bot-thread.ts:150-152`) and offers no reset for a channel.

### Constraints

- The module never rewrites a line (`runtime/lib/conversation.ts:9-11`), so a reset cannot truncate in place without breaking that promise.
- Only a person allowed to start a run from the chat may reset it (`runtime/lib/channel-link.ts:121-123`).
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: a reset removes the conversation's file; the next message starts a new file under the same id. Memory is untouched (ADR-005).

**How it works**: in a network chat, an approver sends `/reset` (Telegram's `/reset@<botname>` form included) and hears `History cleared. Memory kept.`; a non-approver hears the same refusal a run would get. From the CLI, `bots chat <id> --reset --conversation <name>` does the same and is refused inside a bot run, like every send (`ARCHITECTURE.md:87`). A request queued before the reset runs on its stored block and appends nothing (ADR-003).
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Remove the file** | The text is really gone; append-only stays true for every file that exists | Not undoable | 8/10 |
| Append a reset marker and render from the last one (Codex compaction record) | Undoable; append-only | The text stays on disk after a person asked to clear it; a new record kind changes the nine-key schema | 4/10 |
| Rename the file aside | Undoable | Clears nothing a person would call cleared | 3/10 |

**Why this one**: a person who resets a chat expects its text gone, and only removal does that.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**:
- A chat can start over without losing the bot's memory.

**What it costs**:
- A reset is irreversible. Mitigation: `/bots:run` asks before it runs the CLI form; the chat form is the person's own deliberate command.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reset races an append and leaves a fragment | L | The append opens with `a` per line; a later append into a new file starts clean, and a reader skips a torn line (`runtime/lib/conversation.ts:324-362`) |
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The brief names reset; none exists |
| 2 | **Beyond Local Maxima?** | PASS | Marker and rename weighed |
| 3 | **Sufficient?** | PASS | One unlink, two entry points |
| 4 | **Fits Goal?** | PASS | Grok Bot's reset is the named model |
| 5 | **Open Horizons?** | PASS | Delete (ADR-007) is the same operation |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: one remove function that refuses an unsafe id and treats a missing file as already cleared.
- The four transports: a `/reset` branch before the address check. `.skilled/bin/bots.cjs`: `--reset`.

**How to roll back**: revert; removed files are not restored, which the operator accepts when resetting.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: No automatic expiry; delete and prune are explicit verbs

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (operator, Q152 in the parent `decision-record.md`) |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004; the operator confirmed it as Q152 |

---

<!-- ANCHOR:adr-007-context -->
### Context

A conversation file grows without bound and nothing removes it (`runtime/lib/conversation.ts:276-295`). No reference expires chat history: OpenBot has no conversation lifetime, Codex compresses old rollouts and keeps them (`codex-main/codex-rs/rollout/src/compression.rs:29`), and Hermes trims only its own event log at 30 days (`hermes-muse-main/hermes_muse/kernel/store/store.py:13`). The repository's retention block has a precedent, `seenMarkerDays`, null by default (`runtime/lib/repo-config.ts:38`, `runtime/lib/repo-config.ts:98`).

### Constraints

- An option earns its place when two real callers need different values today (`.skilled/repo-rules/prevent-overengineering.md` section 4); none is known.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: no expiry by default; `bots chat <id> --delete --conversation <name>` removes one conversation and `bots chat <id> --prune --older-than <days>` removes every conversation of that bot whose newest message is older than the given days.

**How it works**: both reuse the remove function of ADR-006 and print one line per removed id. Retention runs from the operator's shell or the operator's own cron entry, because a bot run may not remove a conversation. Neither touches memory, run records or the platform's own copy, and the docs say so.

**Amendment at build review**: a reset, a delete and a prune also replace the send-time block that every finished or quarantined request of that conversation kept (`done/` and `quarantine/`) with `(cleared with its conversation)`, because that block repeats up to 40 earlier lines of the chat. A request still waiting or running is left alone, because a drain can move it at any moment. Run records and the platform's own copy stay, and the docs say so.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Explicit delete and prune verbs** | Nothing disappears unasked; a routine can still enforce a policy | Disk grows until someone prunes | 8/10 |
| A `retention.conversationDays` key applied by the drain | Automatic | A permanent option no caller needs yet; a drain that deletes is a surprise | 5/10 |
| A hardcoded expiry | Bounded disk | Deletes a person's history on a number nobody chose | 2/10 |

**Why this one**: it gives retention to whoever wants it without deleting anything nobody asked to delete.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- A conversation can be deleted, and old ones pruned, for the first time.

**What it costs**:
- Disk use is the operator's to manage. Mitigation: USER-GUIDE shows the prune routine.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| `--prune` with a mistyped day count removes too much | M | A missing or non-positive value exits 2 before any remove, pinned by a test |
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | No deletion path exists |
| 2 | **Beyond Local Maxima?** | PASS | Config key and hardcoded expiry weighed |
| 3 | **Sufficient?** | PASS | Two flags over one function |
| 4 | **Fits Goal?** | PASS | The brief names retention and deletion |
| 5 | **Open Horizons?** | PASS | A config key can be added when a caller needs it |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**:
- `.skilled/bin/bots.cjs`: `--delete` and `--prune --older-than <days>` on `bots chat`.

**How to roll back**: remove the two flags; nothing else depends on them.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: Listing and search are `bots chat` flags over the files

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-008-context -->
### Context

`bots chat <id> --list [--json]` lists every conversation that holds one of the bot's messages, newest first (`runtime/lib/conversation.ts:647-678`); no search exists (`runtime/lib/conversation.ts:664` filters by bot only). Codex searches rollout lines with a case-insensitive literal match (`codex-main/codex-rs/rollout/src/search.rs:305-312`); OpenBot searches only roster text (`OpenBot-main/app/src/lib/channels/queries.ts:264-266`); Grok Bot's docs describe one search across chats.

### Constraints

- A read must create nothing and stay open inside a bot run (`ARCHITECTURE.md:87`).
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: channel conversations appear in `--list` with no new code, because they hold the bot's messages; `--list` adds a channel column read from the id prefix, and `bots chat <id> --search <text> [--json]` prints every matching message of the bot's conversations, case-insensitive and literal, newest first.

**How it works**: search reads each listed file through `readConversation`, so a torn line is skipped as everywhere else, and prints `<conversationId>  <at>  <role>  <text excerpt>`. It matches the stored text, not the rendered block.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Flags on `bots chat`, scan the files** | No index; one code path | Linear in total history | 8/10 |
| A search index (Codex `thread_history_1.sqlite`) | Fast on large stores | A second store; no measured need | 3/10 |
| Roster-only search (OpenBot) | Cheap | Cannot find what was said inside a chat | 3/10 |

**Why this one**: a scan is correct, and a measured slowness would justify an index later.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What improves**:
- A person can find what was said in any chat with a bot.

**What it costs**:
- A scan per search. Mitigation: the playbook scenario records the time over its fixture.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A search term is read as a pattern | L | Literal match only; a test searches for `.*` and finds only that text |
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | No search exists |
| 2 | **Beyond Local Maxima?** | PASS | Index and roster search weighed |
| 3 | **Sufficient?** | PASS | One flag and one column |
| 4 | **Fits Goal?** | PASS | The brief names listing and search |
| 5 | **Open Horizons?** | PASS | An index can sit behind the same flag |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: a search function. `.skilled/bin/bots.cjs`: `--search` and the channel column.

**How to roll back**: remove the flag and the column.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:adr-009 -->
## ADR-009: A group chat is one shared conversation that names who spoke

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-009-context -->
### Context

A group message starts a run when its sender's own direct-chat link names an approver (`runtime/lib/channel-signal.ts:331-340`); approvals are refused in groups (`USER-GUIDE.md:1664`). OpenBot answers a group conversation with one shared transcript and any other conversation with the caller's own exchange (`OpenBot-main/api/openapi/conversations.yaml:684-687`), so the research's reading that OpenBot splits a group into per-person threads does not hold for the transcript; Hermes refuses every action in its five group types (`hermes-muse-main/hermes_muse/host/sessions.py:23`); Grok Bot's docs say everyone in a group reads what a bot says.

### Constraints

- What everyone in the group can already read on the platform may be in the block; nothing else.
<!-- /ANCHOR:adr-009-context -->

---

<!-- ANCHOR:adr-009-decision -->
### Decision

**We chose**: a group chat (or a group thread) is one conversation under ADR-001's key, holding the addressed messages of linked senders and the bot replies.

**How it works**: when a conversation's human lines carry more than one `by`, the render writes each human line as `<human> <by>: <text>`, so the bot knows who asked; the `by` value is the linked actor, never the platform display name. A one-person conversation renders as today.
<!-- /ANCHOR:adr-009-decision -->

---

<!-- ANCHOR:adr-009-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One shared log, speaker named when several** | Matches what the room sees | A member's earlier question is context for another's run | 8/10 |
| Per-person threads (the split `history-openbot.md` proposed) | Each run sees only its asker | Hides what the platform shows everyone, so the bot misreads the room | 4/10 |
| No history in groups (Hermes refuses groups) | Simplest | A group bot forgets each message, which Q141 rejects | 3/10 |

**Why this one**: the block then holds exactly what every member already saw in the chat.
<!-- /ANCHOR:adr-009-alternatives -->

---

<!-- ANCHOR:adr-009-consequences -->
### Consequences

**What improves**:
- A group bot follows the thread of the room.

**What it costs**:
- A sender can write `bob: ` inside their own text. Mitigation: the real speaker is the prefix the render writes; the text cannot add a role tag (`runtime/lib/conversation.ts:516-530`).

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A member removed from the group still appears in old lines | L | The block shows what was said while they were there, as the platform does |
<!-- /ANCHOR:adr-009-consequences -->

---

<!-- ANCHOR:adr-009-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Groups start runs today |
| 2 | **Beyond Local Maxima?** | PASS | Split and refuse weighed |
| 3 | **Sufficient?** | PASS | A render rule from data the file already holds |
| 4 | **Fits Goal?** | PASS | The brief names group chats |
| 5 | **Open Horizons?** | PASS | Unchanged for one-person chats |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-009-five-checks -->

---

<!-- ANCHOR:adr-009-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: the dispatch render names the speaker when the file holds several.

**How to roll back**: drop the prefix rule.
<!-- /ANCHOR:adr-009-impl -->
<!-- /ANCHOR:adr-009 -->

---

<!-- ANCHOR:adr-010 -->
## ADR-010: What never leaves a conversation

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-010-context -->
### Context

State lives under one folder per repository identity, `<state root>/<identity>/` (`runtime/lib/state-root.ts:134-152`), and each channel listener runs for one identity (`runtime/lib/channel-telegram.ts:430-438`). A conversation belongs to the identity, not to one bot (`runtime/lib/conversation.ts:94-104`). Grok Bot's docs say a copied bot carries no history.

### Constraints

- One chat's text must never reach a run answering another chat.
- One repository's text must never reach another repository's run, file or listing.
<!-- /ANCHOR:adr-010-context -->

---

<!-- ANCHOR:adr-010-decision -->
### Decision

**We chose**: a run's block is rendered from exactly one file, the one its request names; every read, list, search, reset, delete and prune resolves its folder from the identity of the checkout it runs in; and the reply goes only to the request's own delivery target.

**How it works**: no function takes two conversation ids. A run with a reply target delivers its reply and any parked question to that target alone, never to the bot's declared targets (`resolveDeliveryEntries` in `runtime/lib/delivery.ts`), because both are built from that chat's conversation. A failed run with a reply target also alerts the bot's `onFailure` targets, because a failure notice carries no chat text. A parked network chat run writes its reply target and asked message on its needs-you item, so the resumed run answers the same chat and appends its reply only while that message still stands. Terminal and `bots chat --message` runs carry no reply target, so their notices go to the declared targets like any run. The bot definition lives in the repository and history lives in the state root, so a copied `BOT.md` carries none. Tests: two chats of one bot, where chat A's text never appears in chat B's block, and two identities with the same chat id, where neither lists or renders the other's file.
<!-- /ANCHOR:adr-010-decision -->

---

<!-- ANCHOR:adr-010-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **One file per run, identity-scoped folders** | Isolation by construction | None found | 9/10 |
| A per-bot cross-chat context (a bot remembers all its chats) | Continuity across chats | Bleeds one person's words into another's chat | 1/10 |

**Why this one**: isolation by path is the only form a test can prove completely.
<!-- /ANCHOR:adr-010-alternatives -->

---

<!-- ANCHOR:adr-010-consequences -->
### Consequences

**What improves**:
- The isolation guarantee is stated and tested rather than implied.

**What it costs**:
- A bot cannot recall another chat. Mitigation: memory (ADR-005) is the deliberate path.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A CLI `--conversation` name chosen to equal a channel id reads that chat | L | Same identity and same operator; the hash suffix makes an accident implausible |
<!-- /ANCHOR:adr-010-consequences -->

---

<!-- ANCHOR:adr-010-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Storing history creates the bleed risk |
| 2 | **Beyond Local Maxima?** | PASS | Cross-chat context weighed |
| 3 | **Sufficient?** | PASS | Uses existing identity scoping |
| 4 | **Fits Goal?** | PASS | The brief names it |
| 5 | **Open Horizons?** | PASS | Holds for any new transport |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-010-five-checks -->

---

<!-- ANCHOR:adr-010-impl -->
### Implementation

**What changes**:
- Two isolation tests; no new code path.

**How to roll back**: nothing to roll back.
<!-- /ANCHOR:adr-010-impl -->
<!-- /ANCHOR:adr-010 -->

---

<!-- ANCHOR:adr-011 -->
## ADR-011: What each reference contributes, and what is declined

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-05 |
| **Deciders** | Design step of child 004 |

---

<!-- ANCHOR:adr-011-context -->
### Context

Q141 names OpenBot, Grok Bot, "codex dots" (no exact match; the Codex CLI clone stands in) and Hermes. Lifts are allowed only from MIT or Apache-2.0 with a `THIRD_PARTY_NOTICES.md` row (parent goal D4). Licenses read: OpenBot MIT (`OpenBot-main/LICENSE:1-3`), Hermes Muse MIT (`hermes-muse-main/LICENSE:1-3`), Codex Apache-2.0 (`codex-main/LICENSE:1-3`). Grok Bot is closed, docs only.

### Constraints

- Every item below is a pattern written fresh; no code is copied, so no notice row is due. A build that copies code adds the row first.
<!-- /ANCHOR:adr-011-context -->

---

<!-- ANCHOR:adr-011-decision -->
### Decision

**We chose**: the ledger below.

| Reference | Item | Verdict | Reason | Checked at |
|-----------|------|---------|--------|------------|
| OpenBot (MIT) | One external chat bound to one conversation | Adopt, pattern | ADR-001 key | `OpenBot-main/api/openapi/notifications.yaml:806-828` |
| OpenBot | Honest note when history is cut | Adopt, pattern | ADR-004 | `OpenBot-main/agent-claude-sdk/src/replay.py:159-167` |
| OpenBot | Memory as a separate resource with forget | Adopt, pattern (already ours) | ADR-005 | `OpenBot-main/api/openapi/memory.yaml:185-193` |
| OpenBot | 100,000-token replay, first message pinned | Decline | Over our 32,000 character budget; a channel's first message is not the task | `OpenBot-main/agent-claude-sdk/src/replay.py:56`, `:270-280` |
| OpenBot | Park mid-turn messages into one follow-up turn | Decline | Breaks one message, one run | `OpenBot-main/app/src/components/channels/composer/queue.ts:12-16` |
| OpenBot | A group answers one shared transcript | Adopt, pattern | ADR-009; the research's per-person reading is contradicted by the cited lines | `OpenBot-main/api/openapi/conversations.yaml:684-687` |
| OpenBot | Deployment stamp in every id | Decline | Identity folders already separate repositories | research `history-openbot.md` section 1 |
| OpenBot | Roster-only search | Decline | ADR-008 searches messages | `OpenBot-main/app/src/lib/channels/queries.ts:264-266` |
| Codex (Apache-2.0) | Case-insensitive literal line search | Adopt, pattern | ADR-008 | `codex-main/codex-rs/rollout/src/search.rs:305-312` |
| Codex | Reader skips bad lines and counts them | Already ours | `runtime/lib/conversation.ts:324-362` | `codex-main/codex-rs/rollout/src/recorder.rs:1128-1140` |
| Codex | Compaction as an appended record | Decline for now | Needs a model call; cut not measured as hurting (ADR-004) | `codex-main/codex-rs/core/src/session/rollout_reconstruction.rs:62-70` |
| Codex | Delete refuses while another rollout references it | Decline | No fork or revert here, so nothing references a conversation | `codex-main/codex-rs/thread-store/src/local/delete_thread.rs:172-178` |
| Codex | Steer, queue or reject a mid-turn message; queue cap 100 | Decline | A headless run cannot be steered; requests already queue | `codex-main/codex-rs/state/src/lib.rs:127` |
| Codex | Date-sharded rollout file names, SQLite indexes, zstd of cold files | Decline | One id-named file already lists by `readdir`; no measured need | research `history-codex.md` section 2 |
| Hermes Muse (MIT) | Forget with a tombstone so ingest cannot rebuild | Decline | Nothing re-ingests a conversation; the seen record stops a redelivered event | `hermes-muse-main/hermes_muse/kernel/records.py:43-56`, `hermes_muse/kernel/intake.py:27-29` |
| Hermes Muse | Head and tail excerpt | Decline | Our cut keeps the tail, where the question is (`runtime/lib/conversation.ts:468-471`) | `hermes-muse-main/hermes_muse/host/sessions.py:187-191` |
| Hermes Muse | Refuse all actions in groups | Decline | ADR-009 | `hermes-muse-main/hermes_muse/host/sessions.py:23` |
| Hermes Muse | Regex redaction of secret-looking values | Decline | We refuse known secret literals before the append (`runtime/lib/conversation.ts:563-574`); regex redaction is a separate decision | `hermes-muse-main/hermes_muse/host/sessions.py:41-51` |
| Grok Bot (closed, docs) | Reset clears history, keeps memory | Adopt, pattern | ADR-006 | docs only, not confirmable in code |
| Grok Bot | One search across a bot's chats | Adopt, pattern | ADR-008 | docs only |
| Grok Bot | A copied bot carries no history | Already ours | ADR-010 | docs only |
| Grok Bot | Automatic memory of "summaries from its work" | Decline | ADR-005 | docs only |

**How it works**: the build cites this table when it writes each piece, and a code lift, if one is ever chosen, adds its notice row in the same commit.
<!-- /ANCHOR:adr-011-decision -->

---

<!-- ANCHOR:adr-011-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Patterns only, each verdict recorded** | No license surface; every decline has a reason | More writing | 9/10 |
| Port OpenBot's `replay.py` budget logic | Proven | Python, token-based, server-shaped | 3/10 |

**Why this one**: every useful idea here is a few lines that read better in our own module.
<!-- /ANCHOR:adr-011-alternatives -->

---

<!-- ANCHOR:adr-011-consequences -->
### Consequences

**What improves**:
- Q141's "similar to" is answered item by item.

**What it costs**:
- No code reuse. Mitigation: none needed.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A Grok Bot behaviour is misread from its docs | L | Every Grok row is a pattern our own tests define |
<!-- /ANCHOR:adr-011-consequences -->

---

<!-- ANCHOR:adr-011-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The brief asks for adopt and decline per reference |
| 2 | **Beyond Local Maxima?** | PASS | Four references read |
| 3 | **Sufficient?** | PASS | One table |
| 4 | **Fits Goal?** | PASS | Q141 |
| 5 | **Open Horizons?** | PASS | Declined items name what would reopen them |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-011-five-checks -->

---

<!-- ANCHOR:adr-011-impl -->
### Implementation

**What changes**:
- Nothing in code; this record is the input to tasks T010 to T030.

**How to roll back**: nothing to roll back.
<!-- /ANCHOR:adr-011-impl -->
<!-- /ANCHOR:adr-011 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.
<!-- /ANCHOR:operator-answers-verbatim -->

---
