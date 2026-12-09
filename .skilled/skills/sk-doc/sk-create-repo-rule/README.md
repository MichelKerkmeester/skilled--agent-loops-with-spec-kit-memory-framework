---
title: "create-repo-rule"
description: "Authors, revises and retires reply rules and rebuilds their cards, refusing most requests on four decision tests before anything gets written."
trigger_phrases:
  - "create repo rule"
  - "repo rule mode"
  - "what does create-repo-rule do"
  - "add a project rule"
  - "how do repo rules work"
  - "why was my rule refused"
importance_tier: normal
contextType: general
version: 1.1.7.0
---

# create-repo-rule

> Turn "our replies keep doing this" into a reply rule every session carries, or a clear reason it belongs somewhere else.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What you get |
|---|---|
| **Use it for** | Writing, changing or retiring a reply rule in the target repository's rules directory |
| **Invoke with** | `/create:repo-rule` or a plain description of the reply failure that keeps happening |
| **Works on** | A repeated reply failure, an out-of-date rule, a rule nothing still needs or a stale card |
| **Produces** | A rule file with its rebuilt card, or a refusal naming the failed test and where the content belongs |

### What It Does

create-repo-rule turns a recurring reply failure into a rule file in the target repository's rules directory. That directory is `.skilled/repo-rules/` where a `.skilled` source root exists, and `repo-rules/` otherwise. The skill rebuilds the generated card that the session-prime hook injects into every session brief under `## Reply Rules`, and names the rule in the fallback list of `AGENTS.md` Gate 6. Four decision tests run before anything is written, and most requests end in a refusal that names the failed test and the destination. A rule that governs a specific action is refused here and sent to the references of the skill that owns that action. The entry point is `/create:repo-rule`.

### Why This Skill Exists

Some reply failures repeat. A reply opens with filler before the answer. A turn ends without saying what is left for the operator. A guess is reported as a fact.

Catching each one in review costs the same amount every time. A written constraint that every session carries costs once, and it can be removed when the failure stops. Rule sets rot in the other direction too. They only grow. Every plausible suggestion becomes a file. The set grows until nobody reads any of it, and a set that looks thorough has already failed. This skill holds that line, which is why it refuses most of what it is asked for.

### What A Repo Rule Is

A repo rule here is a reply rule: it constrains how a reply reads, what a turn hands back and how it reports what it does not know. It reaches every session as a card. If the request teaches a capability, it is a skill. If it constrains a specific action, it belongs in the skill that owns that action.

A rule ranks below `AGENTS.md` and below a live instruction from the operator. Where they appear to disagree, `AGENTS.md` wins and the rule is wrong. A rule also carries a version, because it changes. Removing one is a normal outcome, and this skill owns removal as much as it owns writing.

---

## 2. QUICK START

**Step 1: Describe the failure, not the file you want.** Run `/create:repo-rule` with the failure in plain words. "A reply keeps opening with filler before the answer" is the input the tests answer. The vocabulary of the rule set is not required.

**Step 2: Read the test that refuses most requests.**

```bash
sed -n '/^## 2\. THE REPLY SCOPE TEST/,/^3\. Does it govern/p' .skilled/skills/sk-doc/sk-create-repo-rule/references/decision-tests.md
```

The output prints `## 2. THE REPLY SCOPE TEST`, the blockquote that a reply rule rides in every session brief, then the ordered questions. The first two refuse, and the third starts the line that admits a reply rule.

**Step 3: Verify the rule set after any write.**

```bash
node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs
```

Seven `PASS` lines print and the final line reads `[repo-rules-check] RESULT: PASSED (7/7 checks)`, with exit 0. A failed check prints `FAIL` on its line and the run exits 1.

---

## 3. HOW IT WORKS

The hub routes a repo-rule request here, and the operation decides which resources load after the decision tests. `references/decision-tests.md` loads first on every path, including retire, because whether a rule should exist and whether it should still exist are the same four questions.

```text
                                            ┌──────────────────────────────┐
                                            │ A reply failure, a rule      │
                                            │ change or a stale card       │
                                            └───────────────┬──────────────┘
                                                            │
                                                            ▼
  ┌──────────────────────────────┐  Refused ┌──────────────────────────────┐
  │ Name the failed test and     │  ◀─      │ Run the four                 │
  │ the destination              │          │ decision tests               │
  └──────────────────────────────┘          └───────────────┬──────────────┘
                                                            │
                                                            │ Admitted
                                                            ▼
                                            ┌──────────────────────────────┐
                                            │ Write the rule from          │
                                            │ the template                 │
                                            └───────────────┬──────────────┘
                                                            │
                                                            ▼
                                            ┌──────────────────────────────┐
                                            │ Five reader tests            │
                                            └───────────────┬──────────────┘
                                                            │
                                                            ▼
                                            ┌──────────────────────────────┐
                                            │ Rebuild the cards, name it   │
                                            │ in Gate 6                    │
                                            └───────────────┬──────────────┘
                                                            │
                                                            ▼
                                            ┌──────────────────────────────┐
                                            │ check-repo-rules.cjs         │
                                            └──────────────────────────────┘
```

| Request | What loads after the tests |
|---|---|
| Create | `references/rule-anatomy.md` and `assets/repo-rule-template.md` |
| Revise | `references/rule-anatomy.md` and `references/agents-md-integration.md` |
| Retire | `references/agents-md-integration.md` |

Test 1 refuses a hard blocker, which belongs in `AGENTS.md`, and an action rule, which belongs in the references of the skill that owns the action. Test 2 refuses routing questions, which belong to `AGENTS.md` §2 and the skills it routes to. Test 3 asks for a trigger-shaped cluster with no existing home, no earlier design refusal and a Gate 6 anchor. Test 4 asks what fails today without the rule. A refusal names the failed test and the destination, and most requests stop there.

A request that survives all four is written from `assets/repo-rule-template.md`. The template fixes ten elements, among them the six-key frontmatter in one order, the `Fires when` list of actions, one bold sentence under `The rule`, an uppercase numbered body with one `---` divider per section, a closing self-check and a resolving link back to `AGENTS.md`. A rule aims for 160 lines or fewer. Up to 200 is fine without comment, up to 250 is allowed when the rule can say why it needs the room, and over 250 means split it or cut it.

Then `references/creation-standards.md` asks five questions a reader answers by reading. Does each section name the failure it prevents? Is each trigger phrase something a person types when they have the problem? Does the binding sentence hold one obligation? Does each self-check item trace to an obligation in the body? Could a tired reader use the rule as licence to skip work?

Delivery comes after that. `scripts/build-rule-cards.cjs` renders the rule's card into `cards/`, and the session-prime hook injects every card into the session brief under `## Reply Rules`. The rule's name in the Gate 6 fallback list of `AGENTS.md` keeps it reachable in a session whose brief carries no cards.

Revise runs the tests again before it touches the rule. A rule that no longer passes them is retired rather than patched. Every edit rebuilds the cards in the same change, or the brief keeps carrying the old text. To learn whether a revision changed behaviour, `scripts/measure-rule-compliance.py` reads local session transcripts and reports, as aggregates, delivery receipts by channel and compaction window, the reply-rule miss rate and the prohibition rates. A brief that carries the card counts as delivery.

### Key Concept: Order Protects The Half-Finished State

Create writes the file first, then the card, then the Gate 6 name. Retire removes them in the reverse order: the Gate 6 name, then the file, then a card rebuild that deletes the orphaned card.

Both orderings answer one question. What does an interrupted run leave behind? A file no card carries is inert, and the checker names it. A Gate 6 name pointing at nothing reads as working coverage to anyone who looks. Always leave the safer wreck.

---

## 4. INTEGRATION & NAVIGATION

### When To Use This Skill

Reach for it when a reply failure keeps repeating and someone wants it stopped, or when an existing reply rule no longer matches how the work is done. Reach for it when a rule has stopped earning its load, or when a card is stale.

Leave it alone when the request teaches a capability, which belongs to `sk-create-skill`. A rule that governs a specific action belongs in the references of the skill that owns it. A hard blocker belongs in `AGENTS.md`. A question about which skill or command to route to belongs to the hub and its routing rule.

### Related Skills

| Skill | Relationship |
|---|---|
| `sk-create-skill` | Owns capability authoring. A skill teaches how, a rule constrains what you may attempt |
| `sk-create-command` | Owns the `/create:repo-rule` command surface that invokes this mode |
| `sk-create-manual-testing-playbook` | Owns the playbook contract this packet's scenarios follow |
| `system-spec-kit` | Owns spec-folder documentation, where a refusal reason is recorded |

---

## 5. TROUBLESHOOTING

| What you see | Why | Fix |
|---|---|---|
| Your request was refused and you disagree | Most requests are refused by design, usually on test 1 | Read the named test and the destination it gives. That destination is usually a better home than a new file |
| A rule was written but sessions never see it | Its card was never built, or the brief predates the rebuild | Run `scripts/build-rule-cards.cjs`, then rerun the checker. Card sync names a missing card |
| The checker reports a stale or orphaned card | A rule changed or was deleted without a rebuild | Run `scripts/build-rule-cards.cjs`. Never edit a card by hand |
| Gate 6 names a file that does not exist | A retirement deleted the file before removing its name | Remove the name from the Gate 6 fallback list |
| A trigger phrase reaches the wrong rule | Two rules claim the same phrase | The checker's phrase check reports collisions. Keep the phrase in one file |
| `validate_document.py --type reference` calls a rule invalid | A rule has no `OVERVIEW` section by design, and that document type requires one | Use `scripts/check-repo-rules.cjs` for a rule, not the reference document type |
| The draft passes every check and still reads as filler | Structure is checkable and it is not the bar | Run the five reader tests in `references/creation-standards.md` |

---

## 6. FAQ

### Why does it refuse so much?

Because the alternative is a set nobody reads. Every rule raises the cost of loading the set and lowers the odds any single rule gets read. "Best practice" and "might need it later" are the phrases that produce unread files.

### My rule is correct. Why does test 1 still refuse it?

Correctness is not what test 1 measures. It asks where the content belongs. A rule about a specific action, carried in every brief, costs context on every reply and is not open at the moment of the action. The references of the skill that owns the action load exactly then. A hard blocker belongs in `AGENTS.md`, where nothing can drop it.

### Can a rule override `AGENTS.md`?

No. Where they appear to disagree, the rule is wrong. Say so rather than following it.

### What happens if the repository has no `cards/` folder?

The checker passes it, and its sessions reach the rules only through the Gate 6 fallback list. Run `scripts/build-rule-cards.cjs` once to opt in. The cards are a delivery channel rather than the thing the request asked for, and the run reports them that way.

### Is a refusal a dead end?

No. Every refusal except the restraint one names a destination. The restraint refusal routes nowhere on purpose, and its recorded reason is the deliverable, so the same proposal does not return next quarter with nobody remembering why it was declined.

---

## 7. VERIFICATION

| Check | How to run it | What a pass looks like |
|---|---|---|
| Rule set and cards | `node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs` | Seven `PASS` lines, `RESULT: PASSED (7/7 checks)`, exit 0 |
| Playbook package | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package .skilled/skills/sk-doc/sk-create-repo-rule/manual-testing-playbook` | One `PASS` line ending `violations=0 warnings=0`, exit 0 |

The checker compares every committed card with the one its rule renders, resolves every link in a rule body and holds the 250-line ceiling. It exits 1 when a check fails and 2 when it receives an unknown flag or a tree with no rules directory. The playbook validator walks the scenario package and counts what it finds, so the package states no count of its own.

---

## 8. RELATED DOCUMENTS

| Document | Purpose |
|---|---|
| [`SKILL.md`](./SKILL.md) | Runtime instructions and the rule for each operation |
| [`ROUTER.md`](./ROUTER.md) | Machine router: intent model, resource map and loading levels |
| [`references/README.md`](./references/README.md) | The index over the four references, in the order the questions arrive |
| [`references/decision-tests.md`](./references/decision-tests.md) | The four tests deciding whether a rule may exist and where refused content goes |
| [`references/rule-anatomy.md`](./references/rule-anatomy.md) | The ten fixed elements, what varies and the length bands |
| [`references/creation-standards.md`](./references/creation-standards.md) | The five reader tests deciding whether a well-formed rule earns its load |
| [`references/agents-md-integration.md`](./references/agents-md-integration.md) | The card and Gate 6 delivery points, the scope check and the create, revise and retire orderings |
| [`assets/repo-rule-template.md`](./assets/repo-rule-template.md) | The blank a new rule is filled from |
| [`scripts/check-repo-rules.cjs`](./scripts/check-repo-rules.cjs) | The seven-check gate over the rule set and its cards |
| [`scripts/build-rule-cards.cjs`](./scripts/build-rule-cards.cjs) | Renders each rule's card into `cards/`, or reports drift with `--check` |
| [`scripts/measure-rule-compliance.py`](./scripts/measure-rule-compliance.py) | Delivery receipts, miss rates and prohibition rates from local session transcripts, as aggregates |
| [`scripts/rule-experiment.py`](./scripts/rule-experiment.py) | One isolated repository per experiment arm, scored as aggregates |
| [`manual-testing-playbook/manual-testing-playbook.md`](./manual-testing-playbook/manual-testing-playbook.md) | Operator scenarios for decision, authoring, lifecycle and experiments |

<!-- readme-check
allow-count four decision tests | the four decision tests are questions `references/decision-tests.md` defines, not test files in a folder
-->
