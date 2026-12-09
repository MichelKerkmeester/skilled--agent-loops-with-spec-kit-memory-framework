---
name: sk-create-repo-rule
description: Author, revise or retire a reply rule under repo-rules/ and keep its card in sync, with the decision tests that refuse most requests.
allowed-tools: [Read, Write, Edit, Bash, Grep, Glob]
version: 2.0.0.0
---

# create-repo-rule

`create-repo-rule` is the reply-rule authoring workflow packet of the `sk-doc` family. It
turns a user's request — a behaviour they want, or a failure they keep hitting — into a
reply rule in the target repository's rules directory (`.skilled/repo-rules/` where a
`.skilled` source root exists, `repo-rules/` otherwise), and rebuilds the generated card
that carries it into every session brief. The SessionStart hook injects cards only from
`.skilled/repo-rules/cards/`, so a repository that keeps its rules at the root gets no
injected cards and relies on the Gate 6 fallback read.

A reply rule governs how a substantive reply reads, what a turn hands back, or how it
reports what it does not know. `AGENTS.md` Gate 6 applies every one of them through its
card. **A rule that governs a specific action** (a commit, a debugging loop, a dispatch,
a skill-hub edit) is not a reply rule. It belongs in the references of the skill that owns
that action, added to that skill's `ROUTER.md` load set so it loads with that skill.

**Most requests should not become a rule.** The four decision tests in
`references/decision-tests.md` refuse more than they admit, and running them first is the
cheap order. Authoring a rule that then fails a test is the expensive one.

A repo rule **supplements the harness**. It sits below `AGENTS.md` and below a live
operator instruction, it can be changed when it stops matching the work, and it can be
removed when it stops earning its load. This mode owns all three.

---

## 1. WHEN TO USE

### Activation Triggers

- Someone asks for a repo rule, a reply rule, or a convention about how replies read.
- Someone describes a recurring reply failure and asks how to stop it happening again.
- An existing reply rule needs changing because it no longer matches how the work is done.
- A reply rule needs retiring because nothing it prevents still happens.
- A rule card is stale, missing or orphaned and needs rebuilding.

Keyword triggers: `create repo rule`, `/create:repo-rule`, `repo rule`, `reply rule`, `project rule`, `repo-rules`, `add a rule`, `retire a rule`, `revise a rule`, `rule card`.

### When NOT to Use

- **It teaches how to do something.** A skill is capability, a rule is constraint. Route to the skill-authoring mode.
- **It governs a specific action.** A rule for commits, debugging, dispatch or any other action belongs in the owning skill's references. This is decision test 1 and the most common refusal.
- **It must bind as a hard blocker.** A gate or a law belongs in the always-loaded document, not in a card.
- **It is routing.** Which skill, which command, which agent, which flags. The always-loaded document and the skills it routes to own that.
- **It is one line, not a cluster.** A single row is a section inside an existing rule.
- **A sibling mode already produces it.** README, changelog, command, catalog, playbook and diagram all have owners.

---

## 2. SMART ROUTING

`sk-doc` routes repo-rule authoring here: the request names a repo rule, a reply rule, a rule card or `/create:repo-rule`.
The hub's mode signal selects this packet.
Three operations route here: create, revise and retire. Each ends by rebuilding the cards.
The operation decides which resources load, and the decision tests decide whether anything should be authored at all.

`references/decision-tests.md` loads first on every path, including retire, because whether a rule should exist and whether it should still exist are the same four questions.
`references/README.md` routes the rest.

Read [`ROUTER.md`](./ROUTER.md) before selecting skill-local resources; open only the matched files.

---

## 3. HOW IT WORKS

### Create

1. **Run the four decision tests.** Reply scope, hard-blocker boundary, four-part refusal, restraint.
2. **On refusal**, name the test that failed and where the content goes instead. The tests' section 6 maps every refusal to a destination, the owning skill's references for an action rule. Stop here. This is the common outcome.
3. **Fill `assets/repo-rule-template.md`.** Ten fixed elements, open numbered body, aim under 160 lines.
4. **Run `references/creation-standards.md` against the draft.** Structure is checkable and is not the bar; a rule can pass every assertion and be worth nobody's context.
5. **Rebuild the cards**: `node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/build-rule-cards.cjs`. A rule reaches sessions only through its card, so a rule without one is inert.
6. **Name it in Gate 6's fallback list** in `AGENTS.md`, the files a session loads when its brief carries no cards, and point at it from any `AGENTS.md` section it expands. That name and those pointers are the only `AGENTS.md` edits this mode makes.
7. **Verify by running the checker**, not by eye: `node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs`.
   It exits non-zero on any failure, and it asserts:
   - trigger-phrase uniqueness and the line ceiling.
   - frontmatter keys and divider parity.
   - that every link in a rule body resolves.
   - that every rule declares its firing conditions.
   - that every committed rule card still matches the card its rule renders.

   A hand check of the same properties is how every one of them drifted before the checker existed. What it cannot judge is whether the rule is worth carrying in every brief at all, which is `references/creation-standards.md` and still needs a reader.

### Revise

Run the decision tests again first — a rule that no longer passes them should be retired,
not patched. Then edit, rebuild the cards in the same change, and bump `version`. An edit to
**Fires when**, **The rule** or the self-check changes what every session receives, so a
stale card is a silent lie the checker catches. Full ordering and the `version` convention:
`references/agents-md-integration.md` §5.

To learn whether a revision changed behaviour, measure instead of guessing:
`python3 .skilled/skills/sk-doc/sk-create-repo-rule/scripts/measure-rule-compliance.py`.
It reads local Claude Code and Codex transcripts and reports, per runtime, delivery
receipts by channel and compaction window, the reply-rule miss rate, and each reply
prohibition split by the rule's git blob version, every rate with its denominator and a
Wilson 95% interval. A brief that carries the rule's card under `## Reply Rules` counts as
delivery, as does an explicit read. It prints aggregates only, never transcript text.

### Retire

Gate 6's fallback name and every pointer first, then the file, then rebuild the cards so the orphaned card
is deleted. This is create inverted, so no intermediate state names a file that is gone. Record why
it went. Do not archive; git holds the history. Full ordering:
`references/agents-md-integration.md` §6.

---

## 4. RULES

### ✅ ALWAYS

1. Run the decision tests before authoring, on every path including retire.
2. Rebuild the cards in the same change as any rule edit, and run the checker after.
3. Quote `title` and `description` in frontmatter; both routinely contain a colon.
4. Keep dividers equal to numbered sections.
5. Make clear, in every numbered section, what goes wrong without it — in the section's substance if not in a dedicated line.
6. Name the failed test and the destination on every refusal.

### ⛔ NEVER

1. Write a reply rule for content that governs a specific action. That belongs in the owning skill's references.
2. Put routing, skill selection, or dispatch mechanics into a rule.
3. Edit `AGENTS.md` beyond adding or removing the rule's name in Gate 6's fallback list or a pointer to it. The always-loaded document carries hard blockers; anything else is an operator decision.
4. Edit a card by hand. Cards are generated from their rules, byte for byte.
5. Add a rule because the set looks thin. Every reply rule rides in every session brief, so each one costs context on every turn.
6. Restate another rule instead of linking to it, though the default is no link at all.
7. Report a refusal as a failure. It is the designed outcome for most requests.

### ⚠️ ESCALATE IF

1. The request needs an `AGENTS.md` change beyond the rule's fallback name and pointers, or a widening of the reply-rule scope in `references/decision-tests.md` §3.
2. Two existing rules disagree, and the new rule would have to pick a side.
3. The proposal fails a test but the operator wants it anyway — that is their call to make explicitly, not one to infer.

---

## 5. SUCCESS CRITERIA

- A generated rule passes the same structural checks the shipped corpus passes.
- A refused request leaves the user knowing which test it failed and where the content belongs.
- A retired rule leaves no orphaned card, no stale name in Gate 6's fallback list and no dangling pointer.
- The rule set does not grow because rules were easy to write.

---

## 6. REFERENCES

Routed by [`references/README.md`](references/README.md). Load
`references/decision-tests.md` first on every path; everything else is conditional.

- [`references/decision-tests.md`](references/decision-tests.md): the four tests deciding whether a rule may exist and where refused content goes.
- [`references/rule-anatomy.md`](references/rule-anatomy.md): the ten fixed elements, what varies and the length bands.
- [`references/creation-standards.md`](references/creation-standards.md): the five reader tests deciding whether a well-formed rule earns its load.
- [`references/agents-md-integration.md`](references/agents-md-integration.md): how a rule reaches sessions through its card and Gate 6, and the create, revise and retire orderings.
- [`assets/repo-rule-template.md`](assets/repo-rule-template.md): the blank a new rule is filled from.
