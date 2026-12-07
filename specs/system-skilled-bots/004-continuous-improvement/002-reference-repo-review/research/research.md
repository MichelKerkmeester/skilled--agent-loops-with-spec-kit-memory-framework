# Reference repo review: agent loop and terminal UI/UX references for skilled bots

One reviewer read the code of 21 cloned reference repos against the skilled bots runtime and terminal app, checked the claims of a prior write-up the operator pasted and ranked what our project can adopt. The clones and their index live in `specs/system-skilled-bots/context/`, listed in `context/REFERENCE-REPOS.md`.

## 1. Summary

Twenty of the 23 named items exist on GitHub and were cloned. "Inside the Harness" and "Agent Harness Reliability Skill" were not found, and "Agent Harness Anatomy comparison matrix" matched only by inference to a markdown wiki. Every named repo was real, though six now sit under a new owner and GitHub redirects the old path.

Our project already holds most of what the agent loop references sell as durability: claim by rename, a seen marker per event, a bounded retry with quarantine, an orphaned claim check, a fenced lease with a heartbeat, a result ledger that resends instead of redispatching, a fatigue stop on a failure streak and a send queue that never resends an entry that may have landed. So the useful lifts are narrower than the write-up implied. The five logic patterns that fit are a bounded recovery for an orphaned claim with a recovery preamble (Omnigent and Pi), a no-update outcome for a routine that finds nothing (Restate always-on agents and OpenMatter), goal continuation with a budget status (Codex), a post-run check and repeated-failure gate (LongHorizon-Harness) and a freshness check before a chat reply lands (OpenMatter). The five UI patterns that fit are an explained status (Herdr), one needs-you order with a jump key (Pane), unread marks derived from a last-seen point (Paradev), a hold window before an attention notice (Pane and cmux) and a capability report tied to tests (Agent Deck).

Cloud sandboxes, server control planes, Postgres locks, Durable Objects, Temporal and Restate servers do not fit a local, file-based tool, and the tool-loop guards of the harnesses do not apply because our runs hand the tool loop to an external CLI. Code may be lifted only from the MIT and Apache-2.0 repos, with notice. UseAgent and Pane are AGPL-3.0, cmux and Paneflow are GPL-3.0, and the Restate examples and the wiki carry no license, so those are patterns only.

## 2. Question, scope and method

The question: which reference repos are real, what their code shows against six agent loop criteria and seven UI/UX criteria, whether the write-up's specific claims hold and which patterns fit a local, file-based, terminal tool.

Our side is the skill at `.skilled/skills/system-skilled-bots/` (its `README.md`, `ARCHITECTURE.md` and `USER-GUIDE.md` were read first), the runtime under its `runtime/lib/` and the crate at `.skilled/crates/bots-tui/`. A bot is one `BOT.md`, a run is one headless executor child, launchd starts schedule, drain and listener jobs and the state root holds requests, runs, needs-you items and activity. The screen has four tabs, Activity, Inbox, Routines and Chat, and reaches state only through the `bots` CLI [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:666-680].

Method: each repo was found by web search and confirmed through the GitHub API, which gave its canonical owner, license and tree size. Each was shallow-cloned, and nothing in a clone was installed, built or run. Each was then read by targeted search for the mechanism the criterion names (lease, fence, outbox, idempotency, recovery, steer, compaction, stuck, unread, attention, explain), and the hit was read in context. A score is given only where a file was read. "n/s" means not seen in what was read, which is not the same as absent. Scores use 0 to 3: 1 is a partial or implied mechanism, 2 is a working mechanism, 3 is an explicit mechanism with a bound or a guard. Paths below are relative to `specs/system-skilled-bots/context/` unless they start with `.skilled/`.

## 3. Repo confirmation

| Write-up name | Real repo | License | Note |
|---|---|---|---|
| LongHorizon-Harness | `AMAP-ML/LongHorizon-Harness` | MIT | Confirmed |
| OpenMA | `openma-ai/open-managed-agents` | Apache-2.0 | Confirmed |
| OpenMatter | `openma-ai/OpenMatter` | Apache-2.0 | Confirmed by GitHub search. Small, created 2026-08-19, same org as OpenMA |
| UseAgent | `useagenthq/useagent` | AGPL-3.0 | Confirmed. A commercial license is also offered (`COMMERCIAL-LICENSE.md`) |
| Open Inspect | `open-inspect/background-agents` | MIT | Renamed. `ColeMurray/background-agents` redirects |
| Pi | `earendil-works/pi` | MIT | Renamed. `badlogic/pi-mono` redirects |
| TrueForge | `truefoundry/trueforge` | MIT | Confirmed |
| OpenHands SDK | `OpenHands/software-agent-sdk` | MIT | Confirmed |
| Pydantic AI | `pydantic/pydantic-ai` | MIT | Confirmed |
| Restate AI examples | `restatedev/ai-examples` | none found | No license file in the tree, GitHub reports none |
| IronClaw | `nearai/ironclaw` | MIT OR Apache-2.0 | `Cargo.toml` declares both, GitHub shows Apache-2.0 |
| Omnigent | `omnigent-ai/omnigent` | Apache-2.0 | Confirmed |
| OpenAI Codex | `openai/codex` | Apache-2.0 | Confirmed |
| cmux | `manaflow-ai/cmux` | GPL-3.0-or-later | `web/` and `workers/ci-artifacts/` are BUSL-1.1 |
| Paradev (formerly Superset) | `ParadevAI/Paradev` | MIT | Renamed. `superset-sh/superset` redirects, and the code still imports `@superset/panes` |
| Pane (runpane) | `greenfield-inc/Pane` | AGPL-3.0 | Renamed. `dcouple/Pane` redirects |
| Paneflow | `arthjean/paneflow` | GPL-3.0 | Renamed. `ArthurDEV44/paneflow` redirects. A web summary that called it MIT is wrong |
| Emdash | `generalaction/emdash` | Apache-2.0 | Confirmed |
| Herdr | `herdrdev/herdr` | Apache-2.0 | Renamed. `ogulcancelik/herdr` redirects |
| Agent Deck | `asheshgoplani/agent-deck` | MIT | Confirmed |
| Agent Harness Anatomy comparison matrix | `ericfode/agent-harness-wiki` | none found | Inferred match only: `concepts/agent-harness-anatomy.md` and `comparisons/harness-architecture-comparison.md` |
| Inside the Harness | not found | | No page or repo with this title in search |
| Agent Harness Reliability Skill | not found | | Nearest hits were differently named skills |

No clone was skipped for size. The largest working tree was `cmux-main/` at 587 MB.

## 4. Write-up claims checked

| Claim | Verdict | Evidence |
|---|---|---|
| OpenMA uses leases and fencing | Confirmed | `ExecutionLeaseController` aborts the one executor carrying a fence when renewal is rejected [SOURCE: open-managed-agents-main/packages/execution-control/src/index.ts:54-60]. A work claim carries `claim_generation`, and a reclaim, force stop or expired lease ends execution authority [SOURCE: open-managed-agents-main/packages/environment-work-store-sql/src/work-claim.ts:111-119] |
| OpenMA uses an outbox | Partly | What exists is a client-side send outbox in the console [SOURCE: open-managed-agents-main/apps/console/src/lib/session-send-outbox.ts:21-30] and a single-table queue whose pending inputs are replayed "for the outbox" [SOURCE: open-managed-agents-main/packages/agent-harness/src/history/events-to-messages.ts:285-287]. No transactional outbox table was seen |
| UseAgent uses idempotency keys and advisory locks | Confirmed | Runs post with an `Idempotency-Key` header [SOURCE: useagent-main/frontend/lib/create-run.ts:22-28], handoffs carry an `idempotencyKey` [SOURCE: useagent-main/backend/src/bots/handoffs.ts:400] and admission takes `pg_advisory_xact_lock` [SOURCE: useagent-main/backend/src/bots/handoff-admission.ts:43] |
| Pi guards truncated tool calls | Confirmed | A `length` stop fails every tool call in that message instead of running it [SOURCE: pi-main/packages/agent/src/agent-loop.ts:273-278] [SOURCE: pi-main/packages/agent/src/agent-loop.ts:482-503] |
| Pi's `runLoop` has steering and follow-ups | Confirmed | Steering is polled at start, after turn preparation and after tools, and follow-ups restart the outer loop [SOURCE: pi-main/packages/agent/src/agent-loop.ts:185] [SOURCE: pi-main/packages/agent/src/agent-loop.ts:214] [SOURCE: pi-main/packages/agent/src/agent-loop.ts:311] |
| cmux has a notification store | Confirmed | `TerminalNotificationStore` keeps unread counts by tab and surface and persists dismiss tombstones [SOURCE: cmux-main/Sources/TerminalNotificationStore.swift:42-49] [SOURCE: cmux-main/Sources/TerminalNotificationStore.swift:111-120] |
| Herdr explains its status detection | Confirmed | `DetectionExplain` records the matched rule, every evaluated rule, the fallback reason and skipped updates [SOURCE: herdr-main/src/detect/manifest.rs:28-45], and `herdr agent explain` prints it [SOURCE: herdr-main/src/cli/agent.rs:63] |
| Agent Deck has a capability checklist | Partly | What exists is a capability report built from an E2E registry, where each row names how it is tested and its assertion [SOURCE: agent-deck-main/tools/capability-report/report.go:1-7] [SOURCE: agent-deck-main/tools/capability-report/report.go:43-50]. The only UI checklist is a tool-visibility overlay [SOURCE: agent-deck-main/internal/ui/tool_visibility_panel.go:20] |
| Pydantic AI does durable execution with Temporal and Restate | Partly | Temporal, DBOS, Prefect and Hatchet adapters are in the tree [SOURCE: pydantic-ai-main/pydantic_ai_slim/pydantic_ai/durable_exec/temporal/_workflow.py]. Restate is named only as an engine to stay compatible with [SOURCE: pydantic-ai-main/pydantic_ai_slim/pydantic_ai/durable_exec/_spec.py:32]. The Restate adapter is not in this repo, and where it lives is inferred, not checked |
| Codex continues goals | Confirmed | `continue_if_idle` starts a continuation turn for an active goal [SOURCE: codex-main/codex-rs/ext/goal/src/runtime.rs:516-604], and a goal has the statuses Active, Paused, Blocked, UsageLimited, BudgetLimited and Complete [SOURCE: codex-main/codex-rs/protocol/src/protocol.rs:4614-4621] |

## 5. Agent loop scores

Type keeps three kinds apart. A harness owns the model and tool loop. A managed runtime hosts runs for others, usually as a service. An orchestrator drives other harnesses from outside. Our project is a local orchestrator of headless CLI executors, so the orchestrator rows and the durability rows of the runtimes are the closest analogues.

| Repo | Type | Durability | Context | Execution control | Autonomy | Reliability | Extensibility |
|---|---|---|---|---|---|---|---|
| LongHorizon-Harness | Orchestrator | 2 | n/s | 2 | 2 | 1 | 3 |
| OpenMA | Managed runtime | 3 | 2 | 2 | 1 | 3 | 3 |
| OpenMatter | Orchestrator framework | 2 | 2 | 1 | 3 | 3 | 2 |
| UseAgent | Managed runtime | n/s | n/s | n/s | 1 | 3 | 2 |
| Open Inspect | Managed runtime | 2 | n/s | 2 | 2 | 3 | 2 |
| Pi | Harness | 3 | 2 | 3 | 2 | 2 | 3 |
| TrueForge | Harness server | 2 | 3 | n/s | 2 | 2 | 2 |
| OpenHands SDK | Harness | 2 | 2 | 3 | n/s | 3 | 2 |
| Pydantic AI | Harness framework | 3 | n/s | n/s | n/s | 2 | 3 |
| Restate AI examples | Runtime examples | 3 | 1 | 2 | 3 | 2 | 2 |
| IronClaw | Harness and runtime | n/s | n/s | n/s | 2 | 2 | 2 |
| Omnigent | Orchestrator | 2 | n/s | n/s | n/s | 2 | 3 |
| OpenAI Codex | Harness | 2 | 2 | 3 | 3 | 2 | 2 |

Evidence per row:

- **LongHorizon-Harness.** A run rebuilds its finished rounds from an append-only `rounds.jsonl`, latest entry per index wins and a torn tail is skipped [SOURCE: LongHorizon-Harness-main/src/lh_harness/manager.py:2266-2300]. Each agent runs in its own process group so one `killpg` reaps the CLI and its children on timeout, cancel, SIGTERM or SIGHUP [SOURCE: LongHorizon-Harness-main/src/lh_harness/utils/process_group.py:1-14]. One human gate runs at the end of each round on completed, max rounds, needs human or repeated failure [SOURCE: LongHorizon-Harness-main/src/lh_harness/dashboard/gate.py:1-13]. Backends sit behind adapters for Claude Code, Codex, OpenCode and DeepSeek [SOURCE: LongHorizon-Harness-main/src/lh_harness/adapters/].
- **OpenMA.** Fenced leases as in section 4. Recovery appends synthetic tool results for orphaned tool calls at the tail of the log [SOURCE: open-managed-agents-main/ORDERING_DESIGN.md:37] [SOURCE: open-managed-agents-main/packages/session-runtime/src/recovery.ts:67]. Compaction builds its window through the same projection as the model context [SOURCE: open-managed-agents-main/ORDERING_DESIGN.md:27]. Runtime adapters cover Cloudflare, Daytona, E2B, Modal, Vercel and more [SOURCE: open-managed-agents-main/packages/].
- **OpenMatter.** Every accepted event reaches one immutable terminal Reaction, the explicit no-op included [SOURCE: OpenMatter-main/README.md:37-39]. A conversation log has consecutive revisions, idempotent by event id, and a reply is checked against what the Turn has seen [SOURCE: OpenMatter-main/docs/TURN_TOOLS.md:113-137]. Freshness presets decide which newer messages make a reply stale [SOURCE: OpenMatter-main/packages/loop/src/freshness.ts:11-30]. Steering is offered only when the driver declares it [SOURCE: OpenMatter-main/README.md:35].
- **UseAgent.** Idempotency and advisory locks as in section 4. Bots inherit idempotency, intake, skill pinning and fleet limits from the run route [SOURCE: useagent-main/backend/src/bots/routes.ts:59].
- **Open Inspect.** A sweep fails runs left in "starting" for five minutes and runs past their execution deadline [SOURCE: background-agents-main/packages/control-plane/src/scheduler/recovery-service.ts:12-35]. An automation auto-pauses after three consecutive failures, and a compare-and-set on `failure_counted_at` lets one caller count each invocation once [SOURCE: background-agents-main/packages/control-plane/src/scheduler/failure-service.ts:4-40]. Triggers come from cron, Slack and webhooks [SOURCE: background-agents-main/packages/control-plane/src/scheduler/].
- **Pi.** The durable harness counts how many times a crash cut a task off without its state changing, ends it at `restartLimit` and charges an interrupted model request as a failed attempt [SOURCE: pi-main/packages/durable/src/types.ts:774-780] [SOURCE: pi-main/packages/durable/src/harness/generation.ts:292-293]. Steering, follow-ups and the truncated tool-call guard as in section 4. `prepareNextTurn` can swap context, model and thinking level between turns, which is where compaction runs [SOURCE: pi-main/packages/agent/src/agent-loop.ts:194-215].
- **TrueForge.** A paused turn's live stream is restored from the durable log, and an existing stream is never patched [SOURCE: trueforge-main/packages/trueforge/src/runtime/turnEventLogRestore.ts:14-17]. Large tool responses are cut against per-tool and total token thresholds [SOURCE: trueforge-main/packages/trueforge-core/src/core/capabilities/builtins/LargeToolResponse.ts:17-22]. A schedule run gets or creates a session keyed by its run id, so a retry is idempotent [SOURCE: trueforge-main/packages/trueforge/src/controller/scheduleDispatch.ts:71-78].
- **OpenHands SDK.** The stuck detector names five patterns: repeated action and observation, repeated action and error, monologue, alternating cycles and context-window errors. It restarts its window when a stuck conversation resumes [SOURCE: software-agent-sdk-main/openhands-sdk/openhands/sdk/conversation/stuck_detector.py:22-50]. Execution statuses include paused, waiting for confirmation and stuck [SOURCE: software-agent-sdk-main/openhands-sdk/openhands/sdk/conversation/state.py:51-62], and `pause` sits on the conversation [SOURCE: software-agent-sdk-main/openhands-sdk/openhands/sdk/conversation/impl/local_conversation.py:3564].
- **Pydantic AI.** Durable execution through engine adapters, and one shared list of errors no retry can fix [SOURCE: pydantic-ai-main/pydantic_ai_slim/pydantic_ai/durable_exec/_non_retryable.py:1-25].
- **Restate AI examples.** The always-on agents example is the closest product shape to ours: routines, app events, approvals with Allow once, Always or Deny, steering by a newer message, an interrupt that cancels delegated work, a delivery id that deduplicates event work and one revision read for the UI to poll [SOURCE: ai-examples-main/restate-harness/always-on-agents/README.md:16-35]. A routine with nothing new calls `noUpdate` [SOURCE: ai-examples-main/restate-harness/always-on-agents/src/persona/turn.ts:114] [SOURCE: ai-examples-main/restate-harness/always-on-agents/src/persona/tools.ts:104]. The journal claims rest on the README, the journal code was not read.
- **IronClaw.** Triggers have a deterministic fire identity [SOURCE: ironclaw-main/crates/domains/ironclaw_triggers/src/lib.rs:3]. Pausing a recurring trigger skips its elapsed slots, and resuming rebases to the next slot, while a fire-once trigger keeps its slot [SOURCE: ironclaw-main/crates/domains/ironclaw_triggers/src/lib.rs:713-719]. A manual fire is claimed through the active-fire columns, the concurrency boundary [SOURCE: ironclaw-main/crates/domains/ironclaw_triggers/src/lib.rs:1293-1300].
- **Omnigent.** A turn whose host lost its runner is resumed with a fixed notice that tells the agent to check any interrupted operation's outcome before repeating it, at most three times and within a day [SOURCE: omnigent-main/omnigent/session_recovery.py:9-19] [SOURCE: omnigent-main/omnigent/server/host_session_recovery.py:417]. Harnesses plug in under `omnigent/harnesses/`.
- **OpenAI Codex.** Goal continuation and statuses as in section 4. `continue_turn_if_idle` takes the expected previous turn id and refuses if a newer turn has started, and `recover_turn_if_idle` resumes an interrupted turn keeping its id [SOURCE: codex-main/codex-rs/core/src/codex_thread.rs:755-790]. An oversized goal objective is omitted whole so truncation cannot turn a restriction into a grant [SOURCE: codex-main/codex-rs/core/src/context/user_goal.rs:1-3].

## 6. UI/UX scores

| Repo | Status visibility | Navigation | Session switching | Attention management | Terminal fidelity | Keyboard access | Review workflow |
|---|---|---|---|---|---|---|---|
| cmux | 2 | 2 | n/s | 3 | 3 | 2 | n/s |
| Paradev | 2 | n/s | n/s | 3 | n/s | n/s | 1 |
| Pane | 2 | 3 | n/s | 3 | n/s | 2 | n/s |
| Paneflow | 1 | n/s | 2 | n/s | 3 | n/s | n/s |
| Emdash | 2 | n/s | n/s | 2 | n/s | n/s | n/s |
| Herdr | 3 | n/s | n/s | 2 | 2 | n/s | n/s |
| Agent Deck | 2 | n/s | 2 | 3 | n/s | n/s | 2 |

Evidence per row:

- **cmux.** Unread counts by tab and surface, agent attention ids by surface and identity and persisted dismiss tombstones [SOURCE: cmux-main/Sources/TerminalNotificationStore.swift:42-49] [SOURCE: cmux-main/Sources/TerminalNotificationStore.swift:111-120]. A main-actor unread model publishes per-owner projections, so one workspace's change cannot redraw another [SOURCE: cmux-main/Packages/macOS/CmuxNotifications/Sources/CmuxNotifications/SidebarUnreadModel.swift:1-12]. Notification clicks route to the terminal and a digit shortcut picks from the list [SOURCE: cmux-main/Packages/macOS/CmuxNotifications/Sources/CmuxNotifications/NotificationListShortcutDigit.swift]. The terminal is Ghostty [SOURCE: cmux-main/ghostty.h].
- **Paradev.** The notification store keeps only two facts about the user, manual unread marks and a per-terminal seen time. It derives working, permission, idle and review from host bindings, where review means an unseen stop. The seen time must be a host-clock value, never the renderer clock [SOURCE: Paradev-main/apps/desktop/src/renderer/stores/notifications/store.ts:13-32]. A `review-host` app exists [SOURCE: Paradev-main/apps/review-host/], its flow was not read.
- **Pane.** One shared needs-you order puts questions oldest first, then permissions, then waiting terminals. A `+` opens the next one and wraps [SOURCE: Pane-main/shared/controller/needsYou.ts:1-30] [SOURCE: Pane-main/frontend/src/controller/nextNeedsYou.ts:1-40]. A row joins or leaves the attention inbox only after 1500 ms of steady state, so a prompt that clears itself never flickers in [SOURCE: Pane-main/frontend/src/stores/attentionInboxStore.ts:9-15]. A dismissed row returns once the agent works again [SOURCE: Pane-main/frontend/src/stores/attentionInboxStore.ts:16-20].
- **Paneflow.** Terminal emulation is libghostty [SOURCE: paneflow-main/crates/paneflow-libghostty-sys/]. Program resume records are signed OSC bodies with a replay guard and a time window [SOURCE: paneflow-main/crates/paneflow-program-resume/src/lib.rs:1-20].
- **Emdash.** Agent state comes from hook events, with permission, idle and elicitation prompts counted as attention [SOURCE: emdash-main/packages/core/src/runtimes/tui-agents/node/runtime/agent-state.ts:11-15]. The automations scheduler caps concurrent runs at four and marks a skipped run with a step and a code [SOURCE: emdash-main/packages/core/src/runtimes/automations/node/scheduling/scheduler.ts:17] [SOURCE: emdash-main/packages/core/src/runtimes/automations/node/scheduling/scheduler.ts:186-201].
- **Herdr.** Explained detection as in section 4, with per-agent TOML manifests [SOURCE: herdr-main/src/detect/manifests/claude.toml]. States are idle, working and blocked [SOURCE: herdr-main/src/detect/manifest.rs:219-231].
- **Agent Deck.** `needsme` reads every local profile and remote in parallel, read-only, with a three-second budget per host and a `waiting_since` per row [SOURCE: agent-deck-main/internal/needsme/needsme.go:1-30]. One package owns the hook-to-status mapping after three copies drifted [SOURCE: agent-deck-main/internal/sessionstatus/sessionstatus.go:1-14]. The capability report is in section 4.

## 7. What fits our project: logic

Each row names what we already have, so the delta is honest. Sizes are rough estimates from the touched modules, not measured.

| Rank | Pattern and source | What we have today | Where it lands | Rough size | License for a lift |
|---|---|---|---|---|---|
| 1 | Bounded recovery of an orphaned claim with a recovery preamble (Omnigent `session_recovery.py:9-19`, Pi `restartLimit` in `durable/src/types.ts:774-780`) | The drain quarantines every orphaned claim, because the dead drain may already have dispatched it [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:358-369]. A human must clear each one | `request-drain.ts` orphan loop, `request-queue.ts` attempts, a recovery block in the `dispatch.ts` prompt sections. Opt in per bot, and skip recovery when the result ledger already holds a result for that run | 150 to 250 lines of TypeScript plus tests | Apache-2.0 and MIT. Pattern only, no code needed |
| 2 | A no-update outcome (Restate `noUpdate` in `persona/turn.ts:114`, OpenMatter explicit no-op Reaction) | A completed run always delivers, and a failed one is quieted only within a streak [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:167-172] | A marker beside the decision marker in `dispatch.ts`, a `no-update` outcome in `run-record.ts`, a skip in `resolveDeliveryEntries` and a quiet group in `activity.ts` | 150 to 250 lines | Restate has no license, so pattern only. OpenMatter is Apache-2.0 |
| 3 | Goal continuation with statuses and a budget (Codex `ext/goal/src/runtime.rs:516-604`, `protocol.rs:4614-4621`) | The chain planner queues approved workflow steps after a completed run [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:443] | A `goal` field in `definition.ts`, a continuation request in `chain.ts` keyed by the previous run id so two drains cannot both continue, plus active, blocked, budget-limited and complete statuses on the routine record | 250 to 400 lines | Apache-2.0 |
| 4 | A post-run check and a repeated-failure gate (LongHorizon-Harness auditor and `gate.py:1-13`) | A precheck runs before dispatch with a 60-second bound [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:149], and the fatigue stop raises a notice on a streak [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:489-495] | A `postcheck` command beside `precheck` in `runner.ts`, a failed check recorded as its own failure class, so a run that claimed success and failed its check counts toward fatigue | 100 to 200 lines | MIT |
| 5 | A freshness check before a chat reply lands (OpenMatter `freshness.ts:11-30`, `TURN_TOOLS.md:113-137`) | A chat message queues one run and the reply is queued to the same chat [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:513-537] | Record the conversation tail at run start in `conversation.ts`, compare it before the send in `delivery.ts` and mark a reply that newer human messages overtook, or queue one follow-up run | 100 to 200 lines | Apache-2.0 |

Next in line: OpenHands' stuck patterns as a sharper fatigue cause, where the same failure detail N times reads as stuck rather than a plain streak [SOURCE: software-agent-sdk-main/openhands-sdk/openhands/sdk/conversation/stuck_detector.py:22-30], and IronClaw's pause rule, skip elapsed slots on resume but keep a fire-once slot, as a check against our slot accounting [SOURCE: ironclaw-main/crates/domains/ironclaw_triggers/src/lib.rs:713-719]. Open Inspect's auto-pause at three failures already has a counterpart in our fatigue stop, so it is parity, not a gap.

## 8. What fits our project: UI/UX

The crate reads no state file and reaches state only through the CLI [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:666], so a pattern that needs stored UI state either lives in memory for one screen session or goes through a new CLI verb.

| Rank | Pattern and source | What we have today | Where it lands | Rough size | License for a lift |
|---|---|---|---|---|---|
| 1 | An explained status (Herdr `DetectionExplain`, `manifest.rs:28-45`) | `bots activity` groups each bot as needs you, working, scheduled, done, stopped, failed or recurring, with no reason attached | A `reason` field per row from the grouping in `activity.ts`, carried in the `--json` payload, drawn in the `d` detail (`.skilled/crates/bots-tui/src/components/detail_block.rs`) and printed by `bots activity --explain <bot>` | 100 to 200 lines of TypeScript and about 60 of Rust, plus a contract number bump | Apache-2.0 |
| 2 | One needs-you order and a jump key (Pane `needsYou.ts:1-30`) | The Inbox tab lists items. No key jumps to the next waiting item from another tab, and the shell binds `[`, `]`, `/`, `?`, `r` and `d` [SOURCE: .skilled/crates/bots-tui/src/keys/shell.rs:58-157] | One order function in `state/rows.rs` (decision items oldest first, then the rest), one key in `keys/shell.rs` that switches to the Inbox and selects the next item, wrapping | 80 to 150 lines of Rust | AGPL-3.0, pattern only |
| 3 | Unread marks from a last-seen point (Paradev `store.ts:13-32`) | The screen notifies when the waiting count changes [SOURCE: .skilled/crates/bots-tui/src/app.rs:488], with no per-row unread state | Keep the last-seen run id per bot in memory, mark Activity rows and tab titles whose newest run is newer and use the run record's own time, never the screen clock, as Paradev does | 100 to 150 lines of Rust | MIT |
| 4 | A hold window before an attention notice (Pane `ATTENTION_INBOX_HOLD_MS`, cmux tombstones) | One notice per waiting-count change at a 5 or 10 second poll [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:682] | Notify only when the higher count holds across two polls, and keep the ids already notified so an item that returns is not announced twice | 40 to 80 lines of Rust | AGPL-3.0 and GPL-3.0, pattern only |
| 5 | A capability report tied to tests (Agent Deck `report.go:1-50`) | The feature catalog and the playbook list capabilities and scenarios, with no single report of which scenario or test proves which row | A skill-level script that joins `feature-catalog/feature-catalog.md` rows to playbook scenario ids and test files and prints pass, fail or not run | about 200 lines of Node | MIT, but a Go to Node port, so pattern |

Next in line: Agent Deck's `waiting_since` as a wait age on Inbox rows [SOURCE: agent-deck-main/internal/needsme/needsme.go:29-30], and its rule that one module owns the status mapping, which our runtime already follows with one grouping in `activity.ts` read by the CLI and the screen.

## 9. What does not fit and why

| Pattern | Source | Why it does not fit |
|---|---|---|
| Cloud sandboxes and sandbox adapters | OpenMA, UseAgent, Open Inspect, TrueForge, Omnigent | A bot runs on the operator's machine, in the checkout or a numbered worktree. A remote sandbox needs an account, a network path and a server |
| Server control planes, Durable Objects, Redis streams | OpenMA, Open Inspect, TrueForge | There is no server. launchd starts each job and the state root is files |
| Postgres advisory locks and transactional idempotency tables | UseAgent | Our equivalents are the exclusive seen marker, claim by rename and the lease file. A database adds a service for no new guarantee |
| Temporal, DBOS, Prefect or Restate durable engines | Pydantic AI, Restate examples | Each needs a running engine. Our durability unit is one run with a record, not a journaled step |
| Tool-loop guards: truncated tool calls, steering mid-turn, compaction, large tool response trimming | Pi, OpenHands SDK, TrueForge, Codex | The executor CLI owns the tool loop and the context. A run cannot be steered mid-turn because it is one headless child. Our lever is the prompt and the next run |
| Terminal emulation, PTY hosting, GPU rendering | cmux, Paneflow, Herdr, Paradev | The screen draws CLI reads. It hosts no agent terminal, so screen-scraping status detection has nothing to read |
| Electron, SwiftUI or GPUI surfaces | Paradev, Emdash, Pane, cmux, Paneflow | Desktop app work is out of scope for the terminal screen |
| Any code lift from AGPL, GPL, BUSL or unlicensed trees | UseAgent, Pane, cmux, Paneflow, Restate examples, the wiki | Only MIT and Apache-2.0 code may be lifted, with notice in `THIRD_PARTY_NOTICES.md` |

## 10. Limits of this review

- One reviewer read the code by targeted search, so a mechanism outside the searched terms can be missing from a score. "n/s" marks what was not seen, not what is absent.
- No repo was built or run, so every claim is about code as written, not about behavior.
- The Restate journal guarantees, the Paradev review flow and the IronClaw approvals crate were named from READMEs or folder names and not read in depth.
- Sizes in sections 7 and 8 are estimates from the modules they touch.
