# Iteration 2: rakazo-main and buzz-main, with turnstone-main

## Focus

Frontier node F-1-004 (depth 1, scope specs/system-skilled-bots/context/rakazo-main, specs/system-skilled-bots/context/buzz-main): What memory do rakazo-main and buzz-main keep, including bot memory notes and persona memory entries, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?

turnstone-main was read in the same pass because it is the only repo in the set whose memory types are exactly our four (`user`, `general`, `feedback`, `reference`) and whose recall is a ranked index rather than a whole file, so it answers the "ranked recall" alternative our phase refused with the strongest available evidence. The frontier block reported no child slots left for this node, so this iteration proposes no children.

## Actions Taken

- Read `rakazo-main/docs/memory.md` end to end (product-facing memory contract, providers, provenance, spaces).
- Read `buzz-main/crates/buzz-acp/src/engram_fetch.rs`, `buzz-main/crates/buzz-core/src/engram.rs` and `buzz-main/crates/buzz-cli/src/commands/mem.rs` for the NIP-AE engram write, head selection and recall.
- Read the buzz desktop memory viewer (`desktop/src/features/agent-memory/`).
- Read `turnstone-main/docs/memory.md` (types, scopes, immutable index, BM25 pointers, nudges, configuration) and `turnstone-main/turnstone/tools/memory.json`.

## Findings

1. rakazo keeps per-bot notes in a file called `MEMORY.md`: the bot writes notes as it works (preferences, facts about the job, what it tried), one fact per line, rewrites a changed note instead of adding a second, deletes notes that no longer hold, and keeps at most 4 KB by merging or removing notes to make room; the operator can read, edit, download or delete each note in the bot's Memory screen. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:8-19]
2. rakazo also keeps Shared memory: notes every bot in the space reads and keeps up to date, edited under Settings -> Memory on web, desktop and mobile. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:21-27]
3. rakazo's optional memory providers add recall by meaning on top of the notes: Supermemory, Serenity (recall and write, or recall only), Honcho, Hindsight and Mnemoverse, each with an Isolated default scope, a Shared scope and a per-bot Memory scope override. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:29-41] [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:74-80]
4. rakazo's Hindsight path learns from conversations unless the operator turns learning off, using bounded excerpts from recent human messages and replies; saves and submissions share a thirty-second budget, failed cleanup retries up to twelve times, disconnecting stops cleanup but deletes nothing there, and deleting a bot removes that bot's retained conversation sessions while other bots' independently learned copies remain. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:42-58]
5. rakazo separates learning from instruction authority in a version-1 provenance policy: every bot message, old reply, summary and recalled memory is derived data, recall keeps provider attribution but certifies neither authority nor correctness, automatic recall includes only bot-owned and deliberately shared banks, and imported banks require explicit recall. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:82-102]
6. rakazo's memory never crosses spaces: a bot in one space cannot read notes from another. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:112-114]
7. buzz's agent memory is a NIP-AE engram: an encrypted Nostr event of kind `KIND_AGENT_ENGRAM` keyed by a per-agent-to-owner NIP-44 conversation key, with the reserved `core` slug holding the agent's identity, lessons and goals, and other memories under `mem/` slugs. [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-acp/src/engram_fetch.rs:1-16] [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-core/src/engram.rs:19-31]
8. buzz's writer is the agent itself with no confirmation step: `buzz mem set <slug>` writes, `patch` applies a unified diff, `rm` publishes a tombstone, and the owner can only read through the same conversation key (owner-side recovery passes `--agent`). [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/mem.rs:1-17]
9. buzz's recall is one whole-body injection per new session: `build_core_section` fires one synchronous query for the core head and renders it as a `<core-memory>` section; a confirmed absence renders an onboarding nudge telling the agent to set its own core, a tombstone counts as absent, and any transport, parse or decrypt error emits no section at all so a relay outage is never mistaken for an empty memory. [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-acp/src/engram_fetch.rs:20-58] [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-acp/src/engram_fetch.rs:96-112]
10. buzz's bounding is structural: one head per slug selected by the newest `created_at` with the lower event id breaking a tie, a monotonic write clock of `max(now, prior_head + 1)`, a NIP-44 plaintext ceiling of 65,535 bytes, a 255-byte slug limit, and a tombstone instead of a delete. [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-core/src/engram.rs:28-31] [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-core/src/engram.rs:601-625]
11. buzz's desktop viewer is owner-gated and read-only: it builds a tree rooted at `core` from `[[slug]]` references, lists orphan memories and flags dangling references, and warns when the relay returned the maximum number of memories so the list may be incomplete. [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/agent-memory/lib/buildMemoryGraph.ts:1-30] [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/agent-memory/ui/MemorySection.tsx:1-25]
12. turnstone's structured memory uses exactly the four types our phase adopted (`user`, `general`, `feedback`, `reference`), five scopes (`global`, `workstream`, `user`, `coordinator`, `project`), an identity tuple `(name, scope, scope_id)` that upserts on save, and a required 1-512 character description that is the authored retrieval hook. [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:12-39]
13. turnstone's recall is ranked but body-free: the first admitted turn captures an immutable `<memory-index>` of every visible memory's scope, type, name and description (65,536-character soft budget, never truncating), and after each genuine user turn BM25 scores the live metadata and persists up to `relevance_k` (default 5) exact `(scope, name)` pointers as a system turn; the model must call `memory(action='get')` to read a body, and only that get updates `last_accessed` and `access_count`. [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:98-141] [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:166-182]
14. turnstone's writers are both: the model through the `memory` tool (`save`, `get`, `search`, `delete`, `list`) and the operator through the REST memory API and the console admin API, with metacognition nudges prompting a save after a correction, at task wrap-up, or when a person rejects a tool call. [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:155-164] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/tools/memory.json:1-2]
15. turnstone's privacy is scope isolation enforced by session kind, not by secrecy of an id: a coordinator session never sees global, workstream or user memories, interactive sessions and their children are rejected from the coordinator scope, the REST API does not accept `coordinator` at all, and deletion is irreversible. [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:61-96]

## Ruled Out

- Reading buzz's persona packs as its memory: `PERSONA_PACK_SPEC.md` contains no memory contract; buzz's memory is the NIP-AE engram, and the persona pack only names the agent's identity.
- Treating rakazo's provider list as one design: the five providers differ on forget-by-id, shared banks, and whether summaries stay in Rakazo, so they are recorded as options rather than as one recall model.

## Dead Ends

- Searching buzz for a memory crate or a memory docs page: there is none; the engram primitives in `buzz-core` plus the `buzz mem` CLI and the `buzz-acp` injection are the whole memory surface.

## Edge Cases

- Ambiguous input: the node names rakazo and buzz but the question mentions "persona memory entries", which exists in neither as a separate store. Selected interpretation: buzz's `core` engram is the persona-level memory, and it is reported as such.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none; every planned read succeeded.

## Sources Consulted

- specs/system-skilled-bots/context/rakazo-main/docs/memory.md
- specs/system-skilled-bots/context/buzz-main/crates/buzz-acp/src/engram_fetch.rs
- specs/system-skilled-bots/context/buzz-main/crates/buzz-core/src/engram.rs
- specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/mem.rs
- specs/system-skilled-bots/context/buzz-main/desktop/src/features/agent-memory/lib/buildMemoryGraph.ts
- specs/system-skilled-bots/context/buzz-main/desktop/src/features/agent-memory/ui/MemorySection.tsx
- specs/system-skilled-bots/context/turnstone-main/docs/memory.md
- specs/system-skilled-bots/context/turnstone-main/turnstone/tools/memory.json

## Assessment

- New information ratio: 1.0
- Questions addressed: rakazo-main and buzz-main memory; turnstone-main memory
- Questions answered: What memory do rakazo-main and buzz-main keep, including bot memory notes and persona memory entries, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?

## Reflection

- What worked and why: each repo names its own memory contract in one place (rakazo `docs/memory.md`, buzz `engram_fetch.rs`'s module doc, turnstone `docs/memory.md`), so reading the contract first and the code second produced citable claims without a broad search.
- What did not work and why: searching buzz for a "memory" crate returned nothing because buzz names the concept "engram"; the naming difference, not the design, hid the surface.
- What I would do differently: search for the domain's own vocabulary (engram, notes, index) before searching for the word "memory".

## Recommended Next Focus

Frontier node F-1-006: OpenMausBot-main and tinychannels-main, with OpenBot-main and hermes-muse-main read alongside so the comparison table's remaining rows and the three refused alternatives each rest on at least one repo citation.
