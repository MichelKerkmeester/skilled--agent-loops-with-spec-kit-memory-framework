---
title: "skilled-bot-execution"
description: "Run mode of system-skilled-bots: run, queue, drain or answer a bot, chat, link a channel and write memory or a skill proposal."
version: 1.0.7.0
---

# skilled-bot-execution

> The run mode of `system-skilled-bots`. It starts a bot run through `.skilled/bin/bots.cjs`, queues or drains run requests, answers a needs-you item so the parked run continues, chats with a bot, links a chat channel and writes a bot's memory or a skill proposal.

---

## 1. OVERVIEW

The run mode is the one mode that starts an executor. A run dispatches a real executor, which may call a model and, under shared isolation, change the consumer checkout. Every request therefore names the bot id and the repository before anything runs. The table names what it covers and what it hands to the sibling modes.

| Aspect | What it gives you |
|---|---|
| **Use it for** | A request to start a run of one bot, or to queue a run from an event. A request to drain the bot request queue. A request to answer a bot's open question so its run continues. A request to chat with a bot, to link a chat channel, to write a bot's memory or to turn a finished run into a skill proposal |
| **Command** | `/bots:run` |
| **Tools** | Read, Bash, Grep, Glob. Bash runs `node .skilled/bin/bots.cjs`, the whole CLI, and this mode's scope is the verbs in section 2 |
| **Hands off** | Reading which items are open, which is `bots inbox` and belongs to the status mode. Putting a bot on a schedule, which the schedule mode owns through launchd |

`bots answer` lives here because answering an item queues the run that continues the parked one. `bots remember` lives here because it writes a bot's memory, and `bots answer` confirms or rejects a fact a bot proposed. `bots skill propose` lives here because it raises one review item that `bots answer` confirms or rejects. `bots chat` lives here because each message it sends is one bot run. `bots channel` lives here because a chat answers a needs-you item and starts a run the same way `bots answer` and `bots chat` do. The hub's `skilled-bot-execution` signal and the packet's own `ROUTER.md` both route to the same reference leaf.

---

## 2. VERBS

The mode runs twelve verbs. Each takes `--repo <path>` for the consumer checkout.

```text
bots run <id> --repo <path>
bots enqueue <id> --source <name> (--event-id <id> | --key <key>) --repo <path>
bots drain --repo <path>
bots answer <item-id> <text> --repo <path>
bots remember <fact> [--bot <id>] [--type <type>] --repo <path>
bots skill propose <run-id> [--name <skill-name>] --repo <path>
bots chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>] --repo <path>
bots channel <action> --repo <path>
bots grants list [--json] --repo <path>
bots grants revoke <grant-id> --repo <path>
bots workflow approve <workflow-id> [--json] --repo <path>
bots stop <bot> --repo <path>
```

`bots run` starts one bot now, in the shared checkout or, for a bot whose isolation is `worktree`, in its own worktree. `bots enqueue` queues one request, and an event sent twice is a duplicate. `bots drain` claims every queued request once and routes each outcome. `bots answer` answers a needs-you item and queues the run that continues it. Read the item id from `bots inbox`, which the status mode owns.

`bots remember` appends one fact to the shared memory file, or to the bot's own file with `--bot`, and `--list` reads the facts and `--forget` removes one. `bots skill propose` writes a draft `SKILL.md` and a `proposal.json` from one finished run into the state root and raises one review item to answer with `confirm` or `reject`. `bots chat` sends each message as one run and appends the message and the reply to a conversation file under the state root. `bots channel` holds `roster`, `link`, `unlink`, `list`, `listen`, `send`, `drain` and `setup`, and its setup per transport is in [`references/messaging-channels.md`](./references/messaging-channels.md). `bots channel setup <channel>` runs the whole of one channel's setup from the stored secret to the linked chat and asks for one typed yes before it installs a tool or a job. `bots channel listen <channel>` runs one transport in the foreground until stopped, so it is the operator's own call in a terminal, and the kept-alive listener job belongs to the schedule mode as `listen:<channel>`. `bots grants list` prints each live standing grant and `bots grants revoke` ends one, `bots workflow approve` approves one workflow file by its hash, and `bots stop` ends a bot's run in flight.

---

## 3. EXIT CODES

| Exit | Meaning |
|------|---------|
| 0 | Completed |
| 1 | Run failure |
| 2 | Usage |
| 3 | Recursion guard |
| 4 | Refused before dispatch |
| 5 | Awaiting decision: the run parked a needs-you item |
| 6 | Waiting for a free bot: a chat message that was saved and queued, which runs when the bot is free |

Report exit 5 as a parked question rather than a failure. A run that ends at exit 5 holds every later run of that bot until its item is answered. Report exit 6 as a saved message that waits rather than a failure, since only a chat send returns it and its line is already in the conversation.

---

## 4. HOW TO USE

1. Confirm the bot id, or the needs-you item id for an answer, and the repository.
2. Run the one verb the request names, with `--repo <path>`.
3. Read the exit code against the table in section 3.
4. Report the verb, its exit code and what the code means.

Never start a run only to test routing. Routing is checked by replaying the request through the hub, not by running a bot.

---

## 5. FILES

- `SKILL.md`: the run workflow, its rules and its success criteria.
- `ROUTER.md`: the packet machine router.
- `references/run-queue-and-answer.md`: the run verbs and their contract.
- `references/approval-ladder.md`: the approval ladder's rungs and the two answer scopes.
- `references/messaging-channels.md`: the `bots channel` setup per transport, its checks and its failure table.
- `changelog/`: release notes for this packet.

---

## 6. VERIFICATION

The hub's structural gate verifies the packet's shape:

```bash
node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots
```

The run passes when it ends with `OK: parent-skill-check`. A routing replay with a real run request confirms the hub selects this mode, because the structural gate asserts presence and never reachability.

---

## 7. RELATED

- [`SKILL.md`](./SKILL.md): the run workflow, its rules and its success criteria.
- [`ROUTER.md`](./ROUTER.md): this packet's machine router.
- [`references/run-queue-and-answer.md`](./references/run-queue-and-answer.md): the run verbs and their contract.
- [`references/approval-ladder.md`](./references/approval-ladder.md): the approval ladder's rungs and the two answer scopes.
- [`references/messaging-channels.md`](./references/messaging-channels.md): the `bots channel` setup per transport, its checks and its failure table.
- [`../README.md`](../README.md): the hub overview with all four modes.
- [`../mode-registry.json`](../mode-registry.json): the packet registration this mode resolves through.
