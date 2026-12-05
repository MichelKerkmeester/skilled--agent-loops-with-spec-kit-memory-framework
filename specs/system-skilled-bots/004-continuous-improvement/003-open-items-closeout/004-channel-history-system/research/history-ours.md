# Skilled bots: how conversation history works today

Read on 2026-12-05 from the tree at `.skilled/skills/system-skilled-bots/`. Every claim carries a `file:line` from that tree. No test, build or CLI command was run. The only commands used were reads, targeted greps and `wc -l`. Where the code does not answer a question the line says UNKNOWN instead of a guess.

Scope note on evidence. The files read in full are `runtime/lib/conversation.ts`, `runtime/lib/channel-terminal.ts`, `runtime/lib/request-drain.ts`, `runtime/lib/dispatch.ts` and the chat passages of `ARCHITECTURE.md` and `USER-GUIDE.md`. The four network transports were read at the inbound and enqueue sites rather than in full. `request-record.ts` was read at its type and validation definitions. Test files were read at the cases named in section 5. Three facts depend on `runtime/lib/runner.ts` and are marked as a targeted grep rather than a read, since that module is outside the listed scope: the dispatch-time prompt build (`runner.ts:1473`), the budget check (`runner.ts:1491`) and the flag both take (`runner.ts:1470`).

## 1. The terminal chat: identity, storage, append and render

**Identity.** One terminal is named twice, once per grammar that reads the name.

- The reply target is `terminal:<osUser>` (`runtime/lib/channel-terminal.ts:131-133`).
- The conversation file id is `terminal-<osUser>` (`runtime/lib/channel-terminal.ts:143-145`), because a colon is not a safe path segment and the file id has to be one (`runtime/lib/channel-terminal.ts:135-142`).
- The transport holds that id once, from `options.osUser` and the host's own user when absent, and returns it through `conversationId()` (`runtime/lib/channel-terminal.ts:183`, `runtime/lib/channel-terminal.ts:189`, `runtime/lib/channel-terminal.ts:453`).
- Inside a message the bot is not the id. It is the addressed bot, taken from the address parse and written as `botId` (`runtime/lib/conversation.ts:600`, `runtime/lib/conversation.ts:604-612`). The actor is the OS user (`runtime/lib/channel-terminal.ts:338`).
- The typed line keeps its `@bot` prefix in the stored text, so the bot reads who was addressed (`runtime/lib/conversation.ts:444-447`).

**Storage.** One conversation is one file, one JSON message per line, append-only.

- The path is the identity's conversation folder joined with `<conversationId>.jsonl` (`runtime/lib/conversation.ts:101-104`). The folder is `<state root>/<identity>/conversations/` (`ARCHITECTURE.md:333`, `ARCHITECTURE.md:362`, `USER-GUIDE.md:2706`).
- An id that could escape the folder is refused as `conversation-id-invalid` (`runtime/lib/conversation.ts:102`).
- Each line holds nine keys in a fixed order: `schemaVersion`, `id`, `conversationId`, `botId`, `role`, `text`, `at`, `runId`, `by` (`runtime/lib/conversation.ts:85`, `runtime/lib/conversation.ts:57-67`). `schemaVersion` is 1 (`runtime/lib/conversation.ts:29`).
- The design intent is stated in the module header: a reader takes the lines that parsed and counts the rest rather than losing the file to one bad line, and nothing rewrites a line already appended (`runtime/lib/conversation.ts:5-11`).
- Text is cleaned once at build time, dropping every control character except the line feed, so a pasted stack trace stays one message and a CRLF is stored as LF (`runtime/lib/conversation.ts:122-129`, `runtime/lib/conversation.ts:136-139`).
- Human message ids are `msg-<stamp>` (`runtime/lib/conversation.ts:131-134`). The terminal's stamp is the ISO instant without `-` and `:` and without milliseconds, then eight random hex characters (`runtime/lib/channel-terminal.ts:185-188`).
- Bot message ids are `msg-<runId>` when the run has an id and `msg-<requestId>` otherwise, so a resumed answer and the request that started it never share an id (`runtime/lib/conversation.ts:161-177`).
- The appended bytes are the validated object plus one newline, written at mode 0600, with the folder created at mode 0700 (`runtime/lib/conversation.ts:283-295`, `runtime/lib/conversation.ts:287-289`, `runtime/lib/state-root.ts:49`).
- A file whose last byte is not a line feed gets a leading line feed before the next message, so a torn fragment cannot swallow the next line (`runtime/lib/conversation.ts:250-274`, `runtime/lib/conversation.ts:288`).
- A missing file reads as no messages and creates nothing, because a read is never a write (`runtime/lib/conversation.ts:316-331`).
- A line that fails to parse or fails to validate is skipped and counted, and the last segment is reported as `torn` when it fails (`runtime/lib/conversation.ts:324-362`, `runtime/lib/conversation.ts:349-359`). An unknown key is a refusal, not a pass (`runtime/lib/conversation.ts:196-197`).

**The append and its caller.** The terminal transport is the one chat entry point that appends on the send side.

- The order in `handleLine` is: prepare, append, enqueue, drain (`runtime/lib/channel-terminal.ts:331-342`, `runtime/lib/channel-terminal.ts:353-357`, `runtime/lib/channel-terminal.ts:360-372`, `runtime/lib/channel-terminal.ts:382-384`).
- `prepareHumanMessage` appends nothing itself, by its own contract (`runtime/lib/conversation.ts:576-584`).
- The run's reply is appended by the drain, not by the transport, because the request carries `conversationId` (`runtime/lib/channel-terminal.ts:369`, `runtime/lib/request-drain.ts:216-233`).
- The transport prints the reply it got back from the drain, split so the first line reads `<botId> › <first>` and each later line is indented four spaces (`runtime/lib/channel-terminal.ts:202-206`, `runtime/lib/channel-terminal.ts:382-383`).
- The listener prints prompts (`runtime/lib/channel-terminal.ts:213-222`), replies and refusals. It never prints the stored conversation, and it does not echo the typed line, so a terminal session shows replies without your own words (`runtime/lib/channel-terminal.ts:198-206`).

**Render: the shape of the block.**

- One message renders as one prompt line: `<human> ` or `<bot> ` plus the text with every reserved tag token escaped and every line feed turned into a space (`runtime/lib/conversation.ts:516-530`). The escaping function lives in `runtime/lib/memory.ts:189`.
- The block is the opening tag with the conversation id, then the fixed label, then the lines, then the closing tag (`runtime/lib/conversation.ts:532-541`).
- The label sits on the line after the opening tag so a reader meets it before any line of what was said, and it declares the block untrusted data that outranks nothing (`runtime/lib/conversation.ts:46-51`, `runtime/lib/conversation.ts:540`).

**The 40 message and 8,000 character cut.**

- The two constants are 40 messages (`runtime/lib/conversation.ts:34-35`) and 8,000 characters (`runtime/lib/conversation.ts:37-38`). The character count is of rendered message lines only, each line counted with its newline, and it excludes the opening tag, the label and the closing tag (`runtime/lib/conversation.ts:37-38`, `runtime/lib/conversation.ts:500`).
- `boundLines` first keeps the newest 40 lines (`runtime/lib/conversation.ts:495`), then walks from the newest line to the oldest and stops before the first line that would pass the character cap, so the block is always the newest run of messages with no gap (`runtime/lib/conversation.ts:489-510`).
- Only the newest message can be cut, and it is never dropped, because it is the one the run answers (`runtime/lib/conversation.ts:501-504`).
- The cut keeps the role tag and the end of the text, because the end of a long paste is usually the question (`runtime/lib/conversation.ts:468-471`). The dropped count is put in a `[cut: N characters dropped] ` marker and the line plus its newline lands exactly on the cap, which the test pins at `cut.length + 1 === TRANSCRIPT_MAX_CHARS` (`runtime/lib/conversation.ts:472-487`, `runtime/lib/conversation.ts:476-486`, `runtime/tests/conversation.vitest.ts:338`). A cut that would split a surrogate pair moves one character later (`runtime/lib/conversation.ts:480-485`).
- The 40 message slice is applied twice, once by the caller and once inside `boundLines`, which is harmless and redundant (`runtime/lib/conversation.ts:539`, `runtime/lib/conversation.ts:495`).

**When the block is rendered.** Once per message, on the sender's side, before the append and before the enqueue.

- `prepareHumanMessage` reads the file, builds the new message, renders the block from `read.messages` plus the new message, then optionally runs the prompt builder (`runtime/lib/conversation.ts:613-627`).
- The block is rendered before the append because the caller appends after `prepareHumanMessage` returns (`runtime/lib/channel-terminal.ts:331-357`).
- The rendered block is the string that becomes the request's prompt (`runtime/lib/channel-terminal.ts:367`), so it is rendered once and never re-rendered for that run.

## 2. What the four network transports send: confirmed, one message, no append

The claim to test is that a network transport renders only the current message and never appends. Both halves hold for all four.

**Only the current message, confirmed.**

- Each transport renders the inbound text with `renderChannelBlock(CHANNEL, rest)`, after stripping the `@bot` address (`runtime/lib/channel-telegram.ts:581-583`, `runtime/lib/channel-slack.ts:592-594`, `runtime/lib/channel-signal.ts:462-464`, `runtime/lib/channel-whatsapp.ts:496-498`).
- `renderChannelBlock` builds exactly one human line and passes it through the same bounder, so the block is the tag with `channel="<name>"`, the same label, one line and the closing tag (`runtime/lib/conversation.ts:543-556`).
- The four transport modules import only `botDefined`, `CHAT_SOURCE`, `cleanMessageText` and `renderChannelBlock` from the conversation module (`runtime/lib/channel-telegram.ts:32`, `runtime/lib/channel-slack.ts:31`, `runtime/lib/channel-signal.ts:35`, `runtime/lib/channel-whatsapp.ts:34`). None imports `appendMessage`, `conversationFile`, `readConversation`, `prepareHumanMessage`, `renderConversationBlock` or `listConversations`.
- The test for this pins the shape at the queue. The prompt starts `<conversation channel="telegram">` then the label then `<human> `. It ends `</conversation>` and does not contain the address (`runtime/tests/channel-transports.vitest.ts:1495-1508`).

**Never appends, confirmed.**

- The enqueue payload of all four carries `delivery` but no `conversationId` (`runtime/lib/channel-telegram.ts:585-597`, `runtime/lib/channel-slack.ts:596-606`, `runtime/lib/channel-signal.ts:466-476`, `runtime/lib/channel-whatsapp.ts:500-510`). Compare the terminal, which passes `conversationId` (`runtime/lib/channel-terminal.ts:369`).
- On the request record the field is optional and absent means none (`runtime/lib/request-record.ts:70-71`, `runtime/lib/request-record.ts:88-89`, `runtime/lib/request-record.ts:246-249`, `runtime/lib/request-record.ts:290-291`).
- The drain appends a bot message only when `request.conversationId` is not null, and returns null otherwise (`runtime/lib/request-drain.ts:216-218`, `runtime/lib/request-drain.ts:230-233`).
- So a request from any of the four transports leaves no human line and no bot line. Nothing on the network side calls `appendMessage`, so there is no path by which a channel message reaches a conversation file.

**Consequence.** A Telegram, Slack, Signal or WhatsApp run sees one message as its whole conversation block, and the exchange it belongs to is not stored anywhere by this code. The run records still hold a record of the run (`ARCHITECTURE.md:598`), and the channel's own provider keeps its platform copy, but neither is a conversation file.

## 3. When the block is frozen and whether a queued message sees the run ahead

**Frozen at send time, before the request is queued and before any dispatch.**

- The block is rendered inside `prepareHumanMessage` from the file as it reads then plus the new message (`runtime/lib/conversation.ts:613-615`).
- That same string is the prompt handed to `enqueueFromCheckout` (`runtime/lib/channel-terminal.ts:367`). The request record stores the prompt as given (`runtime/lib/request-record.ts:57-58`).
- The drain passes `request.prompt` straight into the run (`runtime/lib/request-drain.ts:408`).
- The body of the definition is read once for the send, only to prove the prompt fits, and the composed value is discarded, so the request really does keep the plain block rather than a version already cut for the budget (`runtime/lib/conversation.ts:616-628`). The test asserts the stored block is at the full cap of 40 rendered lines plus the three wrapper lines (`runtime/tests/conversation.vitest.ts:389-394`).

**A second freeze point exists at dispatch. It is a cut, not a re-render.**

- The runner builds the dispatched prompt again from the definition and the request prompt (`runner.ts:1473`, grep-derived) and checks the budget on the joined result (`runner.ts:1491`, grep-derived).
- That check gives a conversation request one way out: while the joined prompt is over 32,000 characters (`runtime/lib/dispatch.ts:371`) it splices out the oldest `<human> ` or `<bot> ` line, and when nothing is left to give it drops the whole block with its request wrapper (`runtime/lib/dispatch.ts:412-442`).
- The flag that enables that cut is true only for a queued or resumed request whose `conversationId` is non-empty (`runner.ts:1470`, grep-derived). With the flag false the prompt comes back unchanged and an over-budget prompt is refused (`runtime/lib/dispatch.ts:415-416`, `runtime/lib/dispatch.ts:450-458`).
- Practical consequence: a channel request has no `conversationId`, so its prompt is never given way and can be refused as `prompt-over-budget`, while a terminal or CLI chat request gives way from its oldest message instead. This is a deduction from the three lines named above, not a case a test in the tree pins.

**Does a queued message see the reply of the run ahead of it? No, if it was composed before that reply was appended.**

- The reply is appended inside the drain pass, after `await run(...)` returns and after the request leaves the inbox (`runtime/lib/request-drain.ts:397-410`, `runtime/lib/request-drain.ts:447-456`, `runtime/lib/request-drain.ts:216-234`).
- A block that was rendered earlier cannot hold a line appended later, because the block is a string built from the file at render time (`runtime/lib/conversation.ts:613-615`).
- A resumed run also appends, because the resume request carries the item's `conversationId` (`runtime/lib/request-drain.ts:407`, `runtime/lib/request-drain.ts:216-218`). The test proves the resumed reply lands in the conversation the item names (`runtime/tests/cli-chat.vitest.ts:257-291`).

**Within one terminal listener, the second message does see the first reply.**

- The read loop awaits `handleLine` for each line before it takes the next one (`runtime/lib/channel-terminal.ts:411-413`), and `handleLine` awaits its own drain before it returns (`runtime/lib/channel-terminal.ts:382-385`).
- So a line typed while a run is in flight is handled after that run's reply is appended, and its block holds that reply. This is per listener process only.
- Two separate `bots chat` processes are not serialised by anything in the read scope, so whether a concurrent second send sees the first reply is UNKNOWN from this code. The ordering guarantee above is the only one the code states.

**One more ordering fact.** A chat request is answered once. A chat request that would retry is quarantined instead, so the conversation is never answered twice (`runtime/lib/request-drain.ts:426-428`, `runtime/lib/request-drain.ts:433-445`).

## 4. Retention, deletion, listing, search and the CLI surface

**Retention: none.**

- Nothing in the conversation module removes or trims a stored line. The append is one whole line, written once and never rewritten (`runtime/lib/conversation.ts:276-295`, `runtime/lib/conversation.ts:5-11`).
- The 40 message and 8,000 character caps bound the rendered block only (`runtime/lib/conversation.ts:34-38`, `runtime/lib/conversation.ts:489-510`). The file on disk has no cap of any kind, so it grows with every message in the conversation.
- No code outside the conversation module touches a `.jsonl` conversation file. A grep of `runtime/lib` for `jsonl` finds only the runner's own observability and ledger streams (`runtime/lib/runner.ts:347`, `runtime/lib/runner.ts:1060`, `runtime/lib/runner.ts:1524`).
- `ARCHITECTURE.md:388` names a prune, but it is `requests/seen/` markers driven by `retention.seenMarkerDays`, not conversations.

**Deletion: no function and no verb.**

- `runtime/lib/conversation.ts` exports no delete, forget, archive or truncate. Its exports are the file path, the message builders, clean and reply text, append, read, unanswered ids, the last-chat record, bot lookup, the address parser, the bound and render functions, the secret check, the prepare step and the list (`runtime/lib/conversation.ts:101`, `runtime/lib/conversation.ts:127-244`, `runtime/lib/conversation.ts:283-379`, `runtime/lib/conversation.ts:389-466`, `runtime/lib/conversation.ts:472-556`, `runtime/lib/conversation.ts:570-629`, `runtime/lib/conversation.ts:647-678`).
- The full verb table names no conversation delete. The only conversation verb is `bots chat` (`ARCHITECTURE.md:75-125`, `ARCHITECTURE.md:117`).
- The only way to lose a conversation today is to remove the state folder by hand. UNKNOWN whether any documented operator path does that, since none was found.

**Listing: yes, one function and one verb.**

- `listConversations` reads the identity's conversation folder. It keeps only regular files ending `.jsonl` whose name is a safe segment. It keeps a file only when it holds at least one message of the named bot, so a bot's list is the files that hold one of its messages rather than a folder of its own (`runtime/lib/conversation.ts:641-668`). A missing folder lists nothing and creates nothing (`runtime/lib/conversation.ts:654-656`).
- The newest message is the latest by time, not the last line, because the file is in append order which is not always time order (`runtime/lib/conversation.ts:665-666`). A tie in time is broken by conversation id (`runtime/lib/conversation.ts:670-676`). Both rules have tests (`runtime/tests/conversation.vitest.ts:543-575`, `runtime/tests/conversation.vitest.ts:575-598`).

**Search: none in the conversation module.**

- No search, query or filter function exists in `runtime/lib/conversation.ts`. Listing filters by bot id only (`runtime/lib/conversation.ts:664`).
- The terminal app has an in-memory transcript search on `Ctrl+F`, which is a screen feature over the loaded transcript (`USER-GUIDE.md:1235`). Its `Ctrl+R` recall covers the session's history seeded from the conversation (`USER-GUIDE.md:1236`). Whether either reaches the file beyond the loaded read is UNKNOWN, because the screen's source is outside the read scope.

**The last-chat record is not history.**

- `lastChatFile` is `<identity base>/last-chat.json` and holds the bot id plus a timestamp, written so the screen opens on that bot again (`runtime/lib/conversation.ts:385-405`). A bad write is reported and never thrown, because the message is already sent (`runtime/lib/conversation.ts:393-405`).
- The reader validates the bot id pattern and returns null on any fault (`runtime/lib/conversation.ts:407-417`). The CLI test pins the file at mode 0600 (`runtime/tests/cli-chat.vitest.ts:90-91`).

**What the bots CLI exposes.**

- The usage line is `chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]` (`USER-GUIDE.md:787`).
- `--message <text>` sends one message. Each message is one run and the reply is the next line of the conversation file (`USER-GUIDE.md:756`, `ARCHITECTURE.md:87`).
- `--message -` reads the text from stdin (`USER-GUIDE.md:784`).
- `--conversation <name>` keeps the messages in a conversation of that name instead of one named after the bot, and a name that is not a safe segment is refused (`USER-GUIDE.md:786`). The default conversation id is therefore the bot id, which the tests use as the file name (`runtime/tests/cli-chat.vitest.ts:41`, `runtime/tests/cli-chat.vitest.ts:56-63`).
- `--transcript` prints one line per message, each starting with the instant. A human line reads `<user> → <bot-id>: <text>`. A bot line reads `<bot-id> › <text>`. A human message with no reply ends ` (no reply yet)` (`USER-GUIDE.md:772-780`, pinned by `runtime/tests/cli-chat.vitest.ts:194-208`). `--transcript --json` prints `{version, conversationId, messages}` (`runtime/tests/cli-chat.vitest.ts:182`, `runtime/tests/cli-chat.vitest.ts:187-192`).
- `--list` prints one `<conversationId>  <at>` line per conversation, newest first, and `--list --json` prints `{version, botId, conversations: [{conversationId, lastMessageAt}]}` (`USER-GUIDE.md:787`, pinned by `runtime/tests/cli-chat.vitest.ts:370-381`). It refuses `--message`, `--transcript` and `--conversation` (`runtime/tests/cli-chat.vitest.ts:417-423`).
- With none of the three flags `bots chat <id>` opens a loop, one line is one message and one run, and `/exit` or `/quit` leaves with exit 0 (`USER-GUIDE.md:788`).
- Inside a bot run a send is refused and the reads stay open, so `--transcript` and `--list` work there (`ARCHITECTURE.md:87`, `USER-GUIDE.md:1775`, pinned by `runtime/tests/cli-chat.vitest.ts:407-413`).
- No flag, verb or subcommand deletes, renames, prunes or searches a conversation (`ARCHITECTURE.md:75-125`, `USER-GUIDE.md:782-788`).

## 5. Every test file that covers conversations

Five files cover the history module. Four more mention the word conversation for the chat id in the channel contract rather than for a stored conversation, and are named at the end so they are not mistaken for coverage.

| File | Lines | What it asserts |
|---|---|---|
| `runtime/tests/conversation.vitest.ts` | 647 | The message record, the file and its read, the address rules, the block, the pre-append budget, eight injection cases, interleaved appends and the list |
| `runtime/tests/cli-chat.vitest.ts` | 452 | `bots chat` end to end: what a send appends, where the block sits in the prompt, the transcript, the list, the parked and failed forms, the resumed reply, the secret refusal |
| `runtime/tests/channel-transports.vitest.ts` | 3894 | The terminal transport appending through the chat path, the long body with a full conversation plus the inbound block of a network transport holding one escaped line |
| `runtime/tests/queued-run.vitest.ts` | 273 | The resumed answer reaching its conversation, a failed chat request quarantined with exactly one bot message, a stop quarantined with a failed reply plus request validation with `conversationId` |
| `runtime/tests/dispatch.vitest.ts` | 690 | The budget cut of a conversation block plus the refusal of an over-budget prompt that opens with a conversation tag |

`runtime/tests/conversation.vitest.ts`

- Builds a human and a bot message with the nine keys (`runtime/tests/conversation.vitest.ts:100-114`).
- Drops every control character but the line feed (`runtime/tests/conversation.vitest.ts:115-120`).
- Reads the contract golden line by line (`runtime/tests/conversation.vitest.ts:121-137`).
- Stores a reply that opens with a fixed form behind one backslash (`runtime/tests/conversation.vitest.ts:138-148`).
- Appends one line per message at mode 0600 and never rewrites a line (`runtime/tests/conversation.vitest.ts:150-174`).
- A torn last line is skipped and counted and the file bytes are unchanged (`runtime/tests/conversation.vitest.ts:175-191`).
- Writes a leading line feed after a fragment so the next message reads whole (`runtime/tests/conversation.vitest.ts:192-203`).
- Reads a missing file as an empty conversation and creates nothing (`runtime/tests/conversation.vitest.ts:204-211`).
- Eight address routing rules plus two refusals (`runtime/tests/conversation.vitest.ts:212-295`).
- Renders the id block with the label and one line per message (`runtime/tests/conversation.vitest.ts:297-306`).
- Escapes every reserved tag written inside message text to an HTML entity and leaves other text alone (`runtime/tests/conversation.vitest.ts:308-313`).
- The bound: keeps the newest 40 within 8,000 characters, cuts only the newest from its start and keeps the tail. A body over budget alone is refused as `prompt-over-budget` while a 2,000 character body with a full 40 message block fits under 32,000 (`runtime/tests/conversation.vitest.ts:315-363`).
- The channel form renders one human line under the channel attribute and refuses a bad name (`runtime/tests/conversation.vitest.ts:365-376`).
- The pre-append budget: a 27,000 character body with a full conversation is accepted. The prepared block is at 40 rendered lines plus three wrapper lines (`runtime/tests/conversation.vitest.ts:379-397`).
- Eight injection cases (`runtime/tests/conversation.vitest.ts:398-493`). An instruction to ignore the body stays one human line. A closing tag is inert. An opening tag cannot forge a second block. A bot role tag cannot pose as a bot line. Memory and skill tags are neutralized. A line feed and a fake header stay on one prompt line. Ordinary angle brackets survive. A stored secret is refused before the append.
- Two interleaving appenders leave only whole lines (`runtime/tests/conversation.vitest.ts:494-509`).
- Six list cases (`runtime/tests/conversation.vitest.ts:510-646`). Two named conversations list newest first. The newest is by time and not by last line. A tie breaks by name. Another bot's conversation and a file that is not a conversation are left out. A file name that is not a safe segment is left out. A missing folder lists nothing.

`runtime/tests/cli-chat.vitest.ts`

- One message appends a human and a bot message and sends the block in the request prompt. The block sits after the body, its label sits on the line after the opening tag, and the last-chat record is written at 0600 (`runtime/tests/cli-chat.vitest.ts:52-92`).
- Routing sends an addressed message to the other bot and stores the address in the text (`runtime/tests/cli-chat.vitest.ts:94-112`).
- A malformed or undefined bot is refused with exit 4 and appends nothing (`runtime/tests/cli-chat.vitest.ts:114-135`).
- An empty message or an address with nothing after it exits 2 (`runtime/tests/cli-chat.vitest.ts:136-155`).
- `/exit` leaves with exit 0 and appends nothing, and a typed line is sent (`runtime/tests/cli-chat.vitest.ts:156-174`).
- The transcript prints the text form and the json envelope of the contract golden, including the `(no reply yet)` suffix and the torn line notice on stderr (`runtime/tests/cli-chat.vitest.ts:175-215`).
- A parked run appends the needs-you form and a failed run appends the failed form (`runtime/tests/cli-chat.vitest.ts:217-238`).
- A duplicate enqueue of the same message id writes no second run record (`runtime/tests/cli-chat.vitest.ts:239-256`).
- A resumed run appends its reply to the conversation the item names, with a run id that is not the item id (`runtime/tests/cli-chat.vitest.ts:257-291`).
- A stored secret in a message is refused `body-secret` and the file stays absent, and an echoed value is appended redacted (`runtime/tests/cli-chat.vitest.ts:293-330`).
- A three line paste dispatches exactly one run and stores the three lines in one human entry (`runtime/tests/cli-chat.vitest.ts:331-345`).
- Four `--list` cases (`runtime/tests/cli-chat.vitest.ts:346-425`). Two conversations list newest first with their last message time in both forms. A bot with no conversation prints an empty array and creates nothing. An unknown bot is refused with exit 4. The list is a read inside a bot run and its misuse exits 2.

`runtime/tests/channel-transports.vitest.ts`

- The terminal appends a chat message through the chat path. The file id is `terminal-ada` and the file holds one human message with `by: ada` and the addressed bot. The drain is called once. The reply prints as `digest › hi there`. One inbound event is pushed (`runtime/tests/channel-transports.vitest.ts:1131-1174`).
- A long body with a full conversation is accepted instead of refusing the message, with 40 stored messages at the cap and no `prompt-over-budget` on the output (`runtime/tests/channel-transports.vitest.ts:1176-1224`).
- An inbound network message stays inside its block. Two Telegram updates produce two requests, and each carries `delivery` `telegram:81234567` and source `chat`. Its prompt opens with the channel block, the label and `<human> `. It closes with one real closing tag. It holds no `@digest`. A closing conversation tag inside the text is escaped, so the prompt holds exactly one closing tag (`runtime/tests/channel-transports.vitest.ts:1453-1509`).
- Nothing in this file asserts that a network transport appends a message to a conversation file, which is consistent with section 2.

`runtime/tests/queued-run.vitest.ts`

- A resumed answer reaches its conversation (`runtime/tests/queued-run.vitest.ts:114-146`).
- A chat request that fails is quarantined rather than retried and leaves exactly one bot message (`runtime/tests/queued-run.vitest.ts:147-169`).
- A chat request that stops the pass is quarantined with a failed reply and not put back (`runtime/tests/queued-run.vitest.ts:170-199`).
- An item and a request carrying `conversationId` validate (`runtime/tests/queued-run.vitest.ts:200-235`).

`runtime/tests/dispatch.vitest.ts`

- The conversation cut inside the memory block suite: a 40 message and 1,000 character per line block is cut while keeping the opening tag, and a two message block with nothing left to give loses the whole block (`runtime/tests/dispatch.vitest.ts:458-484`).
- An over-budget prompt that opens with a conversation tag is refused unless the request is a conversation (`runtime/tests/dispatch.vitest.ts:485-505`).
- A wrapped conversation is cut from its oldest message and the whole block is dropped when nothing is left (`runtime/tests/dispatch.vitest.ts:661-688`).

Files that are not coverage of conversation history.

- `runtime/tests/channel.vitest.ts` and `runtime/tests/channel-conformance.vitest.ts` use the word conversation for the chat id in the channel contract, as in `conversationId: '81234567'` (`runtime/tests/channel.vitest.ts:51`, `runtime/tests/channel-conformance.vitest.ts:270`). They never touch the conversation file.
- `runtime/tests/status.vitest.ts` uses `recordLastChat` only, to prove the status read names the last bot the checkout still defines (`runtime/tests/status.vitest.ts:392-407`). That is the last-chat record, not history.

## 6. Every place the docs describe chat history and whether it matches

**Matches the code.**

- A chat message asks the CLI for a run and nothing runs inside a chat session (`ARCHITECTURE.md:24`). Matches (`runtime/lib/channel-terminal.ts:360-372`).
- `bots chat` sends a message where each message is one run, and `--transcript` is a read (`ARCHITECTURE.md:87`). Matches (`runtime/lib/channel-terminal.ts:331-385`, `runtime/tests/cli-chat.vitest.ts:407-413`).
- `bots chat <id> --list --json` lists a bot's conversations for the screen's picker (`ARCHITECTURE.md:117`, `ARCHITECTURE.md:688`). Matches (`runtime/lib/conversation.ts:647-678`).
- `conversation.ts` is described as the append-only conversation file and the chat prompt block (`ARCHITECTURE.md:228`). Matches (`runtime/lib/conversation.ts:1-11`).
- The state layout lists `conversations/<id>.jsonl` as append-only chat threads, owned by `conversation.ts` (`ARCHITECTURE.md:333`, `ARCHITECTURE.md:362`). Matches (`runtime/lib/conversation.ts:101-104`).
- A conversation is an append-only file that belongs to the identity, so several bots can share one thread (`ARCHITECTURE.md:626`). Matches (`runtime/lib/conversation.ts:94-104`). The list function relies on exactly that (`runtime/lib/conversation.ts:641-647`).
- The prompt carries at most the last 40 messages (`ARCHITECTURE.md:628`). Matches as far as it goes (`runtime/lib/conversation.ts:35`).
- `bots chat` chapter of the user guide: one message one run, the reply as the next line, the transcript line forms, the `(no reply yet)` suffix, the address staying in the text, `--conversation` naming, the `--list` shapes and the loop (`USER-GUIDE.md:754-788`). Matches the module and the tests (`runtime/lib/conversation.ts:444-466`, `runtime/lib/conversation.ts:538-541`, `runtime/tests/cli-chat.vitest.ts:175-215`, `runtime/tests/cli-chat.vitest.ts:346-425`).
- A channel message is one run and the chat hears `Received, run started.` at once, ahead of the run's own reply (`USER-GUIDE.md:1666`). Matches (`runtime/lib/channel-telegram.ts:603-604`).
- The terminal transport sends any other line to a bot as a chat message. It drains its own chat runs. It prints the reply as `<bot-id> › <reply>` with further lines indented four spaces (`USER-GUIDE.md:1672`, `USER-GUIDE.md:1693`, `USER-GUIDE.md:1695`). Matches (`runtime/lib/channel-terminal.ts:202-206`, `runtime/lib/channel-terminal.ts:382-385`).
- The identity folder holds `conversations` among the folders that appear the first time something writes there (`USER-GUIDE.md:2706`). Matches (`runtime/lib/conversation.ts:287`, `runtime/lib/conversation.ts:316-331`).

**Does not match or is incomplete.**

- `ARCHITECTURE.md:528` draws the inbound chat path as "append to the conversation, queue one run with source chat", and `ARCHITECTURE.md:532` as "the reply is queued to the same chat". Only one of the five transports appends. The terminal appends (`runtime/lib/channel-terminal.ts:353-357`) and gets a stored reply because it passes `conversationId` (`runtime/lib/channel-terminal.ts:369`). The four network transports pass no `conversationId`, so nothing is appended on either side (`runtime/lib/channel-telegram.ts:585-597`, `runtime/lib/request-drain.ts:216-218`). The diagram describes the terminal and the CLI, not the channel listener it sits under.
- `ARCHITECTURE.md:627-628` states that the drain appends exactly one bot message when the run is done or quarantined. That is true only for a request that carries a conversation id, and the same sentence omits the condition (`runtime/lib/request-drain.ts:216-218`).
- `ARCHITECTURE.md:628` states only the 40 message bound and never names the 8,000 character bound that cuts a long line in the same block (`runtime/lib/conversation.ts:38`, `runtime/lib/conversation.ts:472-510`).
- No doc states that a network channel keeps no conversation history. `USER-GUIDE.md:1662-1668` describes what every channel shares and does not say it. A reader of the user guide would reasonably expect a channel exchange to be readable back, and it is not.
- No doc names the conversation file a terminal session writes to, which is `terminal-<osUser>.jsonl` (`runtime/lib/channel-terminal.ts:143-145`). `USER-GUIDE.md:1670-1695` is the terminal transport's own section and never mentions a file.
- No doc states that nothing prunes a conversation file, and no doc states that no verb deletes one. The verb table and the usage lines simply have no such form (`ARCHITECTURE.md:75-125`, `USER-GUIDE.md:787`).

**Doc claims this read could not check.**

- The transcript's exact text form and json envelope are asserted by the CLI test against a golden at `runtime/tests/cli-chat.vitest.ts:175-215`, and the rendering code lives in `.skilled/bin/bots.cjs`, which is outside the read scope. The docs and the test agree, so the doc claim stands on the test rather than on a read of its source.
- Whether the terminal app's transcript search reaches past the loaded read is UNKNOWN (`USER-GUIDE.md:1235-1236`).
- `ARCHITECTURE.md:741` and `ARCHITECTURE.md:774` describe the screen reading a transcript and sending a chat message. They cite `runtime/bots-tui`, which is outside the read scope and was not read.

## 7. What this means for a channel history feature

The gaps the code itself shows, in the order a design would meet them.

1. Four of five chat entry points store nothing. The block a Telegram, Slack, Signal or WhatsApp run sees is one line rendered fresh per message (`runtime/lib/conversation.ts:552-556`) and the request carries no conversation id (`runtime/lib/channel-telegram.ts:585-597`). Storing a channel exchange means giving those requests a conversation id and an append on the inbound side, which is the terminal's pattern (`runtime/lib/channel-terminal.ts:331-372`).
2. The block is frozen at send time (`runtime/lib/conversation.ts:613-615`, `runtime/lib/channel-terminal.ts:367`) while the reply lands at drain time (`runtime/lib/request-drain.ts:216-234`). Any turn that should see the turn before it needs either an append before the next render or a render at dispatch instead of at send.
3. Nothing bounds the file, only the block (`runtime/lib/conversation.ts:34-38`). A channel with real traffic makes that visible quickly.
4. Listing is keyed on the identity folder and filtered by bot id (`runtime/lib/conversation.ts:647-668`), so a channel conversation id such as a Telegram chat id would list under whichever bot wrote there, with no channel column to tell two chats apart.
5. There is no delete and no search to build on, and the only read shapes are the whole transcript and the list (`runtime/lib/conversation.ts:324-362`, `runtime/lib/conversation.ts:647-678`).
