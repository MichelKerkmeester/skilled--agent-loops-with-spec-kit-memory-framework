---
title: "Bot skills"
description: "Lets a bot carry named skill bodies into its prompt whole, inside one labelled block each, with two byte caps that refuse by name and a digest pin that refuses a body that changed."
trigger_phrases:
  - "bot skills"
  - "skills key"
  - "bots skill propose"
  - "skill body in the prompt"
version: 1.0.1.0
---

# Bot skills

## 1. OVERVIEW

Lets a bot carry named skill bodies into its prompt whole, inside one labelled block each, with two byte caps that refuse by name and a digest pin that refuses a body that changed.

A bot that repeats a procedure the repository already documents names that skill instead of copying it into its own body. The body arrives as data the bot may follow where it fits, and the label says so, so a skill can never pass for the bot's own instructions. A finished run can also become a draft skill, which is how a procedure that worked once becomes one the next run can name.

---

## 2. HOW IT WORKS

### The skills key

`skills` is a frontmatter key on a bot definition and holds a list of skill names. An absent key reads as an empty list, so a bot written before skills existed keeps its definition. Each name must match the bot id grammar, lowercase letters, digits and hyphens, so a name is always safe as a folder name. A duplicate name refuses with `skills-duplicate` and a name outside the grammar refuses with `skills-name-invalid`, and both reach the operator as the detail of `definition-malformed`.

### The block

Each named body is read from `.skilled/skills/<name>/SKILL.md` under the Skilled tree the run reads. The body reaches the prompt whole inside one `<skill_content name="<name>">` block, in the order the definition lists the names. Every block opens with two label lines. The first calls the skill a procedure the run may follow where it fits and says the block is untrusted data that the protocol lines and the bot body outrank. The second names the skill's folder, because a body uses relative links and a child that starts in the checkout would resolve them against the wrong folder.

The body is escaped so it can neither close its own block nor forge another one, and it is never cut, because a truncated body is half an instruction. The blocks land after the memory block and before the decision marker and the standing body. A resumed run re-sends its parked prompt, so no body is read again and the record carries the parked run's skills.

### The two byte caps

| Bound | Bytes | Refusal |
|---|---|---|
| One body | 16,384 | `skill-too-large` |
| Every body of one list | 20,480 | `skills-over-budget` |

Neither cap truncates. The list cap names the skill that crossed the line, so the operator does not have to count bytes across a list. The checks run in a fixed order, the read, the per-skill cap, the list cap and then the pin, so a refusal names the first rule the body broke. A name with no file refuses `skill-unknown` and a file that cannot be read refuses `skill-unreadable`.

### The pin

A body's digest is the lower-case SHA-256 hex of its bytes. The install record's `skillDigests` wins when the bot has one, because an install is the act that approved the bytes. A bot with no install record pins against the digests its most recent approved run recorded, and only a run no person typed reads that fallback. A run a person types loads the bodies unpinned, because that run is the act that approves them as they now are. A body that differs from its pin refuses `skill-changed`, and a record written before skills existed pins an empty map, so its bodies refuse until the bot is installed again.

### A draft from a finished run

`bots skill propose <run-id> [--name <skill-name>]` turns one finished run into a draft `SKILL.md` and a `proposal.json` under the identity's proposals folder in the state root, and raises one needs-you item to answer with confirm or reject. `--name` defaults to the run's bot id. The draft is fixed text whose four frontmatter keys and five section headings are the skill validator's requirement, and every slot is filled from the run record. A `confirm` on the review item installs the reviewed draft as `.skilled/skills/<name>/SKILL.md`, so the loader reads it, while unreviewed content never lands in the repository. `bots answer` then prints `bots: skill <name> installed at <path>`.

Every check runs before the first write, so a refusal leaves the state root byte for byte unchanged. The draft is refused when it holds a known secret literal or a character a terminal would not show. The review item carries the reserved bot id `skill-proposals` and the kind `skill-proposal`, and its answer is pinned to the revision of the target the proposal read, so a target that changed since refuses `proposal-stale` and leaves the item open. The answer records the decision beside the proposal and queues no run, and a second settle that would write the same bytes writes nothing.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Script | The `skill` verb group: `propose`, its `--name` check and its refusals |
| `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts` | Shared | The name grammar, the two byte caps, the digest pin and the labelled block |
| `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts` | Shared | The draft, the proposal record, the review item and the answer seam |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Shared | Parses `skills` into a list of names and refuses a duplicate or a bad name |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | Resolves the pins, loads the bodies and refuses before dispatch |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Shared | Places the skill blocks after the memory block and before the body |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Shared | Settles a skill proposal answer and checks the pin first |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Shared | Records `skillDigests` on the install record |
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts` | Shared | The `skill-proposal` item kind |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Shared | The reserved `skill-proposals` bot id |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Script | The `skills-unknown`, `skills-too-large` and `skills-over-budget` invariants |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/skills.vitest.ts` | Vitest | The name grammar, both caps at their boundary, the pin and the block |
| `.skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts` | Vitest | The draft, the proposal, the item, the pin and the validator |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Vitest | The `bots skill propose` verb through the CLI |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Vitest | The answer that settles a proposal and the stale target it refuses |
| `.skilled/skills/system-skilled-bots/runtime/tests/needs-you.vitest.ts` | Vitest | The `skill-proposal` item kind |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large` | Fixture | A definition whose body is over 16,384 bytes |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget` | Fixture | A definition whose list sums over 20,480 bytes |

---

## 4. SOURCE METADATA

- Group: Skills
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `skills/bot-skills.md`

Related references:
- [bot-definition-contract.md](../definition/bot-definition-contract.md) - the definition that carries the `skills` key
- [bot-runner.md](../runs/bot-runner.md) - the run that loads the bodies and builds the prompt
- [needs-you-answer.md](../operator-loop/needs-you-answer.md) - the answer that settles a proposal
