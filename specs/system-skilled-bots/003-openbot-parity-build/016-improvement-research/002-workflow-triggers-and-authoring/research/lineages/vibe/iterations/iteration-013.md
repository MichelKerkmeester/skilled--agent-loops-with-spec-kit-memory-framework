# Iteration 13: What `/doctor:bots` should check for a workflow

## Focus

What `/doctor:bots` should check for a workflow: which of the 31 hard invariants already cover a workflow file, which would need a new id, and what a workflow check could refuse before a run rather than after.

The FRONTIER block printed nothing for this focus, so this iteration proposes no follow-up nodes.

## Actions Taken

1. Read the `HARD_INVARIANTS` list and its naming comment in `bot-check.cjs`.
2. Read the `ADVISORY_INVARIANTS` list and its comment.
3. Read the `/doctor:bots` router's contract and owned assets.
4. Cross-checked the routine-shape invariants against iteration 10's reading of `renderTrigger`.

## Findings

1. Correction to iteration 10: `definition.routine-starts-multiple` is a hard invariant, so a routine that lists several starts is refused outright rather than silently reduced to its first. Iteration 10 read `renderTrigger`'s `starts[0]` without the checker that guarantees there is at most one start, and its claim that a second start is "silently inert" is wrong. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162]

2. The checker enumerates 31 hard invariant ids, and its comment states the naming rule that keeps the list honest: a parse or config refusal reports as `definition.<reason>` or `config.<reason>`, a cron refusal reports under the translator's own id, so every refusal the runtime can return is named even when it is not listed. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:34]

3. Nine of the 31 are trigger- or routine-shape checks — `definition.routine-trigger-conflict`, `definition.routine-tell-with-targets`, `definition.routine-starts-empty`, `definition.routine-starts-multiple-cron`, `definition.routine-starts-cron-not-first`, `definition.routine-starts-multiple`, `definition.routine-until-check-without-outcome`, `definition.routine-until-shell-metacharacters` and `routine-floor-15-minutes` — which is the precedent a workflow check would follow: shape checks live in the same list as the definition checks rather than in a second checker. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]

4. `ADVISORY_INVARIANTS` is empty, and the comment explains why: a folder whose name differs from its id is a hard failure because the runner and the installer both refuse that definition, so `--strict` currently changes nothing. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79]

5. `executor-kind-native` is a hard invariant, so the template's refusal of the `native` executor is enforced by the checker rather than only documented in the template. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]

6. `isolation-undeclared` and `worktree-shared-paths-unresolved` are hard invariants, so isolation is mandatory and a worktree bot's shared paths must resolve before the bot is accepted. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]

7. `skills-unknown`, `skills-too-large` and `skills-over-budget` are the three skills checks, matching the 16384-byte per-skill and 20480-byte list caps the template documents. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:38]

8. `/doctor:bots` is a read-only router that runs the checker once over a repository's `bots/` folder and names each failed invariant, and it explicitly must not edit a `BOT.md` because the `bots-author` mode owns every edit. [SOURCE: .skilled/commands/doctor/bots.md:1] [SOURCE: .skilled/commands/doctor/bots.md:20]

9. `reserved-id` and `posture-unhonorable` are hard invariants, so a workflow file that named a reserved id or an unhonorable posture would be refused by the same checker with no new machinery. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]

## Ruled Out

- A second checker for workflow files: the existing checker already carries nine trigger-shape invariants beside the definition ones, so a workflow check belongs in `HARD_INVARIANTS` as a new `workflow.*` family rather than in a parallel script.
- Making a workflow check advisory: `ADVISORY_INVARIANTS` is empty by design and `--strict` is therefore a no-op today, so an advisory workflow check would be invisible in the default run and would not gate anything.
- Checking a workflow at run time instead of at check time: the checker's whole value is that it refuses before a run, and a workflow that only failed at dispatch would have already spent a run record.

## Dead Ends

- Looking for an existing workflow invariant id: there is none, and the absence is the finding. A workflow file today would be read by nothing, which means a malformed one would fail at dispatch rather than at check.
- Looking for a `--strict` behaviour that differs from the default: with an empty advisory list the two runs are identical, so any claim that `--strict` catches more is false until an advisory id exists.

## Edge Cases

- Contradictory evidence: iteration 10's finding 5 and this iteration's finding 1 disagree about whether a second start is inert or refused. Resolved in favour of this iteration, because the invariant id is a checker rule and the checker runs before the installer; iteration 10's reading was of the renderer alone.
- Ambiguous input: "what should `/doctor:bots` check" could mean new checks or a new command. Selected interpretation: new checks in the existing command, because the router already owns the presentation and the checker. Deferred: whether a workflow check needs its own presentation block.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:34
- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40
- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:38
- .skilled/commands/doctor/bots.md:1
- .skilled/commands/doctor/bots.md:20

## Assessment

- New information ratio: 1.0
- Questions addressed: Which existing invariants cover a workflow file, which need a new id, and what a workflow check could refuse before a run.
- Questions answered: Which existing invariants cover a workflow file, which need a new id, and what a workflow check could refuse before a run.

## Reflection

- What worked and why: reading the invariant list as a whole rather than grepping for one id exposed both the nine trigger-shape checks and the empty advisory list, and it also caught a wrong finding from iteration 10. A list read end to end is a better contradiction detector than a targeted grep.
- What did not work and why: iteration 10 trusted a renderer's comment about who reads its output without checking the checker that runs first. The root cause is reading one layer of a two-layer guarantee.
- What I would do differently: when a function's comment names its callers, read the caller that validates rather than only the caller that consumes.

## Recommended Next Focus

How the hub, its four modes and the skill advisor should route a make-a-workflow request: whether a fifth mode is needed, which keywords the advisor should anchor on, and what the router should refuse.
