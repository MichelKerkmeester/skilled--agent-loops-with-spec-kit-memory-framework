# Iteration 4: F-1-006 channel transport drift

## Focus

Frontier node F-1-006, second slice: have the four channel transports drifted (plan Q13)? Each transport is 891 to 1,078 lines beside a 903-line shared module, so this iteration compared the five behaviours the plan names (retry, dedupe, linking, loopback binding, a failed send) against the shared rules and the conformance suite.

## Findings

1. Retry, dedupe and the failed-send classification are one shared policy, not four: each transport only classifies a failure, and `channel-queue.ts` owns the retry. The queue retries when the error is retryable and the entry has attempts left, and it waits for whichever is longer, the fixed back-off row or the provider's own wait [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:884-893] against a five-row back-off table and a five-attempt cap [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:32-35]. All four transports mark an HTTP 429 retryable and attach the provider wait: Telegram [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:840-845], Slack [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:905-911], WhatsApp [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:992-995]. Dedupe is the same shape in all four: a seen record written when a message is accepted and read before the next emit [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:432] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:428] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:256] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:339]. No drift was found on the retry, dedupe or failed-send axes, and the negative is the audit's main result.

2. Signal is the one transport that classifies a rate limit from provider prose instead of a status, and nothing pins that prose. Its send reads the JSON-RPC error body and decides with a case-insensitive match on the words "rate limit" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:800-806]; every other transport keys on the HTTP status [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:840] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:992] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:905]. The fall-through for a non-matching body is `rejected` with `retryable: false`, which the shared queue turns into a permanently failed entry with no attempt and no wait [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:894-897]. A signal-cli wording change therefore turns a rate-limited reply into a lost reply, with no test failing: there is no signal transport suite in the test tree and the conformance suite carries no rate-limit case at all. The smallest change is to pin the exact body with a test and keep the predicate narrow, rather than widening it.

3. No test exercises the shared retry path end to end on any transport. The conformance suite proves the capability matrix, the roster gate, receipt ordering, typing notices, the direct link, the group flag and four hardening cases [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:101-460], and it carries no 429 case, so the branch that decides requeue versus fail is verified only by its own constants. The smallest change is one table-driven case that returns a 429 with a provider wait per transport and asserts the entry is requeued due after that wait.

## Ruled Out

- Transport drift on retry: none. The queue is the only retry policy.
- Transport drift on dedupe: none. All four use the seen record keyed by the platform message id.
- A loopback-port collision across identities as a defect: the WhatsApp listener port is one fixed constant [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52], and the installer already treats that port as a host-wide resource it must hold [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131]. Single-listener-per-host is the design, not a gap.
- Reading a zero-delay retry into the back-off table: the first row is zero, but attempts are incremented before the send [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:810-812], so the first failure reads the 5,000 ms row and the zero row is unreachable.

## Dead Ends

- Looking for a per-transport retry loop to compare: there is none to compare, which is why the drift audit came back clean.

## Edge Cases

- Ambiguous input: Q13 names five behaviours in one question. All five were covered, and the loopback axis resolved into a single fixed port rather than drift.
- Contradictory evidence: none.
- Missing dependencies: there is no signal transport test file in the tree, so Signal's classification could only be read, not exercised.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:30-40`, `:490-510`, `:800-900`, `:1010-1030`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:320-330`, `:810-860`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:310-320`, `:895-915`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:20-30`, `:795-815`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:1-12`, `:290-300`, `:970-1000`
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52`, `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:1-40`, `:101-460`

## Assessment

- New information ratio: 0.9
- Questions addressed: the Q13 half of F-1-006, answered as a clean negative plus one unpinned classification
- Questions answered: none completely

## Reflection

- What worked and why: searching for the consumer of a flag rather than for the flag found the shared retry policy. Each transport sets `retryable`, and the module that acts on it is the queue, so reading the transports alone would have suggested four policies.
- What did not work and why: a first attempt to list the files that mention `retryable` ran with a zsh glob that did not expand, so the command aborted and produced no list. Re-running against the directory fixed it.
- What I would do differently: check for the test file per transport before auditing behaviour, because the absence of a Signal suite changed what could be claimed.

## Recommended Next Focus

Stay on F-1-006 for the remaining symbol-level half of Q14, which asks which bots test fails when a deep-loop import changes, or return to F-1-003 for the parked-turn drawing and answer flow that child node F-2-008 frames. Do not re-audit retry, dedupe or the WhatsApp port.
