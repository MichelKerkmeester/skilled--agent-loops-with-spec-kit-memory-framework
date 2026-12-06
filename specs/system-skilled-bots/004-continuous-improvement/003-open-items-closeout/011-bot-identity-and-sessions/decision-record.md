---
title: "Decision Record: Phase 11: bot-identity-and-sessions"
description: "The design of chat session titles, the per-bot alias and the per-bot AGENTS.md, checked against the runtime code, with the memory check that found no gap."
trigger_phrases:
  - "bot identity decision record"
  - "conversation title design"
  - "bot alias design"
  - "per bot agents md design"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions"
    last_updated_at: "2026-12-06T06:30:00Z"
    last_updated_by: "runtime-lane-writer"
    recent_action: "Wrote the four ADRs before the runtime build"
    next_safe_action: "Build the runtime half red first against ADR-001 to ADR-003"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/conversation.ts"
      - ".skilled/skills/system-skilled-bots/runtime/lib/definition.ts"
      - ".skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "design-011-bot-identity-and-sessions"
      parent_session_id: null
    completion_pct: 50
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 11: bot-identity-and-sessions

<!-- SPECKIT_LEVEL: 3 -->
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

Paths below are relative to `.skilled/skills/system-skilled-bots/` unless they start with `specs/` or `.skilled/`. Every `file:line` in our code was read on 2026-12-06 at commit `04a241ef5e1`. Reference clones sit under `specs/system-skilled-bots/context/` in the primary checkout. The operator's rulings are Q159 to Q162 in the parent `decision-record.md`. No reference code is lifted, so no `THIRD_PARTY_NOTICES.md` row is added: the references below shaped the design only.

---

<!-- ANCHOR:adr-001 -->
## ADR-001: A session title is derived from the first message and kept beside the file only when renamed

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Runtime lane of child 011, against Q160 |

---

<!-- ANCHOR:adr-001-context -->
### Context

A conversation is one append-only JSON-lines file, `<identity>/conversations/<id>.jsonl`, never rewritten (`runtime/lib/conversation.ts:5-11`, `runtime/lib/conversation.ts:102-105`). `listConversations` returns only the id and the newest message time (`runtime/lib/conversation.ts:846-888`), and `bots chat --list` prints `<id>  <channel>  <time>` (`.skilled/bin/bots.cjs:1142-1160`), so two sessions read alike unless the operator remembers their ids. Search hits carry the id and the message (`runtime/lib/conversation.ts:963-987`). A reset, a delete and a prune all go through `removeConversation`, which unlinks one file and clears the blocks its finished requests kept (`runtime/lib/conversation.ts:941-960`, `runtime/lib/conversation.ts:996-1007`). The four network transports store channel lines through `storeChannelMessage` (`runtime/lib/conversation.ts:795-839`).

Claude Code, the operator's reference, gives every session a short summary it derives itself and lets the person replace it with `/rename`, and its resume picker lists sessions by that name. OpenBot (MIT) calls an unnamed conversation by "the person's first words" (`OpenBot-main/shared/conversation-title.ts:1-16`). Codex (Apache-2.0) keeps a thread name apart from the thread and refuses a name that is empty after trimming (`codex-main/codex-rs/core/src/util.rs:89-97`).

### Constraints

- History and title stay separate: the conversation file is never rewritten for a title.
- No model call makes a title, so the same file always gives the same title.
- A secret never reaches a title, and the cap keeps a title to one listing line.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: the shown title is the operator's title when one was set, else an automatic title derived on every read from the conversation's first human message. Only a rename writes a file, `<identity>/conversations/<id>.title.json`, beside the conversation file.

**How it works**:
- **Automatic title** (`autoTitle`): the first human message in file order loses a leading `@<address>` token, its line feeds and runs of space collapse to one space, and the rest is trimmed. Up to 60 characters it is the title. Longer, it is cut at the last space inside the first 60 characters when that space falls at character 30 or later, else at 59 characters, and `…` is added. The secret scan runs on the whole message text, never only the cut, with the same detector the chat send uses (`findSecretLiteral`, `runtime/lib/dispatch.ts:407-419`): stored secret values when the caller has them, the token prefixes always. A match gives no title, so the listing shows the id alone. A conversation with no human message has no automatic title.
- **Rename**: `bots chat <bot> --rename <title> [--conversation <name>]`, the conversation defaulting to the bot's id as every other chat form does (`.skilled/bin/bots.cjs:1087`). The title is cleaned like a message, line feeds become spaces, space runs collapse and the ends are trimmed. An empty title is a usage error, exit 2. A title over 80 characters is refused `title-too-long`, one that holds a secret literal `title-secret` naming the key or prefix and never the value, and a conversation with no file `conversation-missing`, each exit 4, so a rename never leaves a title with no conversation. The file holds `{"version":1,"title":...,"renamedAt":...,"by":...}`, mode 0600, written atomically through `writeStateFile` (`runtime/lib/state-root.ts`). A rename is a write, so it is refused inside a bot run by the guard that already refuses every chat form but the reads (`.skilled/bin/bots.cjs:3611-3616`).
- **Shown**: `--list` prints the title as a last column; its JSON entries gain `title` and `titleSource` (`operator`, `auto` or null). `--search` prints `[<title>]` after the conversation id; its JSON hits gain `title`. `--transcript --json` keeps its envelope, because a contract golden pins its keys (`specs/system-skilled-bots/003-openbot-parity-build/contracts/fixtures/chat-transcript.json`, checked at `runtime/tests/cli-chat.vitest.ts:190`) and the Chat tab already reads the conversation list for its picker. The chat loop's opening line names it. The Chat tab reads these fields; drawing them and the rename key are the crate half's.
- **Reset, delete and prune**: `removeConversation` also unlinks the title file, even when the conversation file was already gone, so a cleared conversation's operator title goes with it. The next first message of a reset chat names the conversation again.
- **Channel conversations**: a Telegram, Slack, Signal or WhatsApp conversation gets its automatic title from its first stored line, address stripped, with no change to any transport. It is renamed from the CLI with `--conversation <channel id>`; no chat command renames it.
- A file `<id>.title.json` never looks like a conversation, because a listing reads only `.jsonl` names (`runtime/lib/conversation.ts:861-863`).
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Derive on read, file only for a rename** | No second write on the send path; every conversation that predates the feature and every channel conversation gets a title with no transport change; nothing to drift | The scan runs on each listing | 9/10 |
| Write the automatic title at the first send | The listing reads one small file | A second write on four send paths; old conversations stay untitled; a reset must also re-arm the first-send write | 6/10 |
| A title line inside the conversation file | One file | Rewrites or special lines in an append-only record that every reader parses | 2/10 |
| A model-made summary (Claude Code's own) | Better wording | A model call per conversation, not deterministic, and its text could carry what the person typed | 3/10 |

**Why this one**: the title is a pure function of a file that is never rewritten, so it cannot drift, and the only state it adds is the operator's own choice.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- `bots chat --list`, `--search` and the Chat tab tell sessions apart by what was asked.

**What it costs**:
- A listing reads each conversation's first human line and scans it. Mitigation: the scan is one matcher pass per message (`runtime/lib/dispatch.ts:408-411`), and a listing already reads every file in full.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A stored secret added after a message was sent would show in that message's title | M | The scan runs at read time with the stored values the CLI collects, so a value stored later hides the title too |
| A title file left by a crash between the two unlinks | L | A listing never reads a title without its `.jsonl`; the next rename of a new conversation of that id overwrites it, and a reset removes it |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | A listing names ids and times only (`.skilled/bin/bots.cjs:1157-1158`) |
| 2 | **Beyond Local Maxima?** | PASS | Four options weighed above |
| 3 | **Sufficient?** | PASS | One pure function and one small file per rename |
| 4 | **Fits Goal?** | PASS | Q160 asks for an automatic title and a rename |
| 5 | **Open Horizons?** | PASS | A chat command that renames would call the same `renameConversation` |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `runtime/lib/conversation.ts`: `autoTitle`, `titleFile`, `readTitle`, `conversationTitle`, `renameConversation`; `listConversations` and `searchConversations` carry the title; `removeConversation` unlinks the title file.
- `.skilled/bin/bots.cjs`: the `--rename` form, the title column, the search label and the JSON keys.

**How to roll back**: revert the commit. Title files left in the state root are never read by the older code, because a listing reads only `.jsonl` names.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: An optional alias key, unique in the checkout, shown and addressable like an id

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Runtime lane of child 011, against Q161 |

---

<!-- ANCHOR:adr-002-context -->
### Context

A `BOT.md` frontmatter key outside a closed set is refused `unknown-key` (`runtime/lib/definition.ts:139-162`, `runtime/lib/definition.ts:343-344`). The brief and `USER-GUIDE.md:181` call that set 17 keys, but the code holds 20: the 17 the guide lists plus `recovery`, `postcheck` and `stall_minutes`. The alias makes it 21, and every doc list is brought to the code's set in the same change. An address is the first token after `@` and must match the id grammar `^[a-z0-9][a-z0-9-]*$` and name a folder holding a `BOT.md` (`runtime/lib/conversation.ts:503-550`, `runtime/lib/definition.ts:128`). The four network transports check the token with `botDefined` and queue the run under the token itself (`runtime/lib/channel-telegram.ts:601`, `runtime/lib/channel-telegram.ts:621-632`, and the same lines in Slack, Signal and WhatsApp). The checker already refuses a duplicate id and a reserved id across every definition (`scripts/bot-check.cjs:302-312`). The chat CLI prints a reply as `<bot id> › <text>` and its notices name the id (`.skilled/bin/bots.cjs:1312-1318`, `.skilled/bin/bots.cjs:1379`, `.skilled/bin/bots.cjs:1417`).

### Constraints

- An alias must never take an address an id already answers to, or one bot's messages reach another.
- One `BOT.md` cannot know the others, so uniqueness is a checkout check, not a parse check.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: an optional `alias` key with the id grammar and at most 32 characters, checked unique across the checkout by the definition checker, resolved after ids at every address, and shown in place of the id wherever a person reads a bot's name.

**How it works**:
- **Grammar**: `^[a-z0-9][a-z0-9-]*$`, 1 to 32 characters, so `@<alias>` parses under the existing address rule and fits a sidebar cell. Anything else is refused `alias-invalid` at parse. Absent or null reads as no alias.
- **Uniqueness**: the checker fails `duplicate-alias` when two bots carry one alias, naming the alias and both files, and `alias-id-clash` when an alias equals any bot id in the checkout, the bot's own included, or a reserved id (`runtime/lib/label.ts:60`). Both fail the check by name with exit 1. They are not entered in the checker's `HARD_INVARIANTS` list, which needs one one-defect fixture each; decided by the coordinator after review r1.
- **Resolution** (`resolveBotAddress`): an id wins first, so an alias can never take an id's address; then every parsed `BOT.md` is searched for the alias. Two matches are refused `alias-ambiguous` naming the alias, so a checkout that skipped the checker still never guesses. The stored message keeps its text verbatim, `@<alias>` included, and its `botId` is the resolved id; run records, queue entries, memory and approvals stay keyed by id.
- **Where `@<alias>` works**: `bots chat` messages, the positional bot of `bots chat <alias>`, the chat loop's completer, the terminal channel and the Telegram, Slack, Signal and WhatsApp chats. The composer is the crate half's.
- **Shown**: the reply head `<alias> › <text>`, the working notice `· <alias> · working…`, the deferred notices, the chat loop prompt and opening line, and the terminal channel's reply head use the alias when one is set and the id otherwise. The transcript keeps the stored ids, because it prints what is stored.
- **Payloads**: each bot row of `bots status --json` gains `alias` (string or null, read from `bots/<id>/BOT.md` under the row's present path), `checkout.aliases` maps each alias-carrying bot id of the checkout to its alias, and `chat --list --json` gains `alias` for the listed bot.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Id grammar, checker uniqueness, id wins at resolve** | One address rule; no id is ever shadowed; a clash is caught before install and refused at runtime | Alias cannot hold capitals or spaces | 9/10 |
| Free-text display name plus a separate handle | Friendly display | Two new keys where the operator asked for one | 5/10 |
| Uniqueness at parse through a checkout scan | Refused at every read | `parseDefinition` takes one file's text and has no checkout (`runtime/lib/definition.ts:331`) | 3/10 |

**Why this one**: it reuses the address grammar the parser, the completer and the transports already share, so `@<alias>` needs no second tokenizer.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- A bot reads and is addressed by a name the operator chose, with its id kept for every record.

**What it costs**:
- Resolving an alias reads every `BOT.md` of the checkout. Mitigation: only when the token names no id, and a checkout holds a handful of bots.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| Two bots given one alias in a checkout that never ran the checker | M | `alias-ambiguous` refuses the message by name |
| An alias added later equal to a new bot's id | M | The id wins at resolve, and the checker fails `alias-id-clash` |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Only an id names a bot today (`runtime/lib/conversation.ts:545`) |
| 2 | **Beyond Local Maxima?** | PASS | Three options weighed above |
| 3 | **Sufficient?** | PASS | One key, one resolver, two checker invariants |
| 4 | **Fits Goal?** | PASS | Q161 asks for display and `@<alias>` addressing |
| 5 | **Open Horizons?** | PASS | The crate reads `alias` and `checkout.aliases` with no further runtime change |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `runtime/lib/definition.ts`: the `alias` key, `ALIAS_PATTERN`, `ALIAS_MAX` and `BotDefinition.alias`.
- `runtime/lib/conversation.ts`: `resolveBotAddress`, `botAliases`, `botDisplayName`; `parseAddress` resolves through them.
- `runtime/lib/channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts`: queue the resolved id and show the alias.
- `runtime/lib/status.ts`: `alias` on bot rows and `aliases` on the checkout scope.
- `scripts/bot-check.cjs`: `duplicate-alias` and `alias-id-clash`.

**How to roll back**: revert the commit. A `BOT.md` that carries `alias` is then refused `unknown-key`, so remove the key first.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: One optional AGENTS.md per bot, read before the body, approved like BOT.md

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Runtime lane of child 011, against Q162 |

---

<!-- ANCHOR:adr-003-context -->
### Context

`buildBotPrompt` joins its blocks in one order: the exemption, the spec folder, the working place, the checkout, the memory, the skills, the decision marker, the recovery line, the body and the request prompt (`runtime/lib/dispatch.ts:550-668`). A chat run is a queued request with a conversation id and goes through the same builder (`runtime/lib/runner.ts:1658-1676`), and the chat send checks the budget with the same builder before the append (`runtime/lib/conversation.ts:733-744`). Every body, memory block, resumed question and answer and request prompt passes the secret detector before dispatch (`runtime/lib/runner.ts:1538-1550`). An unattended run uses only the bytes of `BOT.md` and `bots/config.json` an operator approved, because a run with write access could edit them and the next fire would obey (`runtime/lib/approval.ts:1-13`, `runtime/lib/approval.ts:129-151`). Hermes Muse (MIT) keeps its persona file outside what its jobs rewrite: "SOUL is outside this workspace and is not automatically rewritten" (`hermes-muse-main/templates/AGENTS.md:5`).

### Constraints

- The body stays the task, and a bot without the file gets the prompt it gets today, byte for byte.
- A run must not be able to change what a later unattended run is told.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: an optional `bots/<id>/AGENTS.md`, read by the runner as a regular file, capped at 8,192 bytes, scanned like the body, placed right before the body under a fixed header line, and covered by the definition approval.

**How it works**:
- **Read**: only a regular file counts. A missing file adds nothing, and a file of only white space counts as missing. A link or a folder at the path is refused `agents-md-unreadable`, so the text never comes from outside the bot's folder.
- **Cap**: over 8,192 bytes is refused `agents-md-too-large`, class `author`, naming the size.
- **Secrets**: the same detector and stored values as the body; a match is refused `body-secret` with the detail `AGENTS.md holds a literal of <kind> <name>`.
- **Prompt order**: the exemption, the spec folder, the working place, the checkout, the shared memory then the bot's own memory, the skills, the decision marker, the recovery line, then a blank line, `--- Bot personality and standing rules: bots/<id>/AGENTS.md ---` and the file's text, then the body and the request prompt. The protocol lines come first and outrank it; the memory blocks stay labelled data before it; the two authored texts sit side by side with the task last. The budget never cuts it.
- **Chat**: every chat run is composed by the runner, so it carries the block, and the send's own budget check passes the same text, so a send that fits at the append fits at dispatch.
- **Approval**: the approval file gains `agentsDigest`, the digest of `bots/<id>/AGENTS.md` or `absent`. An approval written before this change reads as `absent`, so a bot with no file stays approved, and a file added or changed later makes an unattended run refuse `definition-drifted` naming `bots/<id>/AGENTS.md` until `bots enable`, a schedule install or a run by hand approves it. That is what keeps a run from writing it for the next fire.
- **Resume**: a resumed run re-sends its parked prompt, so the file is not read again, the same as memory and skills.
- **Never written by a run**: no runtime path writes the file, and the approval digest stops a run's own edit from reaching an unattended run.
- **Checker and doctor**: `bot-check.cjs`, which `/doctor:bots` runs, prints `PASS: agents-md: bots/<id>/AGENTS.md <n> bytes within 8192`, or fails `agents-md-too-large`, `agents-md-unreadable` or `agents-md-secret`. The checker reads no vault, so its scan is the token prefixes; the runner adds the stored values.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Before the body, header line, approved digest** | Authored texts together; protocol lines outrank it; a run cannot change the next fire | One more digest in the approval | 9/10 |
| Before the memory, right after the checkout line | Personality first | The labelled-data memory blocks would sit between the personality and the task | 6/10 |
| Wrapped in an untrusted-data tag | Same handling as memory | The file is authored and committed like `BOT.md`, so calling it untrusted data would tell the bot to ignore it | 3/10 |
| No approval coverage | Simpler | A run could rewrite the file and every later unattended run would obey it | 1/10 |

**Why this one**: it gives the personality the same trust and the same guard as the body it sits beside.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- A bot's tone, rules and boundaries live in one file, apart from the task.

**What it costs**:
- Adding or editing the file needs `bots enable <id>` or a run by hand before unattended runs and chats use it. Mitigation: the refusal names the file and the command.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A large file crowds out a chat's history in the budget | M | The 8,192-byte cap, and the conversation is the only block the budget cuts |
| An operator edits the file and chats stop with `definition-drifted` | M | The USER-GUIDE and the refusal detail say to run `bots enable <id>` |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The body is the only authored text a run reads (`runtime/lib/dispatch.ts:635`) |
| 2 | **Beyond Local Maxima?** | PASS | Four options weighed above |
| 3 | **Sufficient?** | PASS | One block, one cap, one digest |
| 4 | **Fits Goal?** | PASS | Q162 asks for one `AGENTS.md` before every run and chat |
| 5 | **Open Horizons?** | PASS | The checker reports it, so `/doctor:bots` needs no change |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `runtime/lib/definition.ts`: `agentsFilePath`, `readAgentsFile` and `AGENTS_MD_MAX_BYTES`.
- `runtime/lib/dispatch.ts`: the `agents` block in `buildBotPrompt`.
- `runtime/lib/runner.ts`: read, cap, scan and pass the text; `runtime/lib/run-context.ts`: two refusal causes.
- `runtime/lib/conversation.ts`: the send's budget check passes the text.
- `runtime/lib/approval.ts`: `agentsDigest`.
- `scripts/bot-check.cjs`: the three findings.

**How to roll back**: revert the commit. An `AGENTS.md` is then ignored, and approvals that carry `agentsDigest` still read, because the older reader ignores the extra key.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: Per-bot memory already exists, so nothing is built for it

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Runtime lane of child 011, against Q159; confirmed by the coordinator after review r1 (no gap, as the operator ruled in Q159) |

---

<!-- ANCHOR:adr-004-context -->
### Context

Q159 says memory needs no new work unless the design shows a gap. Each bot has its own file, `<identity>/memory/<bot id>.md` (`runtime/lib/memory.ts:76-79`), beside the shared file every bot reads (`runtime/lib/memory.ts:70`). `memory` defaults to `true` (`runtime/lib/definition.ts:444`). The runner renders the shared file's block, then the bot's own, into every freshly composed prompt (`runtime/lib/runner.ts:1524-1533`), and a chat run is composed by that same path, so a chat sees both. `bots remember <fact> --bot <id>` writes the bot's own file.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: no memory change. Decided: the coordinator confirmed after review r1 that there is no gap, as the operator already ruled in Q159. The docs state that each bot has its own memory file and the shared one, and where `AGENTS.md` sits against them in the prompt (ADR-003). Memory stays keyed by id, so an alias changes nothing in it.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **No change** | Matches Q159 and the code | None found | 9/10 |
| Memory keyed by alias | Follows the display name | An alias can change and the memory would be orphaned | 2/10 |

**Why this one**: the code already gives each bot its own memory in every run and chat.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- Nothing changes; the docs say what exists.

**What it costs**:
- Nothing.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reader expects alias-keyed memory | L | The USER-GUIDE says memory is keyed by id |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Q159 asks for the check |
| 2 | **Beyond Local Maxima?** | PASS | Two options weighed above |
| 3 | **Sufficient?** | PASS | The runner reads both files (`runtime/lib/runner.ts:1526-1532`) |
| 4 | **Fits Goal?** | PASS | Goal D4 |
| 5 | **Open Horizons?** | PASS | No new state |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- Docs only: the USER-GUIDE memory section and the bot-definition reference.

**How to roll back**: nothing to roll back.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->
