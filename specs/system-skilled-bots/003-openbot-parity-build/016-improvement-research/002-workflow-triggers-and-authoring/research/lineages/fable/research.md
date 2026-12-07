---
title: "Research: event-driven loops and multi-bot workflows for skilled bots (lineage fable)"
description: "Synthesis of five iterations on webhook triggers, recipe galleries and multi-bot composition under the child-write bar, with a ranked opportunity table."
---

# Research: event-driven loops and multi-bot workflows for skilled bots

Lineage `fable` of a two-lineage fan-out. It was dealt three of the six seeded frontier nodes: F-1-002 (webhook models), F-1-004 (templates and recipe galleries) and F-1-006 (multi-bot composition). The other three (event intake path, the create-workflow command, hub routing and the doctor) belong to the sibling lineage, so this document covers them only where this lineage's evidence bears on them.

## 1. METADATA

- Session: `fanout-fable-1795969355802-xq63ou`, generation 1
- Date: 2026-11-29
- Iterations: 5 of 5 (stop policy max-iterations)
- Executor: cli-claude-code, model claude-fable-5-2
- Worked case: a code review loop that starts when a ClickUp task moves to a code review status
- Frozen and not reopened: decisions D1 to D6 (no desktop app, no research skip list, no browser computer per bot), and the child-write bar

## 2. INVESTIGATION REPORT

Method: each iteration read the runtime first, then the comparable product docs, then tested the resulting design against the code that would have to accept it. Iterations 1 to 3 answered the three dealt questions. Iterations 4 and 5 took a second angle on the same nodes, which settled two claims the first pass had left unverified and corrected one.

Sources: the `bots` CLI and the runtime library, the BOT.md template, the hub registry, the definition checker, the OpenBot context tree, and the public docs of ClickUp, GitHub, Linear, n8n, Zapier, Temporal, CrewAI and Claude Code scheduled tasks. Full findings with every citation are in `iterations/iteration-001.md` to `iterations/iteration-005.md`.

## 3. EXECUTIVE OVERVIEW

Skilled bots already owns the hard half of event-driven runs. `bots enqueue` turns an event with a source and an id into a queued run, and an exclusive seen marker makes a re-sent event a duplicate [SOURCE: .skilled/bin/bots.cjs:46] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143]. What is missing is a place to declare an event start with a filter, an operator-side intake that verifies a provider's signature, and a way to author all of it without hand-written glue.

Three things can ship before any intake code: a recipe gallery, recipe prompts in `/bots:author`, and an untrusted-data wrapper around event text in the request prompt. The intake listener and a declared chain are the two large builds, and both have a pattern to copy inside the runtime: the WhatsApp transport for the listener and the drain for the chain.

The child-write bar holds throughout. Every design here has the operator or the runtime do the sequencing. GitHub Actions enforces the same rule under another name: events caused by a workflow's own token do not start workflow runs [SOURCE: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow].

## 4. EXTERNAL EVENT TRIGGERS: THE THREE WEBHOOK MODELS

All three providers sign the raw body with HMAC-SHA256 and expect a fast answer. They differ on event identity and on the replay bound.

| | ClickUp | GitHub | Linear |
|---|---|---|---|
| Signature header | `X-Signature`, hex | `X-Hub-Signature-256`, `sha256=` prefix | `Linear-Signature`, hex |
| Event name | body `event` | header `X-GitHub-Event` plus body `action` | body `type` and `action` |
| Event id for dedup | `<webhook_id>:<history_item_id>` | `X-GitHub-Delivery`, unchanged on redelivery | `Linear-Delivery` |
| Signed timestamp | none | none | `webhookTimestamp`, 60 second tolerance advised |
| Answer deadline | 7 seconds | 10 seconds | 5 seconds |
| Retries | five per event, then dropped | none unless requested | after 1 minute, 1 hour, 6 hours |
| Suspension | `fail_count` 100, or at once on 401 or 410 | not stated | may be disabled |
| Scope | one location per webhook | repository, organisation or app | one team or all public teams |

Sources: [SOURCE: https://developer.clickup.com/docs/webhooksignature] [SOURCE: https://developer.clickup.com/docs/webhooks] [SOURCE: https://developer.clickup.com/docs/webhookhealth] [SOURCE: https://developer.clickup.com/reference/createwebhook] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries] [SOURCE: https://docs.github.com/en/webhooks/webhook-events-and-payloads] [SOURCE: https://linear.app/developers/webhooks]

What follows from the table:

- A timestamp window cannot be the only replay defence, because ClickUp and GitHub sign none. A durable seen-key store is required, and the runtime has one whose markers nothing removes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150].
- ClickUp and GitHub both drop events they could not deliver, so a polling reconcile leg belongs beside the webhook.
- ClickUp has no dedicated webhook address, so the signature is the only proof of origin [SOURCE: https://developer.clickup.com/reference/createwebhook].
- The provider adapter is a small data table (the rows above plus a body limit), not three code paths. GitHub caps a payload at 25 MB while the runtime's existing listener caps a body at 2 MB [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:60].

The worked-case filter is exact: event `taskStatusUpdated`, and `history_items.0.after.status` equal to the workspace's code review status name [SOURCE: https://developer.clickup.com/docs/webhooktaskpayloads]. ClickUp also sends `taskStatusUpdated` when a task is created, which the status test already excludes. OpenBot's goal-trigger filter, event types plus one dotted field path that must equal a value, expresses this as it stands [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:11] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilterField.ts:11].

## 5. HOW AN EVENT BECOMES A QUEUED RUN

The path exists from the queue onward. The idempotency key is `<source>:<event id>` and the body never takes part [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117]. A ClickUp intake only has to verify the signature, apply the filter and call the enqueue with source `clickup` and the event id above.

Four facts shape the missing front half:

1. The intake cannot be a bot. `enqueue`, `run`, `drain` and `schedule` are refused to any process that carries the run marker [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/bin/bots.cjs:2073]. It must be an operator-side runtime process, as the channel listeners are.
2. The listener pattern is already in the tree. The WhatsApp transport binds loopback only and leaves the public side to the operator's tunnel, checks the HMAC over raw bytes in constant time before any parse, and answers 200 only after the message is durable [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:244].
3. The event's facts reach the run through the request prompt, which is appended under a header, scanned for secret literals and bounded by a 32,000 character composed prompt [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:348] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1393]. That header does not tell the model the text is untrusted. Claude Code's scheduled tasks wrap fired text in a block that does, and require the saved prompt to opt in [SOURCE: https://code.claude.com/docs/en/routines]. A ClickUp task name is text anyone with task access can write.
4. An event for a paused or held bot is quarantined and never replayed [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:9]. The intake must still answer 2xx then, or ClickUp counts failures toward suspension. OpenBot names the same behaviour: a disabled trigger "acknowledges deliveries and never starts a run" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:18].

Declaration: a definition may declare only `cron`, `queue`, `git-hook` or `manual`, each with a closed key list [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:133]. The routine block already lists `starts`, though only the first renders the trigger and the checker fails several [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]. One event start beside one cron start is the webhook leg plus the polling leg, so the routine block is where an event start belongs.

Polling, corrected: iteration 2 called a cron bot with a ClickUp `precheck` a zero-code polling path. Iteration 4 read the code and narrowed it. A precheck runs with only the environment keys every executor kind admits, "paths, locales and user names, not secrets", and the secret check comes after it [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:219] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:612]. A precheck cannot call ClickUp with a vault token. Polling today means either a token outside the vault or the query inside the bot's run, which spends a model run on every empty poll. A real polling leg belongs in the intake process.

## 6. AUTHORING: WHAT /BOTS:AUTHOR DOES TODAY

`/bots:author` copies one template, replaces the id placeholder, takes three inputs (`bot_id`, `repo`, `edits`) and hands the check to `/doctor:bots` because it grants no Bash [SOURCE: .skilled/commands/bots/author.md:19] [SOURCE: .skilled/commands/bots/author.md:21] [SOURCE: .skilled/commands/bots/assets/bots-author-auto.yaml:38] [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:15]. There is no recipe choice and no per-recipe prompt.

The author mode's registered tool surface (Read, Write, Edit, Grep, Glob; Bash and Task forbidden) is enough to copy recipe files and fill parameters [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:23]. Storing a secret, scheduling or registering a webhook needs the `bots.cjs` allowlist of the run and schedule modes. So authoring a workflow from a recipe should end in a printed list of operator commands and run none of them. This lineage's evidence favours extending `/bots:author` with a recipe input over a new command; the full comparison belongs to the sibling lineage's node.

## 7. TEMPLATES AND A RECIPE GALLERY

What the three products do:

- GitHub Actions workflow templates: a workflow file plus a same-name `.properties.json` (name, description, icon, `categories`, `filePatterns`). `filePatterns` offers a template by repository fit, `$default-branch` is the one placeholder, and the template is copied at creation [SOURCE: https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates].
- GitHub reusable workflows: referenced, not copied, as `owner/repo/path@ref` with typed inputs and named secrets, a commit SHA being the safest ref [SOURCE: https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows].
- n8n: display metadata around importable workflow JSON, browsed by category, with a warning that exported JSON carries credential names and ids [SOURCE: https://docs.n8n.io/workflows/templates/] [SOURCE: https://docs.n8n.io/workflows/export-import/].
- Zapier: apps, trigger and core field mapping pre-selected, never an account; required fields gate turning the Zap on [SOURCE: https://docs.zapier.com/platform/publish/zap-templates] [SOURCE: https://help.zapier.com/hc/en-us/articles/8496292155405-Share-a-template-of-your-Zap].

Four rules carry over: no credential in a recipe; a short required-parameter list gates activation; discovery by repository fit or category; copy at creation. Copy at creation fits BOT.md because an unattended run only runs a definition whose hash an operator approved [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7].

A first gallery, as folders under the hub's `assets/`, each with its BOT.md files and a small metadata file:

| Recipe | Start | Works on today's runtime |
|---|---|---|
| Nightly report | cron | Yes |
| Commit reviewer | git-hook | Yes |
| Queue worker fed by CI | queue | Yes |
| Review then fix, operator-sequenced | manual, two bots | Yes |
| Review then fix, artifact hand-off | cron plus precheck on a file | Yes |
| ClickUp code review by webhook | event | After the intake lands |

Two constraints on recipe shape. A recipe's origin cannot be a new frontmatter key without a parser change, since unknown keys are refused and `version` is validated then dropped; a YAML comment line records origin with no code [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:128] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:310]. And `/doctor:bots` never sees a recipe, because the checker reads only the checkout's `bots/` folder [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:164], so the gallery needs its own gate: instantiate each recipe into a scratch checkout and run the checker.

The code review recipe's prompts follow from the template's limits: bot id, ClickUp List id, status name, secret name, executor kind and delivery target. A bot declares one vault secret, so the bot holds the ClickUp token and the signing secret belongs to the intake [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:32]. Only three executor kinds can write, so the reviewer defaults to read-only [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:17].

## 8. MULTI-BOT COMPOSITION UNDER THE CHILD-WRITE BAR

The comparable tools put sequencing in an orchestrator and never in the steps. GitHub Actions reads `needs` and sequences the jobs [SOURCE: https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs]. Temporal's Workflow Definition sequences Activities whose results are recorded once [SOURCE: https://docs.temporal.io/workflows] [SOURCE: https://docs.temporal.io/child-workflows]. A CrewAI flow object passes each step's output to its listener [SOURCE: https://docs.crewai.com/en/concepts/flows]. Where tools do allow step-to-step messages, they cap them: OpenBot's `message_bot` has a depth cap and a per-run cap because "a hop is a whole agent turn at the other end" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:237] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:285].

The bar already closes every bot-to-bot path, including a commit made inside a run, since the post-commit leg is the refused `enqueue` verb [SOURCE: .skilled/bin/bots.cjs:49] [SOURCE: .skilled/bin/bots.cjs:2073]. That last point is read from the code path and was not run.

Three forms fit under the bar:

1. Operator sequencing. A shell line or CI job runs `bots run` for each bot in turn; the exit code tells a completed run from a failed one [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:388]. Works today.
2. Artifact hand-off. Bot A writes a file or commit; bot B is a cron bot whose `precheck` skips the run until the artifact exists [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:39]. Works today and needs only a recipe.
3. A declared chain the drain follows. The drain runs operator-side and routes a typed outcome, and each run ends on one idempotent result event [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:259] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:5]. On `completed` it can enqueue the next declared step, keyed by the chain run and step. Needs code.

Rules a declared chain must keep:

- It lives in a new file kind or known key, because `bots/config.json` and BOT.md both refuse unknown keys [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:167].
- It falls under the operator-approved hash. Otherwise a write-capable bot could edit the chain and pick its own successor.
- It is a bounded line or DAG with a step cap and no re-entry. The "review loop" is review, fix, then stop until the next outside event.
- A step hands over a reference in the request prompt, not content, given the 32,000 character cap.

## 9. ROUTING AND DOCTOR FACTS THIS LINEAGE TOUCHED

These two areas are dealt to the sibling lineage. Two facts surfaced here and are recorded for the merge:

- The author mode's aliases are "author a bot", "write a bot", "create a bot", "new bot.md", "bot definition", "edit a bot" and "apps a bot may reach". None names a workflow, a loop, a recipe or a trigger [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:36].
- The checker holds 31 hard invariants, all about one definition or the repository config, and no advisory one [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:75]. Nothing checks a cross-file workflow fact: a chain step that names a missing bot, a cyclic chain, an event start with no provider adapter, or a recipe origin the tree no longer ships.

## 10. CONSTRAINTS AND LIMITS OF THIS RESEARCH

- OpenBot's server-side trigger intake is named by a comment but is not in the context tree, so its signature and dedup code was not read [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22].
- The post-commit refusal inside a run is inferred from the code path, not run.
- No product file was changed and no runtime command that writes was run.
- One citation in `iterations/iteration-003.md` finding 9 is off by a line: it names `request-queue.ts:44` and the retry bound it means is declared at line 45. Iteration files are write-once, so the correction is recorded here.
- Web pages were read on 2026-11-29; the ClickUp reference pages needed their Markdown form to yield parameters.

## 11. Recommendations

Ranked by value against cost. Rows WF-02, WF-04 and WF-10 sit in areas dealt to the sibling lineage and rest only on the evidence cited here.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
| --- | --- | --- | --- | --- | --- | --- |
| WF-01 | Ship a recipe gallery of five recipes that run on today's runtime (nightly report, commit reviewer, CI-fed queue worker, operator-sequenced review then fix, artifact hand-off), each a folder with BOT.md files, a metadata file and an origin comment | Recipe gallery | High | S | One template and no gallery [SOURCE: .skilled/commands/bots/assets/bots-author-auto.yaml:38]; copy-at-creation with metadata is the GitHub model [SOURCE: https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates] | Phase "recipe gallery v1". Scope: add recipe folders and metadata, no runtime change. Files: new `.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json`, `.skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md`. First check: each recipe, instantiated with sample parameters into a scratch checkout, makes `bot-check.cjs` exit 0. |
| WF-02 | Extend `/bots:author` with a recipe input and per-recipe parameter prompts, ending in a printed list of operator commands instead of running them | Authoring | High | S | Author takes only `bot_id`, `repo`, `edits` [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:15]; the author mode forbids Bash [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:23]; Zapier gates activation on required fields [SOURCE: https://docs.zapier.com/platform/publish/zap-templates] | Phase "author from a recipe". Scope: one optional input and a prompt table read from the recipe metadata. Files: `.skilled/commands/bots/author.md`, `.skilled/commands/bots/assets/bots-author-auto.yaml`, `bots-author-confirm.yaml`, `bots-author-presentation.txt`, `.skilled/skills/system-skilled-bots/bots-author/SKILL.md`. First check: authoring bot `review-bot` from the code review recipe writes a BOT.md that passes `/doctor:bots` and prints the `bots secret set` and schedule commands. |
| WF-03 | Wrap event-sourced request prompts as untrusted data and render only allow-listed event fields into them | Event to queued run | High | S | The request-prompt header carries no trust instruction [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345]; Claude Code wraps fired text as untrusted and requires opt-in [SOURCE: https://code.claude.com/docs/en/routines] | Phase "untrusted request prompt". Scope: prompt composition only. Files: `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts`, `request-record.ts`, their tests. First check: the composed prompt of a queued request whose source is not the operator holds the untrusted-data wrapper line around the request text. |
| WF-04 | Add workflow, loop, recipe and trigger phrases to the author mode's aliases so a make-a-workflow request routes to authoring | Hub routing | Medium | S | The author aliases name no workflow phrase [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:36] | Phase "route make-a-workflow". Scope: alias and router vocabulary. Files: `.skilled/skills/system-skilled-bots/mode-registry.json`, `hub-router.json`, the advisor's routing fixtures. First check: the advisor, asked "make a workflow that reviews code when a ClickUp task moves to code review", returns `system-skilled-bots` with the author mode at 0.8 or higher. |
| WF-05 | Add a recipe conformance gate that instantiates every shipped recipe and runs the definition checker on the result | Doctor | Medium | S | The checker scans only the checkout's `bots/` folder [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:164]; a placeholder id fails the id pattern [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:278] | Phase "recipe gate". Scope: one test beside the checker fixtures. Files: `.skilled/skills/system-skilled-bots/scripts/fixtures/`, a new recipe test under `scripts/`. First check: a recipe with an unknown frontmatter key makes the gate fail and names the recipe. |
| WF-06 | Let a routine declare an event start with a filter of event types and one field path that must equal a value | External triggers | High | M | Trigger kinds are a closed list [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29]; only the first start renders [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155]; OpenBot's filter shape [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:11]; the ClickUp status fields [SOURCE: https://developer.clickup.com/docs/webhooktaskpayloads] | Phase "event start declaration". Scope: parse and check only, no intake. Files: `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `routine.ts`, `scripts/bot-check.cjs`, `assets/bot-template.txt`. First check: a routine with an event start for source `clickup`, event `taskStatusUpdated` and field `history_items.0.after.status` parses, and an unknown source is refused with a named reason. |
| WF-07 | Show lost events: list quarantined requests by reason in status, and have the intake answer 2xx for a paused or disabled bot | Event to queued run | Medium | S | A request for a paused or held bot is quarantined and not replayed [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:9]; ClickUp suspends on repeated failures [SOURCE: https://developer.clickup.com/docs/webhookhealth]; OpenBot acknowledges without starting [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:18] | Phase "lost event visibility". Scope: read side only. Files: `.skilled/skills/system-skilled-bots/runtime/lib/status.ts`, `request-queue.ts`, `.skilled/bin/bots.cjs`. First check: after an enqueue for a paused bot is drained, `bots status` prints one quarantined request with reason `paused` for that bot. |
| WF-08 | Build an operator-side event intake listener with a per-provider adapter table for ClickUp, GitHub and Linear that verifies, filters and enqueues | External triggers | High | L | The three signing models [SOURCE: https://developer.clickup.com/docs/webhooksignature] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries] [SOURCE: https://linear.app/developers/webhooks]; the loopback listener pattern [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5]; enqueue with a seen marker [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143]; the intake cannot be a bot [SOURCE: .skilled/bin/bots.cjs:211] | Phase "event intake". Scope: a loopback listener behind the operator's tunnel, an adapter table and a new CLI verb refused to bot children. Files: new `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` and `event-adapters.ts`, `.skilled/bin/bots.cjs`, `runtime/lib/README.md`. First check: a signed ClickUp `taskStatusUpdated` fixture posted twice yields one enqueued request and one duplicate, and the same body with a wrong signature yields none. |
| WF-09 | Add a declared chain the drain follows, on the `needs` model, under the approved hash, with a step cap and no re-entry | Multi-bot composition | High | L | The runner sequences in GitHub Actions [SOURCE: https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs]; the drain routes typed outcomes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5]; config refuses unknown keys [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:167]; the bar on child writes [SOURCE: .skilled/bin/bots.cjs:2073] | Phase "declared chain". Scope: a chain file reader, one drain hook on a completed outcome and approval coverage. Files: new `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts`, `request-drain.ts`, `installer.ts` for the approved hash, `scripts/bot-check.cjs`. First check: in a two-step chain fixture the drain enqueues step two exactly once after step one completes, and `bots enqueue` run with the run marker set still exits 2 with `child-write-refused`. |
| WF-10 | Give the checker cross-file workflow invariants and its first advisory ones | Doctor | Medium | M | All 31 hard invariants are per definition or config and the advisory list is empty [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:75] | Phase "workflow checks". Scope: chain and event-start invariants plus advisory findings for quarantined events and seen-folder size. Files: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `scripts/fixtures/`, `.skilled/commands/doctor/bots.md`. First check: a fixture whose chain names a bot that does not exist prints a FAIL line with a chain invariant id and exits 1. |
| WF-11 | Add a polling reconcile leg to the intake, declared as a cron start beside the event start, sharing one idempotency key with the webhook leg | External triggers | Medium | L | ClickUp never resends a failed event [SOURCE: https://developer.clickup.com/docs/webhookhealth]; Get Tasks filters by status and update time [SOURCE: https://developer.clickup.com/reference/gettasks]; a precheck holds no vault secret [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202]; several starts fail the checker today [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] | Phase "polling reconcile". Scope: settle the shared key first, then one poller per provider inside the intake. Files: `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts`, `routine.ts`, `installer.ts`, `slot-accounting.ts`, `scripts/bot-check.cjs`. First check: a status move delivered by the webhook fixture and then found by the poll fixture produces one enqueued request and one duplicate. |
| WF-12 | Set a retention rule for seen markers | Event to queued run | Low | S | One write site and no removal [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150]; ClickUp and GitHub sign no timestamp, so a marker is the replay defence [SOURCE: https://developer.clickup.com/docs/webhooksignature] | Phase "seen retention". Scope: prune only markers of sources that carry a signed timestamp, keep the rest. Files: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`, `repo-config.ts`. First check: after a prune, re-sending a ClickUp event older than the retention age is still reported as a duplicate. |

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
| --- | --- | --- | --- |
| Replay defence by signed timestamp window alone | ClickUp and GitHub sign no timestamp; only Linear supports it | [SOURCE: https://developer.clickup.com/docs/webhooksignature] | 1 |
| A poller bot that enqueues the reviewer bot | The child-write bar refuses `enqueue` inside a run | [SOURCE: .skilled/bin/bots.cjs:211] | 1 |
| Pinned-reference recipes that a BOT.md points at | Unattended runs need an approved definition hash and the parser has no include | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7] | 2 |
| A hosted recipe library with a search API | Six file recipes need a folder listing, not a service | [SOURCE: https://docs.n8n.io/workflows/templates/] | 2 |
| Bot-to-bot messaging with depth caps | It is what the bar forbids, and OpenBot's doc names its cost | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:285] | 3 |
| Chaining through a bot's commit and the post-commit hook | The hook's `enqueue` is refused inside a run | [SOURCE: .skilled/bin/bots.cjs:2073] | 3 |
| A chain file a bot can edit without re-approval | It would let a bot choose its successor | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7] | 3 |
| A precheck that calls ClickUp with a vault secret | The precheck environment holds no secret | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202] | 4 |
| Source IP allowlisting for ClickUp deliveries | ClickUp has no dedicated webhook address | [SOURCE: https://developer.clickup.com/reference/createwebhook] | 4 |
| Carrying a prior step's full answer in the request prompt | The 32,000 character cap and the secret scan make a reference the safe hand-off | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:348] | 5 |
| Checking recipes with `/doctor:bots` as it is | The checker scans only the repository's `bots/` folder | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:164] | 5 |

## Divergence Map

- Saturated directions: none recorded in the registry.
- Pivots taken: none in divergent mode. Iterations 4 and 5 were second-angle passes on answered nodes, chosen because the stop policy was max-iterations and every dealt node was answered by iteration 3.
- Pivot failures and audited overrides: none.
- Council artifacts: none.
- Remaining frontier: none open in this lineage. F-1-002, F-1-004 and F-1-006 are answered. Each node reported no child slots, so no frontier proposal was made.

Breadth is not convergence: three of the six seeded nodes were never this lineage's to work.

## 12. OPEN QUESTIONS

1. Which ClickUp task field identifies one entry into a status, so the webhook leg and the polling leg share an idempotency key. WF-11 depends on it.
2. Whether one event start plus one cron start in a routine disturbs the installer and slot accounting, which read only the rendered trigger.
3. Which event fields are safe to render into a request prompt by default, beyond task id, status and URL.
4. Whether the post-commit hook is in fact refused inside a run; confirm by running a commit under the run marker in a scratch checkout.
5. How OpenBot's server verifies and deduplicates trigger deliveries; the server package is not in the context tree.

## 13. SECURITY CONSIDERATIONS

- The signing secret belongs to the intake, never to a bot. A bot declares one vault secret and it should be the provider API token [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:32].
- Verify over raw bytes in constant time before any parse, as GitHub advises and the WhatsApp transport does [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:244].
- Bind loopback only; the operator's tunnel is the public side [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54].
- Treat event text as untrusted input to the model (WF-03).
- The run marker is "a bar against the ordinary case and not an authentication" [SOURCE: .skilled/bin/bots.cjs:250]. A chain file under the approved hash matters for that reason.

## 14. MAINTENANCE NOTES

- Provider docs move. The adapter table should record the doc URL and the date read beside each row.
- A recipe copied at creation does not follow later recipe revisions. The origin comment is what lets a later check say a bot came from a recipe version the tree no longer ships.

## 15. SOURCES

Runtime: `.skilled/bin/bots.cjs`; `.skilled/skills/system-skilled-bots/runtime/lib/` (`definition.ts`, `routine.ts`, `request-record.ts`, `request-queue.ts`, `request-drain.ts`, `runner.ts`, `dispatch.ts`, `result-ledger.ts`, `repo-config.ts`, `channel-whatsapp.ts`); `.skilled/skills/system-skilled-bots/assets/bot-template.txt`; `.skilled/skills/system-skilled-bots/mode-registry.json`; `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`; `.skilled/commands/bots/author.md` and its assets.

OpenBot: `docs/routines.md`, `docs/architecture.md`, `app/src/lib/routines/events.ts`, and the generated goal-trigger models under `app/src/lib/api/generated/model/`.

Web: the ClickUp, GitHub, Linear, n8n, Zapier, Temporal, CrewAI and Claude Code pages cited inline above.

## 16. ITERATION INDEX

| Iteration | Focus | Findings | newInfoRatio |
| --- | --- | --- | --- |
| 1 | F-1-002: webhook delivery, signing, dedup and replay | 11 | 1.00 |
| 2 | F-1-004: template and recipe galleries | 10 | 0.95 |
| 3 | F-1-006: multi-bot composition under the bar | 9 | 0.83 |
| 4 | F-1-002, second angle: the worked case verified | 8 | 0.81 |
| 5 | F-1-004 and F-1-006, second angle: recipes and chain hand-off | 9 | 0.83 |

## 17. CONVERGENCE REPORT

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 3 / 3
- Remaining questions: 0 tracked; five open questions listed in section 12
- Last 3 iteration summaries: run 3: multi-bot composition (0.83); run 4: worked-case verification (0.81); run 5: recipes and chain hand-off (0.83)
- Convergence threshold: 0.05. The ratio never fell near it; the run ended on the iteration cap, with convergence treated as telemetry only.
- Divergence summary: no divergent pivots recorded
- Workflow steps skipped by write limit: the pre-init and post-synthesis spec.md steps, the continuity save and the git staging step all write outside this lineage's directory, so they were not run.
