---
title: "Bot identity and session titles"
description: "Names each chat conversation by its first message with an operator rename, gives a bot an optional unique alias it is shown and addressed by, and reads an optional per-bot AGENTS.md before the body of every run and chat."
trigger_phrases:
  - "conversation title"
  - "rename a chat"
  - "bot alias"
  - "bot agents md"
version: 1.0.4.0
---

# Bot identity and session titles

## 1. OVERVIEW

Names each chat conversation by its first message with an operator rename, gives a bot an optional unique alias it is shown and addressed by, and reads an optional per-bot `AGENTS.md` before the body of every run and chat.

An operator with several sessions needs to tell them apart, a bot needs a name people use, and its tone and rules belong in one file apart from the task. Each bot already has its own memory file beside the shared one, so memory needs nothing new.

---

## 2. HOW IT WORKS

### Session Titles

A conversation's title is the operator's when `bots chat <id> --rename <title> [--conversation <name>]` wrote `<id>.title.json` beside the conversation file, and otherwise it is derived on every read from the first human message: the leading `@<address>` dropped, control, bidi and zero-width characters removed, white space collapsed to one line and the text cut at a word to 60 user-perceived characters and 240 code units with `…`, so a cut never splits an emoji and combining marks cannot stretch it. The scan runs on the text as typed and with invisible characters dropped. No model makes it, and a first message that holds a stored secret value or a token prefix gives no title, in the list, the search and the chat loop's opening line alike. When the vault cannot be read, the list and the search still answer with every title withheld and say so on stderr. A rename is cleaned the same way, may start with `-` as free text the way `--message` may, and holds up to 80 characters and 320 code units, and is checked again each time it is shown; an empty one exits 2, and one too long, holding a secret, or naming a conversation with no file is refused `title-too-long`, `title-secret` or `conversation-missing` with exit 4. The conversation file is never changed for a title. The terminal screen draws the title in the Chat pane's title, the picker and the Chat fields, cleaned again and cut by display cells, and `t` there runs the same `--rename`, showing its refusal on the notice row. `--list` prints the title as its last column, `--list --json` carries `title` and `titleSource` (`operator`, `auto` or null), and `--search` prints `[<title>]` after the conversation id with `title` on each JSON hit. A reset, a delete or a prune removes the title file with the conversation, so a reset chat is named again by its next first message. Telegram, Slack, Signal and WhatsApp conversations get their titles the same way.

### Alias

`alias` is an optional `BOT.md` key with the id's characters and at most 32 of them, refused `alias-invalid` otherwise. An address resolves to an id first and an alias second, so `@<alias>` reaches the bot wherever `@<id>` does: `bots chat` messages and its positional bot, the chat loop, the terminal chat and the four network chats, each of which stores and queues the message under the id. An alias two bots share is refused `alias-ambiguous`, and the checker fails `duplicate-alias` and `alias-id-clash` before anything installs. The CLI reply head, the working and waiting notices, the chat loop and the terminal chat show the alias. The terminal screen draws it wherever it names a bot, the bots column, the compact tiles, the Activity, Inbox and Routines rows, a turn's line, the composer, the pane title and the desktop notices, keeps `<alias> (<id>)` where a bot is picked or examined, and offers `@<alias>` and `@<id>` in the composer's at-sign list. `bots status --json` carries `alias` on each bot row and `checkout.aliases`, and `chat --list --json` carries the listed bot's `alias`. Records, memory and approvals stay keyed by the id.

### The Bot's AGENTS.md

An optional `bots/<id>/AGENTS.md` holds who the bot is and how it behaves. Every freshly composed run and chat prompt carries it after the memory blocks, the skills, the decision line and the recovery line, and just before the body, under `--- Bot personality and standing rules: bots/<id>/AGENTS.md ---`. Only a regular file counts, a blank one adds nothing, a link or folder is refused `agents-md-unreadable` and a file over 8,192 bytes `agents-md-too-large`. It passes the body's secret check. The definition approval carries its digest, so a file added or changed later makes every unattended run and chat refuse `definition-drifted` until `bots enable`, an install or a hand run approves it. The checker prints its size or fails it.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Shared | `autoTitle`, `titleFile`, `readTitle`, `renameConversation`, the title on list and search, `resolveBotAddress`, `botAliases` and `botDisplayName` |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Shared | The `alias` key and `readAgentsFile` with its cap |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Shared | The `agents` block of `buildBotPrompt` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | The read, the secret scan and the hand-off of `AGENTS.md` |
| `.skilled/skills/system-skilled-bots/runtime/lib/approval.ts` | Shared | `agentsDigest` in the definition approval |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Shared | `alias` on bot rows and `aliases` on the checkout scope |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | Transport | The address resolved to the id; Slack, Signal and WhatsApp follow the same lines |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Checker | `duplicate-alias`, `alias-id-clash` and the `agents-md` findings |
| `.skilled/bin/bots.cjs` | Handler | `--rename`, the title column and label, the positional alias and the alias display |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | Terminal screen | The alias lookup, the shown names, the conversation title and the rename prompt |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs` | Terminal screen | `title_line`, the second clean of a title before it draws |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-identity.vitest.ts` | Vitest | Titles, rename, alias resolution and display, the checker, the status payload and `AGENTS.md` |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | Vitest | `@<alias>` on all four network transports |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | Integration | The alias and title draws, the rename prompt and its refusals, and the at-sign bot rows |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-and-rename.md` | Manual playbook | BOT-160 to BOT-167 sit beside it, and BOT-170 to BOT-179 cover the terminal screen |

---

## 4. SOURCE METADATA

- Group: Conversations
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `conversations/bot-identity-and-titles.md`

Related references:
- [bot-conversations.md](bot-conversations.md) - the conversation file a title names
- [bot-definition-contract.md](../definition/bot-definition-contract.md) - the closed key set `alias` joins
- [bot-memory.md](../memory/bot-memory.md) - the shared and per-bot memory files every run reads
