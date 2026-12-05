---
title: "Feature Specification: Phase 4: channel-history-system"
description: "A bot reached from Telegram, Slack, Signal or WhatsApp answers every message with no memory of the one before, because the four transports store nothing and render one line. This child gives each chat a conversation keyed by channel, chat and thread, stores it on the terminal chat's append path, renders it at dispatch, and adds reset, delete, prune and search."
trigger_phrases:
  - "channel history system"
  - "phase 4 channel history system"
  - "network chat conversation history"
  - "render conversation at dispatch"
  - "q141 history system"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: channel-history-system

<!-- SPECKIT_LEVEL: 3 -->
---

<!-- ANCHOR:metadata -->
## EXECUTIVE SUMMARY

A bot reached from a chat app forgets every message, because the four network transports render the inbound line alone and append nothing to a conversation file. This child stores each chat's exchange on the path the terminal chat already uses, keyed by channel, chat id and thread id, and renders the conversation in the drain just before the run, so a queued message also sees the reply of the run ahead of it. A test per transport shows today's second message carrying no trace of the first, then the same test passes once the history is built.

**Key Decisions**: one conversation per chat or thread with a readable and hashed id (ADR-001); the terminal's append path reused (ADR-002); render at dispatch with the request's message last (ADR-003); reset clears the log and keeps memory (ADR-006).

**Critical Dependencies**: child `003-runtime-faults` merged first, because it changes `runtime/lib/request-drain.ts` and the dispatch path this child also edits.

---

## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `system-skilled-bots` for the design; the build runs in a lane worktree cut from it (Q145) |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 10 |
| **Predecessor** | 003-runtime-faults |
| **Successor** | 005-logic-recommendations |
| **Handoff Criteria** | `validate.sh <child> --strict` prints `RESULT: PASSED`, every acceptance row but the review row is Met, and `evidence/scenario-runs.md` holds a stub and an external run per new scenario |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the open items close-out. It replaces Fable's item 1.3, a size M append, with the full history system the operator asked for in Q141.

**Scope Boundary**: the conversation store, render and verbs of `system-skilled-bots`'s runtime and `.skilled/bin/bots.cjs`, plus their tests, playbook scenarios and docs. The `bots-tui` crate is out of scope.

**Dependencies**:
- `003-runtime-faults` merged into `system-skilled-bots`, since both edit `runtime/lib/request-drain.ts`.
- The design in `decision-record.md`, ADR-001 to ADR-011.

**Deliverables**:
- History for the four network transports and the terminal on one render-at-dispatch rule.
- `bots chat` flags `--reset`, `--delete`, `--prune --older-than <days>` and `--search`, and a channel column in `--list`.
- A test conversation per transport, playbook scenarios for reset, listing, search and retention, and the docs that describe the chat flow.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A Telegram, Slack, Signal or WhatsApp message reaches its bot as one line with nothing before it, so the bot cannot follow a conversation. The four transports never call `appendMessage` and enqueue no `conversationId`, so nothing is stored either (Measured Behavior below). The terminal does store its chat, but it freezes the block when the message arrives, so a message queued behind a running one never sees that run's reply (`runtime/lib/conversation.ts:613-615`, `runtime/lib/request-drain.ts:408`). `ARCHITECTURE.md:528` draws an append the network transports never do.

### Purpose
A bot reached from any chat answers with the conversation in view, and an operator can list, search, reset, delete and prune those conversations.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Run read-only on 2026-12-05 at commit `6d3dd09fd12`, in `.skilled/skills/system-skilled-bots/runtime/lib`. The last column counts lines that pass `conversationId` by shorthand; the terminal's two are its `prepareHumanMessage` input and its enqueue.

```text
$ for f in channel-telegram channel-slack channel-signal channel-whatsapp channel-terminal; do printf '%s appendMessage=%s renderChannelBlock=%s enqueue-conversationId=%s\n' $f "$(grep -c 'appendMessage(' $f.ts)" "$(grep -c 'renderChannelBlock(' $f.ts)" "$(grep -cE '^ +conversationId,$' $f.ts)"; done; echo "exit=$?"
channel-telegram appendMessage=0 renderChannelBlock=1 enqueue-conversationId=0
channel-slack appendMessage=0 renderChannelBlock=1 enqueue-conversationId=0
channel-signal appendMessage=0 renderChannelBlock=1 enqueue-conversationId=0
channel-whatsapp appendMessage=0 renderChannelBlock=1 enqueue-conversationId=0
channel-terminal appendMessage=1 renderChannelBlock=0 enqueue-conversationId=2
exit=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Key each network chat, and each Slack or Telegram thread, to one conversation id (ADR-001).
- Append the human message on receipt and the reply in the drain for all four network transports (ADR-002).
- Render the conversation block in the drain just before the run, for network and terminal chats alike, with a note when older messages were cut and speaker names in a shared chat (ADR-003, ADR-004, ADR-009).
- Add `/reset` in chat and `--reset`, `--delete`, `--prune --older-than <days>` and `--search` on `bots chat`, plus a channel column in `--list` (ADR-006 to ADR-008).
- Prove isolation between chats and between repositories with tests (ADR-010), and ship scenarios, test conversations and docs (Q146, parent D8).

### Out of Scope
- Compaction by a summary call. Not measured as needed; ADR-004 records the path.
- Automatic expiry of conversations. ADR-007 makes it an explicit prune.
- The `bots-tui` crate's chat screen. It reads `bots chat --transcript` and `--list`, which keep their shapes.
- Automatic promotion of chat text into memory. ADR-005.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Modify | Channel conversation id, dispatch render, remove and search functions |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | Modify | Thread id inbound, append path, `/reset`, threaded delivery |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts` | Modify | `thread_ts` inbound, append path, `/reset`, threaded delivery |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts` | Modify | Append path, `/reset` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts` | Modify | Append path, `/reset` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts` | Modify | Same render-at-dispatch rule |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modify | Render before `run(...)`; no reply append when the message is gone |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Modify | Only if the build finds the idempotency key cannot name the message (ADR-002) |
| `.skilled/bin/bots.cjs` | Modify | `--reset`, `--delete`, `--prune`, `--search`, channel column |
| `.skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts` | Modify | Red then green tests per transport, render, verbs, isolation |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/` | Create | Test conversations and scenarios for reset, listing, search and retention |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `USER-GUIDE.md`, `feature-catalog/conversations/` | Modify | Chat flow, chat sections, catalog entries |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A second message in a Telegram, Slack, Signal or WhatsApp chat reaches its run with the first message and its reply in the block | One vitest case per transport: red today with the block holding one `<human>` line, green after with three lines in order |
| REQ-002 | A message queued behind a running one sees that run's reply | A drain test with a file `h1, h2, b1` renders the run of `h2` as `h1, b1, h2` and leaves out a later `h3` |
| REQ-003 | No chat's text reaches another chat's run, and no repository's text reaches another repository's | Two isolation tests: two chats of one bot, and two identities with one chat id |
| REQ-004 | Reset clears the conversation and keeps memory | `/reset` and `bots chat <id> --reset` remove the file; the memory file's bytes are unchanged |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | Slack and Telegram threads are separate conversations and replies land in their thread | Transport tests assert the key and the outbound thread |
| REQ-006 | `bots chat` lists, searches, deletes and prunes conversations | CLI tests for each flag, including exit 2 on a missing or non-positive `--older-than` |
| REQ-007 | A cut block says how many older messages it left out | A render test with 45 messages shows the note with `5` |
| REQ-008 | A shared chat names each speaker | A render test with two `by` values prefixes each human line |
| REQ-009 | Every new behaviour has a playbook scenario and every chat behaviour a test conversation, each run with the stub and with an external executor | `evidence/scenario-runs.md` holds both rows per scenario; the playbook validator prints `violations=0` |
| REQ-010 | The docs describe the chat flow the code runs | `ARCHITECTURE.md`, `USER-GUIDE.md` and the feature catalog name the append, the render at dispatch and the new flags |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The Measured Behavior command prints `appendMessage=1` or more for all four network transports.
- **SC-002**: `npm test` and `npm run typecheck` in the bots runtime exit 0 with the new cases counted against the baseline.
- **SC-003**: A pi-worker DeepSeek run of each transport's test conversation reports PASS with the stub and with pi GLM 5.3 Flash.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `003-runtime-faults` edits `request-drain.ts` and the dispatch path | A parallel edit conflicts | Build only after 003 merges, as the 004 brief orders |
| Risk | A redelivered platform event appends a second human line | Med | Seen record first and request idempotency by message id; a test sends one event twice |
| Risk | Render at dispatch changes what a terminal chat run sees | Med | The terminal's existing chat tests rerun unchanged and stay green |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## 7. NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The render at dispatch reads one file; a 2,000-message file renders in under 50 ms on the test host, measured in the drain test.
- **NFR-P02**: `--search` over the playbook fixture finishes in under one second, recorded in the scenario row.

### Security
- **NFR-S01**: A message holding a stored secret literal is refused before the append on every transport, as on the terminal.
- **NFR-S02**: Conversation files stay at mode 0600 in a 0700 folder, asserted by the existing append test.

### Reliability
- **NFR-R01**: A torn or unparsable line never stops a render, a list or a search; it is skipped and counted.
- **NFR-R02**: A missing conversation file at dispatch falls back to the stored send-time block and appends no reply.

<!-- ANCHOR:edge-cases -->
## 8. EDGE CASES

- Empty input: an empty or unaddressed message stores nothing and starts no run, as today.
- Maximum input: a conversation of thousands of messages renders the newest 40 within 8,000 characters and states how many it left out.
- Failure path: a reset between enqueue and dispatch runs the request on its stored block and appends no reply; `--prune` without a positive day count exits 2 before any remove.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | About 25 files, about 1,500 lines with tests, five transports and the CLI |
| Risk | 16/25 | Changes the dispatched prompt of every chat run and the stored state layout |
| Research | 14/20 | Five research files, four references checked at file:line |
| Multi-Agent | 8/15 | Workstreams: transports, drain and render, CLI, scenarios, docs |
| Coordination | 10/15 | Dependencies: 003 merge, the Q146 external runs, child 010's rerun |
| **Total** | **68/100** | **Level 3** (recommend-level.sh scored 88 on LOC, files, API, data and architecture) |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A chat's text reaches another chat's run | H | L | ADR-010 tests over two chats and two identities |
| R-002 | A reset or delete removes more than one conversation | H | L | The remove function takes one safe id; a test checks a sibling file survives |
| R-003 | A queued run sees a later message | M | M | ADR-003 order rule pinned by a drain test |
| R-004 | Threaded replies land in the channel root | M | M | Slack and Telegram outbound tests assert the thread |

## 11. USER STORIES

### US-001: A chat bot that follows the conversation (Priority: P0)

**As a** person messaging a bot on Telegram, **I want** it to remember what we just said, **so that** I can ask a follow-up without repeating myself.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: An operator who manages chat history (Priority: P1)

**As an** operator, **I want** to list, search, reset, delete and prune conversations from `bots chat`, **so that** I control what is kept and for how long.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Decisions**: See `decision-record.md`
- **Research**: See `research/`

---

## 12. OPEN QUESTIONS

- Retention: is "no automatic expiry, explicit `--prune`" what the operator wants (ADR-007, Proposed)? The coordinator asks; the build proceeds on the recommendation unless told otherwise.
- recommend-level.sh also suggested three phases (score 40/50). This child keeps one folder with plan phases, because the brief frames it as one lane; the coordinator decides if it should be split.
<!-- /ANCHOR:questions -->

---
