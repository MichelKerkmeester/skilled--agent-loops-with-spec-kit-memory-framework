# Iteration 4: Nesting and rewriting state across a hand-over, and the smallest concurrency rule

## Focus

Answered research questions 7 (nesting) and 8 (concurrency). The shared question is where a loop's state
lives when more than one thing is running: a compaction, a hand-over, or a second worker in the same
checkout.

## Actions Taken

1. Read the goal hook contract: how a session binds to a packet, how goal state is scoped, and where its
   state directory is.
2. Read the session-handover contract for the compaction path.
3. Traced the continuity contract through a packet document's `_memory.continuity` block and the save
   entry point.
4. Read the recorded shared-worktree incident, the worktree guard scope, and the loop's own single-writer
   lock.
5. Confirmed a write-set conflict graph already exists as a runtime library.

## Findings

1. A packet-bound session record points to a packet, and the goal core reads the current `goal.md` before
   it renders a brief; a bound session whose file is missing gets no brief rather than a stale one.
   [SOURCE: .skilled/hooks/goal/README.md:33]
2. Goal state is keyed by a hash of workspace, runtime and session identity, and its default state
   directory is the repository's own state path. That is the mechanism behind answers landing in an
   unrelated packet: a hook that resolves the workspace from the session's start checkout writes its
   record there, not in the packet the work belongs to.
   [SOURCE: .skilled/hooks/goal/README.md:37]
   [SOURCE: .skilled/hooks/goal/lib/goal-core.cjs:231]
3. Compaction already has a contract: the hand-over hook nudges a session near its configured context
   threshold to write a handoff note and prepare a relaunch record, a matching runtime event arms that
   record, and a current record lets the loop start a fresh session with a claim seed.
   [SOURCE: .skilled/hooks/session-handover/README.md:19]
4. Continuity is a document contract, not a hook side effect: packet documents carry a `_memory.continuity`
   block holding packet pointer, recent action, next safe action, blockers and key files, and the save path
   is `generate-context.js` through `/speckit:save`.
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/decision-record.md:9]
   [SOURCE: .skilled/skills/system-spec-kit/SKILL.md:144]
5. The three nesting surfaces already exist and differ only in what closes them: a packet closes on the
   checklist and closure gates, a phase child closes on its handoff criteria, and a goal closes when its
   completion criteria resolve. A loop that names its closing surface inherits the rest.
   [SOURCE: .skilled/skills/system-spec-kit/SKILL.md:106]
   [SOURCE: specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:31]
   [INFERENCE: from the three surfaces' own closing rules]
6. The shared-worktree failure is recorded with its mechanism, not just its symptom: the first fix wave ran
   while two reviewer lineages were still reviewing, so those two read some files mid-change; containment
   reported such edits and reverted nothing, and both lineages completed.
   [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/004/cycles.md:47]
7. The worktree guard is a warning, not a barrier: it warns when a top-level session starts in the shared
   checkout, which is the exact condition that produced finding 6.
   [SOURCE: .skilled/hooks/git-worktree-guard/README.md:21]
8. The loop already owns a single-writer primitive per packet: an advisory lock with a TTL and a heartbeat
   refresh before and after every dispatch, and the dispatch fails closed when the refresh reports the lock
   is lost. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:222]
   [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:531]
   [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:245]
9. A write-set conflict graph already exists as a library: it canonicalizes resource identities and derives
   a deterministic schedule from the graph, which is the implementation a per-node file rule would need and
   does not have to be written. [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/write-set-conflict-graph/graph.ts:23]

## Questions Answered

- NESTING: answered. State is safe across compaction and hand-over because two contracts already exist
  (the hand-over note plus relaunch record, and the `_memory.continuity` document block), and because goal
  state is scoped to a workspace rather than to a session alone. The nesting bug is not a missing mechanism
  but a wrong scope: state goes to the checkout the session started in.
- CONCURRENCY: answered at rule level. The smallest honest rule is one writer per worktree, because every
  check that lied was checkout-scoped.

## Questions Remaining

Contract detail (executor per node, per-round verify), wiring cost, fit, and the verification of the
remaining operator hypotheses.

## Ruled Out

- Per-node file locks as the default. The failure was not two writers to one file; it was readers seeing a
  checkout mid-change, which a per-file lock does not prevent.
- Relying on the worktree guard. It warns and the incident still happened.

## Dead Ends

- Looking for a literal "posture" rule by that name. The behavior exists as the goal's durable-versus-log
  split and the packet-bound brief, not as a named rule.

## Edge Cases

- Ambiguous input: "goal posture rule" has no literal match in the tree. Taken as the rule that a goal's
  durable directive is read fresh on every turn while the log stays volatile, and recorded as such.
- Contradictory evidence: the loop is designed single-writer per packet (finding 8), yet the observed run
  put several writers in one checkout (finding 6). Both are recorded: the lock protects a packet's state
  files, not the source tree.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/hooks/goal/README.md:20-42
- .skilled/hooks/goal/lib/goal-core.cjs:212-245
- .skilled/hooks/session-handover/README.md:17-45
- .skilled/hooks/git-worktree-guard/README.md:15-30
- .skilled/skills/system-spec-kit/SKILL.md:100-150
- .skilled/commands/deep/assets/deep-research.yaml:222,245,527-545
- .skilled/skills/system-deep-loop/runtime/lib/write-set-conflict-graph/graph.ts:1-40
- specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/decision-record.md:9-32
- specs/system-deep-loop/loop-architecture/003-deprecate-improvement-modes/001-removal-research/spec.md:31
- specs/.../001-research/scratch/bots-loops/004/cycles.md:47

## Assessment

- New information ratio: 0.86
- Questions addressed: NESTING, CONCURRENCY
- Questions answered: NESTING, CONCURRENCY

## Reflection

- What worked and why: reading the hook READMEs rather than the hook code gave the contract in one
  paragraph each, and the recorded incident in `cycles.md` supplied the failure that the rule must prevent.
- What did not work and why: searching for the word "posture" returned nothing across the hooks and goal
  skill, because the operator's phrase names a behavior the tree does not label. Recording the reading and
  moving on was cheaper than continuing to search.
- What I would do differently: for the last iteration, verify each remaining operator hypothesis with one
  targeted read rather than a broad sweep, since a wrong hypothesis costs more than an unverified one.

## Recommended Next Focus

WIRING COST plus FIT: read the routing contract in the create-skill parent reference and the command
metadata, count the minimum honest set of files, then name the command and modes and decide whether research
and review become presets.

## INFERENCE

- INFERENCE-5 (nesting): bind loop state to the packet path, not to the session workspace. The goal core
  already has the scoping machinery; the loop only has to pass the packet as the scope root so a session
  started elsewhere cannot write its record into another checkout.
  [INFERENCE: based on findings 1, 2 and 4]
- INFERENCE-6 (concurrency): one writer per worktree, parallel nodes only across worktrees, and a refused
  dispatch when two active nodes name the same worktree and intersecting paths. The write-set graph already
  computes the intersection; the missing part is the refusal.
  [INFERENCE: based on findings 6, 7, 8 and 9]
