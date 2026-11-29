# Research: app UI, UX and skilled-bots logic improvements after the OpenBot parity build (lineage fable)

Lineage `fable` of the 016/001 fan-out. Five iterations, stop policy max-iterations, expansive depth. This lineage was dealt three frontier nodes: F-1-001 (terminal screen), F-1-003 (routines) and F-1-005 (conversations and messaging channels). The bots CLI surface, approvals logic and memory and skills are nodes F-1-002, F-1-004 and F-1-006 and belong to another lineage, so this report makes no claim about them beyond where they touch the three areas above.

## 1. Summary

The parity build left the three areas functionally sound. Rate limits, duplicate protection, chat linking, schedule overlap, missed-slot handling and the fatigue stop all match OpenBot's rules or the platform's. The improvement room is in four places:

1. **Things already on record and still open.** The 015 review deferred 123 P2 advisories. In this share, the ones an operator meets are a clipped approval question, four chat tab defects, a roster gap that lets a removed actor keep starting chat runs, and two cases where status is wrong.
2. **The terminal screen reads well but does little.** Its palette lists keys, not commands. Only inbox rows open. No list filters. The Routines tab is read-only and shows no time.
3. **Routines hide what the runtime already knows.** Next fire, last run and missed slots are computed but not shown, and a failing routine with a delivery target repeats its failure message up to nine times where OpenBot sends one.
4. **Channels work only while someone keeps a listener running.** Nothing restarts a listener and no surface shows that one is down. Answered prompts are never edited, a typed message gets no receipt, and the WhatsApp transport does not know about the 24 hour window.

Eighteen opportunities are ranked in section 5. Seven are High value; four of those cost a small phase each.

## 2. Scope and method

Three sources, as the topic names them:

- **OpenBot source** at `specs/system-skilled-bots/context/OpenBot-main`, mainly `docs/routines.md`.
- **Web**: k9s, lazygit, Textual, Temporal Schedules, Kubernetes CronJob, Slack Web API and WhatsApp window rules.
- **Run results and review findings**: `013-manual-testing-scenarios/scratch` and `015-deep-review/review`.

Product claims cite `[SOURCE: path:line]`. Web claims carry their URL. A claim that rests on an absence found by grep is marked as inference in the iteration that made it. No product file was changed.

## 3. Findings

### 3.1 Terminal screen (F-1-001)

- **The palette is a key cheat sheet.** Its entries are the key rows of the shell, list and overlay tables [SOURCE: .skilled/crates/bots-tui/src/keys.rs:791], filtered by substring over four lines [SOURCE: .skilled/crates/bots-tui/src/keys.rs:818] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:556]. Textual's palette takes fuzzy-matched commands from providers (https://textual.textualize.io/guide/command_palette/) and k9s has a `:` command field (https://k9scli.io/topics/commands/).
- **No list filters.** List rows are select, page and open [SOURCE: .skilled/crates/bots-tui/README.md:137]. k9s and lazygit filter any view with `/` (https://k9scli.io/topics/commands/) (https://sources.debian.org/src/lazygit/0.57.0%2Bds1-1/docs/keybindings/Keybindings_en.md).
- **Only inbox rows open.** `Enter` is bound `when: &[When::InboxTab]` [SOURCE: .skilled/crates/bots-tui/src/keys.rs:288]; Activity and Routines rows have inline detail and no action [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:605] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:912].
- **One write.** The screen answers a needs-you item and writes nothing else [SOURCE: .skilled/crates/bots-tui/README.md:17] [SOURCE: .skilled/crates/bots-tui/src/README.md:83], so pausing or running a bot means leaving it.
- **Approval is once or deny.** The overlay offers `y approve once` and `n deny` [SOURCE: .skilled/crates/bots-tui/src/keys.rs:330], mirroring the runtime's two scopes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:30]; the ladder implements the kind rung and the bot fallback only [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:7].
- **Help and motion.** `?` and `Ctrl+P` open the same palette [SOURCE: .skilled/crates/bots-tui/README.md:120]; lists move with arrows only, where lazygit also binds `j` and `k` (https://manpages.debian.org/unstable/lazygit/lazygit.1.en.html).
- **Polled status, no refresh key.** A one second tick [SOURCE: .skilled/crates/bots-tui/src/event.rs:27], reads through child processes with a 10 second deadline [SOURCE: .skilled/crates/bots-tui/src/cli.rs:77], and no refresh row in the key table [SOURCE: .skilled/crates/bots-tui/README.md:114].

### 3.2 Routines (F-1-003)

- **The routines payload carries no time.** A row holds `what`, `starts`, `does`, `until`, `untilMetAt`, `failureStreak` and `switch` [SOURCE: .skilled/crates/bots-tui/src/model.rs:157]. The runtime already computes a next fire [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:700], holds a last run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:120] and names each fire's slot and lateness [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:5].
- **Failure messages repeat.** Every failed run goes to `onFailure` or the declared targets [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:148] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163], called per terminal record [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:462], until the stop at ten [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38]. OpenBot posts exactly one message on the first failure after a success [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120].
- **One start per routine.** Several cron starts are refused [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:95] and only the first start is the trigger [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155].
- **No schedule preview.** Cron is translated or refused [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:5]; the schedule verb is install and uninstall [SOURCE: .skilled/bin/bots.cjs:55]; phrases are in unnamed local time [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:167]. Kubernetes names a zone per CronJob (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/).

### 3.3 Conversations and channels (F-1-005)

- **No listener supervision.** `channel listen` runs one transport until stopped [SOURCE: .skilled/bin/bots.cjs:106]; `channel list` shows linked chats and queued sends [SOURCE: .skilled/bin/bots.cjs:98]. A per-channel listen lease already exists on disk [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630].
- **No edit, react or file on any transport** [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:149], so an answered prompt keeps its buttons and the outcome is a new message [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:741]. Slack `chat.update` edits a posted message (https://docs.slack.dev/reference/methods/chat.update/).
- **No receipt for a typed message.** Each message is one run [SOURCE: .skilled/bin/bots.cjs:75] that can last minutes [SOURCE: .skilled/crates/bots-tui/README.md:170]; the Telegram transport answers a button press on receipt but not a typed line [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:16].
- **No WhatsApp window state.** The send path is live [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:950] and has no notion of the 24 hour customer service window, after which only templates are accepted (https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window). A comment in the same file still says the build sends nothing [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:124].
- **No Slack threading.** The capability matrix has no threading key [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:163]; Slack threads on `thread_ts` (https://docs.slack.dev/reference/methods/chat.postMessage/).
- **Conversations cannot be listed.** `chat` takes `--conversation <name>` [SOURCE: .skilled/bin/bots.cjs:74]; the TUI picks a bot, not a conversation [SOURCE: .skilled/crates/bots-tui/README.md:126].

### 3.4 Friction already on record

- **123 P2 advisories are deferred** as the starter for a later packet [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md:104].
- **Approval overlay clips long text** (F111) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:116].
- **Chat tab**: no caret (F110), picker without a window (F112), picker by row index (F107), send drawn under another conversation (F106) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:111] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:115].
- **Who may act from a chat**: a removed roster actor keeps starting runs (F069), a pending code outlives unlink (F082), the roster has no lock (F080) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:74] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:87].
- **Wrong or missing information on screen**: no re-run command after a timed-out answer (F105), another checkout's rows on the first poll (F109), a broken payload read as empty (F108) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:110] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:114].
- **Status misreports** an installed schedule after a grant install (F116) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:121].
- **The manual run found one product defect in this share**, the floor refusal hidden behind `checker-failed` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9], fixed in 015 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:7].

## 4. At parity: no change recommended

| Area | What holds | Evidence |
|---|---|---|
| Missed slots | Summarized, never replayed, grace capped at 7,200 seconds; OpenBot's "stamp, not a queue" | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:10] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:134] |
| Retries | None for routine runs; the drain re-tries transient causes; OpenBot rejects a retry policy by design | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:120] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:125] |
| Overlap | A fire that finds the lease held is skipped and not counted as failed; Temporal's Skip default (https://docs.temporal.io/evaluate/features/schedules) | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229] |
| Rate limits | 429 and `retry_after` honoured on Slack, Telegram and WhatsApp; an uncertain send is never retried | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:807] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:9] |
| Linking | Five minute one-time code, 300 second lock after five wrong codes, roster decides who answers, no approvals in groups | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:743] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:750] |

## 5. Recommendations

Ranked by value against cost. Value is High, Medium or Low. Cost is S (one small phase), M (one full phase) or L (a phase parent). In every row the actor is the operator: no item lets a bot start, queue, schedule or answer another bot.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|---|---|---|---|---|---|---|
| IO-01 | Wrap and scroll the approval overlay's question and options, so nothing is approved unread | Terminal screen, approvals | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:116] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:5] | Phase "overlay shows the whole question". Scope: wrap the question and each option to the panel width and scroll past the panel height. Files: `.skilled/crates/bots-tui/src/view/overlay.rs`, `.skilled/crates/bots-tui/src/keys.rs`, `.skilled/crates/bots-tui/tests/answer_flow.rs`. First acceptance check: a render test with a 400 character question draws every word across wrapped rows at 80 by 24. |
| IO-02 | Gate chat-started runs on the roster, drop pending link codes on unlink and lock roster writes | Channels | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:7] | Phase "only a roster actor acts from a chat". Scope: check the roster before a linked chat enqueues a run, clear pending codes in unlink, hold the channel lock around roster writes. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `runtime/tests/channel-link.vitest.ts`. First acceptance check: a test removes an actor from the roster, sends a chat line from their linked chat and asserts no request is queued and reply M14 is sent. |
| IO-03 | Send one failure message on the first failure after a success, then stay quiet until the fatigue stop | Routines | High | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120] | Phase "one failure notice per streak". Scope: pass the failure streak into delivery resolution and send the failure message only when the streak is one; a local-only bot gets one inbox notice instead. Files: `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts`, `runner.ts`, `routine-state.ts`, `runtime/tests/delivery.vitest.ts`. First acceptance check: a test drives three failed runs of one bot with an `onFailure` target and asserts exactly one queued failure entry. |
| IO-04 | Fix the chat tab's four deferred defects: caret, picker window, picker keyed by bot id, send pinned to its conversation | Terminal screen | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:112] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:111] | Phase "chat tab holds its place". Scope: place the cursor in the composer, window the bot picker, select by bot id and keep an in-flight send bound to the bot it was sent to. Files: `.skilled/crates/bots-tui/src/state.rs`, `src/view/panes.rs`, `tests/chat.rs`. First acceptance check: a test reorders the status rows while the picker is open and asserts `Enter` still chooses the bot that was highlighted. |
| IO-05 | Put next fire, last run with its outcome and the missed-slot summary on the routines payload and the Routines tab | Routines, terminal screen | High | M | [SOURCE: .skilled/crates/bots-tui/src/model.rs:157] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:700] (https://docs.temporal.io/cli/schedule/) | Phase "routines show their clock". Scope: add `nextFireAt`, `lastRun` and `lastFire` (slot, lateness, slots stood in for) to each routine row as additive fields, and draw them in the row and detail. Files: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/status.ts`, `slot-accounting.ts`, `.skilled/crates/bots-tui/src/model.rs`, `src/view/panes.rs`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`. First acceptance check: `bots routines --json` for an installed cron bot prints a parseable `nextFireAt` later than now. |
| IO-06 | Keep channel listeners alive with a launchd job per listener and show listener health from the listen lease | Channels | High | M | [SOURCE: .skilled/bin/bots.cjs:106] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630] | Phase "listeners survive a reboot". Scope: `bots schedule install listen:<channel>` renders a kept-alive job through the existing plist renderer; `channel list`, `status` and the screen header read the lease and print up-since or down. Files: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `channel.ts`, `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/src/view/header.rs`. First acceptance check: with no listener running, `bots channel list --json` reports the linked channel with `listener: down`. |
| IO-07 | Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot | Terminal screen | High | M | [SOURCE: .skilled/crates/bots-tui/src/keys.rs:808] [SOURCE: .skilled/crates/bots-tui/README.md:17] (https://textual.textualize.io/guide/command_palette/) | Phase "the palette runs operator verbs". Scope: add palette entries that call the existing `run`, `pause`, `resume`, `enable` and `disable` verbs for the selected bot through the write worker, each behind a confirm line; the operator stays the actor. Files: `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/cli.rs`, `src/data.rs`, `tests/render_keys.rs`. First acceptance check: a test selects a routine, runs "pause" from the palette and asserts the fake CLI received `pause -- <bot id>`. |
| IO-08 | Give every screen failure a next step and never draw wrong data: re-run line after a timed-out answer, cancelled read not shown as timeout, no foreign rows on the first poll, a broken payload shown as an error | Terminal screen | Medium | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:110] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:113] | Phase "the screen tells the truth on failure". Scope: close F105, F030, F109 and F108. Files: `.skilled/crates/bots-tui/src/cli.rs`, `src/state.rs`, `src/model.rs`, `src/view/overlay.rs`, `tests/answer_flow.rs`. First acceptance check: a test times out an answer and asserts the overlay draws the exact `bots answer` command to re-run. |
| IO-09 | Add a read-only schedule preview that prints the phrase, the time zone and the next five fire times before install | Routines, CLI | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:167] [SOURCE: .skilled/bin/bots.cjs:55] (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/) | Phase "see the schedule before it is live". Scope: `bots schedule preview <id>` over the existing translator and slot lister; no write. Files: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts`, `cron-translator.ts`, `runtime/tests/cron-translator.vitest.ts`. First acceptance check: preview of `0 9 * * 1-5` prints five weekday slots at 09:00 with the zone named and exits 0 without touching launchd. |
| IO-10 | Answer a typed chat message at once with "received, run started", and a typing action where the platform has one | Channels | Medium | S | [SOURCE: .skilled/bin/bots.cjs:75] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:16] | Phase "a chat message gets a receipt". Scope: one reply-table line sent when a linked chat's message is queued as a run. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `runtime/tests/channel-conformance.vitest.ts`. First acceptance check: the conformance test asserts every transport queues the receipt line before the run's reply. |
| IO-11 | List ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view | Terminal screen | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/keys.rs:288] [SOURCE: .skilled/crates/bots-tui/README.md:137] (https://k9scli.io/topics/commands/) | Phase "lists you can drive". Scope: a filter line per list, `Enter` on a needs-you activity row opens its inbox item and on a routine opens its last run, a refresh key, vim motion keys, a dedicated help view. Files: `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `src/view/footer.rs`, `tests/panes.rs`. First acceptance check: a test types `/pb-` on the Activity tab and asserts only rows whose bot id contains `pb-` are drawn. |
| IO-12 | Edit an answered prompt in place on Slack and Telegram to show who answered and how | Channels | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:149] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:752] (https://docs.slack.dev/reference/methods/chat.update/) | Phase "an answered prompt says so". Scope: declare `edit` for Slack and Telegram, keep the platform message id the sent record already maps, and rewrite the prompt on any answer, including one given from the terminal. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-slack.ts`, `channel-telegram.ts`, `channel-approval.ts`, `channel-queue.ts`. First acceptance check: a test answers an item from the terminal and asserts the Slack adapter received one `chat.update` for the prompt's message id. |
| IO-13 | Track the WhatsApp customer service window per linked chat and name the refusal when it is closed | Channels | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:950] (https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window) | Phase "WhatsApp knows its window". Scope: record the last inbound instant per chat, mark a send outside 24 hours as `whatsapp-window-closed` before any network call, show it in `channel list`; a template fallback is a later step. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts`, `channel-queue.ts`, `channel.ts`, `runtime/tests/channel-transports.vitest.ts`. First acceptance check: a test sets the last inbound to 25 hours ago and asserts the entry ends `failed` with reason `whatsapp-window-closed` and no fetch call. |
| IO-14 | Serve small and plain terminals and fix the doc drift: frame between the size floor and the mockup size, a true `--ascii`, all five flags in the README, the stale WhatsApp comment | Terminal screen, docs | Low | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:118] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:119] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:124] | Phase "plain terminals and true docs". Scope: close F113, F114 and F041 and correct the comment. Files: `.skilled/crates/bots-tui/src/view/mod.rs`, `src/theme.rs`, `README.md`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts`. First acceptance check: a render test under `--ascii` asserts every drawn byte is below 0x80. |
| IO-15 | List a bot's conversations and pick one on the chat tab | Conversations | Low | S | [SOURCE: .skilled/bin/bots.cjs:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:5] | Phase "find a conversation". Scope: `bots chat <id> --list [--json]` and a conversation picker beside the bot picker. Files: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts`, `.skilled/crates/bots-tui/src/state.rs`, `src/view/panes.rs`. First acceptance check: after two named conversations exist, `bots chat <id> --list --json` prints both names with their last message time. |
| IO-16 | Allow several cron starts on one routine | Routines | Low | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:95] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:18] | Phase "one bot, several schedules". Scope: merge the calendar entries of every cron start into one job, keep the 15 minute floor measured over the merged slots, extend slot accounting. Files: `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `installer.ts`, `scripts/bot-check.cjs`. First acceptance check: the checker accepts a BOT.md with two cron starts and the rendered plist holds the calendar entries of both. |
| IO-17 | Thread a run's prompt, answer receipt and outcome in Slack | Channels | Low | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:163] (https://docs.slack.dev/reference/methods/chat.postMessage/) | Phase "one Slack thread per run". Scope: store the first message's `ts` per run and send later messages of that run with `thread_ts`. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts`, `channel-queue.ts`, `channel.ts`. First acceptance check: a test sends a prompt and its answer receipt for one run and asserts the second post carries the first post's `ts` as `thread_ts`. |
| IO-18 | A bounded standing grant: one action kind, one bot, an expiry, given and revoked by the operator | Approvals | Medium | L | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:30] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32] (https://developers.openai.com/codex/agent-approvals-security.md) | Phase parent "standing grants", after IO-01. Scope: a grant store under the state root, a ladder rung that reads it, an expiry, a list and revoke verb, and an overlay key that names kind, bot and expiry before it grants. Files: `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts`, `needs-you.ts`, `answer.ts`, `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/src/keys.rs`, `src/view/overlay.rs`. First acceptance check: a decision record states whether a stored grant is wanted at all; if yes, a test grants `send` for one bot for one hour and asserts the next `send` item of that bot does not ask and the one after expiry does. |

## 6. Constraint check

- **Frozen decisions**: no row proposes a desktop app, a research skip list or a browser computer per bot.
- **No bot-to-bot**: IO-07 calls `run`, `pause`, `resume`, `enable` and `disable` on the operator's key press, and those verbs are already refused inside a bot child [SOURCE: .skilled/bin/bots.cjs:211]. IO-06 supervises a listener process, not a bot. IO-18 lets the operator pre-approve an action kind for one bot; it gives no bot a way to approve, start or answer another.
- **No product file changed** by this research.

## Eliminated Alternatives

| Alternative | Why eliminated | Evidence |
|---|---|---|
| A retry policy for routine runs | OpenBot rejects it by design; transient causes are already re-tried by the drain | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:125] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:120] |
| Automatic backfill of missed slots | Both products state that missed slots are skipped; a backfill is a burst of unattended runs | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:10] |
| Bot-authored routines and event-woken goals | A bot would schedule or wake work, which the charter forbids | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:63] |
| OpenBot's 20-enabled cap | Left out by a recorded decision | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:115] |
| Group-chat approvals and posting to shared channels | Refused by design | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:750] |
| A graphical surface or mouse support for discoverability | Frozen decision; compared tools do not need it | (https://k9scli.io/topics/commands/) |
| The Rust style advisories F125 to F136 as improvement items | They change no operator outcome | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:130] |
| A new store for listener health | The listen lease file already exists | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630] |
| "Failures are silent until the fatigue stop" (iteration 2's inference) | The delivery function sends every failed run | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163] |

## Divergence Map

- **Saturated directions**: none recorded in the registry; convergence mode was `default` and no divergent pivot ran.
- **Pivots taken**: 0. Failed pivots: 0. Audited overrides: 0.
- **Breadth actually covered**: three dealt frontier nodes at depth 1, each answered in one iteration, then two deepening iterations inside the same share (recorded friction, inference closure).
- **Remaining frontier**: none open in this lineage. No child node was proposed, because each depth-1 node's frontier block allowed no child slots. Nodes F-1-002, F-1-004 and F-1-006 are another lineage's share.
- This map documents breadth. It does not claim the topic converged: the run stopped at its iteration cap.

## Open Questions

1. Does the operator want a stored grant at all (IO-18)? The CLI refuses `always` and `conversation` scopes today "because stored approval rules are not supported" [SOURCE: .skilled/bin/bots.cjs:68], which reads as a deliberate stance.
2. Telegram's update retention while a listener is down was confirmed only from secondary pages (https://kiwix.lema.org/stackoverflow.com_en_all_2023-11/questions/34087808/telegram-bot-and-the-method-getupdates). The official method page should be read before IO-06 states a recovery guarantee.
3. Whether IO-05's new payload fields need a contract major bump or pass as additive fields under the crate's `serde(default)` reading [SOURCE: .skilled/crates/bots-tui/src/model.rs:156].
4. Absences found by grep (no `thread_ts`, no typing action, no window tracking) should be re-confirmed by the phase that plans each item.

## References

Product and packet sources:

- `.skilled/crates/bots-tui/README.md`, `src/README.md`, `src/keys.rs`, `src/state.rs`, `src/cli.rs`, `src/event.rs`, `src/model.rs`, `src/view/panes.rs`, `src/view/overlay.rs`
- `.skilled/bin/bots.cjs`
- `.skilled/skills/system-skilled-bots/runtime/lib/`: `routine.ts`, `routine-state.ts`, `slot-accounting.ts`, `cron-translator.ts`, `status.ts`, `delivery.ts`, `runner.ts`, `request-drain.ts`, `needs-you.ts`, `approval-ladder.ts`, `channel.ts`, `channel-queue.ts`, `channel-link.ts`, `channel-approval.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `conversation.ts`
- `specs/system-skilled-bots/context/OpenBot-main/docs/routines.md`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md`, `verdicts-activity-screen.csv`
- `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md`, `fix-ledger.md`, `deep-review-findings-registry.json`
- `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md`

Web sources:

- https://k9scli.io/topics/commands/
- https://sources.debian.org/src/lazygit/0.57.0%2Bds1-1/docs/keybindings/Keybindings_en.md
- https://manpages.debian.org/unstable/lazygit/lazygit.1.en.html
- https://textual.textualize.io/guide/command_palette/
- https://developers.openai.com/codex/agent-approvals-security.md
- https://docs.temporal.io/evaluate/features/schedules
- https://docs.temporal.io/cli/schedule/
- https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/
- https://docs.slack.dev/reference/methods/chat.postMessage/
- https://docs.slack.dev/reference/methods/chat.update/
- https://docs.slack.dev/apis/web-api/rate-limits
- https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window
- https://developers.secure.facebook.com/documentation/business-messaging/whatsapp/messages/send-messages
- https://core.telegram.org/bots/faq
- https://kiwix.lema.org/stackoverflow.com_en_all_2023-11/questions/34087808/telegram-bot-and-the-method-getupdates

Iteration files: `iterations/iteration-001.md` to `iterations/iteration-005.md` in this lineage directory.

## Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 3 / 3
- Remaining questions: 0
- Last 3 iteration summaries: run 3: conversations and channels (0.78); run 4: recorded friction in the share (0.55); run 5: inference closure and ranking (0.60)
- newInfoRatio trend: 0.93, 0.75, 0.78, 0.55, 0.60
- Convergence threshold: 0.05 (never reached; telemetry only under stop policy max-iterations)
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
- Workflow steps not run, by this lineage's write limits: the pre-init and post-synthesis `spec.md` write-back, `validate.sh`, the continuity save and the git stage step all write outside the lineage directory.
