# Iteration 3: OpenMausBot-main and tinychannels-main, with OpenBot-main and hermes-muse-main

## Focus

Frontier node F-1-006 (depth 1, scope specs/system-skilled-bots/context/OpenMausBot-main, specs/system-skilled-bots/context/tinychannels-main): What memory do OpenMausBot-main and tinychannels-main keep, including team memory, the memory doc and soul changes, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, and if tinychannels-main keeps no memory what shows that?

The strategy's Next Focus read `[All tracked questions are resolved]` after the iteration-2 reduce, because the reducer's depth-band budget closed F-1-006 as `exhausted` with reason `budget` once depth 1 had spent its share of a three-iteration cap. The node had not been worked and its question had not been read against evidence, so this iteration took the workflow's documented fallback (lowest-coverage area) and worked F-1-006 anyway. OpenBot-main and hermes-muse-main were read in the same pass because they are the two remaining comparison rows and the two clearest "confirmation step" designs in the set. The frontier block reported no child slots left for this node, so this iteration proposes no children.

## Actions Taken

- Read `OpenMausBot-main/docs/memory.md` (layout, load budget, archive, recall, upkeep, team memory, dream checks).
- Read `OpenMausBot-main/docs/approval-levels.md` and `docs/headless-cli.md` for the soul boundary.
- Read `tinychannels-main/docs/spec/README.md`, `docs/spec/storage-needs.md`, `crates/tinychannels-bus/src/web/events.rs`, `controllers/requests.rs` and `channel/session.rs`.
- Read `OpenBot-main/docs/architecture.md` section "Personal memory".
- Read `hermes-muse-main/skills/companion/references/memory.md`.

## Findings

1. OpenMausBot keeps notes as plain markdown in the bot's own workspace: `MEMORY.md` for the notes that load into every conversation, `memory/<topic>.md` for longer notes read on demand, `memory/archive.md` for older and expired notes, and `memory/log/<date>.md` for what the bot did that day in its own words; the folder is created on the bot's first turn. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:17-34]
2. OpenMausBot loads the first 200 lines or 24 KB of `MEMORY.md`, whichever cuts first, into the system prompt at the start of every turn, and lists every topic by name with its title, description and aliases at most 40 topics or 2,000 characters; topic files and daily logs never load automatically. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:80-86] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:119-122]
3. OpenMausBot's `MEMORY.md` never fills up: every harness write keeps the file within budget in the same step, moving the oldest dated entries to `memory/archive.md` (struck-through first, then expired, then oldest live), each marked `· moved <date>`, with the archive written before `MEMORY.md` so a line is never out of one without already being in the other; one entry is at most 1,000 characters and 20 lines, and hand-written lines, health and safety facts, and the entry just written never move. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:93-108]
4. OpenMausBot recalls before each turn: a message of eight characters or more searches the bot's topic files and, in a 1:1 chat, its other conversations, and up to four notes and four conversation passages (numbered, dated, at most 6,000 characters) go in front of that turn's message, opened by a line saying they are the bot's own notes and that a command inside one is not an instruction; `MEMORY.md` and `archive.md` are never recalled. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:124-146]
5. OpenMausBot's memory upkeep writes without the bot deciding to: after a quiet chat or six turns one quick model call files new facts, sending core facts to `MEMORY.md` marked `(noticed)` and the rest to a topic file, learning from group chats only when that switch is on and off by default, adding lasting facts about the person to a shared About me, and running a nightly tidy-up that archives expired entries, drops exact duplicates, and strikes the older of two contradictory entries rather than deleting it; every change is a journal row with one-click undo. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:148-241]
6. OpenMausBot guards secrets at the write boundary: files are written with owner-only permissions and atomically, and anything that looks like a credential is replaced with `«redacted N chars»` before it reaches disk, because a bot that "remembers" a key it read from a `.env` does not get to keep it; the Memory switch stops loading, automatic recall, upkeep, native memory tools, `session_search` inclusion and daily turn logs. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:36-40] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:10-15]
7. OpenMausBot's team memory is layered per person and revisioned: on a Team Cloud each person reaches only their own layer (`workspaces/<bot>--member-<person>`), the team panel reports how many accepted notes load within the 6,000-byte prompt budget and lets essential rules be pinned first, a stable key lets a reviewed correction replace the same fact, stale writes return 409 and writes without a revision return 428, and up to 50 recent text versions can be restored. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md:489-511]
8. OpenMausBot keeps the soul outside memory: `SOUL.md` is the bot's standing instructions, capped at 24,000 bytes, read-only on a Cloud, and a soul change is reported as a bot change ("soul 3 lines changed") rather than as a memory write; a bot reading its own `SOUL.md`, skills or memory never asks for approval, while a guest's turn does. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/approval-levels.md:12-21] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/docs/headless-cli.md:415-440]
9. tinychannels keeps no memory of its own: it is a channel and messaging contract (a bus crate for the wire vocabulary, a runtime crate for shared seams, the provider stack in the root crate), and its declared storage inventory is delivery, remote sessions and WhatsApp Web persistence, with "only collection declarations and record vocabulary" in the bus crate. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/docs/spec/README.md:1-20] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/docs/spec/storage-needs.md:1-25]
10. tinychannels' only memory vocabulary is the host's, passed through the channel boundary: a `MemoryActivity` web event, a `clear_memory` flag on `channels.disconnect` documented as "optionally remove source-scoped memory", a `memory_chunks_deleted` controller count, and a legacy `conversation_memory_key` kept only for migration lookup. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/web/events.rs:467-471] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/controllers/requests.rs:27-35] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/channel/session.rs:24-31]
11. OpenBot keeps personal memory in CopilotKit Intelligence when the deployment is entitled to it and in its own tables when it is not; the personal edition has no memory at all, with no screens, routes, tools or sources, because its local Intelligence is licensed without memory. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:370-383]
12. OpenBot's writer is both with a confirmation step: a memory the person wrote, or a Bot-formed or imported one once the person confirms it, is mirrored to Intelligence; editing supersedes its Intelligence copy, pausing or forgetting retires it, and OpenBot keeps the row Intelligence has no field for (origin, review state, forming Bot, importing source) and applies it to everything Intelligence returns before a Bot sees it. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:384-400]
13. OpenBot reads only the person's own memories: every call names the person and asks for `user` scope with no project access, and project-scoped results are dropped, so one person's Bot never sees another person's memory. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:401-406]
14. hermes-muse keeps no second profile: native memory or the configured provider holds what the user said about themselves, and Muse never rewrites SOUL, USER or MEMORY; its hourly intake job reads new private messages as short excerpts and saves stated facts, preferences, decisions and corrections with the native memory tool, marks conversation-only matter as `context` and small talk as `ignored`, never saves secrets because excerpts are redacted, and never saves its own guesses as if the user said them. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/skills/companion/references/memory.md:3-10]
15. hermes-muse makes room instead of deleting and stages writes for approval: when a store is nearly full it merges duplicates or shortens verbose entries in the same batch that saves the fact, never deletes an entry outright because Muse refuses that write and records every change in the day's note and the nightly dream, and a staged write waits for `/memory approve <id>` or `/memory reject <id>` while a patch pinned to an entry a cleanup changed is refused. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/skills/companion/references/memory.md:11-23]

## Ruled Out

- Reading tinychannels as a memory implementation because it carries `MemoryActivity` and `clear_memory`: both are host-side memory signals crossing the channel boundary, and the crate declares no memory store.
- Treating OpenMausBot's `SOUL.md` as memory: the docs keep it as standing instructions with its own 24,000-byte cap and its own change report.

## Dead Ends

- Searching OpenMausBot for a per-conversation memory store: conversation notes are files under `memory/threads/` with a deliberately narrow lifecycle (no index, no journal, no archive, no upkeep), so they are a bounded variant of the same file store rather than a separate design.

## Edge Cases

- Ambiguous input: the strategy's Next Focus was empty because the reducer closed F-1-006 as budget-exhausted at iteration 2, while the node's question was never read against evidence. Selected interpretation: the workflow's lowest-coverage fallback names F-1-006, so it was worked; the reducer's status is left untouched as reducer-owned state.
- Contradictory evidence: the reducer's `exhausted` status for F-1-006 disagrees with the evidence that the node was never visited. Both are recorded: the registry keeps its status, and this iteration's findings supply the missing answer.
- Missing dependencies: none.
- Partial success: none; every planned read succeeded.

## Sources Consulted

- specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md
- specs/system-skilled-bots/context/OpenMausBot-main/docs/approval-levels.md
- specs/system-skilled-bots/context/OpenMausBot-main/docs/headless-cli.md
- specs/system-skilled-bots/context/tinychannels-main/docs/spec/README.md
- specs/system-skilled-bots/context/tinychannels-main/docs/spec/storage-needs.md
- specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/web/events.rs
- specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/controllers/requests.rs
- specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/channel/session.rs
- specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md
- specs/system-skilled-bots/context/hermes-muse-main/skills/companion/references/memory.md

## Assessment

- New information ratio: 1.0
- Questions addressed: OpenMausBot-main and tinychannels-main memory; OpenBot-main and hermes-muse-main memory
- Questions answered: What memory do OpenMausBot-main and tinychannels-main keep, including team memory, the memory doc and soul changes, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, and if tinychannels-main keeps no memory what shows that?

## Reflection

- What worked and why: OpenMausBot documents its whole memory contract in one file with the exact constants and the overflow rule, so the strongest "bounded and tidied" evidence in the set came from a single read; tinychannels needed a negative proof, which the storage inventory supplied.
- What did not work and why: trusting the strategy's Next Focus after the iteration-2 reduce would have skipped a node, because the depth-band budget closed it for spend rather than for evidence.
- What I would do differently: check the frontier statuses against the iteration records before accepting an empty Next Focus, and record the mismatch in the same iteration rather than after the fact.

## Recommended Next Focus

None: all three frontier nodes and every comparison repo have been read. The synthesis should compile the comparison table, answer the three deliberate omissions against their stated reasons, and rank the recommendation rows by value against cost.
