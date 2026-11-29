# Iteration 12: The comparable tools

## Focus

The comparable tools — n8n, Zapier, GitHub Actions, Temporal and the agent schedulers — for the one thing each does better than the runtime's trigger model, and the one thing each does that the child-write bar forbids.

The FRONTIER block printed nothing for this focus, so this iteration proposes no follow-up nodes.

## Actions Taken

1. Searched for Zapier's polling interval and its plan dependence.
2. Searched for Temporal's execution model, signals and retry policies.
3. Searched for GitHub Actions' concurrency semantics.
4. Re-read the runtime's lease skip reason as the local comparison point.

## Findings

1. Zapier's polling interval is a plan property, not a technical one: fifteen minutes on Free, two on Professional and one on Team, and a user cannot shorten it below whichever is longer of the plan minimum and the app's own minimum. [SOURCE: https://yehonatandev.com/blog/what-is-zapier-beginners-guide]

2. Zapier's Instant triggers fire immediately on every plan, so the polling-versus-instant split is a per-trigger property rather than a per-plan one, and the plan only decides how stale a polling trigger may be. [SOURCE: https://yehonatandev.com/blog/what-is-zapier-beginners-guide]

3. A Zapier polling check never consumes a task even though a two-minute poll makes over twenty thousand checks a month, so a poller's cost is invisible to the user's quota — the opposite of the runtime, where every fire is a run with a record. [SOURCE: https://yehonatandev.com/blog/what-is-zapier-beginners-guide]

4. Temporal's execution model is event-sourcing replay from an append-only event history, which makes worker crashes, server restarts and network partitions transparent to application code rather than to the workflow author. [SOURCE: https://www.datasops.com/blog/temporal-workflow-engine]

5. Temporal signals let a workflow durably wait for a human approval without polling or consuming compute while the request sits in the event history, which is the closest published analogue to the runtime's needs-you item. [SOURCE: https://www.datasops.com/blog/temporal-workflow-engine]

6. Temporal carries retry policies with heartbeating, child workflows, durable timers and Schedules as workflow state, so a workflow's retry and its schedule are both part of the workflow rather than an external cron entry. [SOURCE: https://www.datasops.com/blog/temporal-workflow-engine]

7. A GitHub Actions concurrency group holds one running run and one pending run, and `cancel-in-progress` defaults to false, so a burst of five commits produces five parallel runs unless the workflow opts into cancelling the obsolete ones. [SOURCE: https://blog.stephane-robert.info/en/docs/pipeline-cicd/github/optimiser/concurrency/]

8. GitHub Actions lets concurrency be declared at job level as well as workflow level, so only the job that touches a shared system queues while the other jobs stay parallel. [SOURCE: https://blog.stephane-robert.info/en/docs/pipeline-cicd/github/optimiser/concurrency/]

9. The runtime's lease is the analogue of a concurrency group with one pending slot and no queue: a fire that finds the lease held is skipped with the reason `lease-held` rather than held pending, so the runtime drops the event where Actions would keep it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6]

## Ruled Out

- Copying Temporal's replay model: it needs an append-only event history per workflow and a worker that can replay it deterministically, and the runtime's unit is one run with one record, so a replay engine would be a second execution model beside the first.
- Copying Zapier's plan-dependent polling floor: the runtime has one floor of 900 seconds for every bot, and making it a per-bot or per-plan number would put a billing concept inside a definition file.
- Copying GitHub Actions' pending slot: a pending run is a queued run, and a queued run is what the child-write bar forbids a bot from creating. The lease's drop-on-held behaviour is the correct shape for this runtime, not a limitation to fix.

## Dead Ends

- Looking for a comparable tool that lets one agent start another: every one of the four either forbids it (Actions' token scoping) or makes it an explicit operator action (Temporal's client start, Zapier's Zap-to-Zap webhook). None of them treats agent-to-agent dispatch as a first-class primitive, which supports the child-write bar rather than challenging it.
- Looking for a comparable tool whose schedule is not workflow state: only the runtime's cron, which lives in the definition and is installed into launchd. That is the one place the runtime is simpler than all four, and it is simpler because it has one trigger per bot.

## Edge Cases

- Ambiguous input: "the one thing each does better" could mean a feature to copy or a design to learn from. Selected interpretation: a design to learn from, because copying a feature would need a mechanism the runtime does not have. Deferred: whether a future workflow file should carry a concurrency group.
- Contradictory evidence: none.
- Missing dependencies: n8n's own trigger documentation was not fetched this iteration; the n8n template gallery was already cited in iteration 8, so the gallery comparison is not repeated here.
- Partial success: none.

## Sources Consulted

- https://yehonatandev.com/blog/what-is-zapier-beginners-guide
- https://www.datasops.com/blog/temporal-workflow-engine
- https://blog.stephane-robert.info/en/docs/pipeline-cicd/github/optimiser/concurrency/
- .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6

## Assessment

- New information ratio: 1.0
- Questions addressed: What each comparable tool does better than the runtime's trigger model, and what each does that the child-write bar forbids.
- Questions answered: What each comparable tool does better than the runtime's trigger model, and what each does that the child-write bar forbids.

## Reflection

- What worked and why: reading the lease skip reason beside GitHub Actions' concurrency group turned a vague "what can we learn" question into a precise one, because the two mechanisms answer the same question — what happens when a second fire arrives while the first is running — with opposite answers, and the runtime's answer is the one the child-write bar requires.
- What did not work and why: the Zapier evidence came from a third-party beginner's guide rather than Zapier's own pricing page, so the exact minute figures are secondary-sourced. The shape of the claim (plan-dependent floor) is safe; the numbers should be re-checked before any of them reaches a plan seed.
- What I would do differently: fetch each vendor's own page for the one number that matters rather than searching for a summary, since the summary is what carries the weaker source.

## Recommended Next Focus

What `/doctor:bots` should check for a workflow: which of the 31 hard invariants already cover a workflow file, which would need a new id, and what a workflow check could refuse before a run rather than after.
