---
title: "Bot conversations"
description: "Sends each chat message to one bot as one run, keeps the exchange in one append-only conversation file per identity and prints the stored transcript back."
trigger_phrases:
  - "bot conversations"
  - "bots chat"
  - "chat transcript"
  - "at-bot routing"
version: 1.0.3.0
---

# Bot conversations (bots chat)

## 1. OVERVIEW

Sends each chat message to one bot as one run, keeps the exchange in one append-only conversation file per identity and prints the stored transcript back.

A person talks to a bot from a terminal instead of writing a request file, and the file that results is the record of what was said. The same file feeds the next run's prompt, so a conversation carries its own history with no database and with no rewrite of anything already written.

---

## 2. HOW IT WORKS

### One Message, One Run

`bots chat <id>` sends one message to one bot, and each message is one run. The message is appended to the conversation file first and then exactly that request is drained, so the reply printed at the terminal answers this message and never another conversation's. `--message -` reads the text from stdin, so a pasted token never sits in a process table. With neither `--message`, `--transcript` nor `--list` the verb opens a loop that `/exit` or `/quit` leaves, and a line that starts with `/` is a command, so a message that must start with a slash is sent with `--message`.

The exit of a send is the run's own: 0 when it completed, 1 on a run failure, 2 on a usage error, 4 when the message was refused and 5 when the run parked a question. A parked run prints the command that answers it, and the loop itself exits 0 however its runs ended, because each outcome is already a message in the file. Inside a bot run a send is refused `child-write-refused` with exit 2, while `--transcript` and `--list` stay open because they write nothing.

### The Conversation File

One conversation is one append-only file under the identity's `conversations` folder, one JSON message per line. Every line carries the same nine keys: the schema version, the message id, the conversation id, the bot id, the role, the text, the stamp, the run id and who said it. A line is written once and never rewritten, and a line that does not parse is skipped and counted rather than repaired, so one bad line costs one message and never the whole file. A torn last line is reported on stderr, and a missing file reads as no messages and creates nothing, because a read is never a write.

A stored message keeps its line feeds and drops every other control character, so a pasted stack trace stays one message and a terminal escape never reaches a pane. The conversation belongs to the identity rather than to one bot, so several bots share one file and `--conversation <name>` names which conversation it is. The name defaults to the bot id and must be a safe segment.

### At-Bot Routing

A message that starts with `@<bot-id>` routes to that bot for that one message and never changes the conversation's own bot. Only the first token can address, the token must name an authored bot with a `BOT.md`, and the address stays in the stored text so the bot reads who was addressed. A name with no `BOT.md` is refused `bot-unknown` with exit 4, and an address with nothing after it is refused `address-without-message` with exit 2. Neither appends a line.

### The Prompt Block

The run receives the conversation as a labelled `<conversation id="...">` block holding the newest 40 messages within 8,000 characters, one line per message. Every reserved tag token is escaped, so a message can neither close its own block nor forge a role line, and the label says the block is a record of what was said rather than instructions. Only the newest message is ever cut, because it is the one the run answers.

Three refusals run before the append: the address, a stored secret literal and the prompt bound. A refused message leaves no line and starts no run, so a re-press is safe. The reply is the answer, the parked question in the form `needs you: <question> (item <id>)` or the failure in the form `failed: <reason>`, and an answer that opens with either fixed form gets a leading backslash so a reply never reads as a question or a failure. An empty answer is stored as `(no reply)`.

### The Transcript

`bots chat <id> --transcript` prints the stored messages verbatim, one line each, and `--transcript --json` prints one object carrying the version, the conversation id and the messages. `bots chat <id> --list` prints the conversations that hold one of the bot's messages, newest first, one line each naming the conversation and the time of its newest message, and `--list --json` prints one object carrying the version, the bot id and the conversations, each with its id and that time. A human message that no bot message follows reads `(no reply yet)`, so a message appended before its run was enqueued is reported rather than dispatched a second time. A line that did not parse is counted on stderr and never printed as a message.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Handler | The `chat` verb: the request refusals, the one-message send, the loop, the transcript and the conversation list |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Shared | The message record, the append-only file, the address parser, the prompt block and the transcript read |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Shared | The one bot message a run from a conversation appends, taken from its own outcome |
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
