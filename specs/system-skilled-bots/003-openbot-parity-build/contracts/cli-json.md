---
title: "Contract: The --json output of every bots verb"
description: "One rule for every bots verb that prints JSON, one row per verb with its envelope key, empty shape and field table location, the field tables for the verbs the screen does not read and the four state vocabularies that share one key name."
trigger_phrases:
  - "bots json envelope"
  - "chat transcript json"
  - "remember list json"
  - "channel list json"
  - "workflow check json"
importance_tier: "important"
contextType: "implementation"
version: 1.2.0.0
---

# The `--json` output of every `bots` verb

## 1. THE RULE

1. Every `--json` verb prints one JSON object with a top-level integer `version`. Version 1 is this file and the screen contract. A bare array is never a payload, because it has no place for a version or a later sibling key. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "12. DECISIONS TAKEN"]
2. On a successful read stdout carries that one document and nothing else. Every human line, a progress note or a warning, goes to stderr. `status --json` already routes its info lines this way. [SOURCE: .skilled/bin/bots.cjs:2865] [SOURCE: .skilled/bin/bots.cjs:2870]
3. A non-zero exit prints nothing on stdout. Under `--json`, a refusal from a runtime call and a status or activity index that does not read write the error object of section 5 as their only stderr line. Every other non-zero exit keeps its first stderr line in the `bots: <reason>: <detail>` form the exit table of the screen contract lists: a usage error, a runtime module that does not load and a needs-you folder that cannot be listed. `workflow check --json`, `bots channel setup <channel> --check --json` and `bots setup --check --json` are the three exceptions: exit 1 is their verdict, so each still prints its document on stdout. Only exit 2 prints nothing there for `workflow check`, and only a refusal, which exits 4, prints nothing there for either setup check. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "9. A FAILED READ"] [SOURCE: .skilled/bin/bots.cjs:784-789] [SOURCE: .skilled/bin/bots.cjs:2121-2126]
4. Instants are ISO 8601 UTC with a `Z`, as `toISOString` writes them. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "Instants"]
5. A reader ignores keys it does not know and reads an absent `version` as `1`. How a version moves is `versioning.md` rule 5.

D2 in `decisions.md` records this rule as taken for the verbs outside the screen.

## 2. ONE ROW PER VERB

| Verb | Envelope key | Empty shape | Field table | Owner |
|------|--------------|-------------|-------------|-------|
| `bots status --json` | `rows`, beside the report's other top-level keys | the report with no rows, as the screen contract's status table fixes it | screen contract section 4 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "4. `bots status --json`"] | today, `version` and `updatedAt` from 001 |
| `bots activity --json` | `groups` | `{"version": 1, "groups": []}` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "Sample"] | screen contract section 5 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "5. `bots activity --json`"] | 001 |
| `bots inbox --json [--all]` | `items` | `{"version": 1, "items": []}` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "Sample"] | screen contract section 6 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "6. `bots inbox --json`"] | 001 |
| `bots inbox --json --with <names>` | `parts` | `{"version": 1, "parts": {"inbox": {...}}}` | this file, the paragraph below | 019.003 |
| `bots routines --json` | `routines` | `{"version": 1, "routines": []}` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "Sample"] | screen contract section 7 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "7. `bots routines --json`"] | 002 |
| `bots chat <id> --transcript --json` | `messages` | `{"version": 1, "conversationId": "<id>", "messages": []}` | section 3.1 below | 010 |
| `bots chat <id> --list --json` | `conversations` | `{"version": 1, "botId": "<id>", "conversations": []}` | section 3.7 below | 018.009 |
| `bots remember --list [--bot <id>] --json` | `entries` | `{"version": 1, "botId": null, "path": "<path>", "entries": [], "entryCount": 0, "byteCount": 0, "skippedLines": 0}` | section 3.2 below | 005 |
| `bots channel list --json` | `channels` | `{"version": 1, "channels": [], "notApprover": [], "windows": []}` | section 3.3 below | 011 |
| `bots workflow check --json` | `findings` | `{"version": 1, "findings": []}` | section 3.4 below | 018.006 |
| `bots workflow approve <workflow-id> --json` | `digest` | not applicable, the verb approves one file or refuses | section 3.9 below | 018.011 |
| `bots runs --json` | `runs` | `{"version": 1, "runs": [], "skipped": []}` | section 3.5 below | 018.008 |
| `bots grants list --json` | `grants` | `{"version": 1, "grants": []}` | section 3.10 below | 018.013 |
| `bots channel setup <channel> --check --json` | `steps` | a settled channel carries one entry per step, each `done` or `skipped`, and `next` `null`: `{"version": 1, "scope": "channel:telegram", "steps": [{"id": "<step id>", "state": "done", "by": "setup", "detail": null}], "next": null}` | section 3.6 below | 018.018 |
| `bots setup --check --json` | `steps` | a settled repository carries one entry per first-run step, each `done`, `skipped` or `unavailable`, and `next` `null`: `{"version": 1, "scope": "first-run", "steps": [{"id": "state", "state": "done", "by": "setup", "detail": "<state root>"}], "next": null}` | section 3.11 below | 018.019 |
| `bots intake listen <provider> [--port <n>] [--secret <name>] [--team <id>]` | none. The verb has no `--json` form: it answers the provider over HTTP, as section 3.8 below fixes, and it stops on SIGINT or SIGTERM with exit 0. With `--team <id>`, for clickup only, it also polls that team on each bot's poll start and logs one line per pass | not applicable | section 3.8 below | 018.010 |

The four screen verbs are fixed in the screen contract and this file copies nothing from it. A change to one of them is a change to that file first. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, the opening paragraph]

No other verb takes `--json` in any phase. `bots secret list` prints names and metadata as text only. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-003] A phase that gives a verb `--json` adds its row here in the same change.

A start of kind `event` in `bots routines --json` carries `source`, `events` and `field` beside `kind` and `summary`, as the BOT.md parses them: `source` a string, `events` an array of strings and `field` an object `{path, equals}` or `null`. A start of any other kind carries none of the three. The screen contract's routines table does not list them, and a reader that does not know a key ignores it by rule 5. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts, parseEventStart]

A `bots routines --json` row carries four more keys between `failureStreak` and `switch`, each of which may be `null`. `nextFireAt` is the ISO instant of the next fire of the bot's installed unheld schedule, or `null` for a start that is not cron, an `event` start among them, a schedule that is not installed and a held one. `lastRun` is an object `{runId, at, outcome}` holding the routine state's last run, `outcome` one of `completed`, `failed`, `refused` or `awaiting-decision`. It is `null` until a run is recorded. `lastFire` is an object `{scheduledAt, firedAt, latenessSeconds, latenessClass}` holding the last schedule fire from the slot snapshot and its run record, or `null` when the schedule never fired. `missed` is an object `{count, first, last}` holding the slots the last fire stood in for and never ran, or `null` when the schedule never fired or its run record does not read. `failureStreak` counts up to the repository's `fatigueThreshold`, 10 by default, from one listing of the records folder per call. The payload contract stays `1`, because the keys are additive. [SOURCE: .skilled/bin/bots.cjs, routinesVerb] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts, readLastFire] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock/spec.md, REQ-003]

A `bots status --json` report carries a last top-level key `listeners`, an array holding one entry per channel each identity's `channels/config.json` names, each `{identity, channel, state, since}`. `state` is `up` or `down`, and `since` is the ISO instant the live listener took its lease, or `null` while it is down. The entries follow the order `telegram`, `slack`, `signal`, `whatsapp`. The screen reads the array for the header's listener warning, which names each channel whose listener is down. A reader of a report written before this key existed reads a missing key as empty, and the payload contract stays `1`, because the key is additive. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:560-590] [SOURCE: .skilled/crates/bots-tui/src/model.rs:63-72] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:102-118]

A `bots status --json` report carries a last top-level key `quarantined`, an array holding one entry per identity and quarantine reason, each `{identity, reason, count, requestIds}`. The entries sort by reason within an identity, each `requestIds` is sorted, and a reason file that does not read groups under `reason-unreadable`. Each bot row's `lastRun` carries `durationMinutes`, the run's measured elapsed minutes, or `null` when none was measured or the index row predates the key. Both keys are additive and the payload contract stays `1`, because a reader of a report written before them reads a missing `quarantined` as empty and a missing `durationMinutes` as `null`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:154-158] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:180] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:551] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:98] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:103] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:310]

A `bots inbox --json` item's `answer` carries `grantId` when a live standing grant answered the item for the operator: the grant's id, `<botId>.<kind>`, the id `bots grants revoke` takes. An answer an operator gave carries no `grantId` key. The text form appends ` grant <grant-id>` to such an item's answered line. The key is additive and the payload contract stays `1`, because a reader of an item written before it reads a missing key as an operator's answer. `records.md` section 2 fixes the key on the stored item. [SOURCE: .skilled/bin/bots.cjs:2767] [SOURCE: .skilled/bin/bots.cjs:2786]

A `bots inbox --json --with <names>` call prints one document on stdout holding one part per read it ran: `{"version": 1, "parts": {"inbox": {"code": 0, "stdout": "...", "stderr": ""}, "status": {...}}}`. `--with` takes a comma list of `status`, `activity` and `routines`, each at most once. The parts run in order, `inbox` first and then the names as given, and each part holds the exit code, stdout and stderr that verb's own `--json` call would give on the same repository, so a part that fails keeps its own code and its stderr line, and a part whose verb throws holds code 1 and the `bots: <message>` line. The call itself exits 0. Five usage refusals exit 2 with nothing on stdout: `--with needs --json`, `--with takes no --all`, `--with needs at least one name`, `--with names status, activity or routines: <name>` and `--with names each part once: <name>`. [SOURCE: .skilled/bin/bots.cjs:2796] [SOURCE: .skilled/bin/bots.cjs:381] [SOURCE: .skilled/bin/bots.cjs:3382]

## 3. FIELD TABLES FOR THE VERBS THE SCREEN DOES NOT READ

### 3.1 `bots chat <id> --transcript --json`

The messages in file order, each one line of the conversation file printed as stored. The torn-line report goes to stderr. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-002] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-006]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `conversationId` | string | no | the conversation the verb read |
| `messages` | array | no | file order, oldest first. Each entry is the nine-key message of `records.md` section 10 |

A human message with no later bot message is unanswered. The state is derived by the reader and never printed as a key. A missing conversation file prints the empty shape and creates nothing.

Golden: `fixtures/chat-transcript.json`.

### 3.2 `bots remember --list [--bot <id>] --json`

One file, the shared file without `--bot` and the bot's file with it. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-004]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `botId` | string | yes, the shared file | the `--bot` value |
| `path` | string | no | absolute path of the file read, printed even when the file is absent |
| `entries` | array | no | file order. Each entry is `{index, id, type, date, actor, source, text}` plus an optional `runId`, `index` a 1-based integer, `id` the 8-hex entry id `records.md` section 7 defines and the rest strings in the `records.md` section 7 formats. `runId` is present only on an entry whose line has the run field |
| `entryCount` | integer | no | `entries.length`, against the 60-entry bound |
| `byteCount` | integer | no | the file's size in bytes, against the 3,600-byte bound |
| `skippedLines` | integer | no | lines that did not parse, counted and not printed [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, section "Reliability"] |

An entry written from a confirmed memory proposal also carries `runId`, the proposing run's id, and an entry with no run field has no `runId` key. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:48] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:120]

Golden: `fixtures/remember-list.json`.

### 3.3 `bots channel list --json`

Every channel `channels/config.json` names, sorted by name. A channel the file does not name is not printed. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-019] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-023]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `channels` | array | no | sorted by `name` |
| `channels[].name` | string | no | the channel name |
| `channels[].enabled` | boolean | no | from the config entry |
| `channels[].secret` | string | no | the secret name, never a value |
| `channels[].linkedChats` | integer | no | links in `links.json` for that channel |
| `channels[].queueDepth` | integer | no | queue entries for that channel whose `state` is `queued` or `sending` |
| `channels[].held` | integer | no | prompts that channel's chats hold in `approvals.json`, expired ones dropped [SOURCE: .skilled/bin/bots.cjs:1485] |
| `channels[].listener` | string | no | `up` or `down`, from the listen lease [SOURCE: .skilled/bin/bots.cjs:1486-1487] |
| `channels[].listenerSince` | string | yes, while down | the lease start while up, as an ISO instant [SOURCE: .skilled/bin/bots.cjs:1486-1487] |
| `notApprover` | array | no | sorted by `actor`, one entry per actor with at least one refusal, `[]` when there is none [SOURCE: .skilled/bin/bots.cjs:1490-1491] |
| `notApprover[].actor` | string | no | the actor name [SOURCE: .skilled/bin/bots.cjs:1506] |
| `notApprover[].failures` | integer | no | refusals on record for that actor [SOURCE: .skilled/bin/bots.cjs:1506] |
| `notApprover[].lastAttemptAt` | string | no | the ISO instant of the latest refusal [SOURCE: .skilled/bin/bots.cjs:1506] |
| `windows` | array | no | sorted by `chatId`, one entry per linked WhatsApp chat, `[]` when there is none [SOURCE: .skilled/bin/bots.cjs, channelVerb] |
| `windows[].channel` | string | no | `whatsapp` |
| `windows[].chatId` | string | no | the linked chat id, as `links.json` holds it |
| `windows[].state` | string | no | `open`, `closed` or `unknown`, from the chat's last inbound record. `unknown` is a chat with no record, which a send still reaches [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts, whatsappWindow] |
| `windows[].until` | string | yes, unless `state` is `open` | the ISO instant the window closes |
| `windows[].since` | string | yes, unless `state` is `closed` | the ISO instant the window closed |

The new keys are additive, so the payload contract stays `1`, and the text form prints a `listener <channel> up since <instant>` or `listener <channel> down` line after each row and one `held <channel> <conversation> <count>` line per chat that holds a prompt. After the held lines it prints one `window whatsapp <chatId> open until <instant>`, `window whatsapp <chatId> closed since <instant>` or `window whatsapp <chatId> unknown` line per linked WhatsApp chat. [SOURCE: .skilled/bin/bots.cjs:1513-1529]

Golden: `fixtures/channel-list.json`.

### 3.4 `bots workflow check --json`

The workflow lines of one run of the definition checker, in the order it printed them. The verb is a read and stays open inside a bot run. [SOURCE: .skilled/bin/bots.cjs, workflowVerb]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `findings` | array | no | checker order. Each entry is `{status, id, message}` |
| `findings[].status` | string | no | `PASS`, `FAIL`, `WARN` or `INFO` |
| `findings[].id` | string | no | `workflow`, `workflow-steps`, `workflow-chain` or `workflow.<reason>` |
| `findings[].message` | string | no | one line, control characters printed as a space |

The exit code is the text form's: 0 when no finding is `FAIL`, 1 when one is, and 2 when the checker cannot finish.

### 3.5 `bots runs --json`

Every run record under the state root, newest first by dispatch instant then by run id. The verb is a pure read that creates nothing, so it stays open inside a bot run, and a record that does not read is listed in `skipped` and named on stderr. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts:82-92] [SOURCE: .skilled/bin/bots.cjs:2929-2930] [SOURCE: .skilled/bin/bots.cjs:2957]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `runs` | array | no | newest first. Each entry is `{identity, botId, runId, dispatchedAt, exitReason, exitClass, durationMinutes, costUsd}` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts:26-41] |
| `runs[].exitClass` | string | yes, a run that did not fail | the failure class |
| `runs[].durationMinutes` | number | yes, none measured | the record's `budget.measured.elapsedMinutes` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts:62] |
| `runs[].costUsd` | number | yes, the cost is unknown | never `0` for an unknown cost [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts:63] |
| `skipped` | array | no | absolute paths of record files that did not read |

The text form prints one tab-separated line per run holding the dispatch instant, identity, bot, run, exit, `duration <n>m` or `duration -` and `cost $<n>` or `cost -`, and with no run it prints `bots: no runs recorded` and `A run appears here once a bot has run.` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts:102-108] [SOURCE: .skilled/bin/bots.cjs:2962-2967]

### 3.6 `bots channel setup <channel> --check --json`

Every step of one channel in step order, each one read live from this machine and written by no run. The check makes no provider call, asks no question and writes nothing, so it answers the same way with no terminal and no network. The verb is refused inside a bot run like every other setup form. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1093-1114] [SOURCE: .skilled/bin/bots.cjs:2116-2126]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `scope` | string | no | `channel:<channel>`, the scope the record and `--remove` use [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:881-883] |
| `steps` | array | no | step order, one entry per step, each `{id, state, by, detail}` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:132-137] |
| `steps[].id` | string | no | the step id, such as `secret:telegram` or `job:listen:telegram` |
| `steps[].state` | string: `done`, `missing`, `manual`, `skipped`, `failed`, `unavailable` | no | what the live check found, and a check reports only `done`, `missing`, `skipped` or `unavailable` today [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:31] |
| `steps[].by` | string: `setup`, `found` | yes, a step with no record that the check did not find done | `setup` when setup did it, `found` when the live check found it already done, `null` otherwise [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:37] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:427] |
| `steps[].detail` | string, one line | yes, most steps | a refusal reason on a step whose state is `unavailable`, such as `secret-store-unreadable`, or `own tunnel at <host>` on a skipped own tunnel. An installed tunnel job reads `quick tunnel` or `named tunnel at <host>`, the kind and the host a later run reads back [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:267] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:565] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:570] |
| `next` | string | yes, once every step is `done` or `skipped` | `bots channel setup <channel>`, the verb that resumes the work [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:459] |

The exit is 0 when every step is `done` or `skipped` and 1 otherwise, and the document is printed on stdout at both. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:469-471] The text form drops the document and prints one line per step, `<id> <state>`, followed by `: <detail>` on a step that has one. [SOURCE: .skilled/bin/bots.cjs:2128-2132]

### 3.7 `bots chat <id> --list --json`

Every conversation that holds at least one message of the bot, newest first by the time of its newest message and ties by name. A conversation belongs to the identity rather than to one bot, so the list is the files that hold one of the bot's messages. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts, listConversations] [SOURCE: .skilled/bin/bots.cjs, listVerb]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `botId` | string | no | the bot the verb listed |
| `conversations` | array | no | newest first, ties by name. Each entry is `{conversationId, lastMessageAt}` |

One entry of `conversations`:

| Key | Type | Null | Format |
|-----|------|------|--------|
| `conversationId` | string | no | the conversation's name, the value `--conversation` takes |
| `lastMessageAt` | string | no | ISO 8601 UTC with milliseconds, the time of the conversation's newest message |

A bot with no conversation prints the empty shape and creates nothing. The read stays open inside a bot run, and the screen reads it for its conversation picker. [SOURCE: .skilled/crates/bots-tui/src/cli.rs, chat_list_argv]

Golden: none. The shape is pinned by `tests/cli-chat.vitest.ts` and the crate fixture `tests/fixtures/payloads/chat-list.json`.

### 3.8 The intake listener's 2xx answers and refusal body

One answer per provider request, written to the provider over HTTP. The verb has no `--json` form, so no answer here is an exit code and the listener keeps running. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:221]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `ok` | boolean | no | `true` on a 2xx answer and `false` on a refusal |
| `provider` | string | no | the provider the listener serves, `clickup`, `github` or `linear` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:23] |
| `event` | string | no | the event name the request carried [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:224] |
| `bots` | array | no | one entry per bot the event matched, `[]` when no bot matched [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:62] |
| `bots[].botId` | string | no | the bot the event matched |
| `bots[].outcome` | string: `enqueued`, `duplicate`, `paused`, `disabled` | no | what the intake did with the event for that bot [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:59] |
| `bots[].requestId` | string | yes, a `paused` or `disabled` bot | the request the event became [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:62] |

A filtered event, one no bot matches, answers 200 with an empty `bots` list. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:247] `GET /healthz` answers 200 `{"ok":true}` and reads no body. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:351] Every refusal answers `{"ok": false, "reason": "<reason>"}` with the status and the reason `refusals.md` section 3.17 lists. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:224]

### 3.9 `bots workflow approve <workflow-id> --json`

The one approval the verb wrote, on one line. A refusal from the runtime writes the error object of section 5 on stderr and exits 4, and inside a bot run every form is refused before the parser with exit 2 and nothing on stdout. [SOURCE: .skilled/bin/bots.cjs, workflowApproveVerb]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `workflowId` | string | no | the approved workflow id |
| `digest` | string | no | `sha256:` and 64 hex characters, the digest of the workflow file's bytes |

### 3.10 `bots grants list --json`

Every live standing grant of the identity, oldest grant id first: exactly the grants the approval ladder would honour now, so a grant that has ended is not listed. A grants folder that cannot be listed writes the error object of section 5 on stderr and exits 1, and inside a bot run every form of the verb is refused before the parser with exit 2 and nothing on stdout. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:490-506] [SOURCE: .skilled/bin/bots.cjs:926-971]

| Key | Type | Null | Format |
|-----|------|------|--------|
| `version` | integer | no | `1` |
| `grants` | array | no | one object per live grant, `[]` when none |
| `grants[].grantId` | string | no | `<botId>.<kind>`, the id `bots grants revoke` takes |
| `grants[].botId` | string | no | the bot the grant lets act |
| `grants[].kind` | string | no | one of `pay`, `credentials`, `delete`, `send`, `share`, `post` |
| `grants[].grantedBy` | string | no | the operator who gave the grant |
| `grants[].grantedAt` | string | no | ISO 8601 UTC |
| `grants[].expiresAt` | string | no | ISO 8601 UTC, 1 to 24 hours after `grantedAt` |

### 3.11 `bots setup --check --json`

Every step of the first-run setup of one repository in step order, each read live from this machine and written by no run. The keys and their types are those of section 3.6, with these values. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1104-1124]

| Key | Value |
|-----|-------|
| `scope` | `first-run` |
| `steps[].id` | in order: `state`, `config`, `bot`, `checker`, `job:drain`, `commit-trigger`, `tool:cargo`, `screen`, then `channel:telegram`, `channel:slack`, `channel:signal` and `channel:whatsapp` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1048-1060] |
| `next` | `bots setup`, else `null` once every step is `done`, `skipped` or `unavailable`. `unavailable` counts as settled here, because a vendored tree has no crate to build [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:68] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:422-424] |

The exit is 0 when every step is settled and 1 otherwise, and the document is printed on stdout at both. [SOURCE: .skilled/bin/bots.cjs:2326-2330] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:469-471] The text form prints one line per step, `<id> <state>`, followed by `: <detail>` on a step that has one. [SOURCE: .skilled/bin/bots.cjs:2331-2335] When a runtime dependency is missing, stage one answers before the runtime loads: the document then holds the three steps `node`, `npm` and `deps` under the same `scope` and `next`, and the exit is 1. [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:320-324] [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:419-425] A refusal exits 4 and writes the error object of section 5. [SOURCE: .skilled/bin/bots.cjs:2326]

## 4. FOUR VOCABULARIES UNDER ONE KEY NAME

`state` means four different things across the payloads. A reader resolves it by the payload and never by the value alone.

| Where | Values | Source |
|-------|--------|--------|
| `activity` row `state` | the seven group ids: `needs_you`, `working`, `scheduled`, `done`, `stopped`, `failed`, `recurring` | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-002] |
| `inbox` item `state` | `open`, `answered`, `expired` | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-003] |
| `status` bot row `state` | the bot row values, plus `completed` from 002 | screen contract section 4, bot row table |
| `status` item row `state` | the item row values | screen contract section 4, item row line |

`needs_you` with an underscore is an activity group id. The status item row's own value is spelled with a hyphen. They are two values, never one spelled two ways.

## 5. THE ERROR OBJECT

Under `--json` a refusal writes one line to stderr, one JSON object, and no prose line. stdout stays empty, and the exit code is the one the prose form returns. [SOURCE: .skilled/bin/bots.cjs:800-802]

| Key | Type | Meaning |
|-----|------|---------|
| `version` | integer | `1`, as every payload in this file |
| `reason` | string | The reason the prose line `bots: <reason>` names |
| `class` | string or null | The class `REFUSAL_CAUSES` gives that reason, or `null` when the registry holds no cause of that name [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:49] |
| `detail` | string or null | The refusal's own detail, or `null` when it has none |

The prose line for `identity-unknown` prints a fixed sentence that names the fix. The object carries the refusal's own detail instead, which is `null` today.

Samples, one per line as the CLI writes them:

```json
{"version":1,"reason":"identity-unknown","class":"operator","detail":null}
{"version":1,"reason":"config-invalid","class":null,"detail":"not valid JSON"}
```

The verbs that write it are `status`, `activity`, `routines`, `inbox`, `channel list`, `remember --list`, `chat --transcript`, `chat --list`, `channel setup --check` and `setup --check`, each under `--json`. A `--with` call carries each part's error inside its part and itself exits 0, so it is not one of them. `status` and `activity` also write it when their index does not read, with exit 1. Every other refusal exits 4.

`workflow check` writes it under `--json` when the checker cannot finish, with the checker's own id as `reason`, `class` `null`, the checker's message as `detail` and exit 2.

A usage error, a runtime module that does not load and a needs-you folder that cannot be listed keep their prose line. So do the `bots: read failed: <what>` lines a read prints with exit 0.

The object is additive. The payload version stays `1`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/contract.ts:15] The screen shows the first stderr line of a failed read as text, so its status row shows this object as written. [SOURCE: .skilled/crates/bots-tui/src/cli.rs:1138]
