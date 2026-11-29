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
Find further app UI, UX and general skilled-bots logic improvement opportunities after the OpenBot parity build, covering the bots-tui terminal screen, the bots CLI surface, the runtime's bot logic, routines, approvals, memory, skills, conversations and messaging channels. Read three sources. First, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main, for gaps still open after the build. Second, web search on comparable bot, agent-scheduler and terminal UI tools. Third, the run results in specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch and the review findings in specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review, for friction the operator met. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids IO-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] How do comparable terminal UI tools and agent consoles (lazygit, k9s, gitui, btop, Textual and Ratatui apps, agent TUIs) handle navigation, discoverability, live status and inline approval, and which of those patterns would most improve the bots-tui terminal screen after the parity build?
- [x] How do OpenBot routines and comparable agent schedulers and job runners handle schedule authoring, run history, retries, pause and resume and missed-run catch-up, and what routine logic improvements does skilled bots still lack?
- [x] How do OpenBot conversations and comparable chat bot frameworks for Slack, Telegram and WhatsApp handle threading, delivery receipts, rate limits, linking and offline replies, and which conversation and messaging channel improvements matter most for skilled bots?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No reopening of the frozen decisions D1 to D6: no desktop app, no research skip list, no browser computer per bot.
- No recommendation that lets a bot start, queue, schedule or answer another bot.
- No product file changes; research and recommendations only.
- No work on frontier nodes dealt to other lineages (this lineage owns F-1-001, F-1-003, F-1-005).

---

## 5. STOP CONDITIONS
- Stop policy is max-iterations: the lineage runs all 5 iterations; convergence before the cap is telemetry only.
- Three trailing failed iterations stop the loop with stop reason error.
- maxDurationMinutes (120) reached.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- How do comparable terminal UI tools and agent consoles (lazygit, k9s, gitui, btop, Textual and Ratatui apps, agent TUIs) handle navigation, discoverability, live status and inline approval, and which of those patterns would most improve the bots-tui terminal screen after the parity build?
- How do OpenBot routines and comparable agent schedulers and job runners handle schedule authoring, run history, retries, pause and resume and missed-run catch-up, and what routine logic improvements does skilled bots still lack?
- How do OpenBot conversations and comparable chat bot frameworks for Slack, Telegram and WhatsApp handle threading, delivery receipts, rate limits, linking and offline replies, and which conversation and messaging channel improvements matter most for skilled bots?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the key table first. `keys.rs` is the only module that defines a key row, so one file gave the complete action surface and made every gap a checkable absence. (iteration 1)
- reading OpenBot's routines doc before the runtime code. The doc states each rule with its reason, so each runtime module could be checked against one named rule and parity became a yes or no. (iteration 2)
- the capability matrix. One frozen table states what every transport can and cannot do, so three absences (edit, react, file) were confirmed in one read. (iteration 3)
- filtering the fix ledger by file path. The ledger's one-row-per-finding shape made the share boundary a grep. (iteration 4)
- reading the one function that decides delivery. Twenty lines overturned an inference that a grep for a phrase had produced. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the Codex approval search returned third-party pages that disagree on mode names, so the specific prompt options stayed unconfirmed. (iteration 1)
- the systemd search returned man-page mirrors without the table I wanted, so that comparison was dropped. (iteration 2)
- combining Telegram and WhatsApp in one search; the results covered only WhatsApp. (iteration 3)
- the ledger alone, because a deferred row holds no title. (iteration 4)
- the web check on Telegram retention reached only secondary pages. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### "Failures are silent until fatigue" as stated in iteration 2: replaced by finding 1. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: "Failures are silent until fatigue" as stated in iteration 2: replaced by finding 1.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: "Failures are silent until fatigue" as stated in iteration 2: replaced by finding 1.

### A new store for listener health: the lease file already exists. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A new store for listener health: the lease file already exists.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new store for listener health: the lease file already exists.

### A retry policy for routine runs: OpenBot rejects it by design and the drain already re-tries transient causes. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A retry policy for routine runs: OpenBot rejects it by design and the drain already re-tries transient causes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A retry policy for routine runs: OpenBot rejects it by design and the drain already re-tries transient causes.

### A separate graphical or desktop surface for discoverability: outside the frozen decisions, not considered. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A separate graphical or desktop surface for discoverability: outside the frozen decisions, not considered.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A separate graphical or desktop surface for discoverability: outside the frozen decisions, not considered.

### Automatic backfill of missed slots: contradicts both products' stated rule. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Automatic backfill of missed slots: contradicts both products' stated rule.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Automatic backfill of missed slots: contradicts both products' stated rule.

### Bot-authored routines (`create_routine` from chat) and goals with event subscriptions: a bot would schedule or wake work, which the charter forbids. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Bot-authored routines (`create_routine` from chat) and goals with event subscriptions: a bot would schedule or wake work, which the charter forbids.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Bot-authored routines (`create_routine` from chat) and goals with event subscriptions: a bot would schedule or wake work, which the charter forbids.

### File and image sending as a near-term gap: no friction evidence in the 013 run or the 015 review. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: File and image sending as a near-term gap: no friction evidence in the 013 run or the 015 review.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: File and image sending as a near-term gap: no friction evidence in the 013 run or the 015 review.

### Group-chat approvals and bots posting to shared channels: refused by design (M16) and outside the charter where another bot would be the reader. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Group-chat approvals and bots posting to shared channels: refused by design (M16) and outside the charter where another bot would be the reader.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Group-chat approvals and bots posting to shared channels: refused by design (M16) and outside the charter where another bot would be the reader.

### Mouse support as a discoverability answer: none of the compared tools lean on it for their core flows, and the crate turns on no mouse mode in `terminal.rs`; not pursued. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Mouse support as a discoverability answer: none of the compared tools lean on it for their core flows, and the crate turns on no mouse mode in `terminal.rs`; not pursued.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Mouse support as a discoverability answer: none of the compared tools lean on it for their core flows, and the crate turns on no mouse mode in `terminal.rs`; not pursued.

### None this iteration. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: None this iteration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None this iteration.

### OpenBot's `docs/` hold no channel threading or acknowledgement rule to compare with; its chat surface is its own web app, so the platform docs were the comparison source. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: OpenBot's `docs/` hold no channel threading or acknowledgement rule to compare with; its chat surface is its own web app, so the platform docs were the comparison source.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: OpenBot's `docs/` hold no channel threading or acknowledgement rule to compare with; its chat surface is its own web app, so the platform docs were the comparison source.

### Re-ranking advisories outside this lineage's share (CLI, approvals logic, memory, skills). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Re-ranking advisories outside this lineage's share (CLI, approvals logic, memory, skills).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Re-ranking advisories outside this lineage's share (CLI, approvals logic, memory, skills).

### systemd `list-timers` column semantics could not be confirmed from a primary page in one search; the comparison was made with Temporal and Kubernetes instead. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: systemd `list-timers` column semantics could not be confirmed from a primary page in one search; the comparison was made with Temporal and Kubernetes instead.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: systemd `list-timers` column semantics could not be confirmed from a primary page in one search; the comparison was made with Temporal and Kubernetes instead.

### The 20-enabled cap: left out by a recorded 002 decision. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The 20-enabled cap: left out by a recorded 002 decision.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The 20-enabled cap: left out by a recorded 002 decision.

### The Codex approval-prompt option list ("don't ask again") could not be confirmed from a primary page in one search; the claim was narrowed to "approval is a policy" which the official page supports. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: The Codex approval-prompt option list ("don't ask again") could not be confirmed from a primary page in one search; the claim was narrowed to "approval is a policy" which the official page supports.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Codex approval-prompt option list ("don't ask again") could not be confirmed from a primary page in one search; the claim was narrowed to "approval is a policy" which the official page supports.

### The fix ledger carries no finding text, only the file and class; titles had to be read from the registry JSON. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The fix ledger carries no finding text, only the file and class; titles had to be read from the registry JSON.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The fix ledger carries no finding text, only the file and class; titles had to be read from the registry JSON.

### The Rust style advisories F125 to F136 as improvement opportunities: they change no operator outcome. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The Rust style advisories F125 to F136 as improvement opportunities: they change no operator outcome.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Rust style advisories F125 to F136 as improvement opportunities: they change no operator outcome.

### The Telegram half of one combined web search returned nothing; Telegram claims in this iteration rest on the product source only. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: The Telegram half of one combined web search returned nothing; Telegram claims in this iteration rest on the product source only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Telegram half of one combined web search returned nothing; Telegram claims in this iteration rest on the product source only.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A separate graphical or desktop surface for discoverability: outside the frozen decisions, not considered. (iteration 1)
- Mouse support as a discoverability answer: none of the compared tools lean on it for their core flows, and the crate turns on no mouse mode in `terminal.rs`; not pursued. (iteration 1)
- The Codex approval-prompt option list ("don't ask again") could not be confirmed from a primary page in one search; the claim was narrowed to "approval is a policy" which the official page supports. (iteration 1)
- A retry policy for routine runs: OpenBot rejects it by design and the drain already re-tries transient causes. (iteration 2)
- Automatic backfill of missed slots: contradicts both products' stated rule. (iteration 2)
- Bot-authored routines (`create_routine` from chat) and goals with event subscriptions: a bot would schedule or wake work, which the charter forbids. (iteration 2)
- systemd `list-timers` column semantics could not be confirmed from a primary page in one search; the comparison was made with Temporal and Kubernetes instead. (iteration 2)
- The 20-enabled cap: left out by a recorded 002 decision. (iteration 2)
- File and image sending as a near-term gap: no friction evidence in the 013 run or the 015 review. (iteration 3)
- Group-chat approvals and bots posting to shared channels: refused by design (M16) and outside the charter where another bot would be the reader. (iteration 3)
- OpenBot's `docs/` hold no channel threading or acknowledgement rule to compare with; its chat surface is its own web app, so the platform docs were the comparison source. (iteration 3)
- The Telegram half of one combined web search returned nothing; Telegram claims in this iteration rest on the product source only. (iteration 3)
- Re-ranking advisories outside this lineage's share (CLI, approvals logic, memory, skills). (iteration 4)
- The fix ledger carries no finding text, only the file and class; titles had to be read from the registry JSON. (iteration 4)
- The Rust style advisories F125 to F136 as improvement opportunities: they change no operator outcome. (iteration 4)
- "Failures are silent until fatigue" as stated in iteration 2: replaced by finding 1. (iteration 5)
- A new store for listener health: the lease file already exists. (iteration 5)
- None this iteration. (iteration 5)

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
None.

resource-map.md not present; skipping coverage gate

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
- Started: 2026-11-29T16:23:19.998Z
