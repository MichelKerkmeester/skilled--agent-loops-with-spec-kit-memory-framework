# Iteration 1: Webhook delivery, signing, dedup and replay across ClickUp, GitHub and Linear

## Focus

Frontier node F-1-002 (depth 1). How the ClickUp, GitHub and Linear webhook models deliver events, sign payloads, deduplicate deliveries and bound the replay window, and what that means for starting a skilled bots run when a ClickUp task moves to a code review status. The node has no child slots left, so this iteration proposes no frontier children.

## Actions Taken

1. Read the BOT.md template, the trigger parser and the request queue and request record modules of the runtime.
2. Read the `bots` CLI enqueue verb and the child-write bar.
3. Read the WhatsApp channel transport, the one inbound HTTP listener the runtime already ships.
4. Read OpenBot's routines doc, its event source table and its generated goal-trigger models.
5. Fetched the ClickUp webhook, signature and health docs, the GitHub validation, best-practice and failed-delivery docs and the Linear webhook doc.

## Findings

1. ClickUp signs each delivery with HMAC-SHA256 over the request body, keyed by the `webhook.secret` returned once when the webhook is created, and sends the hex digest in the `X-Signature` header. The signature covers no timestamp and ClickUp sends no delivery id header, so a signed body stays valid forever unless the receiver remembers it. [SOURCE: https://developer.clickup.com/docs/webhooksignature]
2. A ClickUp delivery is a JSON POST that carries `webhook_id`, the event name and the resource id, plus a `history_items` array whose entries hold `before` and `after`. ClickUp's own advice is to use `{{webhook_id}}:{{history_item_id}}` as the idempotency key, and `taskStatusUpdated` is the event for a status move. The worked case therefore filters on event `taskStatusUpdated` and on the `after` status of the history item. [SOURCE: https://developer.clickup.com/docs/webhooks]
3. ClickUp marks a webhook failing on a non-2xx answer or an answer slower than 7 seconds, retries one event up to five times, then drops it: "Failed events will not be resent". A `fail_count` of 100 suspends the webhook, and a 401 or 410 answer suspends it at once. An intake that is down for a while silently loses status moves. [SOURCE: https://developer.clickup.com/docs/webhookhealth]
4. GitHub signs with HMAC-SHA256 in `X-Hub-Signature-256: sha256=<hex>` and tells receivers to compare in constant time. It wants a 2xx inside 10 seconds, recommends answering first and processing from a queue, and does not redeliver a failed delivery on its own. Replay is handled by identity, not by time: `X-GitHub-Delivery` is unique per event and stays the same on a requested redelivery. [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries]
5. Linear signs the raw body with HMAC-SHA256 in `Linear-Signature`, names the delivery in `Linear-Delivery` and is the only one of the three that bounds replay by time: the body carries `webhookTimestamp` and the doc recommends refusing anything more than 60 seconds off. It allows 5 seconds to answer and retries three times, after 1 minute, 1 hour and 6 hours, then may disable the webhook. [SOURCE: https://linear.app/developers/webhooks]
6. The three models share one shape (HMAC-SHA256 over the raw body, a short answer deadline, at-least-once delivery) and differ on dedup identity and replay bound. So one intake needs a per-provider adapter with four fields: signature header and encoding, event id derivation, optional timestamp path and tolerance, and event name path. A time window alone cannot protect ClickUp or GitHub intake, so a durable seen-key store is required, and because ClickUp and GitHub both drop events they could not deliver, a polling reconcile leg is needed beside the webhook. [INFERENCE: based on findings 1 to 5]
7. The runtime already owns the durable seen-key store and the "event becomes a queued run" step. `bots enqueue <id> --source <name> (--event-id <id> | --key <key>)` queues one run and reports a re-sent event as a duplicate. The key is `<source>:<event id>`, the body never takes part, and an exclusively created seen marker named by the digest of bot id and key turns a second send into `duplicate`. A ClickUp intake only has to verify the signature and call this with source `clickup` and event id `<webhook_id>:<history_item_id>`. [SOURCE: .skilled/bin/bots.cjs:46] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143]
8. The runtime also already ships the listener pattern a webhook intake needs. The WhatsApp transport binds loopback only and leaves the public side to the operator's tunnel, checks the HMAC over the raw bytes in constant time before any parse, caps the body at 2 MB and writes the 200 only after every message is durable. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:244]
9. What is missing is the declaration and the filter. A definition may declare only `cron`, `queue`, `git-hook` or `manual`, each with a closed key list, so there is no place to say "ClickUp, taskStatusUpdated, after equals code review". A queued request carries a prompt string and no event payload field, so the filter has to run at intake and the matched facts have to be rendered into the prompt. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:133] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:45]
10. OpenBot models the same need as a goal trigger: a kind per source (webhook, GitHub, Linear, Sentry, PagerDuty, email, Slack), a filter of up to 20 event types plus one dotted field path that must equal a value, a per-trigger secret OpenBot generates and can replace, and an `enabled` flag under which a trigger "acknowledges deliveries and never starts a run". That last behaviour keeps the provider from suspending the webhook while the bot is off. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:6] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:11] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilterField.ts:10] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:18]
11. The intake cannot be a bot. `enqueue`, `run`, `drain` and `schedule` are all in the set of verbs a bot child is refused, and a child is recognised by `SKILLED_BOT_RUN_ID` or `AI_SESSION_CHILD=1`. A webhook listener or a poller must therefore be an operator-side runtime process, the way the channel listeners are, and a "poller bot" that enqueues a reviewer bot is ruled out by the child-write bar. [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/bin/bots.cjs:250]

## Questions Answered

- How do the ClickUp, GitHub and Linear webhook models deliver events, and how do they sign payloads, deduplicate deliveries and bound the replay window, so that a ClickUp task moving to a code review status can start a skilled bots run safely?

## Questions Remaining

- Whether the seen markers under the request queue are ever pruned, which decides how long a replayed ClickUp body stays a duplicate.
- Whether `precheck` runs on the operator side of the dispatch, which decides whether a cron bot with a ClickUp precheck is a usable polling path today.

## Ruled Out

- A replay window by timestamp as the only replay defence: ClickUp and GitHub put no signed timestamp in the delivery, so only Linear supports it.
- A poller bot that enqueues the reviewer bot: the child-write bar refuses `enqueue` inside a bot run.

## Dead Ends

- None promoted. The OpenBot server source for trigger intake (`server/src/responsibilities`) is named by a comment but is not in the checked-in tree, so the signature and dedup code of OpenBot itself could not be read. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22]

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: OpenBot's server-side trigger intake is absent from the context tree; the generated API models and the routines doc were used instead.
- Partial success: none.
- Workflow conflict recorded: the workflow's pre-init spec.md steps (`step_detect_spec_present`, `step_preinit_spec_branch`) and the post-synthesis spec write-back write outside this lineage's write surface, so this lineage skips them and continues, per the dispatcher's write limit.

## Sources Consulted

- https://developer.clickup.com/docs/webhooks
- https://developer.clickup.com/docs/webhooksignature
- https://developer.clickup.com/docs/webhookhealth
- https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries
- https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks
- https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries
- https://linear.app/developers/webhooks
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:4
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5
- .skilled/bin/bots.cjs:211
- specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:19
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:6
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:18

## Assessment

- New information ratio: 1.0
- Questions addressed: the F-1-002 frontier question
- Questions answered: the F-1-002 frontier question

## Reflection

- What worked and why: reading the request queue before the provider docs showed that dedup and queueing already exist, so the web reading could aim at the one thing each provider adds, its event id and replay bound.
- What did not work and why: looking for OpenBot's intake code failed because the server package is not part of the context tree.
- What I would do differently: check for a module's presence before planning to cite it.

## Recommended Next Focus

Work frontier node F-1-004: the template and recipe galleries of n8n, Zapier and GitHub Actions, how they are discovered, parameterised and versioned, and what a first skilled bots recipe gallery would hold. Carry in the two open checks above (seen-marker pruning, precheck side) because both shape the code review recipe.
