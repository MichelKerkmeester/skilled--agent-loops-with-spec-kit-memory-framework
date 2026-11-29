---
title: Deep Research Strategy - Workflow Triggers and Authoring
description: Runtime strategy for the vibe lineage of phase 016.2 workflow-triggers-and-authoring research.
trigger_phrases:
  - "workflow triggers research strategy"
  - "event-driven loops research"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Workflow Triggers and Authoring

## 1. OVERVIEW

### Purpose

Persistent brain for the `vibe` lineage of the phase 016.2 research run. Records what to investigate, what worked, what failed, and where to focus next.

### Usage

- **Init:** written once by the lineage executor from the deep-research strategy template.
- **Per iteration:** the executor reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** mutable. Analyst-owned sections stay stable; machine-owned sections are rewritten by the reducer after each iteration.

### Question Injection Surface

`research/inbox.jsonl` in this lineage directory is the question intake. The frontier rows seeded by `fanout-run.cjs` are the only question intake for this run, so Section 3 starts empty and the reducer adds the frontier questions on the first reduce.

---

## 2. TOPIC

Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas: external event triggers (webhook intake, polling, the ClickUp/GitHub/Linear webhook models, signature checks, dedup, replay window); how an event becomes a queued run; a create-workflow command or an extension of `/bots:author` with guided prompts and templates; workflow templates and a recipe gallery; multi-bot composition that never lets a bot start, queue, schedule or answer another bot; how the system-skilled-bots hub, its modes and the skill advisor route make-a-workflow requests; and what `/doctor:bots` should check for workflows. Sources: the runtime (`.skilled/bin/bots.cjs`, `runtime/lib`, the BOT.md template, the hub registry), the OpenBot source, and the web (n8n, Zapier, GitHub Actions, Temporal, agent schedulers, ClickUp webhook docs).

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it?
- [x] Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue?
- [x] How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow?
- [x] What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call?
- [x] How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues?
- [x] What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live?
- [x] Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- Reopening the parent goal's frozen decisions D1 to D6: no desktop app, no research skip list, no browser computer per bot.
- Any recommendation that lets a bot start, queue, schedule or answer another bot (the child-write bar stays).
- Changing any product file. This research is read-only on the product.
- Implementing the recommendations. This run produces a ranked opportunity list with plan seeds, not code.

---

## 5. STOP CONDITIONS

- `max-iterations` stop policy: the loop ends at 15 iterations for this lineage.
- Convergence is telemetry only under `--stop-policy=max-iterations`; a low newInfoRatio broadens the review angle instead of ending the run.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- How should an external event become a queued run in skilled bots: which intake path feeds the request queue and drain, how does polling serve as a fallback beside the cron, queue, git-hook and manual trigger kinds, and what record does the run keep of the event that started it?
- Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue?
- How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow?
- What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call?
- How should a webhook receiver verify a ClickUp X-Signature over the raw body and map the delivery to an idempotency key before it enqueues?
- What replay window and dedupe retention should the seen-key marker keep, and where in the state root does it live?
- Should the run record carry the event id and idempotency key so a run can be traced back to the delivery that started it?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the parser before the CLI settled the vocabulary question in one pass, because `TRIGGER_KINDS` is a closed const and the refusal test pins it. Reading the queue module's header comment gave the crash-safety argument in the authors' own words, which is stronger evidence than inferring it from the code. (iteration 1)
- reading the mode contract's "When NOT to Use" before the router settled the extend-versus-add question, because the contract states its own boundary in prose. Reading the template field by field made the gap countable rather than impressionistic. (iteration 2)
- reading the registry's own `discriminator` block before the mode rows explained why `packetKind: workflow` cannot name a workflow packet, which is the trap this iteration would otherwise have fallen into. Reading the invariant list as a list of subjects rather than of rules made the gap countable. (iteration 3)
- reading `TRIGGER_KEYS` before `parseTrigger` made the field list derivable rather than guessable, because the allowlist is the parser's own contract. Reading the installer's non-cron branch answered the "does it need a schedule" question that the trigger fields alone cannot answer. (iteration 4)
- reading the WhatsApp helper's doc comment before its body gave the reasoning for the length check in the authors' words, which is the part a second receiver must not lose. Comparing the header regex against ClickUp's documented header found the one real incompatibility in a single read. (iteration 5)
- grepping for sweep, prune and retention in the two queue modules answered the retention question in one call, because an absence is as decisive as a presence when the search covers the whole module. Reading `finishRequest` established that the marker outlives the request, which is what makes a short TTL unsafe. (iteration 6)
- reading the record's `FIELD_GROUPS` before the interfaces showed that a new field costs no schema change, which turns the question from "can we" into "where". Reading `deriveRequestId` settled the recovery question in one line, because a truncated digest is obviously one-way. (iteration 7)
- counting the catalog's files and sections before reading any entry made the gallery's shape a measurement rather than an impression, and reading the closest existing recipe showed the exact page structure a workflow recipe would copy. (iteration 8)
- reading the post-commit hook's marker check before the runtime's dispatch code showed that the one existing bot-to-bot guard is a shell condition, which is why it is easy to miss and easy to widen. Reading the template's `skills` field found the one legitimate cross-bot channel: text carried into a prompt. (iteration 9)
- reading the child-refusal list before the trigger code found the single most load-bearing constant for the whole research topic, because it is the enforcement point every new verb must pass through. Reading `renderTrigger` found the multi-trigger gap that no doc mentions. (iteration 10)
- comparing the three dedupe keys side by side produced the iteration's most useful conclusion, because the difference between a delivery id and a domain-event id is exactly the difference between processing a redelivery twice and not. Reading the WhatsApp receiver as the local comparison point turned an abstract provider question into a concrete reuse question. (iteration 11)
- reading the lease skip reason beside GitHub Actions' concurrency group turned a vague "what can we learn" question into a precise one, because the two mechanisms answer the same question — what happens when a second fire arrives while the first is running — with opposite answers, and the runtime's answer is the one the child-write bar requires. (iteration 12)
- reading the invariant list as a whole rather than grepping for one id exposed both the nine trigger-shape checks and the empty advisory list, and it also caught a wrong finding from iteration 10. A list read end to end is a better contradiction detector than a targeted grep. (iteration 13)
- reading the router's policy block before its vocabulary showed that the defer outcome is the designed answer to an unmatched request, which reframes the problem from "add keywords" to "add a mode and then keywords". Reading the four tool surfaces side by side found the Write-versus-Bash split that no single mode's entry reveals. (iteration 14)
- reading the phase packet's own file shape before writing any seed made the seed format concrete, because the seed is a compression of files that already exist rather than an invention. Reading the acceptance-criteria contract turned "first acceptance check" from a phrase into a constraint: it must be command-settleable. (iteration 15)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- looking for a webhook receiver in the runtime wasted a call, because the only listener is a chat transport. The lesson is to grep for the trigger kind first and only then for the transport. (iteration 1)
- opening the author YAML expecting a step vocabulary cost a call for one line. The lesson is to check a file's line count before reading it for structure. (iteration 2)
- guessing line numbers from a `sed` window cost a verification pass, because the JSON's blank-line layout differs from the prose files. The lesson is to grep for the exact string before citing a line. (iteration 3)
- looking for a nested filter field cost a call, because the parser is flat by construction. The lesson is to read the unknown-key check before proposing a nested shape. (iteration 4)
- looking for a shared signature utility cost a call, because the helper is module-local. The lesson is to check whether a helper is exported before planning to reuse it. (iteration 5)
- looking for a replay-window constant cost a call, because the runtime has none. The lesson is to treat a missing constant as a finding rather than as a search failure. (iteration 6)
- the `resultEventId` name nearly read as the delivery event. The lesson is to check whether a similarly named field already means something else before proposing a new one. (iteration 7)
- reading the catalog index's first 70 lines cost a call for structure that a section grep then gave in one line. The lesson is to grep headings before reading prose. (iteration 8)
- grepping for a workflow primitive cost a call, because the runtime has none. The lesson is that an absence in a small runtime is a finding, not a failed search. (iteration 9)
- the web search returned mostly third-party rate-limit commentary rather than the provider's own polling guidance, so the strongest web claim rests on the official rate-limits page and the polling advice is a secondary source. That is a source-diversity weakness worth naming rather than smoothing over. (iteration 10)
- the GitHub retry and timeout facts came from a third-party guide rather than GitHub's own pages, so those two findings carry a weaker source than the signature finding. Naming that split is more honest than presenting all four as equally sourced. (iteration 11)
- the Zapier evidence came from a third-party beginner's guide rather than Zapier's own pricing page, so the exact minute figures are secondary-sourced. The shape of the claim (plan-dependent floor) is safe; the numbers should be re-checked before any of them reaches a plan seed. (iteration 12)
- iteration 10 trusted a renderer's comment about who reads its output without checking the checker that runs first. The root cause is reading one layer of a two-layer guarantee. (iteration 13)
- the first pass assumed the fix was vocabulary, and only the tool-surface comparison showed that a vocabulary fix would route to a packet that cannot validate its own output. The lesson is to read the destination's permissions before the route's words. (iteration 14)
- the Value and Cost calibrations are inferences, not citations, because the repo has no rubric. That is the honest state and the table must carry the inference marker rather than a false citation. (iteration 15)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A bot with two triggers, one webhook and one cron: `renderTrigger` reads only the first start, so a second start is silently inert. A workflow that needs both must be two bots or one cron bot whose precheck also covers the webhook case. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: A bot with two triggers, one webhook and one cron: `renderTrigger` reads only the first start, so a second start is silently inert. A workflow that needs both must be two bots or one cron bot whose precheck also covers the webhook case.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A bot with two triggers, one webhook and one cron: `renderTrigger` reads only the first start, so a second start is silently inert. A workflow that needs both must be two bots or one cron bot whose precheck also covers the webhook case.

### A second checker for workflow files: the existing checker already carries nine trigger-shape invariants beside the definition ones, so a workflow check belongs in `HARD_INVARIANTS` as a new `workflow.*` family rather than in a parallel script. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: A second checker for workflow files: the existing checker already carries nine trigger-shape invariants beside the definition ones, so a workflow check belongs in `HARD_INVARIANTS` as a new `workflow.*` family rather than in a parallel script.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A second checker for workflow files: the existing checker already carries nine trigger-shape invariants beside the definition ones, so a workflow check belongs in `HARD_INVARIANTS` as a new `workflow.*` family rather than in a parallel script.

### A sub-fifteen-minute poller: the floor is a constant in the routine module and the installer checks it on every install, so a workflow that polled every minute would have to bypass the installer rather than extend it. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: A sub-fifteen-minute poller: the floor is a constant in the routine module and the installer checks it on every install, so a workflow that polled every minute would have to bypass the installer rather than extend it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A sub-fifteen-minute poller: the floor is a constant in the routine module and the installer checks it on every install, so a workflow that polled every minute would have to bypass the installer rather than extend it.

### Adding a workflow check as a hard invariant on the existing checker: the checker's unit is one `BOT.md` in one `bots/` folder, and a workflow spans files, so a hard invariant there would have no subject to fail. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Adding a workflow check as a hard invariant on the existing checker: the checker's unit is one `BOT.md` in one `bots/` folder, and a workflow spans files, so a hard invariant there would have no subject to fail.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a workflow check as a hard invariant on the existing checker: the checker's unit is one `BOT.md` in one `bots/` folder, and a workflow spans files, so a hard invariant there would have no subject to fail.

### Adding the bound to `RetentionConfig` without a sweep: the config is read by the status and installer paths, and nothing in the queue reads it, so a bound with no sweep would be a documented promise the runtime does not keep. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Adding the bound to `RetentionConfig` without a sweep: the config is read by the status and installer paths, and nothing in the queue reads it, so a bound with no sweep would be a documented promise the runtime does not keep.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding the bound to `RetentionConfig` without a sweep: the config is read by the status and installer paths, and nothing in the queue reads it, so a bound with no sweep would be a documented promise the runtime does not keep.

### Adding the event to `dispatch` instead of `request`: `dispatch` describes when and how late a run fired, and its `source` is already a free string the status surfaces branch on; the event belongs with the request that carried it. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Adding the event to `dispatch` instead of `request`: `dispatch` describes when and how late a run fired, and its `source` is already a free string the status surfaces branch on; the event belongs with the request that carried it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding the event to `dispatch` instead of `request`: `dispatch` describes when and how late a run fired, and its `source` is already a free string the status surfaces branch on; the event belongs with the request that carried it.

### Adding workflow keywords to `hub-identity`: the discovery-class contract says a hub-identity match scores zero modes and defers, so the request would be answered with a disambiguation question rather than a route. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: Adding workflow keywords to `hub-identity`: the discovery-class contract says a hub-identity match scores zero modes and defers, so the request would be answered with a disambiguation question rather than a route.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding workflow keywords to `hub-identity`: the discovery-class contract says a hub-identity match scores zero modes and defers, so the request would be answered with a disambiguation question rather than a route.

### Adding workflow vocabulary to `author-workflow` without a fifth mode: the author mode forbids Bash, so the route would reach a packet that cannot run the checker or the installer, and the user would be told to author a file the mode cannot validate. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: Adding workflow vocabulary to `author-workflow` without a fifth mode: the author mode forbids Bash, so the route would reach a packet that cannot run the checker or the installer, and the user would be told to author a file the mode cannot validate.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding workflow vocabulary to `author-workflow` without a fifth mode: the author mode forbids Bash, so the route would reach a packet that cannot run the checker or the installer, and the user would be told to author a file the mode cannot validate.

### Binding the receiver to a public interface: the existing listener's host constant is `127.0.0.1`, and widening it would change the security posture of the chat transport too. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Binding the receiver to a public interface: the existing listener's host constant is `127.0.0.1`, and widening it would change the security posture of the chat transport too.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Binding the receiver to a public interface: the existing listener's host constant is `127.0.0.1`, and widening it would change the security posture of the chat transport too.

### Building a separate gallery artifact: the feature catalog already carries the frontmatter, the section numbering, the per-feature reference shape and the freshness fields, so a second gallery would duplicate all four and drift from the first. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Building a separate gallery artifact: the feature catalog already carries the frontmatter, the section numbering, the per-feature reference shape and the freshness fields, so a second gallery would duplicate all four and drift from the first.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Building a separate gallery artifact: the feature catalog already carries the frontmatter, the section numbering, the per-feature reference shape and the freshness fields, so a second gallery would duplicate all four and drift from the first.

### Checking a workflow at run time instead of at check time: the checker's whole value is that it refuses before a run, and a workflow that only failed at dispatch would have already spent a run record. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: Checking a workflow at run time instead of at check time: the checker's whole value is that it refuses before a run, and a workflow that only failed at dispatch would have already spent a run record.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Checking a workflow at run time instead of at check time: the checker's whole value is that it refuses before a run, and a workflow that only failed at dispatch would have already spent a run record.

### Composing by having one bot's prompt name another bot's id: the prompt is text, and nothing in the runtime resolves a bot id inside a prompt into a dispatch, so this composes nothing and only invites a child to try. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Composing by having one bot's prompt name another bot's id: the prompt is text, and nothing in the runtime resolves a bot id inside a prompt into a dispatch, so this composes nothing and only invites a child to try.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Composing by having one bot's prompt name another bot's id: the prompt is text, and nothing in the runtime resolves a bot id inside a prompt into a dispatch, so this composes nothing and only invites a child to try.

### Copying GitHub Actions' pending slot: a pending run is a queued run, and a queued run is what the child-write bar forbids a bot from creating. The lease's drop-on-held behaviour is the correct shape for this runtime, not a limitation to fix. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Copying GitHub Actions' pending slot: a pending run is a queued run, and a queued run is what the child-write bar forbids a bot from creating. The lease's drop-on-held behaviour is the correct shape for this runtime, not a limitation to fix.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying GitHub Actions' pending slot: a pending run is a queued run, and a queued run is what the child-write bar forbids a bot from creating. The lease's drop-on-held behaviour is the correct shape for this runtime, not a limitation to fix.

### Copying Temporal's replay model: it needs an append-only event history per workflow and a worker that can replay it deterministically, and the runtime's unit is one run with one record, so a replay engine would be a second execution model beside the first. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Copying Temporal's replay model: it needs an append-only event history per workflow and a worker that can replay it deterministically, and the runtime's unit is one run with one record, so a replay engine would be a second execution model beside the first.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying Temporal's replay model: it needs an append-only event history per workflow and a worker that can replay it deterministically, and the runtime's unit is one run with one record, so a replay engine would be a second execution model beside the first.

### Copying Zapier's plan-dependent polling floor: the runtime has one floor of 900 seconds for every bot, and making it a per-bot or per-plan number would put a billing concept inside a definition file. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Copying Zapier's plan-dependent polling floor: the runtime has one floor of 900 seconds for every bot, and making it a per-bot or per-plan number would put a billing concept inside a definition file.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Copying Zapier's plan-dependent polling floor: the runtime has one floor of 900 seconds for every bot, and making it a per-bot or per-plan number would put a billing concept inside a definition file.

### Deduping on the done folder instead of the marker: the done folder holds requests, not events, and its name is the request id, which is already derived from the marker's key, so reading it would be a slower path to the same answer. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Deduping on the done folder instead of the marker: the done folder holds requests, not events, and its name is the request id, which is already derived from the marker's key, so reading it would be a slower path to the same answer.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Deduping on the done folder instead of the marker: the done folder holds requests, not events, and its name is the request id, which is already derived from the marker's key, so reading it would be a slower path to the same answer.

### Extending `/bots:author` in place with workflow fields: the router's contract is "write or edit one bots/<id>/BOT.md", and the mode contract's non-goals already exclude everything that is not one definition file. Adding a multi-file workflow to it would break the one-file promise the presentation contract's success display makes. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Extending `/bots:author` in place with workflow fields: the router's contract is "write or edit one bots/<id>/BOT.md", and the mode contract's non-goals already exclude everything that is not one definition file. Adding a multi-file workflow to it would break the one-file promise the presentation contract's success display makes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Extending `/bots:author` in place with workflow fields: the router's contract is "write or edit one bots/<id>/BOT.md", and the mode contract's non-goals already exclude everything that is not one definition file. Adding a multi-file workflow to it would break the one-file promise the presentation contract's success display makes.

### Following GitHub's delivery-id dedupe key: a delivery id changes on every redelivery, so a redelivered event would be processed twice. ClickUp's `webhook_id:history_item_id` composite is the only one of the three that survives a redelivery, which makes it the right model for a first trigger kind. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Following GitHub's delivery-id dedupe key: a delivery id changes on every redelivery, so a redelivered event would be processed twice. ClickUp's `webhook_id:history_item_id` composite is the only one of the three that survives a redelivery, which makes it the right model for a first trigger kind.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Following GitHub's delivery-id dedupe key: a delivery id changes on every redelivery, so a redelivered event would be processed twice. ClickUp's `webhook_id:history_item_id` composite is the only one of the three that survives a redelivery, which makes it the right model for a first trigger kind.

### Following Linear's retry model: three attempts over seven hours then a manual re-enable is a worse contract than a durable local queue that the receiver drains, and it would make the runtime's behaviour depend on a provider's patience. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Following Linear's retry model: three attempts over seven hours then a manual re-enable is a worse contract than a durable local queue that the receiver drains, and it would make the runtime's behaviour depend on a provider's patience.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Following Linear's retry model: three attempts over seven hours then a manual re-enable is a worse contract than a durable local queue that the receiver drains, and it would make the runtime's behaviour depend on a provider's patience.

### Giving a plan seed a task list: a seed that enumerated tasks would duplicate `tasks.md` and would be stale the moment the phase started. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: Giving a plan seed a task list: a seed that enumerated tasks would duplicate `tasks.md` and would be stale the moment the phase started.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Giving a plan seed a task list: a seed that enumerated tasks would duplicate `tasks.md` and would be stale the moment the phase started.

### Letting a workflow step answer another bot's needs-you item: `bots answer` is a run-mode verb that needs a tty unless the actor is the operator, so a bot answering another bot's item would either fail the tty check or impersonate the operator. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Letting a workflow step answer another bot's needs-you item: `bots answer` is a run-mode verb that needs a tty unless the actor is the operator, so a bot answering another bot's item would either fail the tty check or impersonate the operator.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Letting a workflow step answer another bot's needs-you item: `bots answer` is a run-mode verb that needs a tty unless the actor is the operator, so a bot answering another bot's item would either fail the tty check or impersonate the operator.

### Letting a workflow step enqueue the next bot: the only enqueue paths are the CLI verb, the post-commit leg and an answered needs-you item, and the post-commit leg already refuses inside a run. A workflow that enqueued its next step would be exactly the bot-starts-another-bot the child-write bar forbids. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Letting a workflow step enqueue the next bot: the only enqueue paths are the CLI verb, the post-commit leg and an answered needs-you item, and the post-commit leg already refuses inside a run. A workflow that enqueued its next step would be exactly the bot-starts-another-bot the child-write bar forbids.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Letting a workflow step enqueue the next bot: the only enqueue paths are the CLI verb, the post-commit leg and an answered needs-you item, and the post-commit leg already refuses inside a run. A workflow that enqueued its next step would be exactly the bot-starts-another-bot the child-write bar forbids.

### Looking for a `--strict` behaviour that differs from the default: with an empty advisory list the two runs are identical, so any claim that `--strict` catches more is false until an advisory id exists. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: Looking for a `--strict` behaviour that differs from the default: with an empty advisory list the two runs are identical, so any claim that `--strict` catches more is false until an advisory id exists.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a `--strict` behaviour that differs from the default: with an empty advisory list the two runs are identical, so any claim that `--strict` catches more is false until an advisory id exists.

### Looking for a comparable tool that lets one agent start another: every one of the four either forbids it (Actions' token scoping) or makes it an explicit operator action (Temporal's client start, Zapier's Zap-to-Zap webhook). None of them treats agent-to-agent dispatch as a first-class primitive, which supports the child-write bar rather than challenging it. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Looking for a comparable tool that lets one agent start another: every one of the four either forbids it (Actions' token scoping) or makes it an explicit operator action (Temporal's client start, Zapier's Zap-to-Zap webhook). None of them treats agent-to-agent dispatch as a first-class primitive, which supports the child-write bar rather than challenging it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a comparable tool that lets one agent start another: every one of the four either forbids it (Actions' token scoping) or makes it an explicit operator action (Temporal's client start, Zapier's Zap-to-Zap webhook). None of them treats agent-to-agent dispatch as a first-class primitive, which supports the child-write bar rather than challenging it.

### Looking for a comparable tool whose schedule is not workflow state: only the runtime's cron, which lives in the definition and is installed into launchd. That is the one place the runtime is simpler than all four, and it is simpler because it has one trigger per bot. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Looking for a comparable tool whose schedule is not workflow state: only the runtime's cron, which lives in the definition and is installed into launchd. That is the one place the runtime is simpler than all four, and it is simpler because it has one trigger per bot.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a comparable tool whose schedule is not workflow state: only the runtime's cron, which lives in the definition and is installed into launchd. That is the one place the runtime is simpler than all four, and it is simpler because it has one trigger per bot.

### Looking for a generic signature helper shared by transports: `signatureOk` is a module-local function in `channel-whatsapp.ts`, not an exported utility, so a second receiver would either duplicate it or promote it. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for a generic signature helper shared by transports: `signatureOk` is a module-local function in `channel-whatsapp.ts`, not an exported utility, so a second receiver would either duplicate it or promote it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a generic signature helper shared by transports: `signatureOk` is a module-local function in `channel-whatsapp.ts`, not an exported utility, so a second receiver would either duplicate it or promote it.

### Looking for a marker sweep in the drain: the drain's only folder operations are claim, finish, retry, release and quarantine, so a sweep would be new code rather than a call to an existing one. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Looking for a marker sweep in the drain: the drain's only folder operations are claim, finish, retry, release and quarantine, so a sweep would be new code rather than a call to an existing one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a marker sweep in the drain: the drain's only folder operations are claim, finish, retry, release and quarantine, so a sweep would be new code rather than a call to an existing one.

### Looking for a mode whose tool surface allows both Write and Bash: none of the four does. Author has Write without Bash; run, schedule and status have Bash without Write. A create-workflow command needs both, which is the strongest argument for a fifth mode. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: Looking for a mode whose tool surface allows both Write and Bash: none of the four does. Author has Write without Bash; run, schedule and status have Bash without Write. A create-workflow command needs both, which is the strongest argument for a fifth mode.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a mode whose tool surface allows both Write and Bash: none of the four does. Author has Write without Bash; run, schedule and status have Bash without Write. A create-workflow command needs both, which is the strongest argument for a fifth mode.

### Looking for a nested-object trigger field anywhere in the parser: every kind's fields are scalars (`expression`, `name`) and the unknown-key check is flat, so a nested `filter` object would be refused as `unknown-key` today. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for a nested-object trigger field anywhere in the parser: every kind's fields are scalars (`expression`, `name`) and the unknown-key check is flat, so a nested `filter` object would be refused as `unknown-key` today.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a nested-object trigger field anywhere in the parser: every kind's fields are scalars (`expression`, `name`) and the unknown-key check is flat, so a nested `filter` object would be refused as `unknown-key` today.

### Looking for a permission that would let a bot enqueue: the mode registry's tool surfaces grant Bash to run, schedule and status but never a bot-to-bot verb, and the run marker is the only signal a child has about its own nesting. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Looking for a permission that would let a bot enqueue: the mode registry's tool surfaces grant Bash to run, schedule and status but never a bot-to-bot verb, and the run marker is the only signal a child has about its own nesting.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a permission that would let a bot enqueue: the mode registry's tool surfaces grant Bash to run, schedule and status but never a bot-to-bot verb, and the run marker is the only signal a child has about its own nesting.

### Looking for a phase number reserved for workflow work: none is reserved, so the seed has to propose a number and accept that the operator may renumber it. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: Looking for a phase number reserved for workflow work: none is reserved, so the seed has to propose a number and accept that the operator may renumber it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a phase number reserved for workflow work: none is reserved, so the seed has to propose a number and accept that the operator may renumber it.

### Looking for a poll cursor or watermark field in the runtime: there is none. The only state a cron bot keeps between fires is whatever its own precheck and its own files hold, which means a poller's watermark is the bot's problem, not the runtime's. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Looking for a poll cursor or watermark field in the runtime: there is none. The only state a cron bot keeps between fires is whatever its own precheck and its own files hold, which means a poller's watermark is the bot's problem, not the runtime's.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a poll cursor or watermark field in the runtime: there is none. The only state a cron bot keeps between fires is whatever its own precheck and its own files hold, which means a poller's watermark is the bot's problem, not the runtime's.

### Looking for a provider that pushes to a localhost URL: none of the three does. Every hosted webhook model assumes a public endpoint, so a local-first runtime needs either a tunnel the operator runs or a relay, and neither is in the runtime today. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Looking for a provider that pushes to a localhost URL: none of the three does. Every hosted webhook model assumes a public endpoint, so a local-first runtime needs either a tunnel the operator runs or a relay, and neither is in the runtime today.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a provider that pushes to a localhost URL: none of the three does. Every hosted webhook model assumes a public endpoint, so a local-first runtime needs either a tunnel the operator runs or a relay, and neither is in the runtime today.

### Looking for a replay-window constant anywhere in the runtime: there is none. The WhatsApp receiver checks the digest only, with no timestamp tolerance, so the runtime has no replay-window precedent to copy. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Looking for a replay-window constant anywhere in the runtime: there is none. The WhatsApp receiver checks the digest only, with no timestamp tolerance, so the runtime has no replay-window precedent to copy.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a replay-window constant anywhere in the runtime: there is none. The WhatsApp receiver checks the digest only, with no timestamp tolerance, so the runtime has no replay-window precedent to copy.

### Looking for a replay-window or timestamp check in the existing receiver: the WhatsApp helper checks only the digest over the raw bytes, with no timestamp tolerance, so there is no replay-window precedent to copy. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for a replay-window or timestamp check in the existing receiver: the WhatsApp helper checks only the digest over the raw bytes, with no timestamp tolerance, so there is no replay-window precedent to copy.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a replay-window or timestamp check in the existing receiver: the WhatsApp helper checks only the digest over the raw bytes, with no timestamp tolerance, so there is no replay-window precedent to copy.

### Looking for a scoring rubric in the repo: there is none, and the absence means the Value and Cost columns are this research's own judgement and must be defended in the Evidence cell rather than cited to a rule. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: Looking for a scoring rubric in the repo: there is none, and the absence means the Value and Cost columns are this research's own judgement and must be defended in the Evidence cell rather than cited to a rule.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a scoring rubric in the repo: there is none, and the absence means the Value and Cost columns are this research's own judgement and must be defended in the Evidence cell rather than cited to a rule.

### Looking for a shared signature header name across the three: GitHub uses `X-Hub-Signature-256`, ClickUp uses `X-Signature`, and Linear uses its own header, so a trigger kind cannot be provider-agnostic at the header level. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Looking for a shared signature header name across the three: GitHub uses `X-Hub-Signature-256`, ClickUp uses `X-Signature`, and Linear uses its own header, so a trigger kind cannot be provider-agnostic at the header level.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a shared signature header name across the three: GitHub uses `X-Hub-Signature-256`, ClickUp uses `X-Signature`, and Linear uses its own header, so a trigger kind cannot be provider-agnostic at the header level.

### Looking for a status surface that already prints the event: the status index projects the source only, so no surface would show a new field without a projection change. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Looking for a status surface that already prints the event: the status index projects the source only, so no surface would show a new field without a projection change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a status surface that already prints the event: the status index projects the source only, so no surface would show a new field without a projection change.

### Looking for a template registry or manifest: the only template asset is `bot-template.txt`, and no manifest lists templates. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Looking for a template registry or manifest: the only template asset is `bot-template.txt`, and no manifest lists templates.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a template registry or manifest: the only template asset is `bot-template.txt`, and no manifest lists templates.

### Looking for a way to make a queue trigger scheduled: `trigger-not-cron` closes it, and the queue trigger's own intake is the enqueue verb, which a child may not run. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Looking for a way to make a queue trigger scheduled: `trigger-not-cron` closes it, and the queue trigger's own intake is the enqueue verb, which a child may not run.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a way to make a queue trigger scheduled: `trigger-not-cron` closes it, and the queue trigger's own intake is the enqueue verb, which a child may not run.

### Looking for a workflow entry in `mode-registry.json`'s `packetKind` vocabulary: the axis offers workflow, surface and transport, and all four bot modes already use `workflow`, so the word cannot distinguish a workflow packet from a bot packet. A new mode would need a different discriminator, not a new `packetKind`. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Looking for a workflow entry in `mode-registry.json`'s `packetKind` vocabulary: the axis offers workflow, surface and transport, and all four bot modes already use `workflow`, so the word cannot distinguish a workflow packet from a bot packet. A new mode would need a different discriminator, not a new `packetKind`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a workflow entry in `mode-registry.json`'s `packetKind` vocabulary: the axis offers workflow, surface and transport, and all four bot modes already use `workflow`, so the word cannot distinguish a workflow packet from a bot packet. A new mode would need a different discriminator, not a new `packetKind`.

### Looking for a workflow or pipeline primitive in the runtime: there is none. The runtime's units are one definition, one request, one run and one record, and the only multi-bot path is `enqueue --git-commit`, which fans one commit out to every git-hook bot independently. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Looking for a workflow or pipeline primitive in the runtime: there is none. The runtime's units are one definition, one request, one run and one record, and the only multi-bot path is `enqueue --git-commit`, which fans one commit out to every git-hook bot independently.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a workflow or pipeline primitive in the runtime: there is none. The runtime's units are one definition, one request, one run and one record, and the only multi-bot path is `enqueue --git-commit`, which fans one commit out to every git-hook bot independently.

### Looking for an existing event field under another name: the record's `request` block has `resultEventId`, which names the run's own result event, not the delivery that started it. The two are different events and the name collision is the trap. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Looking for an existing event field under another name: the record's `request` block has `resultEventId`, which names the run's own result event, not the delivery that started it. The two are different events and the name collision is the trap.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing event field under another name: the record's `request` block has `resultEventId`, which names the run's own result event, not the delivery that started it. The two are different events and the name collision is the trap.

### Looking for an existing workflow asset anywhere under `.skilled/commands/bots/assets/`: the folder holds only the author, run, schedule and status presentation and workflow pairs, all single-bot. There is no workflow template to extend. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Looking for an existing workflow asset anywhere under `.skilled/commands/bots/assets/`: the folder holds only the author, run, schedule and status presentation and workflow pairs, all single-bot. There is no workflow template to extend.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing workflow asset anywhere under `.skilled/commands/bots/assets/`: the folder holds only the author, run, schedule and status presentation and workflow pairs, all single-bot. There is no workflow template to extend.

### Looking for an existing workflow invariant id: there is none, and the absence is the finding. A workflow file today would be read by nothing, which means a malformed one would fail at dispatch rather than at check. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: Looking for an existing workflow invariant id: there is none, and the absence is the finding. A workflow file today would be read by nothing, which means a malformed one would fail at dispatch rather than at check.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing workflow invariant id: there is none, and the absence is the finding. A workflow file today would be read by nothing, which means a malformed one would fail at dispatch rather than at check.

### Looking for an existing workflow keyword in any of the eight scoring classes: there is none, and the absence is the finding. The router's vocabulary is entirely about bots, so a workflow request is currently indistinguishable from a hub-identity request. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: Looking for an existing workflow keyword in any of the eight scoring classes: there is none, and the absence is the finding. The router's vocabulary is entirely about bots, so a workflow request is currently indistinguishable from a hub-identity request.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing workflow keyword in any of the eight scoring classes: there is none, and the absence is the finding. The router's vocabulary is entirely about bots, so a workflow request is currently indistinguishable from a hub-identity request.

### Looking for an existing workflow or recipe folder under the hub: the feature-catalog's 17 folders cover activity, apps, conversations, definition, foundations, hub-routing, memory, operator-loop, requests, routines, runs, scheduling, skills, status, terminal-screen, vault and working-place. None is a workflow or recipe folder. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Looking for an existing workflow or recipe folder under the hub: the feature-catalog's 17 folders cover activity, apps, conversations, definition, foundations, hub-routing, memory, operator-loop, requests, routines, runs, scheduling, skills, status, terminal-screen, vault and working-place. None is a workflow or recipe folder.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing workflow or recipe folder under the hub: the feature-catalog's 17 folders cover activity, apps, conversations, definition, foundations, hub-routing, memory, operator-loop, requests, routines, runs, scheduling, skills, status, terminal-screen, vault and working-place. None is a workflow or recipe folder.

### Making a workflow check advisory: `ADVISORY_INVARIANTS` is empty by design and `--strict` is therefore a no-op today, so an advisory workflow check would be invisible in the default run and would not gate anything. -- BLOCKED (iteration 13, 1 attempts)
- What was tried: Making a workflow check advisory: `ADVISORY_INVARIANTS` is empty by design and `--strict` is therefore a no-op today, so an advisory workflow check would be invisible in the default run and would not gate anything.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Making a workflow check advisory: `ADVISORY_INVARIANTS` is empty by design and `--strict` is therefore a no-op today, so an advisory workflow check would be invisible in the default run and would not gate anything.

### Making the gallery a generated index over `bots/` folders: the catalog documents shipped capabilities, not a repository's own bots, and mixing the two would make the catalog's version authority meaningless. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Making the gallery a generated index over `bots/` folders: the catalog documents shipped capabilities, not a repository's own bots, and mixing the two would make the catalog's version authority meaningless.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Making the gallery a generated index over `bots/` folders: the catalog documents shipped capabilities, not a repository's own bots, and mixing the two would make the catalog's version authority meaningless.

### Making the new field required: a manual or scheduled run has no event, and the record already models that absence as null for `requestId`, so a required field would break every non-queued run. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Making the new field required: a manual or scheduled run has no event, and the record already models that absence as null for `requestId`, so a required field would break every non-queued run.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Making the new field required: a manual or scheduled run has no event, and the record already models that absence as null for `requestId`, so a required field would break every non-queued run.

### Putting the event selection in per-kind fields: OpenBot's seven kinds all share one `GoalTriggerFilter`, and the runtime's `TRIGGER_KEYS` allowlist is per kind, so a shared filter would need a nested object the current parser does not accept. The narrower reading is a flat field set per kind, matching `cron`'s single `expression`. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Putting the event selection in per-kind fields: OpenBot's seven kinds all share one `GoalTriggerFilter`, and the runtime's `TRIGGER_KEYS` allowlist is per kind, so a shared filter would need a nested object the current parser does not accept. The narrower reading is a flat field set per kind, matching `cron`'s single `expression`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Putting the event selection in per-kind fields: OpenBot's seven kinds all share one `GoalTriggerFilter`, and the runtime's `TRIGGER_KEYS` allowlist is per kind, so a shared filter would need a nested object the current parser does not accept. The narrower reading is a flat field set per kind, matching `cron`'s single `expression`.

### Putting the webhook secret in BOT.md: the template's `secrets` field names a vault entry, and the vault's own grammar and size caps are the only validation a secret gets, so a literal secret in a definition would bypass both. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Putting the webhook secret in BOT.md: the template's `secrets` field names a vault entry, and the vault's own grammar and size caps are the only validation a secret gets, so a literal secret in a definition would bypass both.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Putting the webhook secret in BOT.md: the template's `secrets` field names a vault entry, and the vault's own grammar and size caps are the only validation a secret gets, so a literal secret in a definition would bypass both.

### Ranking by cost alone: the cheapest opportunities are documentation edits, which would rank first and deliver nothing the worked case needs. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: Ranking by cost alone: the cheapest opportunities are documentation edits, which would rank first and deliver nothing the worked case needs.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking by cost alone: the cheapest opportunities are documentation edits, which would rank first and deliver nothing the worked case needs.

### Ranking by value alone: the three dropped shapes are all high-value in the abstract and all impossible in this runtime, so a value-only ranking would put them at the top. -- BLOCKED (iteration 15, 1 attempts)
- What was tried: Ranking by value alone: the three dropped shapes are all high-value in the abstract and all impossible in this runtime, so a value-only ranking would put them at the top.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking by value alone: the three dropped shapes are all high-value in the abstract and all impossible in this runtime, so a value-only ranking would put them at the top.

### Reading a webhook receiver out of the runtime: the only HTTP listener in the tree is the WhatsApp Cloud API webhook inside `channel-whatsapp.ts`, which is a chat transport and not a bot trigger. A webhook trigger would be new surface, not a rewiring of existing surface. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading a webhook receiver out of the runtime: the only HTTP listener in the tree is the WhatsApp Cloud API webhook inside `channel-whatsapp.ts`, which is a chat transport and not a bot trigger. A webhook trigger would be new surface, not a rewiring of existing surface.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading a webhook receiver out of the runtime: the only HTTP listener in the tree is the WhatsApp Cloud API webhook inside `channel-whatsapp.ts`, which is a chat transport and not a bot trigger. A webhook trigger would be new surface, not a rewiring of existing surface.

### Reading the author YAML for step structure to reuse: it is one action step, so there is no step vocabulary to copy. A create-workflow YAML would be written fresh. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reading the author YAML for step structure to reuse: it is one action step, so there is no step vocabulary to copy. A create-workflow YAML would be written fresh.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the author YAML for step structure to reuse: it is one action step, so there is no step vocabulary to copy. A create-workflow YAML would be written fresh.

### Reading the doctor presentation contract for a workflow section: the route's assets are the check report and result templates for `bot-check.cjs` only. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading the doctor presentation contract for a workflow section: the route's assets are the check report and result templates for `bot-check.cjs` only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the doctor presentation contract for a workflow section: the route's assets are the check report and result templates for `bot-check.cjs` only.

### Reading the installer for a webhook job type: the installer's only job kinds are the cron job and the queue-drain job, so there is no place to install a receiver. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Reading the installer for a webhook job type: the installer's only job kinds are the cron job and the queue-drain job, so there is no place to install a receiver.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the installer for a webhook job type: the installer's only job kinds are the cron job and the queue-drain job, so there is no place to install a receiver.

### Reading the OpenBot backend for its signature verification: the snapshot under `specs/system-skilled-bots/context/OpenBot-main` carries `app`, `api` and `docs` but no backend package, so the verification code is not in the tree. The generated model and the OpenAPI fragments are the available evidence, and the ClickUp docs supply the signature mechanics. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading the OpenBot backend for its signature verification: the snapshot under `specs/system-skilled-bots/context/OpenBot-main` carries `app`, `api` and `docs` but no backend package, so the verification code is not in the tree. The generated model and the OpenAPI fragments are the available evidence, and the ClickUp docs supply the signature mechanics.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the OpenBot backend for its signature verification: the snapshot under `specs/system-skilled-bots/context/OpenBot-main` carries `app`, `api` and `docs` but no backend package, so the verification code is not in the tree. The generated model and the OpenAPI fragments are the available evidence, and the ClickUp docs supply the signature mechanics.

### Recovering the event from the request id: the id is a truncated digest, so it is one-way by construction and no amount of record reading recovers the event key from it. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Recovering the event from the request id: the id is a truncated digest, so it is one-way by construction and no amount of record reading recovers the event key from it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recovering the event from the request id: the id is a truncated digest, so it is one-way by construction and no amount of record reading recovers the event key from it.

### Relying on a signature check alone for replay defence: all three providers sign, and none of the three signatures carries a timestamp the receiver is told to check, so a replay window has to be built from the payload's own timestamps or from the dedupe key. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Relying on a signature check alone for replay defence: all three providers sign, and none of the three signatures carries a timestamp the receiver is told to check, so a replay window has to be built from the payload's own timestamps or from the dedupe key.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Relying on a signature check alone for replay defence: all three providers sign, and none of the three signatures carries a timestamp the receiver is told to check, so a replay window has to be built from the payload's own timestamps or from the dedupe key.

### Relying on the ordered-keyword mechanism for workflow phrasing: `orderedKeywordBlockers` already contains `creating` and `writing`, so the two most natural phrasings of a make-a-workflow request are exactly the ones that suppress ordered matching. -- BLOCKED (iteration 14, 1 attempts)
- What was tried: Relying on the ordered-keyword mechanism for workflow phrasing: `orderedKeywordBlockers` already contains `creating` and `writing`, so the two most natural phrasings of a make-a-workflow request are exactly the ones that suppress ordered matching.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Relying on the ordered-keyword mechanism for workflow phrasing: `orderedKeywordBlockers` already contains `creating` and `writing`, so the two most natural phrasings of a make-a-workflow request are exactly the ones that suppress ordered matching.

### Reusing `signatureOk` verbatim for ClickUp: its regex demands the `sha256=` prefix, and ClickUp's header is bare hex, so a shared helper would have to take the expected header shape as a parameter rather than hard-code one. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Reusing `signatureOk` verbatim for ClickUp: its regex demands the `sha256=` prefix, and ClickUp's header is bare hex, so a shared helper would have to take the expected header shape as a parameter rather than hard-code one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reusing `signatureOk` verbatim for ClickUp: its regex demands the `sha256=` prefix, and ClickUp's header is bare hex, so a shared helper would have to take the expected header shape as a parameter rather than hard-code one.

### Reusing the `queue` kind for a webhook: `queue` names a queue and renders as `on queue <name>`, and nothing feeds a named queue from outside, so a webhook delivered into a queue name would still need a receiver and would lose the source identity the dedupe key needs. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Reusing the `queue` kind for a webhook: `queue` names a queue and renders as `on queue <name>`, and nothing feeds a named queue from outside, so a webhook delivered into a queue name would still need a receiver and would lose the source identity the dedupe key needs.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reusing the `queue` kind for a webhook: `queue` names a queue and renders as `on queue <name>`, and nothing feeds a named queue from outside, so a webhook delivered into a queue name would still need a receiver and would lose the source identity the dedupe key needs.

### Routing a make-a-workflow request through the author mode's existing vocabulary: none of the four `author-workflow` keywords contains workflow, event, trigger or status, so the request would fall to the defer outcome rather than to author. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Routing a make-a-workflow request through the author mode's existing vocabulary: none of the four `author-workflow` keywords contains workflow, event, trigger or status, so the request would fall to the defer outcome rather than to author.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Routing a make-a-workflow request through the author mode's existing vocabulary: none of the four `author-workflow` keywords contains workflow, event, trigger or status, so the request would fall to the defer outcome rather than to author.

### Searching the runtime for a `webhook` trigger kind: the string appears only as a test source label for `enqueue` and as the WhatsApp transport, never as a trigger kind. Confirmed by the parser's closed list and the refusal test. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Searching the runtime for a `webhook` trigger kind: the string appears only as a test source label for `enqueue` and as the WhatsApp transport, never as a trigger kind. Confirmed by the parser's closed list and the refusal test.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching the runtime for a `webhook` trigger kind: the string appears only as a test source label for `enqueue` and as the WhatsApp transport, never as a trigger kind. Confirmed by the parser's closed list and the refusal test.

### Shipping a workflow template as a widened BOT.md: the template's twenty fields are all single-bot and the parser refuses unknown keys, so a workflow template cannot be a BOT.md with extra fields. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Shipping a workflow template as a widened BOT.md: the template's twenty fields are all single-bot and the parser refuses unknown keys, so a workflow template cannot be a BOT.md with extra fields.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Shipping a workflow template as a widened BOT.md: the template's twenty fields are all single-bot and the parser refuses unknown keys, so a workflow template cannot be a BOT.md with extra fields.

### Treating the `queue` trigger kind as an external-event intake: `queue` names a queue (`{kind: 'queue', name}`) and renders as `on queue <name>` in a routine, but nothing in the runtime feeds a named queue from outside; the request queue is fed by `enqueue`, `answer` and the post-commit leg only. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating the `queue` trigger kind as an external-event intake: `queue` names a queue (`{kind: 'queue', name}`) and renders as `on queue <name>` in a routine, but nothing in the runtime feeds a named queue from outside; the request queue is fed by `enqueue`, `answer` and the post-commit leg only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the `queue` trigger kind as an external-event intake: `queue` names a queue (`{kind: 'queue', name}`) and renders as `on queue <name>` in a routine, but nothing in the runtime feeds a named queue from outside; the request queue is fed by `enqueue`, `answer` and the post-commit leg only.

### Treating the marker as a cache with a time-to-live: the marker is the only durable dedupe record once a request reaches done, so expiring it would let a re-delivered event run a second time. A retention bound has to be a count or an age that is longer than any provider's replay window, not a short TTL. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Treating the marker as a cache with a time-to-live: the marker is the only durable dedupe record once a request reaches done, so expiring it would let a re-delivered event run a second time. A retention bound has to be a count or an age that is longer than any provider's replay window, not a short TTL.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the marker as a cache with a time-to-live: the marker is the only durable dedupe record once a request reaches done, so expiring it would let a re-delivered event run a second time. A retention bound has to be a count or an age that is longer than any provider's replay window, not a short TTL.

### Treating the template as the workflow template: it has no multi-bot or event-source field, so a workflow template has to be a second asset rather than a widened first one. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating the template as the workflow template: it has no multi-bot or event-source field, so a workflow template has to be a second asset rather than a widened first one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the template as the workflow template: it has no multi-bot or event-source field, so a workflow template has to be a second asset rather than a widened first one.

### Validating cron syntax at definition-read time: the definition reader deliberately only trims, and the translator is the single cron reader, so a second validator would be a second source of truth about what fires. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Validating cron syntax at definition-read time: the definition reader deliberately only trims, and the translator is the single cron reader, so a second validator would be a second source of truth about what fires.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Validating cron syntax at definition-read time: the definition reader deliberately only trims, and the translator is the single cron reader, so a second validator would be a second source of truth about what fires.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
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

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT

### Bounded Context Snapshot

- Source pointers: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, `.skilled/skills/system-skilled-bots/assets/bot-template.txt`, `.skilled/skills/system-skilled-bots/mode-registry.json`, `.skilled/commands/bots/author.md`, `.skilled/commands/doctor/bots.md`, `specs/system-skilled-bots/context/OpenBot-main`.
- Reuse candidates: the existing request queue and drain, the trigger kinds already in the runtime, the BOT.md template, the hub mode registry.
- Integration points: trigger intake, queue admission, workflow authoring command, hub routing, doctor checks.
- Constraints and risks: read-only on the product; the child-write bar forbids bot-to-bot dispatch; frozen decisions D1 to D6 stay closed.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 15
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue`
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/inbox.jsonl`
- Question conflict owner: reducer registry
- Canonical pause sentinel: `research/.deep-research-pause`
- Current generation: 1
- Started: 2026-11-29T17:22:00.000Z
