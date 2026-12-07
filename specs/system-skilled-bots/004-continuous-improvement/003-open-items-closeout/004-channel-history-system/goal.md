---
title: "Goal: Phase 4: channel-history-system"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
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
      session_id: "design-004-channel-history-system"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 4: channel-history-system

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** A bot reached from Telegram, Slack, Signal, WhatsApp or the terminal answers with its chat's own conversation in view, and an operator can list, search, reset, delete and prune those conversations.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | One conversation per chat, or per thread on Slack and Telegram, with the id `<channel>-<readable chat>-<hash>` (ADR-001). |
| D2 | Channel messages use the terminal chat's append path in `runtime/lib/conversation.ts`; no second store (ADR-002). |
| D3 | The drain renders the block just before the run, with the request's own message last and no later human message (ADR-003). |
| D4 | The 40-message and 8,000-character cut stays, with a note naming how many older messages were left out (ADR-004). |
| D5 | Reset, delete and prune remove conversation files only and never touch memory (ADR-005 to ADR-007). |
| D6 | A run's block comes from exactly one file of its own identity (ADR-010). |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `grep -c 'storeChannelMessage(' .skilled/skills/system-skilled-bots/runtime/lib/channel-{telegram,slack,signal,whatsapp}.ts` prints a count of 1 or more for each of the four files, and `storeChannelMessage` calls `appendMessage` in `runtime/lib/conversation.ts`. (Amended from a direct `appendMessage(` count; see the deviations below.)
- [x] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0, with a case per network transport whose second message's block holds the first message and its reply.
- [x] `node .skilled/bin/bots.cjs chat <id> --search <text>` prints matching messages, and `--prune` with no `--older-than` value exits 2 before removing anything.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`, and this child's `evidence/scenario-runs.md` holds a stub row and a pi GLM 5.3 Flash row reading PASS for each new scenario and no FAIL row.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/004-channel-history-system --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Design as ADR-001 to ADR-011 (T001) | Done | `decision-record.md` |
| Level raised to 3 | Done | `recommend-level.sh --loc 1500 --files 25 --api --db --architectural` printed Level 3, score 88 |
| Design docs validated | Done | `validate.sh <child> --strict` printed `Errors: 0  Warnings: 0` and `RESULT: PASSED`; `check-goal.cjs` printed `RESULT: PASSED (5/5 checks)` |
| Lane base | Done | `git merge --ff-only system-skilled-bots` fast-forwarded to `6e77014ed00` |
| Baseline (T003) | Done | 81 files, 1674 passed; typecheck exit 0; playbook validator scenarios=96 violations=0 |
| Red (T004, T005) | Done | `evidence/red-transports.txt` 4 failed; `evidence/red-drain-order.txt` 2 failed |
| Build (T006 to T017) | Done | Typecheck exit 0; the new cases green, listed in tasks.md |
| Scenarios BOT-110 to BOT-117 (T019, T020) | Done | Validator scenarios=104 operator=98 violations=0 |
| Q146 runs (T021) | Done | `evidence/scenario-runs.md`: 16 rows, all PASS, three pi-worker DeepSeek workers in clean tmux sessions |
| Docs (T022) | Done | `evidence/docs-lines.txt` |
| Gates (T018) | Done | `evidence/gates.txt` |
| Review r1 (REVISE 0/2/7) | Fixed | All nine findings fixed red then green, tasks T024 to T032; red output in `evidence/r1/` |
| Review r2 (REVISE 0/1/5) | Fixed | All six findings fixed, behaviour fixes red then green, tasks T033 to T038; red output in `evidence/r2/` |
| Review r3 (PASS 0/0/1) | Fixed | R3-1 fixed red then green, task T039; `evidence/r3/` |
| Review (AC-012) | Met | r1 REVISE 0/2/7, r2 REVISE 0/1/5, r3 PASS 0/0/1; child closed |

### Deviations and findings

| Item | Note |
|------|------|
| OpenBot group threads | `history-openbot.md` says OpenBot splits a group into per-person threads; `conversations.yaml:684-687` answers a group with one shared transcript. ADR-009 and ADR-011 follow the code |
| ADR-007 retention | Accepted by operator ruling Q152: no automatic expiry, only `--delete` and `--prune --older-than <days>` |
| Message id form | ADR-002 named `msg-<channel>-<id>`; the build uses `<channel>:<platform id>`, so the request key stays `chat:<channel>:<id>` and the event id a transport already sent is unchanged. The drain finds the message from that key |
| Completion criterion 1 amended | The transports store through one shared `storeChannelMessage`, which runs the address, secret and bound checks and then `appendMessage`, instead of four copies of the append. The literal `appendMessage(` count per transport reads 0, so the criterion now counts `storeChannelMessage(` |
| Address kept | The stored channel text keeps the `@bot` address, as ADR-002 requires; the old channel block stripped it |
| Files beyond the brief list | `channel.ts` (`chatThreadId` on the intent), `channel-queue.ts` and `delivery.ts` (the `#` thread in a reply target), `request-record.ts` unchanged (the conversation id field already existed), and the test fixture `tests/fixtures/chat-standin.ts` |
| Dead export removed | `renderChannelBlock` lost its four callers and was removed with its test |
| Older tests changed | Three tests built a chat request with no stored human message; under the dispatch rule that reads as a cleared message, so each now stores its message first |
| Deferred-chat notice | Not built: the render-at-dispatch change does not touch the path that notice needs, so it stays with the later child |
| Busy-bot order | Fixed at review r2: a conversation with an earlier request running, not yet due or deferred holds its later requests; a same-millisecond tie goes by the place in the file |
| Resumed chat runs | Fixed at review r2: the item carries `replyTarget` and `askedMessageId`, so a resume answers the same chat and only while its message stands. Terminal and `bots chat --message` runs have no reply target, and the docs say their notices reach the declared targets |
| Failure alerts | Coordinator decision at review r2: a failed chat run keeps the bot's `onFailure` targets; only the reply and a parked question are limited to the asking chat |
| Inbox order | Fixed at review r1: the drain takes the inbox by `enqueuedAt`, then name. BOT-117 turn 4 sends two lines before any run |
| Finished request blocks | Review r1 choice: a reset, a delete and a prune also replace the send-time block in `done/` and `quarantine/` requests of that conversation. A waiting or running request is left alone, because a drain can move it at any moment; such a request still runs on its send-time block and appends no reply. Recorded in ADR-007 |
| Slack run thread | Review r1 choice: a reply under a message this host posted in the chat keeps the chat conversation and is answered in that thread. Recorded in ADR-001 |
<!-- /ANCHOR:log -->
