# Iteration 5: Signature verification and idempotency mapping for a webhook receiver (F-2-007)

## Focus

Frontier node F-2-007 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts, .skilled/bin/bots.cjs): How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues?

The worked case is a code review loop that starts when a ClickUp task moves to a code review status. This iteration reads the one HTTP listener the runtime already ships and the dedupe key's own grammar, so the receiver design is a reuse question with a named gap rather than a greenfield sketch.

## Actions Taken

1. Read the WhatsApp transport's listener setup: host, port and server construction.
2. Read its `signatureOk` helper for the digest, the header shape and the comparison discipline.
3. Read its request handler for the status mapping and the ordering of signature check versus body parse.
4. Read the vault's secret-name grammar and environment prefix.
5. Read `deriveIdempotencyKey` and `SOURCE_PATTERN` for the key and label grammar.
6. Re-read the ClickUp webhook and signature docs for the header shape and the idempotency key.

## Findings

1. The runtime already ships a webhook receiver pattern in the WhatsApp transport: a `node:http` server bound to `127.0.0.1` on port 8787, with the signature checked over the raw bytes before any byte reaches the parser. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:708]

2. The existing `signatureOk` requires the header to match `^sha256=([0-9a-fA-F]{64})$` — the GitHub and WhatsApp shape — so a ClickUp receiver cannot reuse it unchanged, because ClickUp sends bare hexadecimal in `X-Signature` with no `sha256=` prefix. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242] [SOURCE: https://developer.clickup.com/docs/webhooksignature.md]

3. The comparison is `timingSafeEqual` after an explicit length check, because the constant-time compare throws on a length difference and a throw would tell a caller which failure it caused; a ClickUp receiver needs the same discipline. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:247]

4. A failed signature answers 401 and logs a reason, and a body that is not JSON answers 400, so the receiver's status mapping and its check-before-parse ordering are already established in the tree. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:710] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:719]

5. The listener binds to `127.0.0.1` on a fixed port, so a ClickUp delivery from the internet cannot reach it directly; a webhook intake needs a tunnel or a public listener, which is a deployment decision the runtime does not make today. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:57]

6. The vault names secrets with `^[a-z0-9][a-z0-9-]*$`, caps the name at 64 characters and the value at 16384 code points, and exposes a secret to a child as `SKILLED_BOT_SECRET_<NAME>`, so a webhook secret belongs in the vault rather than in a BOT.md field. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:50] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:56]

7. The dedupe key shape accepts a ClickUp delivery unchanged: `deriveIdempotencyKey` builds `<source>:<eventId>`, and ClickUp's documented idempotency key is `{{webhook_id}}:{{history_item_id}}`, so passing `source: 'clickup'` and that pair lands on `clickup:<webhook_id>:<history_item_id>`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117] [SOURCE: https://developer.clickup.com/docs/webhooks.md]

8. The source label must match `^[a-z][a-z0-9-]*$` and a bad label is refused as `source-invalid`, so `clickup` is a valid source and a receiver cannot use a label with a colon or an uppercase letter. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:105] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:204]

9. ClickUp sends no dedicated source IPs, so the receiver cannot allowlist by address and the signature is the only authentication; a webhook also stops triggering when the user who created it is disabled, which the receiver cannot detect from a delivery that never arrives. [SOURCE: https://developer.clickup.com/docs/webhooks.md]

## Ruled Out

- Reusing `signatureOk` verbatim for ClickUp: its regex demands the `sha256=` prefix, and ClickUp's header is bare hex, so a shared helper would have to take the expected header shape as a parameter rather than hard-code one.
- Putting the webhook secret in BOT.md: the template's `secrets` field names a vault entry, and the vault's own grammar and size caps are the only validation a secret gets, so a literal secret in a definition would bypass both.
- Binding the receiver to a public interface: the existing listener's host constant is `127.0.0.1`, and widening it would change the security posture of the chat transport too.

## Dead Ends

- Looking for a generic signature helper shared by transports: `signatureOk` is a module-local function in `channel-whatsapp.ts`, not an exported utility, so a second receiver would either duplicate it or promote it.
- Looking for a replay-window or timestamp check in the existing receiver: the WhatsApp helper checks only the digest over the raw bytes, with no timestamp tolerance, so there is no replay-window precedent to copy.

## Edge Cases

- Ambiguous input: "map the delivery to an idempotency key" could mean the key's text or the request id derived from it. Selected interpretation: the key text, because the request id is already derived from bot plus key and needs no new decision. Deferred: whether the receiver should also record the raw delivery for replay.
- Contradictory evidence: none. The ClickUp docs and the runtime's key grammar agree on a source-plus-event-id shape.
- Missing dependencies: the OpenBot backend is absent, so its own signature verification could not be compared. Fallback used: the WhatsApp transport as the in-tree precedent.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:57
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:247
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:708
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:710
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:719
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:105
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:204
- .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:50
- .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:56
- https://developer.clickup.com/docs/webhooks.md
- https://developer.clickup.com/docs/webhooksignature.md

## Assessment

- New information ratio: 1.0
- Questions addressed: How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues?
- Questions answered: How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues?

## Reflection

- What worked and why: reading the WhatsApp helper's doc comment before its body gave the reasoning for the length check in the authors' words, which is the part a second receiver must not lose. Comparing the header regex against ClickUp's documented header found the one real incompatibility in a single read.
- What did not work and why: looking for a shared signature utility cost a call, because the helper is module-local. The lesson is to check whether a helper is exported before planning to reuse it.
- What I would do differently: read the vault's name grammar before the receiver's secret handling, since the grammar decides whether a secret can be named per webhook or only per bot.

## Recommended Next Focus

Frontier node F-2-008: what replay window and dedupe retention the seen-key marker should keep, and where in the state root it lives. This iteration found no timestamp tolerance in the existing receiver and no retention policy on the marker, so the next node is where the replay question actually gets answered.
