---
title: "Bot Runs: Run, Queue, Drain and Answer"
description: "The bots CLI verbs the run mode covers: run one bot, queue a request, drain the queue, answer a needs-you item, chat with a bot, remember a fact, propose a skill from a finished run and record full access, with the exit codes each returns."
trigger_phrases:
  - "run the bot"
  - "drain the bot queue"
  - "answer the bot"
importance_tier: normal
contextType: reference
version: 1.0.23.0
---

# Bot Runs: Run, Queue, Drain and Answer

Every way a bot run starts goes through `.skilled/bin/bots.cjs`. This reference names the verbs and what their exit codes mean.

---

## 1. OVERVIEW

### Purpose

Give the run mode every verb this reference covers, `run`, `enqueue`, `drain`, `answer`, `chat`, `remember`, `skill propose` and `schedule install`, and the exit codes that tell a refused run from a broken one and from one waiting on the operator.

### When to Use

- Running one bot, and recording who started it with `--as`.
- Queueing a run request from an event and draining the queue.
- Answering a needs-you item so the parked run continues.
- Sending a bot one chat message, or opening the chat loop.
- Adding a fact to the shared memory file or to one bot's own.
- Proposing a skill from a finished run, and answering that proposal's review.
- Recording a bot's `danger-full-access` grant, which only `bots schedule install <id> --full-access` does.

---

## 2. VERBS

| Verb | Does |
|------|------|
| `bots run <id>` | Runs one bot now: in the shared checkout, or in its own worktree for a bot whose isolation is `worktree`. It approves the bot's current `BOT.md` and `bots/config.json` for its unattended runs |
| `bots run <id> --as <name>` | Records who started the run as the run record's `actor`, which `bots activity` prints. Without it the run records the OS user. `--as` follows the same tty rule and name pattern as `bots answer`, so outside a tty the CLI refuses a name that is not the OS user with `bots: --as needs a tty` |
| `bots enqueue <id> --source <name> (--event-id <id> \| --key <key>)` | Queues one run request. An event sent twice is a duplicate. Three sources belong to their own producers and are refused with exit 2: `--source chain` (written only by the drain), `--source answer` (written only by `bots answer`) and `--source git-commit` (written only by `bots enqueue --git-commit`). Giving both `--event-id` and `--key` is refused with exit 2, `bots: enqueue takes --event-id or --key, not both`, because the key would otherwise replace the event id as the dedupe id. A second positional word is refused with `unexpected argument: <word>`, also exit 2 |
| `bots drain` | Claims every queued request once, runs it and routes the outcome. A request for a bot whose definition is unapproved or changed since approval is quarantined as `definition-unapproved` or `definition-drifted`. A pass that leaves work for the next pass ends with exit 1 and writes `bots: <n> request(s) remain in the watched folder for the next pass` to stderr, which is a healthy drain and not a run failure: read it as done, with the next pass carrying the remainder |
| `bots answer <item-id> <text>` | Answers a needs-you item and queues the run that continues it |
| `bots answer <item-id> <text> --as <name>` | Records who answered as the answer's `by`. Without it the answer records the OS user. A name is letters, digits, dot, dash and underscore, at most 64 characters, starting with a letter or digit. Outside a tty the CLI refuses a name that is not the OS user with `bots: --as needs a tty`, so a script cannot answer under another person's name. Two names match only exactly, so `Ada` and `ada` are two people |
| `bots answer <item-id> <text> --scope once\|deny` | Records the answer's scope on the item's grant in the same write as the answer, so `grants.scope`, `grants.grantedBy` and `grants.grantedAt` cannot disagree with `answer.scope`, `answer.by` and `answer.answeredAt`. With no `--scope` the answer records `once`, except a NO: a text of `deny`, `no`, `n` or `reject` (trimmed, any case) records `deny` even when `--scope once` is given, so a refusal is never recorded as an approval. `--scope conversation` is refused `bots: grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always`, and any other value `bots: --scope takes once, deny or always`, both exit 2. The answer's identity is its text and its scope together, so a second answer with another text or another scope is refused `bots: item-answered-differently: answered at <instant>` and the recorded answer stands. The write takes an exclusive lock beside the item, and a lock held by a live process is waited on for up to 2,000 ms before the answer is refused `bots: item-busy: held by pid <pid> since <instant>`, where retrying the same answer is safe |
| `bots answer <item-id> <text> --scope always --expires <hours>` | Approves the item once and writes a standing grant for the item's bot and kind of action that ends after 1 to 24 whole hours, then prints `bots: grant <bot>.<kind> lets <bot> <kind> without asking until <instant>` before the resume line. While it lasts, that bot's next question of that kind is answered `approve` for the operator, with no notice sent. The grant is written before the answer, so a refusal leaves the item open: no `--expires` exits 4 with `bots: grant-expiry-required` and more than 24 hours with `bots: grant-expiry-over-cap: <hours>`, also on an item already answered, a NO with `bots: grant-answer-is-no`, the kind `other` with `bots: grant-kind-too-wide: other` and an item the question gate did not raise (a review item, the fatigue question or a choice question) with `bots: grant-item-unsupported: <kind, fatigue or options>`, and an item already answered with `bots: grant-item-unsupported: answered`. `--expires` with any other scope exits 2 with `bots: --expires needs --scope always`. Inside a bot run it exits 2 with `bots: child-write-refused` |
| `bots grants list [--json]` | Prints one line per live standing grant, `<grant-id>\t<bot>\t<kind>\tuntil <instant>\tby <operator>`, lowest id first, or `bots: no live grants`. `--json` prints `{"version": 1, "grants": [...]}`. A grants folder that cannot be listed exits 1 with `bots: grants-unreadable` |
| `bots grants revoke <grant-id>` | Ends one standing grant now and prints `bots: grant <grant-id> revoked; its bot asks again`. An id that is not `<bot>.<kind>` exits 4 with `bots: grant-id-invalid: <id>` and an id with no grant with `bots: grant-unknown: <id>`. Every form of both grant verbs exits 2 inside a bot run with `bots: child-write-refused: grants is refused inside a bot run` |
| `bots answer <item-id> confirm` or `reject` | On a `memory-proposal` item, `confirm` appends the fact to the proposing bot's memory file with the answering operator as its actor and `bot:<botId> (run <runId>)` as its source, and `reject` appends nothing. A NO (`deny`, `no` or `n`) reads as `reject`. Both close the item, queue no run and print `bots: item <id> answered; memory-proposal review recorded`. Any other text exits 4 with `bots: review-answer-invalid: <text>`, and a confirm into a full file exits 4 with `bots: memory-full` and leaves the item open |
| `bots answer <run-id> confirm` or `reject` | On a `skill-proposal` item, whose id is the run the proposal came from, `confirm` or a NO records the decision in `answer.json` beside the proposal, queues no run and prints `bots: item <id> answered; skill-proposal review recorded`. A `confirm` also installs the reviewed draft as `.skilled/skills/<name>/SKILL.md` under the skilled tree and prints a second line, `bots: skill <name> installed at <path>`, or `unchanged` when the same bytes are already there. A draft over 16,384 bytes exits 4 with `bots: skill-too-large`, a name that already held a skill when it was proposed with `bots: skill-exists: <name>`, a skill folder or `SKILL.md` that is a link or not a plain folder or file with `bots: skill-target-unsafe: <name>`, a missing draft with `bots: proposal-draft-missing: <name>` and a draft holding a stored secret or a hidden character with `bots: proposal-secret` or `bots: proposal-hidden-character`, each before the answer is written. A write that fails after the answer exits 4 with `bots: skill-unwritten`, and the same confirm sent again retries the install. A NO (`deny`, `no`, `n` or `reject`) reads as `reject`. Any other text exits 4 with `bots: review-answer-invalid: <text>`. The pin is checked before the answer is written, so a target whose bytes changed since the proposal read it, a target that appeared where none was read and a target that vanished all exit 4 with `bots: proposal-stale: <name>` and leave the item open. A proposal file that does not read settles nothing, and the answer still lands |
| `bots answer <item-id> dismiss` | On a `failure-notice` item, which a local-only bot raises once on its first failure in a row, `dismiss` closes the item and queues no run. Any other text exits 4 with `bots: review-answer-invalid: <text>`. The item names a failed run that is already closed, so no answer resumes anything |
| `bots chat <id> [--message <text> \| --transcript [--json] \| --list [--json]] [--conversation <name>]` | Sends one message to a bot as one queued run and appends the message and the bot's reply to a conversation file under the state root, named `<id>` unless `--conversation` names another. `@<bot-id>` at the start of the message sends it to that bot instead. With none of the three it opens a loop with readline history and tab completion that sends each typed line as one message and a bracketed paste as one message, and `/exit` or `/quit` leaves with exit 0. `--message -` reads the text from stdin. `--transcript` prints the conversation and `--json` prints `{"version": 1, "conversationId": "<id>", "messages": [...]}`. `--list` lists the conversations that hold one of the bot's messages, newest first, and `--json` prints `{"version": 1, "botId": "<id>", "alias": <alias or null>, "conversations": [{"conversationId": "<name>", "lastMessageAt": "<instant>", "title": <title or null>, "titleSource": "operator" | "auto" | null}]}`. It is a read, so it stays open inside a bot run, and it refuses `--message`, `--transcript` and `--conversation` with exit 2. A bot it cannot route exits 4 with `bots: bot-unknown: <id>` and a message holding a stored secret exits 4 with `body-secret`, and nothing is appended. The exit of `--message` is the run's own when it runs: 0 completed, 1 failed and 5 parked on a question, and 6 when the line was saved and waits for a free bot or for its model provider |
| `bots remember <fact> [--bot <id>] [--type <type>] [--as <name>]` | Appends one fact to the shared memory file, or to the bot's own file with `--bot`, and prints its index and the file path. `--type` is `user`, `general`, `feedback` or `reference`, default `general`, and `--as` follows the same tty rule as `bots answer`. A fact over 400 characters exits 2 with `bots: memory-entry-too-long: <n>`, a full file exits 4 with `bots: memory-full` and a fact holding a known secret exits 4 with `bots: memory-secret: <key>`. Inside a bot run it exits 2 with `bots: child-write-refused: remember runs no write inside a bot run` |
| `bots remember --list [--bot <id>] [--json]` | Prints the path with its entry and byte counts, then each entry with its 8-hex id, type, date, actor, source and text, and writes nothing. `--json` prints one document. A bot run may read it |
| `bots remember --forget <entry-id> [--bot <id>]` | Removes the entry whose id `--list` printed. An id that is not eight lowercase hex characters exits 2 with `bots: --forget takes an entry id`, and an id that names no entry exits 2 with `bots: memory-entry-unknown: <entry-id>` |
| `bots skill propose <run-id> [--name <skill-name>]` | Turns one finished run into a draft skill with no model call. It reads the run record, writes `SKILL.md` and `proposal.json` into the identity's `proposals/<run-id>` folder under the state root, then raises one `skill-proposal` item whose id is the run id and whose bot id is `skill-proposals`, and prints `bots: proposal for skill <name> written at proposals/<run-id>`. `--name` defaults to the run's bot id and takes lowercase letters, digits and dashes, starting with a letter or digit. `proposal.json` pins the target's revision as the SHA-256 of `.skilled/skills/<name>/SKILL.md` under the skilled tree, or `null` when no such file exists. Nothing lands in the skills tree until a `confirm` on the review item installs the draft. Every check runs before the first write, so a refusal leaves the state root unchanged. A `--name` that is not a skill name exits 2 with `bots: --name takes a skill name`. An unknown run id exits 4 with `bots: run-record-missing`, a name the runtime refuses exits 4 with `bots: skills-name-invalid`, a draft holding a stored secret exits 4 with `bots: proposal-secret`, a draft holding a character a terminal does not show exits 4 with `bots: proposal-hidden-character`, a run that already holds a review item exits 4 with `bots: review-already-exists`, a target that cannot be read exits 4 with `bots: target-unreadable` and a write that fails exits 4 with `bots: proposal-unwritten` |
| `bots schedule install <id> --full-access` | The only way a definition's `danger-full-access` sandbox is honored. Without it a declared `danger-full-access` runs at `workspace-write`. It needs a tty (`bots: --full-access needs a tty`). For a bot whose trigger is not cron it records the grant in the install record and installs no schedule, printing `bots: <id> has a <kind> trigger, so full access is recorded and no schedule is installed`. Without the flag such a bot is still refused `trigger-not-cron` |
| `bots stop <bot>` | Asks the bot's live run to end: writes the run's stop request, which its control timer reads, and waits up to 20 seconds for the run to close. It ends the group of any leftover child the run left working, then prints the line the run record gives. A bot with no live run exits 4 with `bots: no-live-run` |
| `bots workflow approve <workflow-id>` | Stores the SHA-256 of the workflow file an operator approved, under the state root, which is what lets a chain start. Read the id from `bots workflow check` |

Each verb takes `--repo <path>` for the consumer checkout. Read the item id for `bots answer` from `bots inbox`, which the status mode owns.

The answer stored on the item carries `surface`, which reads `terminal` from `bots answer` and the screen and `channel:<name>` from a chat transport: `channel:telegram`, `channel:slack`, `channel:signal`, `channel:whatsapp` and `channel:terminal` for the terminal transport.

The grant records why the bot asked and what the answer allowed: [approval-ladder.md](approval-ladder.md) explains the ladder's rungs and the two scopes.

A queued request runs only once the bot is approved: a hand-typed `bots run <id>`, `bots enable <id>` or an install approves it. Only the installed schedule passes `--schedule-index`, so a hand-typed `bots run <id> --schedule-index <n>` exits 2.

A failed run tells its delivery targets only on the first failure in a row. A later failure of the same streak sends nothing and records the no-send entry with evidence `failure-streak`, until a success or `bots enable` starts a new streak. A first notice that failed to send is tried again on the next failure, a refusal never counts toward the streak, and a refusal that carries a failure class still tells its targets.

`answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `stop`, `enqueue`, `drain`, `schedule` and `intake` are refused `bots: child-write-refused` (exit 2) when a bot child's run marker (`SKILLED_BOT_RUN_ID` or `AI_SESSION_CHILD=1`) is in the environment. `bots setup` and `bots channel setup` are refused in every form, `--check` included, with `bots: child-write-refused: setup runs no write inside a bot run`, before their own argument checks. `bots intake listen` is refused before its own argument checks, with `bots: child-write-refused: intake runs no write inside a bot run`, so a missing provider or a bad port never reaches the parser. It is a bar against the ordinary case and not an authentication.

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
| 0, 2 or 4 | `bots skill propose`: 0 when the draft and its review item are written, 2 for a usage refusal or a bot child's run marker, 4 when the run record, the name, the target or the review refuses |

A run that ends at exit 5 holds every later run of that bot until its item is answered. After the answer, the bot's scheduled and queued runs keep waiting until the queued resume has run.

Exit 6 comes from a chat send alone, never from a run. Nothing was lost, because the line was already written to the conversation.

---

## 4. SAFETY

A run dispatches a real executor, which may call a model and, under shared isolation, change the checkout. Confirm the bot id and the repository before running it, and never start a run only to test routing.
