---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas. First, external event triggers: webhook intake, polling and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window. Second, how an event becomes a queued run. Third, a create-workflow command or an extension of /bots:author, with guided prompts and templates. Fourth, workflow templates and a recipe gallery. Fifth, multi-bot composition that never lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. Sixth, how the system-skilled-bots hub, its modes and the skill advisor should route make-a-workflow requests. Seventh, what /doctor:bots should check for workflows. Read three kinds of source. First, the runtime: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib, the BOT.md template at .skilled/skills/system-skilled-bots/assets/bot-template.txt and the hub registry at .skilled/skills/system-skilled-bots/mode-registry.json. Second, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main. Third, the web for comparable tools: n8n, Zapier, GitHub Actions, Temporal, agent schedulers and the ClickUp webhook docs. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids WF-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.
- Started: 2026-11-29T17:22:00.000Z
- Status: COMPLETE
- Iteration: 15 of 15
- Session ID: fanout-vibe-1795969355802-xq63ou
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Frontier node F-1-001 (depth 1, scope .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts, .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, .skilled/skills/system-skilled-bots/runtime/lib/definition.ts): How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it? | event-intake | 1.00 | 9 | complete |
| 2 | Frontier node F-1-003 (depth 1, scope .skilled/commands/bots/author.md, .skilled/skills/system-skilled-bots/assets/bot-template.txt, .skilled/bin/bots.cjs): Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue? | authoring | 0.94 | 8 | complete |
| 3 | Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots/mode-registry.json, .skilled/skills/system-skilled-bots/SKILL.md, .skilled/commands/doctor/bots.md): How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow? | routing-and-doctor | 1.00 | 9 | complete |
| 4 | Frontier node F-2-006 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/definition.ts, .skilled/skills/system-skilled-bots/assets/bot-template.txt): What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call? | event-intake | 1.00 | 9 | complete |
| 5 | Frontier node F-2-007 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts, .skilled/bin/bots.cjs): How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues? | event-intake | 1.00 | 9 | complete |
| 6 | Frontier node F-2-008 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts, .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts): What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live? | event-intake | 1.00 | 10 | complete |
| 7 | Frontier node F-2-009 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts): Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it? | event-intake | 1.00 | 9 | complete |
| 8 | Workflow templates and a recipe gallery: what a shipped workflow template should contain, how a repo user finds one, and what the hub's existing feature-catalog convention already provides as the gallery's shape. | templates-and-gallery | 1.00 | 8 | complete |
| 9 | Multi-bot composition under the child-write bar: what a workflow that names several bots may and may not do | composition | 1.00 | 9 | complete |
| 10 | Polling as a fallback beside the webhook: provider APIs, poll state, and whether cron plus a precheck already covers it | triggers | 0.94 | 9 | complete |
| 11 | GitHub and Linear webhook models against ClickUp's: event types, signatures, dedupe keys, and which a first trigger kind should follow | triggers | 0.94 | 9 | complete |
| 12 | The comparable tools (n8n, Zapier, GitHub Actions, Temporal, agent schedulers): what each does better and what each does that the child-write bar forbids | comparables | 1.00 | 9 | complete |
| 13 | What /doctor:bots should check for a workflow: existing invariant coverage, new ids needed, and what a check could refuse before a run | doctor | 1.00 | 9 | insight |
| 14 | How the hub, its four modes and the skill advisor should route a make-a-workflow request | routing | 0.89 | 9 | complete |
| 15 | Calibrating the ranked opportunity table: Value against Cost, phase-shaped plan seeds, and which opportunities to drop | synthesis-prep | 0.67 | 9 | insight |

- iterationsCompleted: 15
- keyFindings: 134
- openQuestions: 0
- resolvedQuestions: 7

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 7/7
- [x] How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it?
- [x] Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue?
- [x] How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow?
- [x] What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call?
- [x] How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues?
- [x] What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live?
- [x] Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: █▇▇█████████▇▇▇██▇▄▁
- score sparkline: █▇▇█████████▇▇▇██▇▄▁
- Last 3 ratios: 1.00 -> 0.89 -> 0.67
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.67
- coverageBySources: {"blog.stephane-robert.info":1,"code":111,"consultevo.com":1,"developer.clickup.com":3,"docs.github.com":2,"docs.n8n.io":1,"linear.app":1,"oatllo.com":1,"other":1,"webhookadmin.com":1,"www.datasops.com":1,"yehonatandev.com":1}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Reading a webhook receiver out of the runtime: the only HTTP listener in the tree is the WhatsApp Cloud API webhook inside `channel-whatsapp.ts`, which is a chat transport and not a bot trigger. A webhook trigger would be new surface, not a rewiring of existing surface. (iteration 1)
- Reading the OpenBot backend for its signature verification: the snapshot under `specs/system-skilled-bots/context/OpenBot-main` carries `app`, `api` and `docs` but no backend package, so the verification code is not in the tree. The generated model and the OpenAPI fragments are the available evidence, and the ClickUp docs supply the signature mechanics. (iteration 1)
- Searching the runtime for a `webhook` trigger kind: the string appears only as a test source label for `enqueue` and as the WhatsApp transport, never as a trigger kind. Confirmed by the parser's closed list and the refusal test. (iteration 1)
- Treating the `queue` trigger kind as an external-event intake: `queue` names a queue (`{kind: 'queue', name}`) and renders as `on queue <name>` in a routine, but nothing in the runtime feeds a named queue from outside; the request queue is fed by `enqueue`, `answer` and the post-commit leg only. (iteration 1)
- Extending `/bots:author` in place with workflow fields: the router's contract is "write or edit one bots/<id>/BOT.md", and the mode contract's non-goals already exclude everything that is not one definition file. Adding a multi-file workflow to it would break the one-file promise the presentation contract's success display makes. (iteration 2)
- Looking for an existing workflow asset anywhere under `.skilled/commands/bots/assets/`: the folder holds only the author, run, schedule and status presentation and workflow pairs, all single-bot. There is no workflow template to extend. (iteration 2)
- Reading the author YAML for step structure to reuse: it is one action step, so there is no step vocabulary to copy. A create-workflow YAML would be written fresh. (iteration 2)
- Treating the template as the workflow template: it has no multi-bot or event-source field, so a workflow template has to be a second asset rather than a widened first one. (iteration 2)
- Adding a workflow check as a hard invariant on the existing checker: the checker's unit is one `BOT.md` in one `bots/` folder, and a workflow spans files, so a hard invariant there would have no subject to fail. (iteration 3)
- Looking for a workflow entry in `mode-registry.json`'s `packetKind` vocabulary: the axis offers workflow, surface and transport, and all four bot modes already use `workflow`, so the word cannot distinguish a workflow packet from a bot packet. A new mode would need a different discriminator, not a new `packetKind`. (iteration 3)
- Reading the doctor presentation contract for a workflow section: the route's assets are the check report and result templates for `bot-check.cjs` only. (iteration 3)
- Routing a make-a-workflow request through the author mode's existing vocabulary: none of the four `author-workflow` keywords contains workflow, event, trigger or status, so the request would fall to the defer outcome rather than to author. (iteration 3)
- Looking for a nested-object trigger field anywhere in the parser: every kind's fields are scalars (`expression`, `name`) and the unknown-key check is flat, so a nested `filter` object would be refused as `unknown-key` today. (iteration 4)
- Putting the event selection in per-kind fields: OpenBot's seven kinds all share one `GoalTriggerFilter`, and the runtime's `TRIGGER_KEYS` allowlist is per kind, so a shared filter would need a nested object the current parser does not accept. The narrower reading is a flat field set per kind, matching `cron`'s single `expression`. (iteration 4)
- Reading the installer for a webhook job type: the installer's only job kinds are the cron job and the queue-drain job, so there is no place to install a receiver. (iteration 4)
- Reusing the `queue` kind for a webhook: `queue` names a queue and renders as `on queue <name>`, and nothing feeds a named queue from outside, so a webhook delivered into a queue name would still need a receiver and would lose the source identity the dedupe key needs. (iteration 4)
- Binding the receiver to a public interface: the existing listener's host constant is `127.0.0.1`, and widening it would change the security posture of the chat transport too. (iteration 5)
- Looking for a generic signature helper shared by transports: `signatureOk` is a module-local function in `channel-whatsapp.ts`, not an exported utility, so a second receiver would either duplicate it or promote it. (iteration 5)
- Looking for a replay-window or timestamp check in the existing receiver: the WhatsApp helper checks only the digest over the raw bytes, with no timestamp tolerance, so there is no replay-window precedent to copy. (iteration 5)
- Putting the webhook secret in BOT.md: the template's `secrets` field names a vault entry, and the vault's own grammar and size caps are the only validation a secret gets, so a literal secret in a definition would bypass both. (iteration 5)
- Reusing `signatureOk` verbatim for ClickUp: its regex demands the `sha256=` prefix, and ClickUp's header is bare hex, so a shared helper would have to take the expected header shape as a parameter rather than hard-code one. (iteration 5)
- Adding the bound to `RetentionConfig` without a sweep: the config is read by the status and installer paths, and nothing in the queue reads it, so a bound with no sweep would be a documented promise the runtime does not keep. (iteration 6)
- Deduping on the done folder instead of the marker: the done folder holds requests, not events, and its name is the request id, which is already derived from the marker's key, so reading it would be a slower path to the same answer. (iteration 6)
- Looking for a marker sweep in the drain: the drain's only folder operations are claim, finish, retry, release and quarantine, so a sweep would be new code rather than a call to an existing one. (iteration 6)
- Looking for a replay-window constant anywhere in the runtime: there is none. The WhatsApp receiver checks the digest only, with no timestamp tolerance, so the runtime has no replay-window precedent to copy. (iteration 6)
- Treating the marker as a cache with a time-to-live: the marker is the only durable dedupe record once a request reaches done, so expiring it would let a re-delivered event run a second time. A retention bound has to be a count or an age that is longer than any provider's replay window, not a short TTL. (iteration 6)
- Adding the event to `dispatch` instead of `request`: `dispatch` describes when and how late a run fired, and its `source` is already a free string the status surfaces branch on; the event belongs with the request that carried it. (iteration 7)
- Looking for a status surface that already prints the event: the status index projects the source only, so no surface would show a new field without a projection change. (iteration 7)
- Looking for an existing event field under another name: the record's `request` block has `resultEventId`, which names the run's own result event, not the delivery that started it. The two are different events and the name collision is the trap. (iteration 7)
- Making the new field required: a manual or scheduled run has no event, and the record already models that absence as null for `requestId`, so a required field would break every non-queued run. (iteration 7)
- Recovering the event from the request id: the id is a truncated digest, so it is one-way by construction and no amount of record reading recovers the event key from it. (iteration 7)
- Building a separate gallery artifact: the feature catalog already carries the frontmatter, the section numbering, the per-feature reference shape and the freshness fields, so a second gallery would duplicate all four and drift from the first. (iteration 8)
- Looking for a template registry or manifest: the only template asset is `bot-template.txt`, and no manifest lists templates. (iteration 8)
- Looking for an existing workflow or recipe folder under the hub: the feature-catalog's 17 folders cover activity, apps, conversations, definition, foundations, hub-routing, memory, operator-loop, requests, routines, runs, scheduling, skills, status, terminal-screen, vault and working-place. None is a workflow or recipe folder. (iteration 8)
- Making the gallery a generated index over `bots/` folders: the catalog documents shipped capabilities, not a repository's own bots, and mixing the two would make the catalog's version authority meaningless. (iteration 8)
- Shipping a workflow template as a widened BOT.md: the template's twenty fields are all single-bot and the parser refuses unknown keys, so a workflow template cannot be a BOT.md with extra fields. (iteration 8)
- Composing by having one bot's prompt name another bot's id: the prompt is text, and nothing in the runtime resolves a bot id inside a prompt into a dispatch, so this composes nothing and only invites a child to try. (iteration 9)
- Letting a workflow step answer another bot's needs-you item: `bots answer` is a run-mode verb that needs a tty unless the actor is the operator, so a bot answering another bot's item would either fail the tty check or impersonate the operator. (iteration 9)
- Letting a workflow step enqueue the next bot: the only enqueue paths are the CLI verb, the post-commit leg and an answered needs-you item, and the post-commit leg already refuses inside a run. A workflow that enqueued its next step would be exactly the bot-starts-another-bot the child-write bar forbids. (iteration 9)
- Looking for a permission that would let a bot enqueue: the mode registry's tool surfaces grant Bash to run, schedule and status but never a bot-to-bot verb, and the run marker is the only signal a child has about its own nesting. (iteration 9)
- Looking for a workflow or pipeline primitive in the runtime: there is none. The runtime's units are one definition, one request, one run and one record, and the only multi-bot path is `enqueue --git-commit`, which fans one commit out to every git-hook bot independently. (iteration 9)
- A bot with two triggers, one webhook and one cron: `renderTrigger` reads only the first start, so a second start is silently inert. A workflow that needs both must be two bots or one cron bot whose precheck also covers the webhook case. (iteration 10)
- A sub-fifteen-minute poller: the floor is a constant in the routine module and the installer checks it on every install, so a workflow that polled every minute would have to bypass the installer rather than extend it. (iteration 10)
- Looking for a poll cursor or watermark field in the runtime: there is none. The only state a cron bot keeps between fires is whatever its own precheck and its own files hold, which means a poller's watermark is the bot's problem, not the runtime's. (iteration 10)
- Looking for a way to make a queue trigger scheduled: `trigger-not-cron` closes it, and the queue trigger's own intake is the enqueue verb, which a child may not run. (iteration 10)
- Validating cron syntax at definition-read time: the definition reader deliberately only trims, and the translator is the single cron reader, so a second validator would be a second source of truth about what fires. (iteration 10)
- Following GitHub's delivery-id dedupe key: a delivery id changes on every redelivery, so a redelivered event would be processed twice. ClickUp's `webhook_id:history_item_id` composite is the only one of the three that survives a redelivery, which makes it the right model for a first trigger kind. (iteration 11)
- Following Linear's retry model: three attempts over seven hours then a manual re-enable is a worse contract than a durable local queue that the receiver drains, and it would make the runtime's behaviour depend on a provider's patience. (iteration 11)
- Looking for a provider that pushes to a localhost URL: none of the three does. Every hosted webhook model assumes a public endpoint, so a local-first runtime needs either a tunnel the operator runs or a relay, and neither is in the runtime today. (iteration 11)
- Looking for a shared signature header name across the three: GitHub uses `X-Hub-Signature-256`, ClickUp uses `X-Signature`, and Linear uses its own header, so a trigger kind cannot be provider-agnostic at the header level. (iteration 11)
- Relying on a signature check alone for replay defence: all three providers sign, and none of the three signatures carries a timestamp the receiver is told to check, so a replay window has to be built from the payload's own timestamps or from the dedupe key. (iteration 11)
- Copying GitHub Actions' pending slot: a pending run is a queued run, and a queued run is what the child-write bar forbids a bot from creating. The lease's drop-on-held behaviour is the correct shape for this runtime, not a limitation to fix. (iteration 12)
- Copying Temporal's replay model: it needs an append-only event history per workflow and a worker that can replay it deterministically, and the runtime's unit is one run with one record, so a replay engine would be a second execution model beside the first. (iteration 12)
- Copying Zapier's plan-dependent polling floor: the runtime has one floor of 900 seconds for every bot, and making it a per-bot or per-plan number would put a billing concept inside a definition file. (iteration 12)
- Looking for a comparable tool that lets one agent start another: every one of the four either forbids it (Actions' token scoping) or makes it an explicit operator action (Temporal's client start, Zapier's Zap-to-Zap webhook). None of them treats agent-to-agent dispatch as a first-class primitive, which supports the child-write bar rather than challenging it. (iteration 12)
- Looking for a comparable tool whose schedule is not workflow state: only the runtime's cron, which lives in the definition and is installed into launchd. That is the one place the runtime is simpler than all four, and it is simpler because it has one trigger per bot. (iteration 12)
- A second checker for workflow files: the existing checker already carries nine trigger-shape invariants beside the definition ones, so a workflow check belongs in `HARD_INVARIANTS` as a new `workflow.*` family rather than in a parallel script. (iteration 13)
- Checking a workflow at run time instead of at check time: the checker's whole value is that it refuses before a run, and a workflow that only failed at dispatch would have already spent a run record. (iteration 13)
- Looking for a `--strict` behaviour that differs from the default: with an empty advisory list the two runs are identical, so any claim that `--strict` catches more is false until an advisory id exists. (iteration 13)
- Looking for an existing workflow invariant id: there is none, and the absence is the finding. A workflow file today would be read by nothing, which means a malformed one would fail at dispatch rather than at check. (iteration 13)
- Making a workflow check advisory: `ADVISORY_INVARIANTS` is empty by design and `--strict` is therefore a no-op today, so an advisory workflow check would be invisible in the default run and would not gate anything. (iteration 13)
- Adding workflow keywords to `hub-identity`: the discovery-class contract says a hub-identity match scores zero modes and defers, so the request would be answered with a disambiguation question rather than a route. (iteration 14)
- Adding workflow vocabulary to `author-workflow` without a fifth mode: the author mode forbids Bash, so the route would reach a packet that cannot run the checker or the installer, and the user would be told to author a file the mode cannot validate. (iteration 14)
- Looking for a mode whose tool surface allows both Write and Bash: none of the four does. Author has Write without Bash; run, schedule and status have Bash without Write. A create-workflow command needs both, which is the strongest argument for a fifth mode. (iteration 14)
- Looking for an existing workflow keyword in any of the eight scoring classes: there is none, and the absence is the finding. The router's vocabulary is entirely about bots, so a workflow request is currently indistinguishable from a hub-identity request. (iteration 14)
- Relying on the ordered-keyword mechanism for workflow phrasing: `orderedKeywordBlockers` already contains `creating` and `writing`, so the two most natural phrasings of a make-a-workflow request are exactly the ones that suppress ordered matching. (iteration 14)
- Giving a plan seed a task list: a seed that enumerated tasks would duplicate `tasks.md` and would be stale the moment the phase started. (iteration 15)
- Looking for a phase number reserved for workflow work: none is reserved, so the seed has to propose a number and accept that the operator may renumber it. (iteration 15)
- Looking for a scoring rubric in the repo: there is none, and the absence means the Value and Cost columns are this research's own judgement and must be defended in the Evidence cell rather than cited to a rule. (iteration 15)
- Ranking by cost alone: the cheapest opportunities are documentation edits, which would rank first and deliver nothing the worked case needs. (iteration 15)
- Ranking by value alone: the three dropped shapes are all high-value in the abstract and all impossible in this runtime, so a value-only ranking would put them at the top. (iteration 15)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:frontier -->
## 6B. FRONTIER
- Frontier size: 15 nodes (0 open, 0 active, 7 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 8
- Revisits: 0
- Budget depth1: 3 of 7.5 iterations spent
- Budget depth2: 4 of 9.75 iterations spent
- Budget depth3: 0 of 8 iterations spent

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
