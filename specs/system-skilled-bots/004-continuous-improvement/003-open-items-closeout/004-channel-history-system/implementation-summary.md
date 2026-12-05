---
title: "Implementation Summary"
description: "Telegram, Slack, Signal and WhatsApp chats now keep their own conversation, rendered when the run starts, with list, search, reset, delete and prune from bots chat."
trigger_phrases:
  - "channel history system implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/004-channel-history-system"
    last_updated_at: "2026-12-05T20:00:00Z"
    last_updated_by: "build-step"
    recent_action: "Closed the child after review r3 PASS"
    next_safe_action: "None: the child is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-channel-history-system"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-channel-history-system |
| **Completed** | 2026-12-05, after review r3 PASS |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A bot you reach from Telegram, Slack, Signal or WhatsApp now answers with that chat's conversation in view. Before, each message reached the bot as one line with nothing before it.

### Phase 4: channel-history-system

Each chat keeps its own conversation file. A Slack thread or a Telegram topic keeps its own as well, and its reply goes back into it. The block is rendered when the run starts, so a message sent while the bot is still working sees the reply ahead of it. The terminal chat follows the same rule. `/reset` from the chat clears the history and keeps memory. `bots chat` can now list a bot's conversations with their channel, search them, and reset, delete or prune them. Nothing expires on its own.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/lib/conversation.ts` | Modified | Channel conversation id, dispatch read and render, cut note, `/reset`, `storeChannelMessage`, remove, search and prune; `renderChannelBlock` removed |
| `runtime/lib/request-drain.ts`, `request-queue.ts` | Modified | `promptAtDispatch` renders the block just before the run; the inbox drains in send order; no reply is appended for a message cleared before or during its run |
| `runtime/lib/channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts` | Modified | Store, then queue with the conversation id; `/reset`; the inbound thread on Telegram and Slack |
| `runtime/lib/channel.ts`, `channel-queue.ts`, `delivery.ts` | Modified | The `<channel>:<chat>#<thread>` reply target, `chatThreadId` on a queued send, `postedOutsideThread`, and a chat run's notice to the asking chat only |
| `.skilled/bin/bots.cjs` | Modified | `--search`, `--reset`, `--delete`, `--prune --older-than`, and the channel column in `--list` |
| `runtime/tests/*.vitest.ts` (five files), `tests/fixtures/chat-standin.ts` | Modified, Created | New cases and the local stand-in driver |
| `manual-testing-playbook/` | Modified, Created | BOT-110 to BOT-117 and the root index |
| `ARCHITECTURE.md`, `USER-GUIDE.md`, feature catalog, `runtime/lib/README.md`, fixtures README | Modified | The chat flow the code runs, plus line cites the change shifted |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The work went red first: four transport cases and two drain cases failed before the build (`evidence/red-*.txt`). Then came the build, the new cases and typecheck. The eight scenarios ran sixteen times, once each on the stub executor and once each on pi GLM 5.3 Flash. Three pi-worker DeepSeek workers drove those runs in detached tmux sessions under `env -i`, and their grades were checked against the raw logs (`evidence/scenario-runs.md`, `evidence/scenario-logs/`). The full suite then ran through `suite-lock.sh` (`evidence/gates.txt`). Review r1 found two P1 and seven P2 issues; each fix went red first (`evidence/r1/`), and the two changed scenarios, BOT-114 and BOT-117, ran again on both executors. Review r2 found one P1 and five P2 issues; each behaviour fix went red first (`evidence/r2/`), BOT-117 gained a busy-bot turn, and both changed scenarios ran again with the harness lines kept in each copied log. Review r3 passed with one P2 (a retried resume or a lost claim not holding its conversation), fixed red first (`evidence/r3/`) in the closing commit.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Key a chat as `<channel>-<readable chat>-<hash>` | It passes the path-segment rule, names the chat in a listing and never merges two chats |
| Render the block in the drain, the request's message last | A queued message then sees the reply of the run ahead of it, and never a later message |
| Reset removes the file and keeps memory | The text is really gone, and memory is a separate store |
| Message id `<channel>:<platform id>` instead of ADR-002's `msg-<channel>-<id>` | The request key stays `chat:<channel>:<id>`, so a transport's event id and dedupe are unchanged |
| One `storeChannelMessage` for all four transports | One copy of the address, secret and bound checks before the append, not four |
| Review r1: drain in send order, recheck before the reply, reply only to the asking chat, clear kept blocks | Each closes a path by which a chat saw or kept text it should not have |
| Review r2: hold a conversation's later lines, carry the chat through a resume, keep failure alerts, append without create | No line overtakes an earlier one, a resumed run answers the same chat, and a cleared conversation stays cleared |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `npm test` through `suite-lock.sh` | See `evidence/gates.txt` (baseline 81 files, 1674 passed) |
| `npm run typecheck` | exit 0 |
| Playbook validator | scenarios=104 operator=98 violations=0 (baseline 96, 90) |
| Scenario runs | 16 of 16 PASS, `evidence/scenario-runs.md` |
| `validate.sh <child> --strict` | See `goal.md` section 4 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A request still waiting or running keeps its send-time block after a reset.** The clear rewrites only finished and quarantined requests, because a drain can move a waiting one at any moment. Such a request runs on the old block and appends no reply.
2. **The Slack run-thread mapping reads the send queue.** A queue entry pruned since the send makes a reply under it a thread conversation of its own again.
3. **The deferred-chat notice is not built.** It belongs to the later child, and this change does not touch its path.
<!-- /ANCHOR:limitations -->


---
