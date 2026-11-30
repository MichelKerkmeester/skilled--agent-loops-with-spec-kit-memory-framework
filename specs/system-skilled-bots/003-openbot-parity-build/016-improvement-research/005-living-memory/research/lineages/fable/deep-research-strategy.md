---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Research how skilled bots could gain living memory, and compare every repo in specs/system-skilled-bots/context with what the memory phase built. The repos are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main read together with openhuman-full, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. For each repo find what memory it keeps, who writes it (the agent itself, the operator, or both with a confirmation step), how it is bounded and tidied (consolidation, summarising, forgetting), how it is recalled (whole-file injection, search over past sessions or runs, ranked recall or embeddings), what user modelling it does, and how it guards secrets and privacy. A repo that keeps no memory says so with the evidence that shows it. Our side is the memory phase at specs/system-skilled-bots/003-openbot-parity-build/005-memory and its design folder, and the product code it built: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts, buildBotPrompt and the REMEMBER marker parse in .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts, the proposal write in .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, the confirm and reject settle in .skilled/skills/system-skilled-bots/runtime/lib/answer.ts and .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts, and the remember verb in .skilled/bin/bots.cjs. Today a bot reads two bounded files, the shared file and its own, each at most 60 entries and 3,600 bytes, injected whole into its prompt inside a labelled untrusted block. The operator adds and forgets facts with bots remember, and a bot proposes at most one fact per clean run with a [REMEMBER] line that becomes a memory-proposal item the operator confirms or rejects with bots answer. The remember write forms are refused inside a bot child run, so a bot never writes its own memory unconfirmed. The memory phase left out three things on purpose, and its spec.md lines 100, 101 and 103 give the reasons: the tidy rewrite, because it needs a model call inside a verb; a memory service, embeddings or ranked recall, because a small team reads two files; and a per-person file, because the state root is already per OS user. Any row that brings one of these back must answer that reason. The planned build children are under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build, so name the one a row extends or say it needs a new child. Then recommend what living memory should mean for skilled bots. Cite every repo claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and every product claim as [SOURCE: path:line] with a path under .skilled. Change no product file. Do not reopen the frozen decisions D1 to D6: D4 keeps the state root owner-only and D6 keeps out the desktop app, the research skip list and a browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. A bot's own memory write must never become a way around operator confirmation unless the row names an explicit new decision row for it. In research.md give a section Repo Comparison with one table whose header row is exactly | Repo | Memory kept | Writer | Bounding and tidying | Recall | User modelling | Secrets and privacy | and one row per repo named above, openhuman-main and openhuman-full sharing one row. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids LM-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Repo: then the source repo and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under specs/system-skilled-bots/context for the repo pattern and at least one SOURCE citation of a file and line under .skilled for our current behaviour. Every Plan seed cell starts with 018: followed by exactly new child or extends and a three-digit 018 child number, and a full stop, then Frozen: followed by none or the D number it touches and a full stop, then Confirmation: followed by kept or needs decision row and a full stop, then the phase scope, the files it touches and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] What memory do OpenBot-main and OpenGhost-main keep, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, measured against the two bounded files the memory phase built from them?
- [x] What memory do turnstone-main and hermes-muse-main keep, including structured memory, the recall tool and relevance ranking, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets?
- [x] What should living memory mean for skilled bots within the frozen decisions D1 to D6 and the child-write bar: what do the memory phase and its product code do today, which of its three deliberate exclusions could come back and on what answer to its stated reason, and which 018 build child would each change extend?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Changing any product file under .skilled; this run reports findings only.
- Reopening the frozen decisions D1 to D6 (D4 keeps the state root owner-only; D6 keeps out the desktop app, the research skip list and a browser computer per bot).
- Any recommendation that lets a bot start, queue, schedule or answer another bot.
- Any bot memory write that bypasses operator confirmation without an explicit new decision row.
- Frontier nodes dealt to other lineages (buzz, openhuman, OpenMausBot, rakazo, tinychannels are covered here only as far as the Repo Comparison table needs).

---

## 5. STOP CONDITIONS
- Stop at config.maxIterations (3); stopPolicy is max-iterations, so earlier convergence is telemetry only.
- Stop on three trailing failed iterations (stop reason error).
- Stop at maxDurationMinutes (120).

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- What memory do OpenBot-main and OpenGhost-main keep, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets, measured against the two bounded files the memory phase built from them?
- What memory do turnstone-main and hermes-muse-main keep, including structured memory, the recall tool and relevance ranking, who writes it, how is it bounded, tidied and recalled, what user modelling do they do and how do they guard secrets?
- What should living memory mean for skilled bots within the frozen decisions D1 to D6 and the child-write bar: what do the memory phase and its product code do today, which of its three deliberate exclusions could come back and on what answer to its stated reason, and which 018 build child would each change extend?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the one memory module in OpenGhost end to end, then following its three call sites, gave the whole lifecycle in four reads because the repo keeps memory in one file. (iteration 1)
- each repo with memory has one doc or one module header that states its bounds and writers, so reading that first and then one enforcing function gave cited answers in two reads a repo. (iteration 2)
- reading each exclusion's reason as a sentence with a subject (a verb, two files, a file per person) showed what the reason covers and what it leaves open, which is what decides whether a row answers it. (iteration 3)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- looking for OpenBot's recall code, because the snapshot ships the contract and clients without the server. (iteration 1)
- file-name search in OpenBot and tinychannels style repos, where the feature is a contract or a hook and not an implementation. (iteration 2)
- expecting the 018 map to hold a memory child; the improvement children were cut from other research, so living memory has no home there yet. (iteration 3)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A hermes-muse memory store of its own: the design puts long-term memory out of scope and delegates to the host's native memory. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A hermes-muse memory store of its own: the design puts long-term memory out of scope and delegates to the host's native memory.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A hermes-muse memory store of its own: the design puts long-term memory out of scope and delegates to the host's native memory.

### A memory pane in the terminal screen as a living-memory row: it is display of what `--list` prints, and no repo pattern beyond a settings page supports ranking it here. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A memory pane in the terminal screen as a living-memory row: it is display of what `--list` prints, and no repo pattern beyond a settings page supports ranking it here.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A memory pane in the terminal screen as a living-memory row: it is display of what `--list` prints, and no repo pattern beyond a settings page supports ranking it here.

### A tinychannels memory implementation: only an optional host hook exists. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A tinychannels memory implementation: only an optional host hook exists.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A tinychannels memory implementation: only an optional host hook exists.

### A turnstone embedding or vector recall path for memory: the relevance module is BM25 over metadata only. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A turnstone embedding or vector recall path for memory: the relevance module is BM25 over metadata only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A turnstone embedding or vector recall path for memory: the relevance module is BM25 over metadata only.

### Looking for a secret scan on turnstone memory bodies in its memory doc (none described). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Looking for a secret scan on turnstone memory bodies in its memory doc (none described).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a secret scan on turnstone memory bodies in its memory doc (none described).

### Looking for an existing 018 child that owns memory behaviour beyond provenance (none exists). -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Looking for an existing 018 child that owns memory behaviour beyond provenance (none exists).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing 018 child that owns memory behaviour beyond provenance (none exists).

### Looking for embeddings in OpenGhost: the memory module is a 60-record list with whole injection and holds none. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Looking for embeddings in OpenGhost: the memory module is a 60-record list with whole injection and holds none.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for embeddings in OpenGhost: the memory module is a 60-record list with whole injection and holds none.

### OpenBot server-side memory code in this snapshot (not present). -- BLOCKED (iteration 1, 1 attempts)
- What was tried: OpenBot server-side memory code in this snapshot (not present).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: OpenBot server-side memory code in this snapshot (not present).

### Reading OpenBot's server memory implementation: the snapshot holds the API contract, the web and mobile clients and the docs, and no server source for memory, so recall ranking and any server-side consolidation can be cited only from the docs. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading OpenBot's server memory implementation: the snapshot holds the API contract, the web and mobile clients and the docs, and no server source for memory, so recall ranking and any server-side consolidation can be cited only from the docs.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading OpenBot's server memory implementation: the snapshot holds the API contract, the web and mobile clients and the docs, and no server source for memory, so recall ranking and any server-side consolidation can be cited only from the docs.

### Recommending a per-person file: D4 and the phase's reason both hold. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Recommending a per-person file: D4 and the phase's reason both hold.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending a per-person file: D4 and the phase's reason both hold.

### Recommending an unconfirmed bot write of any kind: no finding supports it and the topic bars it without a new decision row. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Recommending an unconfirmed bot write of any kind: no finding supports it and the topic bars it without a new decision row.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending an unconfirmed bot write of any kind: no finding supports it and the topic bars it without a new decision row.

### Recommending embeddings or a memory service over the two files: the phase's reason still holds. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Recommending embeddings or a memory service over the two files: the phase's reason still holds.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending embeddings or a memory service over the two files: the phase's reason still holds.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Looking for embeddings in OpenGhost: the memory module is a 60-record list with whole injection and holds none. (iteration 1)
- OpenBot server-side memory code in this snapshot (not present). (iteration 1)
- Reading OpenBot's server memory implementation: the snapshot holds the API contract, the web and mobile clients and the docs, and no server source for memory, so recall ranking and any server-side consolidation can be cited only from the docs. (iteration 1)
- A hermes-muse memory store of its own: the design puts long-term memory out of scope and delegates to the host's native memory. (iteration 2)
- A tinychannels memory implementation: only an optional host hook exists. (iteration 2)
- A turnstone embedding or vector recall path for memory: the relevance module is BM25 over metadata only. (iteration 2)
- Looking for a secret scan on turnstone memory bodies in its memory doc (none described). (iteration 2)
- A memory pane in the terminal screen as a living-memory row: it is display of what `--list` prints, and no repo pattern beyond a settings page supports ranking it here. (iteration 3)
- Looking for an existing 018 child that owns memory behaviour beyond provenance (none exists). (iteration 3)
- Recommending a per-person file: D4 and the phase's reason both hold. (iteration 3)
- Recommending an unconfirmed bot write of any kind: no finding supports it and the topic bars it without a new decision row. (iteration 3)
- Recommending embeddings or a memory service over the two files: the phase's reason still holds. (iteration 3)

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
None. resource-map.md not present; skipping coverage gate.

Fan-out lineage `fable`, frontier share F-1-001, F-1-003, F-1-005.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 3
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-11-30T05:42:19.062Z
