# Iteration 5: Recipe shapes against the checker, and how a chain step hands off a result

## Focus

Second angle on frontier nodes F-1-004 and F-1-006, both already answered. It checks the recipe and chain designs of iterations 2 and 3 against what the runtime accepts today: what the definition checker reads, what the author mode may touch, how a queued request's prompt reaches a run, and what an agent scheduler product does with event text. The frontier helper printed no block, so this iteration proposes no children. Routing by the hub and the skill advisor and the full `/doctor:bots` design belong to nodes dealt to the other lineage; this iteration records only the checker and registry facts that the recipe and chain designs depend on.

## Actions Taken

1. Read the definition checker's header, its invariant list and its folder scan, and listed its fixtures.
2. Read the hub registry's author mode entry.
3. Read how the runner and the dispatch module carry a queued request's prompt into the dispatched prompt.
4. Fetched the Claude Code scheduled tasks (routines) doc and the CrewAI Flows doc as the agent-scheduler comparison iteration 3 lacked.

## Findings

1. The hand-off channel a chain or an event needs already exists and is bounded. A queued request's `prompt` is appended to the dispatched prompt under the header "--- Request prompt: added by the queued request that started this run ---", it is scanned for secret literals with the body and memory (a hit refuses the run as `body-secret`), and the whole composed prompt may hold at most 32,000 characters. So an event's facts or a prior step's result can reach the next run with no new field, and the cap means a step should hand over a reference (task id, run id, file path, URL) and not content. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:348] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1393]
2. That channel does not mark its content as untrusted. Claude Code's scheduled tasks do: text sent to a task's API trigger arrives wrapped in a `<routine-fire-payload>` block that labels it untrusted data, and the saved prompt must opt in to acting on it, because "anyone holding the bearer token can send `text`". A ClickUp task name or comment is text anyone with task access can write, so event text rendered into a request prompt needs the same wrapper, and the safer default is to render only allow-listed fields (task id, status, URL) and let the bot fetch the rest through its own connector. [SOURCE: https://code.claude.com/docs/en/routines] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345] [INFERENCE: the header names the source of the text but gives the model no trust instruction]
3. Claude Code's scheduled tasks are one saved configuration with several starts: a schedule, an API endpoint fired by HTTP POST with a per-task bearer token shown once, and GitHub events narrowed by filters that must all match. Each event starts an independent session, and events beyond an hourly cap are dropped. The doc describes no task that starts another task; composition is left to outside callers such as a deploy pipeline. [SOURCE: https://code.claude.com/docs/en/routines]
4. BOT.md already has the "several starts" shape and uses only its first entry. A routine's `starts` is a list, but "the first start is the only source of the trigger" and the checker fails a definition on `routine-starts-multiple` and `routine-starts-multiple-cron`. An event start beside a cron start in one routine is exactly the webhook leg plus the polling reconcile leg of iteration 1, so the routine block is the natural home for an event trigger, and it is where the multiple-starts rule would have to be relaxed. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:9]
5. CrewAI Flows compose the same way as Temporal and GitHub Actions: `@start()` methods begin a flow, a `@listen()` method runs when the method it names emits output and receives that output as an argument, and a flow instance holds shared state under a unique id. The flow object passes results between steps; steps do not message each other. A skilled bots chain run with its own id, with the runtime rendering each step's reference into the next request prompt, is the same pattern. [SOURCE: https://docs.crewai.com/en/concepts/flows] [INFERENCE: mapping to a chain run id is this lineage's design, based on iteration 3 finding 6]
6. `/doctor:bots` cannot see a recipe. The checker reads only `<checkout>/bots/<folder>/BOT.md`, imports the runtime's own predicates so "it cannot pass a file the runtime would refuse", and holds 31 hard invariants and no advisory one. A recipe file under the hub's `assets/` is never scanned, and a recipe that still holds a placeholder id would fail the id pattern if it were. A gallery therefore needs its own gate: instantiate each recipe with sample parameters into a scratch checkout and run the checker on it, which fits the existing fixtures layout of one folder per case beside `clean`. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:6] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:164] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:278]
7. Every invariant the checker holds is about one definition or the repository config; the only cross-bot one is `duplicate-id`. Recipes and chains add cross-file facts nothing checks today: a chain step names a bot that exists and is enabled, a chain is acyclic and inside its step cap, an event start names a provider the intake has an adapter for, and a recipe's origin comment names a recipe the tree still ships. The empty advisory list is the place for the soft ones, such as quarantined events waiting or a seen folder past a size. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:75] [INFERENCE: the cross-file checks follow from iteration 3 finding 8 and iteration 4 finding 5]
8. A recipe gallery fits the author mode as registered; an event intake does not. The author mode is a `template-scaffold` backend allowed Read, Write, Edit, Grep and Glob with Bash and Task forbidden, which is enough to copy recipe files and fill parameters. Storing a secret, installing a schedule or registering a webhook needs the `bots.cjs` allowlist the run and schedule modes hold. So authoring a workflow from a recipe ends in a printed list of operator commands, the way `/bots:author` already ends by naming `/doctor:bots`, and never runs them. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:23] [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:36] [SOURCE: .skilled/commands/bots/author.md:21]
9. The code review recipe's parameter list follows from the template's own limits. A bot declares one vault secret, so the bot holds the ClickUp token and the webhook signing secret must belong to the intake, not to the bot. Only three executor kinds can write and the rest need `sandbox: read-only`, so the reviewer recipe defaults to a read-only executor and only the fixer step asks for a write-capable one. The parameters to ask for are: bot id, ClickUp List id, status name, secret name, executor kind and delivery target. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:32] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:17] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:63]

## Questions Answered

- None newly. Both frontier questions were answered in iterations 2 and 3; this pass tested those answers against the checker, the registry and the prompt composer.

## Questions Remaining

- Which ClickUp task field identifies one entry into a status (carried from iteration 4).
- Whether relaxing `routine-starts-multiple` for one event start plus one cron start disturbs the installer and slot accounting, which read only the rendered trigger.

## Ruled Out

- Carrying a prior step's full answer in the request prompt: the 32,000 character composed-prompt cap and the secret scan make a reference the safe hand-off.
- Checking recipes with `/doctor:bots` as it is: it scans only the repository's `bots/` folder.

## Dead Ends

- None.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: the effect of several starts on the installer and slot accounting was not traced.
- Scope note: hub and advisor routing and the full doctor design are dealt to the other lineage (nodes F-1-003 and F-1-005 in the root store), so only the facts findings 6 to 8 need were read.

## Sources Consulted

- https://code.claude.com/docs/en/routines
- https://docs.crewai.com/en/concepts/flows
- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:6
- .skilled/skills/system-skilled-bots/mode-registry.json:23
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:345
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1393
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:155
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:32

## Assessment

- New information ratio: 0.83
- Questions addressed: the F-1-004 and F-1-006 frontier questions, second angle
- Questions answered: none newly

## Reflection

- What worked and why: testing each earlier design against the code that would have to accept it turned two inferences into bounded facts, the prompt cap and the checker's scan path.
- What did not work and why: nothing failed outright; the several-starts question needs the installer read, which did not fit this iteration's budget.
- What I would do differently: read the prompt composer in iteration 3, when the chain hand-off question first came up.

## Recommended Next Focus

The iteration cap is reached. If the run is extended, trace the installer and slot accounting for a routine with one event start and one cron start, and settle the shared ClickUp idempotency key.
