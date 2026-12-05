# Second review: what skilled bots should take from the reference repos

A second, independent read of the 21 reference repos against the skilled bots runtime and terminal app. It checks the prior review in `research.md` against the code and ends in ranked recommendations for our project in four sections.

**How it was done.** The skill's `README.md`, `ARCHITECTURE.md` and `USER-GUIDE.md` were read first, then the runtime modules and the crate files where a recommendation would land. Three read-only survey agents read the reference repos by topic, and every reference line cited below was then opened again by hand unless it is marked as reported only. Nothing in a clone was installed, built or run. No bot was run either, so every claim is about code as written.

**How to read a citation.** A path that starts with `runtime/` is under `.skilled/skills/system-skilled-bots/`, and so is a bare `ARCHITECTURE.md`, `USER-GUIDE.md` or `INSTALL-GUIDE.md`. A path that starts with `deep-loop/` is under `.skilled/skills/system-deep-loop/runtime/lib/`. A path that starts with `src/` or `tests/` is under `.skilled/crates/bots-tui/`. A capture such as `05-activity-rows.png` is under the skill's `assets/screenshots/terminal-screen/desktop/`. A reference path is relative to `specs/system-skilled-bots/context/`. Sizes are S for under a day, M for one to three days and L for more, all estimates from the modules touched.

**Check of the prior review.** Its claims about the reference repos hold. Twenty-three of its cited passages across 15 repos were opened again and every one matched: the Omnigent recovery notice and bounds, the Pi restart count, the Restate `noUpdate` tool, the LongHorizon process group and gate, the Codex goal statuses and idle continuation, the OpenMatter freshness presets and conversation log, the Herdr `DetectionExplain`, the Pane order and hold window, the Paradev seen time, the Agent Deck report and needs-me reader, the Open Inspect auto-pause, the OpenHands stuck patterns, the IronClaw pause rule, the Emdash cap and the TrueForge session key. Its OpenMA, UseAgent, Pydantic AI, cmux and Paneflow citations were not opened again. Where it falls short is on our own side:

- **It read the runtime's happy path and missed four faults in it.** A request for a busy bot is quarantined within minutes (item 1.1). The dispatch is a blocking `spawnSync`, which is why no heartbeat, no cancel and no group kill exist (item 1.2). A chat from Telegram, Slack, Signal or WhatsApp carries no history at all (item 1.3). Liveness rests on a bare pid (item 1.4). None of the four is in `research.md`.
- **Its goal continuation item is mostly built already.** A routine has an `until` outcome, an `until_check` command and a `completed` switch (`runtime/lib/runner.ts:1780-1789`). The gap is narrower than 250 to 400 lines (item 1.12).
- **Its recovery preamble is ranked too high.** Omnigent resumes a live harness session that still holds its context. Our resumed child starts cold, so "check the interrupted operation before repeating it" has far less to check with. Triage by dispatch evidence should come first (item 1.6).
- **Its freshness check lands on a conversation tail that the four chat transports never write.** The underlying fault is where the context is built, not when the reply lands (item 1.3).
- **Its picture of the terminal app is thinner than the crate.** The crate already has a bots sidebar, a detail column, four themes, an OSC 11 background query, WCAG contrast guards, synchronized output, a spinner, mouse selection and a golden, gallery and PTY test set. The hold window before a notice solves a flicker our file-backed items cannot have. Its other four UI items still stand.

## 1. Logic

Our project is an orchestrator of external harness CLIs. The harness owns the model loop, the tools and the context window. So the rows below take patterns from orchestrators and from the durability layer of managed runtimes and leave harness internals alone.

### Ranked recommendations

**1.1 Busy is not a failure: give a retried request a not-before time**

- **Reference:** OpenMatter `OpenMatter-main/packages/inbox-sqlite/src/index.ts:271-283`, where a retry sets `available_at_ms` to now plus a delay, and `:215-216`, where a claim takes only rows whose time has come.
- **What it fixes here:** `lease-held` is a retry cause (`runtime/lib/request-drain.ts:136`). A retry goes straight back to the inbox with one more attempt (`runtime/lib/request-queue.ts:485-495`), the bound is three (`runtime/lib/request-queue.ts:44`) and launchd restarts the drain every 60 seconds while the inbox holds a file (`runtime/lib/plist-render.ts:433-434`). A run may last 3,600 seconds. So a webhook or enqueue request that arrives while its bot is inside a scheduled run is quarantined `retry-bound` after about three minutes. A chat request is quarantined on the first `lease-held` (`runtime/lib/request-drain.ts:428`), after the chat was already told `Received, run started.` (`USER-GUIDE.md:1579`).
- **Where it lands:** a `notBefore` field in `runtime/lib/request-record.ts`, set by `retryRequest` with a growing delay. The drain loop at `runtime/lib/request-drain.ts:371` skips an entry that is not due. `lease-held` and `awaiting-resume-hold` add no attempt and are bounded by age instead. A chat request waits the same way.
- **Size:** S to M.
- **License:** Apache-2.0. The pattern is enough, no code is needed.
- **Confidence:** High that the gap exists, read from code and not run. Medium on size.

**1.2 Own the child: dispatch asynchronously, in its own process group, with a live heartbeat**

- **Reference:** LongHorizon-Harness `LongHorizon-Harness-main/src/lh_harness/environment/local.py:115-131` starts each agent in its own session and tracks the group, and `LongHorizon-Harness-main/src/lh_harness/utils/process_group.py:50-65` ends the group with SIGTERM, a grace and SIGKILL. Our own deep-loop already holds the same shape at `deep-loop/executor-audit.ts:1777`.
- **What it fixes here:** the bots dispatch calls the blocking variant (`runtime/lib/dispatch.ts:863`, `deep-loop/executor-audit.ts:1624`). The runner says so itself: "The audited spawn blocks the event loop, so no heartbeat lands during a dispatch" (`runtime/lib/runner.ts:1229`), and it pads the lease to the whole run bound to cope. Four things follow. A timeout signals the direct child only and never escalates, so a CLI's own children can outlive the run (inferred from how Node's `spawnSync` timeout works, not tested). Nothing can cancel a run. Nothing can report progress. The drain can only run one request at a time.
- **Where it lands:** `runtime/lib/dispatch.ts:863` moves to the async variant. That variant first needs what the blocking one has: stdout to a file, the `onStdout` and `onStderr` sinks and the caller's `dispatchEnv` (`deep-loop/executor-audit.ts:1802-1840` has none of them). It is a shared deep-loop contract, so its other callers are named before the edit. The lease then drops to a short heartbeat TTL.
- **Size:** M, or L if deep-loop callers must change with it.
- **License:** MIT for the LongHorizon pattern. No lift is needed because our own async runner exists.
- **Confidence:** High on the gap. Medium on effort. Items 1.9, 1.10 and 1.13 depend on it.

**1.3 Give a channel chat a thread and build its context at dispatch time**

- **Reference:** OpenMatter `OpenMatter-main/docs/TURN_TOOLS.md:113-137`: a conversation log with consecutive revisions, idempotent by event id, recorded when the event is accepted "so a Turn that is already running sees it at its next write". TrueForge `trueforge-main/packages/trueforge/src/controller/scheduleDispatch.ts:71-75` keys a session by the run id so a retry reuses it.
- **What it fixes here:** the four network transports render one message and nothing before it (`runtime/lib/channel-telegram.ts:582`, `runtime/lib/channel-slack.ts:593`, `runtime/lib/channel-signal.ts:463`, `runtime/lib/channel-whatsapp.ts:497`, all through `renderChannelBlock` at `runtime/lib/conversation.ts:552`). None of them imports `appendMessage`. So a bot reached from a chat app answers every message with no memory of the last one, while `ARCHITECTURE.md:528` draws "append to the conversation". The terminal chat does carry history, but it freezes the block when the message arrives (`runtime/lib/conversation.ts:615`), so a message queued behind a running one never sees that run's reply.
- **Where it lands:** the transports take the path `runtime/lib/channel-terminal.ts:353-367` already takes, with a conversation id made from the channel and the chat id. The request stores the conversation id instead of the rendered block, and the drain renders the block just before `runBot` at `runtime/lib/request-drain.ts:399`.
- **Size:** M.
- **License:** Apache-2.0 and MIT. Pattern only.
- **Confidence:** High on the fact. It is unknown whether a stateless channel chat was a deliberate trust choice, so this one needs an operator decision before it is built.

**1.4 Tell a process from a later one that reuses its pid**

- **Reference:** Herdr `herdr-main/src/platform/macos.rs:929-933`: "Start time of `pid` in microseconds. It tells a process apart from a later one that reuses its pid." LongHorizon-Harness `LongHorizon-Harness-main/src/lh_harness/supervisor/service.py:385-407` reads the same from `ps -o lstart=`, and `:906-917` fails closed when no start identity was stored.
- **What it fixes here:** a claim owner is `{pid, claimedAt}` (`runtime/lib/request-queue.ts:393`) and its liveness is `kill(pid, 0)` (`runtime/lib/request-queue.ts:377-384`). The lease does the same (`deep-loop/loop-lock.ts:656`). After a reboot the old pid usually belongs to another process. An orphaned claim then reads as live and goes unreported for as long as any process holds that pid, and a dead run's lease holds its bot for twice a TTL that item 1.2 shows is the whole run bound.
- **Where it lands:** a start token beside the pid in `ClaimOwner` and in the lease record, read once with `ps -o lstart= -p <pid>` and compared in `pidAlive` and `isStaleLoopLock`. A record without a token keeps today's rule.
- **Size:** S.
- **License:** Apache-2.0 and MIT. Pattern only, since the reads are one `ps` call in Node.
- **Confidence:** High on the logic. The reboot case was reasoned, not reproduced.

**1.5 A usage-limit and outage class that waits instead of failing**

- **Reference:** Codex `codex-main/codex-rs/ext/goal/src/extension.rs:437-438` stops a goal as `UsageLimit` instead of blocking it, with the statuses at `codex-main/codex-rs/protocol/src/protocol.rs:4614-4621`. Omnigent `omnigent-main/omnigent/runner/launch_failure.py:321-345` separates a rate limit from an exhausted budget. LongHorizon-Harness `LongHorizon-Harness-main/src/lh_harness/provider_errors.py:53-66` does the same with `quota` and `rate_limit`. Agent Deck `agent-deck-main/internal/ui/connection_status.go:62-74` keeps model unavailable and login needed as substates of an error.
- **What it fixes here:** deep-loop already marks a failure row `executorUnavailable` with the marker it matched (`deep-loop/executor-audit.ts:1434`), and the bots dispatch drops it by keeping `reason` alone (`runtime/lib/dispatch.ts:744`). A provider outage or an empty quota therefore reads as a plain crash. It burns the three attempts in minutes, and as a failed run it counts toward the fatigue streak that switches a routine off (`runtime/lib/runner.ts:1795`).
- **Where it lands:** `readFailureRows` in `runtime/lib/dispatch.ts:732` keeps the marker. A new exit reason routes back to the inbox with a long `notBefore` from item 1.1, adds no attempt and stays out of the streak in `runtime/lib/routine-state.ts`. The activity payload names it so the screen can say "waiting on the provider".
- **Size:** S once 1.1 is in.
- **License:** Apache-2.0 for Codex and Omnigent, MIT for LongHorizon. Omnigent's two regexes could be lifted with notice.
- **Confidence:** Medium. The route was read and no outage was simulated.

**1.6 Triage an orphaned claim by dispatch evidence before any recovery**

- **Reference:** Omnigent `omnigent-main/omnigent/session_recovery.py:11-22` holds the notice and the bounds, which are three attempts within a day. `omnigent-main/omnigent/server/host_session_recovery.py:75-76` lets a recovery start only after a witnessed start of the run. Pi `pi-main/packages/durable/src/types.ts:776-781` counts cut-offs with no state change.
- **What it fixes here:** every orphaned claim is quarantined because the dead drain "may already have dispatched it" (`runtime/lib/request-drain.ts:359-369`). The runtime can tell. A run record joins its `requestId` (`runtime/lib/run-record.ts:93`), the lease side file holds the run's seed (`runtime/lib/runner.ts:237-241`) and an intent receipt is written before the spawn (`deep-loop/executor-audit.ts:1608`). An orphan with none of the three was never dispatched and is safe to run.
- **Where it lands:** the orphan loop in `runtime/lib/request-drain.ts:359`. No evidence means back to the inbox with one more attempt. Evidence means quarantine as today. Only after that comes a bounded recovery run with a fixed preamble, opt in per bot, at most twice and within a day.
- **Size:** M.
- **License:** Apache-2.0 and MIT. Pattern only.
- **Confidence:** Medium. This reorders the prior review's first item: the safe half ships alone and the preamble half waits for item 1.8, because a cold child has little to check an interrupted operation against.

**1.7 A no-update outcome after dispatch**

- **Reference:** Restate AI examples `ai-examples-main/restate-harness/always-on-agents/src/persona/tools.ts:103-112`, a `noUpdate` tool whose `found` text is kept "so the next run can compare", and `turn.ts:114-115`. OpenMatter `OpenMatter-main/README.md:37-39` records the explicit no-op as a terminal outcome.
- **What it fixes here:** a completed run always tells its targets (`runtime/lib/delivery.ts:172-176`). Only a precheck can stay silent, before the model has looked at anything (`runtime/lib/runner.ts:147`).
- **Where it lands:** one more marker beside the decision marker in `runtime/lib/dispatch.ts:47`, a `noUpdate` flag on the record in `runtime/lib/run-record.ts`, a no-send entry with its own evidence word in `resolveDeliveryEntries` and a quiet state word in `runtime/lib/activity.ts`.
- **Size:** S.
- **License:** the Restate examples carry no license, so pattern only. OpenMatter is Apache-2.0.
- **Confidence:** High. Agrees with the prior review, at a smaller size because the marker protocol and the silent precheck already exist.

**1.8 Resume the harness's own session for a resumed run**

- **Reference:** Herdr `herdr-main/src/agent_resume.rs:199-215` maps an agent and a session id to its resume command line, with length limits at `:5-8`. Omnigent `omnigent-main/omnigent/harnesses/claude_native/bridge.py:3590-3604` captures the Claude session id so a fresh runner can resume the transcript. Agent Deck marks a discovered id unverified so a shared folder cannot hand over another session (reported by a survey agent at `agent-deck-main/internal/session/instance_start.go:126-196`, not opened by hand).
- **What it fixes here:** a resumed run is the parked prompt, the question and the answer in a new child (`runtime/lib/needs-you.ts:556-574`). Its last line is "Continue the work from where that run stopped" (`:571`), and the child has no record of where that was unless a worktree was kept.
- **Where it lands:** the run record keeps the session id the child's output stream names. An executor kind that can resume gets its resume arguments from one table, in the same working folder. Any other kind and any failed resume fall back to today's cold prompt.
- **Size:** M.
- **License:** Apache-2.0 for Herdr and Omnigent, MIT for Agent Deck. Herdr's table could be lifted with notice.
- **Confidence:** Medium. The deep-loop command builders were not read, so which kinds print a session id in headless mode is not confirmed.

**1.9 A stop verb for a run in flight**

- **Reference:** LongHorizon-Harness `LongHorizon-Harness-main/src/lh_harness/cli.py:1469-1472` reads a requested action of stop, abort or cancel from a control file, and `environment/local.py:160-190` ends the group on cancellation.
- **What it fixes here:** none of the 24 verbs ends a running run (`ARCHITECTURE.md:76-97`). `pause` and `disable` are read before dispatch only (`runtime/lib/runner.ts:1264`). Today the answer is a `kill` by hand, on a pid the operator has to find first.
- **Where it lands:** `bots stop <bot>` reads the lease side file, checks the pid and start token from item 1.4 and signals the group. The record takes a reason of its own with the operator class. The screen's command menu gains the verb with its confirm line.
- **Size:** S once 1.2 is in.
- **License:** MIT. Pattern only.
- **Confidence:** High.

**1.10 Drain lanes with a cap**

- **Reference:** Emdash `emdash-main/packages/core/src/runtimes/automations/node/scheduling/scheduler.ts:17` caps concurrent runs at four. Open Inspect `background-agents-main/packages/control-plane/src/scheduler/launch-policy.ts:61-80` is a 15-line worker pool. IronClaw `ironclaw-main/crates/kernel/ironclaw_processes/src/supervisor.rs:21` defaults to four behind a semaphore.
- **What it fixes here:** the drain awaits each run in turn (`runtime/lib/request-drain.ts:371-399`), so one long run holds every other bot's request, a chat reply included.
- **Where it lands:** the drain groups the inbox by bot, runs up to a configured number of bots side by side and stays serial inside one bot. Only a bot with worktree isolation or a read-only sandbox runs beside another.
- **Size:** M, after 1.2.
- **License:** MIT for the Open Inspect pool, which is small enough to rewrite.
- **Confidence:** Medium. The cost of serial draining was read, not measured.

**1.11 A postcheck beside the precheck**

- **Reference:** LongHorizon-Harness `LongHorizon-Harness-main/src/lh_harness/dashboard/rules.py:25-60` counts failing rounds in a row, a rejected completion among them, and `dashboard/gate.py:1-13` raises one gate on it.
- **What it fixes here:** a run that claims success is never checked. The plumbing exists: the runner already runs a command after a completed run for `until_check` (`runtime/lib/runner.ts:1783`).
- **Where it lands:** a `postcheck` key beside `precheck` in `runtime/lib/definition.ts`. A non-zero exit turns the run into a failure with its own reason, which then counts toward the streak.
- **Size:** S.
- **License:** MIT. Pattern only.
- **Confidence:** High. Agrees with the prior review, at a smaller size.

**1.12 Continue an unmet `until` without waiting for the next slot**

- **Reference:** Codex `codex-main/codex-rs/ext/goal/src/runtime.rs:522-545` and the guard at `codex-main/codex-rs/core/src/codex_thread.rs:755-772`, which refuses a continuation when a newer turn has started.
- **What it fixes here:** less than the prior review says. A routine already has the goal (`until`), the check (`until_check`), complete (the `completed` switch at `runtime/lib/runner.ts:1787-1788`), blocked (the needs-you hold), paused and fatigued. What is missing is a continuation between slots and a budget across them.
- **Where it lands:** an optional continue count in the routine block. After a completed run whose check is not met, the drain queues one continuation keyed by the previous run id, the way `runtime/lib/chain.ts` keys a step, and stops at the count.
- **Size:** M.
- **License:** Apache-2.0. Pattern only.
- **Confidence:** Medium. Build it only when a real routine needs more than its cron gives it.

**1.13 A stall watchdog and a "now doing" line**

- **Reference:** Omnigent `omnigent-main/omnigent/harnesses/goose_native/forwarder.py:70` and `:741` mark a turn idle after 300 seconds without activity. LongHorizon-Harness parses the cost and turn count out of the stream (reported at `agent_logs.py:578-584`, not opened by hand).
- **What it fixes here:** a working row says only that a lease is held (`runtime/lib/activity.ts:45-53`). The child's stdout already goes straight to a file (`deep-loop/executor-audit.ts:1616-1622`), so its last event can be read today.
- **Where it lands:** `bots activity --json` adds a progress field for a live run from the tail of its stdout log. After 1.2, a run with no output for a set time is ended and classed as stalled.
- **Size:** M.
- **License:** Apache-2.0 and MIT. Pattern only.
- **Confidence:** Medium to low. The stream format per executor kind was not checked.

### Do not adopt

| Pattern | Source | Why |
|---|---|---|
| Blanket re-run of an orphaned claim with a recovery notice | Omnigent, as ranked first in the prior review | It relies on a live session that holds the context. Our child is cold. Item 1.6 splits the safe case from the unsafe one |
| A model auditor after every round | LongHorizon-Harness | It doubles the cost of each run. A shell postcheck (item 1.11) gives the same gate for free |
| Conversation compaction by a summary call | TrueForge, Pi, OpenHands SDK | It needs a second model call per chat run. Our cut is 40 messages and 8,000 characters (`runtime/lib/conversation.ts:35-38`). Fix item 1.3 first and measure whether the cut hurts |
| The five in-conversation stuck patterns | OpenHands SDK | They read tool events inside one harness loop, which we never see. The fatigue stop already names the most common reason |
| A freshness check before a reply lands | OpenMatter, as ranked fifth in the prior review | The four chat transports keep no conversation to compare against. Item 1.3 removes the cause |
| Durable engines, Postgres locks, Durable Objects, fenced leases in a database | Pydantic AI, Restate, UseAgent, Open Inspect, OpenMA | Each needs a server. The seen marker, the rename claim and the lease nonce cover the same ground once 1.4 is in |
| Mid-turn steering, truncated tool-call guards, large tool-result trimming | Pi, Codex, TrueForge | The harness CLI owns the turn. Our levers are the prompt, the stop verb and the next run |

## 2. Terminal App UX

The screen already covers most of the seven UX criteria: a tab bar with counts, a bots column, a detail column, a command menu with confirm lines, an answer overlay that captures its item, stale marks on a failed read, a help panel per tab, mouse and keyboard parity and a too-small state. The rows below are what a reader of the references would still miss. The crate reads no state file (`ARCHITECTURE.md:666`), so anything that must outlive one screen session needs a CLI verb, and every row here starts in memory.

### Ranked recommendations

**2.1 One key to the next thing that needs you, then answer and advance**

- **Reference:** Pane `Pane-main/shared/controller/needsYou.ts:17-31`, one order and a `nextNeedsYou` that wraps. cmux `cmux-main/cmux-tui/crates/cmux-tui/src/attention.rs:1-18`, three tiers, each oldest first, where "Next" is the entry after the focused one and "viewing does not clear a block".
- **What it fixes here:** no row in `src/keys/shell.rs:19-175` jumps to a waiting item. From the Chat tab the path is `Esc`, `Alt+2`, an arrow and `Enter`. After an answer lands the overlay closes and the row keeps an outcome word (`USER-GUIDE.md:1326`), so five items cost five round trips.
- **Where it lands:** one order function in `src/state/rows.rs`, which the runtime's oldest-first sort already feeds (`runtime/lib/needs-you.ts:444`). One action in `src/keys/shell.rs`, bound in the Main and Inbox contexts on a free Alt chord so it also works while a message is typed, which selects the Inbox tab and opens the next open item, wrapping. After a landed answer the overlay moves to the next open item when there is one.
- **Size:** S.
- **License:** AGPL-3.0 and GPL-3.0, so pattern only.
- **Confidence:** High. Agrees with the prior review and adds the advance.

**2.2 Say why: a reason on every row that is not healthy**

- **Reference:** Herdr `herdr-main/src/detect/manifest.rs:26-45` records the matched rule, the fallback reason and each rule it tried, and `herdr agent explain` prints it. Agent Deck `agent-deck-main/internal/needsme/needsme.go:20-28` gives each row a `substate` and a `substate_detail`.
- **What it fixes here:** an activity row carries a state and no reason (`runtime/lib/activity.ts:45-53`). The grouping already reads the exit reason, the refusal cause and the exit class (`runtime/lib/activity.ts:146-152`) and then throws them away. In capture `05-activity-rows.png` the Failed row shows a name and an age, and "stopped" can mean disabled, paused, a silent precheck or a refusal.
- **Where it lands:** a `reason` and a `detail` on `ActivityRow`, carried by `--json` with a contract bump in `runtime/lib/contract.ts:15` and `src/lib.rs:44`, drawn by item 3.1 and printed by `bots activity --explain <bot>`.
- **Size:** S to M.
- **License:** Apache-2.0 and MIT. Pattern only.
- **Confidence:** High. Agrees with the prior review.

**2.3 Open a run: one read verb and a viewer for what a run did**

- **Reference:** Agent Deck `agent-deck-main/internal/ui/scrollback_pager.go:9-15`, a full-screen, read-only pager that writes no state. Its preview fetch is debounced so key repeat starts no child per row (reported at `home_preview_fetch.go:264-276`, not opened by hand).
- **What it fixes here:** `bots runs` lists records and no verb prints one (`USER-GUIDE.md:812-828`). In the screen `Enter` opens a prompt from a needs-you row and nothing from a Done or Failed row (`USER-GUIDE.md:1193`). So the commonest review question, what did the nightly bot do, leaves the app for a file path.
- **Where it lands:** `bots runs show <run-id> [--json]` beside the list in `runtime/lib/run-history.ts`, giving the answer text the post-run scan already redacted (`runtime/lib/runner.ts:231`), the exit, the cost, the delivery entries and a kept worktree's path with its diff stat. `Enter` on a Done or Failed row opens it in the full-screen viewer the Chat tab already has on `Ctrl+O`.
- **Size:** M.
- **License:** MIT. Pattern only, since the source is Go on another toolkit.
- **Confidence:** High on the gap. Medium on size.

**2.4 Done until seen: an unseen mark that a visit clears**

- **Reference:** Herdr `herdr-main/src/client/shell/endpoint_agent_state.rs:156-172` shows a finished agent as done until the operator has acknowledged past its completion, then as idle. Paradev `Paradev-main/apps/desktop/src/renderer/stores/notifications/store.ts:18-32` stores only a seen time per terminal and compares it with the host's event time, never the renderer's clock.
- **What it fixes here:** a run that finished or failed while the operator was in Chat looks the same as one from last week. The screen tracks one number, the open count (`src/app.rs:477`).
- **Where it lands:** a last-seen run id per bot in `src/state/`, compared with the newest run id in the status payload. Run ids sort by time (`runtime/lib/runner.ts:317`), so no clock is compared. The mark shows on the bot's line in the column and as a count on the Activity tab title, and selecting the bot clears it.
- **Size:** S.
- **License:** Apache-2.0 and MIT. Pattern only.
- **Confidence:** High. Agrees with the prior review.

**2.5 Sort the bots column by attention and let it switch bots**

- **Reference:** Herdr `herdr-main/src/client/shell.rs:203-212` ranks blocked 4, done 3, working 2 and idle 1, and `herdr-main/src/client/shell/agent_sidebar.rs:37-44` sorts by that rank and then by the newest state change.
- **What it fixes here:** the column draws bots in payload order (`src/components/sidebar.rs:72`), which is alphabetical in every capture, so a waiting bot can sit below the fold. No key walks it, and no click path for it turned up in `src/update/` (checked by search, not by running the app).
- **Where it lands:** a sort key in `src/components/sidebar.rs`: needs you, then failed and unseen, then working, then the rest, ties by the newest change. A click on a bot's line and one Alt chord pair select that bot, which on Chat switches the conversation and on a list moves to that bot's first row.
- **Size:** S to M.
- **License:** Apache-2.0. Pattern only.
- **Confidence:** Medium to high.

**2.6 Notices by item id and by kind, checked against live state**

- **Reference:** Herdr `herdr-main/src/client/shell/notification_policy.rs:3-22` caps the queue at eight, names kinds for needs attention and finished and validates each notice as current or stale before it shows. Herdr `herdr-main/src/terminal_notify.rs:13-44` also speaks Kitty's OSC 99 beside OSC 9.
- **What it fixes here:** the notice fires when a count rises (`src/app.rs:477-497`). One item answered and another raised between two polls leave the count equal, so nothing rings. The text is `bots: <n> waiting` and names nothing. A failed run raises no notice. Three terminals get a desktop notice (`src/notify_osc.rs:65`) and Kitty gets the bell.
- **Where it lands:** a set of notified item ids in `src/app.rs` in place of the count compare. The text names the bot and the first words of its question. A second kind covers a failed run and stays off by default. One more row covers Kitty.
- **Size:** S.
- **License:** Apache-2.0. Herdr's OSC 99 builder is small enough to lift with a notice row.
- **Confidence:** High. The prior review's hold window is left out on purpose, see below.

**2.7 Lead the footer with what the selected row does**

- **Reference:** Agent Deck `agent-deck-main/internal/ui/home_view_frame.go:2538-2550` always draws the global hints, and `:2575-2579` adds at most three hints for the selected row in priority order.
- **What it fixes here:** on the Activity and Routines tabs `Enter open` is a help-only row (`src/keys/lists.rs:84-92`). So the footer in capture `05-activity-rows.png` names tabs, cycle, select and page but not the one key that answers the selected needs-you row. It spends two labels on `Ctrl+C exit` and `Ctrl+D exit`.
- **Where it lands:** `src/components/footer_keys.rs` draws the selected row's action first, such as `Enter answer` on a needs-you row and `Enter view run` once 2.3 exists, then `d detail`, then the globals with one exit label.
- **Size:** S.
- **License:** MIT. Pattern only.
- **Confidence:** High. The capture and the key table agree.

**2.8 Count what waits in other repositories**

- **Reference:** Agent Deck `agent-deck-main/internal/needsme/needsme.go:1-16` reads every profile and every remote in parallel, read-only, with a three-second budget per host.
- **What it fixes here:** the screen shows this repository's bots only (`USER-GUIDE.md:1134`), while one state root and one status index serve every repository (`ARCHITECTURE.md:313`). An operator with bots in three repositories opens three screens to learn that one of them waits.
- **Where it lands:** a count of open items per other identity in the status payload, drawn as one header flag such as `2 waiting elsewhere`. It is a count and no question text, so one repository's content never draws in another's screen.
- **Size:** S to M.
- **License:** MIT. Pattern only.
- **Confidence:** Medium. The cost of that read across identities was not checked.

### Do not adopt

| Pattern | Source | Why |
|---|---|---|
| A hold window before an attention notice | Pane and the prior review's fourth UI item | Pane damps a prompt that a screen scraper sees appear and vanish within 1.5 seconds. Our item is a file that only an answer or an expiry removes, so there is no flicker to damp |
| Status detection by reading an agent's screen, with per-agent manifests | Herdr | The screen hosts no agent terminal. Our states come from records, which is the stronger source |
| Jump hints on a home-row alphabet | Agent Deck | A handful of rows, a filter command and item 2.1 cover it |
| A fuzzy session finder with regex and sort modes | Pi | The bot picker lists a few bots and their conversations |
| Panes, attach, a multiplexer and terminal hosting | cmux, Paneflow, Herdr, Agent Deck | Out of scope for a status and answer screen |
| Dismiss tombstones stored on disk | cmux | It needs a UI state file, which the crate's boundary rules out. In-memory ids are enough for 2.4 and 2.6 |
| A blinking terminal title while action is required | Codex | The title already carries the waiting count and a blink adds motion with no new fact |

## 3. Terminal App Visual UI

The visual layer is ahead of the references on the points that are hard to retrofit. One closed style sheet decides every ink, weight and glyph, the state glyphs differ by shape as well as colour, every glyph has an ASCII stand-in, colour is tiered three ways, the start asks the terminal for its background and fills are checked for contrast. The survey found no ASCII glyph set in any reference TUI it read, an absence that was not checked again by hand. So this list is short and each row is a gap seen in a capture or in the sheet.

### Ranked recommendations

**3.1 Give a failed or stopped row the second line a needs-you row has**

- **Reference:** Agent Deck `agent-deck-main/internal/ui/connection_status.go:62-74` gives a mark of their own to the two error substates "a supervisor must act on differently", a dead model and a failed login. It also draws the attention text on the row itself (reported at `agents_panel.go:321-322`, not opened by hand).
- **What it fixes here:** in capture `05-activity-rows.png` a needs-you row is two lines, the bot and its question. The Failed row under it is one line with no cause. In capture `15-routines-rows.png` a routine reads "last run failed" and stops there. The row that most needs a reason draws the least.
- **Where it lands:** `src/components/activity_row.rs` and `src/components/routine_row.rs`, fed by the reason from item 2.2. The reason takes the quiet ink and the state ink stays on the glyph.
- **Size:** S once 2.2 is in, plus a golden rewrite.
- **License:** MIT. Pattern only.
- **Confidence:** High.

**3.2 Draw "done and not yet seen" apart from "done"**

- **Reference:** Herdr `herdr-main/src/client/shell/endpoint_agent_state.rs:164-173` projects one stored status into done or idle by whether it was seen.
- **What it fixes here:** the Done mark always takes the quiet ink (capture `05-activity-rows.png`), so a result from a minute ago recedes as far as one from last week.
- **Where it lands:** one more role in `src/style/sheet.rs` that adds a weight to the Done glyph and the bot name until item 2.4 marks it seen. A weight and not a colour, because the sheet's own tests hold that Mono keeps every weight.
- **Size:** S, with 2.4.
- **License:** Apache-2.0. Pattern only.
- **Confidence:** High.

**3.3 One motion switch with a static fallback**

- **Reference:** Codex `codex-main/codex-rs/tui/src/motion.rs:62-65` returns a static glyph in reduced motion, and `codex-main/codex-rs/config/src/tui_effects.rs:11-24` puts each effect behind its own flag.
- **What it fixes here:** the spinner steps whenever a bot works (`src/style/look.rs:1302`) and the loop ticks at the spinner's rate to draw it (`src/event.rs:130`). `--mono` and `--ascii` exist and neither stops motion. Over a slow link or under a screen reader each step is a redraw of the row.
- **Where it lands:** a `--no-motion` flag and an environment switch in `src/lib.rs`. With it set `Look::spinner` returns the working glyph and the tick stays on the one-second clock.
- **Size:** S.
- **License:** Apache-2.0. Pattern only, it is a few lines.
- **Confidence:** High. A search of the crate found no motion flag.

**3.4 A compact bots column between 100 and 131 columns**

- **Reference:** Herdr `herdr-main/src/config/model.rs:137-143` has a compact collapsed sidebar as its default. Agent Deck `agent-deck-main/internal/ui/embedded_sidebar.go:17-20` holds a card to a 28-cell minimum and at most three lines.
- **What it fixes here:** the bots column draws only from 132 columns (`src/style/metrics.rs:23`) at 29 wide (`:27`). In a 120-column split, a common size, there is no per-bot view at all.
- **Where it lands:** a one-line tier from 100 columns in `src/layout/frame.rs` and `src/components/sidebar.rs`: the tile and the state glyph, about five cells, with the same attention order as 2.5.
- **Size:** M, mostly the golden and gallery rewrite.
- **License:** Apache-2.0 and MIT. Pattern only.
- **Confidence:** Medium. This is a design judgement with no usage data behind it.

**3.5 Fold the quiet groups when the list is taller than the body**

- **Reference:** Pane `Pane-main/frontend/src/stores/attentionInboxStore.ts:24-30` lists only what needs the user and keeps a show-all switch. Emdash renders nothing for an idle agent (reported at `agent-status.tsx:6`, not opened by hand).
- **What it fixes here:** Activity draws seven groups in full. In capture `05-activity-rows.png` one bot appears in four of them, and at 80 by 24 the Recurring rows sit a page away (`USER-GUIDE.md:1130`).
- **Where it lands:** `src/screens/activity.rs`. When the rows outgrow the body, Scheduled, Done, Stopped and Recurring fold to their heading and count and open when selected.
- **Size:** M.
- **License:** AGPL-3.0 for Pane, so pattern only.
- **Confidence:** Medium. A design judgement.

**3.6 End the colour probe on a device-attributes reply and follow a theme change**

- **Reference:** Pi `pi-main/packages/tui/src/tui.ts:176-185` sends the colour queries and then a DA1 request, because every terminal answers DA1 and answers in order, so its reply marks the end even where the colour queries are ignored. Herdr re-reads the background after an appearance change (reported at `herdr-main/src/app/theme_sync.rs:51-54`, not opened by hand).
- **What it fixes here:** the start waits a fixed 200 milliseconds for the background answer (`src/terminal.rs:44`) and carries three end states to swallow a late one (`src/lib.rs:410-412`). An end marker removes the wait on a terminal that never answers and removes the late-answer case. The page is read once, so a switch to light mode mid-session leaves the dark pairs on screen.
- **Size:** S to M.
- **License:** MIT and Apache-2.0. Pattern only.
- **Confidence:** Medium. Low priority, because nothing is broken today.

### Do not adopt

| Pattern | Source | Why |
|---|---|---|
| One dot for every state, told apart by colour alone | Herdr's default indicator style | It fails in Mono and for a colour-blind reader. Our glyphs differ by shape and should stay that way |
| Emoji as state marks | Agent Deck | Their cell width varies by terminal, and the sheet's tests hold every glyph to one cell |
| Shimmer on status text, a starfield and welcome animation | Codex | Each costs redraws and says nothing the spinner does not |
| A fixed blend for secondary text | Codex | The sheet already picks a muted ink per tier and checks it against the fill |
| Desktop surfaces, cards and GPU drawing | Paradev, Emdash, Pane, cmux, Paneflow | Not a terminal screen |

## 4. Other

### Ranked recommendations

**4.1 Bring every screen payload under the contract check**

- **Reference:** Herdr `herdr-main/tests/cli/contracts.rs:1-24` runs the built binary against a captured endpoint and records each request, with a frozen shape fixture beside it (the fixture file was reported, not opened by hand).
- **What it fixes here:** `tests/fixtures/payloads/README.md` lists four payloads that CI keeps equal to their source. The ten chat and grant samples are marked "no", and `inbox.grant.json` has "no reader yet". A runtime change to the transcript, the conversation list or the grant shape passes both suites and breaks the screen, and the contract number only helps when someone remembers to move it.
- **Where it lands:** the CI guard grows to `bots chat --transcript --json`, `bots chat --list --json` and an inbox with grants, plus one test that fails when a payload shape changes while `PAYLOAD_CONTRACT` stays.
- **Size:** S.
- **License:** Apache-2.0. Pattern only.
- **Confidence:** High.

**4.2 One law-based test for the queue and the lease across crashes**

- **Reference:** Emdash `emdash-main/packages/core/src/runtimes/automations/node/scheduling/scheduler.property.test.ts:1-12` states a law over every interleaving of ticks, clock jumps, cancels and crash and restart: at most one run in flight per automation, a run only moves forward and no run is stranded.
- **What it fixes here:** the runtime has hand-picked interleavings in `runtime/tests/orphan-race.vitest.ts`, `runner-kill.vitest.ts` and `race.vitest.ts`. Items 1.1, 1.4, 1.6 and 1.10 change exactly those state machines, and an example test only finds the interleaving its author thought of.
- **Where it lands:** one property test over random sequences of enqueue, claim, crash, retry and drain. Its laws: a request sits in exactly one folder, it is never dispatched twice, its attempts never pass the bound and it always ends in done or quarantine. It needs one test-only dependency, which is an install and so waits for a yes.
- **Size:** M.
- **License:** Apache-2.0. Pattern only.
- **Confidence:** Medium to high. Build it before the section 1 items that touch the queue.

**4.3 Ship a prebuilt `bots-ui` with a checksum and its contract number**

- **Reference:** Herdr `herdr-main/distribution/install.sh:56-76` aborts unless the release manifest holds a valid SHA-256 for the target, and `herdr-main/distribution/latest.json` carries a `protocol` number beside the assets.
- **What it fixes here:** the screen needs `cargo` on the host, and setup installs Rust through brew to build it (`ARCHITECTURE.md:724`). CI already builds the release binary on every change and throws it away (`.github/workflows/bots-runtime.yml:175-176`).
- **Where it lands:** a release step that uploads the macOS binaries with a manifest of checksums and the contract number. `bots ui` then offers download and verify beside build, behind the same typed yes. The existing contract refusal (`.skilled/bin/bots.cjs:3281`) guards a stale download.
- **Size:** M.
- **License:** Apache-2.0. Pattern only.
- **Confidence:** Medium. How this repository publishes releases was not looked at.

**4.4 A capability report that joins the catalog to test results**

- **Reference:** Agent Deck `agent-deck-main/tools/capability-report/report.go:1-7` and `:22-58` turns test output into a manifest where each capability names how it is tested and reads pass, fail, nightly or not run. It runs no test itself, and its registry is kept by hand.
- **What it fixes here:** the feature catalog names source and test files per feature and the playbook names manual scenarios, and no single output says which catalog entry has a passing automated test today and which rests on a manual scenario.
- **Where it lands:** a script under `scripts/` that joins the catalog's test listings to the vitest and cargo results and prints one row per feature. A feature with no test must read as not run, never as a pass.
- **Size:** M.
- **License:** MIT. A Go to Node port, so pattern only.
- **Confidence:** Medium. Agrees with the prior review, which filed it under UI.

**4.5 Correct the documents this review caught out**

- **Reference:** IronClaw keeps a layer ownership matrix that a test crate enforces (reported at `ironclaw-main/crates/AGENTS.md:58`, not opened by hand). Our crate does the same for imports in `tests/architecture.rs`.
- **What it fixes here:** `ARCHITECTURE.md:528` draws a chat message as appended to the conversation, and the four network transports append nothing (item 1.3). `USER-GUIDE.md:1109-1122` draws an Activity frame whose state marks are `!`, `·`, `○` and `–`, while the sheet draws `●`, `◑`, `◌` and `⊘` (`src/style/sheet.rs:105-109`). Neither document names the bots column, which the crate draws from 132 columns, and that is how the prior review came to describe a thinner screen.
- **Where it lands:** the chat flow diagram and the terminal app section of `ARCHITECTURE.md` and section 6.2 of `USER-GUIDE.md`, checked with the repository's own doc alignment command.
- **Size:** S.
- **License:** none needed.
- **Confidence:** High.

**4.6 Scan inbound trigger text for injection, audit only at first**

- **Reference:** IronClaw `ironclaw-main/crates/substrates/ironclaw_safety/src/prompt_validation.rs:20-27` treats medium warnings as audit only and rejects high and critical ones, "because trusted triggers execute from durable host state without a live user turn to re-confirm intent".
- **What it fixes here:** text from a chat or a webhook is wrapped in an untrusted label (`runtime/lib/dispatch.ts:544`) and nothing reads it for an attack. The roster gate and the signature check decide who may send. Nothing records that what they sent tried to redirect the bot.
- **Where it lands:** a scan at enqueue in `runtime/lib/request-record.ts` that writes a warning onto the request and the run record. No request is refused until the false alarm rate on real traffic is known.
- **Size:** S to M.
- **License:** MIT OR Apache-2.0. The pattern list could be lifted with notice.
- **Confidence:** Medium to low. It is a heuristic, and the roster stays the real control.

**4.7 Bound what an idle screen costs**

- **Reference:** cmux `cmux-main/cmux-tui/crates/cmux-tui/tests/idle_wakeups.rs:1-9` counts context switches and CPU time over a quiet window.
- **What it fixes here:** a quiet screen starts one Node child with `tsx` every 10 seconds (`src/update/reads.rs:68`). The tests hold that a refresh costs one child. The performance audit measured an idle screen by hand, as the `ui-idle` scenario under `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/`, and no test in the crate or in CI holds that number.
- **Where it lands:** one PTY test that counts child starts over a scripted quiet minute and fails above the number the audit measured.
- **Size:** S.
- **License:** GPL-3.0, so pattern only.
- **Confidence:** Medium.

**4.8 Schedules on Linux through systemd user timers**

- **Reference:** Agent Deck `agent-deck-main/internal/update/timer.go:273-282` renders a systemd timer with `Persistent=true`, which catches up a missed fire, beside its launchd job.
- **What it fixes here:** schedules are macOS only (`INSTALL-GUIDE.md:62`). One module writes job files (`runtime/lib/installer.ts:5`), so a second backend has one seam, and slot accounting already names the slot a late fire stood for.
- **Size:** L.
- **License:** MIT. Pattern only.
- **Confidence:** Medium. Worth it only if a Linux host is wanted, which is the operator's call.

**4.9 Place the project on the wiki's five axes**

- **Reference:** the agent harness wiki, `agent-harness-wiki-main/comparisons/harness-architecture-comparison.md:12-13`: session container, memory substrate, work representation, evaluation loop and deployment surface.
- **What it fixes here:** the prior review and this one both had to restate that skilled bots is an orchestrator and not a harness. One row in `ARCHITECTURE.md` would settle it: one run and one record, two bounded memory files, `BOT.md` with requests and needs-you items, precheck with `until_check` and the operator, then the CLI with launchd, chat and the terminal app.
- **Size:** S.
- **License:** the wiki has no license, so the idea only and none of its text.
- **Confidence:** Medium. Low cost, low stakes.

### Do not adopt

| Pattern | Source | Why |
|---|---|---|
| An unattended self-updater on a daily timer | Agent Deck, Herdr | It is a supply chain surface on a machine that holds chat tokens. The contract check and an explicit build or download are enough |
| A Homebrew tap and a release toolchain of its own | Agent Deck | The crate is not published and ships inside the Skilled tree |
| An approval that lasts a whole session with no expiry | Codex | Our standing answer always expires within 24 hours, by decision record 15 |
| A WASM or OS-level sandbox of our own | IronClaw, Codex | The executor CLI owns its sandbox. Our posture check decides what we ask it for |
| A rollout trace with an offline reducer | Codex | The run record, the receipts and the result ledger already answer what happened |
| Any code from the AGPL, GPL, BUSL or unlicensed trees | UseAgent, Pane, cmux, Paneflow, Restate examples, the wiki | Lift only from MIT and Apache-2.0, with a row in `THIRD_PARTY_NOTICES.md` and a header like the one on `src/notify_osc.rs` |

### What this review could not verify

- Nothing was run. Every gap in section 1 is read from code. The three that matter most to confirm with a test before any build are the quarantine of a request for a busy bot (1.1), a child's own children outliving a timeout (1.2) and a reused pid reading as a live owner (1.4).
- Whether a stateless channel chat (1.3) is a decision or an oversight is not recorded anywhere that was read.
- The deep-loop command builders were not read, so which executor kinds print a session id (1.8) or a parseable event stream (1.13) is open.
- Reference lines marked "reported" came from a survey agent and were not opened by hand. Every other reference line was.
- No reference repo was built, so a pattern is described as its code reads, not as it behaves.
- Sizes are estimates. None was checked against a spike.
- The design judgements in 3.4 and 3.5 rest on two captures and no usage data.
