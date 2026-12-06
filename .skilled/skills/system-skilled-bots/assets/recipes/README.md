---
title: "system-skilled-bots recipe gallery"
description: "Six BOT.md recipes that run on today's runtime, each copied into a new bot by /bots:create --recipe and kept valid by a gate."
trigger_phrases:
  - "recipe gallery"
  - "bot recipes"
  - "bots create --recipe"
version: 1.0.3.0
---

# system-skilled-bots / assets / recipes

---

## 1. OVERVIEW

A recipe is one folder under this one holding exactly two files: `bot.txt`, a complete bot definition, and `recipe.json`, the parameters that fill it. The definition is kept as plain text, not markdown, because its `{{token}}` placeholders are not valid YAML until they are filled; the filled copy is installed as `BOT.md`. Every recipe here runs on today's runtime. None of them needs a new key, a new verb or a new runtime module, so a bot made from one starts on the same runner as a hand-written bot.

A recipe is copied when a bot is created. The copy replaces every `{{token}}` with its value, so no `BOT.md` in a repository points back at a recipe, and a later change to a recipe never reaches a bot already made from it.

---

## 2. THE RECIPES

| Recipe | Starts | What it does | Operator commands |
|---|---|---|---|
| `artifact-hand-off` | queue `hand-off` | Reads the file an earlier step wrote and writes a short update from it, one line per item. | `bots run <bot-id>`, `bots enqueue <bot-id> --source hand-off --key "$(date +%F)"`, `bots drain` |
| `ci-queue-worker` | queue `ci` | Appends one triage paragraph per failed build event to `triage/notes.md`. | `bots run <bot-id>`, `bots enqueue <bot-id> --source ci --event-id <event-id> --prompt "<what failed>"`, `bots schedule install drain` |
| `clickup-code-review` | event `clickup` `taskStatusUpdated` | Reviews a ClickUp task once its status moves to the review status you name and writes one review. | `bots secret set clickup-webhook`, `bots enable <bot-id>`, `bots schedule install intake:clickup`, `bots schedule install drain` |
| `commit-reviewer` | cron `0 * * * *` | Writes one review file per new commit on a branch. | `bots secret set github-token`, `bots schedule install <bot-id>`, `bots enable <bot-id>` |
| `nightly-report` | cron `0 2 * * *` | Writes a nightly report of merged commits, open pull requests and failing checks. | `bots schedule install <bot-id>`, `bots enable <bot-id>`, `bots status` |
| `review-then-fix` | manual | Reviews a folder, asks before it fixes anything and applies the fixes after your answer. | `bots run <bot-id>`, `bots inbox`, `bots answer <item-id> yes --scope once`, `bots drain` |

Each cron expression is that recipe's default. A create run that supplies its own `schedule` value replaces it.

---

## 3. RECIPE FORMAT

`recipe.json` is a JSON object with exactly seven keys, in this order: `name`, `version`, `summary`, `parameters`, `defaults`, `samples` and `commands`. `name` is the folder name and `version` is `1.0.0.0`. `summary` is one sentence.

`parameters` is an array of objects with exactly the keys `name`, `prompt` and `required`. The first parameter is always `bot_id`, because every recipe names the bot it creates. One entry looks like this:

```json
{"name": "branch", "prompt": "The branch whose new commits it reviews", "required": false}
```

`defaults` holds one string value for each parameter whose `required` is false, and no other key. `samples` holds one string value for every parameter, and it is what the gate fills. `commands` is the array of operator commands the create route prints at the end, and the route never runs one of them.

`bot.txt` is a complete bot definition whose values may hold parameter tokens written `{{parameter_name}}`. The first line inside its frontmatter, directly under the opening `---`, is the origin comment:

```text
# Origin: recipe <recipe-name> 1.0.0.0 from the system-skilled-bots recipe gallery. This file is a copy made when the bot was created, so a later change to the recipe never reaches it.
```

Every `{{token}}` in `bot.txt` or in `commands` names a declared parameter, and every declared parameter appears in one of the two at least once. A placeholder the operator fills by hand in a printed command is written in angle brackets, such as `<item-id>`, never in double braces. `recipe.json` is written with two-space indentation and a final newline.

---

## 4. CREATE A BOT FROM A RECIPE

```text
/bots:create <bot-id> --recipe <name>
```

The route copies the recipe's `bot.txt` to `bots/<bot-id>/BOT.md` and fills each parameter. `:confirm` asks with the parameter's prompt. `:auto` takes its default. The copy keeps the origin comment, so the new file still says which recipe it came from. The route ends by printing the recipe's operator commands and runs none of them.

A script can make the same copy without the command:

```bash
node .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs commit-reviewer . --param bot_id=review-bot
```

It prints one `WROTE:` line for the file it wrote and one `COMMAND:` line for each operator command, and it refuses a bot that already exists. It also refuses a value that holds anything but letters, digits, space and `. _ / * , @ + -`, and a `bots` path that passes through a symbolic link. `/doctor:bots` then checks the new file.

---

## 5. THE GATE

```bash
node .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs --check
```

The gate fills every recipe with its `samples` in a temp checkout and runs the definition checker on each copy. It prints `PASS: <recipe>` for a recipe that passes and `FAIL: <recipe>: <reason>` for one that does not. A recipe with an unknown frontmatter key fails, and the line names the recipe. The test `runtime/tests/recipe-gate.vitest.ts` runs the gate in the runtime suite.

---

## 6. ADD A RECIPE

1. Make the folder `assets/recipes/<recipe-name>/`.
2. Write `bot.txt` with the origin comment as its first frontmatter line and a `{{name}}` token for each parameter.
3. Write `recipe.json` with the seven keys, the parameters, the defaults, the samples and the operator commands.
4. Run the gate and fix what it names.

---

## 7. RELATED

- [Bot template](../bot-template.txt): the blank definition a hand-written bot starts from.
- [Bot definition reference](../../skilled-bot-creation/references/bot-definition.md): every field a `BOT.md` may carry and what the runtime does with it.
- [Scripts README](../../scripts/README.md): the definition checker the gate runs on each filled recipe.
- [Feature catalog](../../feature-catalog/feature-catalog.md): where the recipe gallery sits among the skill's features.
