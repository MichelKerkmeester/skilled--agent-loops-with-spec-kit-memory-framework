# Iteration 3: Bounding fixes applied to an invented shape, and who verifies a node

## Focus

Answered research questions 5 (bounding) and 6 (verification ownership). Question 5's test is
specific: take each fix that the bounded re-review packet built for a known loop shape, and ask whether
it still holds when the shape is invented per run. Question 6's test is the observed defect pattern,
where a worker reports complete while a defect remains.

## Actions Taken

1. Read the bounded re-review parent problem statement, its child phase descriptions and its decision
   record.
2. Read the completion-evidence hook across its runtime adapters.
3. Re-read the goal two-completion-gate rule from iteration 1 for the verification vocabulary.
4. Located the evidence-item structure the bots combined synthesis used for each accepted item.

## Findings

1. The failure set the bounded packet was built from is named in one paragraph: a review remediation
   loop ran 25 rounds without reaching 0 active P0 and 0 active P1, nothing in the stack capped review
   generations, the goal linter could not reject an uncapped review-until-clean rule, later rounds
   reviewed the packet's own round records, a finished reviewer lineage that hangs was killed by hand
   and its findings marked untrusted, and the single-executor path let a child stop at Gate 3 and write
   nothing. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md:62]
2. The fixes are one child phase each, and each is stated as a behavior rather than a mechanism: the
   linter exits 1 on an uncapped goal loop, the review merge groups rows into one stable identity and
   reports distinct active counts, `--rereview` turns review-until-clean into numbered generations
   capped at three and scoped to what changed plus the prior P0 and P1 findings, a first review sweeps
   the docs that describe what the packet changed into scope and records why, and the fan-out runner
   ends a lineage that finished synthesis and wrote its report but did not exit.
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/002-blocking-goal-loop-lint/spec.md:5]
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/spec.md:5]
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode/spec.md:5]
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/spec.md:5]
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/spec.md:5]
3. Four of those five fixes are shape-independent and one is not. The round cap, the no-progress exit,
   the scope rule and the lineage reap all bind to a round or a process, so an invented shape inherits
   them. Stable finding identity binds to a finding row, which an invented shape may not have at all.
   [INFERENCE: based on finding 2 and the shape analysis in iteration 2]
4. The cap the packet chose is a number, not a policy: three generations, scoped to what changed plus
   the prior P0 and P1 findings. A run whose shape carries a different cycle meaning cannot reuse three
   without re-deriving the scope it measures against.
   [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode/spec.md:5]
5. Lint coverage is now two-stage: the shipped goal linter rejects an uncapped review-until-clean rule,
   and the research in that packet exists because the linter could not yet do so. The remaining gap is
   trigger coverage, not rule absence: a rotation or graph loop phrased without a repeat word and a
   clean target still passes. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md:62]
   [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:61]
6. A completion-evidence surface already exists for every runtime and checks the same evidence packet
   work needs: it detects a completion claim in the last 160 characters of a reply, then runs
   `check-completion.sh` against `tasks.md` and advises on an incomplete P0 or P1 item, a missing
   priority, missing evidence or unmet acceptance criteria.
   [SOURCE: .skilled/hooks/completion-evidence/README.md:47]
   [SOURCE: .skilled/hooks/completion-evidence/README.md:49]
7. That surface is advisory only by design: the completion path never blocks a turn, and every adapter
   either warns on stderr or drops the advice into the next turn's context.
   [SOURCE: .skilled/hooks/completion-evidence/README.md:78]
8. The advisory's blind spot for a loop is its trigger. It reads the model's own reply text, so it
   judges the sentence a worker wrote, not the artifact the worker changed. A worker that writes "done"
   and edits nothing produces one advisory at most, and a loop that then trusts the claim records a
   closed node over an unchanged file. [INFERENCE: based on findings 6 and 7]
9. The packet layer already has a blocking gate that the hook path lacks: the checklist gate blocks when
   a P0 or P1 item is incomplete, an item carries no priority tag, or a completed P0 or P1 item cites no
   evidence, and the closure gate blocks while any criterion is `Unmet`. Those two are what an
   orchestrator can run without trusting prose.
   [SOURCE: .skilled/skills/system-spec-kit/SKILL.md:121]
10. The hand-rolled synthesis already demanded per-item proof in a fixed four-part shape: evidence, why
    the guard misses it, the smallest change, and provenance naming which orchestrator verified it.
    [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/combined-synthesis.md:110]
    [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/combined-synthesis.md:114]
11. The parent spec states the Gate 3 stop as its own gap, which is the concrete worker-side version of
    the same defect: the child stopped at the approval gate and wrote nothing.
    [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md:87]

## Questions Answered

- BOUNDING: answered. The round cap, the no-progress exit, the scope rule and the lineage reap transfer
  to an invented shape because they bind to a round or a process. Stable finding identity transfers only
  when the shape emits finding rows, so it must be made conditional rather than assumed.
- VERIFICATION OWNERSHIP: answered. The pieces exist and are wired to the wrong trust level: the
  completion-evidence hook is advisory everywhere, while the packet's checklist and closure gates
  already block on missing evidence. A loop can make verification the default by closing a node only
  through the blocking gates, not through the worker's sentence.

## Questions Remaining

Contract detail (executor per node, per-round verify), nesting, concurrency, wiring cost, fit.

## Ruled Out

- Reusing the three-generation cap as a constant for every shape. It is a policy measured against one
  scope definition, so a different shape needs its own cap and its own scope.
- Relying on the completion-evidence hook as the verification gate. It never blocks, so a loop that
  trusts it records unverified closures.

## Dead Ends

- Reading the bounded packet's decision record for the five fixes. It holds two operator decisions about
  resuming a merge, not the fix list; the fix list lives in the child specs.

## Edge Cases

- Ambiguous input: "verification ownership" could mean who runs the check or who owns its verdict.
  Answered both, because the observed defect needs the second and the mechanism question needs the first.
- Contradictory evidence: the completion hook exists and is described as evidence checking, yet it never
  blocks. Both sides are recorded (findings 6 and 7) rather than collapsed.
- Missing dependencies: the bots build program's worker-by-worker log is not in the copied corpus, so
  the specific re-queue defect is taken from the operator's brief and marked as such, not claimed as a
  repository citation.
- Partial success: one intended source (the build-wave logs) is absent; the iteration still answers both
  questions from the packet rules and the hook source.

## Sources Consulted

- specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md:62,87
- specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/decision-record.md:33-40
- specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/002..006 child specs (descriptions)
- .skilled/hooks/completion-evidence/README.md:40-80
- .skilled/skills/system-spec-kit/SKILL.md:115-125
- .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:61
- specs/.../001-research/scratch/bots-loops/005/combined-synthesis.md:110-114

## Assessment

- New information ratio: 0.88
- Questions addressed: BOUNDING, VERIFICATION OWNERSHIP
- Questions answered: BOUNDING, VERIFICATION OWNERSHIP

## Reflection

- What worked and why: reading the parent problem statement first gave the whole failure set in one
  paragraph, which made the child specs readable as fixes rather than as features. The completion-evidence
  README then answered ownership with one sentence about blocking.
- What did not work and why: a grep for worker and re-queue evidence in the copied corpus returned
  nothing, because the build-wave logs were not copied. One call spent, and the point is now recorded as
  an operator-provided observation rather than a repository citation.
- What I would do differently: check the corpus index (the README) before searching inside it for a file
  that is not there.

## Recommended Next Focus

NESTING plus CONCURRENCY: read the session-handover hook, the continuity writer's contract, the goal
posture rule and the write-set conflict graph, then state the smallest concurrency rule from the
shared-worktree scope-check failure.

## INFERENCE

- INFERENCE-3 (bounding): make the bound a field of the loop spec, not a constant of the mode. Each run
  declares its round cap, its scope predicate and its no-progress exit in the same durable place, and the
  existing goal lint is widened to require those three for any declared loop shape.
  [INFERENCE: based on findings 1 to 5]
- INFERENCE-4 (verification): a node closes only when the blocking gates pass on disk, and the worker's
  reply is never the evidence. Concretely, the node-close step runs the same evaluator the
  completion-evidence hook runs, but treats a failure as a refused close rather than an advisory.
  [INFERENCE: based on findings 6 to 10]
