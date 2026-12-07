# Iteration 2: Template and recipe galleries, and what a first skilled bots gallery holds

## Focus

Frontier node F-1-004 (depth 1). What workflow templates and recipe galleries n8n, Zapier and GitHub Actions ship, how they are discovered, parameterised and versioned, and what a skilled bots recipe gallery would hold for its first release. The node has no child slots left, so this iteration proposes no frontier children. The two open checks from iteration 1 (seen-marker pruning, which side runs `precheck`) are closed here because both shape the code review recipe.

## Actions Taken

1. Fetched the GitHub Actions docs on workflow templates, reusable workflows and trigger events.
2. Fetched the n8n docs on templates and on export and import.
3. Fetched the Zapier docs on Zap templates and on sharing a Zap as a template.
4. Read the `/bots:author` router, its auto workflow and its presentation contract.
5. Read the runner's fixed step order and its precheck, and searched the queue modules for any removal of a seen marker.

## Findings

1. GitHub Actions workflow templates live in a `workflow-templates` directory. Each template is a workflow file plus a metadata file of the same name ending `.properties.json` that holds the name, description, `iconName`, `categories` and `filePatterns`. `filePatterns` offers the template only when the user's repository root holds a matching file, and `$default-branch` is the one placeholder, replaced when the workflow is created. A template is copied at creation, so it carries no link back to its source. [SOURCE: https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates]
2. GitHub Actions' second reuse form is a reference, not a copy. A reusable workflow declares `on: workflow_call` with typed `inputs` and named `secrets`, and a caller names it as `{owner}/{repo}/path@{ref}` where the ref is a SHA, a tag or a branch, with the commit SHA called the safest for stability and security. A secret the caller does not pass resolves to an empty string unless it is marked `required: true`. [SOURCE: https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows]
3. n8n serves templates from a library that is browsed and searched by category and collection, and a self-hosted instance can point `N8N_TEMPLATES_HOST` at its own library that answers `/templates/search`, `/templates/collections`, `/templates/categories` and `/templates/workflows/{id}`. A template is display metadata wrapped around an importable workflow JSON. n8n warns that exported workflow JSON carries credential names and ids and that HTTP nodes may carry auth headers, so they must be stripped before sharing. [SOURCE: https://docs.n8n.io/workflows/templates/] [SOURCE: https://docs.n8n.io/workflows/export-import/]
4. A Zap template pre-selects the apps, the trigger and the core field mapping and never an account: the template editor cannot connect one and works from sample data. User-specific choices such as folders and projects are left blank, required fields must be filled before the Zap can be turned on, and a shared template has three visibilities (public, anyone with the link, only the team). [SOURCE: https://docs.zapier.com/platform/publish/zap-templates] [SOURCE: https://help.zapier.com/hc/en-us/articles/8496292155405-Share-a-template-of-your-Zap]
5. The three products agree on four rules a skilled bots gallery can copy. A recipe is structure plus defaults and never a credential. A short list of required parameters gates activation. Discovery is by fit to the repository (GitHub's `filePatterns`) or by category search. Versioning is either copy at creation (GitHub templates, n8n, Zapier) or a pinned reference (GitHub reusable workflows). Copy at creation fits BOT.md, because an unattended run only runs a definition whose hash an operator approved, so a recipe that changed under a bot would have to be re-approved anyway. [INFERENCE: based on findings 1 to 4 and .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:7]
6. Skilled bots has one template and no gallery. `/bots:author` copies `bot-template.txt`, replaces only the `<your-bot-id>` placeholder, takes three inputs (`bot_id`, `repo`, `edits`) and asks only for a missing required one. It grants no Bash, so it cannot run the checker and hands that to `/doctor:bots`. There is no recipe choice and no per-recipe parameter prompt. [SOURCE: .skilled/commands/bots/author.md:19] [SOURCE: .skilled/commands/bots/author.md:21] [SOURCE: .skilled/commands/bots/assets/bots-author-auto.yaml:38] [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:15]
7. A recipe's origin cannot be a new frontmatter key without a parser change, because the parser refuses unknown keys and the one `version` key it accepts is validated as `X.Y.Z.W` and then dropped as a fact about the file. A YAML comment line such as `# recipe: clickup-code-review 1.0.0.0` records origin with no parser change, since the shipped template already carries comment lines the parser ignores. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:128] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:310] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:2] [INFERENCE: comment lines parse today, so an origin comment needs no code]
8. A polling recipe for the worked case can ship before any webhook code. The runner runs `precheck` itself, before posture, the secret check and dispatch, as `/bin/sh -c` in the checkout with a 60 second limit, and a non-zero exit or `[SILENT]` output skips the run. A cron start may fire at most every 15 minutes. So "cron every 15 minutes plus a precheck that asks ClickUp for tasks in the code review status and prints `[SILENT]` when there are none" is expressible today. Unverified: the precheck runs before the secret check, so whether the vault secret for the ClickUp token reaches the precheck environment was not confirmed. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:610] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1317] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:8] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:39]
9. Seen markers are written at one place and no code in the queue, drain or state-root modules removes one. A replayed ClickUp or GitHub body therefore stays a duplicate for as long as the state root lives, which closes the replay gap left by providers that sign no timestamp, at the cost of a seen folder that only grows. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150] [INFERENCE: a search for the seen folder across request-queue.ts, request-drain.ts and state-root.ts found one write and no delete]
10. A first-release gallery fits in the hub's `assets/` folder as one folder per recipe holding the BOT.md files and a small metadata file modelled on `.properties.json`: name, one-line description, categories, what it needs (trigger kind, secrets, apps, write-capable executor) and the parameters to ask for. Six recipes cover the trigger kinds that exist plus the worked case: nightly report (cron, already sketched in the template comment), commit reviewer (git-hook), queue worker fed by CI (queue), ClickUp code review by polling (cron plus precheck), ClickUp code review by webhook (once an event intake lands) and a two-bot review-then-fix chain sequenced by the runtime. [INFERENCE: based on findings 1, 5 and 8 and .skilled/skills/system-skilled-bots/assets/bot-template.txt:4]

## Questions Answered

- What workflow templates and recipe galleries do n8n, Zapier and GitHub Actions ship, how are they discovered, parameterised and versioned, and what would a skilled bots recipe gallery hold for its first release?

## Questions Remaining

- Whether a vault secret reaches the precheck environment.
- How a two-bot chain can be sequenced by the runtime without a bot touching the queue (frontier node F-1-006).

## Ruled Out

- A pinned-reference recipe model (a BOT.md that points at a recipe ref): an unattended run only runs an approved definition hash, so a reference that moves would break approval, and the parser has no include mechanism.
- A hosted recipe library with a search API, as n8n's `N8N_TEMPLATES_HOST`: a file-defined product with six recipes needs a folder listing, not a service.

## Dead Ends

- None.

## Edge Cases

- Ambiguous input: "versioned" was read as how a user's copy relates to a later template revision, not as the product's release numbering.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: the precheck secret question stays open; it is recorded as unverified in finding 8.

## Sources Consulted

- https://docs.github.com/en/actions/how-tos/reuse-automations/create-workflow-templates
- https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows
- https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows
- https://docs.n8n.io/workflows/templates/
- https://docs.n8n.io/workflows/export-import/
- https://docs.zapier.com/platform/publish/zap-templates
- https://help.zapier.com/hc/en-us/articles/8496292155405-Share-a-template-of-your-Zap
- .skilled/commands/bots/author.md:19
- .skilled/commands/bots/assets/bots-author-auto.yaml:38
- .skilled/commands/bots/assets/bots-author-presentation.txt:15
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:6
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:128
- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:150
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:8

## Assessment

- New information ratio: 0.95
- Questions addressed: the F-1-004 frontier question, plus the two open checks from iteration 1
- Questions answered: the F-1-004 frontier question

## Reflection

- What worked and why: reading each product's template metadata format first made the comparison concrete, because all three reduce to "structure, defaults, required parameters, no credentials".
- What did not work and why: the GitHub trigger events page added little for galleries; it belongs to the composition question.
- What I would do differently: read the runner's step order before the web pages, since the polling recipe came from there and not from any product.

## Recommended Next Focus

Work frontier node F-1-006: how Temporal, GitHub Actions and agent schedulers compose steps or agents, and how skilled bots can chain bots while the runtime or the user does the sequencing. Then spend the remaining iterations on the areas no frontier node of this lineage names: the create-workflow command, hub and advisor routing, and the `/doctor:bots` checks.
