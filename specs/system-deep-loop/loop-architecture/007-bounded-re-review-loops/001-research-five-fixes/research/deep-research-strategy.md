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
Research five fixes that an audit proposed after a /deep:review remediation loop ran 25 rounds without converging. For EACH fix, establish: feasibility, a concrete design, the exact files it would change (verify every path and line in the repository before citing it), the risks, and whether something in the deep-loop system already covers it in whole or in part. Test each fix against counterarguments and failure cases, not only evidence in its favour, and end with a verdict of adopt, adapt or drop plus a confidence level. Fix 1: a re-review mode for /deep:review that owns "review until clean": it stops after a set number of rounds (3 by default), looks only at what changed since the last round plus the files of earlier P0 and P1 findings, and stops to ask when the count of active P1s stops falling. Fix 2: a goal lint rule in .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs that rejects any "until 0 P1" criterion without a round cap and a stall exit. Fix 3: two scope rules: keep a round's own write-ups (the packet's implementation summary, acceptance criteria and continuity docs) out of the next round's review scope, and in round 1 sweep every doc that describes the changed screens or code. Fix 4: a runner fix in .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs: once a reviewer lineage has written its review report and logged its terminal stop, end its process after a short grace wait and count it as succeeded instead of failed. Fix 5: a severity rule: a wrong sentence in a doc is P2 unless it is a step or an expected value that someone will actually run. EVIDENCE (read these, sample the large ones): the audit report /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md; the audited run in /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/ (implementation-summary.md and its "Deep review round" sections, goal.md amendment log near lines 86-91, acceptance-criteria.md row AC-006, and review-archive/ with one folder per round whose lineage folders are large, so sample them); the deep-loop code and docs under .skilled/skills/system-deep-loop/ and .skilled/commands/deep/ in this repository (the 661 worktree holds uncommitted edits to fanout-run.cjs, so the audit's fanout-run.cjs line numbers may not match this repository). Also report anything the five fixes miss.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Fix 1, a bounded re-review mode for /deep:review (round cap of 3, delta scope plus prior P0/P1 files, stop-and-ask when active P1s stop falling): is it feasible, how would it be designed, which files change, what are its risks, and what in deep-review already covers part of it (restart lineage, commit-range delta scope, fixCompletenessReplayGate, convergence)?
- [x] Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?
- [x] Fix 3, the two scope rules (exclude a round own write-ups from the next round scope; sweep every doc that describes the changed screens or code in round 1): where does deep-review scope discovery live, how would each rule be implemented, and what real findings would each rule hide or catch?
- [x] Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?
- [x] Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Building or editing any of the five fixes. This session only researches them.
- Closing AC-006 of the audited packet or pruning its review-archive.

---

## 5. STOP CONDITIONS
- Exactly 5 iterations (stopPolicy max-iterations).
- Codex reports a quota or credit limit: stop and report, never switch executor or model.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Fix 1, a bounded re-review mode for /deep:review (round cap of 3, delta scope plus prior P0/P1 files, stop-and-ask when active P1s stop falling): is it feasible, how would it be designed, which files change, what are its risks, and what in deep-review already covers part of it (restart lineage, commit-range delta scope, fixCompletenessReplayGate, convergence)?
- Fix 2, a lint rule in sk-create-goal lint-goal-criteria.cjs that rejects an "until 0 P1" criterion with no round cap and no stall exit: can the lint detect it reliably, what would it false-positive on, and where else (acceptance-criteria templates, authoring standards) must the rule live?
- Fix 3, the two scope rules (exclude a round own write-ups from the next round scope; sweep every doc that describes the changed screens or code in round 1): where does deep-review scope discovery live, how would each rule be implemented, and what real findings would each rule hide or catch?
- Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?
- Fix 5, the severity rule that a wrong doc sentence is P2 unless it is a step or expected value someone will run: what do the current severity tables say, would the rule have changed the audited run outcome, and what do all five fixes together still miss?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the workflow boundary beside the archived run separated per-generation convergence from cross-generation ownership. (iteration 1)
- reading the parser beside the audited D5/AC-006 wording exposed a concrete scope miss that a broad description of the lint rules would hide. (iteration 2)
- Comparing the workflow contract with the archived path lists showed the default scope rule and the real late-entry pattern. (iteration 3)
- following the lifecycle from process spawn through close, artifact checks and merge trust distinguished process completion from evidence completion. (iteration 4)
- comparing the contract owner with the review prompt exposed where the P2 table and P1 spec-mismatch rule need a shared boundary. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the audit does not settle whether a WIP commit or a content-hash snapshot is the best baseline. A content-hash manifest is the safer fit for dirty and untracked files, but that choice remains a design judgment. (iteration 1)
- a pure regex cannot reliably resolve loop intent when the cap and stall condition are distributed across sections or written as paraphrases. (iteration 2)
- A recursive listing of all archived lineage artifacts produced too much output to inspect. Direct snapshots were more useful. (iteration 3)
- the sampled archive proves one delayed process, but does not show what that process was doing during the full interval after synthesis. (iteration 4)
- no alternate-severity replay exists, so the effect on AC-006 remains a counterfactual. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A blanket downgrade for every incorrect sentence. The final round includes observable UI expectations and a review-scope omission, which can still affect a real user or the correctness of the review. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md] -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A blanket downgrade for every incorrect sentence. The final round includes observable UI expectations and a review-scope omission, which can still affect a real user or the correctness of the review. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A blanket downgrade for every incorrect sentence. The final round includes observable UI expectations and a review-scope omission, which can still affect a real user or the correctness of the review. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md]

### None. The linter's existing advisory behavior is a real implementation boundary, not a failed research source. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: None. The linter's existing advisory behavior is a real implementation boundary, not a failed research source.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None. The linter's existing advisory behavior is a real implementation boundary, not a failed research source.

### Recursive enumeration of every archived lineage artifact was too noisy to inspect. Direct scope snapshots and selected summary sections supplied usable evidence. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Recursive enumeration of every archived lineage artifact was too noisy to inspect. Direct scope snapshots and selected summary sections supplied usable evidence.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recursive enumeration of every archived lineage artifact was too noisy to inspect. Direct scope snapshots and selected summary sections supplied usable evidence.

### The first severity search used guessed paths that did not exist. The prompt template named the actual review-core path, which supplied the shared contract. [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32] -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The first severity search used guessed paths that did not exist. The prompt template named the actual review-core path, which supplied the shared contract. [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The first severity search used guessed paths that did not exist. The prompt template named the actual review-core path, which supplied the shared contract. [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32]

### Treating a per-lineage `maxIterations` value as the cap on repeated review generations. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating a per-lineage `maxIterations` value as the cap on repeated review generations.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating a per-lineage `maxIterations` value as the cap on repeated review generations.

### Treating any process kill as success. The current runner correctly fails generic signal kills and incomplete closeout; only an internally requested reap after validated completion should bypass that failure classification. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:6093-6118,6239-6264] -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Treating any process kill as success. The current runner correctly fails generic signal kills and incomplete closeout; only an internally requested reap after validated completion should bypass that failure classification. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:6093-6118,6239-6264]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating any process kill as success. The current runner correctly fails generic signal kills and incomplete closeout; only an internally requested reap after validated completion should bypass that failure classification. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:6093-6118,6239-6264]

### Treating maxIterations as the generation cap. It limits iterations inside one generation. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating maxIterations as the generation cap. It limits iterations inside one generation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating maxIterations as the generation cap. It limits iterations inside one generation.

### Using --restart alone as the re-review controller. It increments the generation but does not repeat the workflow or impose a cross-generation cap. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Using --restart alone as the re-review controller. It increments the generation but does not repeat the workflow or impose a cross-generation cap.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Using --restart alone as the re-review controller. It increments the generation but does not repeat the workflow or impose a cross-generation cap.

### Using a stall warning, missing stdout or an idle queue as evidence that a lineage is complete. These signals do not prove synthesis or report integrity. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587-642] -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Using a stall warning, missing stdout or an idle queue as evidence that a lineage is complete. These signals do not prove synthesis or report integrity. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587-642]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Using a stall warning, missing stdout or an idle queue as evidence that a lineage is complete. These signals do not prove synthesis or report integrity. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587-642]

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Treating maxIterations as the generation cap. It limits iterations inside one generation. (iteration 1)
- Using --restart alone as the re-review controller. It increments the generation but does not repeat the workflow or impose a cross-generation cap. (iteration 1)
- None. The linter's existing advisory behavior is a real implementation boundary, not a failed research source. (iteration 2)
- Treating a per-lineage `maxIterations` value as the cap on repeated review generations. (iteration 2)
- Recursive enumeration of every archived lineage artifact was too noisy to inspect. Direct scope snapshots and selected summary sections supplied usable evidence. (iteration 3)
- Treating any process kill as success. The current runner correctly fails generic signal kills and incomplete closeout; only an internally requested reap after validated completion should bypass that failure classification. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:6093-6118,6239-6264] (iteration 4)
- Using a stall warning, missing stdout or an idle queue as evidence that a lineage is complete. These signals do not prove synthesis or report integrity. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280-3318] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587-642] (iteration 4)
- A blanket downgrade for every incorrect sentence. The final round includes observable UI expectations and a review-scope omission, which can still affect a real user or the correctness of the review. [SOURCE: file:///Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md] (iteration 5)
- The first severity search used guessed paths that did not exist. The prompt template named the actual review-core path, which supplied the shared contract. [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:32] (iteration 5)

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
- Fix 4, fanout-run.cjs reaping a reviewer lineage that has written its review report and logged its terminal stop: what does the runner do today on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage? (iteration 3)

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
None. The continuity ladder found no prior packet docs on this topic, and the ripgrep recipe was a clean no-hit.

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
- Started: 2026-12-09T07:17:00.034Z
