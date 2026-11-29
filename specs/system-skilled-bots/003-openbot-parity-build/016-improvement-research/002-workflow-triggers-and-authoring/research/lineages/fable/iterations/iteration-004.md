# Iteration 4: Verification pass on the worked case, from ClickUp registration to a queued run

## Focus

All three frontier nodes dealt to this lineage were answered by iteration 3, and the stop policy is max-iterations, so this iteration deepens node F-1-002 from a second angle instead of taking a question another lineage owns. It traces the worked case end to end against primary sources: how the ClickUp webhook is registered and scoped, what the status-move payload holds, what the polling leg costs, and whether the two runtime claims iteration 2 left unverified hold. The frontier helper printed no block for an answered node, so this iteration proposes no children.

## Actions Taken

1. Fetched the ClickUp Create Webhook reference, the task payload examples, the Get Tasks reference and the rate limit page.
2. Fetched the GitHub webhook events and payloads page and the Markdown form of the Linear webhooks page.
3. Read `commonEnv` and its key source in the dispatch module, and the precheck call site in the runner.
4. Read the drain's handling of a request for a paused or held bot.

## Findings

1. A ClickUp webhook is created by `POST /api/v2/team/{team_id}/webhook` with an `endpoint`, an `events` list and at most "one specific location per webhook" (`space_id`, `folder_id`, `list_id` or `task_id`). ClickUp states it has no dedicated IP address for webhooks, so a source-address allowlist is not available and the signature is the only proof of origin. The secret comes back in the create response, so registration is a one-time operator step that must end by storing that secret. [SOURCE: https://developer.clickup.com/reference/createwebhook] [SOURCE: https://developer.clickup.com/docs/webhooksignature]
2. The status-move payload gives the filter its exact fields. A `taskStatusUpdated` body carries `task_id`, `webhook_id` and `history_items`, where the item has `field: "status"`, `before.status` and `after.status` as the status names (the example shows `null` to `"to do"`) and its own `id` and `date`. ClickUp also sends `taskStatusUpdated` when a task is created. The worked-case filter is therefore: event equals `taskStatusUpdated` and `history_items.0.after.status` equals the workspace's code review status name. OpenBot's filter shape, event types plus one dotted path that must equal a value with up to eight segments of letters, digits, underscore or hyphen, expresses this without extension. [SOURCE: https://developer.clickup.com/docs/webhooktaskpayloads] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilterField.ts:11] [INFERENCE: a numeric segment such as 0 matches the path pattern]
3. The polling leg is cheap but has no event id. Get Tasks filters a List by `statuses[]` and by `date_updated_gt` in Unix milliseconds and returns 100 tasks per page, and the rate limit is 100 requests per minute per token on the Free Forever, Unlimited and Business plans. One poll of one List every 15 minutes is far inside that. A polled task has no `history_item_id`, though, so a status move seen by both the webhook and the poller gets two different keys (`<webhook_id>:<history_item_id>` and whatever the poller derives) and would run twice. The two legs need one shared key built from fields both can see, and which task field identifies one entry into a status was not settled this iteration. [SOURCE: https://developer.clickup.com/reference/gettasks] [SOURCE: https://developer.clickup.com/docs/rate-limits] [INFERENCE: the key mismatch follows from finding 2 and .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117]
4. Iteration 2's open check is settled, and it limits the polling recipe. A precheck does not see vault secrets. It runs with `commonEnv`, documented as "what a precheck command may see, so a precheck never gets more than a child would", and that set is only the keys every executor kind admits, whose values are "paths, locales and user names, not secrets". The run's secret check comes after the precheck in the runner's fixed order. So a precheck cannot call ClickUp with a vault-held token. The zero-code polling recipe must either read the token from somewhere the precheck can see, which works against the vault, or move the status query into the bot's own run, which spends a model run on every empty poll. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:219] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:612] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6]
5. An event that arrives while its bot is paused or held is lost by design. The drain quarantines a request for a paused bot or a bot held by an open question, and it "is not replayed when the pause lifts or the question is answered". The seen marker written at enqueue also makes a provider redelivery of that event a duplicate. An event intake must still answer 2xx in that state, or ClickUp counts a failure and moves toward suspension, which is the behaviour OpenBot names when a disabled trigger "acknowledges deliveries and never starts a run". The lost events are visible only as quarantine reason files, so status and the doctor are where a user would learn of them. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:9] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:18] [SOURCE: https://developer.clickup.com/docs/webhookhealth]
6. GitHub puts the event name and identity in headers, not the body: `X-GitHub-Event`, `X-GitHub-Hook-ID` and `X-GitHub-Delivery`, and it caps a payload at 25 MB. The runtime's existing listener caps a body at 2 MB. A shared intake therefore needs a per-provider body limit and an adapter that can take the event name from a header (GitHub) or from the body (ClickUp `event`, Linear `type` and `action`). OpenBot names GitHub events the same way, header plus the payload's `action`. [SOURCE: https://docs.github.com/en/webhooks/webhook-events-and-payloads] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:60] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts:22]
7. Linear scopes a webhook to one team or to all public teams and to chosen `resourceTypes`, set through the `webhookCreate` mutation, and an update payload carries `action`, `type` and `updatedFrom` with the previous values of the changed properties. A Linear status move is thus type `Issue`, action `update`, with the state present in `updatedFrom`, a two-field test where ClickUp needs one. [SOURCE: https://linear.app/developers/webhooks]
8. Put together, the provider adapter is a five-row table per provider and nothing more: where the event name is read, how the event id is built, which header holds the signature and in which encoding, whether a signed timestamp exists with its tolerance, and the body limit. ClickUp: body `event`, `<webhook_id>:<history_item_id>`, `X-Signature` hex, none, small. GitHub: header `X-GitHub-Event` plus body `action`, `X-GitHub-Delivery`, `X-Hub-Signature-256` with a `sha256=` prefix, none, 25 MB. Linear: body `type` and `action`, `Linear-Delivery`, `Linear-Signature` hex, `webhookTimestamp` within 60 seconds, small. A table of data is cheaper to test and to check from the doctor than three code paths. [INFERENCE: based on findings 1, 2, 6 and 7 and iteration 1 findings 1 to 5]

## Questions Answered

- None newly. The F-1-002 question was answered in iteration 1; this pass verified and bounded that answer.

## Questions Remaining

- Which ClickUp task field identifies one entry into a status, so the webhook leg and the polling leg share an idempotency key.
- How large a rendered event prompt may be, since the request record holds the prompt as a string with no stated cap.

## Ruled Out

- A precheck that calls ClickUp with a vault secret: the precheck environment holds no secret.
- Source IP allowlisting for ClickUp deliveries: ClickUp has no dedicated webhook address.

## Dead Ends

- The zero-code polling recipe as first described in iteration 2. It stays possible only with a token outside the vault or with the query inside the bot's run.

## Edge Cases

- Ambiguous input: with every dealt node answered, "broaden review angles" was read as a second angle on an owned node, not as taking a node dealt to the other lineage.
- Contradictory evidence: this iteration's finding 4 narrows iteration 2's finding 8, which called the polling recipe expressible today and flagged the secret question as unverified. The code settles it: expressible, but not with a vault secret in the precheck.
- Missing dependencies: none.
- Partial success: the shared idempotency key for the two legs is unresolved.

## Sources Consulted

- https://developer.clickup.com/reference/createwebhook
- https://developer.clickup.com/docs/webhooktaskpayloads
- https://developer.clickup.com/reference/gettasks
- https://developer.clickup.com/docs/rate-limits
- https://docs.github.com/en/webhooks/webhook-events-and-payloads
- https://linear.app/developers/webhooks
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:612
- .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:9
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:60

## Assessment

- New information ratio: 0.81
- Questions addressed: the F-1-002 frontier question, second angle
- Questions answered: none newly

## Reflection

- What worked and why: reading the code for the one claim marked unverified changed a recommendation, because the polling recipe looked free until the precheck environment was read.
- What did not work and why: the ClickUp reference pages are rendered by script, so the HTML gave little; the Markdown form of the same URL gave the parameter list.
- What I would do differently: request the Markdown form first for any docs site that offers it.

## Recommended Next Focus

A second angle on the two remaining owned nodes together: check the recipe shapes of iteration 2 against what the definition checker accepts today, and settle how a chain step hands a result to the next step without a bot answering a bot, with an agent-scheduler product doc as the web comparison iteration 3 lacked.
