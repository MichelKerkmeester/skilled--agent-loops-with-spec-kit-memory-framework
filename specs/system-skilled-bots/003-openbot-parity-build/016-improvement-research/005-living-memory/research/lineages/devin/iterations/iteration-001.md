# Iteration 1: openhuman-main with openhuman-full, and OpenGhost-main

## Focus

Frontier node F-1-002 (depth 1, scope specs/system-skilled-bots/context/openhuman-main, specs/system-skilled-bots/context/openhuman-full): What memory do openhuman-main and openhuman-full keep, including memory v2, embeddings and the vendored tinymemory, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?

OpenGhost-main was read in the same pass because it is the direct source of our three bound numbers and of the tidy rewrite our phase refused, so the node's question and our own refusals are answered from the same evidence. The frontier block reported no child slots left for this node, so this iteration proposes no children.

## Actions Taken

- Read `crates/openhuman-core/src/memory/README.md` end to end (the host-side contract for the whole memory domain).
- Read `memory/host_policy.rs`, `memory/lifecycle/mod.rs` and `memory/lifecycle/memory_block.rs` for the scrub policy, the recall policy and the belief/fact ordering.
- Read the populated vendored engine at `openhuman-full/vendor/tinymemory` (`README.md` engine table, `docs/specs/memory-v2.md` recall and fetch contract, `crates/tinymemory-api/src/consolidate/mod.rs`).
- Confirmed what openhuman-full adds over openhuman-main: `openhuman-main/vendor/tinymemory` is an empty submodule mount, while `openhuman-full/vendor/tinymemory` holds the full crate tree.
- Read `OpenGhost-main/memory.js` and the memory call sites in `OpenGhost-main/chat.js`.

## Findings

1. openhuman keeps three kinds of memory in one TinyMemory layout: shared learnings at the root, a "brain" of synced documents filed under `source:<kind>` with no agent id, and one agent's conversations at `agent:<memory agent>` with one turn per item. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:58-64]
2. The host does not own the engine: TinyMemory owns the engine contract, the turn lifecycle and the engines, while openhuman applies policy (credentials, consent, scrubbing, scheduling, deletion) and exposes it through `openhuman.memory_*` RPCs, a `memory` agent tool, cron jobs and the event bus. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:3-10]
3. Who writes: both, with no confirmation step. Automatic turn hooks log the user message (index 2n) and the reply (2n+1) and queue recall; the agent writes through the `memory` tool, and a finished plan's notes are queued as learnings (facts as `fact`, blockers as `correction`); the operator writes by ingesting files into the brain and by registering sources in `config.toml`. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:103-145] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:234-257]
4. Bounding and tidying: belief builds and deferred ingests are queued in `<workspace>/memory/jobs.json`, de-duplicated (two builds of one scope are one build) and run only once at least `[memory.recall] build_delay_secs` old; compaction enriches from completed context and queues recall of the folded-away turns; deletion forgets matched items by id with an explicit `redact_events` cascade and queues a `PendingDeletion` when the engine is off. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:213-218] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:259-270] [SOURCE: specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/crates/tinymemory-api/src/consolidate/mod.rs:49]
5. Recall: `prefetch::pre_turn` takes a completed cached pack and queues the work; `MemoryPackMiddleware` adds the pack to each model request of the turn as an ephemeral instruction that is never written to the transcript; a transcript generation start renders beliefs then facts/learnings into the system prompt; `recall_each_turn_ms` optionally waits for the current message's pack. The cache bounds are 60-second expiry, at most 64 entries per context, 64 KiB per pack, eight workers and a 120-second background deadline, and exhausted capacity skips automatic work rather than making the turn wait. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:103-134] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:158-163] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/lifecycle/memory_block.rs:10]
6. Retrieval is ranked and hybrid on both shipped engines, and recall is not fetch: recall is a question in and a synthesized answer with citations out, fetch is raw keyword, vector or hybrid search with no synthesis; CortexDB's recall route has no keyword/vector switch, so both wires declare `hybrid` fetch only, and citations are merged rank by rank with the most specific node's first. [SOURCE: specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/README.md:167-186] [SOURCE: specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/docs/specs/memory-v2.md:14-15] [SOURCE: specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/docs/specs/memory-v2.md:304-306]
7. User modelling is explicit: beliefs the engine built are rendered most-confident-first ahead of facts, an engine that cannot consolidate answers `Skipped` while the hosted engine builds on its own schedule, and a channel message records the sender as the observed actor (`user:+1555...`, `user:<email>`, else `<channel>:<sender>`) so a disconnect can forget only that channel's conversations. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/lifecycle/memory_block.rs:41-52] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:194-200] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:213-218]
8. Secrets and privacy: every text a `StoreItem` carries is scrubbed by a decorator built on `host_policy()` before the engine sees it, and the policy is `tinyredact::Policy::corroborated()`; the `memory_*` RPC handlers apply TinyMemory `Confinement` with `Policy::Refuse` (an unset reach becomes the root's subtree, a wider reach is `INVALID_REQUEST`); backfill, import and layout migration each refuse to start without explicit consent and resume after a restart; timing logs record op, engine, elapsed time and outcome but never user content. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/host_policy.rs:5-6] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:45-51] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md:272-312]
9. openhuman-full exists to carry the populated vendor tree: `openhuman-main/vendor/tinymemory` is an empty mount, while `openhuman-full/vendor/tinymemory` holds the crates, docs and specs that define the engine contract this host binds. [SOURCE: specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/README.md:1-23]
10. OpenGhost keeps one whole memory of the user, and the numbers are ours: `LIMITS = { text: 400, records: 60, crowded: 28, chars: 3600 }`, one record per thing, the agent of any chat reads it as an app note and keeps it with its `memory` tool, and the user reads and edits it in Settings -> Memory, can switch it off or empty it. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:5-11] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:90-92]
11. OpenGhost's writer is the agent, unconfirmed: `useMemory` accepts `save`, `update` and `forget`, each write stands in the chat as a small pill so the user sees what was kept, a password-protected chat is refused with `locked`, a switched-off memory is refused with `off`, and a full memory is refused with `full` and told to update or forget instead. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3558-3571] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:303-311]
12. OpenGhost's tidy is the model call our phase refused: once the memory is crowded past 28 records or 3,600 characters, the app asks a model to write the memory anew, shorter, merging records about the same thing and keeping only the later claim where two disagree, and the result replaces the old records only when it is a shorter list of plain records. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:15-18] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:125-154]
13. OpenGhost injects the memory whole as a user-role note on every request, and the note says outright that it comes from the app, not the user; a protected chat's messages leave memory as soon as no reply is being written into them. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:1929-1931] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:1291-1292]

## Ruled Out

- Reading `openhuman-main/vendor/tinymemory` for the engine contract: the mount is empty. The contract was read from `openhuman-full/vendor/tinymemory` instead, which is exactly the pairing the topic names.
- Treating openhuman's turn logging as a "memory write the agent makes": the hook logs both sides of every turn automatically, so the writer is the host on the user's behalf, not the model.

## Dead Ends

- Nothing in this iteration was eliminated outright; openhuman's engine choice (hosted TinyHumans vs a CortexDB key) is a deployment fact rather than a memory-design choice, so it is recorded as context, not as a direction.

## Edge Cases

- Ambiguous input: the node names two repositories as one scope. Selected interpretation: read `openhuman-main` as the host and `openhuman-full` as the same host with its vendored engine populated; both are cited under one comparison row.
- Contradictory evidence: none.
- Missing dependencies: `openhuman-main/vendor/tinymemory` is empty; `openhuman-full` supplied the contract.
- Partial success: none; every planned read succeeded.

## Sources Consulted

- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/host_policy.rs
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/lifecycle/mod.rs
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/lifecycle/memory_block.rs
- specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/README.md
- specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/docs/specs/memory-v2.md
- specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/crates/tinymemory-api/src/consolidate/mod.rs
- specs/system-skilled-bots/context/OpenGhost-main/memory.js
- specs/system-skilled-bots/context/OpenGhost-main/chat.js

## Assessment

- New information ratio: 1.0
- Questions addressed: openhuman-main and openhuman-full memory; OpenGhost-main memory
- Questions answered: What memory do openhuman-main and openhuman-full keep, including memory v2, embeddings and the vendored tinymemory, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?

## Reflection

- What worked and why: the domain README in `crates/openhuman-core/src/memory/` states the whole contract (writer, bounds, recall, deletion, consent, confinement) with file pointers, so one read grounded six findings and the code reads only confirmed the claims that mattered.
- What did not work and why: the empty `openhuman-main/vendor/tinymemory` mount would have silently produced a wrong "no engine source" conclusion had the `openhuman-full` pairing not been checked first.
- What I would do differently: check the vendor mount before planning engine reads, so the full tree is opened on the first pass.

## Recommended Next Focus

Frontier node F-1-004: rakazo-main and buzz-main, including bot memory notes and persona memory entries, with turnstone-main read alongside because its memory is the nearest "notes plus recall" design left in the set.
