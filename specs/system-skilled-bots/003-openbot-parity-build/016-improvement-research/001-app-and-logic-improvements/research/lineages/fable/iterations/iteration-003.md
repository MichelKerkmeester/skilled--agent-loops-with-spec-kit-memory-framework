# Iteration 3: conversations and messaging channels against platform rules

## Focus

Frontier node F-1-005 (depth 1). Read the channel contract, the send queue, the approval index, the link module and the Slack, Telegram and WhatsApp transports, then compare threading, receipts, rate limits, linking and offline replies with what the Slack, Telegram and WhatsApp platforms offer and require. Selected interpretation: the operator is the only chat partner. A bot posting to another bot, or one bot's reply waking another, is out of scope by charter, so group and multi-bot channel features of OpenBot are not treated as gaps.

## Actions Taken

1. Read the module headers and the capability matrix of `channel.ts`, and the headers of `channel-queue.ts`, `channel-approval.ts`, `channel-link.ts`, `channel-telegram.ts`, `channel-whatsapp.ts` and `conversation.ts`.
2. Grepped the transports for threading, edit, typing, rate-limit, chunk and window handling, and the CLI for the listener and conversation verbs.
3. Web search on Slack threading, `chat.update` and rate limits, and on the WhatsApp customer service window.
4. Searched the OpenBot docs for channel acknowledgement and threading rules (none found in `docs/`).

## Findings

1. Every transport declares `edit: false`, `react: false` and `file: false` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:149] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:169]. An approval prompt with buttons therefore stays on screen unchanged after it is answered, and the outcome arrives as a new message, "Answer ... recorded for item ... The run resumes." [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:741]. A prompt answered from the terminal leaves live-looking buttons in the chat, and a late press gets "already answered ... from another surface" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:752]. Slack's `chat.update` rewrites a posted message by its `ts` (https://docs.slack.dev/reference/methods/chat.update/). Editing the prompt in place to "Approved by <actor>" on Slack and Telegram, where the platform allows it, closes the stale-prompt gap.
2. Slack replies are not threaded. A grep of `channel-slack.ts` for `thread_ts` returns nothing, and the capability matrix has no threading key [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:163]. [INFERENCE: based on the absent `thread_ts` and the eight capability keys listed at channel.ts:143-152] Slack threads a reply when `chat.postMessage` carries the parent's `ts` as `thread_ts` (https://docs.slack.dev/reference/methods/chat.postMessage/). With several bots sharing one direct chat, a run's prompt, its answer receipt and its final tell interleave with other runs; one thread per run keeps question and outcome together.
3. A chat message gets no sign of life until the run ends. Each message is one bot run [SOURCE: .skilled/bin/bots.cjs:75], a run can last minutes [SOURCE: .skilled/crates/bots-tui/README.md:170], and the Telegram and Slack transports contain no typing action or receipt message (a grep for `sendChatAction` returns nothing). [INFERENCE: based on that grep and on the reply table at channel.ts:740-755 holding no "received" line] The Telegram transport does answer a button press on receipt "so the person's client stops its spinner" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:16], so the pattern is known but not applied to typed chat. An immediate "received, run <id> started" line, or a typing action where the platform has one, tells the person the host is alive.
4. Nothing keeps a listener running. `bots channel listen <channel>` runs "one transport until stopped" [SOURCE: .skilled/bin/bots.cjs:106], the schedule verb installs a cron bot's schedule or the queue-drain job only [SOURCE: .skilled/bin/bots.cjs:55], and `channel list` reports linked chats and queued sends, not whether a listener is up [SOURCE: .skilled/bin/bots.cjs:98]. After a reboot or a closed terminal, chat answers and chat messages stop with no signal on any surface. Telegram's long poll needs "no public URL and no local daemon" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:5], and WhatsApp needs the operator's tunnel as the public side [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:6]. A launchd job per listener, installed by the same installer that already renders plists, plus a listener heartbeat that `channel list`, `status` and the TUI can show, is the largest reliability gain for channels.
5. The WhatsApp transport has no notion of the customer service window. A grep of `channel-whatsapp.ts` for "window" and "template" returns nothing relevant. [INFERENCE: based on that grep] WhatsApp lets a business send free-form messages only within 24 hours of the person's last message; after that only approved templates go through (https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window) (https://developers.secure.facebook.com/documentation/business-messaging/whatsapp/messages/send-messages). A routine that tells once a day, or an approval prompt raised overnight, reaches a person who last wrote more than a day ago, and the platform rejects it. The queue would record a refusal with no hint of the cause. Tracking the last inbound instant per linked chat, naming the refusal `whatsapp-window-closed` and optionally falling back to one approved template ("You have a pending item, reply to open it") turns a silent miss into a visible state.
6. Rate limits, retries and duplicate protection are at parity with platform rules. Slack 429 and `ratelimited` are read as retryable with the wait [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:807], Telegram's `retry_after` is honoured [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:289], WhatsApp 429 is the one retried 4xx [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:932], and the queue never retries a send whose result is uncertain [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:9]. Slack documents roughly one message per second per channel and a `Retry-After` header on 429 (https://docs.slack.dev/apis/web-api/rate-limits). WhatsApp failed statuses move a delivered entry to failed [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:18]. No gap.
7. Linking is sound and needs no change: a one-time code valid five minutes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:743], a lock of 300 seconds after five wrong codes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:747], a roster that alone decides who may answer [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:6], and approvals refused in group chats [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:750].
8. Conversations cannot be listed or searched. `bots chat <id>` takes `--conversation <name>` [SOURCE: .skilled/bin/bots.cjs:74] and each conversation is one append-only file [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:5], but the usage text has no verb that lists a bot's conversations, and the TUI's chat tab picks a bot, not a conversation [SOURCE: .skilled/crates/bots-tui/README.md:126]. A named conversation started from a channel or the CLI is reachable only by remembering its name. A `bots chat <id> --list` read and a conversation picker beside the bot picker is a small addition.
9. A stale comment in the WhatsApp module says "This build sends nothing, so it is read by no call yet" about the Graph fetch [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:124], while the same file holds the chunk send path and its rate-limit handling [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:913]. One of the two is out of date; it should be reconciled before any WhatsApp work is planned.

## Questions Answered

- How do OpenBot conversations and comparable chat bot frameworks for Slack, Telegram and WhatsApp handle threading, delivery receipts, rate limits, linking and offline replies, and which conversation and messaging channel improvements matter most for skilled bots? Answered: a kept-alive listener with visible health, in-place prompt edits, an immediate receipt for chat messages, the WhatsApp window state, Slack threading and a conversation list, in that order; rate limits, receipts and linking are at parity.

## Questions Remaining

- Whether the WhatsApp send path is live (finding 9) needs one read of the adapter's `send` wiring.
- Approvals, memory, skills and the CLI surface are untouched; the three dealt frontier nodes are now answered, so later iterations broaden to those areas of the topic inside this lineage's share.

## Ruled Out

- Group-chat approvals and bots posting to shared channels: refused by design (M16) and outside the charter where another bot would be the reader.
- File and image sending as a near-term gap: no friction evidence in the 013 run or the 015 review.

## Dead Ends

- OpenBot's `docs/` hold no channel threading or acknowledgement rule to compare with; its chat surface is its own web app, so the platform docs were the comparison source.
- The Telegram half of one combined web search returned nothing; Telegram claims in this iteration rest on the product source only.

## Edge Cases

- Ambiguous input: "offline replies" taken as "what happens to chat traffic while the host or listener is down".
- Contradictory evidence: finding 9, a comment and a code path in one file disagree; both cited, unresolved.
- Missing dependencies: none.
- Partial success: Telegram platform facts not confirmed from the web this iteration; no Telegram platform claim is made.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:142-182, :740-755
- .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:5-12
- .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:4-10
- .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:4-10
- .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:5-20, :289, :554, :747
- .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:5, :765, :807
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5-21, :124, :913-935
- .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:5-11
- .skilled/bin/bots.cjs:55, :74-75, :98-107
- .skilled/crates/bots-tui/README.md:126, :170
- https://docs.slack.dev/reference/methods/chat.postMessage/
- https://docs.slack.dev/reference/methods/chat.update/
- https://docs.slack.dev/apis/web-api/rate-limits
- https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window
- https://developers.secure.facebook.com/documentation/business-messaging/whatsapp/messages/send-messages

## Assessment

- New information ratio: 0.78
- Questions addressed: F-1-005
- Questions answered: F-1-005

## Reflection

- What worked and why: the capability matrix. One frozen table states what every transport can and cannot do, so three absences (edit, react, file) were confirmed in one read.
- What did not work and why: combining Telegram and WhatsApp in one search; the results covered only WhatsApp.
- What I would do differently: one platform per search, and trace the adapter `send` wiring to settle finding 9.

## Recommended Next Focus

Broaden inside this lineage's share: approvals, memory and skills logic against OpenBot's `docs/approvals.md` and `docs/automatic-learning.md`, with the 015 review findings as the friction source.
