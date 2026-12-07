# Iteration 8: Workflow templates and a recipe gallery

## Focus

Workflow templates and a recipe gallery: what a shipped workflow template should contain, how a repo user finds one, and what the hub's existing feature-catalog convention already provides as the gallery's shape.

The frontier is exhausted at its node cap, so this iteration opens the fourth research area the topic names but no frontier node covered. The worked case is a code review loop that starts when a ClickUp task moves to a code review status.

## Actions Taken

1. Listed the feature-catalog's folders and files to count the gallery's existing shape.
2. Read the catalog index's frontmatter, its section list and one entry's structure.
3. Read the `commit-triggered-requests` reference end to end as the closest existing recipe.
4. Re-read the BOT.md template as the only shipped template.
5. Re-read the n8n template-library documentation as the comparable gallery model.

## Findings

1. The hub already ships a feature catalog of 33 markdown files across 17 folders, each per-feature reference carrying frontmatter with `title`, `description`, `trigger_phrases` and `version`, so a recipe gallery has an existing artifact type to extend rather than invent. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:3] [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:4]

2. The catalog index is a 568-line document with 18 numbered sections from Foundations through Skills, and each entry carries a Description, a Current Reality and a Source Files pointer, so a workflow section would be section 19 rather than a new index. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:20]

3. The per-feature reference's `trigger_phrases` are its retrieval keys, so a recipe entry is findable by phrase without a new search surface. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:4]

4. The `commit-triggered-requests` reference is the closest existing recipe to the worked case: one page documents the opt-in condition, the exact CLI call, the source label, the event id and the duplicate rule. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:22]

5. The catalog's `last_updated` and `version` fields are its freshness contract, so a recipe added to it must bump both or the catalog's own version authority is broken. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:10]

6. The catalog's description enumerates the capability groups it covers and does not mention workflows, events or triggers, so a workflow recipe would need the description widened as well as a section added. [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:3]

7. The BOT.md template is the only shipped template today and it is a single-bot definition with no companion workflow template, so a workflow template is a second asset rather than a variant of the first. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:1]

8. n8n's template library is browsable, searchable and categorised, and a self-hosted install can repoint it at its own host through `N8N_TEMPLATES_HOST`, which is the comparable for a gallery that is queried rather than read top to bottom. [SOURCE: https://docs.n8n.io/workflows/templates/]

## Ruled Out

- Building a separate gallery artifact: the feature catalog already carries the frontmatter, the section numbering, the per-feature reference shape and the freshness fields, so a second gallery would duplicate all four and drift from the first.
- Making the gallery a generated index over `bots/` folders: the catalog documents shipped capabilities, not a repository's own bots, and mixing the two would make the catalog's version authority meaningless.
- Shipping a workflow template as a widened BOT.md: the template's twenty fields are all single-bot and the parser refuses unknown keys, so a workflow template cannot be a BOT.md with extra fields.

## Dead Ends

- Looking for an existing workflow or recipe folder under the hub: the feature-catalog's 17 folders cover activity, apps, conversations, definition, foundations, hub-routing, memory, operator-loop, requests, routines, runs, scheduling, skills, status, terminal-screen, vault and working-place. None is a workflow or recipe folder.
- Looking for a template registry or manifest: the only template asset is `bot-template.txt`, and no manifest lists templates.

## Edge Cases

- Ambiguous input: "recipe gallery" could mean a documentation index or a machine-readable catalogue. Selected interpretation: the documentation index, because the hub's existing convention is documentation and the topic asks for a gallery a repo user browses. Deferred: whether a machine-readable manifest is also needed for a create-workflow command to offer choices.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:3
- .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:10
- .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:20
- .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:4
- .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:22
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:1
- https://docs.n8n.io/workflows/templates/

## Assessment

- New information ratio: 1.0
- Questions addressed: What a shipped workflow template should contain, how a repo user finds one, and what the feature-catalog convention already provides as the gallery's shape.
- Questions answered: What a shipped workflow template should contain, how a repo user finds one, and what the feature-catalog convention already provides as the gallery's shape.

## Reflection

- What worked and why: counting the catalog's files and sections before reading any entry made the gallery's shape a measurement rather than an impression, and reading the closest existing recipe showed the exact page structure a workflow recipe would copy.
- What did not work and why: reading the catalog index's first 70 lines cost a call for structure that a section grep then gave in one line. The lesson is to grep headings before reading prose.
- What I would do differently: read the `commit-triggered-requests` reference first, since it is the one page that already documents a trigger end to end and therefore defines the recipe template.

## Recommended Next Focus

Multi-bot composition under the child-write bar: what a workflow that names several bots may and may not do, read against the runtime's own refusal to let a bot enqueue itself and the `SKILLED_BOT_RUN_ID` run marker that makes that refusal work.
