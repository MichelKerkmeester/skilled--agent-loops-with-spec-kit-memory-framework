# Iteration 4: Nesting, hand-over survival, and the shared-worktree rule

## Focus

Answer Q7 (NESTING) and Q8 (CONCURRENCY). Q7 asks how a loop inside a packet, phase child or goal records state, survives compaction and session hand-over, and closes cleanly, covering `generate-context.js`, the session-handover hooks and the goal-posture rule. Q8 asks the smallest rule that keeps scope checks honest when several workers share a worktree. Iteration 3's recommended focus named both.

## Actions Taken

1. Read the continuity ladder in the spec-kit quick reference and the continuity writer's `--full-auto` field contract, including phase-parent routing.
2. Read the session-handover protocol: note sections, `prepare`/claim/complete states, the killer, and the goal carry-over lookup.
3. Read the goal-posture rule and the goal template again for what survives a relaunch.
4. Read the deep-research packet-location rule for root, child-phase and sub-phase targets.
5. Read the decision-capture queue binding and the linked-worktree behavior.
6. Read the fan-out runner's assignment-model guard and the bots route notes on concurrent workers.
7. Read the worktree guard's child exemption and the 008 goal's `git status` scope criterion.

## Findings

1. **Packet continuity is a ladder, and the continuity writer binds to the leaf that holds the work.** Recovery reads `handover.md`, then `_memory.continuity` in `implementation-summary.md`, then the packet's spec docs. A `--full-auto` save writes `recent_action`, `next_safe_action` (96 characters, 16 words), `blockers` and `key_files` (5 items), `completion_pct` and the question lists into the leaf's `implementation-summary.md`; aimed at a phase parent it follows payload paths into one child or the parent's `last_active_child_id`, and writes nothing when paths name two children. That is the nesting rule a loop needs: state binds to the owning leaf, never to the phase parent by default. [SOURCE: .skilled/skills/system-spec-kit/references/workflows/quick-reference.md:491] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133-160]

2. **A hand-over note carries the four things a loop needs to continue, including the running worker list.** The note needs Goal, Done, Remaining work and In-flight state; In-flight state carries `Active command:` with mode and arguments and `Running workers:` as `pid <pid> log <path> collect <step>`, and a Codex note also carries `Active goal:`. A receiver reads the packet's `goal.md` before Remaining work, re-runs an Active command other than `none`, resumes the packet and runs `complete` when the work ends. That is a real continuation contract a nested loop can hook into. [SOURCE: .skilled/hooks/session-handover/handoff-protocol.md:45-55] [SOURCE: .skilled/hooks/session-handover/handoff-protocol.md:63-70]

3. **The goal itself is carried by a separate lookup, not by the handover note's prose.** `goal_packet` is the repo-relative packet whose `goal.md` holds the sender's goal, `goal_root` names the worktree when the packet exists only there, and the resolver reads the active goal record per runtime, skips a finished `goal.md`, and otherwise picks the nearest packet with an unticked criterion inside the slice budget. The goal-posture rule then makes `goal.md` the only source of goal state and forbids sending anything but the `chat_slice` at `packet_budget=ok`. A loop that invents its own run state must not pretend the goal carries it. [SOURCE: .skilled/hooks/session-handover/goal-carry-over.md:81-95,106-114] [SOURCE: AGENTS.md:143-145]

4. **Deep-loop packets are deliberately local to the target, which is what makes nesting safe.** Root specs use `{spec_folder}/research/`, child phases and sub-phases use a local packet under that target's own `research/`, and a `pt-NN` wrapper appears only when prior local content belongs to a different target. The rule exists so nested runs do not spill into ancestor roots and resume/restart stay bound to the exact target. A dynamic loop should adopt the same artifact root rule. [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-structure.md:263-265] [SOURCE: .skilled/skills/system-deep-loop/deep-research/SKILL.md:160-166]

5. **Decision capture binds to the session's working directory, not to the packet, which is the verified mechanism behind the operator's answer-recording hypothesis.** The capture README states that a linked worktree shares the primary checkout's folder: a session's hook queues answers where the session started, while its save may run in the worktree, and reads include the worktree's own older folder too. So an answer can land in the start checkout and be missed or attributed to the wrong packet unless the loop passes an explicit packet and checkout binding. The nested-loop rule is therefore to record `packet_path` and the worktree in the loop's own state, not to rely on process cwd. [SOURCE: .skilled/hooks/decision-capture/lib/README.md:88-90]

6. **The runtime has no conflict-safe parallel-write substrate: it rejects wave assignment and dependency metadata outright.** `fanout-run.cjs` defines `REJECTED: wave assignment_model requires conflict-safety substrate` and `REJECTED: wave assignment metadata requires conflict-safety substrate`, rejects `depends_on` and `touches`, and forces the flat pool. That is direct evidence that parallel writers in one worktree are not supported by the existing machinery; a dynamic loop that wants a dependency graph must schedule writes itself. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:331-390]

7. **The bots route notes record what happens when writers overlap anyway.** Cycle 01 and cycle 04 ran fix waves while review lineages were still reading, so the lineages read files mid-change; cycle 05 had two workers and the orchestrator mutating `bots.cjs` in place from `/tmp` copies in the same minutes, with each restore checked by an empty `git diff`, and the note says a later tests cycle should give each mutation run its own scratch checkout. The failures were real but contained; the note is the admission that the shared worktree made the checks unreliable. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:47,55,57]

8. **`git status` is a whole-worktree predicate, so per-file locks cannot make it honest.** The 008 goal's completion criterion is that `git status` lists changes only under `008-dynamic-loop-mode` and the phase map, which is true only when no other writer touches the worktree; an unrelated phase's edits make the check lie. The worktree guard warns a top-level session that starts in the shared checkout, but a child with `AI_SESSION_CHILD=1` exits before the sweep or warning, so worker sessions never see it. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md:84] [SOURCE: .skilled/hooks/git-worktree-guard/README.md:31-35]

9. **The smallest concurrency rule that works is "one writer per worktree at a time, and readers never count as writers".** A node declares `mutates: true|false`; mutating nodes run serially in the orchestrator's worktree or each gets an isolated worktree, while reading nodes may share. Per-file locks are insufficient because the scope check is the worktree, and a lock inside one worktree cannot hide a sibling's file from `git status`. The loop contract should default `mutates` to true when the node runs any command that writes, and refuse an undeclared concurrent writer. [INFERENCE: based on findings 6-8 and .skilled/skills/sk-git/references/worktree-workflows.md:19-32]

## Ruled Out

- Per-file locks as the isolation rule: rejected because `git status` and the scope check are worktree-wide; a lock cannot stop an unrelated file from appearing.
- Trusting the process cwd to bind state to the packet: rejected by the decision-capture worktree behavior, which queues in the start checkout while the save runs elsewhere.
- Carrying loop state only in the goal: rejected because the goal durable slice is capped and the goal carry-over deliberately carries only the packet goal, not run history.

## Dead Ends

- Looking for a conflict-safety substrate in the fan-out runtime: the explicit rejection messages and the forced flat pool show there is none, so a dynamic mode must not assume one.

## Edge Cases

- Ambiguous input: "survive compaction and session hand-over" could mean the automatic handover hook or a manual `/speckit:save`. Selected interpretation: both, because the continuity writer is the shared mechanism and the handover note is the transport.
- Contradictory evidence: the continuity writer is documented as writing the leaf, while decision capture queues at the checkout root; resolved by separating continuity state (writer-routed) from captured answers (cwd-routed).
- Missing dependencies: the operator's exact answer-recording incident is not recorded in this checkout; the mechanism that explains it is documented, so the finding is cited as mechanism evidence, not as the incident.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-spec-kit/references/workflows/quick-reference.md:491`
- `.skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js:133-160`
- `.skilled/hooks/session-handover/handoff-protocol.md:45-55,63-70`
- `.skilled/hooks/session-handover/goal-carry-over.md:81-95,106-114`
- `AGENTS.md:143-145`
- `.skilled/skills/system-spec-kit/references/structure/folder-structure.md:263-265`
- `.skilled/skills/system-deep-loop/deep-research/SKILL.md:160-166`
- `.skilled/hooks/decision-capture/lib/README.md:88-90`
- `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:331-390`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:47,55,57`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md:84`
- `.skilled/hooks/git-worktree-guard/README.md:31-35`
- `.skilled/skills/sk-git/references/worktree-workflows.md:19-32`

## Assessment

- New information ratio: 0.82
- Questions addressed: NESTING, CONCURRENCY
- Questions answered: both; Q7 has the continuity ladder, handover note and goal carry-over, Q8 has the runtime rejection and the one-writer rule.

## Reflection

- What worked and why: reading the capture queue's worktree note turned the operator's answer-recording hypothesis from anecdote into a documented mechanism with a named path rule. The fan-out rejection messages are stronger evidence than prose because they are enforced at runtime.
- What did not work and why: the exact incident is still absent from this checkout, so the finding states the mechanism and marks the incident unverified.
- What I would do differently: search the hooks for checkout-root binding before the spec docs; the hook is the producer, and the producer explains the symptom.

## Recommended Next Focus

WIRING COST and FIT: count the surfaces a new mode must touch from the mode registry, hub router, ROUTER, command metadata, advisor projections and mirrors, then name the command and decide whether research and review stay separate or become presets.
