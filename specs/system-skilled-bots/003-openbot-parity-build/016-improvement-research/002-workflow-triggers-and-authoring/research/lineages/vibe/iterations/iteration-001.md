# Iteration 1: How an external event becomes a queued run (F-1-001)

## Focus

Frontier node F-1-001 (depth 1, scope .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts, .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, .skilled/skills/system-skilled-bots/runtime/lib/definition.ts): How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it?

The worked case is a ClickUp task moving to a code review status. This iteration establishes what intake already exists, what the trigger vocabulary admits, and what the run record keeps, so later iterations can size the gap rather than guess at it.

## Actions Taken

1. Read the trigger vocabulary and its parser in `definition.ts`, plus the test that pins the refusal of an unknown kind.
2. Read the `enqueue` and `drain` verbs in `bots.cjs` to find the intake surface a repo user actually has.
3. Read `request-record.ts` and `request-queue.ts` for the idempotency key, the request id and the seen-key marker.
4. Read `run-record.ts` for what a finished run keeps of the event that started it.
5. Read the ClickUp webhook and webhook-signature docs for the delivery model, the signature and the idempotency key.
6. Read the OpenBot trigger model (`goalTrigger`, `goalTriggerKind`, `goalTriggerFilter`) as the comparable design.

## Findings

1. The trigger vocabulary is closed at four kinds — `cron`, `queue`, `git-hook`, `manual` — and a `webhook` kind is refused as `trigger-kind-invalid`, so no BOT.md can declare an external event trigger today. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts:113]

2. The intake path that already exists is the `enqueue` verb: `bots enqueue <id> --source <name> (--event-id <id> | --key <key>)` queues one run request and states that an event sent twice is a duplicate, and `bots enqueue --git-commit <sha>` queues one request per git-hook bot when `bots/config.json` sets `gitHookTrigger`. [SOURCE: .skilled/bin/bots.cjs:46] [SOURCE: .skilled/bin/bots.cjs:49]

3. Dedupe is source-agnostic and body-independent: the idempotency key is a caller key when given, otherwise `<source>:<eventId>`, and the comment states the body never takes part so a re-sent event with a changed payload still lands on the same key. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117]

4. The seen-key marker is created with the exclusive `wx` flag before the rename into the watched folder, so a marker that already exists returns `duplicate` and nothing reaches the watched folder; a crash between the marker and the rename loses the event rather than running it twice. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:163]

5. The run record keeps the event that started it only as `dispatch.source` plus `request.requestId` and `request.firedSlot`; the idempotency key and the source's event id are not on the run record, so a finished run cannot be traced back to the delivery that produced it without reading the queue folder. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:102]

6. ClickUp signs every delivery with HMAC-SHA256 over the raw request body, digested in hexadecimal and carried in the `X-Signature` header, using the `webhook.secret` returned when the webhook is created; the docs name `{{webhook_id}}:{{history_item_id}}` as the idempotency key and `taskStatusUpdated` as the event for a status move. [SOURCE: https://developer.clickup.com/docs/webhooksignature.md] [SOURCE: https://developer.clickup.com/docs/webhooks.md]

7. ClickUp sends no dedicated source IPs, so a receiver cannot allowlist by address and must verify the signature; a webhook is tied to the user who created it and stops triggering when that user is disabled. [SOURCE: https://developer.clickup.com/docs/webhooks.md]

8. OpenBot models a trigger as a registered object with `kind`, `config`, `hasSecret`, `enabled`, `path` or `address`, and a filter of `eventTypes` plus one `field` of `path`/`equals` — seven kinds including `webhook`, `github` and `linear`, and a disabled trigger still acknowledges deliveries but never starts a run. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:11] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerKind.ts:9] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:9]

9. There is no polling intake for external events anywhere in the runtime: the only poll loop is the Telegram channel transport, which long-polls the provider and explicitly never registers a webhook. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:5] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:376]

## Ruled Out

- Reading a webhook receiver out of the runtime: the only HTTP listener in the tree is the WhatsApp Cloud API webhook inside `channel-whatsapp.ts`, which is a chat transport and not a bot trigger. A webhook trigger would be new surface, not a rewiring of existing surface.
- Reading the OpenBot backend for its signature verification: the snapshot under `specs/system-skilled-bots/context/OpenBot-main` carries `app`, `api` and `docs` but no backend package, so the verification code is not in the tree. The generated model and the OpenAPI fragments are the available evidence, and the ClickUp docs supply the signature mechanics.

## Dead Ends

- Searching the runtime for a `webhook` trigger kind: the string appears only as a test source label for `enqueue` and as the WhatsApp transport, never as a trigger kind. Confirmed by the parser's closed list and the refusal test.
- Treating the `queue` trigger kind as an external-event intake: `queue` names a queue (`{kind: 'queue', name}`) and renders as `on queue <name>` in a routine, but nothing in the runtime feeds a named queue from outside; the request queue is fed by `enqueue`, `answer` and the post-commit leg only.

## Edge Cases

- Ambiguous input: the focus asks how "polling" serves as a fallback, but the runtime has no polling intake for bot events. Selected interpretation: report the absence as the finding and treat polling as a design option for a later iteration rather than an existing mechanism. Deferred: which provider APIs a poller would call.
- Contradictory evidence: none. The ClickUp docs and the runtime agree that dedupe must key on a source-supplied event id, and the runtime's key shape already accepts one.
- Missing dependencies: the OpenBot backend is absent from the snapshot, so its signature verification could not be read. Fallback used: the generated trigger model plus the ClickUp signature docs. Confidence in the OpenBot claim is limited to the model shape, not its verification behaviour.
- Partial success: none. Every planned read succeeded.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29
- .skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts:113
- .skilled/bin/bots.cjs:46
- .skilled/bin/bots.cjs:49
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:163
- .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90
- .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:102
- .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:5
- .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:376
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:11
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerKind.ts:9
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:9
- https://developer.clickup.com/docs/webhooks.md
- https://developer.clickup.com/docs/webhooksignature.md

## Assessment

- New information ratio: 1.0
- Questions addressed: How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it?
- Questions answered: How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it?

## Reflection

- What worked and why: reading the parser before the CLI settled the vocabulary question in one pass, because `TRIGGER_KINDS` is a closed const and the refusal test pins it. Reading the queue module's header comment gave the crash-safety argument in the authors' own words, which is stronger evidence than inferring it from the code.
- What did not work and why: looking for a webhook receiver in the runtime wasted a call, because the only listener is a chat transport. The lesson is to grep for the trigger kind first and only then for the transport.
- What I would do differently: fetch the ClickUp signature page before the general webhook page, since the signature mechanics are the part a design has to match and the general page mostly lists event names.

## Recommended Next Focus

Frontier node F-1-003: whether skilled bots gain a create-workflow command or extend `/bots:author`, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue. The intake gap found here — no webhook trigger kind, no receiver, no event id on the run record — is the input that command has to close.
