# Iteration 5: settling open inferences and ranking the opportunities

## Focus

Last iteration of the cap. Close the two inferences iterations 2 and 3 left open (how a failed routine run notifies, and whether the WhatsApp send path is live), check what already exists on disk for listener health, confirm that each opportunity has a test seam for its first acceptance check, and fix the rank order for the synthesis. Selected interpretation: narrow source reads only, plus one web check on Telegram update retention.

## Actions Taken

1. Read `resolveDeliveryEntries` in `delivery.ts` and its caller in `runner.ts`.
2. Traced the WhatsApp adapter's `send` and its capability row.
3. Grepped `channel.ts` for the listener lease, and listed the test targets of the crate and the runtime.
4. One web search on Telegram `getUpdates` retention.

## Findings

1. Correction to iteration 2, finding 4: a failed routine run is not silent, it is repeated. `resolveDeliveryEntries` sends a failed run "to the failure override when one is declared", else to the declared targets [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:148] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163], and the runner calls it for every terminal record with no streak input [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:462]. A bot with a delivery target therefore sends one failure message per failed fire, up to nine before the fatigue stop at ten [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38], where OpenBot posts "exactly one message" on "the first failure after a success, not every failure" [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120]. A `local-only` bot sends nothing at all [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163]. The gap is the missing first-failure-after-success rule: it would cut eight repeat messages for a bot with a target and is the natural place to raise one notice for a bot without one. [INFERENCE: that no later step drops the repeats, based on the queue's idempotency key being per run, channel-queue.ts:5-8]
2. Resolution of iteration 3, finding 9: the WhatsApp send path is live. The adapter's `send` posts each chunk through `postChunk` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:950] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:850], and the capability matrix declares `sendText: true` for WhatsApp [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:184]. The comment "This build sends nothing" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:124] is stale. The customer service window finding therefore applies to real traffic.
3. Listener liveness is already on disk. Each channel has a listen lease file [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630] that the listener takes and holds [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:671]. `channel list` and the status payload could report "listener up since" or "no listener" from that lease without a new store, which lowers the cost of the listener-health half of iteration 3's finding 4. The cost of downtime is platform-dependent: Telegram confirms updates by offset and returns the earliest unconfirmed ones on the next poll (https://core.telegram.org/bots/faq), and secondary sources quoting the Bot API put the retention at 24 hours (https://kiwix.lema.org/stackoverflow.com_en_all_2023-11/questions/34087808/telegram-bot-and-the-method-getupdates); the official method page was not reached this iteration, so the 24 hour figure is unverified. Slack acknowledges an envelope only after the seen record is written [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:17].
4. Every opportunity has a test seam for its first acceptance check. The crate has integration targets for keys and rendering, panes, chat, the answer flow, the CLI client and a pty smoke test [SOURCE: .skilled/crates/bots-tui/README.md:63], driven by a fake bots CLI [SOURCE: .skilled/crates/bots-tui/README.md:68]. The runtime has one vitest file per module, including `delivery.vitest.ts`, `cron-translator.vitest.ts`, `channel-conformance.vitest.ts` and `installer.vitest.ts` [SOURCE: .skilled/skills/system-skilled-bots/runtime/README.md:1]. [INFERENCE: file names read from a directory listing of runtime/tests; the README citation anchors the folder, not each file] Plan seeds can therefore name a concrete failing test as the first acceptance check instead of a manual observation.
5. Rank order by value against cost, fixed for the synthesis. Small and high first: wrap the approval overlay (F111), fix the chat tab's four defects, gate chat runs on the roster (F069), collapse repeat failure messages, add time and history to the routines payload, add `Enter` drill-in, list filter, refresh key and `j`/`k`. Medium cost and high value next: a kept-alive listener with health, a command-carrying palette with operator verbs, in-place prompt edits and a chat receipt. Then the WhatsApp window state, a schedule preview, several cron starts, Slack threading and a conversation list. A bounded standing grant is ranked last: it is the only item that changes what an approval means, it depends on the overlay fix, and the ladder's later rungs are marked as having no store [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32]. [INFERENCE: the ordering is a judgment from the evidence of iterations 1 to 4; an operator's own priority for channels over the screen would move the listener item up]

## Questions Answered

- No new strategy question. Both carried inferences are settled: failure notification repeats (finding 1) and the WhatsApp send path is live (finding 2).

## Questions Remaining

- Telegram's exact update retention needs the official method page.
- Whether an operator wants a standing grant at all is a product decision, not a research gap.

## Ruled Out

- "Failures are silent until fatigue" as stated in iteration 2: replaced by finding 1.
- A new store for listener health: the lease file already exists.

## Dead Ends

- None this iteration.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: iteration 2's inference contradicted by `delivery.ts`; resolved in favour of the source read.
- Missing dependencies: the official Telegram method page was not reachable through search; the retention figure is marked unverified.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:146-166
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:462
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:57, :215-226
- .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:124, :850, :950
- .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:183-192, :630, :671
- .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:17
- .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38
- .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32
- .skilled/crates/bots-tui/README.md:63-68
- specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120
- https://core.telegram.org/bots/faq
- https://kiwix.lema.org/stackoverflow.com_en_all_2023-11/questions/34087808/telegram-bot-and-the-method-getupdates

## Assessment

- New information ratio: 0.60
- Questions addressed: F-1-003 and F-1-005 (inference closure)
- Questions answered: none new

## Reflection

- What worked and why: reading the one function that decides delivery. Twenty lines overturned an inference that a grep for a phrase had produced.
- What did not work and why: the web check on Telegram retention reached only secondary pages.
- What I would do differently: read the deciding function before recording an absence, instead of grepping for wording.

## Recommended Next Focus

Synthesis. The cap is reached; the ranked table and its plan seeds go to `research.md`.
