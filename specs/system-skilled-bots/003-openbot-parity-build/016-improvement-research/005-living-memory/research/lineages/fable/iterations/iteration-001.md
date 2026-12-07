# Iteration 1: OpenBot-main and OpenGhost-main memory, measured against the two bounded files

## Focus

Frontier node F-1-001 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, specs/system-skilled-bots/context/OpenGhost-main): What memory do OpenBot-main and OpenGhost-main keep, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, measured against the two bounded files the memory phase built from them?

Selected interpretation: read the memory module, its tool handler and its prompt contract in each repo, then set each trait against our product code. The full reading of our own side (the three exclusions and the 018 children) is deferred to node F-1-005.

## Actions Taken

1. Listed memory-named files in both repos and read `OpenGhost-main/memory.js` whole.
2. Grepped the OpenGhost prompt, tool table and `chat.js` for every memory call site, then read the tool handler, the post-reply fact pass and the tidy trigger.
3. Read the OpenBot memory API contract (`api/openapi/memory.yaml`), its architecture and product docs, and the tool-name table.
4. Read our `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts` whole and mapped the memory call sites in `dispatch.ts`, `runner.ts`, `answer.ts`, `needs-you.ts` and `.skilled/bin/bots.cjs`.

## Findings

1. OpenGhost keeps one memory of the user shared by every chat, a list of short records `{ id, text, at, by }` under one store key, bounded at 400 characters a record, 60 records, and a "crowded" mark at 28 records or 3,600 characters [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:9] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:11] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:90]. Our bounds are the same three numbers, 60 entries, 3,600 bytes and 400 characters, but ours treats 3,600 as a hard refusal where OpenGhost treats it as the tidy trigger [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:25] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:126].
2. OpenGhost's writer is the agent itself with no confirmation step: the prompt tells it to save on its own, "at once, in the same reply", and not to "ask leave", and the tool handler adds the record directly with `by: 'agent'` [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js:107] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3568]. The user is the second writer, reading and editing in Settings, with an off switch and a clear that asks first [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:4] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/settings-memory.js:53] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/settings-memory.js:80]. What replaces confirmation is visibility: every agent write in a reply becomes one "Memory updated" pill in the chat [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3586] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:158].
3. OpenGhost has a third writer, a separate post-reply model pass (the fact keeper) that is asked apart "once the agent has finished a reply" because "models of every size let facts pass by while they work", and writes at most 6 memory saves per look through the agent's own tool so the same rules hold [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/fact-keeper.js:4] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/fact-keeper.js:20] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3595] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3629]. It skips a reply in which the agent already touched the memory [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3609].
4. OpenGhost tidies in three layers. The agent is told to update the record a new fact belongs to rather than write a second one, and never to leave two that disagree [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js:109]. A full memory refuses the save and shows the whole memory so the agent can update or forget instead [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:311] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3567]. A crowded memory is rewritten whole by the chat's own model after the reply, and the rewrite is accepted only when it is a shorter list of plain records and no source record was removed meanwhile; records added or changed meanwhile stay [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3646] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:13] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:145] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:147].
5. OpenGhost recalls by whole injection only: the memory goes in as a note "from the app, not from the user" at the start of a conversation and again whenever it changed, one line a record with its id [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:119] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:90] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:1929]. No search, ranking or embedding was found in the module [INFERENCE: memory.js holds only add, update, remove, clear, lines and tidy, and the grep over chat.js, agent-tools.js and agent-prompt.js showed no recall tool].
6. OpenGhost's memory is user modelling by definition: it holds who the user is, their computer and tools, how they want answers, and corrections they would not want to make twice, and project facts are sent to AGENTS.md instead [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js:107] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js:123].
7. OpenGhost's privacy guards are a memory off switch that also blocks saves, a refusal to write anything said in a password-protected chat into the shared memory, and helpers that are started without the memory tool [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:309] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:310] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/agent-tools.js:194]. No secret scan runs on a record: the only cleaning is whitespace collapse and the 400 character cut [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:17]. Ours scans a proposal against the known secret values twice, at proposal and at confirm [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1712] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:172].
8. OpenBot keeps per-person facts as rows, each carrying `provenance`, `sourceId`, `enabled`, `reviewState` (unreviewed, confirmed, edited), `formedBy` (person, import, bot, intelligence) and `formedByBotId` [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:524] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:559] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:565]. One fact is at most 6,000 characters [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:609]. No bound on the number of facts appears in the contract [INFERENCE: the list is cursor-paged at memory.yaml:594 and the schema carries no maxItems].
9. OpenBot's writers are the person and the Bot with a confirmation step between: a fact the person writes is "theirs and reviewed", while one a Bot formed or a source read in is `unreviewed` and "no Bot recalls it until the person accepts it" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:72] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:561]. This is the model our memory-proposal item mirrors: one `[REMEMBER]` line becomes a needs-you item and only a confirm appends [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:52] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1743] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:186].
10. OpenBot scopes recall by writer: "Facts you add are shared with all your Bots. Facts a Bot picks up while working stay with that Bot", enforced by `formedByBotId` ("Only that Bot recalls it") [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/how-openbot-works.md:62] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:572]. Our two files are the same split, the shared file every bot reads and the bot's own file a confirmed proposal appends to [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1379] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:167].
11. OpenBot recalls through a tool, not whole injection: the Bot has `recall_personal_memory`, `remember_personal_fact`, `save_observed_memory`, `form_memory` and `forget_personal_memory`, and "recall for a search is ranked by Intelligence", an external service, with OpenBot's own tables as the fallback when that service is not entitled or is down [SOURCE: specs/system-skilled-bots/context/OpenBot-main/shared/tool-name.ts:716] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/shared/tool-name.ts:732] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:380] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:392]. The ranked recall is therefore a property of the hosted service, not of OpenBot's own code.
12. OpenBot tidies by person action only: pause (`enabled: false`, "a paused memory is never recalled"), edit, and forget, where a forgotten imported fact "stays forgotten when the source syncs again" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:556] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:187]. No consolidation or summarising pass is described in the contract or the architecture section [INFERENCE: architecture.md:370-395 lists mirror, scope, elsewhere-formed and fallback behaviour only; the server code is not in this snapshot, so a server-side pass cannot be ruled out].
13. OpenBot's privacy rule is strict ownership: only the person may list or change their memories, "an administrator can't either", every call asks for `user` scope and project-scoped results are dropped, so one person's Bot never sees another person's memory [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:32] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:782] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:386]. The personal edition ships no memory at all [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:374].
14. OpenBot has a second inflow, memory sources: a Bot reads facts in from one of its app's read actions, and what it reads "waits for the person's review before any Bot recalls it" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:266] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:269].
15. Measured against both, our memory is the review model of OpenBot on the storage of OpenGhost, with four traits neither repo lacks and we do: (a) no update in place, since our file supports append and forget only [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:282] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:318]; (b) no early signal, since a file is silent until the append is refused as `memory-full` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:228]; (c) no pause, only forget [SOURCE: .skilled/bin/bots.cjs:84]; (d) one proposal per run where OpenGhost's keeper may write six [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:94] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/fact-keeper.js:20].

## Questions Answered

- What memory do OpenBot-main and OpenGhost-main keep, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, measured against the two bounded files the memory phase built from them?

## Questions Remaining

- turnstone-main and hermes-muse-main (node F-1-003).
- What living memory should mean for skilled bots (node F-1-005).

## Ruled Out

- Reading OpenBot's server memory implementation: the snapshot holds the API contract, the web and mobile clients and the docs, and no server source for memory, so recall ranking and any server-side consolidation can be cited only from the docs.
- Looking for embeddings in OpenGhost: the memory module is a 60-record list with whole injection and holds none.

## Dead Ends

- OpenBot server-side memory code in this snapshot (not present).

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: OpenBot's product doc says a Bot "checks its memory" as though memory were always there, while the architecture doc says the personal edition has no memory at all. Both are cited; they describe different editions and do not conflict.
- Missing dependencies: OpenBot server source for memory is absent; the contract and docs were used instead, and findings 8 and 12 mark what that leaves inferred.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/context/OpenGhost-main/memory.js:1-213
- specs/system-skilled-bots/context/OpenGhost-main/chat.js:90, 309-311, 1929-1931, 3558-3649
- specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js:105-123
- specs/system-skilled-bots/context/OpenGhost-main/agent-tools.js:194, 209
- specs/system-skilled-bots/context/OpenGhost-main/fact-keeper.js:1-30
- specs/system-skilled-bots/context/OpenGhost-main/settings-memory.js:37-97
- specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:20-36, 68-82, 125-140, 183-192, 262-272, 524-612, 779-800
- specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:370-395
- specs/system-skilled-bots/context/OpenBot-main/docs/how-openbot-works.md:59-63
- specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:1-90
- specs/system-skilled-bots/context/OpenBot-main/shared/tool-name.ts:715-735
- .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:1-364
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:51-95, 641-655
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1374-1389, 1700-1754
- .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:138-186
- .skilled/bin/bots.cjs:79-84, 208-254, 2050-2057

## Assessment

- New information ratio: 1.0
- Questions addressed: the F-1-001 question
- Questions answered: the F-1-001 question

## Reflection

- What worked and why: reading the one memory module in OpenGhost end to end, then following its three call sites, gave the whole lifecycle in four reads because the repo keeps memory in one file.
- What did not work and why: looking for OpenBot's recall code, because the snapshot ships the contract and clients without the server.
- What I would do differently: for a repo that is a client plus contract, start from the architecture doc rather than from file names.

## Recommended Next Focus

Work frontier node F-1-003: turnstone-main and hermes-muse-main, with attention to structured memory, the recall tool and relevance ranking, and to whether either one bounds or tidies without a model call. In the same pass, take a first reading of the five repos outside this lineage's share (buzz, openhuman, OpenMausBot, rakazo, tinychannels) far enough to fill their Repo Comparison rows.
