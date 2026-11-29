# Research: event-driven loops and multi-bot workflows for skilled bots

Twenty expansive fan-out iterations, fifteen on the `vibe` lineage (Vibe `deepseek-flash` at max) and five on the `fable` lineage (Fable 5.2 medium through `cli-claude-code`). The worked case is a code review loop that starts when a ClickUp task moves to a code review status. This file is the run's canonical synthesis. Each lineage's own synthesis sits under `research/lineages/<label>/research.md`.

---

## 1. Summary

Skilled bots already owns the hard half of an event-driven run. `bots enqueue` turns an event with a source and an id into a queued run, and an exclusive seen marker makes a re-sent event a duplicate [SOURCE: .skilled/bin/bots.cjs:46] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143]. What is missing is everything around it: a place to declare an event start with a filter, an operator-side intake that verifies a provider's signature, a file that says which bots make up a workflow, a way to author all of it without hand-written glue, and a check that refuses a malformed workflow before a run is spent.

The rule that shapes every row is the child-write bar. `CHILD_REFUSED_VERBS` refuses `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` to any bot child [SOURCE: .skilled/bin/bots.cjs:211]. So a workflow may name several bots as steps that the operator, a schedule or the runtime starts, and never lets one bot start, queue, schedule or answer another.

Six High value rows cost one small phase each and need no intake code: an untrusted-data wrapper around event text, a recipe gallery, a workflow file with a read-only check verb, recipe prompts in `/bots:author`, a composition step built from the precheck and the lease, and a routing home for make-a-workflow requests. The two large builds are the event intake listener and a declared chain, and both have a pattern to copy inside the runtime: the WhatsApp transport for the listener and the drain for the chain.

Twenty opportunities are ranked in section 11. Ten are High value.

---

## 2. Research Question and Scope

How should skilled bots let a repo user build event-driven loops and multi-bot workflows? The topic named seven areas: external event triggers (webhook intake, polling and the ClickUp, GitHub and Linear models, with signature checks, dedup and the replay window), how an event becomes a queued run, a create-workflow command or an extension of `/bots:author`, workflow templates and a recipe gallery, multi-bot composition under the child-write bar, how the hub, its modes and the skill advisor route make-a-workflow requests, and what `/doctor:bots` should check.

Out of scope: building any opportunity, any product edit and the frozen decisions D1 to D6.

---

## 3. Method and Evidence Base

- **Run shape.** One `/deep:research:auto` fan-out with `--depth-mode=expansive` and `--stop-policy=max-iterations`. Six depth-1 frontier nodes were seeded and dealt round-robin. The `vibe` lineage took event-to-run intake, authoring and routing with doctor checks (F-1-001, F-1-003, F-1-005) and grew four depth-2 nodes of its own. The `fable` lineage took the webhook models, the template galleries and composition (F-1-002, F-1-004, F-1-006). The partition is recorded in `research/orchestration-summary.json`.
- **Sources.** The runtime (`.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib`, the BOT.md template and the hub registry), the OpenBot source at `specs/system-skilled-bots/context/OpenBot-main`, and the web docs of ClickUp, GitHub, Linear, n8n, Zapier, GitHub Actions and Temporal.
- **Citations.** Product claims carry a source tag with a repository path and a line, and web claims carry their URL. No product file was changed.
- **Merge rule.** Each row in section 11 names the lineage rows it came from in its Evidence cell ("Lineage rows: fable 6, vibe 6"). Four pairs of rows that proposed the same change were merged. Two Vibe plan seeds now name the intake file that WF-09 names.
- **Ranking rule.** Value first (High, Medium, Low), then cost inside a value band (S, M, L). Inside one band, safety ranks first and the rows that need no new runtime code rank ahead of the ones that do.

---

## 4. External Event Triggers

All three providers sign the raw body with HMAC-SHA256 and expect a fast answer. They differ on event identity and on the replay bound.

| Property | ClickUp | GitHub | Linear |
|----------|---------|--------|--------|
| Signature header | `X-Signature`, hex | `X-Hub-Signature-256` | `Linear-Signature`, hex |
| Event id for dedup | `<webhook_id>:<history_item_id>` | `X-GitHub-Delivery`, see section 10 | `Linear-Delivery` |
| Signed timestamp | none | none | `webhookTimestamp` |
| Answer deadline | 7 seconds | 10 seconds | 5 seconds |

Sources: https://developer.clickup.com/docs/webhooksignature, https://developer.clickup.com/docs/webhookhealth, https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries and https://linear.app/developers/webhooks.

- **Replay.** A timestamp window cannot be the only replay defence, because ClickUp and GitHub sign none. The seen-key store is the defence, and nothing removes its markers today [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150].
- **Polling.** ClickUp never resends an event it could not deliver, so a polling reconcile leg belongs beside the webhook (https://developer.clickup.com/docs/webhookhealth). The routine floor keeps any poller at fifteen minutes or slower [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45], and a precheck holds no vault secret, so polling cannot live in a precheck [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202].
- **The worked-case filter.** Event `taskStatusUpdated` with `history_items.0.after.status` equal to the code review status name (https://developer.clickup.com/docs/webhooktaskpayloads). OpenBot's trigger filter, event types plus one dotted field path that must equal a value, expresses it as it stands [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:11].
- **Declaration.** A definition may declare only `cron`, `queue`, `git-hook` or `manual` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29], and only the first start renders the trigger [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155].

---

## 5. How an Event Becomes a Queued Run

- **The path exists from the queue onward.** The idempotency key is `<source>:<event id>` and the body never takes part [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:117].
- **The intake cannot be a bot.** `enqueue` is refused to any process that carries the run marker [SOURCE: .skilled/bin/bots.cjs:211], so the intake is an operator-side process, as the channel listeners are.
- **The listener pattern is in the tree.** The WhatsApp transport binds loopback, leaves the public side to the operator's tunnel and checks the HMAC over raw bytes before any parse [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:244].
- **Event text is untrusted.** The request-prompt header carries no trust instruction [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345], while Claude Code wraps fired text as untrusted (https://code.claude.com/docs/en/routines). A ClickUp task name is text anyone with task access can write.
- **Lost events are invisible.** An event for a paused or held bot is quarantined and never replayed [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:9], and the intake must still answer 2xx or ClickUp counts the failure toward suspension.

---

## 6. Authoring: `/bots:author` or a New Command

- `/bots:author` copies one template and takes three inputs, `bot_id`, `repo` and `edits` [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:15]. There is no recipe choice and no per-recipe prompt.
- The author mode forbids Bash [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:23], so it can copy recipe files and fill parameters but cannot run the checker or the installer. Authoring a workflow therefore ends in a printed list of operator commands.

---

## 7. Templates and a Recipe Gallery

- GitHub Actions copies a template at creation with a metadata file (https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates). n8n wraps importable JSON in display metadata (https://docs.n8n.io/workflows/templates/). Zapier gates turning a template on until its required fields are filled (https://docs.zapier.com/platform/publish/zap-templates).
- Four rules carry over: no credential in a recipe, a short required-parameter list gates activation, discovery by category or repository fit, and copy at creation. Copy at creation fits BOT.md because an unattended run only runs a definition whose hash the operator approved [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7].
- `/doctor:bots` never sees a recipe, because the checker reads only the checkout's `bots/` folder [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:164]. The gallery needs its own gate.

---

## 8. Multi-Bot Composition Under the Child-Write Bar

- **The comparables sequence in an orchestrator.** GitHub Actions reads `needs` and sequences the jobs (https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs), and Temporal's workflow definition sequences its activities (https://docs.temporal.io/workflows). OpenBot's `message_bot` caps its hops because each one is a whole agent turn [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:285].
- **Three forms fit under the bar.** The operator sequences `bots run` calls in a shell line or CI job. Bot A writes an artifact and bot B is a cron bot whose precheck waits for it [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:39]. Or the drain, which runs operator-side, follows a declared chain on a completed outcome [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5]. The first two work today.
- **The lease is the concurrency model.** A fire that finds the lease held is skipped [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229], and a pending slot like GitHub's would be a queued run a bot created, which the bar forbids.

---

## 9. Hub Routing, the Skill Advisor and `/doctor:bots`

- **Routing.** The author mode's aliases name no workflow, loop, recipe or trigger phrase [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:36], so the skill advisor has nothing to match a make-a-workflow request on. A hub-identity match scores zero modes and defers [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:22].
- **Doctor.** The checker holds 31 hard invariants, each about one definition or the repository config, and an empty advisory list [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:75]. Nothing checks a cross-file workflow fact, such as a chain step that names a missing bot. `/doctor:bots` runs that checker once over the repository [SOURCE: .skilled/commands/doctor/bots.md:69].

---

## 10. Where the Lineages Disagree

| Question | Fable lineage | Vibe lineage | Reading here |
|----------|---------------|--------------|--------------|
| Where authoring lives | Extend `/bots:author` with a recipe input (WF-04 here) | A fifth hub mode with a Bash allowlist, because author forbids Bash (WF-06 here) | Both rows are kept. The recipe input works inside today's author mode and the fifth mode adds the check step. The operator picks one, or both in that order |
| How bots compose | The drain follows an operator-approved declared chain (WF-10 here) | A workflow names independent steps that a human or a schedule starts, with the precheck and the lease (WF-05 here) | Both are kept. WF-05 needs no new runtime code. WF-10 adds a runtime sequencer and is the one row whose fit under the bar is a judgement, see section 13 |
| Replay defence | The seen marker, since only Linear signs a timestamp | A five-minute window in the verifier | WF-16 is kept and scoped to a provider that signs a timestamp. The seen marker stays the defence for ClickUp and GitHub |
| A second start on one routine | Several starts fail the checker today | A second start is refused outright | They agree. Vibe iteration 10 first read it as ignored and iteration 13 corrected it |
| Cost of the workflow invariants | M, for cross-file checks | S, for a per-file family | Merged at M in WF-08 |
| GitHub's dedupe key | `X-GitHub-Delivery` is unchanged on redelivery, so it dedupes | A delivery id changes on every redelivery, so a domain-event key is needed | Unresolved. ClickUp's `webhook_id:history_item_id` is not affected. The phase that builds WF-09 reads GitHub's redelivery docs before it fixes the GitHub key |

---

## 11. Recommendations

Ranked by value against cost. Value is High, Medium or Low. Cost is S for one small phase, M for one full phase and L for a phase parent. In every row the actor is the operator or the runtime acting on settings the operator approved.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|----|-------------|------|-------|------|----------|-----------|
| WF-01 | Wrap event-sourced request prompts as untrusted data and render only allow-listed event fields into them | Event to queued run | High | S | The request-prompt header carries no trust instruction [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345]; Claude Code wraps fired text as untrusted and requires opt-in [SOURCE: https://code.claude.com/docs/en/routines] Lineage rows: fable 3. | Phase "untrusted request prompt". Scope: prompt composition only. Files: `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts`, `request-record.ts`, their tests. First check: the composed prompt of a queued request whose source is not the operator holds the untrusted-data wrapper line around the request text. |
| WF-02 | Ship a recipe gallery of BOT.md recipes that run on today's runtime (nightly report, commit reviewer, CI-fed queue worker, operator-sequenced review then fix, artifact hand-off), each a folder with its definitions, a metadata file and an origin comment, indexed from the feature catalog | Recipe gallery, templates | High | S | One template and no gallery [SOURCE: .skilled/commands/bots/assets/bots-author-auto.yaml:38]; copy-at-creation with metadata is the GitHub model [SOURCE: https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates]. The feature catalog already inventories the hub by area, the shape a gallery index can copy [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:3]. The vibe lineage cited that file without its folder, corrected here. Lineage rows: fable 1, vibe 4. | Phase "recipe gallery v1". Scope: add recipe folders, their metadata and a gallery index, with no runtime change. Files: new `.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json`, `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`, `.skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md`. First acceptance check: each recipe, instantiated with sample parameters into a scratch checkout, makes `bot-check.cjs` exit 0. |
| WF-03 | A workflow file format plus a read-only `workflow check` verb that reuses the existing checker | Authoring | High | S | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] Lineage rows: vibe 1. | Phase 018-workflow-format: scope = a workflow file schema and a read-only check verb; files = `.skilled/bin/bots.cjs`, `runtime/lib/workflow.ts`, `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`; first check = `node .skilled/bin/bots.cjs workflow check` exits 0 on a valid file and 1 on a malformed one |
| WF-04 | Extend `/bots:author` with a recipe input and per-recipe parameter prompts, ending in a printed list of operator commands instead of running them | Authoring | High | S | Author takes only `bot_id`, `repo`, `edits` [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:15]; the author mode forbids Bash [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:23]; Zapier gates activation on required fields [SOURCE: https://docs.zapier.com/platform/publish/zap-templates] Lineage rows: fable 2. | Phase "author from a recipe". Scope: one optional input and a prompt table read from the recipe metadata. Files: `.skilled/commands/bots/author.md`, `.skilled/commands/bots/assets/bots-author-auto.yaml`, `bots-author-confirm.yaml`, `bots-author-presentation.txt`, `.skilled/skills/system-skilled-bots/bots-author/SKILL.md`. First check: authoring bot `review-bot` from the code review recipe writes a BOT.md that passes `/doctor:bots` and prints the `bots secret set` and schedule commands. |
| WF-05 | A workflow step that composes the precheck gate, the skills channel and the lease with no new runtime code | Composition | High | S | [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:40] Lineage rows: vibe 5. | Phase 022-workflow-composition: scope = a step shape naming a bot and a precheck; files = `runtime/lib/workflow.ts`, `assets/bot-template.txt`, `spec.md`, `acceptance-criteria.md`; first check = a two-step workflow whose second precheck exits non-zero records `precheck-failed` and starts no run |
| WF-06 | A fifth hub mode `workflow` with a Bash allowlist of the check verb | Routing | High | S | [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28] Lineage rows: vibe 3. | Phase 019-workflow-mode: scope = a fifth mode entry plus router vocabulary; files = `mode-registry.json`, `hub-router.json`, `bots-workflow/SKILL.md`, `acceptance-criteria.md`; first check = `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints 5 |
| WF-07 | Let a routine declare an event start with a source, a filter of event types and one field path that must equal a value, with ClickUp `taskStatusUpdated` as the first source mapped onto the existing enqueue path | External triggers | High | M | Trigger kinds are a closed list [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29]; only the first start renders [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155]; OpenBot's filter shape [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:11]; the ClickUp status fields [SOURCE: https://developer.clickup.com/docs/webhooktaskpayloads] [SOURCE: https://developer.clickup.com/docs/webhooks.md] Lineage rows: fable 6, vibe 6. | Phase "event start declaration". Scope: parse and check an event start only, with no intake. Files: `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts`, `routine.ts`, `request-record.ts`, `scripts/bot-check.cjs`, `assets/bot-template.txt`. First acceptance check: a routine with an event start for source `clickup`, event `taskStatusUpdated` and field `history_items.0.after.status` parses, and an unknown source is refused with a named reason. |
| WF-08 | Give the definition checker a `workflow.*` invariant family: per-file workflow shape checks beside the nine routine-shape ids, cross-file checks for chains and event starts, and its first advisory findings | Doctor | High | M | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:34] All 31 hard invariants are per definition or config and the advisory list is empty [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:75] The lineages costed this S and M. The cross-file checks are what make it M. Lineage rows: vibe 2, fable 10. | Phase "workflow checks". Scope: new `workflow.*` hard invariants for shape and cross-file references, plus advisory findings for quarantined events and seen-folder size. Files: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `scripts/fixtures/`, `runtime/tests/bot-check.vitest.ts`, `.skilled/commands/doctor/bots.md`. First acceptance check: a fixture whose chain names a bot that does not exist prints a FAIL line with a `workflow.*` invariant id and exits 1. |
| WF-09 | Build an operator-side event intake listener on loopback with a per-provider adapter table for ClickUp, GitHub and Linear that verifies the signature over raw bytes, dedupes on a domain-event key, filters and enqueues | External triggers | High | L | The three signing models [SOURCE: https://developer.clickup.com/docs/webhooksignature] [SOURCE: https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries] [SOURCE: https://linear.app/developers/webhooks]; the loopback listener pattern [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:5]; enqueue with a seen marker [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:143]; the intake cannot be a bot [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:242] Lineage rows: fable 8, vibe 7. | Phase "event intake". Scope: a loopback listener behind the operator's tunnel, an adapter table, a dedupe key such as ClickUp's `webhook_id:history_item_id`, and a new CLI verb refused to bot children. Files: new `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` and `event-adapters.ts`, `request-record.ts`, `.skilled/bin/bots.cjs`, `runtime/lib/README.md`. First acceptance check: a signed ClickUp `taskStatusUpdated` fixture posted twice yields one enqueued request and one duplicate, and the same body with a wrong signature yields none. |
| WF-10 | Add a declared chain the drain follows, on the `needs` model, under the approved hash, with a step cap and no re-entry | Multi-bot composition | High | L | The runner sequences in GitHub Actions [SOURCE: https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs]; the drain routes typed outcomes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:5]; config refuses unknown keys [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:167]; the bar on child writes [SOURCE: .skilled/bin/bots.cjs:2073] Lineage rows: fable 9. | Phase "declared chain". Scope: a chain file reader, one drain hook on a completed outcome and approval coverage. Files: new `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts`, `request-drain.ts`, `installer.ts` for the approved hash, `scripts/bot-check.cjs`. First check: in a two-step chain fixture the drain enqueues step two exactly once after step one completes, and `bots enqueue` run with the run marker set still exits 2 with `child-write-refused`. |
| WF-11 | Show lost events: list quarantined requests by reason in status, and have the intake answer 2xx for a paused or disabled bot | Event to queued run | Medium | S | A request for a paused or held bot is quarantined and not replayed [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:9]; ClickUp suspends on repeated failures [SOURCE: https://developer.clickup.com/docs/webhookhealth]; OpenBot acknowledges without starting [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts:18] Lineage rows: fable 7. | Phase "lost event visibility". Scope: read side only. Files: `.skilled/skills/system-skilled-bots/runtime/lib/status.ts`, `request-queue.ts`, `.skilled/bin/bots.cjs`. First check: after an enqueue for a paused bot is drained, `bots status` prints one quarantined request with reason `paused` for that bot. |
| WF-12 | Add workflow, loop, recipe and trigger phrases to the author mode's aliases so a make-a-workflow request routes to authoring | Hub routing | Medium | S | The author aliases name no workflow phrase [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:36] Lineage rows: fable 4. | Phase "route make-a-workflow". Scope: alias and router vocabulary. Files: `.skilled/skills/system-skilled-bots/mode-registry.json`, `hub-router.json`, the advisor's routing fixtures. First check: the advisor, asked "make a workflow that reviews code when a ClickUp task moves to code review", returns `system-skilled-bots` with the author mode at 0.8 or higher. |
| WF-13 | Add a recipe conformance gate that instantiates every shipped recipe and runs the definition checker on the result | Doctor | Medium | S | The checker scans only the checkout's `bots/` folder [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:164]; a placeholder id fails the id pattern [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:278] Lineage rows: fable 5. | Phase "recipe gate". Scope: one test beside the checker fixtures. Files: `.skilled/skills/system-skilled-bots/scripts/fixtures/`, a new recipe test under `scripts/`. First check: a recipe with an unknown frontmatter key makes the gate fail and names the recipe. |
| WF-14 | A `workflow` field group on the run record so a run names the workflow and step that produced it | Intake | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:90] Lineage rows: vibe 8. | Phase 024-run-traceability: scope = one field group on the run record and its status index; files = `runtime/lib/run-record.ts`, `runtime/lib/status-index.ts`, `spec.md`, `acceptance-criteria.md`; first check = `bots status --json` shows a `workflow` key on a run started by a workflow |
| WF-15 | A poll cursor on the cron trigger so a polling bot resumes from its last watermark | Triggers | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] Lineage rows: vibe 9. | Phase 025-poll-cursor: scope = a cursor field and its state path; files = `runtime/lib/definition.ts`, `runtime/lib/state-root.ts`, `runtime/lib/runner.ts`, `acceptance-criteria.md`; first check = two consecutive fires read different cursors and the second starts where the first stopped |
| WF-16 | A replay-window check inside the verifier that refuses a payload older than five minutes, for a provider that signs a timestamp | Triggers | Medium | M | [SOURCE: https://oatllo.com/webhook-design-best-practices] Fable lineage row 12 found that ClickUp and GitHub sign no timestamp and only Linear does, so this check covers Linear and the seen marker stays the replay defence for the other two. Lineage rows: vibe 10. | Phase 023-webhook-intake: scope = a timestamp check inside the verifier; files = `runtime/lib/event-intake.ts` from WF-09, `runtime/tests/event-intake.vitest.ts`, `acceptance-criteria.md`; first check = a correctly signed payload stamped ten minutes ago is refused with a named reason |
| WF-17 | Add a polling reconcile leg to the intake, declared as a cron start beside the event start, sharing one idempotency key with the webhook leg | External triggers | Medium | L | ClickUp never resends a failed event [SOURCE: https://developer.clickup.com/docs/webhookhealth]; Get Tasks filters by status and update time [SOURCE: https://developer.clickup.com/reference/gettasks]; a precheck holds no vault secret [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202]; several starts fail the checker today [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] Lineage rows: fable 11. | Phase "polling reconcile". Scope: settle the shared key first, then one poller per provider inside the intake. Files: `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts`, `routine.ts`, `installer.ts`, `slot-accounting.ts`, `scripts/bot-check.cjs`. First check: a status move delivered by the webhook fixture and then found by the poll fixture produces one enqueued request and one duplicate. |
| WF-18 | Set a retention rule for seen markers | Event to queued run | Low | S | One write site and no removal [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150]; ClickUp and GitHub sign no timestamp, so a marker is the replay defence [SOURCE: https://developer.clickup.com/docs/webhooksignature] Lineage rows: fable 12. | Phase "seen retention". Scope: prune only markers of sources that carry a signed timestamp, keep the rest. Files: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`, `repo-config.ts`. First check: after a prune, re-sending a ClickUp event older than the retention age is still reported as a duplicate. |
| WF-19 | A `/doctor:bots` presentation block that reports workflow findings beside bot findings | Doctor | Low | S | [SOURCE: .skilled/commands/doctor/bots.md:20] Lineage rows: vibe 11. | Phase 026-doctor-workflows: scope = one presentation section and its router line; files = `commands/doctor/assets/doctor-bots-presentation.txt`, `commands/doctor/bots.md`, `acceptance-criteria.md`; first check = `rg -c workflow commands/doctor/assets/doctor-bots-presentation.txt` prints at least 1 |
| WF-20 | An operator guide for reaching a local receiver from a hosted provider | Triggers | Low | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] Lineage rows: vibe 12. | Phase 027-webhook-tunnel: scope = an operator guide and its precheck; files = `017-user-and-install-guides/`, `runtime/lib/event-intake.ts` from WF-09, `acceptance-criteria.md`; first check = the guide's precheck command exits 0 when a tunnel is up and 1 when it is down |

---

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| Replay defence by a signed timestamp window alone | ClickUp and GitHub sign no timestamp, only Linear does | [SOURCE: https://developer.clickup.com/docs/webhooksignature] | fable 1, vibe 11 |
| A poller bot that enqueues the reviewer bot | The child-write bar refuses `enqueue` inside a run | [SOURCE: .skilled/bin/bots.cjs:211] | fable 1, vibe 9 |
| A workflow step that answers another bot's needs-you item | `answer` is refused inside a run | [SOURCE: .skilled/bin/bots.cjs:211] | vibe 9 |
| Chaining through a bot's commit and the post-commit hook | The hook's `enqueue` is refused inside a run | [SOURCE: .skilled/bin/bots.cjs:2073] | fable 3 |
| A chain file a bot can edit without re-approval | It would let a bot choose its successor | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7] | fable 3 |
| Pinned-reference recipes that a BOT.md points at | Unattended runs need an approved definition hash and the parser has no include | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7] | fable 2 |
| A hosted recipe library with a search API | A handful of file recipes needs a folder listing, not a service | [SOURCE: https://docs.n8n.io/workflows/templates/] | fable 2 |
| A precheck that calls ClickUp with a vault secret | The precheck environment holds no secret | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:202] | fable 4 |
| Source IP allowlisting for ClickUp deliveries | ClickUp has no dedicated webhook address | [SOURCE: https://developer.clickup.com/reference/createwebhook] | fable 4 |
| A receiver that binds a public interface | The runtime's only receiver binds loopback, so a public bind is a new security posture | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:54] | vibe 11, vibe 15 |
| A poller faster than fifteen minutes | The routine floor is 900 seconds and the installer checks it | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] | vibe 10 |
| Copying Temporal's replay model | It needs an event history per workflow and a deterministic worker, a second execution model | [SOURCE: https://www.datasops.com/blog/temporal-workflow-engine] | vibe 12 |
| Copying GitHub Actions' pending slot | A pending run is a queued run, which the bar forbids a bot from creating | [SOURCE: .skilled/bin/bots.cjs:211] | vibe 12 |
| A second checker for workflow files | The existing checker already holds the trigger-shape invariants | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] | vibe 13 |
| Adding workflow keywords to `hub-identity` | A hub-identity match scores zero modes and defers | [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:22] | vibe 14 |
| Carrying a prior step's full answer in the request prompt | The 32,000 character cap and the secret scan make a reference the safe hand-off | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:348] | fable 5 |

---

## Divergence Map

- **Saturated directions**: none recorded in the merged registry. Convergence mode was `default` and no divergent pivot ran.
- **Pivots taken**: none. Failed pivots: none. Audited overrides: none.
- **Breadth covered**: all six depth-1 nodes were answered, three per lineage. The Vibe lineage admitted four depth-2 nodes (F-2-006 to F-2-009) on the webhook trigger, signature and idempotency, the replay window and the run record, then reached its node cap and broadened its angle from iteration 8 onward with eight proposals pruned. The Fable lineage spent iterations 4 and 5 on second-angle passes over its own answered nodes.
- **Remaining frontier**: none open.
- This map documents breadth. It does not claim the topic converged: both lineages stopped at their iteration caps.

---

## 12. Open Questions

1. Which ClickUp task field identifies one entry into a status, so the webhook leg and the polling leg share one idempotency key. The polling reconcile row depends on it.
2. Whether one event start beside one cron start disturbs the installer and slot accounting, which read only the rendered trigger.
3. Which event fields are safe to render into a request prompt by default, beyond task id, status and URL.
4. Whether the post-commit hook is in fact refused inside a run, confirmed by a commit under the run marker in a scratch checkout.
5. How OpenBot's server verifies and dedupes trigger deliveries. The snapshot carries generated API types only [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/webhookTriggerConfig.ts:9].

---

## 13. Constraint Check

- **Frozen decisions**: no row proposes any of the three items the parent goal's D6 keeps out.
- **The child-write bar**: the intake (WF-09) is an operator-side process with a verb refused to bot children. WF-05 and the gallery's two-bot recipes leave every start to the operator or a schedule. WF-10 is the judgement row: the drain, an operator-side runtime process, enqueues the next step of a chain the operator approved under the definition hash, with a step cap and no re-entry. No bot chooses, starts or queues its successor, and `bots enqueue` inside a run still exits 2 with `child-write-refused`. That design is read as compliant here, and the peer review should judge it again.
- **Read-only**: no product file changed. The state root, launchd and the keychain were unchanged across the run.

---

## 14. Risks and Limits

- Two Vibe web claims rest on secondary sources: the GitHub timeout and redelivery numbers and the Zapier polling minutes. Their shape is safe and the numbers should be re-checked before a plan seed relies on them.
- The OpenBot snapshot has no backend package, so no signature-verification code was available to compare.
- Value and Cost are judgement. The lineages used different cost scales, and this table keeps each lineage's cost unless a merged row names why it changed.
- One Vibe evidence path was cited without its folder (`feature-catalog/feature-catalog.md`) and is corrected in WF-02.

---

## 15. Sources

- Lineage syntheses: `research/lineages/vibe/research.md` and `research/lineages/fable/research.md`
- Merged registry and attribution: `research/findings-registry.json` and `research/fanout-attribution.md`
- Resource map: `research/resource-map.md`
- Runtime: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, `.skilled/skills/system-skilled-bots/assets/bot-template.txt` and `.skilled/skills/system-skilled-bots/mode-registry.json`
- OpenBot: `specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md` and `app/src/lib/api/generated/model/`
- Web: https://developer.clickup.com/docs/webhooks, https://developer.clickup.com/docs/webhooksignature, https://developer.clickup.com/docs/webhookhealth, https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries, https://linear.app/developers/webhooks, https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates, https://docs.n8n.io/workflows/templates/, https://docs.zapier.com/platform/publish/zap-templates, https://docs.temporal.io/workflows, https://code.claude.com/docs/en/routines

---

## 16. Iteration Index

| Lineage | Iteration | Focus |
|---------|-----------|-------|
| vibe | 1 | How an external event becomes a queued run, node F-1-001 |
| vibe | 2 | Create-workflow command or extend `/bots:author`, node F-1-003 |
| vibe | 3 | Hub routing and doctor checks for workflows, node F-1-005 |
| vibe | 4 | What a webhook trigger kind should carry in BOT.md, node F-2-006 |
| vibe | 5 | Signature verification and idempotency for a receiver, node F-2-007 |
| vibe | 6 | Replay window and seen-marker retention, node F-2-008 |
| vibe | 7 | Whether the run record carries the event id, node F-2-009 |
| vibe | 8 | Workflow templates and a recipe gallery |
| vibe | 9 | Multi-bot composition under the child-write bar |
| vibe | 10 | Polling as a fallback beside the webhook |
| vibe | 11 | GitHub and Linear webhook models against ClickUp's |
| vibe | 12 | The comparable tools |
| vibe | 13 | What `/doctor:bots` should check for a workflow |
| vibe | 14 | How the hub, its modes and the skill advisor route a make-a-workflow request |
| vibe | 15 | Calibrating the ranked table |
| fable | 1 | Webhook delivery, signing, dedup and replay, node F-1-002 |
| fable | 2 | Template and recipe galleries, node F-1-004 |
| fable | 3 | Multi-bot composition under the child-write bar, node F-1-006 |
| fable | 4 | Verification pass on the worked case |
| fable | 5 | Recipe shapes against the checker and the chain hand-off |

---

## Convergence Report
- Stop reason: maxIterationsReached
- Total iterations: 20
- Questions answered: 10 / 10
- Remaining questions: 0
- Last 3 iteration summaries: vibe run 14: how the hub, its modes and the skill advisor should route a make-a-workflow request (0.89), vibe run 15: calibrating the ranked opportunity table (0.67), fable run 5: recipe shapes checked against the definition checker and the chain hand-off (0.83)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
