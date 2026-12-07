# Iteration 14: How the hub, its modes and the skill advisor should route a make-a-workflow request

## Focus

How the hub, its four modes and the skill advisor should route a make-a-workflow request: whether a fifth mode is needed, which keywords the advisor should anchor on, and what the router should refuse.

The FRONTIER block printed nothing for this focus, so this iteration proposes no follow-up nodes.

## Actions Taken

1. Read the mode registry end to end, including all four modes' tool surfaces and bash allowlists.
2. Read the hub router's policy block.
3. Read the router's vocabulary classes and the ordered-keyword contract.
4. Located the exact line anchors for each claim.

## Findings

1. The hub has exactly four modes — author, run, schedule and status — and the registry's own description says the advisor routes the hub identity while the hub selects one of four workflow packets, so a fifth mode is a registry change rather than a new skill. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:5]

2. `routerPolicy.defaultMode` is `null` and the `defer` outcome is defined as "a bot request that names no mode asks which mode the reader means", so a make-a-workflow request that names no mode defers rather than guessing. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:5]

3. The tie-break order is `["status", "author", "schedule", "run"]`, so a workflow request that also matched status vocabulary would route to status before author — the order is a policy choice, not an accident of array order. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:7]

4. `discoveryClasses` holds only `hub-identity`, and its contract says a prompt matching only hub vocabulary scores zero modes and takes the defer outcome instead of fanning out to every mode. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:19] [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:22]

5. `orderedKeywordBlockers` is `["authoring", "building", "creating", "writing"]`, and the contract explains that a prompt holding one of those words keeps ordered keywords out so "start writing the bot" defers instead of reaching run. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:24]

6. The `author-workflow` class holds only four keywords — `bot.md`, `new bot`, `bots:author` and `bot template` — so there is no workflow vocabulary anywhere in the router and "make a workflow" scores zero and defers. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:55]

7. `ambiguityDelta` is 1, so two modes scoring within one point of each other produce an ordered bundle rather than a single route, which is the outcome a workflow request that mentions both authoring and scheduling would take. [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:6]

8. The author mode forbids Bash, so a create-workflow command that needed to run `bots.cjs` could not live in author mode as it stands; it would need either a Bash allowlist on author or a fifth mode with one. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28]

9. The status mode's bash allowlist names four exact command strings rather than a verb family, which is the pattern a workflow mode would copy: an allowlist of whole commands, so a new verb cannot be reached by widening a prefix. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:90]

## Ruled Out

- Adding workflow vocabulary to `author-workflow` without a fifth mode: the author mode forbids Bash, so the route would reach a packet that cannot run the checker or the installer, and the user would be told to author a file the mode cannot validate.
- Adding workflow keywords to `hub-identity`: the discovery-class contract says a hub-identity match scores zero modes and defers, so the request would be answered with a disambiguation question rather than a route.
- Relying on the ordered-keyword mechanism for workflow phrasing: `orderedKeywordBlockers` already contains `creating` and `writing`, so the two most natural phrasings of a make-a-workflow request are exactly the ones that suppress ordered matching.

## Dead Ends

- Looking for an existing workflow keyword in any of the eight scoring classes: there is none, and the absence is the finding. The router's vocabulary is entirely about bots, so a workflow request is currently indistinguishable from a hub-identity request.
- Looking for a mode whose tool surface allows both Write and Bash: none of the four does. Author has Write without Bash; run, schedule and status have Bash without Write. A create-workflow command needs both, which is the strongest argument for a fifth mode.

## Edge Cases

- Ambiguous input: "how the hub should route" could mean changing the router's vocabulary or adding a mode. Selected interpretation: both, because the vocabulary change alone routes to a packet that cannot do the work. Deferred: whether the fifth mode's packet is `bots-workflow` or an extension of `bots-author`.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/mode-registry.json:5
- .skilled/skills/system-skilled-bots/mode-registry.json:28
- .skilled/skills/system-skilled-bots/mode-registry.json:90
- .skilled/skills/system-skilled-bots/hub-router.json:5
- .skilled/skills/system-skilled-bots/hub-router.json:6
- .skilled/skills/system-skilled-bots/hub-router.json:7
- .skilled/skills/system-skilled-bots/hub-router.json:19
- .skilled/skills/system-skilled-bots/hub-router.json:22
- .skilled/skills/system-skilled-bots/hub-router.json:24
- .skilled/skills/system-skilled-bots/hub-router.json:55

## Assessment

- New information ratio: 0.89
- Questions addressed: Whether a fifth mode is needed, which keywords the advisor should anchor on, and what the router should refuse.
- Questions answered: Whether a fifth mode is needed, which keywords the advisor should anchor on, and what the router should refuse.

## Reflection

- What worked and why: reading the router's policy block before its vocabulary showed that the defer outcome is the designed answer to an unmatched request, which reframes the problem from "add keywords" to "add a mode and then keywords". Reading the four tool surfaces side by side found the Write-versus-Bash split that no single mode's entry reveals.
- What did not work and why: the first pass assumed the fix was vocabulary, and only the tool-surface comparison showed that a vocabulary fix would route to a packet that cannot validate its own output. The lesson is to read the destination's permissions before the route's words.
- What I would do differently: read the tool surfaces of all modes first, since they decide which routes are even useful.

## Recommended Next Focus

The ranked opportunity table itself: how to calibrate Value against Cost for each of the seven areas, which plan seeds are phase-shaped, and which opportunities should be dropped because the evidence does not support them.
