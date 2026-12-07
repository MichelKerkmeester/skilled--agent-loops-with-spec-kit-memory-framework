# Iteration 3: Multi-bot composition under the child-write bar

## Focus

Frontier node F-1-006 (depth 1). How Temporal, GitHub Actions and agent schedulers compose steps or agents into one workflow, and how skilled bots can compose several bots into one loop while the user or the runtime does the sequencing and a bot never starts, queues, schedules or answers another bot. The node has no child slots left, so this iteration proposes no frontier children.

## Actions Taken

1. Fetched the Temporal docs on workflows, child workflows and sending signals.
2. Fetched the GitHub Actions docs on job dependencies and on triggering workflows.
3. Read OpenBot's architecture doc on `message_bot` handoffs and their caps.
4. Read the runtime's drain header, run outcome type, result ledger header, commit enqueue and the child-write refusal in the CLI.

## Findings

1. GitHub Actions composes by declaration and lets the runner sequence. `jobs.<job_id>.needs` names the jobs that must complete successfully first, and a failed or skipped job skips every job that needs it unless a condition says otherwise. No job starts another job; the dependency list is data the runner reads. [SOURCE: https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs]
2. GitHub Actions has its own form of the child-write bar. Events caused by a workflow's `GITHUB_TOKEN` "will not create a new workflow run", a rule the docs give as preventing accidental recursive runs, with one exception that lands in an approval-required state a person must release. A workflow that pushes code does not start the push workflow. [SOURCE: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow]
3. Temporal separates the orchestrator from the work. A Workflow Definition is code that defines the sequence of steps, each Activity runs once and its result is recorded in the Event History and reused on replay, and a Child Workflow has its own Event History and is governed by a Parent Close Policy. The steps do not call each other; the workflow does. Temporal's own advice is to start from a single Workflow Definition when the problem is bounded. [SOURCE: https://docs.temporal.io/workflows] [SOURCE: https://docs.temporal.io/child-workflows]
4. Temporal does allow one workflow to signal another, and OpenBot allows one Bot to reach another through `message_bot`, granted per Bot and capped by `BOT_HANDOFF_MAX_DEPTH` and `BOT_HANDOFF_MAX_PER_RUN`, because "a hop is a whole agent turn at the other end" and a fan-out wakes a machine per Bot. Both are the model skilled bots has decided against, and OpenBot's own doc states the cost that decision avoids. [SOURCE: https://docs.temporal.io/sending-messages] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:237] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:285]
5. The child-write bar already closes every path by which a bot could chain to another bot. The CLI refuses `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` to a process that carries the run marker, before any runtime work, "so a bot's own child cannot answer, run, approve, schedule or queue work for any bot". A commit made inside a run cannot chain either: the post-commit leg is `bots enqueue --git-commit`, which is the refused `enqueue` verb when the hook inherits the run marker. [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/bin/bots.cjs:2073] [SOURCE: .skilled/bin/bots.cjs:49] [INFERENCE: the hook inherits the child's environment, so the marker check at bots.cjs:2075 refuses it; not run]
6. The runtime has the one place a chain step can be taken safely: the drain. It runs on the operator side, claims each request, hands it to the runner and routes the outcome, and the runner returns a typed outcome (`completed` with the run id and the redacted final answer, `failed`, `refused` or `awaiting-decision`). Each run also ends on exactly one result event stored under an idempotency key. A "next step" enqueued by the drain on a `completed` outcome, keyed by the finished run's id, is the runtime sequencing, and no bot touches the queue. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:259] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:5]
7. Three composition forms fit under the bar, in rising cost. First, the operator sequences: a shell line or CI job runs `bots run reviewer` then `bots run fixer`, which works today because the exit code tells a completed run from a failed one. Second, artifact hand-off: bot A writes a file or commit, and bot B is a cron bot whose `precheck` skips the run until that artifact exists, which also works today and needs only a recipe. Third, a declared chain the drain follows, the `needs` model, which needs new code. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:388] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:39] [INFERENCE: based on findings 1, 3 and 6]
8. A declared chain needs a home outside BOT.md and outside a bot's write reach. `bots/config.json` refuses unknown top-level keys and BOT.md refuses unknown frontmatter keys, so a chain is a new file kind (for example `bots/workflows/<id>.json` naming ordered steps, each a bot id with a `needs` list) or a new known key. It must be covered by the same operator approval as a definition, because an unattended run only runs a definition and config whose hashes an operator approved; otherwise a write-capable bot could edit the chain file and choose its own successor, which is the bar broken by another route. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:97] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:167] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7] [INFERENCE: chain approval follows from the existing approved-hash rule]
9. A chain must be a bounded line or DAG, not a loop the runtime spins. The worked "review loop" is safest as review, then fix, then a stop that waits for the next outside event (the task moving back to code review), so each pass is started by an event a person or provider caused. That keeps the property GitHub gets from the `GITHUB_TOKEN` rule: nothing a bot does can start more bot work without an outside cause. A step cap per chain run and a refusal to enqueue a step whose bot is already in the chain's history give the same guard Temporal and OpenBot express as depth caps. [INFERENCE: based on findings 2 and 4 and .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:44]

## Questions Answered

- How do Temporal, GitHub Actions and agent schedulers compose several steps or agents into one workflow, and how can skilled bots compose several bots into one loop while the child-write bar stays, so that the user or the runtime sequences the steps and a bot never starts, queues, schedules or answers another bot?

## Questions Remaining

- How a later step reads an earlier step's result without a bot answering a bot: the request's `prompt` field can carry rendered facts, but whether a prior run's answer may be rendered into it needs a redaction and size rule.
- The three areas no frontier node of this lineage names: the create-workflow command, hub and advisor routing, and the `/doctor:bots` workflow checks.

## Ruled Out

- Bot-to-bot messaging with depth caps, as OpenBot's `message_bot`: it is the thing the child-write bar forbids, and OpenBot's own doc names its cost.
- Chaining through a bot's commit and the post-commit hook: the hook's `enqueue` is refused inside a run.
- A chain file a bot can edit without re-approval: it would let a bot pick its successor.

## Dead Ends

- "Agent schedulers" as a web source: no single product doc was fetched for it this iteration; OpenBot's handoff design in the context tree stood in as the agent-scheduler comparison.

## Edge Cases

- Ambiguous input: "one loop" was read as a repeated review and fix cycle driven by outside events, not a runtime-internal loop.
- Contradictory evidence: Temporal both centralises orchestration in the workflow and allows workflow-to-workflow signals. Both are cited; the first is the model that fits the bar.
- Missing dependencies: no agent-scheduler product doc; OpenBot's architecture doc used instead.
- Partial success: finding 5's post-commit refusal is inferred from the code path and was not run.

## Sources Consulted

- https://docs.temporal.io/workflows
- https://docs.temporal.io/child-workflows
- https://docs.temporal.io/sending-messages
- https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs
- https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow
- specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:237
- .skilled/bin/bots.cjs:2073
- .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:259
- .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:5
- .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:97

## Assessment

- New information ratio: 0.83
- Questions addressed: the F-1-006 frontier question
- Questions answered: the F-1-006 frontier question

## Reflection

- What worked and why: looking for each product's recursion guard, not only its composition feature, produced the strongest evidence, because GitHub's `GITHUB_TOKEN` rule is the child-write bar under another name.
- What did not work and why: the Temporal child-workflow page extracted poorly from HTML, so less of it could be quoted than planned.
- What I would do differently: fetch the Markdown form of a doc page when the site offers one.

## Recommended Next Focus

All three dealt frontier nodes are answered. Use iteration 4 on the authoring and routing areas the topic names and no node of this lineage covers: whether make-a-workflow should be a new command or an extension of `/bots:author`, and how the hub registry, its modes and the skill advisor route such a request. Use iteration 5 on what `/doctor:bots` checks today and what it should check for event triggers, recipes and chains.
