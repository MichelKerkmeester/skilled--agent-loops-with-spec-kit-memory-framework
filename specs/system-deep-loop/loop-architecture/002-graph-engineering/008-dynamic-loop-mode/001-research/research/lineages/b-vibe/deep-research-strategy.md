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

# Deep Research Strategy - b-vibe lineage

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
Design research for a new system-deep-loop mode with its own command: a DYNAMIC loop that is set up on the spot from the situation (iterative improvement, refinement, review, research, or a mix shaped as a graph of work items), nests easily inside a spec-kit packet, phase child or goal, and does NOT need the large pre-defined machinery of /deep:research and /deep:review. The loop's shape (stages, rotation, executors, evidence bar, stop rule) is decided per run, not hard-coded per mode. Operator words: "Create on the fly graph loop style or iterative graph improvement, refinement, review, research loops, etc. through goals or something else that can be nested easily within our speckit system without needing a lot of pre-defined systems and logic like deep review and deep research but be more dynamic and able to create on the spot based on the situation." Answer these ten questions, each with [SOURCE: path:line] evidence from this repository. Do not modify any file outside your own iteration artifacts. 1. PRIMITIVES. What already exists that a dynamic loop can compose instead of rebuilding? For each say what it gives and what it lacks: goal.md and the goal hooks (goal.cjs packet; .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs and its loop_cap rule), phase children, cycles.md-style logs, the deep-loop runtime JSONL state and convergence code (.skilled/skills/system-deep-loop/runtime/), CLI fan-out (runtime/scripts/fanout-run.cjs), validate.sh, generate-context.js continuity. 2. CONTRACT. What is the smallest loop spec a run can be created from on the spot: nodes or stages, edges or order, executor per node, evidence bar, per-round verify step, round cap, no-progress exit, convergence? Should it be a section in goal.md, a small YAML or JSON file in the packet, or command arguments? 3. GRAPH VS ROTATION. When is a dependency graph of work items right, when an area rotation (the bots 004 cycle pattern), when a plain list? Can one shape cover all three? 4. RETIRED MODES. specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes removed agent-improvement and model-benchmark. What made them costly, and how does a dynamic mode avoid the same fate? 5. BOUNDING. How do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops (stable finding identity, round caps, scope rules, lineage reaping, the rest) apply to a loop whose shape is invented per run? 6. VERIFICATION OWNERSHIP. Workers report "complete" while defects remain (in the bots build, one worker's guard fix would have re-queued a run on every later answer; the orchestrator caught it only by reading the diff). How does the mode make orchestrator-side verification the default rather than optional? 7. NESTING. How does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly? Cover the continuity writer (generate-context.js), session-handover (.skilled/hooks/session-handover/) and the goal posture rule. 8. CONCURRENCY. Several workers in one shared worktree made each other's scope checks lie (git status showed other phases' files). Serial, isolated worktrees or per-node file locks: what is the smallest rule that works? 9. WIRING COST. Adding a mode touches mode-registry.json, hub-router.json, ROUTER.md, command-metadata.json, the advisor and every runtime's command mirror. What is the minimum honest set, per .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md and /create:skill-parent's rules? 10. FIT. Name the command (for example /deep:loop) and its modes (:auto, :confirm). How does it differ from /deep:research and /deep:review without duplicating them? Should those two eventually become presets of the new mode, or stay separate? Read first: .skilled/skills/system-deep-loop/ (SKILL.md, ROUTER.md, mode-registry.json whose extensions.runtime-loop block allows custom backends with a null runtimeLoopType, hub-router.json, runtime/); .skilled/commands/deep/research.md, review.md and assets/deep-research.yaml (the machinery to avoid copying); specs/system-deep-loop/loop-architecture/ 001-deep-loop-innovation, 002-graph-engineering (graph-shaped dispatch, still in progress), 003-deprecate-improvement-modes, 007-bounded-re-review-loops; specs/system-deep-loop/z_archive/ 023-deep-loop-workflows, 029-deep-loop-runtime, 030-deep-loop-unification, 004-sk-deep-agent-improvement, 006-deep-skill-evolution; .skilled/skills/sk-doc/sk-create-goal/SKILL.md and references/authoring-standards.md section 4 (review loops, round caps, no-progress exits). Two hand-rolled loops the mode must be able to express are copied read-only into specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/ (see its README.md): 004/ is an overnight area-rotation loop (runtime, docs, commands, CLI UX, tests) with a review fan-out and fixes per cycle and one cycles.md row per cycle; 005/ is a 30-iteration research fan-out with two 5-iteration follow-ups as child packets (because --extend is refused on a fan-out run), a combined synthesis, and eight build phases run as dependency waves of DeepSeek workers verified by the orchestrator; 005-011/ is the open-work loop that closes open items, updates playbook and catalog, tests through scenarios, then refines by area rotation until convergence. Hypotheses from the operator's last session, VERIFY each before relying on it: fan-out refuses --extend (step_reject_extend_with_fanout in deep-research.yaml); a recursion guard refuses cli-claude-code while a Claude session is an ancestor (override SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1); a Vibe worker in the read-only sandbox cannot write, a build needs --add-dir plus --auto-approve; worker briefs with literal line numbers go stale after an earlier wave edits the file, so briefs should name symbols; verify commands can misfire, so a loop needs a way to repair a check without hiding a real failure; answer-recording hooks wrote operator answers into unrelated packets in the session's start checkout, so a nested loop must bind state to the right packet and checkout. Evidence bar for every recommendation (five parts): a concrete failure; path:line evidence; why the current guard misses it; the smallest change; a check against the decision records. Anything short of that is an OBSERVATION, not a recommendation. No overengineering: a mode that only renames /deep:research fails, and so does a new framework where goals plus a small loop spec would do. Prefer composing existing primitives.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] PRIMITIVES: which existing artifacts can a dynamic loop compose instead of rebuilding (goal.md and goal hooks, phase children, cycles.md logs, deep-loop runtime state and convergence, CLI fan-out, validate.sh, generate-context.js), and what does each lack?
- [ ] CONTRACT: what is the smallest on-the-spot loop spec (nodes, edges, executor per node, evidence bar, per-round verify, round cap, no-progress exit, convergence) and where should it live (goal.md section, small YAML or JSON in the packet, or command arguments)?
- [x] GRAPH VS ROTATION: when is a dependency graph of work items right, when an area rotation, when a plain list, and can one shape cover all three?
- [x] RETIRED MODES: what made agent-improvement and model-benchmark costly in specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes, and how does a dynamic mode avoid the same fate?
- [x] BOUNDING: how do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops apply to a loop whose shape is invented per run?
- [x] VERIFICATION OWNERSHIP: how does the mode make orchestrator-side verification the default rather than optional, given workers that report complete while defects remain?
- [x] NESTING: how does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly?
- [x] CONCURRENCY: what is the smallest rule (serial, isolated worktrees, per-node file locks) that keeps concurrent workers from making each other scope checks lie?
- [x] WIRING COST: what is the minimum honest set of registry, router, metadata and mirror files a new mode must touch, per skill-hub-routing.md and the create:skill-parent rules?
- [x] FIT: what should the command and its modes be called, how does it differ from /deep:research and /deep:review without duplicating them, and should those two become presets of the new mode?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
Not an implementation task: this lineage writes no code and edits no file outside its own artifact directory.
Not a re-litigation of the retired improvement modes; they are read only for the cost evidence that shaped the retirement.
Not a proposal for a new framework where goal.md plus a small loop spec would do.

---

## 5. STOP CONDITIONS
Stop when all ten questions carry evidence-backed answers at the five-part bar, or when the 5-iteration budget is spent.
Stop early if the evidence shows a dynamic mode would duplicate /deep:research without removing machinery, and record that as the finding.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- PRIMITIVES: which existing artifacts can a dynamic loop compose instead of rebuilding (goal.md and goal hooks, phase children, cycles.md logs, deep-loop runtime state and convergence, CLI fan-out, validate.sh, generate-context.js), and what does each lack?
- GRAPH VS ROTATION: when is a dependency graph of work items right, when an area rotation, when a plain list, and can one shape cover all three?
- RETIRED MODES: what made agent-improvement and model-benchmark costly in specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes, and how does a dynamic mode avoid the same fate?
- BOUNDING: how do the fixes in specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops apply to a loop whose shape is invented per run?
- VERIFICATION OWNERSHIP: how does the mode make orchestrator-side verification the default rather than optional, given workers that report complete while defects remain?
- NESTING: how does a loop started inside a packet, phase child or goal record its state, survive compaction and session hand-over, and close cleanly?
- CONCURRENCY: what is the smallest rule (serial, isolated worktrees, per-node file locks) that keeps concurrent workers from making each other scope checks lie?
- WIRING COST: what is the minimum honest set of registry, router, metadata and mirror files a new mode must touch, per skill-hub-routing.md and the create:skill-parent rules?
- FIT: what should the command and its modes be called, how does it differ from /deep:research and /deep:review without duplicating them, and should those two become presets of the new mode?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the goal lint source rather than the goal docs alone exposed the (iteration 1)
- reading the retired modes' own problem statement gave the cost in one measured (iteration 2)
- reading the parent problem statement first gave the whole failure set in one (iteration 3)
- reading the hook READMEs rather than the hook code gave the contract in one (iteration 4)
- the integration checklist already stated which rows have no gate, so the wiring (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- an early `head -40` of `cycles.md` returned a very large row and had to be (iteration 1)
- the first attempt to find a "why they were costly" sentence in the child (iteration 2)
- a grep for worker and re-queue evidence in the copied corpus returned (iteration 3)
- searching for the word "posture" returned nothing across the hooks and goal (iteration 4)
- the build-wave logs are still absent, so one hypothesis can only be carried as (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### Converting `/deep:research` and `/deep:review` into presets of the new mode. Each owns a workflow YAML of -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Converting `/deep:research` and `/deep:review` into presets of the new mode. Each owns a workflow YAML of
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Converting `/deep:research` and `/deep:review` into presets of the new mode. Each owns a workflow YAML of

### Looking for a gate that covers all eleven surfaces. None exists, and the reference says so explicitly: -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for a gate that covers all eleven surfaces. None exists, and the reference says so explicitly:
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a gate that covers all eleven surfaces. None exists, and the reference says so explicitly:

### Looking for a literal "posture" rule by that name. The behavior exists as the goal's durable-versus-log -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for a literal "posture" rule by that name. The behavior exists as the goal's durable-versus-log
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a literal "posture" rule by that name. The behavior exists as the goal's durable-versus-log

### Per-node file locks as the default. The failure was not two writers to one file; it was readers seeing a -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Per-node file locks as the default. The failure was not two writers to one file; it was readers seeing a
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Per-node file locks as the default. The failure was not two writers to one file; it was readers seeing a

### Proposing a new loop-spec file format before checking the goal lint. The lint already covers cap and -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Proposing a new loop-spec file format before checking the goal lint. The lint already covers cap and
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Proposing a new loop-spec file format before checking the goal lint. The lint already covers cap and

### Reading `goal.md` as prose only. It is the linted durable directive, so any new loop-spec surface -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading `goal.md` as prose only. It is the linted durable directive, so any new loop-spec surface
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `goal.md` as prose only. It is the linted durable directive, so any new loop-spec surface

### Reading the bounded packet's decision record for the five fixes. It holds two operator decisions about -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading the bounded packet's decision record for the five fixes. It holds two operator decisions about
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the bounded packet's decision record for the five fixes. It holds two operator decisions about

### Registering the dynamic mode as `lexical`. It would add the advisor projection maps and their drift -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Registering the dynamic mode as `lexical`. It would add the advisor projection maps and their drift
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Registering the dynamic mode as `lexical`. It would add the advisor projection maps and their drift

### Relying on the completion-evidence hook as the verification gate. It never blocks, so a loop that -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Relying on the completion-evidence hook as the verification gate. It never blocks, so a loop that
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Relying on the completion-evidence hook as the verification gate. It never blocks, so a loop that

### Relying on the worktree guard. It warns and the incident still happened. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Relying on the worktree guard. It warns and the incident still happened.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Relying on the worktree guard. It warns and the incident still happened.

### Reusing the retired modes' host pattern: a mode with its own packet and loop host is the exact shape -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reusing the retired modes' host pattern: a mode with its own packet and loop host is the exact shape
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reusing the retired modes' host pattern: a mode with its own packet and loop host is the exact shape

### Reusing the three-generation cap as a constant for every shape. It is a policy measured against one -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reusing the three-generation cap as a constant for every shape. It is a policy measured against one
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reusing the three-generation cap as a constant for every shape. It is a policy measured against one

### Treating "graph" and "rotation" as different features. They differ by one field, the declared edge, -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating "graph" and "rotation" as different features. They differ by one field, the declared edge,
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating "graph" and "rotation" as different features. They differ by one field, the declared edge,

### Treating the deep-research YAML as the reusable substrate. Its per-iteration prompt pack, gateway -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating the deep-research YAML as the reusable substrate. Its per-iteration prompt pack, gateway
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the deep-research YAML as the reusable substrate. Its per-iteration prompt pack, gateway

### Using the graph as the universal shape. It buys dependency ordering and coverage-based stopping, and -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Using the graph as the universal shape. It buys dependency ordering and coverage-based stopping, and
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Using the graph as the universal shape. It buys dependency ordering and coverage-based stopping, and

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Proposing a new loop-spec file format before checking the goal lint. The lint already covers cap and (iteration 1)
- Reading `goal.md` as prose only. It is the linted durable directive, so any new loop-spec surface (iteration 1)
- Treating the deep-research YAML as the reusable substrate. Its per-iteration prompt pack, gateway (iteration 1)
- Reusing the retired modes' host pattern: a mode with its own packet and loop host is the exact shape (iteration 2)
- Treating "graph" and "rotation" as different features. They differ by one field, the declared edge, (iteration 2)
- Using the graph as the universal shape. It buys dependency ordering and coverage-based stopping, and (iteration 2)
- Reading the bounded packet's decision record for the five fixes. It holds two operator decisions about (iteration 3)
- Relying on the completion-evidence hook as the verification gate. It never blocks, so a loop that (iteration 3)
- Reusing the three-generation cap as a constant for every shape. It is a policy measured against one (iteration 3)
- Looking for a literal "posture" rule by that name. The behavior exists as the goal's durable-versus-log (iteration 4)
- Per-node file locks as the default. The failure was not two writers to one file; it was readers seeing a (iteration 4)
- Relying on the worktree guard. It warns and the incident still happened. (iteration 4)
- Converting `/deep:research` and `/deep:review` into presets of the new mode. Each owns a workflow YAML of (iteration 5)
- Looking for a gate that covers all eleven surfaces. None exists, and the reference says so explicitly: (iteration 5)
- Registering the dynamic mode as `lexical`. It would add the advisor projection maps and their drift (iteration 5)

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
None: this lineage's iteration budget is spent. The synthesis consolidates the ten answers, the recommendation ranking under the five-part evidence bar, the loop-spec contract and the later-phase proposal.

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Packet: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research (spec.md, plan.md, tasks.md, goal.md, graph-metadata.json).
Read-only hand-rolled corpus copied into the packet: scratch/bots-loops/ (004 area-rotation loop, 005 research fan-out plus build waves, 005-011 open-work loop).
Runtime under study: .skilled/skills/system-deep-loop/ (SKILL.md, ROUTER.md, mode-registry.json, hub-router.json, runtime/).
Decision-record neighbours: loop-architecture/001-deep-loop-innovation, 002-graph-engineering, 003-deprecate-improvement-modes, 007-bounded-re-review-loops.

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
- Started: 2026-12-10T17:34:11.800Z
