# Iteration 2: Create-workflow command or extend /bots:author (F-1-003)

## Focus

Frontier node F-1-003 (depth 1, scope .skilled/commands/bots/author.md, .skilled/skills/system-skilled-bots/assets/bot-template.txt, .skilled/bin/bots.cjs): Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue?

The worked case is a code review loop that starts when a ClickUp task moves to a code review status. This iteration measures the authoring surface as it stands, so the recommendation can say whether a new command is needed or the existing one can carry the flow.

## Actions Taken

1. Read the `/bots:author` router end to end for its inputs, its asset table and its mode routing.
2. Read the `bots-author` mode contract for its workflow steps and its explicit non-goals.
3. Read the shipped `bot-template.txt` field by field.
4. Read the author presentation contract for the auto-resolution table and the single checkpoint.
5. Read the author workflow YAML to see how much structure a new flow would have to add.
6. Read the n8n templates documentation as the comparable authoring-and-gallery model.

## Findings

1. `/bots:author` is a thin router with one required input (`bot_id`) and two optional ones (`repo`, `edits`); it writes one `bots/<id>/BOT.md` from the shipped template and hands the check to `/doctor:bots`. [SOURCE: .skilled/commands/bots/author.md:9] [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:13]

2. The author mode grants no Bash, so it cannot run the definition checker itself; `/doctor:bots` runs it read-only over the whole `bots/` folder once the file is written. [SOURCE: .skilled/commands/bots/author.md:21] [SOURCE: .skilled/skills/system-skilled-bots/bots-author/SKILL.md:11]

3. The template's trigger line is a single `{kind: manual}` with a comment listing the four kinds, and the routine block is commented out, so authoring an event-driven loop today means hand-editing YAML front matter rather than answering a prompt. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:5]

4. The template's twenty fields are all single-bot: there is no field for an external event source, no event filter, no webhook secret binding and no notion of a workflow that spans more than one bot. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:1]

5. The confirm workflow stops exactly once, after the BOT.md draft is written and before the handoff, which is the natural place to add a second checkpoint for a workflow draft. [SOURCE: .skilled/commands/bots/assets/bots-author-presentation.txt:44]

6. The author workflow YAML is a single action step that delegates to the mode contract, so a create-workflow flow would add a step and a template rather than restructure the router. [SOURCE: .skilled/commands/bots/assets/bots-author-auto.yaml:6]

7. The author mode's own "When NOT to Use" excludes running, scheduling and reading a bot and states that routing belongs to the parent hub, so a make-a-workflow intent has to be registered in the hub rather than bolted onto this packet. [SOURCE: .skilled/skills/system-skilled-bots/bots-author/SKILL.md:19]

8. n8n's authoring model offers a choice between an empty workflow and a template, and its template library is a browsable, searchable, categorised catalogue that a self-hosted install can repoint at its own host through `N8N_TEMPLATES_HOST`. [SOURCE: https://docs.n8n.io/workflows/templates/]

## Ruled Out

- Extending `/bots:author` in place with workflow fields: the router's contract is "write or edit one bots/<id>/BOT.md", and the mode contract's non-goals already exclude everything that is not one definition file. Adding a multi-file workflow to it would break the one-file promise the presentation contract's success display makes.
- Treating the template as the workflow template: it has no multi-bot or event-source field, so a workflow template has to be a second asset rather than a widened first one.

## Dead Ends

- Looking for an existing workflow asset anywhere under `.skilled/commands/bots/assets/`: the folder holds only the author, run, schedule and status presentation and workflow pairs, all single-bot. There is no workflow template to extend.
- Reading the author YAML for step structure to reuse: it is one action step, so there is no step vocabulary to copy. A create-workflow YAML would be written fresh.

## Edge Cases

- Ambiguous input: "extend /bots:author" could mean widening its inputs or adding a sibling command that shares its assets. Selected interpretation: the narrower one, a sibling command that reuses the presentation and template conventions, because the mode contract's non-goals forbid widening. Deferred: whether the sibling should live under `/bots:` or under a new verb.
- Contradictory evidence: none.
- Missing dependencies: none. Every asset the router names exists.
- Partial success: none.

## Sources Consulted

- .skilled/commands/bots/author.md:9
- .skilled/commands/bots/author.md:21
- .skilled/commands/bots/assets/bots-author-presentation.txt:13
- .skilled/commands/bots/assets/bots-author-presentation.txt:44
- .skilled/commands/bots/assets/bots-author-auto.yaml:6
- .skilled/skills/system-skilled-bots/bots-author/SKILL.md:11
- .skilled/skills/system-skilled-bots/bots-author/SKILL.md:19
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:1
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:5
- https://docs.n8n.io/workflows/templates/

## Assessment

- New information ratio: 0.94
- Questions addressed: Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue?
- Questions answered: Should skilled bots gain a create-workflow command or extend /bots:author, and what guided prompts, defaults and templates would let a repo user author a code review loop without hand-written glue?

## Reflection

- What worked and why: reading the mode contract's "When NOT to Use" before the router settled the extend-versus-add question, because the contract states its own boundary in prose. Reading the template field by field made the gap countable rather than impressionistic.
- What did not work and why: opening the author YAML expecting a step vocabulary cost a call for one line. The lesson is to check a file's line count before reading it for structure.
- What I would do differently: fetch the n8n template page before the local assets, since the comparable model tells you what fields a workflow template needs and the local read then becomes a gap check against a known shape.

## Recommended Next Focus

Frontier node F-1-005: how the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what `/doctor:bots` should check for an authored workflow. The finding that routing belongs to the parent hub, and that the author mode cannot run a checker, makes the hub registry and the doctor command the next two files to read.
