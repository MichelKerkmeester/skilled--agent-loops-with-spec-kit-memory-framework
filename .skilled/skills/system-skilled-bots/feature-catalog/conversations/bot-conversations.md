---
title: "Bot conversations"
description: "Sends each chat message to one bot as one run, keeps the exchange in one append-only conversation file per identity and prints the stored transcript back."
trigger_phrases:
  - "bot conversations"
  - "bots chat"
  - "chat transcript"
  - "at-bot routing"
version: 1.0.9.0
---

# Bot conversations (bots chat)

## 1. OVERVIEW

Sends each chat message to one bot as one run, keeps the exchange in one append-only conversation file per identity and prints the stored transcript back.

A person talks to a bot from a terminal instead of writing a request file, and the file that results is the record of what was said. The same file feeds the next run's prompt, so a conversation carries its own history with no database and with no rewrite of anything already written.

---

## 2. HOW IT WORKS

### One Message, One Run

`bots chat <id>` sends one message to one bot, and each message is one run. The message is appended to the conversation file first and then exactly that request is drained, so the reply printed at the terminal answers this message and never another conversation's. `--message -` reads the text from stdin, so a pasted token never sits in a process table. With none of `--message`, `--transcript`, `--list`, `--search`, `--rename`, `--reset`, `--delete` or `--prune` the verb opens a loop that `/exit` or `/quit` leaves, and a line that starts with `/` is a command, so a message that must start with a slash is sent with `--message`.

The exit of a send is the run's own: 0 when it completed, 1 on a run failure, 2 on a usage error, 4 when the message was refused, 5 when the run parked a question and 6 when the message was saved and waits for a free bot. A parked run prints the command that answers it, and the loop itself exits 0 however its runs ended, because each outcome is already a message in the file. Inside a bot run a send is refused `child-write-refused` with exit 2, while `--transcript`, `--list` and `--search` stay open because they write nothing.

### The Conversation File

One conversation is one append-only file under the identity's `conversations` folder, one JSON message per line. Every line carries the same nine keys: the schema version, the message id, the conversation id, the bot id, the role, the text, the stamp, the run id and who said it. A line is written once and never rewritten, and a line that does not parse is skipped and counted rather than repaired, so one bad line costs one message and never the whole file. A torn last line is reported on stderr, and a missing file reads as no messages and creates nothing, because a read is never a write.

A stored message keeps its line feeds and drops every other control character, so a pasted stack trace stays one message and a terminal escape never reaches a pane. The conversation belongs to the identity rather than to one bot, so several bots share one file and `--conversation <name>` names which conversation it is. The name defaults to the bot id and must be a safe segment.

### At-Bot Routing

A message that starts with `@<bot-id>` routes to that bot for that one message and never changes the conversation's own bot. Only the first token can address, the token must name an authored bot with a `BOT.md`, and the address stays in the stored text so the bot reads who was addressed. A name with no `BOT.md` is refused `bot-unknown` with exit 4, and an address with nothing after it is refused `address-without-message` with exit 2. Neither appends a line.

### The Prompt Block

The run receives the conversation as a labelled `<conversation id="...">` block holding the newest 40 messages within 8,000 characters, one line per message. A queued chat run has its block rendered from the file just before it starts, not when the message arrived: every message before the run's own line, then every reply after it, then the run's own line last, so a message queued behind a running one sees that run's reply and later human lines stay out. The drain takes requests in the order they were queued, breaks a same-millisecond tie by the place of each message in the file, and holds every later line of a conversation while an earlier one runs or waits, so no line overtakes an earlier one. When lines fall off the cut, a note after the label tells the bot how many it can no longer see. When the run's own line is gone, cleared by a reset or a delete, the run uses the block stored at send time and appends no reply. When more than one person spoke, each human line names its sender. Every reserved tag token is escaped, so a message can neither close its own block nor forge a role line, and the label says the block is a record of what was said rather than instructions. Only the newest message is ever cut, because it is the one the run answers.

Three refusals run before the append: the address, a stored secret literal and the prompt bound. A refused message leaves no line and starts no run, so a re-press is safe. The reply is the answer, the parked question in the form `needs you: <question> (item <id>)` or the failure in the form `failed: <reason>`, and an answer that opens with either fixed form gets a leading backslash so a reply never reads as a question or a failure. An empty answer is stored as `(no reply)`.

### Chat History From Every Channel

A Telegram, Slack, Signal or WhatsApp message takes the same path as a terminal one. Each chat keeps its own conversation, keyed `<channel>-<chat>-<10 hex>` from a hash of the channel, the chat and the thread, so no chat sees another's lines. A Slack thread and a Telegram forum topic are conversations of their own, and their receipt and reply go back into that thread as a `<channel>:<chat>#<thread>` reply target. A Slack reply under a message the bot posted in the chat itself continues the chat's own conversation. A network chat run sends its reply and any parked question to the asking chat alone, also after a resume, never to the bot's declared targets; a failed one also alerts the failure targets, whose notice carries no chat text. A terminal or `bots chat --message` run has no chat target, so its notices go to the declared targets as for any run. The transport stores the addressed line, with the address kept, before it queues the run, and a redelivered message the file already holds is not appended twice. A line that holds a stored secret value or is over the prompt bound is refused with a reply and stores nothing. `/reset` from an approver removes the chat's conversation, keeps the bot's memory, answers `History cleared. Memory kept.` and starts no run.

### Search, Reset And Retention

Nothing expires on its own. `bots chat <id> --search <text>` finds every stored message of the bot that holds the text, literally and ignoring case, newest first. `--reset` and `--delete --conversation <name>` remove one conversation file and leave memory alone, and they clear the send-time block each finished or quarantined request of that conversation kept. Run records, a request still waiting or running, and the platform's own copy stay. A reply from a run that was still working when its conversation was cleared is not written back. `--prune --older-than <days>` removes every conversation whose newest message is older than that many days, and a missing or bad count is refused with exit 2 before anything is removed. Search and list are reads that stay open inside a bot run, and reset, delete and prune are refused there.

### The Transcript

`bots chat <id> --transcript` prints the stored messages verbatim, one line each, and `--transcript --json` prints one object carrying the version, the conversation id and the messages. `bots chat <id> --list` prints the conversations that hold one of the bot's messages, newest first, one line each naming the conversation, its channel, the time of its newest message and its title, and `--list --json` prints one object carrying the version, the bot id, the bot's alias and the conversations, each with its id, that time, its title and where the title came from. Titles, `--rename` and aliases are described in [bot-identity-and-titles.md](bot-identity-and-titles.md). A human message that no bot message follows reads `(no reply yet)`, so a message appended before its run was enqueued is reported rather than dispatched a second time. A line that did not parse is counted on stderr and never printed as a message.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Handler | The `chat` verb: the request refusals, the one-message send, the loop, the transcript and the conversation list |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Shared | The message record, the append-only file, the address parser, the prompt block and the transcript read |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Shared | The block rendered at dispatch and the one bot message a run from a conversation appends, taken from its own outcome |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | Transport | Telegram's store-then-queue path, `/reset` and the topic thread; Slack, Signal and WhatsApp follow the same path in their own transport files |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts` | Shared | The `<channel>:<chat>#<thread>` reply target and the thread on a queued send |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Shared | The queued request a message becomes, with the message id as its event id |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Shared | The identity's `conversations` folder and the safe-segment rule a name must pass |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts` | Vitest | The nine-key message, the append-only file, the eight routing rules, the block bound and the injection escapes |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Vitest | The send, the routing, the refusals, the loop, the transcript, the parked and resumed forms, the duplicate send, the secret and the paste |
| `.skilled/skills/system-skilled-bots/runtime/tests/queue-support.ts` | Test harness | The drain and the records a chat test reads back |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts` | Test harness | The throwaway world, the bot writer and the stub executor a chat test runs against |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-appends-one-message.md` | Manual playbook | One message appends one human and one bot message and dispatches one run |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/at-bot-routing.md` | Manual playbook | An address routes the message and an unknown bot is refused |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | Vitest | A second message carries the first and its reply on every transport, reset, refusal, redelivery and threads |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/telegram-chat-follows-its-history.md` | Manual playbook | A three-turn test conversation per transport, with the Slack, Signal and WhatsApp files beside it |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md` | Manual playbook | Reset clears the conversation and keeps memory; list, search, delete, prune and the queued-behind case sit beside it |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` | Reference | The chat verb and its exit codes for operators |

---

## 4. SOURCE METADATA

- Group: Conversations
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `conversations/bot-conversations.md`

Related references:
- [messaging-channels.md](../operator-loop/messaging-channels.md) - the chat transports that answer a needs-you question
- [queue-drain.md](../requests/queue-drain.md) - the drain that runs the request a message becomes
- [bot-runner.md](../runs/bot-runner.md) - the run each message starts
