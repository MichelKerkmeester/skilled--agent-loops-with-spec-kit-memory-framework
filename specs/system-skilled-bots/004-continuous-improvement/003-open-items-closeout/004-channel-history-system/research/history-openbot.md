# OpenBot: how conversation history is kept for a bot reached from a chat surface

## Scope and the one thing that shapes every answer below

The OpenBot server is not in this checkout. There is no `server/` directory at the repository root, and the directory listing confirms it is absent. The server ships as a prebuilt image, `ghcr.io/copilotkit/openbot` (`docker-compose.yml:82`), and dozens of files cite paths inside it as authority, for example `agent-claude-sdk/src/replay.py:40` names `server/src/copilot.ts`, `app/src/lib/copilot/stopped-turn.ts:12` names `server/src/channels/stall-guard.ts` and `agent-strands/src/system_prompt.py:5` names `runWith` in `server/src/copilot.ts`.

What this repository does hold is the whole client and the whole agent side. That is enough to describe identity, the read path, what the model sees on every turn and what happens when a second message arrives. It is not enough to describe the store's own schema. Anything that would need the server's source is marked UNKNOWN below.

The store itself is not local either. `docs/architecture.md:23` gives CopilotKit Intelligence the responsibility for durable threads, memory, Learning and the realtime gateway, and `.env.example:122-124` is explicit about the consequence: "Intelligence owns durable threads and memory and a deployment without it forgets every conversation. There is no degraded mode."

## 1. Where a conversation is identified

Three keys sit in a stack, and each one answers a different question.

**The conversation id** is the roster row. It is a plain opaque string, and it carries no channel identity in it (`api/openapi/conversations.yaml:1992-2005`). A conversation holds one or more Bots (`conversations.yaml:2009-2013`).

**The thread id** is the identity of the transcript. `threadId` is "The caller's own thread in the conversation, which its messages, approvals and reactions name" (`conversations.yaml:2014-2017`). The app states the same rule in the other direction, that "`threadId` is what makes two channels with the same coworker independent conversations" (`app/src/lib/channels/queries.ts:23`), on the `AgentChannel` type declared at `app/src/lib/channels/queries.ts:21-52`.

**The thread id is per person, not per conversation.** Two people in one group conversation each hold their own thread, and the group's shared transcript is assembled from them (`conversations.yaml:683-690`, which says a group conversation answers its shared transcript while any other answers "the caller's own exchange with one of its Bots"). Reactions are keyed by `threadId` too, and "Another person's thread answers with an empty list" (`conversations.yaml:8-20`).

**A deployment stamps the thread it owns.** The thread id is minted by the deployment rather than taken from the client, and `DEPLOYMENT_ID` "goes into every thread id this deployment mints, so its own conversations stay identifiable" (`.env.example:38-45`). The API says the same of the mint endpoint: "The id belongs to this OpenBot, so two OpenBots sharing one store of threads can tell their conversations apart. Nothing is stored until something is said in it" (`conversations.yaml:1205-1210`).

**There is a fourth key, for live updates only.** `liveThreadId` is "The id that live updates about this thread carry. Compare an incoming update with this one, and use threadId everywhere else. It is threadId itself in the organization default" (`conversations.yaml:2798-2811`). The realtime topic is `thread:<gateway name>` and a client must not build it from `threadId`, because outside the organization default the two differ (`api/asyncapi.yaml:195-215`, and the pattern `^thread:.+$` at `asyncapi.yaml:1319-1325`).

**How a new one starts.** There are two paths, and they differ.

For a channel, the app posts to `/conversations` and the server is idempotent by participant set rather than by request: "A conversation with the same Bots that the caller already has is returned rather than made twice" (`conversations.yaml:183-190`). So a second conversation with the same single Bot cannot be made by asking again. The app's own first-message sequences are ordered around this, creating the conversation, saving the model pick, uploading the files then opening it (`app/src/lib/channels/start.ts:80-95`), and discarding a group whose first message failed so it does not sit empty in everybody's roster (`app/src/lib/channels/start.ts:52-73`).

For a Bot's own page, the chat is kept only as its thread. The client mints a thread id through `/conversation-threads` (`conversations.yaml:1199-1245`) and remembers it per Bot in `localStorage` under `openbot.bot-thread.<agentId>` (`app/src/lib/copilot/bot-thread.ts:29-37`).

**How an old one resets.** For a channel there is no reset. The only routes are to rename it (`PATCH`, `conversations.yaml:335-384`) or to delete it (`DELETE`, `conversations.yaml:385-424`). No endpoint clears messages while keeping the conversation, and no code path rewrites an existing conversation's thread.

For a Bot's own page the reset is `startNew()`, which mints a fresh thread "independent of whatever was remembered" (`app/src/lib/copilot/bot-thread.ts:150-153`).

There is also an implicit reset, and the code names it plainly: "Intelligence is free to forget the thread behind it, expiry, environment reset, a wiped dev database. Remembering an id nobody upstream recognises does not fail loudly: every send just opens a new, empty thread under the old id" (`app/src/lib/copilot/bot-thread.ts:18-27`). The client guards against that by checking the thread still exists before trusting it, and only a provable "no" moves it to a fresh thread, because "discarding somebody's conversation on the strength of a network blip is the worse mistake of the two" (`app/src/lib/copilot/bot-thread.ts:112-129`).

## 2. How messages are stored

**Two stores, and neither is a file.**

Conversation metadata is in PostgreSQL. The service is `pgvector/pgvector:pg17` (`docker-compose.yml:9-11`), with a named volume `postgres-data` mounted at `/var/lib/postgresql/data` (`docker-compose.yml:45` and the volume declared at `docker-compose.yml:771`). `docs/architecture.md:16` gives PostgreSQL product data, audit rows, credentials, policy, grants, channels, components and the work queue.

Message content is not. It is in CopilotKit Intelligence, described as "Durable threads and memory" (`README.md:541`) and the place where "threads and memory live" (`docs/architecture.md:7`). The one read path the app has is `GET /api/copilotkit/threads/{threadId}/messages?agentId={}` (`app/src/lib/copilot/thread-messages.ts:263`, declared and justified as a runtime exception to the typed API at `api/client-boundary.allow.ts:249-254`). There is no on-disk file for a conversation anywhere in this repository.

**The unit stored is the AG-UI event, not a rendered message.** The realtime gateway replays a thread as `ag_ui_event` frames, each carrying "One AG-UI event, with every member the AG-UI protocol gives its type, plus its id" (`api/asyncapi.yaml:1424-1440`). The read endpoint hands back the turns that those events compose into, and the app validates each against `MessageSchema` from `@ag-ui/core` before use, because "whatever the history store held was handed to `setMessages` and then to every projection that reads a transcript" (`app/src/lib/copilot/thread-messages.ts:12-30`, the parse at `thread-messages.ts:85-99`).

**Append-only in practice, rewritten nowhere.** No operation replaces a message. There is no update or delete endpoint for a single message anywhere under `api/openapi/`, which the endpoint inventory in `api/openapi/conversations.yaml` bears out: the write operations on a conversation are create, rename, delete, mark-read, activity, signal-busy, add member, remove member, send message, attach, voice. Reactions are append-only and one-directional, a Bot reacting to a person's message (`conversations.yaml:1902-1918`).

One thing that looks like a rewrite is not. `repairUnansweredToolCalls` and `withStoredAnswers` reconcile the browser's copy against the store, giving a tool call with no answer the stored answer or an explanatory "not run" result (`app/src/lib/copilot/repair-history.ts:46-124`). Both operate on the in-memory copy that goes out with the next run. The store is only ever read.

**Writes go through the CopilotKit runtime**, not through the typed API. The run's events are written to the Intelligence thread and reach the app live through Intelligence's realtime gateway (`docs/architecture.md:42`). `POST /conversations/{id}/messages` is the headless variant, which runs the Bots "with no window left open" (`conversations.yaml:741-748`).

**The exact schema inside Intelligence is UNKNOWN.** Nothing in this checkout describes its tables, its file layout or its indexes.

## 3. What goes into the model's context on each turn

This is the part OpenBot is most deliberate about, and the code says why: "OpenBot restores a thread from Intelligence and sends all of it in `input.messages`, on every run" (`agent-claude-sdk/src/replay.py:1-5`). Nothing may depend on the harness process remembering an earlier run, because a restart, or the upstream adapter dropping an idle worker after 30 minutes, "would otherwise leave the Bot answering the newest message alone" (`agent-claude-sdk/tests/test_thread_history.py:1-7`).

**How many past messages: all of them, subject to a budget.** `REPLAY_BUDGET_TOKENS = 100_000` (`agent-claude-sdk/src/replay.py:56`), which is half of the 200K floor the file reasons about, the other half left for the framework's own prompt and tools, the Bot's granted tool schemas, its standing role and context, the tool calls of the turn and the reply (`replay.py:46-55`). The Agno harness uses the same number, "never more than this, which is the bound the Claude Agent SDK Bot replays to" (`agent-agno/src/conversation.py:52-60`).

**The character cut.** Tokens are estimated at `CHARS_PER_TOKEN = 1.5` (`replay.py:65`), chosen from measurement rather than prose averages: at 2.5 "a thread of CSV results that fitted the budget was over 200,000 tokens, and the provider refused it as too long" (`replay.py:57-64`). An image costs a flat `IMAGE_TOKENS = 4_784` (`replay.py:68`). One tool result is capped at `RESULT_CHARS = 100_000` (`replay.py:76`), and in the budget fitting earlier turns' results are cut to their first `OLD_RESULT_CHARS = 4_000` (`replay.py:71`), each ending with a note telling the model what was dropped and how to ask for less (`replay.py:79-86`).

**The order of eviction, and what is never evicted.** `fit_to_budget` cuts earlier turns' tool results first, oldest first and only as far as the budget needs, because "leaving out its oldest messages (`replay_start`) left out the person's own request: the Bot said it could no longer see the task it was half-way through" (`replay.py:239-268`). Then `replay_start` drops the oldest whole messages (`replay.py:270-308`). The person's first message is pinned whatever the budget (`replay.py:104-174`, and `replay_start`'s `pinned` argument). Everything from the latest user message onward is always kept, "it is what this run answers" (`replay.py:272-278`). The start never falls between a tool call and its result, "so no call is replayed without its answer and no answer without its call" (`replay.py:276-280`).

**No summarisation and no compaction.** The file says so and explains the reversal: "A warm worker used to keep the thread in a CLI session that compacted itself. A replay cannot be compacted: it is one user message, so a thread longer than the context window would fail every turn" (`replay.py:48-55`). What exists instead is truncation with an honest note, and an instruction for the model that "If you are asked about something that is not shown, say you can no longer see it" (`replay.py:159-167`).

**Two system rows are instructions, everything else is data.** The Bot's standing role and a summary of the tools it holds arrive as `system` messages at the head of `messages` on every run, with ids prefixed `standing-role:` and `granted-tools:` (`agent-strands/src/system_prompt.py:1-10` and `:37-44`, matching `SERVER_INSTRUCTION_ID_PREFIXES` in `agent-claude-sdk/src/replay.py:39-44` and `agent-agno/src/conversation.py:44-50`). Every other system or developer row is replayed where it stands, labelled, never as an instruction: a skill's instructions from the browser, the server's quoted personal-memory records, the learned-skill catalogue (`agent-strands/src/system_prompt.py:16-24`, `agent-agno/src/conversation.py:52-60`, `agent-claude-sdk/src/replay.py:327-341`).

**The whole restored thread reaches every harness.** `shared/harness_contract.py:46-74` builds the exact shape the server sends, two system rows then the turns, and each agent directory's `test_conversation_contract.py` asserts that a fresh process is shown all of it. `agent-antigravity/src/whole_thread.py:1-30` records why each harness needed work: upstream integrations read only `messages[-1]` and kept the rest in a per-thread cache, so a restart, an eviction or a first run on an existing thread lost everything before the newest line.

**Memory is kept apart from the chat log.** Memory is its own resource, per person, with its own list, create, change and forget operations (`api/openapi/memory.yaml:17-215`). It reaches a run in two ways, as a system row with id `openbot:personal-memory` and as AG-UI `context`, and the harnesses deduplicate the two so it is "said once, on every run" (`agent-strands/tests/test_conversation_contract.py:162-173` and `:176-199`). It is not part of the thread. A refused turn is likewise not part of the thread: `RefusedTurn` is "One of the caller's turns that was refused before it ran, so nothing of it is in the conversation's thread" (`conversations.yaml:2631-2640`).

## 4. Concurrency

**In one chat window, a second message is parked, not queued separately and not dropped.** The rule lives in `app/src/components/channels/composer/queue.ts:6-30`, and it is worth quoting because it is the design: "a message typed mid-turn is parked rather than dropped, and everything parked runs as ONE follow-up turn when the current one settles. One turn and not one per message, because three quick corrections are usually one correction typed in three breaths". Replaying them separately, the file explains, makes the Bot answer the first and act on it before it ever reads the sentence saying not to.

Settling means the turn ended, not that it succeeded, "which is what makes Stop a way of steering rather than a way of giving up" (`queue.ts:18-21`). A parked message does not join the running run, so the model never re-reads its input mid-turn. The reply does not see messages that arrived after it started, because they are held in the composer until the turn ends and then go out as a fresh run.

**The queue is deliberately not durable.** "THE QUEUE IS MEMORY IN ONE MOUNT AND NOTHING HERE PRETENDS OTHERWISE. The turn is driven from the browser, so the browser is the only place that knows one is in flight, and this state lives and dies with the component holding it. A reload loses the intent to run these words later, and so does walking to another channel" (`queue.ts:23-33`). A drain that fails puts the messages back in the queue rather than losing them (`queue.ts:35-44`, `app/src/components/channels/conversation-view.tsx:322-331`). A drain refused because the Bot still had the turn is retried after a delay (`app/src/components/channels/conversation-view.tsx:37-38`, `:328-331`).

**On the server side the state machine is visible in the API.** A message carries `status` of `queued`, `running`, `waiting`, `completed` or `failed`, and a person's message is always `completed` (`conversations.yaml:2562-2570`). `waiting` means the Bot is waiting for a person, and the reason is server-written words for whoever reads the transcript (`conversations.yaml:2577-2580`), drawn only to the person whose turn it was with a link to answer on the Bot's page, and to everybody else as "Waiting for someone else to answer" (`app/src/components/channels/group-chat.tsx:314-330`).

**Busy is announced, not stored.** `POST /conversations/{id}/signal-busy` tells the caller's "other windows and devices that a Bot started answering in the conversation, or stopped, so each shows it as working without waiting for the answer" (`conversations.yaml:506-513`). Work that outlives a browser is stored instead, as `ConversationWork` read from the hop queue and the routine runs, "so it holds for as long as the work does, across reloads and replicas" (`app/src/lib/channels/queries.ts:54-60`, schema at `conversations.yaml:2034-2068`).

**Message idempotency is by the caller's id.** "The message's id is the caller's own, so the same id sent again is the same message, not a second one" (`conversations.yaml:747-748`), and the send answer's `queued` is "False when the same message was already accepted" (`conversations.yaml:2751-2762`).

**Two people, or two tabs, sending at once is UNKNOWN.** Nothing in this checkout says whether the server serialises two concurrent runs on one thread, whether it merges them or refuses one. The client-side queue covers one mount only and says so. The `queued` status on a Bot reply is the strongest hint that the server holds work rather than rejecting it, and the honest liveness answer "live" is used to decide a stalled run is still a run (`app/src/lib/copilot/quiet-run.ts:6-18`), but neither settles the question.

## 5. Retention, privacy and deletion

**There is no expiry for a conversation.** No operation under `api/openapi/` sets a lifetime on a conversation or a message, and the only `expiresAt` in `conversations.yaml` belongs to a join token, valid "for about half a minute" and usable once (`conversations.yaml:1934-1957`, `api/asyncapi.yaml:228-233`). What does have a clock: audit rows through `AUDIT_RETENTION_DAYS` (`.env.example:9`) and `actionRecordRetentionDays` (`api/openapi/admin-settings.yaml:1339`), and unsent attachments through `STAGED_ATTACHMENT_HOURS`, default 24, deleted by the server's own scheduled work (`docs/configuration.md:124`).

Expiry of a thread, if it happens, is Intelligence's, and this repository treats it as something that may happen at any time rather than something it configures (`app/src/lib/copilot/bot-thread.ts:18-27`).

**Deletion is a conversation operation, and it is per-person or for everybody depending on the conversation.** `DELETE /conversations/{id}` says "Remove the conversation from the caller's list" (`conversations.yaml:385-390`). The live event says the other case: `deleted` is "The conversation was removed for everybody in it" (`api/asyncapi.yaml:996-999`). The app's confirmation wording tracks the edition, "It disappears for everyone in the conversation" for a team and "It's deleted, with all its messages" for one person (`app/src/components/channels/delete-conversation-dialog.tsx:25-31`). Two guards exist: a conversation that ships with OpenBot cannot be deleted, and `discardFailedStart` removes one only "if nothing was ever said in it" (`conversations.yaml:389-396`).

**Redaction is thin, and the code is candid about it.** "Secrets never enter the transcript: the trail records that a secret was requested and how long it was, not what it said" (`README.md:442`), and the vault's contents stay out of the conversation and out of memory (`docs/how-openbot-works.md:105-111`). Audit payloads have secrets "redacted from the payload before it is written" (`api/openapi/common.yaml:837-839`). But the Recorder's masking carries an unusually direct warning: "Masking for everything the Recorder captures, applied in the browser before anything leaves it. Intelligence does no server-side redaction, so these functions are the only defence for what reaches it" (`shared/recorder-masking.ts:1-3`). So conversation redaction is a client-side and policy-side discipline, not a store guarantee.

**Forget exists for memory, not for chat.** `DELETE .../memories/{memoryId}` is "Forget a memory: no Bot recalls it again, the backend's copy is retired, and a fact read in from a source stays forgotten when the source syncs again" (`api/openapi/memory.yaml:185-193`). There is no equivalent per-message forget.

**Export is UNKNOWN and almost certainly absent.** No export operation exists under `api/openapi/`, and the only download path in the conversation surface is a single attachment by id (`conversations.yaml:1119-1199`).

## 6. Search, listing and resume

**Listing is cursor-paged and pinned-first.** `GET /conversations` returns "pinned ones first, then the most recently used", 1 to 200 per page with a default of 50 (`conversations.yaml:124-132`, `:1850-1858`). The app flattens the pages so the sidebar and the socket patching it both see one array (`app/src/lib/channels/queries.ts:187-206`).

**Search covers the roster's text, not the transcripts.** `q` is 2 to 200 characters and "a search page holds at most 50" (`conversations.yaml:128-146`). The app states plainly what that searches: "The server searches the roster's own text (name, summary, opening and latest message) across the person's whole history. It does not search inside every message of a transcript, which is why the sidebar says what it searches" (`app/src/lib/channels/queries.ts:264-266`). There is no full-text search over messages anywhere in this checkout.

**Reading a transcript is newest-first and paged.** `GET /conversations/{id}/messages` returns "one page of what was said in the conversation, newest first", a cursor starting at the newest page (`conversations.yaml:683-690`), same 1 to 200 limit.

**Resume after a reload is a two-source merge.** On opening a conversation the chat joins the thread's realtime topic, which replays what the thread holds and then goes live (`api/asyncapi.yaml:195-215`), and separately reads the stored messages over REST. It merges the gateway snapshot with the stored rows, keeping local rows the store cannot parse, then sets them on the agent (`app/src/components/channels/channel-chat.tsx:897-925`). The gateway snapshot "can lag the store" and that is the stated reason for the merge. An unreadable history is never a reason to block typing: `readThreadMessages` is "A plain fail-closed function rather than a query" with a 1.5 second deadline, and every failure returns nothing and lets the composer open (`app/src/lib/copilot/thread-messages.ts:12-20`, `:64`).

**A run in progress is replayed from its start**, "so a reload, or a second tab or device of the same person, shows the whole of it", and a client that reconnects sends the last event id it saw and is sent only what came after (`api/asyncapi.yaml:203-215`). The join frame's `last_seen_event_id` is that mechanism (`asyncapi.yaml:1353-1362`).

**Resume after a crash is handled on the client, three ways.**

A turn that finished after its conversation closed is announced to the chat now on screen so it re-reads history, because "the reply was never streamed into it" (`app/src/lib/channels/turns-finished-away.ts:1-22`).

A run that goes silent is questioned rather than assumed dead: after 45 seconds with nothing arriving the server is asked whether the conversation still has a run, and only its answer ends the turn, because "a run that ends without its last event looks exactly like one that is thinking" (`app/src/lib/copilot/quiet-run.ts:6-18`). The comment names a real failure: the server was restarted mid-turn and the join was kept for a run that would never end, so the chat said "Thinking" for good and "the next message queued behind it" (`app/src/lib/copilot/join-thread.ts:62-64`).

The roster recovers from a missed event stream by refetching: "Nothing is replayed: on opening the socket, and again on a resync message, a client reads its conversations afresh over REST" (`api/asyncapi.yaml:92-105`, handled at `app/src/lib/channels/use-channel-events.ts:30-40`). The server sends that resync when its own subscription to Postgres comes back (`use-channel-events.ts:33-37`).

## 7. Anything specific to channels

**Slack, Microsoft Teams and SMS are real chat surfaces, and OpenBot runs none of them.** The mechanism is a `Destination`, described as "Somewhere outside OpenBot a person continues one conversation with one Bot: a Slack or Microsoft Teams chat, or a phone number" (`api/openapi/notifications.yaml:806-810`). It is required to name `conversationId` and `botId` alongside the external `address`, which is "the phone number for text messages, or the chat's own id in Slack or Teams" (`notifications.yaml:811-828`). So the external chat never gets a transcript of its own. It is bound to one OpenBot conversation and one Bot, and the history it continues is that conversation's existing thread.

The list endpoint states the rule in one sentence: "the places outside OpenBot a person continues their conversations with Bots: a Slack or Microsoft Teams chat, or a phone number for text messages, each tied to one conversation with one Bot" (`notifications.yaml:165-176`). A Slack account, a Teams account or a phone number can be connected "in one organization at a time" (`notifications.yaml:170-173`).

**The platform side is a separate product.** OpenBot reaches Slack and Teams "through [OpenTag](https://github.com/CopilotKit/OpenTag), the open-source Channels SDK front". OpenTag "calls OpenBot as its AG-UI agent", and "OpenBot does not hold a Slack app of its own" (`docs/configuration.md:719-723`). The agent endpoint is `<public URL>/api/delivery/webhooks/opentag/agent` (`configuration.md:731`), so from OpenBot's side an inbound Slack message is just another AG-UI run on the agent endpoint, indistinguishable in shape from a browser turn.

**Linking is a one-time code, and the linking person is the identity.** "A person links their Slack or Teams identity from a Bot's page, under **Reaching you**: OpenBot shows a one-time `link <code>` message, valid for ten minutes, which they send to the OpenTag app in a direct message. On Slack, a code posted in a shared channel is canceled, because whoever sends it first is linked to that Bot" (`configuration.md:731-735`). After that "only that person's messages reach their chosen Bot, in their own OpenBot conversation, with learning, governance, approvals and audit on every turn. Anyone unlinked is told how to link and nothing runs" (`configuration.md:734-736`). The API's link endpoint is the same code, "a one-time code the person sends the OpenBot app in Slack or Teams" (`notifications.yaml:209-225`, schema at `:886-900`).

**A channel turn carries approvals.** "Approval requests appear as OpenTag approval cards (allow once, always allow, cancel) and are decided through the approvals service as the linked owner", and "a reply to a Bot's question answers that question" (`configuration.md:736-738`). The card's own logic is shared between the server and the app so the two cannot drift, and the server's side lives in `server/src/delivery/opentag-agent.ts` (`shared/standing-rule.ts:16-19`).

**A phone is the third surface, with carrier opt-out.** `verifyPhoneDestination` texts a code and nothing is connected "until the code comes back through confirmPhoneDestination within ten minutes" (`notifications.yaml:275-285`). SMS through Twilio honours Advanced Opt-Out. `STOP` "(and Twilio's other opt-out keywords) marks the number opted out, later messages show `opted_out` in the delivery history instead of being sent" and `START` resumes, and "Twilio sends the confirmation reply itself" (`docs/configuration.md:750-752`, matching `optedOutAt` at `notifications.yaml:829-834`).

**Disconnecting is the only reset an external channel gets.** `DELETE .../destinations/{destinationId}` is "Stop continuing a conversation in that Slack or Teams chat, or by text to that phone" (`notifications.yaml:398-406`). Nothing in that endpoint touches the conversation or its thread, so unlinking a chat leaves the history where it was.

**Nothing else exists.** A search across the whole checkout finds no Telegram integration, no WhatsApp integration, no Discord integration and no Signal integration. There is no per-platform thread id, no inbound edit event and no inbound delete event to handle, because none of the three surfaces it does support is handled inside OpenBot.

**A group is a conversation with more than one Bot.** A group is "two or more Bots that answer in the order given, on one transcript other people can be added to" (`conversations.yaml:186-190`). Membership is explicit, a list of Bots in answer order then people in join order, with the first person as creator (`conversations.yaml:552-559`, schema at `:2457-2484`). Adding somebody shares everything: "They see the whole transcript" (`conversations.yaml:593-597`). Each Bot's reply in a group carries `answeredBy` for an answer passed on from another Bot, and `declined` for a reply the person chose not to share, "It was a choice, not a fault, and nothing was sent" (`conversations.yaml:2581-2588`).

**Threads and replies are per person, and the group view is a composition.** The messages endpoint answers "the shared transcript" for a group and "the caller's own exchange with one of its Bots, named by botId" for anything else (`conversations.yaml:683-690`). So there is no single group thread id, and the per-person `threadId` on `Conversation` (`conversations.yaml:2014-2017`) is what each person's view is built from.

**Reactions exist and are append-only** (`conversations.yaml:8-60`, `:1902-1918`).

A task is its own conversation: `task` on a channel marks "a task's own conversation, which holds one piece of work started from a check-in" (`app/src/lib/channels/queries.ts:117-121`), and a task carries its own `conversationId` and `threadId` (`conversations.yaml:2839-2892`). Steering a task is a message in its thread rather than an interruption of a run (`shared/orchestration.ts:236-256`).
## License

MIT. The root `LICENSE:1-3` reads "MIT License", "Copyright (c) 2026 CopilotKit", and `package.json:4`, `app/package.json:3` and `shared/package.json:3` each declare `"license": "MIT"`. There is no second license file in the tree and no copyleft obligation anywhere in it.

## Pieces small enough to reimplement

Five pieces are worth borrowing wholesale because they are small and their reasoning is the valuable part.

The thread naming and stamping rule is a paragraph and a check. A deployment id goes into every id it mints (`.env.example:38-45`) and a remembered id is re-verified before it is trusted, with an inconclusive check keeping the old one (`app/src/lib/copilot/bot-thread.ts:112-129`). That is roughly 40 lines of judgement with no dependency.

The composer queue is one file with a pure reducer beside it (`app/src/components/channels/composer/queue.ts` plus `queue.test.ts`). The rule, park mid-turn text and run it as one follow-up turn keyed on the turn ending rather than succeeding, is a dozen lines. The rest of the file is the argument for it.

The budget and eviction policy is five constants and two functions: a token estimate, a per-result size cap, a cut that says how much it cut and an eviction order that protects the person's first message and the current turn (`agent-claude-sdk/src/replay.py:56-308`). It reads as portable prose before it reads as Python.

The label-everything-that-is-not-an-instruction rule is a constant and a filter. Only two id prefixes are instructions, everything else is replayed where it stands as labelled data (`agent-strands/src/system_prompt.py:37-45`, `agent-agno/src/conversation.py:44-50`). That is the whole defence against a skill or a memory row being read as a system instruction.

The channel binding is the smallest idea with the largest payoff. An external chat gets a row naming one conversation, one Bot and one address (`api/openapi/notifications.yaml:806-828`). That is a foreign key, and it means a messaging surface needs no history of its own, no separate transcript and no reconciliation with the web app. It also means unlinking is a single delete with no effect on the conversation.

The parts that are not small are the parts that need a server: the roster, the per-person thread split inside a group, the joining of a live stream to a stored transcript with event-id resume, the liveness question asked of a run that has gone quiet, and the OpenTag pairing that turns a Slack or Teams message into an AG-UI run.

## What fits a file-based orchestrator of headless CLI runs

The valuable transfer is the shape of the identity, not the storage.

A conversation is a directory. Its name is the roster id, its `thread.json` holds the participants, the created time and the per-participant thread id, and its messages are one append-only JSON Lines file per participant thread rather than one file per message. That mirrors OpenBot exactly, where the conversation is one record and the transcript is per person (`conversations.yaml:2014-2017`), and it makes the group case fall out without a special case, since a group view is a merge of participant files.

The deployment stamp is worth copying in full. Ids should be minted locally and carry a prefix that says which machine and which deployment made them, so two checkouts sharing a backup directory cannot be confused (`.env.example:38-45`). The verification rule beside it matters more in a file world, not less, because a directory can be deleted by hand: a remembered id should be treated as gone only when its absence is provable, and a failed stat should keep it (`app/src/lib/copilot/bot-thread.ts:112-129`).

The turn boundary is the concurrency answer and it needs no lock. One message typed while a run is going is parked in the orchestrator's own memory and drained as a single follow-up run when the current one exits, keyed on exit rather than on success, which makes a stop button a way to steer rather than a way to give up (`queue.ts:6-30`). Because the drain is in memory it must be honest about that, and a failed drain must put the words back (`queue.ts:35-44`).

Where a channel is involved the binding is a single row, not a second store. An external chat address points at one conversation id and one Bot id, so the messaging surface inherits whatever history that conversation already has and needs no export, no merge and no separate retention rule. Disconnecting removes the row and nothing else.

The eviction policy transfers as is. A headless CLI run has the same problem OpenBot names: a thread sent whole eventually exceeds the window and then every turn fails. A token estimate, a per-result size cap, a cut note the model can act on and an order that protects the first request and the current turn (`agent-claude-sdk/src/replay.py:56-308`) is a complete answer, and it is better than summarisation because it is deterministic and a person can see what was dropped.

The two-row instruction rule transfers too, and it is the cheapest safety measure in the whole design. Every file the orchestrator dumps into context is data with a role label, and exactly two things are instructions (`agent-strands/src/system_prompt.py:37-45`). Without that rule a quoted file becomes a system prompt.

What does not transfer is the read path. OpenBot reads a snapshot over REST and joins a live stream, then merges the two because the stream can lag (`app/src/components/channels/channel-chat.tsx:897-925`). A file-based orchestrator holds the file, so it can read the file and watch it, and the merge disappears along with the whole class of bug that made the merge necessary. The equivalent hard problem in a file world is a partial write during a crash, and the OpenBot answer to that, one record per line appended and a reader that skips what does not parse while counting it out loud (`app/src/lib/copilot/thread-messages.ts:12-30`, `:85-99`), transfers directly and is worth more than the queue.

What should not be copied is the absence of retention. OpenBot has no expiry and no per-message delete, only whole-conversation delete and a memory forget (`conversations.yaml:385-424`, `api/openapi/memory.yaml:185-193`). A file-based system gets a size cap and a rotation policy almost for free, and going without one because the reference went without one would be copying a gap rather than a decision.

## Files searched

Under `specs/system-skilled-bots/context/OpenBot-main`:

- Root: `LICENSE`, `README.md`, `package.json`, `docker-compose.yml`, `.env.example`, `AGENTS.md`
- `docs/`: `architecture.md`, `how-openbot-works.md`, `configuration.md` (including the OpenTag pairing section), `TELEMETRY.md` (the `external_channel` run surface), `personal-edition.md` (Slack and Teams off in that edition), `api-and-migrations.md`, `development.md`, `routines.md`, `automatic-learning.md`
- `api/`: `openapi/conversations.yaml`, `openapi/memory.yaml`, `openapi/notifications.yaml`, `openapi/admin-settings.yaml`, `openapi/common.yaml`, `openapi/connections.yaml`, `openapi/moves.yaml`, `asyncapi.yaml`, `client-boundary.allow.ts`
- Root `CHANGELOG.md`, for its entries naming OpenTag and Reachability
- `app/src/lib/`: `channels/queries.ts`, `channels/start.ts`, `channels/mutations.ts`, `channels/mark-read.ts`, `channels/run-reply.ts`, `channels/turns-finished-away.ts`, `channels/use-channel-events.ts`, `copilot/thread-messages.ts`, `copilot/bot-thread.ts`, `copilot/repair-history.ts`, `copilot/join-thread.ts`, `copilot/quiet-run.ts`, `copilot/stopped-turn.ts`, `copilot/live-thread-updates.ts`, `copilot/conversation.tsx`, `slack/mentions.ts`
- `app/src/components/`: `channels/channel-chat.tsx`, `channels/group-chat.tsx`, `channels/conversation-view.tsx`, `channels/delete-conversation-dialog.tsx`, `channels/composer/queue.ts`
- `app/tests/`: `channel-history-refresh.test.tsx`, `channel-search.test.ts`
- `shared/`: `conversation-title.ts`, `orchestration.ts`, `harness_contract.py`, `recorder-masking.ts`, `slack-mentions.ts`
- `agent-claude-sdk/`: `src/replay.py`, `src/adapter.py`, `src/main.py`, `tests/test_thread_history.py`
- `agent-agno/`: `src/conversation.py`, `tests/test_conversation_contract.py`
- `agent-antigravity/`: `src/whole_thread.py`, `tests/test_conversation_contract.py`
- `agent-strands/`: `src/system_prompt.py`, `tests/test_conversation_contract.py`
- `agent-ag2/`, `agent-adk/`, `agent-crewai/`, `agent-llamaindex/`, `agent-microsoft/`, `agent-pydantic-ai/`, `agent-langgraph-ts/`, `agent-langgraph-agui/`, `agent-mastra/`: conversation contract tests only
- `extension/`: `src/background/agent/events.ts`, `src/shared/agui.ts` (searched, no conversation store)
- `mobile/`, `desktop/`: searched for a history store, none found
