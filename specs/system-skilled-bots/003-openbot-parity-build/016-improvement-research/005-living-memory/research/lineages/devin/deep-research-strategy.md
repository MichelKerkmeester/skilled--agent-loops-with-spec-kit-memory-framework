---
title: Deep Research Strategy
description: Runtime strategy file for this deep-research lineage; tracks research progress, focus decisions, and outcomes across iterations.
importance_tier: normal
contextType: planning
---

# Deep Research Strategy

## 1. OVERVIEW

Serves as the persistent brain for this lineage. The reducer rewrites the machine-owned sections after every iteration; the analyst-owned sections stay as written at initialization.

---

## 2. TOPIC

Research how skilled bots could gain living memory, comparing every repo under `specs/system-skilled-bots/context` with what the memory phase built in `.skilled/skills/system-skilled-bots`, then recommending what living memory should mean for skilled bots. This lineage's frontier share is F-1-002 (openhuman-main + openhuman-full), F-1-004 (rakazo-main + buzz-main) and F-1-006 (OpenMausBot-main + tinychannels-main); the remaining repos named by the topic (hermes-muse-main, OpenBot-main, OpenGhost-main, turnstone-main) are covered inside those same iterations because the comparison table requires one row per repo.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] What memory do openhuman-main and openhuman-full keep, including memory v2, embeddings and the vendored tinymemory, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?
- [x] What memory do rakazo-main and buzz-main keep, including bot memory notes and persona memory entries, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?
- [x] What memory do OpenMausBot-main and tinychannels-main keep, including team memory, the memory doc and soul changes, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, and if tinychannels-main keeps no memory what shows that?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- Reopening the frozen decisions D1 to D6; D4 keeps the state root owner-only and D6 keeps out the desktop app, the research skip list and a browser computer per bot.
- Letting a bot start, queue, schedule or answer another bot.
- Letting a bot's own memory write become a way around operator confirmation unless a row names an explicit new decision row for it.
- Changing any product file.

---

## 5. STOP CONDITIONS

- The run cap of 3 iterations is reached (stop policy max-iterations).
- All three frontier nodes in this lineage's share are answered and the comparison table plus the recommendation table are complete.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- What memory do openhuman-main and openhuman-full keep, including memory v2, embeddings and the vendored tinymemory, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?
- What memory do rakazo-main and buzz-main keep, including bot memory notes and persona memory entries, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets and privacy?
- What memory do OpenMausBot-main and tinychannels-main keep, including team memory, the memory doc and soul changes, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, and if tinychannels-main keeps no memory what shows that?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- the domain README in `crates/openhuman-core/src/memory/` states the whole contract (writer, bounds, recall, deletion, consent, confinement) with file pointers, so one read grounded six findings and the code reads only confirmed the claims that mattered. (iteration 1)
- each repo names its own memory contract in one place (rakazo `docs/memory.md`, buzz `engram_fetch.rs`'s module doc, turnstone `docs/memory.md`), so reading the contract first and the code second produced citable claims without a broad search. (iteration 2)
- OpenMausBot documents its whole memory contract in one file with the exact constants and the overflow rule, so the strongest "bounded and tidied" evidence in the set came from a single read; tinychannels needed a negative proof, which the storage inventory supplied. (iteration 3)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the empty `openhuman-main/vendor/tinymemory` mount would have silently produced a wrong "no engine source" conclusion had the `openhuman-full` pairing not been checked first. (iteration 1)
- searching buzz for a "memory" crate returned nothing because buzz names the concept "engram"; the naming difference, not the design, hid the surface. (iteration 2)
- trusting the strategy's Next Focus after the iteration-2 reduce would have skipped a node, because the depth-band budget closed it for spend rather than for evidence. (iteration 3)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### Nothing in this iteration was eliminated outright; openhuman's engine choice (hosted TinyHumans vs a CortexDB key) is a deployment fact rather than a memory-design choice, so it is recorded as context, not as a direction. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Nothing in this iteration was eliminated outright; openhuman's engine choice (hosted TinyHumans vs a CortexDB key) is a deployment fact rather than a memory-design choice, so it is recorded as context, not as a direction.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Nothing in this iteration was eliminated outright; openhuman's engine choice (hosted TinyHumans vs a CortexDB key) is a deployment fact rather than a memory-design choice, so it is recorded as context, not as a direction.

### Reading `openhuman-main/vendor/tinymemory` for the engine contract: the mount is empty. The contract was read from `openhuman-full/vendor/tinymemory` instead, which is exactly the pairing the topic names. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading `openhuman-main/vendor/tinymemory` for the engine contract: the mount is empty. The contract was read from `openhuman-full/vendor/tinymemory` instead, which is exactly the pairing the topic names.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `openhuman-main/vendor/tinymemory` for the engine contract: the mount is empty. The contract was read from `openhuman-full/vendor/tinymemory` instead, which is exactly the pairing the topic names.

### Reading buzz's persona packs as its memory: `PERSONA_PACK_SPEC.md` contains no memory contract; buzz's memory is the NIP-AE engram, and the persona pack only names the agent's identity. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reading buzz's persona packs as its memory: `PERSONA_PACK_SPEC.md` contains no memory contract; buzz's memory is the NIP-AE engram, and the persona pack only names the agent's identity.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading buzz's persona packs as its memory: `PERSONA_PACK_SPEC.md` contains no memory contract; buzz's memory is the NIP-AE engram, and the persona pack only names the agent's identity.

### Reading tinychannels as a memory implementation because it carries `MemoryActivity` and `clear_memory`: both are host-side memory signals crossing the channel boundary, and the crate declares no memory store. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading tinychannels as a memory implementation because it carries `MemoryActivity` and `clear_memory`: both are host-side memory signals crossing the channel boundary, and the crate declares no memory store.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading tinychannels as a memory implementation because it carries `MemoryActivity` and `clear_memory`: both are host-side memory signals crossing the channel boundary, and the crate declares no memory store.

### Searching buzz for a memory crate or a memory docs page: there is none; the engram primitives in `buzz-core` plus the `buzz mem` CLI and the `buzz-acp` injection are the whole memory surface. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Searching buzz for a memory crate or a memory docs page: there is none; the engram primitives in `buzz-core` plus the `buzz mem` CLI and the `buzz-acp` injection are the whole memory surface.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching buzz for a memory crate or a memory docs page: there is none; the engram primitives in `buzz-core` plus the `buzz mem` CLI and the `buzz-acp` injection are the whole memory surface.

### Searching OpenMausBot for a per-conversation memory store: conversation notes are files under `memory/threads/` with a deliberately narrow lifecycle (no index, no journal, no archive, no upkeep), so they are a bounded variant of the same file store rather than a separate design. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Searching OpenMausBot for a per-conversation memory store: conversation notes are files under `memory/threads/` with a deliberately narrow lifecycle (no index, no journal, no archive, no upkeep), so they are a bounded variant of the same file store rather than a separate design.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching OpenMausBot for a per-conversation memory store: conversation notes are files under `memory/threads/` with a deliberately narrow lifecycle (no index, no journal, no archive, no upkeep), so they are a bounded variant of the same file store rather than a separate design.

### Treating openhuman's turn logging as a "memory write the agent makes": the hook logs both sides of every turn automatically, so the writer is the host on the user's behalf, not the model. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating openhuman's turn logging as a "memory write the agent makes": the hook logs both sides of every turn automatically, so the writer is the host on the user's behalf, not the model.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating openhuman's turn logging as a "memory write the agent makes": the hook logs both sides of every turn automatically, so the writer is the host on the user's behalf, not the model.

### Treating OpenMausBot's `SOUL.md` as memory: the docs keep it as standing instructions with its own 24,000-byte cap and its own change report. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Treating OpenMausBot's `SOUL.md` as memory: the docs keep it as standing instructions with its own 24,000-byte cap and its own change report.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating OpenMausBot's `SOUL.md` as memory: the docs keep it as standing instructions with its own 24,000-byte cap and its own change report.

### Treating rakazo's provider list as one design: the five providers differ on forget-by-id, shared banks, and whether summaries stay in Rakazo, so they are recorded as options rather than as one recall model. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating rakazo's provider list as one design: the five providers differ on forget-by-id, shared banks, and whether summaries stay in Rakazo, so they are recorded as options rather than as one recall model.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating rakazo's provider list as one design: the five providers differ on forget-by-id, shared banks, and whether summaries stay in Rakazo, so they are recorded as options rather than as one recall model.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Nothing in this iteration was eliminated outright; openhuman's engine choice (hosted TinyHumans vs a CortexDB key) is a deployment fact rather than a memory-design choice, so it is recorded as context, not as a direction. (iteration 1)
- Reading `openhuman-main/vendor/tinymemory` for the engine contract: the mount is empty. The contract was read from `openhuman-full/vendor/tinymemory` instead, which is exactly the pairing the topic names. (iteration 1)
- Treating openhuman's turn logging as a "memory write the agent makes": the hook logs both sides of every turn automatically, so the writer is the host on the user's behalf, not the model. (iteration 1)
- Reading buzz's persona packs as its memory: `PERSONA_PACK_SPEC.md` contains no memory contract; buzz's memory is the NIP-AE engram, and the persona pack only names the agent's identity. (iteration 2)
- Searching buzz for a memory crate or a memory docs page: there is none; the engram primitives in `buzz-core` plus the `buzz mem` CLI and the `buzz-acp` injection are the whole memory surface. (iteration 2)
- Treating rakazo's provider list as one design: the five providers differ on forget-by-id, shared banks, and whether summaries stay in Rakazo, so they are recorded as options rather than as one recall model. (iteration 2)
- Reading tinychannels as a memory implementation because it carries `MemoryActivity` and `clear_memory`: both are host-side memory signals crossing the channel boundary, and the crate declares no memory store. (iteration 3)
- Searching OpenMausBot for a per-conversation memory store: conversation notes are files under `memory/threads/` with a deliberately narrow lifecycle (no index, no journal, no archive, no upkeep), so they are a bounded variant of the same file store rather than a separate design. (iteration 3)
- Treating OpenMausBot's `SOUL.md` as memory: the docs keep it as standing instructions with its own 24,000-byte cap and its own change report. (iteration 3)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT

- Our side: the memory phase at `specs/system-skilled-bots/003-openbot-parity-build/005-memory` and its `design/` folder; the product code is `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts`, `dispatch.ts`, `runner.ts`, `answer.ts`, `needs-you.ts` and `.skilled/bin/bots.cjs`.
- Two bounded files today: shared and per-bot, each at most 60 entries and 3,600 bytes, injected whole inside a labelled untrusted block.
- Three deliberate omissions with their reasons at `spec.md` lines 100, 101 and 103.
- Planned build children live under `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build`.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 3
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue`
- Deferred lifecycle branch: `fork`
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A
- Question injection surface: `inbox.jsonl`
- Canonical pause sentinel: `.deep-research-pause`
- Current generation: 1
- Started: 2026-11-30T05:42:18.172Z
