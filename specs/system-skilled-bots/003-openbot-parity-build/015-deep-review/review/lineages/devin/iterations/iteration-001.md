# Review Iteration 001

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `devin`)
- Session: fanout-devin-1795942815799-kltu0c, generation 1, lineageMode new
- Iteration: 1 of 24
- Frontier node: F-1-004 (depth 1), scope: the nine channel modules under `.skilled/skills/system-skilled-bots/runtime/lib/`
- Dimension: correctness
- Operator review focus: review the built OpenBot parity code and docs as one artifact, confirm or refute the seeded findings from phases 013 and 014 with file:line evidence, and cite their F ids.
- Sources read this iteration: `.skilled/skills/sk-code/sk-code-review/references/review-core.md` (severity doctrine), `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-approval.ts`, `channel-queue.ts`, `channel-link.ts`, `channel-signal.ts` (inbound pipeline), `channel-telegram.ts` (inbound pipeline and send), `channel-terminal.ts` (answer path), `delivery.ts` (target resolution), `answer.ts` (roster gate), `bot-check.cjs` (routine floor), `installer.ts` (checker refusal), `manual-testing-playbook/routines/*.md` (updated expectations), `review/seeded-findings.json` (F001, F002, F022).

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:1-742`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:1-679`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:1-694`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:1-639`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:280-419`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:400-609, 780-800`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts:150-309`
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:120-239`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:270-300`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:285-315`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595`

## Findings - New

### P0 Findings

None. No channel-surface finding reached a blocker: inbound authentication, chunk bounds and non-approver refusal all hold on the paths read.

### P1 Findings

None confirmed on the correctness dimension this iteration.

### P2 Findings

1. **A live lock holder older than 60 seconds is treated as stale** -- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:478` -- `stale = !pidAlive(held.pid) || Number.isNaN(born) || Date.now() - born > LOCK_STALE_MS;` reclaims the lock of a process that is still alive. The interface comment at `channel.ts:355-360` says the lock body exists "so a later reader can tell a live owner from a dead one", but age alone overrides liveness. A waiter that reaches `withStateLock` while the holder is paused (debugger, long GC, a stalled disk) past 60 s renames the holder's lock aside and deletes it, and both processes then enter the critical section that guards `links.json` or `approvals.json`.
   Finding class: class-of-bug
   Scope proof: `withStateLock` is the single lock used by `channel-approval.ts:196`, `channel-link.ts:392,407,455,560`; no other lock implementation exists for these files.
   Affected surface hints: ["channel.ts withStateLock", "channel-approval withIndex", "channel-link startLink/pairChat"]
   Case: the operator answers a prompt from a chat while a second process holds `approvals.lock` and is stopped for more than 60 seconds; the waiter reclaims the live lock and both write `approvals.json`, so one prompt entry is lost.

2. **The Telegram inline keyboard is unbounded in button count** -- `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:797` -- `inline_keyboard: labels.map((label, k) => [{ text: label, callback_data: actionIdFor(itemId, k + 1) }])` emits one row per choice with no cap, while Slack chunks its buttons (`channel-slack.ts:775`, `SLACK_BUTTONS_PER_BLOCK`) and the queue caps only the label length (`channel-queue.ts:38`). A needs-you item's `options` array is length-unbounded (`needs-you.ts:203` accepts any string list), so a prompt with more options than the provider accepts is queued, attempted and rejected, and the chat never receives the question the run is parked on.
   Finding class: class-of-bug
   Scope proof: `grep -n "inline_keyboard" channel-telegram.ts` shows one construction site; `promptForm` in `channel-queue.ts:84-88` decides only buttons versus text, never a count.
   Affected surface hints: ["channel-telegram send", "channel-queue promptForm", "needs-you options"]
   Case: a bot parks a needs-you item whose `options` list holds more entries than Telegram accepts in one `inline_keyboard`; the send fails, the entry lands `failed`, and the run stays parked with no visible question.

## Traceability Checks

- `spec_code` — partial. Phase 011's channel contract asks three things of these modules: authenticate inbound messages, bound chunks and approvals, and refuse a non-approver. Authentication holds: every transport calls `resolveLink` before emitting (`channel-telegram.ts:442`, `channel-slack.ts:446`, `channel-signal.ts:330,370`, `channel-whatsapp.ts:377`) and a sender mismatch is dropped in silence (`channel-link.ts:506`). Chunk bounds hold where read: Telegram splits on UTF-8 bytes (`channel-telegram.ts:787`), terminal on code points (`channel-terminal.ts:157-165`), Slack declares 3900 (`channel.ts:199`). Non-approver refusal holds: `answerItem` reads the roster before the item lock (`answer.ts:288-290`) and the chat surface refuses a missing roster too. Not every transport's send path was read line by line this iteration, so the protocol stays `partial` rather than `pass`.
- `checklist_evidence` — partial. Seeded F001 and F002 are refuted (see Ruled Out) against the updated scenario docs and `installer.ts:595`. Seeded F022 (`bots channel unlink` has no scenario) is left unverified: `grep -rn "unlink" manual-testing-playbook/` returns 13 hits across `conversations/channel-link-and-reply.md`, `channels/queue-unknown-not-retried.md` and the index, so the row cannot be confirmed or refuted without reading those scenarios; it is deferred to a traceability iteration.

## Integration Evidence

- `.skilled/commands/deep/assets/deep-review.yaml` `step_dispatch_iteration` renders this iteration's prompt pack and binds the FRONTIER block from `frontier-admit.cjs block` for node F-1-004.
- `.skilled/skills/system-deep-loop/runtime/scripts/append-mode-event.cjs` is the only writer of this lineage's `deep-review-state.jsonl`; the iteration record is handed to it as one JSON object.
- `.skilled/skills/system-deep-loop/runtime/scripts/reduce-state.cjs --artifact-dir <lineage> --create-missing-anchors` refreshes the registry, dashboard and strategy after this iteration.

## Edge Cases

- Budget: analysis stopped at the frontier scope's core four modules plus the Telegram, Signal and terminal transports; Slack and WhatsApp send paths were reached only through their `resolveLink` call sites, so their chunk and button handling is unverified rather than clean.
- The Signal group gate calls `resolveLink` with the sender id as the conversation id (`channel-signal.ts:330`). The inline comment says a group speaks for the sender's direct-chat link, which holds only if Signal's direct chat id equals the sender id. Recorded as an ambiguity, not a finding: the code states the intent and no counterexample was found.
- Seeded F022 could be neither confirmed nor refuted inside the iteration budget; it is deferred, not silently passed.

## Confirmed-Clean Surfaces

- `channel-queue.ts` `recordOutcome` (lines 404-428) builds `target = channel:conversationId` and compares it with the run record's `DeliveryEntry.target`, which `delivery.ts:159-175` writes as the full `channel:chatId` string from the transport (`channel-telegram.ts:558`). The two phases agree; the suspected cross-phase shape mismatch does not exist.
- `channel-queue.ts` forward-only state machine (lines 370-389) refuses a backward move by throwing, and a `sending` entry found at the start of a drain becomes `unknown` rather than being resent (lines 453-467).
- `channel-link.ts` pairing (lines 559-639) counts wrong codes per chat, locks after five, uses `timingSafeEqual` on equal-length six-digit buffers, and clears the lockout on a successful pair.
- `channel.ts` redaction (lines 507-520) covers every token-bearing string that leaves the runtime.

## Ruled Out

- Seeded F001 and F002 (`bots schedule install` reports `checker-failed` instead of `routine-floor-15-minutes`) — refuted. The installer refuses with `checker-failed` and carries the checker's own line (`installer.ts:595`), the checker names `routine-floor-15-minutes` as its check id (`bot-check.cjs:68,300`), and the scenario docs were updated to expect exactly that pair: `manual-testing-playbook/routines/floor-fifteen-minutes.md:29,106,110` and `routines/cron-start-fires-at-computed-slot.md:29,128,140`. The docs and code now agree; the phase 013 row describes an expectation the playbook no longer holds.
- Telegram callback-data overflow (`approval-v1:<itemId>:<index>` against the provider's 64-byte limit) — ruled out as a finding because the item id is a runtime-minted segment and no caller sends an id long enough to exceed the limit on the paths read.
- Slack signature verification absence — ruled out: Slack runs over Socket Mode with an app-level token (`channel-slack.ts:11,59,107`), so there is no inbound HTTP endpoint to sign.
- Approval choices crossing chats — ruled out: a press from another chat resolves to `item-unknown` without an answer call (`channel-approval.ts:603-606`), and a group press is refused with M16 (`channel-approval.ts:591`).

## Next Focus

- Dimension: security
- Focus area: frontier node F-1-004, the same nine channel modules, read for trust boundaries: link records, lockouts, token redaction on error paths, and the queue's handling of provider-supplied identifiers
- Reason: correctness on the channel core is clean apart from two P2 advisories; the frontier node's next uncovered dimension is security
- Rotation status: correctness covered on F-1-004, security next
- Blocked/productive carry-forward: productive — direct reads of `channel.ts`, `channel-approval.ts`, `channel-queue.ts` and `channel-link.ts` yielded the lock-staleness and button-bound findings; the same files carry the security surface
- Required evidence: file:line for every claim; the Slack and WhatsApp send paths must be read before any chunk or button claim is made about them

Review verdict: PASS
