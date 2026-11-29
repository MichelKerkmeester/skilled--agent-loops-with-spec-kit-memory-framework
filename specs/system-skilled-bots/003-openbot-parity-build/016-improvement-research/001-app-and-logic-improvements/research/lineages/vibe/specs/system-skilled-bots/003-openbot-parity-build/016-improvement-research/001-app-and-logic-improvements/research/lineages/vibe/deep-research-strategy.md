---
title: Deep Research Strategy - vibe lineage
description: Runtime strategy file for the vibe fan-out lineage of the app-and-logic-improvements research run.
trigger_phrases:
  - "deep research strategy"
  - "app and logic improvements research"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - vibe lineage

## 1. OVERVIEW

### Purpose

Persistent brain for this fan-out lineage. Records what to investigate, what worked, what failed, and where to focus next. Read at every iteration.

### Usage

- **Init:** populated with Topic, Key Questions, Known Context, and Research Boundaries from config.
- **Per iteration:** the leaf reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration.

### Question Injection Surface

Use `research/lineages/vibe/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with `id`, `text`, `source`, `origin`, `injectedAtIteration` and `promotedQuestionId`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

---

## 2. TOPIC
Find further app UI, UX and general skilled-bots logic improvement opportunities after the OpenBot parity build, covering the bots-tui terminal screen, the bots CLI surface, the runtime's bot logic, routines, approvals, memory, skills, conversations and messaging channels. Read three sources. First, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main, for gaps still open after the build. Second, web search on comparable bot, agent-scheduler and terminal UI tools. Third, the run results in specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch and the review findings in specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review, for friction the operator met. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids IO-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
Generated from the reducer registry. This lineage was dealt three frontier nodes (F-1-002, F-1-004, F-1-006), so the frontier rows are the only question intake and no question lines are written here at init.

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No desktop app, no research skip list, no browser computer per bot (frozen parent decisions D1 to D6).
- No recommendation may let a bot start, queue, schedule or answer another bot.
- No product file is changed by this research; findings only.

---

## 5. STOP CONDITIONS
- Iteration cap reached: 10 iterations (config.stopPolicy = max-iterations).
- Three trailing failed iterations.
- Max duration reached: 120 minutes from config.createdAt.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
[None yet -- populated as iterations answer questions]
<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
[First iteration -- populated after iteration 1 completes]
<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
[First iteration -- populated after iteration 1 completes]
<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
[Populated when an approach has been tried from multiple angles without success]
<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
[Approaches that were investigated and definitively eliminated -- consolidated from iteration dead-end data]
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
[Self-owned open questions from iteration write-back -- populated after iteration 1 completes]
<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[Recommended focus area for the next iteration -- updated at end of each iteration]
<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
resource-map.md not present; skipping coverage gate

### Bounded Context Snapshot

- Source pointers: `.skilled/crates/bots-tui`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, `specs/system-skilled-bots/context/OpenBot-main`.
- Reuse candidates: the 013 manual-testing scratch runs and the 015 deep-review findings registry.
- Integration points: bots-tui screens, bots CLI verbs, runtime lib modules for approvals, routines, memory, skills, conversations and channels.
- Constraints and risks: read-only on the product; frozen decisions D1 to D6; no bot-to-bot start, queue, schedule or answer.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/lineages/vibe/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-11-29T16:23:21.568Z
