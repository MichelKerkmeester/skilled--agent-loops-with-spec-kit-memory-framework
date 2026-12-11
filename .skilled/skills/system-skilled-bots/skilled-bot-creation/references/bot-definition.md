---
title: "Bot Definition: Writing a BOT.md"
description: "Where a bot's BOT.md lives, which fields the template carries, and which command proves the file with the definition checker."
trigger_phrases:
  - "bot definition"
  - "write a bot.md"
  - "bot template fields"
importance_tier: normal
contextType: reference
version: 1.0.23.0
---

# Bot Definition: Writing a BOT.md

A bot is one `BOT.md` file under a repository's `bots/` folder. This reference says where the file goes, where its fields come from and which command proves it before anything runs or installs it.

---

## 1. OVERVIEW

### Purpose

Give the create mode one place that names the file layout and the template, so a new bot is written from the shipped template or a recipe and checked by the same predicates the runner and installer use.

### When to Use

- Writing a new bot.
- Starting a new bot from a shipped recipe.
- Editing an existing bot's trigger, runtime, budget, isolation or delivery.
- Reading a checker failure and fixing the field it names.

---

## 2. LAYOUT

A consumer repository holds only `bots/`:

| Path | Holds |
|------|-------|
| `bots/<id>/BOT.md` | One bot: YAML frontmatter and the standing instructions in the body |
| `bots/<id>/AGENTS.md` | Optional. Who the bot is and how it behaves: tone, rules and boundaries. Every run and chat reads it just before the body |
| `bots/<workflow-id>.workflow.yaml` | One workflow: what it is for, an optional event start and its steps, each naming a bot and the precheck that bot declares. Once an operator approves the file, the drain queues each next step |
| `bots/config.json` | Repository-level settings, such as `identity` for a repository with no remote |

Run folders and control state never live in the consumer checkout. The runtime keeps them under the user-level state root and the Skilled tree's gitignored state folder.

---

## 3. THE TEMPLATE

Copy `assets/bot-template.txt` at the hub root. The template's comments name every field and its default: `id`, `alias`, `trigger`, `routine`, `runtime`, `budget`, `enabled`, `memory`, `cursor`, `delivery`, `isolation`, `sandbox`, `secrets`, `apps`, `skills`, `precheck`, `postcheck`, `stall_minutes`, `recovery`, `spec_folder` and `version`, with `continue` inside the `routine` block. A bot carries `trigger` or a `routine` block and never both: the block says `what` the bot is for, holds its `starts`: one start, several cron starts that merge into one job and share the 15-minute floor, or one cron start beside one event start, which is when the ClickUp intake polls, says whether it `does` act or tell, names the `until` outcome in prose and may add an `until_check` command whose exit 0 switches the bot off once the outcome holds. `memory` defaults to `true`, and `false` keeps the shared memory file and the bot's own out of its prompt, while any other value is refused `memory-invalid`. `cursor: true` hands a cron bot `SKILLED_BOT_CURSOR`, the value of the last `[CURSOR] <value>` line its last completed run printed, so a polling bot resumes where it stopped. A failed or parked run stores nothing, a value other than true or false is refused `cursor-invalid` and `cursor: true` on any trigger but cron is refused `cursor-needs-cron`. A cron start fires at most every 15 minutes. Three keys govern how a run ends: `postcheck`, a command run after a clean run whose non-zero exit records `postcheck-failed`; `stall_minutes`, a positive integer after which a run whose child has written nothing to stdout or stderr is ended as `stalled`, a stall that stays out of the failure streak, refused `stall_minutes-unsupported` for `native`, `cli-pi`, `cli-cursor`, `cli-devin` and `cli-mistral-vibe`, which write nothing until they end; and, inside a routine block, `continue`, from 1 to 10, which queues that many continuations while the `until_check` is not met and is refused `routine-continue-without-check` without one. `recovery: true` runs a request again when the drain that had started its run died, at most twice a day, and tells the run it recovers the interrupted one so it checks what already happened; without it, such a request is quarantined, and any value other than true or false is refused `recovery-invalid`. An answer line that starts `[NO-UPDATE]` completes the run without telling its targets. Replace the `<your-bot-id>` placeholder, because the parser rejects it as written, and write a body: an empty body fails the check. To start from a recipe in `assets/recipes/` instead, see section 5.

A start in the `routine` block, or the `trigger` itself, may be an event start: `{kind: event, source, events, field}`. `source` is `clickup`, and any other source is refused `routine-event-source-unknown`. `events` lists one to twenty event type names, each a letter followed by letters, digits, `_`, `.`, `:` or `-`, and any other list is refused `trigger-events-invalid`. `field` is optional and names one dotted `path` into the event, of one to eight segments, whose value must `equals` a string, such as `history_items.0.after.status` equal to `code review`. A bad field is refused `trigger-field-invalid`. An event start renders no schedule, because the queue feeds it. `bots schedule install` refuses it `trigger-not-cron`, as it refuses every start that is not cron, unless the install grants full access, which records the grant and writes no job.

A workflow file sits beside the bot folders as `bots/<workflow-id>.workflow.yaml`, and its id is the file name. It holds `what`, the workflow's purpose in prose, an optional `start`, which is one event start, and `steps`. Each step has an `id`, the `bot` it names, the `precheck` that bot's `BOT.md` declares, written exactly as there and left out when the bot declares none, and `needs`, the ids of the steps it waits for. A chain run starts only when the drain completes a queued run of the first step's bot, such as one from `bots enqueue`, a commit or an intake event. A `bots run` or a scheduled fire of that bot starts no chain. Once an operator approves the file with `bots workflow approve <workflow-id>`, which stores the file's sha256 under the state root, the drain queues each later step after every step it needs completed, at most 8 steps per chain run and each once. An edit to the file stops the chain until it is approved again, and no bot run can approve one.

`apps` names the connector servers the run may reach, by `manual_call_templates[].name` from the checkout's `.utcp_config.json`. Omit it and a worktree run reaches no server. A name the config does not hold is refused `apps-unknown-server` by the checker and `apps-refused` by the run, never dropped. The field narrows a run with its own worktree: a shared run's child reads the repository config through the project pin, so a shared bot that declares `apps` is refused `apps-unenforceable` and a shared bot that declares none still reaches every server.

`skills` names skill folders under `.skilled/skills/` of the Skilled tree, and each one's `SKILL.md` reaches the prompt whole, inside its own `<skill_content>` block labelled untrusted, after the memory blocks and before the body. A name follows the bot id grammar, and a list that repeats a name or holds one outside the grammar is refused `skills-duplicate` or `skills-name-invalid` when it parses. One body over 16,384 bytes refuses the run `skill-too-large` and a list whose bodies pass 20,480 bytes refuses it `skills-over-budget`, so in practice a bot carries one skill. A name with no `SKILL.md` refuses `skill-unknown`, and the checker fails all three as `skills-unknown`, `skills-too-large` and `skills-over-budget` before anything installs. `bots schedule install <id>` pins the digest of every body the list names, and a body that changed since refuses `skill-changed` until the bot is installed again. A bot with no install record pins against the bodies its last dispatched run loaded, and for that bot a hand-typed `bots run <id>` loads the bodies as they are, which is how an operator approves a changed body. An installed bot's pin holds for a hand-typed run too, so a changed body there is approved by installing again. A bot installed before it named any skill refuses `skill-changed` until it is installed again.

`secrets` names one entry in the vault, in lowercase letters, digits and hyphens with at most 64 characters, and a name outside that is refused `secret-name-invalid`. The operator stores the value once with `bots secret set <name>`, which reads it from a prompt or a piped line and never from an argument. A run gives the value to its child as `SKILLED_BOT_SECRET_<NAME>`, the name upper-cased with each hyphen turned into an underscore, and records the name on the run record, never the value. A run whose name the vault does not hold is refused `secret-unknown` and starts no child.

> **Upgrading to the vault.** `secrets` now names one entry in the vault, and the child reads its value from `SKILLED_BOT_SECRET_<NAME>`. Before you upgrade, for every `BOT.md` that sets `secrets`: rename the value to lowercase letters, digits and hyphens if it is not already (`GITHUB_TOKEN` becomes `github-token`), run `bots secret set <name>` once, and change the bot body to read `SKILLED_BOT_SECRET_<NAME>` instead of the old variable. A bot whose name is not stored is refused `secret-unknown` and starts no child.

`alias` is an optional nickname with the id's characters, lowercase letters, digits and hyphens, at most 32 of them, and any other value is refused `alias-invalid`. The screen, chat replies and notices show it in place of the id, and `@<alias>` addresses the bot wherever `@<id>` does: `bots chat`, its positional bot, the chat loop and the Telegram, Slack, Signal, WhatsApp and terminal chats. An id always wins over an alias, so an alias never takes a bot's address. The checker fails `duplicate-alias` when two bots carry one alias and `alias-id-clash` when an alias equals any bot id in the checkout, the bot's own included, or a reserved one. A message that names an alias two bots share is refused `alias-ambiguous`. Run records, memory, approvals and the queue stay keyed by the id.

`bots/<id>/AGENTS.md` beside the `BOT.md` holds who the bot is and how it behaves, while the body stays the task. It is not a key. Every run and every chat reads it fresh, after the shared memory and the bot's own memory, after the skills and the decision line, and just before the body, under the line `--- Bot personality and standing rules: bots/<id>/AGENTS.md ---`. Only a regular file counts: a missing or blank file adds nothing, a link or a folder is refused `agents-md-unreadable`, and a file over 8,192 bytes is refused `agents-md-too-large`. Its text passes the same secret check as the body, refused `body-secret` naming the key. The approval covers it with `BOT.md`, so after you add or edit it run `bots enable <id>`, install the schedule again or run the bot by hand once, or every unattended run and chat refuses `definition-drifted` naming the file. The runtime never writes it, but a run with write access could edit it, which is why the approval covers it: a run that edits it is held until you approve the change. A resumed run keeps the prompt it parked with. Each bot also has its own memory file beside the shared one, both read on by default; `AGENTS.md` is for what you author, memory for what runs and `bots remember` add.

The template is the field reference. This file does not restate a field rule, because the runtime owns every one of them.

---

## 4. CHECK THE DEFINITION

The create mode does not run the checker, because it grants no Bash. Hand the check to `/doctor:bots`, which runs the definition checker read-only over the repository's `bots/` folder:

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs <checkout-root>
```

The checker only reads. It prints one `PASS|FAIL|WARN|INFO: <id>: <message>` line per finding and exits 0 when every hard invariant passes, 1 on any failure and 2 when the target is missing or the audit cannot finish. A folder whose name differs from the bot id fails as `folder-id-mismatch`, so keep `bots/<id>/` and the `id` field equal. Across the checkout it fails `duplicate-alias` and `alias-id-clash`, and for each `AGENTS.md` it prints `agents-md` with the file's size, or fails `agents-md-too-large`, `agents-md-unreadable` or `agents-md-secret`. Its secret scan is the token prefixes, because it reads no vault; the run adds every stored value. Two advisory findings, `workflow.quarantined-events` and `workflow.seen-folder-large`, print as `WARN`, and `--strict` turns them into `FAIL`. A failure names its invariant id, such as `definition.missing-trigger` or `isolation-undeclared`, so the field that id names is the one to fix before the next check. Workflow files print under `workflow`, `workflow-steps`, `workflow-chain` and `workflow.<reason>`, and `bots workflow check` runs the same checker read-only and prints only those lines, exiting 0 when none fails, 1 when one fails and 2 when the check cannot finish.

---

## 5. START FROM A RECIPE

A recipe is a folder under the hub's `assets/recipes/` holding a `bot.txt` and a `recipe.json`. The `bot.txt` is a complete bot definition, kept as plain text because its tokens are not valid YAML until they are filled, whose values may hold parameter tokens, and `recipe.json` says what those tokens are.

`recipe.json` lists its parameters as `{name, prompt, required}`, with `bot_id` always first and required. `defaults` holds a value for every parameter whose `required` is false, `samples` holds a value for every parameter so the gate can fill them all, and `commands` lists the operator commands to print.

The `bot.txt` writes each value as a `{{name}}` token and carries an origin comment as its first frontmatter line. `/bots:create <id> --recipe <name>` copies the file into `bots/<id>/BOT.md`, fills each token and keeps the origin comment, so the new bot is a copy and never points at the recipe.

The route then prints the recipe's commands, such as `bots secret set github-token` and `bots schedule install <id>` for the `commit-reviewer` recipe, and runs none of them. `/doctor:bots` checks the new file as it checks any other.

See [`../../assets/recipes/README.md`](../../assets/recipes/README.md) for the six recipes and the gate.
