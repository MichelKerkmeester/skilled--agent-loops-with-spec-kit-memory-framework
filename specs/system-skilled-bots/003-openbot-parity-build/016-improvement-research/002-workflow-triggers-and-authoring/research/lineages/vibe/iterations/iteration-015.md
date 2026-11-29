# Iteration 15: Calibrating the ranked opportunity table

## Focus

The ranked opportunity table itself: how to calibrate Value against Cost for each of the seven areas, which plan seeds are phase-shaped, and which opportunities should be dropped because the evidence does not support them.

The FRONTIER block printed nothing for this focus, so this iteration proposes no follow-up nodes.

## Actions Taken

1. Read the phase packet's file shape from the 002 folder and a sibling phase.
2. Read the parent's phase numbering from the `003-openbot-parity-build` folder.
3. Read the acceptance-criteria frontmatter and its met/waived/superseded contract.
4. Re-read the three anchors that bound what an opportunity may propose.

## Findings

1. A phase packet carries eight files plus `scratch/`, and the four that carry the work are `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md`, so a plan seed that names files must name those four before it names any product file. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md:1]

2. The parent's phases run from `001-activity-and-actor` to `017-user-and-install-guides`, so a new phase takes the next free number above 017 and a seed that names a phase must name a number rather than a topic. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/]

3. An acceptance criterion is met, waived by a decision record, or superseded by one, so a plan seed's first acceptance check must be a criterion a command can settle rather than a judgement a reader has to make. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md:2]

4. Cost calibrates to three shapes: S touches one file family and adds no new invariant id, M adds a new invariant id family or a new hub mode, and L adds a new execution model. [INFERENCE: derived from the 31-id invariant list and the four-mode registry, which are the two places a change becomes structural]

5. Value calibrates to the worked case: High means a ClickUp code review status loop becomes possible, Medium means it becomes cheaper or safer, and Low means it becomes better documented. [INFERENCE: derived from the research topic's worked case being the acceptance test for the whole phase]

6. Three opportunity shapes must be dropped because the evidence refuses them: a hosted webhook receiver (the only receiver binds `127.0.0.1`), a sub-fifteen-minute poller (the floor is 900 seconds), and any bot-to-bot step (ten verbs are refused for a child). [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] [SOURCE: .skilled/bin/bots.cjs:211]

7. The cheapest High-value opportunities are the ones that compose mechanisms that already exist — the precheck gate, the skills channel and the lease — because a workflow that composes them adds no runtime code at all. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:40]

8. The most expensive opportunity is a webhook trigger kind, because it needs a receiver, a signature verifier, a dedupe key, a replay window and a tunnel: five mechanisms where the runtime has one. [INFERENCE: derived from iteration 11's three-provider comparison and the localhost binding]

9. A plan seed is a compressed phase spec rather than a task: it names the phase scope, the files it touches and its first acceptance check, which is the same three things a phase's `spec.md`, `plan.md` and `acceptance-criteria.md` carry in full. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md:1]

## Ruled Out

- Ranking by value alone: the three dropped shapes are all high-value in the abstract and all impossible in this runtime, so a value-only ranking would put them at the top.
- Ranking by cost alone: the cheapest opportunities are documentation edits, which would rank first and deliver nothing the worked case needs.
- Giving a plan seed a task list: a seed that enumerated tasks would duplicate `tasks.md` and would be stale the moment the phase started.

## Dead Ends

- Looking for a scoring rubric in the repo: there is none, and the absence means the Value and Cost columns are this research's own judgement and must be defended in the Evidence cell rather than cited to a rule.
- Looking for a phase number reserved for workflow work: none is reserved, so the seed has to propose a number and accept that the operator may renumber it.

## Edge Cases

- Ambiguous input: "calibrate Value against Cost" could mean a numeric score or a two-column judgement. Selected interpretation: the two-column judgement the table's own header requires, because a numeric score would need a rubric the repo does not have. Deferred: whether a future phase should add one.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md:1
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md:2
- specs/system-skilled-bots/003-openbot-parity-build/
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45
- .skilled/bin/bots.cjs:211
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:40

## Assessment

- New information ratio: 0.67
- Questions addressed: How to calibrate Value against Cost, which plan seeds are phase-shaped, and which opportunities to drop.
- Questions answered: How to calibrate Value against Cost, which plan seeds are phase-shaped, and which opportunities to drop.

## Reflection

- What worked and why: reading the phase packet's own file shape before writing any seed made the seed format concrete, because the seed is a compression of files that already exist rather than an invention. Reading the acceptance-criteria contract turned "first acceptance check" from a phrase into a constraint: it must be command-settleable.
- What did not work and why: the Value and Cost calibrations are inferences, not citations, because the repo has no rubric. That is the honest state and the table must carry the inference marker rather than a false citation.
- What I would do differently: read the phase shape in iteration 1 rather than iteration 15, since every plan seed in the synthesis depends on it.

## Recommended Next Focus

Synthesis: assemble the ranked table from the fifteen iterations' evidence, name the eliminated alternatives and the divergence map, and record the convergence report.
