# Deep Research Synthesis — Event-Driven Loops and Multi-Bot Workflows for Skilled Bots

## 1. Research Metadata

| Field | Value |
|---|---|
| Session id | `fanout-vibe-1795969355802-xq63ou` |
| Lineage | `vibe` (child 002 of phase 16) |
| Executor | `cli-mistral-vibe`, model `deepseek-flash` |
| Iterations | 15 of 15 (`stopPolicy: max-iterations`) |
| Depth mode | `expansive` |
| Convergence threshold | 0.05 (telemetry only; the run was required to reach the cap) |
| Findings recorded | 134 |
| Key questions | 7 answered, 0 open |
| Frontier | 7 nodes admitted, all answered; 8 proposals pruned at the run-wide node cap |
| Write surface | `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/lineages/vibe` only |

## 2. Executive Summary

The runtime already has the hard half of an event-driven loop and none of the authoring half. A ClickUp code review status can become a queued run today with no new mechanism at all: `bots enqueue` takes a source, an event id and a prompt, derives a stable idempotency key from `<source>:<eventId>`, writes a seen marker before it renames the request into place, and the runner picks it up. What is missing is everything around that: a trigger kind that names ClickUp, a receiver that can accept a delivery, a file that says which bot runs on which event, a command that writes that file, and a check that refuses a malformed one before a run is spent.

The single most load-bearing fact in this research is a ten-item list. `CHILD_REFUSED_VERBS` in `.skilled/bin/bots.cjs` refuses `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` to any bot child, and the comment above it states the rule that keeps the list honest: a new verb joins the list unless it is a pure read. Every recommendation below is shaped by that rule. A workflow may name several bots as independent steps a human or a scheduler starts; it may never let one bot start, queue, schedule or answer another.

The second most load-bearing fact is a floor. `ROUTINE_FLOOR_SECONDS` is 900, so no bot polls more often than every fifteen minutes, and `renderTrigger` reads only `starts[0]` while `definition.routine-starts-multiple` refuses a second start outright. A workflow that needs both a webhook and a schedule is therefore two bots, not one bot with two triggers.

Ranked by value against cost, the first four opportunities are all S-cost and all reuse machinery that exists: a workflow file format with a read-only check verb, a `workflow.*` invariant family in the existing checker, a fifth hub mode with a Bash allowlist, and a template set with a recipe gallery. The expensive one is a webhook receiver, because it needs five mechanisms — a receiver, a verifier, a dedupe key, a replay window and a tunnel — where the runtime has one.

## 3. Research Question & Objectives

How should skilled bots let a repo user build event-driven loops and multi-bot workflows, with a code review loop that starts when a ClickUp task moves to a code review status as the worked case?

Seven areas were in scope:

1. External event triggers: webhook intake, polling, and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window.
2. How an event becomes a queued run.
3. A create-workflow command, or an extension of `/bots:author`, with guided prompts and templates.
4. Workflow templates and a recipe gallery.
5. Multi-bot composition that never lets a bot start, queue, schedule or answer another bot.
6. How the `system-skilled-bots` hub, its modes and the skill advisor should route make-a-workflow requests.
7. What `/doctor:bots` should check for workflows.

Three source families were read: the runtime (`.skilled/bin/bots.cjs`, `runtime/lib`, the BOT.md template, the hub registry), the OpenBot source, and the web on n8n, Zapier, GitHub Actions, Temporal, agent schedulers and ClickUp's webhook docs.

## 4. Method

Fifteen expansive iterations, each with a named focus, three to five research actions, a written iteration file, one canonical record through the append gateway and a reducer refresh. The frontier admitted seven nodes and pruned eight proposals at the run-wide node cap, so iterations 8 to 15 broadened the angle instead of deepening a node.

Evidence discipline: every product claim carries `[SOURCE: path:line]`, every web claim carries its URL, and every derived conclusion carries `[INFERENCE: ...]`. Two source weaknesses are named rather than smoothed: the GitHub retry and timeout facts come from a third-party guide that states it checked the docs, and the Zapier polling minutes come from a beginner's guide rather than Zapier's pricing page.

One finding was corrected mid-run. Iteration 10 read `renderTrigger`'s `starts[0]` and concluded a second start is silently inert; iteration 13 found `definition.routine-starts-multiple` in the checker's hard invariant list, which refuses a second start outright. The correction is recorded in iteration 13 and the corrected reading is used throughout this document.

## 5. The Trigger Surface Today — Four Kinds, One Start, One Floor

`TRIGGER_KINDS` is `['cron', 'queue', 'git-hook', 'manual']`, and each kind has its own allowed key set in `TRIGGER_KEYS`, with an unknown key refused as `unknown-key`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:133]

Four properties bound what a trigger can be:

- **One start.** `renderTrigger` returns `starts[0]`, and `definition.routine-starts-multiple` refuses a routine that lists more than one. A bot has exactly one trigger. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]
- **One floor.** `ROUTINE_FLOOR_SECONDS` is 900 and `checkRoutineFloor` refuses anything under it with the detail `"<expression>" is under the 900-second floor`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:247]
- **Cron only schedules.** The installer refuses any other kind with `trigger-not-cron`, so a queue or git-hook bot has no job file. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:617]
- **Late cron validation.** A cron expression is only checked non-empty and trimmed when the definition is read; `translateCron` validates it at install time and can refuse it as `schedule-untranslatable`. The translator is the only cron reader in the hub. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:177] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:625] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:1]

A scheduled fire carries two environment markers: `SKILLED_BOTS_SCHEDULED_FIRE=1`, which only the installed job file may set, and `SKILLED_BOTS_OPERATOR`, the operator pinned into the job at install time. [SOURCE: .skilled/bin/bots.cjs:195] [SOURCE: .skilled/bin/bots.cjs:203]

## 6. External Event Triggers — Webhook Intake, Polling, and the Three Provider Models

### 6.1 The three provider models

| Property | ClickUp | GitHub | Linear |
|---|---|---|---|
| Signature header | `X-Signature`, HMAC-SHA256 | `X-Hub-Signature-256`, `sha256=` + hex HMAC | own header |
| Dedupe key | `{{webhook_id}}:{{history_item_id}}` | `X-GitHub-Delivery` GUID | delivery-scoped |
| Receiver deadline | not documented | 10 seconds | 5 seconds |
| Retry | provider-side | none; manual redelivery of 3 days | 3 attempts at 1 min, 1 h, 6 h |
| Public endpoint | required | required | required, HTTPS, non-localhost |

ClickUp's dedupe key is the only one of the three that names the domain event rather than the delivery, which is why it is the right model for a first trigger kind: a redelivered GitHub event carries a new delivery id and would be processed twice. [SOURCE: https://developer.clickup.com/docs/webhooks.md] [SOURCE: https://webhookadmin.com/en/blog/github-webhooks-guide/]

GitHub's signature shape is already implemented in this runtime. The WhatsApp receiver matches `^sha256=([0-9a-fA-F]{64})$` and compares with `timingSafeEqual`, which is exactly what GitHub's own guidance asks for. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:247] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries]

Linear's retry schedule is the strongest argument for a durable local queue: a receiver down for more than about seven hours loses the event permanently and needs a human to re-enable the webhook. [SOURCE: https://linear.app/developers/webhooks]

### 6.2 The replay window

A signature alone does not stop a replay. The defence is to fold a timestamp into the signed material and reject anything older than a short window of about five minutes, because an attacker cannot move the timestamp without invalidating the signature. None of the three providers' signatures carries a timestamp the receiver is told to check, so a replay window has to be built from the payload's own timestamps or from the dedupe key. [SOURCE: https://oatllo.com/webhook-design-best-practices]

### 6.3 The localhost tension

The runtime's only HTTP receiver binds `127.0.0.1` on port 8787. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:57] Every hosted webhook model assumes a public endpoint, so a local-first runtime needs either a tunnel the operator runs or a relay. This is the single largest cost in the whole research: a webhook trigger kind needs a receiver, a verifier, a dedupe key, a replay window and a tunnel — five mechanisms where the runtime has one.

### 6.4 Polling as the fallback

Polling needs no receiver and no tunnel, and the cron trigger plus a precheck already covers it. What it cannot do is run faster than every fifteen minutes, and it keeps no cursor: the only state a cron bot carries between fires is whatever its own precheck and its own files hold. ClickUp rate-limits per token and answers HTTP 429 at the cap, and polling too frequently is the fastest way to reach it, so a poller must widen intervals and consolidate queries where the endpoint supports filtering. [SOURCE: https://developer.clickup.com/docs/rate-limits] [SOURCE: https://consultevo.com/clickup-api-rate-limits-guide/]

## 7. From Event to Queued Run — the Intake Contract

The intake path exists and is well guarded. `bots enqueue` is a first-class verb, and `enqueue --git-commit` is the one multi-bot fan-out the runtime has. [SOURCE: .skilled/bin/bots.cjs:46] [SOURCE: .skilled/bin/bots.cjs:49]

The idempotency contract is four functions deep:

- `deriveIdempotencyKey` builds `<source>:<eventId>`, with `SOURCE_PATTERN` constraining the source. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:105]
- `eventDigest` and `deriveRequestId` produce a stable `rq-<32hex>` request id. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:129] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:135]
- The seen marker is written with the `wx` flag before the rename into place, which is what makes a duplicate delivery cheap to refuse; the module documents the crash tradeoff at its head. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:163] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:14]
- `finishRequest` closes the request, and `REQUEST_FOLDERS` names the six folders a request moves through. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:388] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:55]

Retention is bounded by four settings in `RetentionConfig` with `DEFAULT_RETENTION` supplying the defaults, and `gitHookTrigger` is the one trigger-specific retention knob. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:32] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:87] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:53]

Traceability is the gap. A run record carries `RequestJoin` and `DispatchSnapshot` with `FIELD_GROUPS` deciding what is projected, and the status index and status view read those groups — but nothing in the record names a workflow or a step, because there is no workflow. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:102] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:274] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:289] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:667]

## 8. Authoring a Workflow — Command, Templates and the Recipe Gallery

### 8.1 Why not extend `/bots:author`

The author mode's tool surface is `Read`, `Write`, `Edit`, `Grep`, `Glob` with `Bash` and `Task` forbidden. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28] A create-workflow command needs to run the checker and, on install, the installer — both of which are `bots.cjs` invocations. Extending author would route the user to a packet that cannot validate its own output.

The four modes split cleanly on this axis: author has Write without Bash; run, schedule and status have Bash without Write. No mode has both. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:5]

### 8.2 The template's existing levers

The BOT.md template already carries the three fields a workflow step would compose:

- `precheck` runs a command first and skips the run on a non-zero exit or `[SILENT]` output, in the reduced environment every executor kind admits, so a precheck never gets more than a child would. Its two skip reasons are `precheck-failed` and `precheck-silent`. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:40] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:219] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:161]
- `skills` carries whole SKILL.md files into a prompt with a 16384-byte per-skill cap and a 20480-byte list cap — the only way one bot's instructions reach another bot's run, as text. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:38]
- `isolation: worktree` gives a bot its own tree just before dispatch, so two bots in one workflow cannot collide on the same files if both declare it. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:22]

### 8.3 The recipe gallery

The hub's feature catalog is already a browsable library — 33 markdown files across 17 folders and 18 sections — and it is the natural seed for a recipe gallery. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog.md:3] [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog.md:10] [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog.md:20] The commit-triggered request recipe is the closest existing worked example. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:4] [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:22]

n8n's template gallery is the comparable: a browsable, importable library rather than a prose catalogue. [SOURCE: https://docs.n8n.io/workflows/templates/]

## 9. Multi-Bot Composition Under the Child-Write Bar

### 9.1 The enforcement point

`CHILD_REFUSED_VERBS` refuses ten verbs to a bot child, and the comment above it states the design rule: every verb whose every form writes is refused, a verb with a read form gets its own check, and a new verb joins the list unless it is a pure read. [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/bin/bots.cjs:209]

The marker that makes the refusal possible is `SKILLED_BOT_RUN_ID`, set on every dispatch beside `AI_SESSION_CHILD=1`, and excluded from the known-secrets scan so it is never redacted out of a child's environment. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:534] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:469] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:268]

The one existing bot-to-bot guard outside the CLI is a shell condition: the post-commit hook skips its bots leg when `SKILLED_BOT_RUN_ID` is set. [SOURCE: .skilled/scripts/git-hooks/post-commit:136]

### 9.2 What composition is allowed

A workflow may name several bots as independent steps that a human or a scheduler starts. It may not enqueue the next step, answer another bot's needs-you item, or resolve a bot id inside a prompt into a dispatch. The legitimate cross-bot channels are text (`skills`), a gate (`precheck`) and file isolation (`isolation: worktree`).

### 9.3 The lease is the concurrency model

The runtime's lease is the analogue of a GitHub Actions concurrency group with one pending slot and no queue: a fire that finds the lease held is skipped with the reason `lease-held` rather than held pending. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6] GitHub Actions holds one running and one pending run and defaults `cancel-in-progress` to false; the runtime drops instead of holding, and that is the correct shape here because a pending run is a queued run. [SOURCE: https://blog.stephane-robert.info/en/docs/pipeline-cicd/github/optimiser/concurrency/]

### 9.4 What the comparables teach

Temporal's signals let a workflow durably wait for a human approval without polling or consuming compute — the closest published analogue to the needs-you item. [SOURCE: https://www.datasops.com/blog/temporal-workflow-engine] Its replay model needs an append-only event history per workflow, which would be a second execution model beside the runtime's one-run-one-record. Zapier's polling floor is a plan property (15 minutes Free, 2 Professional, 1 Team) and its polling checks never consume a task, so a poller's cost is invisible to the quota — the opposite of the runtime, where every fire is a run with a record. [SOURCE: https://yehonatandev.com/blog/what-is-zapier-beginners-guide]

None of the four comparables treats agent-to-agent dispatch as a first-class primitive. That supports the child-write bar rather than challenging it.

## 10. Hub Routing and `/doctor:bots` Checks

### 10.1 Routing

The hub has exactly four modes and the registry's description says the advisor routes the hub identity while the hub selects one of four workflow packets. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:5]

Four router properties decide what a make-a-workflow request does today:

- `defaultMode` is `null` and the `defer` outcome asks which mode the reader means. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:5]
- The tie-break order is `["status", "author", "schedule", "run"]`. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:7]
- `discoveryClasses` holds only `hub-identity`, and a prompt matching only hub vocabulary scores zero modes and defers. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:19] [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:22]
- `orderedKeywordBlockers` is `["authoring", "building", "creating", "writing"]`, so the two most natural phrasings of a make-a-workflow request suppress ordered matching. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:24]

The `author-workflow` class holds only `bot.md`, `new bot`, `bots:author` and `bot template`, so there is no workflow vocabulary anywhere in the router and "make a workflow" scores zero and defers. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:55] `ambiguityDelta` is 1, so two modes within one point produce an ordered bundle. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:6]

The status mode's bash allowlist names four exact command strings rather than a verb family — the pattern a workflow mode would copy, because a new verb cannot be reached by widening a prefix. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:90]

### 10.2 `/doctor:bots`

The checker enumerates 31 hard invariant ids, and its comment states the naming rule: a parse or config refusal reports as `definition.<reason>` or `config.<reason>`, a cron refusal under the translator's own id, so every refusal is named even when unlisted. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:34] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]

Nine of the 31 are trigger- or routine-shape checks, which is the precedent a workflow check follows: shape checks live in the same list as the definition checks. `ADVISORY_INVARIANTS` is empty by design, so `--strict` currently changes nothing. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79]

`/doctor:bots` is a read-only router that runs the checker once and names each failed invariant, and it must not edit a `BOT.md` because the `bots-author` mode owns every edit. [SOURCE: .skilled/commands/doctor/bots.md:1] [SOURCE: .skilled/commands/doctor/bots.md:20]

## 11. Recommendations

Ranked by value against cost. Value is measured against the worked case: High means a ClickUp code review status loop becomes possible, Medium means it becomes cheaper or safer, Low means it becomes better documented. Cost is S when the change touches one file family and adds no new invariant id, M when it adds an invariant id family or a hub mode, and L when it adds a new execution model.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
| WF-01 | A workflow file format plus a read-only `workflow check` verb that reuses the existing checker | Authoring | High | S | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] | Phase 018-workflow-format: scope = a workflow file schema and a read-only check verb; files = `.skilled/bin/bots.cjs`, `runtime/lib/workflow.ts`, `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`; first check = `node .skilled/bin/bots.cjs workflow check` exits 0 on a valid file and 1 on a malformed one |
| WF-02 | A `workflow.*` invariant family beside the nine routine-shape ids in the existing checker | Doctor | High | S | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:34] | Phase 018-workflow-format: scope = new invariant ids in the hard list; files = `scripts/bot-check.cjs`, `runtime/tests/bot-check.vitest.ts`, `acceptance-criteria.md`; first check = the checker names a `workflow.*` id for a malformed workflow file |
| WF-03 | A fifth hub mode `workflow` with a Bash allowlist of the check verb | Routing | High | S | [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28] | Phase 019-workflow-mode: scope = a fifth mode entry plus router vocabulary; files = `mode-registry.json`, `hub-router.json`, `bots-workflow/SKILL.md`, `acceptance-criteria.md`; first check = `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints 5 |
| WF-04 | Workflow templates and a recipe gallery seeded from the feature catalog | Templates | High | S | [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog.md:3] | Phase 020-workflow-templates: scope = three templates and a gallery index; files = `assets/workflow-templates/`, `feature-catalog.md`, `spec.md`, `acceptance-criteria.md`; first check = `ls .skilled/skills/system-skilled-bots/assets/workflow-templates/` lists three markdown files |
| WF-05 | A workflow step that composes the precheck gate, the skills channel and the lease with no new runtime code | Composition | High | S | [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:40] | Phase 022-workflow-composition: scope = a step shape naming a bot and a precheck; files = `runtime/lib/workflow.ts`, `assets/bot-template.txt`, `spec.md`, `acceptance-criteria.md`; first check = a two-step workflow whose second precheck exits non-zero records `precheck-failed` and starts no run |
| WF-06 | A `clickup` trigger kind that maps `taskStatusUpdated` onto the existing enqueue path | Triggers | High | M | [SOURCE: https://developer.clickup.com/docs/webhooks.md] | Phase 021-clickup-trigger: scope = a fifth trigger kind and its event-to-request mapping; files = `runtime/lib/definition.ts`, `runtime/lib/request-record.ts`, `bots.cjs`, `acceptance-criteria.md`; first check = a definition with `trigger.kind: clickup` passes the checker and an unknown trigger key is still refused |
| WF-07 | A local webhook receiver reusing the WhatsApp signature shape and ClickUp's dedupe key | Triggers | High | L | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242] | Phase 023-webhook-intake: scope = a receiver, a verifier, a dedupe key and a replay window; files = `runtime/lib/webhook-intake.ts`, `runtime/lib/request-record.ts`, `bots.cjs`, `acceptance-criteria.md`; first check = a replayed payload with the same `webhook_id:history_item_id` records one request, not two |
| WF-08 | A `workflow` field group on the run record so a run names the workflow and step that produced it | Intake | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90] | Phase 024-run-traceability: scope = one field group on the run record and its status index; files = `runtime/lib/run-record.ts`, `runtime/lib/status-index.ts`, `spec.md`, `acceptance-criteria.md`; first check = `bots status --json` shows a `workflow` key on a run started by a workflow |
| WF-09 | A poll cursor on the cron trigger so a polling bot resumes from its last watermark | Triggers | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] | Phase 025-poll-cursor: scope = a cursor field and its state path; files = `runtime/lib/definition.ts`, `runtime/lib/state-root.ts`, `runtime/lib/runner.ts`, `acceptance-criteria.md`; first check = two consecutive fires read different cursors and the second starts where the first stopped |
| WF-10 | A replay-window check inside the verifier that refuses a payload older than five minutes | Triggers | Medium | M | [SOURCE: https://oatllo.com/webhook-design-best-practices] | Phase 023-webhook-intake: scope = a timestamp check inside the verifier; files = `runtime/lib/webhook-intake.ts`, `runtime/tests/webhook-intake.vitest.ts`, `acceptance-criteria.md`; first check = a correctly signed payload stamped ten minutes ago is refused with a named reason |
| WF-11 | A `/doctor:bots` presentation block that reports workflow findings beside bot findings | Doctor | Low | S | [SOURCE: .skilled/commands/doctor/bots.md:20] | Phase 026-doctor-workflows: scope = one presentation section and its router line; files = `commands/doctor/assets/doctor-bots-presentation.txt`, `commands/doctor/bots.md`, `acceptance-criteria.md`; first check = `rg -c workflow commands/doctor/assets/doctor-bots-presentation.txt` prints at least 1 |
| WF-12 | An operator guide for reaching a local receiver from a hosted provider | Triggers | Low | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] | Phase 027-webhook-tunnel: scope = an operator guide and its precheck; files = `017-user-and-install-guides/`, `runtime/lib/webhook-intake.ts`, `acceptance-criteria.md`; first check = the guide's precheck command exits 0 when a tunnel is up and 1 when it is down |

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| A hosted webhook receiver that binds a public interface | The runtime's only receiver binds `127.0.0.1`; a public bind would be a new security posture, not a new trigger | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] | 11, 15 |
| A sub-fifteen-minute poller | `ROUTINE_FLOOR_SECONDS` is 900 and the installer checks it on every install | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] | 10, 15 |
| A bot with two triggers, one webhook and one cron | `definition.routine-starts-multiple` refuses a second start outright | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] | 10, 13 |
| A workflow step that enqueues the next step | `enqueue` is in `CHILD_REFUSED_VERBS`, and the post-commit leg already refuses inside a run | [SOURCE: .skilled/bin/bots.cjs:211] | 9, 10 |
| A workflow step that answers another bot's needs-you item | `answer` is in `CHILD_REFUSED_VERBS` and needs a tty unless the actor is the operator | [SOURCE: .skilled/bin/bots.cjs:211] | 9 |
| Composing by naming another bot's id inside a prompt | Nothing in the runtime resolves a bot id inside a prompt into a dispatch | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:534] | 9 |
| Following GitHub's delivery-id dedupe key | A delivery id changes on every redelivery, so a redelivered event would be processed twice | [SOURCE: https://webhookadmin.com/en/blog/github-webhooks-guide/] | 11 |
| Following Linear's retry model | Three attempts over seven hours then a manual re-enable is a worse contract than a durable local queue | [SOURCE: https://linear.app/developers/webhooks] | 11 |
| Relying on a signature check alone for replay defence | No provider signature carries a timestamp the receiver is told to check | [SOURCE: https://oatllo.com/webhook-design-best-practices] | 11 |
| Copying Temporal's replay model | It needs an append-only event history per workflow and a deterministic worker, a second execution model | [SOURCE: https://www.datasops.com/blog/temporal-workflow-engine] | 12 |
| Copying Zapier's plan-dependent polling floor | It would put a billing concept inside a definition file | [SOURCE: https://yehonatandev.com/blog/what-is-zapier-beginners-guide] | 12 |
| Copying GitHub Actions' pending slot | A pending run is a queued run, which the child-write bar forbids a bot from creating | [SOURCE: https://blog.stephane-robert.info/en/docs/pipeline-cicd/github/optimiser/concurrency/] | 12 |
| A second checker for workflow files | The existing checker already carries nine trigger-shape invariants beside the definition ones | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] | 13 |
| Making a workflow check advisory | `ADVISORY_INVARIANTS` is empty by design, so `--strict` is a no-op today | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79] | 13 |
| Checking a workflow at run time instead of at check time | A workflow that only failed at dispatch would already have spent a run record | [SOURCE: .skilled/commands/doctor/bots.md:1] | 13 |
| Adding workflow vocabulary to `author-workflow` without a fifth mode | The author mode forbids Bash, so the route would reach a packet that cannot validate its own output | [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28] | 14 |
| Adding workflow keywords to `hub-identity` | A hub-identity match scores zero modes and defers, so the request would get a question, not a route | [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:22] | 14 |
| Relying on ordered keywords for workflow phrasing | `orderedKeywordBlockers` already contains `creating` and `writing` | [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:24] | 14 |
| Validating cron syntax at definition-read time | The translator is the single cron reader; a second validator would be a second source of truth | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:1] | 10 |
| Ranking opportunities by value alone | The three dropped shapes are all high-value in the abstract and all impossible here | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] | 15 |
| Giving a plan seed a task list | It would duplicate `tasks.md` and go stale the moment the phase started | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md:1] | 15 |

## Divergence Map

Where this lineage's reading departs from the obvious one, and why.

| Point | The obvious reading | This lineage's reading | Basis |
|---|---|---|---|
| Multi-trigger bots | A bot can list several starts and the first wins | A second start is refused, not ignored | `definition.routine-starts-multiple` is a hard invariant; iteration 10 read the renderer alone and iteration 13 corrected it |
| Webhook intake | Add a receiver and a signature check | Add five mechanisms, one of which is a tunnel | The only receiver binds `127.0.0.1`; all three providers require a public endpoint |
| Dedupe key | Use the provider's delivery id | Use ClickUp's `webhook_id:history_item_id` | A delivery id changes on redelivery; a domain-event id does not |
| Concurrency | Add a pending queue like GitHub Actions | Keep the lease's drop-on-held behaviour | A pending run is a queued run, which the child-write bar forbids |
| Authoring route | Extend `/bots:author` with workflow prompts | Add a fifth mode with a Bash allowlist | Author forbids Bash, so it cannot run the checker or the installer |
| Doctor checks | Add a separate workflow checker | Add a `workflow.*` family to the existing list | Nine of the 31 ids are already trigger-shape checks |
| Polling | A poller needs a cursor in the runtime | A poller's watermark is the bot's own problem today | No cursor field exists; the cron trigger carries no state between fires |
| Composition | A workflow orchestrates bots | A workflow names independent steps a human or scheduler starts | `CHILD_REFUSED_VERBS` refuses all ten write verbs to a child |

## 12. Open Questions

None remain open. All seven key questions were answered:

1. What the trigger surface is today, and what bounds it — answered in section 5.
2. Which webhook model a first trigger kind should follow — answered in section 6.1.
3. How an event becomes a queued run — answered in section 7.
4. Whether to extend `/bots:author` or add a command — answered in section 8.1.
5. What composition is allowed under the child-write bar — answered in section 9.
6. How the hub should route a make-a-workflow request — answered in section 10.1.
7. What `/doctor:bots` should check — answered in section 10.2.

Two questions were deferred rather than answered, and both are recorded in the iteration files rather than here as open: whether a future `workflow` verb should own a poll cursor (iteration 10), and whether a second provider should be a second trigger kind or a provider field on one kind (iteration 11).

## 13. Risks & Caveats

- **Two web claims rest on secondary sources.** The GitHub ten-second timeout, no-retry and three-day redelivery facts come from a third-party guide that states it checked the docs on 2026-09-27, and the Zapier polling minutes come from a beginner's guide rather than Zapier's pricing page. The shape of both claims is safe; the exact numbers should be re-checked before either reaches a plan seed.
- **The OpenBot snapshot has no backend package.** Its trigger models (`goalTrigger`, `goalTriggerKind`, `goalTriggerFilter`, `webhookTriggerConfig`, `emailTriggerConfig`) are generated API types only, so no signature-verification code was available to compare. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/webhookTriggerConfig.ts:9]
- **The Value and Cost columns are this research's judgement.** The repo has no scoring rubric, so the calibration in section 11 is an inference defended in the Evidence cell rather than a rule cited from a file.
- **The frontier was exhausted at the node cap.** Seven nodes were admitted and eight proposals were pruned, so iterations 8 to 15 broadened the angle rather than deepening a node. A run with a higher node cap would likely find more in the authoring and doctor areas.
- **One finding was corrected mid-run.** Iteration 10's claim that a second start is silently inert was wrong; iteration 13 found the invariant that refuses it. Any downstream reader of iteration 10 alone would carry the error.

## 14. Convergence Report

| Field | Value |
|---|---|
| Stop reason | `maxIterationsReached` |
| Total iterations completed | 15 |
| Iterations required | 15 |
| Questions answered | 7 of 7 |
| Findings recorded | 134 |
| Registry findings | 134 |
| Corruption count | 0 |
| Frontier nodes admitted | 7 |
| Frontier proposals pruned | 8 (run-wide node cap) |
| Convergence score | 0.67 |

newInfoRatio trend across the fifteen iterations:

| Iterations | Ratio | Character |
|---|---|---|
| 1–7 | 1.0, 0.94, 1.0, 1.0, 1.0, 1.0, 1.0 | Frontier nodes, each opening new runtime ground |
| 8–9 | 1.0, 1.0 | Templates and composition, still new |
| 10–12 | 0.94, 0.94, 1.0 | Trigger bounds, provider models, comparables |
| 13–14 | 1.0, 0.89 | Doctor invariants (with a correction), hub routing |
| 15 | 0.67 | Synthesis preparation; four inferences against four new facts |

The ratio never fell below the 0.05 threshold, so convergence was never the reason to stop; the cap was. The final drop to 0.67 is the expected shape of a synthesis-preparation iteration, where the new material is calibration rather than discovery.

## 15. References

### Runtime

- `.skilled/bin/bots.cjs:46`, `:49`, `:195`, `:203`, `:209`, `:211`
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29`, `:133`, `:177`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45`, `:162`, `:247`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229`
- `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:1`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:617`, `:625`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:105`, `:117`, `:129`, `:135`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:14`, `:150`, `:163`, `:388`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:55`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:32`, `:53`, `:87`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90`, `:102`, `:274`
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:289`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:667`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:219`, `:268`, `:469`, `:534`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6`, `:22`, `:161`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54`, `:57`, `:242`, `:247`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:50`, `:56`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:11`, `:56`
- `.skilled/scripts/git-hooks/post-commit:136`

### Hub, template and checker

- `.skilled/skills/system-skilled-bots/mode-registry.json:5`, `:28`, `:90`
- `.skilled/skills/system-skilled-bots/hub-router.json:5`, `:6`, `:7`, `:19`, `:22`, `:24`, `:55`
- `.skilled/skills/system-skilled-bots/assets/bot-template.txt:17`, `:29`, `:38`, `:40`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:34`, `:40`, `:79`
- `.skilled/skills/system-skilled-bots/feature-catalog.md:3`, `:10`, `:20`
- `.skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:4`, `:22`
- `.skilled/commands/doctor/bots.md:1`, `:20`

### OpenBot

- `specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:11`
- `specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerKind.ts:9`
- `specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:9`
- `specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/webhookTriggerConfig.ts:9`
- `specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/emailTriggerConfig.ts:9`

### Web

- https://developer.clickup.com/docs/webhooks.md
- https://developer.clickup.com/docs/webhooksignature.md
- https://developer.clickup.com/docs/rate-limits
- https://consultevo.com/clickup-api-rate-limits-guide/
- https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries
- https://docs.github.com/en/enterprise-cloud@latest/rest/actions/workflow-runs?apiVersion=2026-03-10
- https://webhookadmin.com/en/blog/github-webhooks-guide/
- https://linear.app/developers/webhooks
- https://oatllo.com/webhook-design-best-practices
- https://docs.n8n.io/workflows/templates/
- https://yehonatandev.com/blog/what-is-zapier-beginners-guide
- https://www.datasops.com/blog/temporal-workflow-engine
- https://blog.stephane-robert.info/en/docs/pipeline-cicd/github/optimiser/concurrency/

## 16. Orchestrator Verification

| Check | Result |
|---|---|
| Iteration files on disk | 15 (`iteration-001.md` … `iteration-015.md`) |
| Delta files on disk | 15 (`iter-001.jsonl` … `iter-015.jsonl`) |
| Records through the append gateway | 15 iteration records, ledger sequence 2 to 16 |
| Reducer runs | 15, `corruptionCount` 0 throughout |
| Registry findings | 134, equal to the sum of the iterations' `findingsCount` |
| State projection written directly | Never |
| Reducer-owned files edited directly | Never |
| Writes outside the lineage directory | None |
| Nested CLI, agent or subprocess dispatched | None |
| Frontier proposals | 8 pruned at the run-wide node cap; no inbox or node store written |

## 17. Workflow and Scope Deviations

- **The frontier was exhausted early.** Seven nodes were admitted and eight proposals were pruned at the run-wide node cap, so iterations 8 to 15 ran without a FRONTIER block and broadened the angle instead. The block printed nothing for those iterations, so no `frontier_proposal` rows were emitted from iteration 8 onward.
- **One finding was corrected in a later iteration rather than in place.** Iteration 10's reading of `renderTrigger` was wrong and iteration 13 corrected it. The iteration file was not rewritten, because the leaf contract forbids rewriting an earlier iteration; the correction lives in iteration 13 and in section 5 of this document.
- **Two web claims rest on secondary sources.** Named in section 13 rather than smoothed over.
- **The OpenBot backend was unavailable.** The snapshot carries generated API types only, so no signature-verification code could be compared. Named in section 13.
- **No product file was changed.** The research is read-only on the product, as D1 requires.
