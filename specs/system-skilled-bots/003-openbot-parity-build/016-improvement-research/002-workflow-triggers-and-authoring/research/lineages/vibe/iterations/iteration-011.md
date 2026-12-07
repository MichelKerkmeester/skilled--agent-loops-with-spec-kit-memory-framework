# Iteration 11: GitHub and Linear webhook models against ClickUp's

## Focus

The GitHub and Linear webhook models against ClickUp's: which event types each delivers, how each signs a payload, what each uses as a dedupe key, and which of the three a first workflow trigger kind should follow.

The FRONTIER block printed nothing for this focus, so this iteration proposes no follow-up nodes.

## Actions Taken

1. Fetched GitHub's "Validating webhook deliveries" page.
2. Fetched Linear's webhook developer page.
3. Searched for Linear's signature and replay guidance.
4. Searched for GitHub's delivery-id, timeout and redelivery behaviour.
5. Re-read the runtime's WhatsApp receiver binding and signature check as the local comparison point.

## Findings

1. GitHub signs each delivery with `X-Hub-Signature-256`, an HMAC hex digest that always starts with `sha256=`, and its own guidance is to compare with a constant-time function rather than `==`. [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries]

2. The runtime's WhatsApp receiver already implements exactly that shape — a `^sha256=([0-9a-fA-F]{64})$` header match and a `timingSafeEqual` compare — so the existing verifier is GitHub-shaped and a GitHub trigger kind would reuse it rather than add a second one. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:247]

3. GitHub does not retry a failed delivery at all; it offers manual redelivery of the past three days from the UI or the REST API, and every delivery carries an `X-GitHub-Delivery` GUID, so GitHub's natural dedupe key names the delivery rather than the domain event. [SOURCE: https://webhookadmin.com/en/blog/github-webhooks-guide/]

4. GitHub records a delivery as failed if the receiver takes more than ten seconds to answer, and recommends checking both the `X-GitHub-Event` header and the payload's top-level `action` before processing. [SOURCE: https://webhookadmin.com/en/blog/github-webhooks-guide/]

5. Linear requires a publicly accessible HTTPS, non-localhost URL, answers within five seconds, and retries a failed push at most three times after one minute, one hour and six hours, after which it may disable the webhook until a human re-enables it. [SOURCE: https://linear.app/developers/webhooks]

6. Linear's retry schedule means a receiver down for more than roughly seven hours loses the event permanently and needs a human to re-enable the webhook, which is a stronger argument for a durable local queue than GitHub's three-day redelivery window. [SOURCE: https://linear.app/developers/webhooks] [INFERENCE: derived from the 1-minute, 1-hour and 6-hour backoff summing to about seven hours]

7. A signature alone does not stop a replay: the defence is to fold a timestamp into the signed material and reject anything older than a short window of about five minutes, because an attacker cannot move the timestamp without invalidating the signature. [SOURCE: https://oatllo.com/webhook-design-best-practices]

8. ClickUp's dedupe key is the composite `{{webhook_id}}:{{history_item_id}}`, the only one of the three that names the domain event rather than the delivery, and its `taskStatusUpdated` event is the one the worked case needs. [SOURCE: https://developer.clickup.com/docs/webhooks.md]

9. The runtime's only HTTP receiver binds `127.0.0.1` on port 8787, so a webhook intake that copies it cannot receive a GitHub, Linear or ClickUp delivery without a tunnel or a relay — the local-first posture and the hosted webhook model are in direct tension. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:57]

## Ruled Out

- Following GitHub's delivery-id dedupe key: a delivery id changes on every redelivery, so a redelivered event would be processed twice. ClickUp's `webhook_id:history_item_id` composite is the only one of the three that survives a redelivery, which makes it the right model for a first trigger kind.
- Following Linear's retry model: three attempts over seven hours then a manual re-enable is a worse contract than a durable local queue that the receiver drains, and it would make the runtime's behaviour depend on a provider's patience.
- Relying on a signature check alone for replay defence: all three providers sign, and none of the three signatures carries a timestamp the receiver is told to check, so a replay window has to be built from the payload's own timestamps or from the dedupe key.

## Dead Ends

- Looking for a provider that pushes to a localhost URL: none of the three does. Every hosted webhook model assumes a public endpoint, so a local-first runtime needs either a tunnel the operator runs or a relay, and neither is in the runtime today.
- Looking for a shared signature header name across the three: GitHub uses `X-Hub-Signature-256`, ClickUp uses `X-Signature`, and Linear uses its own header, so a trigger kind cannot be provider-agnostic at the header level.

## Edge Cases

- Ambiguous input: "which model a first trigger kind should follow" could mean which provider to support first or which design to copy. Selected interpretation: which design to copy, because the worked case is ClickUp and the question is what shape the trigger kind takes. Deferred: whether a second provider should be a second kind or a provider field on one kind.
- Contradictory evidence: GitHub's own docs describe the signature and the constant-time compare, while the timeout, no-retry and redelivery facts come from a third-party guide that states it checked the docs on 2026-09-27. The signature claim is primary-sourced; the retry claims are secondary and are marked as such.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries
- https://linear.app/developers/webhooks
- https://webhookadmin.com/en/blog/github-webhooks-guide/
- https://oatllo.com/webhook-design-best-practices
- https://developer.clickup.com/docs/webhooks.md
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:57
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:247

## Assessment

- New information ratio: 0.94
- Questions addressed: Which of the three webhook models a first workflow trigger kind should follow, and what each provider's signature, dedupe key and retry contract actually is.
- Questions answered: Which of the three webhook models a first workflow trigger kind should follow.

## Reflection

- What worked and why: comparing the three dedupe keys side by side produced the iteration's most useful conclusion, because the difference between a delivery id and a domain-event id is exactly the difference between processing a redelivery twice and not. Reading the WhatsApp receiver as the local comparison point turned an abstract provider question into a concrete reuse question.
- What did not work and why: the GitHub retry and timeout facts came from a third-party guide rather than GitHub's own pages, so those two findings carry a weaker source than the signature finding. Naming that split is more honest than presenting all four as equally sourced.
- What I would do differently: fetch the provider's own retry page before searching, since the secondary guide was the only source that put the timeout and redelivery facts in one place.

## Recommended Next Focus

The comparable tools — n8n, Zapier, GitHub Actions, Temporal and the agent schedulers — for the one thing each does better than the runtime's trigger model, and the one thing each does that the child-write bar forbids.
