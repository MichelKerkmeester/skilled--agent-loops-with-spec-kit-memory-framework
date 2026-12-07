# Iteration 10: Polling as a fallback beside the webhook

## Focus

Polling as a fallback beside the webhook: which provider APIs a poller would call, what state it must keep between polls, and whether the existing cron trigger plus a precheck already covers the case without a new mechanism.

The FRONTIER block printed nothing for this focus, so this iteration proposes no follow-up nodes.

## Actions Taken

1. Read the child-refusal verb list and its design comment in `bots.cjs`.
2. Read the two environment markers a scheduled fire carries.
3. Read the cron trigger's validation in `definition.ts`.
4. Read the routine floor and the trigger renderer in `routine.ts`.
5. Read the installer's schedule gate and its cron translation call.
6. Read the cron translator's module contract.
7. Read the precheck environment note in `dispatch.ts` and the two precheck skip reasons in `runner.ts`.
8. Searched the web for ClickUp's rate limits and polling guidance.

## Findings

1. Ten verbs are refused outright for a bot child — `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` — and the comment above the list states the rule that governs it: every verb whose every form writes is refused, a verb with a read form gets its own check, and a new verb joins the list unless it is a pure read. [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/bin/bots.cjs:209]

2. A scheduled fire carries two environment markers: `SKILLED_BOTS_SCHEDULED_FIRE=1`, which only the installed job file may set, and `SKILLED_BOTS_OPERATOR`, the operator pinned into the job at install time. [SOURCE: .skilled/bin/bots.cjs:195] [SOURCE: .skilled/bin/bots.cjs:203]

3. A cron expression is only checked for being a non-empty string and trimmed when the definition is read; its syntax is not validated until install time, where `translateCron` can refuse it as `schedule-untranslatable`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:177] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:625]

4. The routine floor is 900 seconds, and `checkRoutineFloor` refuses any expression whose period falls under it with the detail `"<expression>" is under the 900-second floor`, so a polling loop cannot run more often than every fifteen minutes. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:247]

5. Only the first start of a routine is the trigger: `renderTrigger` returns `starts[0]`, and the comment says the installer, slot accounting and status all read that one value, so a bot that lists several starts still has exactly one trigger. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162]

6. Only a cron trigger can be scheduled: the installer refuses any other kind with `trigger-not-cron` and the detail `<botId> has a <kind> trigger; nothing to schedule`, so a queue or git-hook bot has no job file to install. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:617]

7. A precheck runs in the reduced environment every executor kind admits, described as "what a precheck command may see, so a precheck never gets more than a child would", and its two skip reasons are `precheck-failed` and `precheck-silent`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:219] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:161]

8. The cron translator is the only cron reader in the hub — the checker, the installer and the slot lister all read its output — and its contract is that every cron string either becomes launchd dictionaries that fire exactly as cron would or is refused with a named invariant id. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:1]

9. ClickUp rate-limits per OAuth or personal token and answers HTTP 429 when the cap is exceeded, and polling too frequently is the fastest way to reach that cap, so a poller must widen intervals for low-priority data and consolidate queries where the endpoint supports filtering or pagination. [SOURCE: https://developer.clickup.com/docs/rate-limits] [SOURCE: https://consultevo.com/clickup-api-rate-limits-guide/]

## Ruled Out

- A sub-fifteen-minute poller: the floor is a constant in the routine module and the installer checks it on every install, so a workflow that polled every minute would have to bypass the installer rather than extend it.
- A bot with two triggers, one webhook and one cron: `renderTrigger` reads only the first start, so a second start is silently inert. A workflow that needs both must be two bots or one cron bot whose precheck also covers the webhook case.
- Validating cron syntax at definition-read time: the definition reader deliberately only trims, and the translator is the single cron reader, so a second validator would be a second source of truth about what fires.

## Dead Ends

- Looking for a poll cursor or watermark field in the runtime: there is none. The only state a cron bot keeps between fires is whatever its own precheck and its own files hold, which means a poller's watermark is the bot's problem, not the runtime's.
- Looking for a way to make a queue trigger scheduled: `trigger-not-cron` closes it, and the queue trigger's own intake is the enqueue verb, which a child may not run.

## Edge Cases

- Ambiguous input: "polling" could mean a provider-side poll loop inside the runtime or a cron bot that polls on its own. Selected interpretation: the second, because the first would need a new long-lived process and the runtime has none. Deferred: whether a future `workflow` verb should own a poll cursor.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/bin/bots.cjs:195
- .skilled/bin/bots.cjs:203
- .skilled/bin/bots.cjs:209
- .skilled/bin/bots.cjs:211
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:177
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:617
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:625
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:45
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:247
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:219
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:161
- .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:1
- https://developer.clickup.com/docs/rate-limits
- https://consultevo.com/clickup-api-rate-limits-guide/

## Assessment

- New information ratio: 0.94
- Questions addressed: Whether the existing cron trigger plus a precheck already covers polling without a new mechanism; what a poller must keep between polls.
- Questions answered: Whether the existing cron trigger plus a precheck already covers polling without a new mechanism.

## Reflection

- What worked and why: reading the child-refusal list before the trigger code found the single most load-bearing constant for the whole research topic, because it is the enforcement point every new verb must pass through. Reading `renderTrigger` found the multi-trigger gap that no doc mentions.
- What did not work and why: the web search returned mostly third-party rate-limit commentary rather than the provider's own polling guidance, so the strongest web claim rests on the official rate-limits page and the polling advice is a secondary source. That is a source-diversity weakness worth naming rather than smoothing over.
- What I would do differently: read the routine module's floor and renderer in one pass, since they are the two places a trigger's shape is decided.

## Recommended Next Focus

The GitHub and Linear webhook models against ClickUp's: which event types each delivers, how each signs a payload, what each uses as a dedupe key, and which of the three a first workflow trigger kind should follow.
