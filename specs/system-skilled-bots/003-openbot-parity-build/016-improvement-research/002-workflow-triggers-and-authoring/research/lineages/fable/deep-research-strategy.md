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
Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas. First, external event triggers: webhook intake, polling and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window. Second, how an event becomes a queued run. Third, a create-workflow command or an extension of /bots:author, with guided prompts and templates. Fourth, workflow templates and a recipe gallery. Fifth, multi-bot composition that never lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. Sixth, how the system-skilled-bots hub, its modes and the skill advisor should route make-a-workflow requests. Seventh, what /doctor:bots should check for workflows. Read three kinds of source. First, the runtime: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib, the BOT.md template at .skilled/skills/system-skilled-bots/assets/bot-template.txt and the hub registry at .skilled/skills/system-skilled-bots/mode-registry.json. Second, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main. Third, the web for comparable tools: n8n, Zapier, GitHub Actions, Temporal, agent schedulers and the ClickUp webhook docs. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids WF-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] How do the ClickUp, GitHub and Linear webhook models deliver events, and how do they sign payloads, deduplicate deliveries and bound the replay window, so that a ClickUp task moving to a code review status can start a skilled bots run safely?
- [x] What workflow templates and recipe galleries do n8n, Zapier and GitHub Actions ship, how are they discovered, parameterised and versioned, and what would a skilled bots recipe gallery hold for its first release?
- [x] How do Temporal, GitHub Actions and agent schedulers compose several steps or agents into one workflow, and how can skilled bots compose several bots into one loop while the child-write bar stays, so that the user or the runtime sequences the steps and a bot never starts, queues, schedules or answers another bot?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Reopening the frozen decisions D1 to D6: no desktop app, no research skip list, no browser computer per bot.
- Any design in which a bot starts, queues, schedules or answers another bot; the child-write bar stays.
- Changing any product file; this run only reads the runtime, the OpenBot source and the web.
- Topic questions dealt to the sibling lineage (frontier nodes outside F-1-002, F-1-004, F-1-006).

---

## 5. STOP CONDITIONS
- The iteration cap of 5 is reached (stopPolicy max-iterations; convergence before that is telemetry only).
- Three trailing failed iterations.
- The 120 minute duration budget is spent.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- How do the ClickUp, GitHub and Linear webhook models deliver events, and how do they sign payloads, deduplicate deliveries and bound the replay window, so that a ClickUp task moving to a code review status can start a skilled bots run safely?
- What workflow templates and recipe galleries do n8n, Zapier and GitHub Actions ship, how are they discovered, parameterised and versioned, and what would a skilled bots recipe gallery hold for its first release?
- How do Temporal, GitHub Actions and agent schedulers compose several steps or agents into one workflow, and how can skilled bots compose several bots into one loop while the child-write bar stays, so that the user or the runtime sequences the steps and a bot never starts, queues, schedules or answers another bot?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the request queue before the provider docs showed that dedup and queueing already exist, so the web reading could aim at the one thing each provider adds, its event id and replay bound. (iteration 1)
- reading each product's template metadata format first made the comparison concrete, because all three reduce to "structure, defaults, required parameters, no credentials". (iteration 2)
- looking for each product's recursion guard, not only its composition feature, produced the strongest evidence, because GitHub's `GITHUB_TOKEN` rule is the child-write bar under another name. (iteration 3)
- reading the code for the one claim marked unverified changed a recommendation, because the polling recipe looked free until the precheck environment was read. (iteration 4)
- testing each earlier design against the code that would have to accept it turned two inferences into bounded facts, the prompt cap and the checker's scan path. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- looking for OpenBot's intake code failed because the server package is not part of the context tree. (iteration 1)
- the GitHub trigger events page added little for galleries; it belongs to the composition question. (iteration 2)
- the Temporal child-workflow page extracted poorly from HTML, so less of it could be quoted than planned. (iteration 3)
- the ClickUp reference pages are rendered by script, so the HTML gave little; the Markdown form of the same URL gave the parameter list. (iteration 4)
- nothing failed outright; the several-starts question needs the installer read, which did not fit this iteration's budget. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### "Agent schedulers" as a web source: no single product doc was fetched for it this iteration; OpenBot's handoff design in the context tree stood in as the agent-scheduler comparison. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: "Agent schedulers" as a web source: no single product doc was fetched for it this iteration; OpenBot's handoff design in the context tree stood in as the agent-scheduler comparison.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: "Agent schedulers" as a web source: no single product doc was fetched for it this iteration; OpenBot's handoff design in the context tree stood in as the agent-scheduler comparison.

### A chain file a bot can edit without re-approval: it would let a bot pick its successor. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A chain file a bot can edit without re-approval: it would let a bot pick its successor.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A chain file a bot can edit without re-approval: it would let a bot pick its successor.

### A hosted recipe library with a search API, as n8n's `N8N_TEMPLATES_HOST`: a file-defined product with six recipes needs a folder listing, not a service. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A hosted recipe library with a search API, as n8n's `N8N_TEMPLATES_HOST`: a file-defined product with six recipes needs a folder listing, not a service.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A hosted recipe library with a search API, as n8n's `N8N_TEMPLATES_HOST`: a file-defined product with six recipes needs a folder listing, not a service.

### A pinned-reference recipe model (a BOT.md that points at a recipe ref): an unattended run only runs an approved definition hash, so a reference that moves would break approval, and the parser has no include mechanism. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A pinned-reference recipe model (a BOT.md that points at a recipe ref): an unattended run only runs an approved definition hash, so a reference that moves would break approval, and the parser has no include mechanism.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A pinned-reference recipe model (a BOT.md that points at a recipe ref): an unattended run only runs an approved definition hash, so a reference that moves would break approval, and the parser has no include mechanism.

### A poller bot that enqueues the reviewer bot: the child-write bar refuses `enqueue` inside a bot run. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A poller bot that enqueues the reviewer bot: the child-write bar refuses `enqueue` inside a bot run.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A poller bot that enqueues the reviewer bot: the child-write bar refuses `enqueue` inside a bot run.

### A precheck that calls ClickUp with a vault secret: the precheck environment holds no secret. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A precheck that calls ClickUp with a vault secret: the precheck environment holds no secret.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A precheck that calls ClickUp with a vault secret: the precheck environment holds no secret.

### A replay window by timestamp as the only replay defence: ClickUp and GitHub put no signed timestamp in the delivery, so only Linear supports it. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A replay window by timestamp as the only replay defence: ClickUp and GitHub put no signed timestamp in the delivery, so only Linear supports it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A replay window by timestamp as the only replay defence: ClickUp and GitHub put no signed timestamp in the delivery, so only Linear supports it.

### Bot-to-bot messaging with depth caps, as OpenBot's `message_bot`: it is the thing the child-write bar forbids, and OpenBot's own doc names its cost. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Bot-to-bot messaging with depth caps, as OpenBot's `message_bot`: it is the thing the child-write bar forbids, and OpenBot's own doc names its cost.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Bot-to-bot messaging with depth caps, as OpenBot's `message_bot`: it is the thing the child-write bar forbids, and OpenBot's own doc names its cost.

### Carrying a prior step's full answer in the request prompt: the 32,000 character composed-prompt cap and the secret scan make a reference the safe hand-off. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Carrying a prior step's full answer in the request prompt: the 32,000 character composed-prompt cap and the secret scan make a reference the safe hand-off.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Carrying a prior step's full answer in the request prompt: the 32,000 character composed-prompt cap and the secret scan make a reference the safe hand-off.

### Chaining through a bot's commit and the post-commit hook: the hook's `enqueue` is refused inside a run. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Chaining through a bot's commit and the post-commit hook: the hook's `enqueue` is refused inside a run.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Chaining through a bot's commit and the post-commit hook: the hook's `enqueue` is refused inside a run.

### Checking recipes with `/doctor:bots` as it is: it scans only the repository's `bots/` folder. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Checking recipes with `/doctor:bots` as it is: it scans only the repository's `bots/` folder.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Checking recipes with `/doctor:bots` as it is: it scans only the repository's `bots/` folder.

### None promoted. The OpenBot server source for trigger intake (`server/src/responsibilities`) is named by a comment but is not in the checked-in tree, so the signature and dedup code of OpenBot itself could not be read. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22] -- BLOCKED (iteration 1, 1 attempts)
- What was tried: None promoted. The OpenBot server source for trigger intake (`server/src/responsibilities`) is named by a comment but is not in the checked-in tree, so the signature and dedup code of OpenBot itself could not be read. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None promoted. The OpenBot server source for trigger intake (`server/src/responsibilities`) is named by a comment but is not in the checked-in tree, so the signature and dedup code of OpenBot itself could not be read. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22]

### None. -- BLOCKED (iteration 5, 2 attempts)
- What was tried: None.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None.

### Source IP allowlisting for ClickUp deliveries: ClickUp has no dedicated webhook address. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Source IP allowlisting for ClickUp deliveries: ClickUp has no dedicated webhook address.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Source IP allowlisting for ClickUp deliveries: ClickUp has no dedicated webhook address.

### The zero-code polling recipe as first described in iteration 2. It stays possible only with a token outside the vault or with the query inside the bot's run. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The zero-code polling recipe as first described in iteration 2. It stays possible only with a token outside the vault or with the query inside the bot's run.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The zero-code polling recipe as first described in iteration 2. It stays possible only with a token outside the vault or with the query inside the bot's run.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A poller bot that enqueues the reviewer bot: the child-write bar refuses `enqueue` inside a bot run. (iteration 1)
- A replay window by timestamp as the only replay defence: ClickUp and GitHub put no signed timestamp in the delivery, so only Linear supports it. (iteration 1)
- None promoted. The OpenBot server source for trigger intake (`server/src/responsibilities`) is named by a comment but is not in the checked-in tree, so the signature and dedup code of OpenBot itself could not be read. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22] (iteration 1)
- A hosted recipe library with a search API, as n8n's `N8N_TEMPLATES_HOST`: a file-defined product with six recipes needs a folder listing, not a service. (iteration 2)
- A pinned-reference recipe model (a BOT.md that points at a recipe ref): an unattended run only runs an approved definition hash, so a reference that moves would break approval, and the parser has no include mechanism. (iteration 2)
- None. (iteration 2)
- "Agent schedulers" as a web source: no single product doc was fetched for it this iteration; OpenBot's handoff design in the context tree stood in as the agent-scheduler comparison. (iteration 3)
- A chain file a bot can edit without re-approval: it would let a bot pick its successor. (iteration 3)
- Bot-to-bot messaging with depth caps, as OpenBot's `message_bot`: it is the thing the child-write bar forbids, and OpenBot's own doc names its cost. (iteration 3)
- Chaining through a bot's commit and the post-commit hook: the hook's `enqueue` is refused inside a run. (iteration 3)
- A precheck that calls ClickUp with a vault secret: the precheck environment holds no secret. (iteration 4)
- Source IP allowlisting for ClickUp deliveries: ClickUp has no dedicated webhook address. (iteration 4)
- The zero-code polling recipe as first described in iteration 2. It stays possible only with a token outside the vault or with the query inside the bot's run. (iteration 4)
- Carrying a prior step's full answer in the request prompt: the 32,000 character composed-prompt cap and the secret scan make a reference the safe hand-off. (iteration 5)
- Checking recipes with `/doctor:bots` as it is: it scans only the repository's `bots/` folder. (iteration 5)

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

Fan-out lineage `fable`, frontier share F-1-002, F-1-004, F-1-006. Source pointers: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib`, `.skilled/skills/system-skilled-bots/assets/bot-template.txt`, `.skilled/skills/system-skilled-bots/mode-registry.json`, `specs/system-skilled-bots/context/OpenBot-main`.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 5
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
- Started: 2026-11-29T16:23:22.383Z
