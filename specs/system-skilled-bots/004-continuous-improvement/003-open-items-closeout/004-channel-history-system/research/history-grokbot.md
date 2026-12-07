# Grok Bot: how it keeps conversation history

Grok Bot is a closed product, so this reads its public docs only, fetched on 2026-12-05. Sources: [C] `docs.grok.com/grok-bot/chat-and-collaboration.md`, [B] `docs.grok.com/grok-bot/bots.md`, [N] `grok.com/news/designing-grok-bot` (3 September 2026). The `docs.x.ai` and `x.ai` addresses redirect to these. No code exists to cite, and nothing below was run. The operator's "grokbot" is taken to mean this product. "codex dots" has no exact match, so the Codex CLI clone stands in for it (`history-codex.md`).

## Identity and start

- Each bot has its own conversation, and the bot, not the conversation, is the object a user returns to [B][N].
- Work can start from a schedule, an event or another bot [N]. Group chats hold two to six bots [C].

## Per bot and per user

- Each bot has its own memory. A few facts, such as name and time zone, are shared across all of a user's bots [B].
- In a group, bots keep separate memory, but everyone in the group can read what a bot says [B]. A team bot saves nothing about a person for the team [B].

## What a turn sees

- Memory lets a bot keep its role "without replaying every prior message" [B]. How many prior messages a turn includes is not stated.
- Memory holds preferences, rules, facts and "summaries from its work". The bot decides what to keep and "doesn't ask first". A user views or corrects memory by asking in chat [B].
- The transcript separately shows tool activity, files and approvals [C].

## Reset, retention and copies

- Reset starts the conversation history over and keeps memory, files, routines and settings [B].
- Deleting a bot erases its conversations and memory and cannot be undone. Hiding a bot keeps its history. No retention period is stated [B][C].
- Duplicating a bot or sharing a template never carries conversation history or learned memory [B].

## Search and concurrency

- One search covers messages and files across chats, with a "search older" step [C].
- A user can send another instruction while work runs, and a direct message "can redirect the current turn". "Stop now" ends work without undoing finished actions [C]. Queueing or merging is not stated.

## Channels

- Slack: a personal bot answers a Slack DM in the app chat, not in Slack. A team bot replies in the same Slack thread [C]. Other channels are not stated.

## What fits a file-based orchestrator of headless CLI runs

The parts that carry over without a server are the split between a chat log and a bounded memory file, a reset that clears the log and keeps memory, history that never travels with a copied bot, one search across a bot's conversations and a thread-scoped reply for team channels.
