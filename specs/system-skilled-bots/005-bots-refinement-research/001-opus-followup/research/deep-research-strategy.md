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
Follow-up to the 30-iteration bots refinement research. Read specs/system-skilled-bots/005-bots-refinement-research/research/research.md first as prior state; do not re-derive its R1-R13 except to challenge them. Scope: the system-skilled-bots skill, its /bots:* commands and the bots-tui Rust screen, read only. Five focus areas, one per iteration: (1) open question 1, whether two unattended starts of the same scheduled service can overlap before the lease, and open question 2, what recovery path exists for a quarantined request; (2) open question 3, whether the /bots:schedule and /bots:status result paths keep the CLI output, compared with R3 for /bots:run; (3) open question 4, whether a pty case can override a shim's hard-coded --fixture-scenario ok, and open question 5, whether a fatigue needs-you item reaches a configured channel or only the local inbox; (4) check observation O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) in code; (5) check O6 (/bots:run chat and remember model one form each) and O7 (the scheduling mode declared mutatesWorkspace:false while it installs launchd agents), then try to refute R1 to R5 by finding a guard the prior run missed. Every recommendation must pass the five-part no-overengineering bar: a concrete failure, path:line evidence, why the existing guard misses it, the smallest change, and a history check against the 001, 003 and 004 decision records. Change no bots code.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Can two unattended starts of the same scheduled bot service overlap before the lease is taken, and what recovery path exists for a quarantined request?
- [x] Do the /bots:schedule and /bots:status result paths keep the CLI output, the way R3 says /bots:run's success template does not?
- [x] Can a pty test case override a shim's hard-coded --fixture-scenario ok, and does a fatigue needs-you item reach a configured channel or only the local inbox?
- [x] Are observations O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) true in code?
- [x] Are O6 (/bots:run chat and remember model one form each) and O7 (scheduling mode declared mutatesWorkspace:false while installing launchd agents) true in code, and does any guard the prior run missed refute R1 to R5?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Re-deriving the prior run's R1-R13 except to challenge them.
- Changing any bots code, command or doc; this run reads only.
- Reopening decisions the 001, 003 and 004 decision records hold (prior synthesis section 13).

---

## 5. STOP CONDITIONS
- Five iterations complete (stopPolicy max-iterations).
- Three consecutive failed iterations, or the claude-opus-5-5 executor reported unavailable.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Can two unattended starts of the same scheduled bot service overlap before the lease is taken, and what recovery path exists for a quarantined request?
- Do the /bots:schedule and /bots:status result paths keep the CLI output, the way R3 says /bots:run's success template does not?
- Can a pty test case override a shim's hard-coded --fixture-scenario ok, and does a fatigue needs-you item reach a configured channel or only the local inbox?
- Are observations O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) true in code?
- Are O6 (/bots:run chat and remember model one form each) and O7 (scheduling mode declared mutatesWorkspace:false while installing launchd agents) true in code, and does any guard the prior run missed refute R1 to R5?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading `runSeeded` top-down isolated the single pre-lease write, which turned an open race question into a producer-count question the job renderer answers. (iteration 1)
- reading the CLI print path next to each template made the gap concrete line by line. The preview gap became visible only by asking what a preview prints, not what the template asks for. (iteration 2)
- following the fatigue item from writer to every reader settled the question by elimination. Reading the quiet-streak rule next to the call order showed the stopping run is quiet too, which the question did not ask but the operator would feel. (iteration 3)
- following the notice outcome from its writer to every reader found the one surface that does show it, which the prior synthesis missed, and the hold refusal path showed why that surface fails in practice. (iteration 4)
- asking what the comparator would *see* for O6 exposed a gap it cannot close. Tracing the flag into the compiler gave O7 a real consequence, where the prior run had only a label. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the man pages document coalescing on wake but not single-instance behavior, so the host guarantee could not be grounded locally. (iteration 1)
- the routing check alone (YAML step 46) suggested non-bot jobs were covered. Only the template text showed the override. (iteration 2)
- a direct search for a fatigue-delivery decision returned nothing, and absence under one vocabulary is weak evidence. (iteration 3)
- the history grep is vocabulary-bound, so "no decision found" is weak evidence, as in iteration 3. (iteration 4)
- the budget ran out before the `:auto` schedule YAML could be read, so O7's failure path stays inferred. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A background sweeper that tells open needs-you items. None exists among the `listNeedsYouItems` callers. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A background sweeper that tells open needs-you items. None exists among the `listNeedsYouItems` callers.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A background sweeper that tells open needs-you items. None exists among the `listNeedsYouItems` callers.

### A grep for an O6 refusal step in either run YAML found none, so it is not worth retrying. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A grep for an O6 refusal step in either run YAML found none, so it is not worth retrying.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A grep for an O6 refusal step in either run YAML found none, so it is not worth retrying.

### A health lease written by the intake: none exists, and `/healthz` answers only a live listener, so it cannot report a bind failure. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A health lease written by the intake: none exists, and `/healthz` answers only a live listener, so it cannot report a bind failure.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A health lease written by the intake: none exists, and `/healthz` answers only a live listener, so it cannot report a bind failure.

### A scenario passed by environment. The fixture reads none, and the shim reads none either. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A scenario passed by environment. The fixture reads none, and the shim reads none either.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A scenario passed by environment. The fixture reads none, and the shim reads none either.

### A web read of the launchd man page: the WebFetch tool is not available to this leaf and sub-agents are barred, so the single-instance guarantee stays marked as inference. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A web read of the launchd man page: the WebFetch tool is not available to this leaf and sub-agents are barred, so the single-instance guarantee stays marked as inference.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A web read of the launchd man page: the WebFetch tool is not available to this leaf and sub-agents are barred, so the single-instance guarantee stays marked as inference.

### An argument-level override after the verb. The fixture loop stops at the verb by design (`fixtures/README.md:40`). -- BLOCKED (iteration 3, 1 attempts)
- What was tried: An argument-level override after the verb. The fixture loop stops at the verb by design (`fixtures/README.md:40`).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: An argument-level override after the verb. The fixture loop stops at the verb by design (`fixtures/README.md:40`).

### An auto versus confirm drift in either route. The diffs show only the checkpoint and the CANCELLED outcome. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: An auto versus confirm drift in either route. The diffs show only the checkpoint and the CANCELLED outcome.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: An auto versus confirm drift in either route. The diffs show only the checkpoint and the CANCELLED outcome.

### Local man pages for single-instance wording: none of `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` states it. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Local man pages for single-instance wording: none of `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` states it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Local man pages for single-instance wording: none of `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` states it.

### Looking for a decision-record entry that chose inbox-only for fatigue. None was found under fatigue wording. A search under other words such as "streak" or "switch off" would be the next narrow check. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Looking for a decision-record entry that chose inbox-only for fatigue. None was found under fatigue wording. A search under other words such as "streak" or "switch off" would be the next narrow check.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a decision-record entry that chose inbox-only for fatigue. None was found under fatigue wording. A search under other words such as "streak" or "switch off" would be the next narrow check.

### None this iteration. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: None this iteration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None this iteration.

### Reading the intake's `/healthz` as a status source: it needs a bound port, which the failure case lacks. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Reading the intake's `/healthz` as a status source: it needs a bound port, which the failure case lacks.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the intake's `/healthz` as a status source: it needs a bound port, which the failure case lacks.

### Refuting R1 through a new screen exit-code guard: `chat.rs:980` is unchanged. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Refuting R1 through a new screen exit-code guard: `chat.rs:980` is unchanged.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Refuting R1 through a new screen exit-code guard: `chat.rs:980` is unchanged.

### Refuting R2 through a drain case in the run YAMLs: the exit step is the only mention of code 1. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Refuting R2 through a drain case in the run YAMLs: the exit step is the only mention of code 1.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Refuting R2 through a drain case in the run YAMLs: the exit step is the only mention of code 1.

### The bots-tui as an O2 counterexample: its `deliver` hits are message passing in `update/reads.rs`, not delivery state. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The bots-tui as an O2 counterexample: its `deliver` hits are message passing in `update/reads.rs`, not delivery state.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The bots-tui as an O2 counterexample: its `deliver` hits are message passing in `update/reads.rs`, not delivery state.

### Treating the `VERB_SPECS` comparator as covering O6: it checks declared flags exist, not that the CLI's forms are reachable. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Treating the `VERB_SPECS` comparator as covering O6: it checks declared flags exist, not that the CLI's forms are reachable.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the `VERB_SPECS` comparator as covering O6: it checks declared flags exist, not that the CLI's forms are reachable.

### Treating the status row as an equivalent of the preview output. The status next fire covers installed, unheld schedules only (`status.ts:815`). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating the status row as an equivalent of the preview output. The status next fire covers installed, unheld schedules only (`status.ts:815`).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the status row as an equivalent of the preview output. The status next fire covers installed, unheld schedules only (`status.ts:815`).

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A web read of the launchd man page: the WebFetch tool is not available to this leaf and sub-agents are barred, so the single-instance guarantee stays marked as inference. (iteration 1)
- Local man pages for single-instance wording: none of `launchd.plist(5)`, `launchd(8)` or `launchctl(1)` states it. (iteration 1)
- An auto versus confirm drift in either route. The diffs show only the checkpoint and the CANCELLED outcome. (iteration 2)
- None this iteration. (iteration 2)
- Treating the status row as an equivalent of the preview output. The status next fire covers installed, unheld schedules only (`status.ts:815`). (iteration 2)
- A background sweeper that tells open needs-you items. None exists among the `listNeedsYouItems` callers. (iteration 3)
- A scenario passed by environment. The fixture reads none, and the shim reads none either. (iteration 3)
- An argument-level override after the verb. The fixture loop stops at the verb by design (`fixtures/README.md:40`). (iteration 3)
- Looking for a decision-record entry that chose inbox-only for fatigue. None was found under fatigue wording. A search under other words such as "streak" or "switch off" would be the next narrow check. (iteration 3)
- A health lease written by the intake: none exists, and `/healthz` answers only a live listener, so it cannot report a bind failure. (iteration 4)
- Reading the intake's `/healthz` as a status source: it needs a bound port, which the failure case lacks. (iteration 4)
- The bots-tui as an O2 counterexample: its `deliver` hits are message passing in `update/reads.rs`, not delivery state. (iteration 4)
- A grep for an O6 refusal step in either run YAML found none, so it is not worth retrying. (iteration 5)
- Refuting R1 through a new screen exit-code guard: `chat.rs:980` is unchanged. (iteration 5)
- Refuting R2 through a drain case in the run YAMLs: the exit step is the only mention of code 1. (iteration 5)
- Treating the `VERB_SPECS` comparator as covering O6: it checks declared flags exist, not that the CLI's forms are reachable. (iteration 5)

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
- Was one-form-per-verb chosen anywhere under wording this search did not use? (iteration 5)

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Prior state: `specs/system-skilled-bots/005-bots-refinement-research/research/research.md`, the 30-iteration three-lineage fan-out synthesis (R1-R13, O1-O10, 13 eliminated alternatives, 5 open questions, orchestrator verification in section 18). Its lineage notes live under `.../005-bots-refinement-research/research/lineages/`. resource-map.md not present; skipping coverage gate.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/` (runtime `request-drain.ts`, `request-queue.ts`, `runner.ts`, `installer.ts`), `.skilled/commands/bots/` (run, schedule, status, create YAMLs and presentations), the `bots-tui` Rust crate.
- Reuse candidates: the prior synthesis's evidence anchors.
- Integration points: none; read only.
- Constraints and risks: line anchors in the prior synthesis may drift; re-open before citing.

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
- Started: 2026-12-10T04:43:38Z
