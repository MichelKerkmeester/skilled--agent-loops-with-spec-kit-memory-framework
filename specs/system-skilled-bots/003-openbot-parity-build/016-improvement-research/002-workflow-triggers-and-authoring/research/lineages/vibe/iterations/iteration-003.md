# Iteration 3: Hub routing and doctor checks for workflows (F-1-005)

## Focus

Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots/mode-registry.json, .skilled/skills/system-skilled-bots/SKILL.md, .skilled/commands/doctor/bots.md): How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow?

This iteration reads the routing registry, the hub router's vocabulary and the doctor checker's invariant list, so the recommendation can say exactly which rows and which invariant ids a workflow feature would add.

## Actions Taken

1. Read `mode-registry.json` end to end: the discriminator, the advisor routing contract and all four mode rows.
2. Read the hub `SKILL.md` for the mode table, the routing rule and the signal-anchoring rationale.
3. Read `hub-router.json`'s vocabulary classes for the author mode.
4. Read `/doctor:bots` for its route, its assets and its exit-status mapping.
5. Read `bot-check.cjs`'s hard and advisory invariant lists.

## Findings

1. The hub registry declares exactly four modes — author, run, schedule and status — and its own description states the advisor routes the hub identity while the hub selects one of four workflow packets, so there is no workflow mode to route to today. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:5]

2. Every mode uses `routingClass: metadata`, resolved by hub membership with no advisor map entry, so a fifth mode would need a registry row and no advisor projection change. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:12]

3. The author mode's tool surface forbids Bash and Task and allows only Read, Write, Edit, Grep and Glob, so it can neither run a checker nor dispatch a sub-agent. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28]

4. The hub router scores a request against vocabulary classes and every signal is anchored on the word bot or the term needs-you; a bot request that names no mode defers and asks which mode the reader means. [SOURCE: .skilled/skills/system-skilled-bots/SKILL.md:51]

5. The author vocabulary classes are `author-aliases` and `author-workflow`, whose keywords are bot.md, new bot, bots:author and bot template — none of them names a workflow, an event, a trigger or a status change, so a make-a-workflow request would not score into author. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:55]

6. `/doctor:bots` runs `bot-check.cjs` once over a repository's `bots/` folder, shows every finding with its invariant id, and maps exit 0 to pass, 1 to named failed invariants and 2 to an audit that could not finish. [SOURCE: .skilled/commands/doctor/bots.md:69]

7. The doctor route writes nothing and never edits a `BOT.md`; the author mode owns every edit, so a workflow check has to be read-only too. [SOURCE: .skilled/commands/doctor/bots.md:20] [SOURCE: .skilled/commands/doctor/bots.md:72]

8. The checker's thirty-one hard invariants are all per-definition — id, trigger, body, runtime kind, budget, cron, identity, isolation, delivery, executor, posture, apps, routine and skills — and none can express a workflow-level property such as a trigger naming a bot that exists or a step that would start another bot. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40]

9. The advisory invariant list is empty, so `--strict` currently promotes nothing; a workflow check would have to add advisory ids before `--strict` could mean anything for workflows. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79]

## Ruled Out

- Routing a make-a-workflow request through the author mode's existing vocabulary: none of the four `author-workflow` keywords contains workflow, event, trigger or status, so the request would fall to the defer outcome rather than to author.
- Adding a workflow check as a hard invariant on the existing checker: the checker's unit is one `BOT.md` in one `bots/` folder, and a workflow spans files, so a hard invariant there would have no subject to fail.

## Dead Ends

- Looking for a workflow entry in `mode-registry.json`'s `packetKind` vocabulary: the axis offers workflow, surface and transport, and all four bot modes already use `workflow`, so the word cannot distinguish a workflow packet from a bot packet. A new mode would need a different discriminator, not a new `packetKind`.
- Reading the doctor presentation contract for a workflow section: the route's assets are the check report and result templates for `bot-check.cjs` only.

## Edge Cases

- Ambiguous input: "route a make-a-workflow request" could mean the advisor's lexical scoring or the hub's own defer outcome. Selected interpretation: both, because the registry says every mode is metadata-routed, so the hub's vocabulary is the only place a request can be captured. Deferred: whether the advisor needs a new legacy alias.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/mode-registry.json:5
- .skilled/skills/system-skilled-bots/mode-registry.json:12
- .skilled/skills/system-skilled-bots/mode-registry.json:28
- .skilled/skills/system-skilled-bots/SKILL.md:51
- .skilled/skills/system-skilled-bots/hub-router.json:55
- .skilled/commands/doctor/bots.md:20
- .skilled/commands/doctor/bots.md:69
- .skilled/commands/doctor/bots.md:72
- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:40
- .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79

## Assessment

- New information ratio: 1.0
- Questions addressed: How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow?
- Questions answered: How should the system-skilled-bots hub, its modes and the skill advisor route a make-a-workflow request, and what should /doctor:bots check for an authored workflow?

## Reflection

- What worked and why: reading the registry's own `discriminator` block before the mode rows explained why `packetKind: workflow` cannot name a workflow packet, which is the trap this iteration would otherwise have fallen into. Reading the invariant list as a list of subjects rather than of rules made the gap countable.
- What did not work and why: guessing line numbers from a `sed` window cost a verification pass, because the JSON's blank-line layout differs from the prose files. The lesson is to grep for the exact string before citing a line.
- What I would do differently: read `hub-router.json`'s vocabulary classes before the hub `SKILL.md`, since the classes are the machine truth and the prose only explains them.

## Recommended Next Focus

The three seeded frontier nodes are now worked. The next iteration should open the fourth research area the topic names but no node covers: workflow templates and a recipe gallery, read against the feature-catalog convention the hub already uses, so the ranked table can carry a template opportunity with evidence rather than a guess.
