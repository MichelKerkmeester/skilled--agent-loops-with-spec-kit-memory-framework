---
title: Deep Research Strategy
description: Strategy state of the fable lineage for the RAM and CPU audit of skilled bots.
importance_tier: normal
contextType: planning
---

# Deep Research Strategy - Session Tracking

Persistent state of the `fable` fan-out lineage. One iteration, executed inline by the lineage process.

## 1. OVERVIEW

### Purpose

Records what this lineage investigates, what worked, what failed and where a later run should focus.

### Usage

- **Init:** written once from the config and the packet docs.
- **Per iteration:** the lineage reads Next Focus, writes iteration evidence, and the reducer refreshes the machine-owned sections.
- **Mutability:** analyst-owned sections stay stable; machine-owned sections are rewritten by the reducer.

---

## 2. TOPIC
Audit RAM and CPU use across four surfaces of skilled bots and rank improvement opportunities. Surface runtime: the bots CLI startup in `.skilled/bin/bots.cjs` and the drain, the runner, status and the request queue in `.skilled/skills/system-skilled-bots/runtime/lib`. Surface jobs: the launchd jobs that stay up, the drain job, the event intake listener, the channel listeners and the Signal daemon and tunnel jobs the installer renders. Surface screen: the bots-ui crate in `.skilled/crates/bots-tui`. Surface suites: the runtime npm suite and the crate cargo suite. The full topic text is in `deep-research-config.json`.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Where do the cold-start time, peak RSS and CPU of the bots CLI commands and of one bot run come from, and what removes them?
- [ ] What do the long-lived launchd jobs cost while idle, and where do their wake-ups, memory growth or leaks originate?
- [x] What does the bots-ui event loop cost while idle and on redraw, and why does it keep running after the terminal hangs up?
- [x] Which files and patterns dominate the npm and cargo suite cost, and how does parallelism cause the timeouts seen under load?
- [x] Which opportunities rank highest by value against cost across the four surfaces?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No full test suite, soak or measurement is run; the measured baseline in `scratch/baseline.md` is the only number source.
- No launchctl, brew or keychain call, no listener start and no provider API call.
- No product file changes; findings and plan seeds only.
- The cause of the two-drain chain case in `chain.vitest.ts` is not researched; its baseline row is a re-measure.
- No recommendation lets a bot start, queue, schedule or answer another bot, and none adds a desktop app, a research skip list or a browser computer per bot.

---

## 5. STOP CONDITIONS
- The lineage iteration cap is 1 with stop policy `max-iterations`; the loop stops at `maxIterationsReached` and synthesizes.
- The 120-minute duration budget is reached.
- A gateway refusal (exit 2) halts the lineage.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Where do the cold-start time, peak RSS and CPU of the bots CLI commands and of one bot run come from, and what removes them?
- What does the bots-ui event loop cost while idle and on redraw, and why does it keep running after the terminal hangs up?
- Which files and patterns dominate the npm and cargo suite cost, and how does parallelism cause the timeouts seen under load?
- Which opportunities rank highest by value against cost across the four surfaces?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- starting from the baseline outliers and reading the code that produces each one. Every large number had one cause within two reads, because the baseline cases isolate one command each. (iteration 1)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- web search for the crossterm spin and for a tsx benchmark. The fault and the comparison are too specific for published write-ups, so the vendored source and the baseline deltas carry those findings. (iteration 1)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A flag-only switch to Node type stripping: the lib's 357 `.js` specifiers block it. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A flag-only switch to Node type stripping: the lib's 357 `.js` specifiers block it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A flag-only switch to Node type stripping: the lib's 357 `.js` specifiers block it.

### A published benchmark of tsx against native type stripping: one search found none. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A published benchmark of tsx against native type stripping: one search found none.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A published benchmark of tsx against native type stripping: one search found none.

### An upstream crossterm issue for the closed-terminal spin: one search found none. The vendored source is the evidence. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: An upstream crossterm issue for the closed-terminal spin: one search found none. The vendored source is the evidence.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: An upstream crossterm issue for the closed-terminal spin: one search found none. The vendored source is the evidence.

### Inbox size as a memory problem: `ui-inbox-large` 13.8 MB at 5000 items. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Inbox size as a memory problem: `ui-inbox-large` 13.8 MB at 5000 items.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Inbox size as a memory problem: `ui-inbox-large` 13.8 MB at 5000 items.

### Queue length as a drain memory cost: `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Queue length as a drain memory cost: `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Queue length as a drain memory cost: `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB.

### Redraw cost as a screen opportunity: `ui-redraw` 0.5 ms per key leaves nothing to rank. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Redraw cost as a screen opportunity: `ui-redraw` 0.5 ms per key leaves nothing to rank.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Redraw cost as a screen opportunity: `ui-redraw` 0.5 ms per key leaves nothing to rank.

### The native SQLite binding as the status memory cost: 7.1 MB above an empty drain (`cli-status-json` against `cli-drain-empty`). -- BLOCKED (iteration 1, 1 attempts)
- What was tried: The native SQLite binding as the status memory cost: 7.1 MB above an empty drain (`cli-status-json` against `cli-drain-empty`).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The native SQLite binding as the status memory cost: 7.1 MB above an empty drain (`cli-status-json` against `cli-drain-empty`).

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A flag-only switch to Node type stripping: the lib's 357 `.js` specifiers block it. (iteration 1)
- A published benchmark of tsx against native type stripping: one search found none. (iteration 1)
- An upstream crossterm issue for the closed-terminal spin: one search found none. The vendored source is the evidence. (iteration 1)
- Inbox size as a memory problem: `ui-inbox-large` 13.8 MB at 5000 items. (iteration 1)
- Queue length as a drain memory cost: `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB. (iteration 1)
- Redraw cost as a screen opportunity: `ui-redraw` 0.5 ms per key leaves nothing to rank. (iteration 1)
- The native SQLite binding as the status memory cost: 7.1 MB above an empty drain (`cli-status-json` against `cli-drain-empty`). (iteration 1)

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
Jobs over hours: a soak long enough to show growth, plus a baseline case each for the Signal daemon and the tunnel. Then a per-child timing split of one bot run, to attribute the 686 ms per request in `queue-drain-10`...

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
- Continuity ladder: the packet has no `handover.md`. `implementation-summary.md` `_memory.continuity` reads "Planned the phase", next safe action "Run tasks.md from its first task", no open questions.
- `spec.md` plans thirteen research iterations, twelve on the Vibe lineage and one on this Fable lineage, and requires one ranked table in `research.md` under the header row `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |` (REQ-007, REQ-008).
- The measured baseline is `scratch/baseline.md`, head `1c74b82d78d`, three runs per case.
- resource-map.md not present; skipping coverage gate.

### Bounded Context Snapshot

- Source pointers: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib`, `.skilled/crates/bots-tui`, the runtime `tests/` folder and its vitest config.
- Integration points: the installer that renders the launchd jobs, the drain entry, the intake and channel listeners.
- Constraints and risks: read-only on every product file; the topic asks each surface for two iterations across the whole fan-out run while this lineage holds one iteration, so this lineage covers all four surfaces once and records the gap.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 1
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-02T03:09:00.918Z
