---
title: "Skilled Bots User Guide"
description: "Task-led help for skilled bots: write a bot, run and answer it, schedule it, use the terminal app and the messaging clients, and build loops and workflows."
trigger_phrases:
  - "skilled bots user guide"
  - "how do i use skilled bots"
  - "bots terminal app and messaging clients"
  - "bots loops and workflows"
version: 1.0.9.0
---

# Skilled Bots User Guide

This guide is for anyone who has the bots runtime installed and wants to use it day to day: write a bot, run it, answer it when it asks a question, put it on a schedule, read it from the terminal screen or a chat client, and see what several bots can do together. [INSTALL-GUIDE.md](./INSTALL-GUIDE.md) sets the runtime up first, so read that one if `bots` does not answer yet.

Every command here runs from the root of your checkout, and `bots` is shorthand for `node .skilled/bin/bots.cjs`. Add the alias once in your shell and the commands below work as written:

```text
alias bots='node .skilled/bin/bots.cjs'
```

---

## 1. OVERVIEW

A bot is a folder `bots/<id>/` holding one `BOT.md`. Its frontmatter says when the bot starts and how it runs, its body holds the standing instructions every run carries, and an executor CLI on your machine does the work.

| I want to... | Go to |
|---|---|
| run my first bot | 2. QUICK START |
| write a bot of my own | 3. WRITE A BOT |
| run a bot and answer it when it asks me something | 4. RUN AND ANSWER |
| run a bot every night and stop it again | 5. SCHEDULE AND STOP |
| watch my bots on one screen | 6. THE TERMINAL APP |
| answer a bot from a chat on my phone | 7. MESSAGING CLIENTS |
| chain bots into a loop or a workflow | 8. LOOPS AND WORKFLOWS |
| run a nightly job that ends itself | 8. LOOPS AND WORKFLOWS, Recipe 1 |
| feed a queue worker from a script or CI | 8. LOOPS AND WORKFLOWS, Recipe 2 |
| build an approval loop | 8. LOOPS AND WORKFLOWS, Recipe 3 |
| keep a conversation that learns | 8. LOOPS AND WORKFLOWS, Recipe 4 |
| chain two bots in a row from your script | 8. LOOPS AND WORKFLOWS, Recipe 5 |
| give a bot memory, skills and secrets | 9. MEMORY, SKILLS AND SECRETS |
| work out why a run failed | 10. TROUBLESHOOTING |

---

## 2. QUICK START

By the end you have one bot that runs by hand and a status read that shows what it did.

### 2.1 Write it

Create the folder first:

```bash
mkdir -p bots/digest
```

Save this as `bots/digest/BOT.md`:

```markdown
---
id: digest
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Summarize the commits merged since the last run in five bullet points.
```

One line per key:

- `id` is the bot's name. It must match the folder name, so `bots/digest/` holds a bot whose id is `digest`, and it uses lowercase letters, digits and hyphens.
- `trigger` says when the bot starts. `{kind: manual}` means only when you run it yourself.
- `runtime` says which executor CLI runs it. `cli-codex` is one of the executor kinds, and it can write.
- `isolation` says where it works. `shared` runs in your checkout.
- `delivery` says where the outcome goes. `local-only` sends nothing anywhere.
- The body, everything after the second `---`, is the standing instruction every run carries. An empty body is refused.

### 2.2 Check it

Run the definition checker over the repository. It only reads.

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .
```

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
```

Every line reads `PASS` and the command exits 0 when the file is ready. The identity line names your own `owner/name` from `bots/config.json`, so yours reads differently from the one above. A `FAIL` line names the invariant that broke and the command exits 1.

### 2.3 Run it

Run the bot by hand:

```bash
bots run digest
```

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: digest run <run-id> completed
```

The first line is the executor's audit note: it says how many bytes the child printed and that they were not echoed. Every run, drain and chat message prints it before its own line. The run id is a UTC timestamp and a short suffix, so yours differs. `completed` means the run reached its end without a failure. A run that fails prints `bots: digest run <run-id> failed: <reason> (class <class>)` instead, and a run that stops before it starts prints `bots: digest refused before dispatch (<cause>)`.

### 2.4 Read the result

Read what the run left behind:

```bash
bots status
```

```text
index built <time> (<path>)
ok	local/bots-guide	digest	<path>	last <run-id> converged	delivery local-only:not-attempted	branch main
```

The first line says when the status index was built and where it lives. The second line is one bot, with its fields separated by tabs:

- `ok` is the row's state. A row shows the first state that applies to it, and `ok` is the last in that order, so `ok` means nothing else applied.
- `local/bots-guide` is your identity.
- `digest` is the bot id.
- `<path>` is the checkout the run used.
- `last <run-id> converged` is the last run and the reason it ended. `converged` is the reason a completed run records.
- `delivery local-only:not-attempted` is the delivery channel and what happened to it. `local-only` sends nothing, so nothing was attempted.
- `branch main` is the branch the run recorded.

---

## 3. WRITE A BOT

A `BOT.md` carries one frontmatter key per decision. This section takes the decisions one at a time and names the refusal you meet when a key is wrong. Every refusal below is quoted as the checker or the CLI prints it, so run the checker after each change.

### 3.1 Choose when it starts

A bot starts from a `trigger` key or from a `routine` block, never both. The four trigger kinds are:

| Kind | Starts when | Needs |
|---|---|---|
| `cron` | a launchd schedule fires | `expression` |
| `queue` | `bots drain` claims a queued request | `name` |
| `git-hook` | the post-commit hook queues a request | `gitHookTrigger` in `bots/config.json` |
| `manual` | you run `bots run <id>` | nothing |

A `routine` block replaces the trigger. It says `what` the bot is for, holds its one `starts` entry, says whether it `does` `act` or `tell`, names the `until` outcome in prose and may add an `until_check` command whose exit 0 switches the bot off once the outcome holds.

Save this as `bots/digest/BOT.md` to run a report every night at 02:00:

```markdown
---
id: digest
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
routine:
  what: the nightly report
  starts:
    - {kind: cron, expression: "0 2 * * *"}
  does: act
  until: the report is filed
  until_check: test -f reports/nightly.md
---
Write tonight's report to reports/nightly.md.
```

Check it:

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .
```

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
PASS: schedule: bots/digest/BOT.md: "0 2 * * *" translates to 1 calendar dictionaries
PASS: routine-floor-15-minutes: bots/digest/BOT.md: "0 2 * * *" fires at most every 15 minutes
PASS: label: bots/digest/BOT.md: com.skilled.bots.local_2fbots-guide.digest.0
```

A cron start under 15 minutes is refused. Change the `starts` line to fire every five minutes:

```text
    - {kind: cron, expression: "*/5 * * * *"}
```

Check it again:

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .
```

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
PASS: schedule: bots/digest/BOT.md: "*/5 * * * *" translates to 12 calendar dictionaries
FAIL: routine-floor-15-minutes: bots/digest/BOT.md: "*/5 * * * *" is under the 900-second floor
PASS: label: bots/digest/BOT.md: com.skilled.bots.local_2fbots-guide.digest.0
```

The floor is 900 seconds, and it binds every cron trigger, with or without a routine block. The checker exits 1 on that `FAIL`.

The other refusals this key gives:

- Both keys in one file: `FAIL: definition.routine-trigger-conflict: bots/digest/BOT.md: routine-trigger-conflict (a routine renders its own trigger, so remove the trigger key)`
- Two cron starts: `FAIL: definition.routine-starts-multiple-cron: bots/digest/BOT.md: routine-starts-multiple-cron (routine.starts holds 2 entries; one start is supported)`
- A shell character in `until`: `FAIL: definition.routine-until-shell-metacharacters: bots/digest/BOT.md: routine-until-shell-metacharacters (routine.until is prose and never reaches a shell)`
- `until_check` with no `until`: `FAIL: definition.routine-until-check-without-outcome: bots/digest/BOT.md: routine-until-check-without-outcome (routine.until_check needs the until it measures)`
- `does: tell` beside a `delivery` key: `FAIL: definition.routine-tell-with-targets: bots/digest/BOT.md: routine-tell-with-targets (does: tell sends nothing, so a delivery key has nothing to name)`

### 3.2 Choose where it works

`isolation` takes `worktree` or `shared`. `worktree` gives the run a git worktree of its own, so the run works in a tree rather than in your checkout. `shared` runs in your checkout itself.

Omit the key and the run reads `defaultIsolation` from `bots/config.json`. With neither, the run is refused:

```text
FAIL: isolation-undeclared: bots/digest/BOT.md: declare isolation in BOT.md or defaultIsolation in bots/config.json
```

A value outside the two is refused:

```text
FAIL: definition.isolation-invalid: bots/digest/BOT.md: isolation-invalid (expected one of worktree, shared)
```

A tree a run keeps, after a failed setup or a parked question, stays until you reclaim it with the worktree reaper that [README.md](./README.md) describes.

### 3.3 Choose what it may touch

`sandbox` names the sandbox class the executor must honor: `read-only`, `workspace-write` or `danger-full-access`. Leave it out and the run uses `workspace-write`. A definition cannot grant itself full access, so `danger-full-access` in a `BOT.md` reads as `workspace-write` unless the bot was installed with `bots schedule install <id> --full-access`.

A value outside the three is refused:

```text
FAIL: sandbox-invalid: bots/digest/BOT.md: sandbox-invalid (expected one of read-only, workspace-write, danger-full-access)
```

A kind that cannot honor the class is refused, and the line names the kinds that can:

```text
FAIL: posture-unhonorable: bots/digest/BOT.md: posture-unhonorable (cli-claude-code cannot honor sandbox workspace-write; kinds that can: cli-codex, cli-cursor, cli-deepseek-harness)
```

`apps` names the connector servers the run may reach, by `manual_call_templates[].name` from the checkout's `.utcp_config.json`. Omit it and the run reaches no server. A name the config does not hold is refused, never dropped:

```text
FAIL: apps-unknown-server: bots/digest/BOT.md: gitlab
```

`apps` narrows a run that has its own worktree. A `shared` bot that declares `apps` is refused before dispatch, and the line names the isolation to change:

```text
bots: digest refused before dispatch (apps-unenforceable): apps is declared and isolation is shared, so a filtered config needs a worktree
```

A `shared` bot that declares no `apps` still reaches every server, so `apps` only narrows a run that has its own worktree.

### 3.4 Choose what it carries

`memory` defaults to `true`. `false` keeps the shared memory file and the bot's own out of its prompt. Any other value is refused:

```text
FAIL: definition.memory-invalid: bots/digest/BOT.md: memory-invalid (expected true or false)
```

`skills` names skill folders under `.skilled/skills/` of the Skilled tree. Each one's `SKILL.md` reaches the prompt whole, inside its own labelled block. One body over 16,384 bytes refuses the run `skill-too-large`, and a list whose bodies pass 20,480 bytes refuses it `skills-over-budget`, so in practice a bot carries one skill. A repeated name is refused:

```text
FAIL: definition.skills-duplicate: bots/digest/BOT.md: skills-duplicate (sk-doc)
```

A name with no `SKILL.md` is refused `FAIL: skills-unknown: digest: sk-doc`. A body over the cap is refused `FAIL: skills-too-large: ...`, and the line names the byte count and the 16,384 cap.

`secrets` names one vault entry, in lowercase letters, digits and hyphens, at most 64 characters. The child reads the value as `SKILLED_BOT_SECRET_<NAME>`, the name upper-cased with each hyphen turned into an underscore. A name outside the grammar is refused:

```text
FAIL: definition.secret-name-invalid: bots/digest/BOT.md: secret-name-invalid (expected lowercase letters, digits and hyphens, starting with a letter or digit, at most 64 characters)
```

A name the vault does not hold refuses the run, and the line names the command that stores it:

```text
bots: digest refused before dispatch (secret-unknown): github-token is not stored, run bots secret set github-token
```

### 3.5 Choose who hears about it

`delivery` takes `local-only`, which sends nothing, or an object with `targets` and `onFailure`. A target is `<channel>` or `<channel>:<address>`, and the channels are `desktop`, `telegram`, `slack`, `signal` and `whatsapp`. A failed run goes to `onFailure` when you declare one. A refusal that is not a failure, such as a disabled bot or a skipped precheck, tells nobody.

A value that is neither is refused:

```text
FAIL: definition.delivery-invalid: bots/digest/BOT.md: delivery-invalid (expected local-only or an object)
```

A target on a channel the runtime does not know is refused, and the line lists the channels it does know:

```text
FAIL: delivery-channel-unknown: bots/digest/BOT.md: email names no channel; known: desktop, telegram, slack, signal, whatsapp
```

### 3.6 Skip a run when there is nothing to do

`precheck` is a command the run executes first, in the checkout, with a 60-second timeout. A non-zero exit skips the run, and so does `[SILENT]` anywhere in its output. A skipped run is a refusal rather than a failure, so it tells nobody.

A non-zero exit prints:

```text
bots: digest refused before dispatch (precheck-failed): exit 1
```

A `[SILENT]` line prints:

```text
bots: digest refused before dispatch (precheck-silent): printed [SILENT]
```

A precheck that runs past 60 seconds prints `bots: digest refused before dispatch (precheck-failed): timed out after 60000 ms; its process group was ended`.

### 3.7 Set its limits

`budget` holds three limits, and each one has a default:

| Key | Default | What it bounds |
|---|---|---|
| `maxIterations` | 10 | how many iterations one run may take |
| `maxDurationMinutes` | 120 | how long one run may last, in minutes |
| `timeoutSeconds` | 900 | one executor call, at most 3600 |

A value that is not an object is refused:

```text
FAIL: definition.budget-invalid: bots/digest/BOT.md: budget-invalid (expected an object)
```

A value that is not a positive integer is refused, and the line names the key:

```text
FAIL: definition.budget.maxIterations-invalid: bots/digest/BOT.md: budget.maxIterations-invalid (expected a positive integer)
```

A key the budget does not hold is refused:

```text
FAIL: definition.unknown-key: bots/digest/BOT.md: unknown-key (budget.maxTokens)
```

A `timeoutSeconds` over 3600 is refused:

```text
FAIL: budget.timeoutSeconds-out-of-bounds: bots/digest/BOT.md: budget.timeoutSeconds-out-of-bounds (Too big: expected number to be <=3600)
```

---

## 4. RUN AND ANSWER

A run either finishes, fails or stops to ask you something. This section runs a bot by hand, answers the question it parks, and talks to it in a conversation.

### 4.1 Run a bot by hand

`bots run <id>` runs one bot now. A `shared` bot runs in your checkout. A `worktree` bot runs in a worktree of its own. A hand-typed run also approves the bot's current `BOT.md` and `bots/config.json` for its unattended runs.

Add `--as <name>` to record who started the run. The name lands in the run record's `actor`, and `bots activity` prints it as `actor <name>`. Without the flag the run records your OS user. A name is letters, digits, dot, dash and underscore, at most 64 characters, starting with a letter or digit. A name outside that grammar is refused `bots: --as takes a name`, and outside a tty a name that is not your OS user is refused `bots: --as needs a tty`.

Every run ends with one of six exit codes:

| Exit | Meaning |
|---|---|
| 0 | completed |
| 1 | run failure |
| 2 | usage |
| 3 | recursion guard |
| 4 | refused before dispatch |
| 5 | awaiting decision |

Exit 5 is the one to watch. A run that ends there holds the bot. While the item is open, a scheduled fire is refused and a queued request is quarantined and never replayed. Once you answer, a queued request waits until the queued resume has run.

### 4.2 Answer a bot that is waiting on you

Save this as `bots/digest/BOT.md`:

```markdown
---
id: digest
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Summarize the commits merged since the last run.
Ask me before you send the summary to the team.
```

The second line of the body is what makes the bot ask before it sends. Run it:

```bash
bots run digest
```

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: digest run <run-id> is waiting on a decision: item <item-id>. See bots inbox.
```

The run parked instead of finishing, and the command exits 5. An item's id is its run id, so the two read the same.

Read the item:

```bash
bots inbox
```

```text
open	<item-id>	digest	other	bot	-	created <time>	expires <time>
	<reply>
```

The first line is one item, with its fields separated by tabs:

- `open` is the item's state. `expired` and `answered` are the other two, and `--all` adds the answered ones.
- `<item-id>` is the item, which is also the run id.
- `digest` is the bot that asked.
- `other` is the kind of action the question names. The six kinds are `pay`, `credentials`, `delete`, `send`, `share` and `post`, and `other` means no kind was found.
- `bot` is the rung that made the bot ask. `kind` is the other one.
- `-` is the scope granted. It stays `-` until you answer.
- `created <time>` and `expires <time>` are when the item was raised and when it lapses.
- The line under the row is the question, indented by one tab. A question with numbered options adds one `- <option>` line per option.

Answer it. Replace `<item-id>` with the id the inbox printed.

```bash
bots answer <item-id> yes
```

```text
bots: item <item-id> answered; resume request <request-id> enqueued
```

The answer is recorded on the item and one resume request is queued. `--scope once` records that the action may run this time only. `--scope deny` records that it must not run. With no `--scope` the answer records `once`. A NO is the exception: a text of `deny`, `no`, `n` or `reject` records `deny` even when you pass `--scope once`, so a refusal is never recorded as an approval.

Run the queued request:

```bash
bots drain
```

```text
[executor-audit] child stdout <n> bytes, not echoed
<request-id> ran
```

`bots drain` claims every queued request once, runs it and routes the outcome. The line names the request and what happened to it. The parked run continues from the answer.

`--scope always` and `--scope conversation` are refused, because stored approval rules are not supported. Ask for one:

```bash
bots answer <item-id> yes --scope always 2>&1 | head -n 1
```

```text
bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny
```

The full command prints that line, then the usage text, and exits 2. The `2>&1 | head -n 1` above keeps the first line only.

### 4.3 The order a bot asks in

A bot asks before an action in a fixed order, and the first answer wins:

```text
approvals: a bot asks before an action in this order, and the first answer wins:
  1. a kind of action: pay, credentials, delete, send, share or post
  2. a rule, 3. auto-review, 4. extra vigilant
rungs 2 to 4 are not implemented, because no store supplies them.
```

Rung 1 is the only rung that decides. Rungs 2 to 4 are not implemented, because no store supplies a rule, an auto-review switch or an extra-vigilant switch. A grant names rung 1 or the `bot` fallback and nothing else.

The six kinds are tested in table order over the whole question, and the first kind found wins. A payment that also deletes reads as `pay`. A question with no kind reads `other` and asks at the `bot` rung, which is where the ladder ends rather than a fifth rung.

A standing grant answers a question for you only when the question's words name exactly one kind under the word lists, and that kind is the granted one. A second action named by a word outside the lists can still be answered. Under a `send` grant, `Send the report and deploy the build?` is answered, because `deploy` is in no list. Grants are opt-in, per bot and per kind, so give one only for a bot and a kind where that is acceptable.

### 4.4 Chat with a bot

`bots chat <id> --message <text>` sends one message to a bot. Each message is one run, and the reply is the next line of the conversation file.

```bash
bots chat digest --message "What changed today?"
```

```text
[executor-audit] child stdout <n> bytes, not echoed
digest › <reply>
```

The CLI prints `· digest · working…` while the run is out, then the reply line. The reply is the run's own answer, so yours reads differently.

Read the conversation back:

```bash
bots chat digest --transcript
```

```text
<time> <user> → digest: What changed today?
<time> digest › <reply>
```

Each line starts with the instant, then the speaker. A human line reads `<user> → <bot-id>: <text>`, and a bot line reads `<bot-id> › <text>`. The name before the arrow is your OS user.

The rest of the verb:

- `--message -` reads the text from stdin, so a long message or a piped file needs no quoting.
- A message that starts with `@<bot-id>` goes to that bot instead of the one you named. The address stays in the stored text, so the bot reads who was addressed.
- `--conversation <name>` keeps the messages in a conversation of that name instead of one named after the bot. A name that is not a safe segment is refused `bots: --conversation takes a safe name` and exits 2.
- `--list` names the conversations that hold one of the bot's messages, newest first, one `<conversationId>  <at>` line each, and `--list --json` prints `{version, botId, conversations: [{conversationId, lastMessageAt}]}`. It is a read, so it stays open inside a bot run, and it refuses `--message`, `--transcript` and `--conversation`. The verb's usage line is `chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]`.
- With none of `--message`, `--transcript` and `--list`, `bots chat <id>` opens a loop. Each line you type is one message and one run. `/exit` or `/quit` leaves with exit 0, and so do `Ctrl+D` and `Ctrl+C` at an empty prompt. `/help` lists the commands. A line that starts with `/` is a command, so send such a message with `--message`.

---

## 5. SCHEDULE AND STOP

A schedule is a launchd job that runs a bot for you. This section installs one, lets it fire, holds it and removes it.

### 5.1 Install a schedule

Save this as `bots/digest/BOT.md`:

```markdown
---
id: digest
trigger: {kind: cron, expression: "0 2 * * *"}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Summarize the commits merged since the last run.
```

`0 2 * * *` is 02:00 every day. Install it:

```bash
bots schedule install digest
```

```text
  render	0
  lint	0
  disable	0	first-install
  bootout	-	not loaded; nothing to boot out
  move	0	<path>
  bootstrap	5	held (first-install): Bootstrap failed: 5: Input/output error
Try re-running the command as root for richer errors.
  print	1	not loaded: held disabled
  read-back	0
bots: installed <label> at <path>
bots: held disabled (first-install); nothing fires until: bots enable digest
bots: next fire: UNKNOWN
bots: check: ok
```

The first block is the step table. Each row is one step of the install, with its exit status and a detail:

| Step | What it does |
|---|---|
| `render` | writes the job file text |
| `lint` | checks a private copy with `plutil -lint` |
| `disable` | puts the label in the scheduler's disabled list, with the hold that caused it |
| `bootout` | unloads a job that was already loaded, and reads `-` when none was |
| `move` | writes the job file into `~/Library/LaunchAgents` |
| `bootstrap` | asks the scheduler to load the job |
| `print` | asks the scheduler whether the job is loaded |
| `read-back` | reads the installed file back and compares it with what was rendered |

A `-` in the status column means the step had nothing to do. The `bootstrap` row carries the scheduler's own exit status and message, so the number and the text are your host's. A held label is expected to stay unloaded, so a non-zero status there is not a failure.

Then the four `bots:` lines:

- `bots: installed <label> at <path>` names the label and the job file.
- `bots: held disabled (first-install); nothing fires until: bots enable digest` says the job is installed and held. A first install is always held, so nothing fires until you enable it.
- `bots: next fire: UNKNOWN` is the next fire time. The installer computes none, so the line always reads `UNKNOWN`.
- `bots: check: ok` is the install check. A problem adds its reasons in brackets after the status.

### 5.2 Let it fire

```bash
bots enable digest
```

```text
  enable	0	<label>
  bootstrap	0	<label>
  print	0	<label>
bots: digest no longer disabled
```

`bots enable` lifts the hold, loads the job and checks that the scheduler reports it. From then on the job fires at 02:00 every day.

Enabling is also an approval. It approves the bot's current `BOT.md` and `bots/config.json` for its unattended runs, so read both files before you enable. After either file changes, a scheduled run is refused `bots: digest refused before dispatch (definition-drifted)` until you enable the bot again or run it by hand.

### 5.3 Pause, resume and disable

```bash
bots pause digest
bots resume digest
```

```text
bots: digest paused
bots: digest no longer paused
```

`bots pause` holds a bot's runs after the lease, so a paused run still shows who asked. `bots resume` lifts the pause.

`bots disable` stops every run of a bot until you enable it, and stops its installed schedule too. `bots enable` lifts the disable, clears the `completed` switch a routine's until check sets, and lets the schedule fire again.

The difference is where the switch is read. Disable is read before the lease, so a disabled bot never starts. Pause is read after the lease, so the run is recorded and then held.

`bots resume` lifts a pause. It is not the resume of a parked run: that resume is the request `bots answer` queues, and `bots drain` runs it.

### 5.4 Remove a schedule

```bash
bots schedule uninstall digest
```

```text
  bootout	0	<label>
  delete	0	<label>
bots: removed <label>
bots: run folders and run records were left in place
```

The step table names the two steps: `bootout` unloads the job and `delete` removes its file. The two `bots:` lines say what went and what stayed. Run folders and run records stay, so `bots status` still shows the bot's last run.

Two more lines can appear. A schedule this repository left behind is swept in the same pass and named on `bots: swept orphaned <label>`. A label the scheduler still lists as disabled is named on `bots: <label> stays in the scheduler's disabled list (harmless with no job file)`.

### 5.5 The queue drain job

`bots schedule install drain` installs one more launchd job for this repository: the queue drain. It runs `bots drain --scheduled` and it watches only the queue's inbox folder, so a new request wakes it and a claimed or quarantined one does not. Its throttle is 60 seconds, so two starts are at least a minute apart.

You need it because a queued run waits for a drain. `bots chat` drains the run it queues. A message that arrives on telegram, slack, signal or whatsapp stops at the queue, and so does a request from `bots enqueue`. Each one waits for `bots drain` or for this job.

Like any schedule, it is installed held disabled, so run `bots enable drain` after it. That prints `bots: drain enabled`.

### 5.6 Missed slots and full access

launchd merges every slot a sleeping host missed into one fire, and it never says which slot a fire stood for. Each schedule fire therefore names its slot, how late it ran and which slots it stood in for, before anything is dispatched.

The fire stands for the latest slot at or before it. Every earlier slot after the previous fire counts as skipped, and the run record keeps the count, the first and last skipped slot and a capped list of them. Missed slots are summarized and never run, so a week asleep does not turn one wake-up into a burst of unattended runs. A first fire has nothing before it to skip, so it stands for its own slot only.

The lateness class is one of three:

| Class | When |
|---|---|
| `on-time` | the fire is within the grace window of its slot |
| `late` | the fire is past the grace window |
| `catch-up` | the fire stood in for at least one skipped slot |

The grace window is half the schedule period, held between 120 seconds and 7,200 seconds. A schedule with no second slot nearby gets the widest window.

`bots schedule install <id> --full-access` is the only way a definition's `danger-full-access` sandbox is honored. Without the flag the installer caps that sandbox to `workspace-write`, so a `BOT.md` cannot grant itself full access. The flag needs a tty, and without one the command prints `bots: --full-access needs a tty` and exits 2.

A reinstall records the grant from the command line it is given, so reinstall a bot that was installed with the flag with the flag again. Without it the record drops the grant. For a bot whose trigger is not cron, the flag records the grant and installs no schedule, and the command prints `bots: <id> has a <kind> trigger, so full access is recorded and no schedule is installed`.

---

## 6. THE TERMINAL APP

The screen draws the same status, activity, inbox and routines reads the CLI prints, in one frame that refreshes every 5 seconds, and it answers a needs-you item without leaving the terminal. This section builds it, names every key and walks one answer and one chat message.

### 6.1 Build and open it

The screen is optional, and you build it once: `INSTALL-GUIDE.md` section 3.6 holds the build command and the version check.

Before the build, `bots ui` refuses and names the binary it looked for:

```bash
bots ui
```

```text
bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml
```

The verb exits 4 and starts nothing. Once the build has written the binary, `bots ui` finds it, checks that it speaks the same payload contract and hands over the terminal you ran the command from.

### 6.2 What you see

The tab bar holds four tabs, and `Alt+1` to `Alt+4` picks one:

- `1 Activity` groups the rows under one heading per group, with the state marker, the bot id, the state word and a time column.
- `2 Inbox` lists the items waiting on your answer, one row each with the bot, the state, the age and the question.
- `3 Routines` lists every bot with a routine block, four lines each: the bot, its start and what it does, its switch and streak, then a blank line.
- `4 Chat` holds one conversation with one bot.

The frame below is the Activity tab with rows, at 80 columns by 24 rows:

```text
bots · 4 bots · index 12s ago
 [1 Activity]  2 Inbox   3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
Activity · 7 groups · 10 rows

Needs you
› ! hello            needs_you   2m ago
  ! digest           needs_you   9m ago
Working
  · nightly-report   working     now
Scheduled
  ○ digest           scheduled   in 3h
  ○ nightly-report   scheduled   in 5h
Done
  ✓ hello            done        12m ago
Stopped
  – archive          stopped     1h ago
Failed
  ✗ nightly-report   failed      4m ago
Recurring
! 2 pending approvals · Alt+2 → inbox

Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page
/ commands · ? help · Ctrl+C exit · Ctrl+D exit
```

The header reads `bots · <n> bots · index <age>`. The active tab is wrapped in `[ ]`, the banner counts the items waiting on an answer and the footer holds two lines of key labels. The body holds 17 rows at this size, and the pane's title and its blank line leave 15 for the list, so the two Recurring rows sit one page-step below the `Recurring` heading. `PgDn` reaches them.

A failed read never blanks a pane that has rows. The rows from the last good read stay on screen and the pane title carries `stale <n>m` in place of its counts.

### 6.3 Keys

Every key below is bound in one context, and a key outside its context does nothing. A key with no binding never approves and never denies, so a mistyped key cannot answer an item.

**The main screen**, on the Activity, Routines and Chat tabs with no overlay and no command menu:

| Key | Action |
|---|---|
| `Alt+1` to `Alt+4` | Pick the Activity, Inbox, Routines or Chat tab |
| `[` and `]` | Cycle tabs, the fallback where Alt does not reach the terminal, such as macOS Terminal |
| `Ctrl+P` or `/` | Open the command menu |
| `?` | Open the key help panel |
| `r` | Read the visible tab again at once |
| `Ctrl+C` and `Ctrl+D` | Exit on a second press, the first draws an exit hint |
| `Ctrl+L` | Repaint the whole screen |
| `Ctrl+Z` | Suspend the screen to the shell, and stay and say so where the shell holds no job control |

**The Inbox tab**, with no overlay and no command menu:

| Key | Action |
|---|---|
| `Alt+1` to `Alt+4` | Pick the Activity, Inbox, Routines or Chat tab |
| `[` and `]` | Cycle tabs |
| `Ctrl+P` or `/` | Open the command menu |
| `?` | Open the key help panel |
| `r` | Read the visible tab again at once |
| `Ctrl+C` and `Ctrl+D` | Exit on a second press, the first draws an exit hint |
| `Ctrl+L` | Repaint the whole screen |
| `Ctrl+Z` | Suspend the screen to the shell, and stay and say so where the shell holds no job control |

**A list**, on any tab that draws rows:

| Key | Action |
|---|---|
| `Up` and `Down` | Select the row above or below |
| `j` and `k` | Select the row below or above |
| `PgUp` and `PgDn` | Page up or down |
| `Enter` | Open the selected item on the Inbox tab, the bot's open prompt from a needs-you Activity row and a routine's last run on Activity from Routines |

`Enter` opens on every tab that draws rows, and a list offers select, page and open with no filter of its own. The row filter is the menu command `filter <text>`.

**The command menu**:

| Key | Action |
|---|---|
| `Up` and `Down` | Select the entry above or below |
| Any printable character | Filter the commands, those whose name or a detail word starts with the text first |
| `Backspace` | Delete the last filter character |
| `Enter` | Run a read command at once, and draw a confirm line for `run`, `pause`, `resume`, `enable` and `disable` |
| `Enter` or `y`, on the confirm line | Send the confirmed verb, only while its line is shown whole |
| `Esc`, on the confirm line | Go back to the list, sending nothing |
| `Esc` | Close the menu |
| `Ctrl+C` | Close the menu |
| `Ctrl+D` | Exit |

The menu lists one entry per command, and only the commands that run where you opened it. The five operator verbs come first, `run`, `pause`, `resume`, `enable` and `disable`, each drawn with the `bots <verb> -- <bot>` line it sends, and they are offered only when the tab you opened the menu from names a bot. `open` follows on the Inbox tab while an item is selected, `bot` follows when that bot is one the status read lists, and `filter` follows on the Activity, Inbox and Routines tabs. Typing narrows the list to the commands whose name or a detail word starts with the text, then to the ones that hold it anywhere. `Enter` runs the armed row, and a filter that matches only inside a word arms none until you press an arrow. The panel fills the body, its title reads `Commands`, its top border carries `<n> matches` or `<selected> of <n>`, and a filter that matches nothing draws `Nothing matches <filter>.` under the blank line. While the filter is open every printable key is text, so `[`, `]` and `?` filter the list instead of cycling tabs.

**The help panel**, opened by `?`:

| Key | Action |
|---|---|
| `Up` and `Down` | Scroll one row |
| `PgUp` and `PgDn` | Page by the panel's own height |
| `?` or `Esc` | Close the panel |
| `Ctrl+C` | Close the panel |

The panel's title reads `Keys · <tab> tab`, and it lists the labels bound on that tab, with the ways out named once at the top.

**The Chat tab**:

| Key | Action |
|---|---|
| `Up` and `Down` | Scroll the transcript one line |
| `PgUp` and `PgDn` | Scroll the transcript one window |
| `Enter` | Start typing a message to the chosen bot |
| `b` | Open the bot picker |

**The Chat tab, while typing**:

| Key | Action |
|---|---|
| Any printable character | Add it to the message |
| `Enter` | Send the message, unless a send is already out |
| `Left` and `Right` | Move the caret one character |
| `Home` and `End` | Move the caret to the start or the end of its line |
| `Up` and `Down` | Move the caret between draft rows, and recall a sent line from the first or the last row |
| `Ctrl+J` | Add a line feed |
| `Ctrl+U` | Clear the draft and keep it as the newest history line |
| `Backspace` | Delete the character before the caret |
| `Esc` or `Ctrl+C` | Leave typing and keep the draft |
| `Ctrl+D` | Exit |

**The Chat tab, in the bot picker**:

| Key | Action |
|---|---|
| `Up` and `Down` | Select the bot above or below, and the conversations listed under the chosen bot |
| `Enter` | Choose the bot and read its conversation, or read the conversation under the cursor by name |
| `Esc` or `Ctrl+C` | Close the picker and keep the bot chosen before |
| `Ctrl+D` | Exit |

**The answer overlay**:

| Key | Action |
|---|---|
| `Up` and `Down` | Move the cursor up or down a row |
| `Enter` | Pick the row under the cursor and nothing when no row is under it |
| `1` to `9` | Pick the row at that position |
| `y` | Approve once, on a decision only |
| `n` | Deny |
| `t` | Start a typed answer |
| Any printable character, while typing | Add it to the typed answer |
| `Enter`, while typing | Send the typed answer |
| `Left` and `Right`, while typing | Move the caret in the typed answer |
| `Home` and `End`, while typing | Move the caret to the start or the end of its line |
| `Backspace`, while typing | Delete the character before the caret |
| `PgUp` and `PgDn` | Move the view up or down its own height |
| `Esc` | Close the overlay |
| `Ctrl+C` | Close the overlay |
| `Ctrl+D` | Exit |

Both shapes draw one numbered list. A decision lists `Approve once`, `Deny` and `Type an answer…`, and a choice lists each option, `Deny` and `Type an answer…`. `y` binds only on a decision, and `n` and `t` bind on both.

**The too-small screen**, below 24 columns or 8 rows:

| Key | Action |
|---|---|
| `Ctrl+D` | Exit |

`[`, `]`, `?`, `/`, `j`, `k`, `r` and the tab keys are text while you type, so press `Esc` first to change tabs. A paste into the message keeps its line feeds and never sends it, while a paste into a typed answer joins its lines with spaces.

### 6.4 Answer an item from the Inbox tab

You get the item answered without leaving the screen, and the row keeps the outcome word until the next poll.

1. Press `Alt+2` to open the Inbox tab. `]` cycles to it where Alt does not reach the terminal.
2. Press `Up` or `Down` to select the item. The selection is the item's id rather than a row number, so the 5-second refresh can reorder rows without moving the selection under your finger.
3. Press `Enter` to open the overlay. It captures the item's id, its options and the item as it stood, so a refresh cannot retarget the answer.
4. Answer with one key. `y` approves once, `n` denies, `1` to `9` picks that option and `t` starts a typed answer that `Enter` sends.

The overlay's last line is its `status` field, and it reads one of five things: `ready`, `typing · single-key shortcuts paused`, `sending…  keys locked`, the refusal's first stderr line or `This item is no longer open. Esc closes.` While a send is out every answer key is a no-op. A landed answer closes the overlay and puts the outcome word on the row: `denied` for a deny, `approved` for an approve and `answered` for a typed line or a picked option. The word stays until the next successful inbox read, which is the next 5-second poll.

A refusal keeps the overlay open with the first stderr line in the panel and in the status row, and the answer keys are live again with the typed line kept. Three refusals move the overlay to gone instead: `item-unknown`, `item-expired` and `item-answered-differently`.

An answer has a 30-second deadline and it is not a kill. The screen stops waiting and reports `bots-ui: answer timed out after 30s, it may have landed`, and the answer may still land. The prompt draws the command it sent above its status line as `Re-run: bots answer --scope <once|deny> --repo <checkout> -- <id> <text>`, wrapped to the panel width. A panel too short to show it hides the line behind the `↓n` count until `PgDn` pages to it. The status row also shows the same command when the whole line fits. Read the item again with `bots inbox` before you run that command, because the first answer may have landed after the screen stopped waiting.

The panel is capped at 100 columns and 17 rows, and it draws the question and each option as its own line. A line break in the question is written as `?`, and text wraps at word breaks to the panel width so nothing is cut.

### 6.5 Chat from the Chat tab

You get one conversation with one bot, read and written from the screen, and the reply lands in the same conversation file the CLI reads.

1. Press `Alt+4` to open the Chat tab. With no bot chosen the pane reads `No bot chosen. Press b to choose one.`
2. Press `b` to open the bot picker. It lists every bot row of the last status read, sorted and without repeats, and the named conversations that hold one of the chosen bot's messages under it. `Up` and `Down` select the bot above or below and the conversations listed under it. `Enter` chooses the bot and reads its conversation, or reads the conversation under the cursor by name. `Esc` closes the picker and keeps the bot chosen before.
3. Press `Enter` to start typing. In a pane of 6 rows or more the composer sits between two rules, the top one reading `── <bot> ───`, and the draft row starts `> `. Outside typing it reads `> (Enter to type)`, an empty draft while typing shows the dim hint `Enter sends`, and the draft wraps to at most 5 rows. A smaller pane keeps the one row, `[<bot>] > (Enter to type)` in main mode and `[<bot>] > <draft>` while typing.
4. Type the message and press `Enter` to send. `Left` and `Right` move the caret one character, `Home` and `End` move it to the start or the end of its line, and `Up` and `Down` move it between draft rows and recall a sent line from the first or the last row. `Ctrl+J` adds a line feed, `Ctrl+U` clears the draft and keeps it as the newest history line, and `Backspace` deletes the character before the caret. `Esc` or `Ctrl+C` leaves typing and keeps the draft.

The first visit chooses the bot for you when the status read lists one and opens the picker when it lists more.

Each send is one `bots chat <bot> --message -` call with the line on stdin, so the message never sits in a process table. The send runs on a thread of its own, so the other tabs keep reading while a run lasts minutes. A send that exits 0, 1 or 5 appended a reply, so the pane reads the conversation again. A send that exits 2 or 4 appended nothing, so the line goes back into the draft and its first stderr line shows in the status row. Quitting never waits for a send: the run goes on and its reply lands in the conversation file.

The pane reads the conversation when the tab opens, when you choose a bot, every 5 seconds while the tab is open and after each send, each with a 10-second deadline, and it reads the conversation list when the picker opens. A read that fails keeps the messages from the last successful read on screen and says so.

Two things to know before you rely on it. A send in flight stays bound to the bot and the conversation it was sent to, so that bot's title carries `sending… <t>` and its transcript ends with `working… <t>` until the reply lands, and switching bots leaves the new bot's title without either. The picker selects by bot id, so a status refresh that adds or removes a bot keeps the selection on the same bot.

### 6.6 Plain output and small terminals

You get a screen that reads on a terminal without colour, without Unicode glyphs and at a small size.

`--ascii` draws every cell from the ASCII set:

```bash
bots ui --ascii
```

`*` is `working`, `+` is `done`, `x` is `failed`, `-` is `stopped`, `o` is `scheduled`, `r` is `recurring`, `>` is the focus mark and `-` is the rule. A last pass over the frame replaces whatever is left, so the footer separator draws ` - `, the command menu and overlay borders draw `+`, `-` and `|`, and a symbol with no fallback of its own draws `?`. No path that draws can leave a byte at or above 0x80 on the screen.

`--mono` draws the screen without colour, and the binary also draws mono when `NO_COLOR` is set to a value that is not empty or when `TERM` is `dumb`. `bots ui` passes `--mono` when `NO_COLOR` is set, and the binary reads both variables itself, so a direct run draws mono too. In Mono all thirteen colours reset. The frame keeps the same glyphs and the same labels, so a Mono frame reads the same as a System one.

The screen draws in a terminal of at least 24 columns and 8 rows. Below either bound the frame draws one line, `Too small · Ctrl+D exit`, and nothing else. `Ctrl+D` is the only key bound there. At 24 by 8 the seven bands draw with a one-row body. At 119 columns the list draws across the whole width, and at 120 columns or wider a 47-column detail column draws beside a `│` rule.

A narrow terminal loses whole labels rather than cutting one in half, and it keeps them by priority rather than from the right: `Ctrl+D exit` first, then `? help`, then the other close and quit keys, then the rest in the line's order. So `Ctrl+D exit` survives a footer too narrow for the help key, and a label that does not fit is skipped rather than ending the line. The Chat tab's first footer line is 67 columns and its second is 55. The chat keys all carry the same priority, so below 67 columns they drop from the right: `Enter type` first, then `PgUp/PgDn page`, then `↑↓ scroll`. The Inbox line is 70 columns, and `Enter open` is the first label it loses below that width.

### 6.7 When it will not open

You get the cause and the fix for each refusal, and the reads that show the same data while the screen is down.

| Refusal | Cause | Fix |
|---|---|---|
| `bots: ui-unavailable` | the Skilled tree holds no `.skilled/crates/bots-tui` | the screen ships only in a source checkout, so build it with `cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| `bots: ui-not-built` | no `bots-ui` binary at the path the verb looked in | build it with the same command |
| `bots: ui-contract-mismatch` | the binary speaks another payload contract than the verb | rebuild it with the same command |

Each one exits 4 and starts nothing. The three lines read:

```text
bots: ui-unavailable: no .skilled/crates/bots-tui in <path>. The screen ships only in a source checkout, so build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml
bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml
bots: ui-contract-mismatch: <path> speaks contract <code>, this verb speaks contract <n>. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml
```

A binary that does not start at all prints `bots: ui did not start: <reason>` and the verb exits 1.

None of the three names the CLI reads that show the same data. The screen reads `bots status`, `bots activity`, `bots inbox` and `bots routines`, so run those four while the screen is down.

---

## 7. MESSAGING CLIENTS

A linked chat lets the people on your roster answer a waiting bot and send a bot a message, over Telegram, Slack, Signal, WhatsApp or the terminal. This section sets up the roster, links a chat, walks each transport and shows what to do when a send fails.

### 7.1 Who may answer

The roster is the list of people who may answer from a chat and start a run from one. It holds one owner and any members, and it is the only thing that decides whether an answer from a chat is recorded.

```bash
bots channel roster add "$(id -un)" --role owner
bots channel roster add ben
bots channel roster list
```

```text
owner <name>
member <name>
```

`--role` takes `owner` or `member` and defaults to `member`. An owner add replaces the owner and keeps the members exactly as they were. The previous owner leaves the roster, so add them again as a member if they should still answer. `bots channel roster remove <name>` removes a member and leaves the owner alone.

The rest of the group:

- `bots channel roster list` with no roster prints `bots: no roster` and exits 0.
- `bots channel roster remove <name>` for a name the roster does not hold prints `bots: <name> is not on the roster` and exits 0.
- Removing the owner is refused `bots: channel-roster-owner: <name> is the owner` and exits 4, because a roster with no owner would leave the host with no one to hand it to.

Without a roster, `bots channel link` refuses before it writes anything:

```text
bots: channel-roster-missing: add an owner first
```

That line exits 4. A chat answer meets two more refusals. An actor the roster does not name reads `<actor> is not an owner or member of this host's roster, so the answer was not recorded.` A host with no roster at all reads `The host has no roster, so answers from a chat are refused. The operator runs bots channel roster add <name> --role owner.` A chat line that tries to start a run from such an actor reads `<actor> is not an owner or member of this host's roster, so no run was started.` With no roster a run start gets the same no-roster line as an answer.

The roster decides who may answer and who may start a run. The link decides which chats may speak, and the two are separate. Removing a member stops their answers and their runs and leaves their chat linked, so a message from that chat queues nothing and gets the run-start reply above. `bots channel unlink <channel>` is the verb that removes a channel's chats.

### 7.2 Link and unlink

You get a one-time code on the host, and the chat that sends it back is linked to the person who ran the verb.

```bash
bots channel link signal
bots channel list
bots channel unlink signal
bots channel list
```

```text
bots: signal link code <code>, valid for 5 minutes
signal enabled secret signal linked 0 queued 0
signal disabled secret signal linked 0 queued 0
```

An unlink also drops the channel's pending link code, so a code minted before it links nothing and a lockout stays.

The code is six digits and it lasts five minutes. The person sends it from the chat, and the chat reads `Linked. This chat now answers as <actor>.` A wrong code reads `That code did not match. <n> more wrong codes lock this chat for 300 seconds.` The count runs from 4 down to 1, and the fifth wrong code locks the chat for 300 seconds.

`bots channel list` prints one row per configured channel: the name, `enabled` or `disabled`, the secret name it reads, how many chats are linked and how many sends are queued. With nothing configured it prints `bots: no channel configured` and exits 0. `bots channel unlink <channel>` switches the channel off and removes its chats, and it prints nothing. The row then reads `disabled` and `linked 0`.

Two flags change what the link verb does:

- `--secret <name>` names the vault secret the channel reads. Without it the channel name is the secret name, and a channel that already has an entry keeps the name it has.
- `--as <name>` links the chat to a roster member instead of to you. It needs a tty unless the name is your own, and a name the roster does not hold is refused `bots: answer-not-approver: <name>` and exits 4.

### 7.3 Telegram

**What you create** A bot in BotFather, and the token it gives you. A bot token is all or nothing, so there are no scopes to choose.

**Secrets to set** One, named `telegram`, holding the bot token.

**Start and check** `bots channel listen telegram` clears any webhook another host left, calls `getMe` once and prints `bots: telegram ready as <name>`. The name is the bot's username with the `@` in front. The transport long-polls `getUpdates`, so it needs no public URL and no open port.

**How an approval looks** A prompt arrives with one button per choice, and a press answers it. A yes and no prompt keeps the two words as its labels, and any other prompt numbers its choices.

```bash
printf '%s\n' "$TELEGRAM_BOT_TOKEN" | bots secret set telegram
bots channel link telegram
bots channel listen telegram
```

Documented, not run here.

### 7.4 Slack

**What you create** An app with Socket Mode on and interactivity on. Socket Mode opens one outbound socket, so the app needs no public URL. Interactivity is what turns a button press into a `block_actions` event over that socket.

**Secrets to set** Two. The app-level `xapp-` token goes in `slack` and the bot `xoxb-` token goes in `slack-bot`. The bot token is read as the app secret name plus `-bot`, so the two names stay in step.

**Start and check** `bots channel listen slack` calls `auth.test` with the bot token, then `apps.connections.open` with the app token, and prints `bots: slack ready as <name>`. The name is the bot's user id.

**How an approval looks** A prompt arrives with one button per choice, and a press answers it. Slack caps a button label at 75 code points, so a prompt whose drawn label is longer arrives as text and takes a typed reply. Slack declares text and buttons and no thread, so one run's messages are not threaded together.

```bash
printf '%s\n' "$SLACK_APP_TOKEN" | bots secret set slack
printf '%s\n' "$SLACK_BOT_TOKEN" | bots secret set slack-bot
bots channel link slack
bots channel listen slack
```

Documented, not run here.

### 7.5 Signal

**What you create** A local `signal-cli` daemon that holds the account. Start it with `signal-cli daemon --http 127.0.0.1:8080`, the fixed address the transport reads. It listens on localhost only, so no public URL.

**Secrets to set** One, named `signal`, holding the account number in E.164 form.

**Start and check** `bots channel listen signal` calls `/api/v1/check` on the daemon and prints `bots: signal ready as <name>`. The name is the account number. A daemon that is not up prints `bots: channel-daemon-unreachable: <detail>` and exits 4.

**How an approval looks** A prompt arrives as text and ends with `Reply YES or NO.` or `Reply with a number:` and one numbered line per choice. A reply that is not a bare number or a bare yes or no stays a chat message.

```bash
signal-cli daemon --http 127.0.0.1:8080 &
printf '%s\n' "$SIGNAL_ACCOUNT_NUMBER" | bots secret set signal
bots channel link signal
bots channel listen signal
```

Documented, not run here.

### 7.6 WhatsApp

**What you create** A Meta business account with the number added, a Cloud API token, the app secret, a verify token you make up and the sending number's phone number id. The webhook listener binds `127.0.0.1:8787`, so you also need an HTTPS tunnel that forwards a public URL to it. This is the one transport that needs a public URL.

**Secrets to set** Four. `whatsapp` holds the Cloud API token, `whatsapp-app-secret` the Meta app secret, `whatsapp-verify-token` the verify token and `whatsapp-phone-number-id` the phone number id. Each further name is the channel's secret name plus a fixed suffix, and the longest suffix adds 16 characters, so a `whatsapp` secret name is at most 48 characters. A longer one is refused `bots: secret-name-invalid: a whatsapp secret name is at most 48 characters` and exits 4.

**Start and check** `bots channel listen whatsapp` binds `127.0.0.1:8787` and logs `bots: whatsapp listening on 127.0.0.1:8787`. Set the webhook URL in the Meta app to the tunnel's public HTTPS URL with the verify token above, and subscribe to `messages`. After Meta's handshake the listener logs `bots: whatsapp webhook verified`. A wrong verify token answers 403.

**How an approval looks** A prompt arrives as text and ends with `Reply YES or NO.` or `Reply with a number:` and one numbered line per choice. Meta delivers a free-form message only within 24 hours of the person's last message. Outside that window the API accepts the call and then reports the send as failed, so the queue entry ends `failed` and `bots status` shows the delivery as `failed` rather than `delivered`. No reason is named. Answer inside the window, or answer on the host with `bots answer`.

```bash
printf '%s\n' "$WHATSAPP_TOKEN" | bots secret set whatsapp
printf '%s\n' "$WHATSAPP_APP_SECRET" | bots secret set whatsapp-app-secret
printf '%s\n' "$WHATSAPP_VERIFY_TOKEN" | bots secret set whatsapp-verify-token
printf '%s\n' "$WHATSAPP_PHONE_NUMBER_ID" | bots secret set whatsapp-phone-number-id
bots channel link whatsapp
bots channel listen whatsapp
```

Documented, not run here.

**What every channel shares**

An approval in a group chat is refused with `Approvals are not taken in a group chat. Answer in a direct chat with the bot.` A recorded answer reads `Answer <choice> recorded for item <id> by <actor>. The run resumes.` A message `@<bot-id> <text>` from a linked direct chat queues one run, and a message that names no bot gets the reply that starts `This message names no bot this host runs`. A second `listen` on one channel is refused `channel-listening`, because two pollers on one channel draw a conflict and two sockets double every event. A run queued from Telegram, Slack, Signal or WhatsApp waits for `bots drain` or for the drain job, so a listener that is up still leaves the run in the queue.

Each chat message is one run, and the reply is the next line the chat receives, so a typed line gets no receipt until the run finishes. No transport declares an edit, so a prompt already sent is never rewritten. An item answered on another surface stays as it was answered. A different answer sent later from a chat gets the reply `Item <id> was already answered at <instant> from another surface. Your answer was not recorded.`

### 7.7 The terminal transport

The terminal transport needs no account and no link, and an answer still needs a roster that names you. It prints the open items, takes `1`, `YES` or `NO` for the newest one, and sends any other line to a bot as a chat message.

```bash
printf '1\n' | bots channel listen terminal
```

```text
Skilled bot reviewer
Run <item-id>: needs your decision
Reason: awaiting-decision
Needs-you item <item-id>: Publish the release notes?
Record: <bots state>/local%2Fbots-guide/records/<item-id>.json

Reply YES or NO.
Answer YES recorded for item <item-id> by <you>. The run resumes.
```

The first block is the prompt: the bot, the run, the reason it stopped, the question and where the run record lives. The last line is the choice block, and it reads `Reply YES or NO.` for a yes and no prompt or `Reply with a number:` and one numbered line per choice for a prompt with options. The transport reads the open items when it starts and every 60 seconds after that, so a prompt that arrives while the session sits idle still prints.

A bare number or a bare yes or no answers the newest prompt the session has printed. `1` and `YES` both approve a yes and no prompt, and `NO` denies it. A line that is not a bare number or a bare yes or no is a chat message, so an open prompt stays open. A number past the highest choice reads `Reply with a number from 1 to <n>, or NO.`

A chat line goes to a bot. With one bot in the checkout an unaddressed line goes to that bot. With several, the line must start with `@<bot-id>`, and a line that names no bot reads `This message names no bot this host runs. Start it with @ and the bot id, for example @digest Which channel?` The reply lands as `<bot-id> › <reply>`, with any further line indented by four spaces.

The terminal drains its own chat runs, so a message you type here is one run and its reply arrives in the same session.

### 7.8 When a send fails

`bots channel send <channel> <conversation> <text>` queues one message to a linked chat and sends it now. It prints `bots: channel <name>: <key> <state>` and exits 1 unless the state is `delivered`.

```bash
bots channel send signal +15550001 "The release notes are done."
bots channel drain
bots channel list
```

```text
bots: channel signal: <key> is unknown: the send may have landed, so it is not retried
bots: channel signal: <key> unknown
signal enabled secret signal linked 1 queued 0
```

The first line is the uncertain send. The transport could not tell whether the provider took the message, so the entry ends `unknown` and it is never retried. The second line is the entry's state. `bots channel drain` prints nothing here and exits 0, because an entry that already ended `unknown` is not due again.

`bots channel drain` sends every due entry once and exits 1 when one ended `failed` or `unknown` in that pass. The wait before each attempt is 0 s, 5 s, 25 s, 2 min and 10 min, one row per attempt. The first row is zero, so a new entry is due at once and only a retry waits. An entry gets five attempts before it ends `failed`.

`bots channel list` shows the `queued` count for each channel, which is how many sends are waiting. A count that keeps growing means the transport is down or rate limited, and no verb reports whether a listener is running, so a count that does not fall is the sign that none is. The same read prints one `notApprover <actor> <n>` line per actor a chat refused, and nothing about the prompts a chat is holding.

Two more refusals on this path. A send to a chat that is not linked is refused `bots: channel-unlinked: <channel>:<conversation>` and exits 4. A text that holds a stored secret is refused `bots: channel-send-secret: the text holds a literal of <kind> <name>` and exits 4. A second send of the same text to the same chat within the same UTC clock minute is the same key, so it enqueues nothing and sends nothing again.

---

## 8. LOOPS AND WORKFLOWS

A loop is a bot that runs again and again until something says stop. A workflow is two or more bots where one bot's work feeds the next. Both are built from the same parts: a start, a gate, a question and a stop.

One limit shapes every recipe below, so read it first. A bot cannot start, queue, schedule or answer another bot. The runtime refuses those verbs inside a run with `bots: child-write-refused` and exit 2. The bar reads the run marker in the child's environment. It stops the ordinary case and is not an authentication, so do not treat it as a security boundary. Every loop and every chain of bots is therefore driven from outside a run: by a schedule, by the queue, by a commit, by a chat or by your own script.

### 8.1 What you can build with

| Mechanism | Exists | How you use it |
|---|---|---|
| A cron start through launchd | Yes | `routine.starts` or `trigger: {kind: cron}`, then `bots schedule install` |
| An end condition and a failure stop | Yes | `until_check` exit 0 sets the bot completed. Ten failed runs in a row disable it and raise one item |
| A queue of run requests | Yes | `bots enqueue`, `bots drain`, `bots schedule install drain` |
| A commit as an event | Yes | `trigger: {kind: git-hook}` plus `gitHookTrigger: true` in `bots/config.json` |
| A chat-started run | Yes | `bots chat`, `@<bot-id>`, a linked chat, the terminal transport |
| A question inside a run | Yes | The bot prints `[NEEDS-DECISION] `, the run parks at exit 5 and `bots answer` resumes it |
| A gate before a run | Yes | `precheck`: a non-zero exit or `[SILENT]` output skips the run |
| Facts shared between bots | Yes | `bots remember`. A bot's `[REMEMBER] <type> <fact>` line is only a proposal you confirm |
| Skills in the prompt, and a skill drafted from a run | Yes | `skills:` and `bots skill propose` |
| A bot that starts, queues, schedules or answers another bot | No | Refused with `bots: child-write-refused` and exit 2 |
| The runtime passing one bot's output to another | No | Hand over a file, a commit or `--prompt` text from your own script |
| One file that defines a multi-bot workflow with branches or joins | No | No definition key does this. Chain bots from a script or the queue |
| Stored approval rules, auto-review or extra vigilant | No | `--scope always` is refused with `grant-scope-unsupported` |
| An HTTP trigger of its own | No | No trigger kind takes HTTP. The WhatsApp webhook serves WhatsApp only |

The nine `Yes` rows are the parts you build with. The five `No` rows are the shapes people ask for first, and each one has a way around it that costs a line of shell rather than a new key.

A `BOT.md` holds sixteen frontmatter keys and none of them names a second bot: `id`, `trigger`, `routine`, `runtime`, `budget`, `enabled`, `memory`, `delivery`, `isolation`, `sandbox`, `secrets`, `apps`, `skills`, `precheck`, `spec_folder` and `version`. A key outside that set is refused `unknown-key`, so a workflow key is never quietly ignored.

The refusal is the same for every verb that would change another bot's state. `run`, `enqueue`, `drain`, `schedule`, `answer`, `enable`, `disable`, `pause`, `resume` and `skill` print `bots: child-write-refused` and exit 2 when they are called from inside a run. `remember`, `chat`, `status --unregister`, `status --rebuild`, `secret` and `channel` add their own detail after the same name, such as `bots: child-write-refused: remember runs no write inside a bot run`. The read forms stay open, so a bot can still read `bots status`, `bots inbox`, `bots remember --list`, `bots chat --transcript`, `bots chat --list`, `bots secret list` and `bots channel list`.

### Recipe 1: A nightly job that ends itself

**Uses:** A `routine` block with a cron start, an `until_check` that measures the outcome and the failure stop that switches the bot off after ten failed runs.

**The BOT.md:**

```markdown
---
id: digest
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
routine:
  what: the nightly report
  starts:
    - {kind: cron, expression: "0 2 * * *"}
  does: act
  until: the report is filed
  until_check: test -f reports/nightly.md
---
Write tonight's report to reports/nightly.md.
```

**Commands:**

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .
bots schedule install digest
bots enable digest
bots routines
```

**What you see:**

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
PASS: schedule: bots/digest/BOT.md: "0 2 * * *" translates to 1 calendar dictionaries
PASS: routine-floor-15-minutes: bots/digest/BOT.md: "0 2 * * *" fires at most every 15 minutes
PASS: label: bots/digest/BOT.md: com.skilled.bots.local_2fbots-guide.digest.0
```

```text
  render	0
  lint	0
  disable	0	first-install
  bootout	-	not loaded; nothing to boot out
  move	0	<path>
  bootstrap	5	held (first-install): Bootstrap failed: 5: Input/output error
Try re-running the command as root for richer errors.
  print	1	not loaded: held disabled
  read-back	0
bots: installed <label> at <path>
bots: held disabled (first-install); nothing fires until: bots enable digest
bots: next fire: UNKNOWN
bots: check: ok
```

```text
  enable	0	<label>
  bootstrap	0	<label>
  print	0	<label>
bots: digest no longer disabled
```

```text
digest	daily 02:00	act	the report is filed	-	enabled	streak 0
```

The job fires at 02:00 every day. After each completed run the runtime runs `until_check` in your checkout, and exit 0 records the outcome and switches the bot to `completed`. The `bots routines` row reads left to right as the bot id, its first start, `does`, `until`, the instant the outcome was recorded, the switch and the failure streak. The outcome column reads `-` until the check passes.

Once the report exists, run the bot by hand and watch the switch close:

```bash
bots run digest
bots run digest
bots schedule uninstall digest
```

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: digest run <run-id> completed
bots: digest refused before dispatch (routine-completed)
  bootout	0	<label>
  delete	0	<label>
bots: removed <label>
bots: run folders and run records were left in place
```

**Stops when:** `until_check` exits 0. The run that meets it records the outcome, and every later run is refused `routine-completed` until you enable the bot again. A check that exits non-zero, times out or cannot start writes nothing, so a missing report never switches the bot off.

The other stop is failure. Ten failed runs in a row switch the bot off and raise one item that asks `This bot failed 10 runs in a row. Enable it again?`. A refused run is not a failure, so it never adds to the ten, and a completed run clears the streak. Run `bots enable digest` and the bot is enabled again. The enable also answers the item.

### Recipe 2: A queue worker fed by a script or CI

**Uses:** A `queue` trigger, `bots enqueue` with an event id, the duplicate rule, `bots drain` and the drain job.

**The BOT.md:**

```markdown
---
id: triage
trigger: {kind: queue, name: events}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Read the event in the prompt and write a one-line triage note.
```

**Commands:**

```bash
bots run triage
bots enqueue triage --source ci --event-id build-4812 --prompt "Build 4812 failed on main."
bots enqueue triage --source ci --event-id build-4812 --prompt "Build 4812 failed on main."
bots drain
```

**What you see:**

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: triage run <run-id> completed
bots: enqueued <request-id>
bots: duplicate <request-id>
[executor-audit] child stdout <n> bytes, not echoed
<request-id> ran
```

The first run approves the definition, because a queued run uses only an approved definition. The second `enqueue` is the same event id, so it queues nothing and prints `duplicate` with the id of the request already waiting. `bots drain` claims each request once, runs it and prints one line per request.

A request that arrives while the bot is held by an open question is quarantined rather than replayed, and the drain line reads `<request-id> quarantined: held-needs-you`. Nothing in `bots status` counts quarantined requests, so that line is the only report you get. A run record keeps the request id and no event id, so keep the event id in your own log beside the request id the enqueue printed.

`bots drain` exits 1 when requests remain for the next pass, and prints `bots: <n> request(s) remain in the watched folder for the next pass`. Install the drain job from section 5.5 so a request from CI runs without you.

For a commit instead of an event id, set `"gitHookTrigger": true` in `bots/config.json` and change the trigger line to `trigger: {kind: git-hook}`. The post-commit hook runs the same enqueue on every commit once `bash .skilled/scripts/install-git-hooks.sh` installs it from the repository root. The bots leg stays off until the config key is true.

```bash
bots run triage
bots enqueue --git-commit "$(git rev-parse HEAD)"
bots drain
```

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: triage run <run-id> completed
bots: triage enqueued <request-id>
[executor-audit] child stdout <n> bytes, not echoed
<request-id> ran
```

**Stops when:** the queue is empty. A queue bot has no end condition of its own, so it runs once per request and waits. Remove the drain job with `bots schedule uninstall drain` when you want the queue to stop moving.

### Recipe 3: An approval loop

**Uses:** A `manual` trigger, the `[NEEDS-DECISION]` marker, exit 5 and `bots answer`.

**The BOT.md:**

```markdown
---
id: reviewer
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Check the release notes in notes/release.md.
Before you send them, ask me with a [NEEDS-DECISION] line and wait for my answer.
```

**Commands:**

```bash
bots run reviewer
bots inbox
bots answer <item-id> yes --scope once
bots drain
```

**What you see:**

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: reviewer run <run-id> is waiting on a decision: item <item-id>. See bots inbox.
```

```text
open	<item-id>	reviewer	other	bot	-	created <time>	expires <time>
	<reply>
```

```text
bots: item <item-id> answered; resume request <request-id> enqueued
[executor-audit] child stdout <n> bytes, not echoed
<request-id> ran
```

The run parks at exit 5 and leaves the work it had done in place. The inbox row names the item, the bot, the kind of action it approves, the rung that made the bot ask and the scope granted. The indented line under it is the question the bot asked. `bots answer` records your choice and queues the run that continues from the parked point, and `bots drain` runs it.

You can answer the same item from the Inbox tab of the terminal app, which section 6.4 walks through, or from a linked chat, which section 7 covers. An item answered on another surface stays as it was answered. A different answer sent later from a chat gets the reply `Item <item-id> was already answered at <time> from another surface. Your answer was not recorded.`

**Stops when:** you answer and the resumed run finishes. A run that parks again raises a second item, so one loop can ask several times. `--scope once` grants the one action, and `--scope always` is refused `bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny`.

### Recipe 4: A conversation that learns

**Uses:** `memory: true`, `bots chat`, the `[REMEMBER]` marker, the proposal item and `bots remember`.

**The BOT.md:**

```markdown
---
id: writer
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
memory: true
---
Draft the text you are asked for. When you learn a lasting fact about the team, print it on one line as [REMEMBER] <type> <fact>, where the type is user, general, feedback or reference.
```

**Commands:**

```bash
bots chat writer --message "Draft the Friday update."
bots chat writer --message "Make it shorter."
bots remember "The Friday update goes to the whole team." --bot writer
bots remember --list --bot writer
bots inbox
bots answer <item-id> confirm
```

**What you see:**

```text
· writer · working…
[executor-audit] child stdout <n> bytes, not echoed
writer › <reply>
· writer · working…
[executor-audit] child stdout <n> bytes, not echoed
writer › <reply>
```

```text
bots: entry 1 in <path> (1 of 60 entries, <n> of 3600 bytes)
```

```text
bots: <path> (1 of 60 entries, <n> of 3600 bytes)
	<code>	general	<time>	<user>	bots remember	The Friday update goes to the whole team.
```

```text
open	<item-id>	memory-proposals	post	kind	-	created <time>	expires <time>
	Remember this fact for writer: <reply>
	- confirm
	- reject
```

```text
bots: item <item-id> answered; memory-proposal review recorded
```

A `[REMEMBER] <type> <fact>` line is a proposal and nothing more, and a line with no type word raises no item. The runtime reads the first one in the reply, raises one item per message and writes no fact until you answer `confirm`. The inbox above holds the first of two, because each of the two messages printed the line. The kind and rung columns are read from the fact's own words, so yours may read `other` and `bot`. `bots remember` is the other path: it writes at once under your name and prints the entry count and the byte count against the file's bounds of 60 entries and 3,600 bytes.

`bots remember --list` prints the file, its counts and one tab-separated row per entry: the entry id, its type, the date, who wrote it, the source and the text. `--type` takes `user`, `general`, `feedback` or `reference`, and `--forget <entry-id>` removes one. Leave `--bot` off to write the shared file every bot reads.

**Stops when:** you stop chatting. Each message is one run, so the loop lasts as long as you keep sending. The memory file outlives the conversation, and the next run of the bot reads it.

### Recipe 5: Two bots in a row, chained by your script

**Uses:** Two bots, a file hand-off, a `precheck` gate and one line of shell.

**The BOT.md:**

```markdown
---
id: collect
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Collect this week's merged pull requests into notes/collected.md.
```

```markdown
---
id: writer
trigger: {kind: queue, name: pipeline}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
precheck: test -f notes/collected.md
---
Turn notes/collected.md into the weekly update.
```

**Commands:**

```bash
bots run writer
bots run collect && bots enqueue writer --source pipeline --key "$(date +%F)" && bots drain
```

**What you see:**

```text
bots: writer refused before dispatch (precheck-failed): exit 1
```

The first command exits 4 because the file is not there yet. It still approves the definition, which is all the queued run needs.

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: collect run <run-id> completed
bots: enqueued <request-id>
[executor-audit] child stdout <n> bytes, not echoed
<request-id> ran
```

The file `notes/collected.md` is the hand-off. `collect` writes it, and `writer` reads it. The `precheck` is the gate: when the file is missing, `test -f` exits 1 and the run is refused `bots: writer refused before dispatch (precheck-failed): exit 1` before anything is dispatched. A precheck that prints `[SILENT]` skips the run the same way and records `precheck-silent`.

The chain is one line of your own shell, and the `--key` makes the request idempotent for the day, so a second run of the same script on the same date queues nothing new. In a script, write `node .skilled/bin/bots.cjs` in place of `bots`, because a shell alias does not reach a script.

The chain cannot run from inside a bot. A command run inside a bot run has `SKILLED_BOT_RUN_ID` set, and every verb that would queue or start work is refused:

```bash
SKILLED_BOT_RUN_ID=demo bots enqueue writer --source pipeline --key x
```

```text
bots: child-write-refused
```

**Stops when:** your script ends. Nothing in the runtime holds the two bots together, so the chain runs exactly as often as you run the script. In a script, write `node .skilled/bin/bots.cjs` in place of `bots`, because a shell alias does not reach a script. Put the script on a schedule of its own, or call it from CI, and the pair becomes a loop.

---

## 9. MEMORY, SKILLS AND SECRETS

A run can carry three kinds of extra material: facts you confirmed, skill bodies and one stored secret. This section writes each one, reads it back and names the bound that refuses it.

### 9.1 Memory

`bots remember <fact>` appends one line to the shared memory file, which every bot under your state root reads, whichever repository it belongs to. `--bot <id>` writes that bot's own file instead, and only that bot reads it.

```bash
bots remember "The weekly report goes out on Friday."
bots remember --list
```

```text
bots: entry 1 in <path> (1 of 60 entries, <n> of 3600 bytes)
bots: <path> (1 of 60 entries, <n> of 3600 bytes)
	<code>	general	<time>	<user>	bots remember	The weekly report goes out on Friday.
```

The first line names the entry's position, the file and the counts it leaves. The second read prints the file, its counts and one tab-separated row per entry: the entry id, its type, the date, who wrote it, the source and the text.

One memory file keeps three bounds, and a write past any of them is refused rather than trimmed:

| Bound | Value |
|---|---|
| entries in one file | 60 |
| bytes in one file | 3,600 |
| characters in one fact | 400 |

A fact is collapsed to one line before it is measured, so a run of whitespace counts once. A fact over 400 characters prints `bots: memory-entry-too-long: <n>` and exits 2. A file at either file bound prints `bots: memory-full: <path> (<n> entries, <n> bytes), free a line with bots remember --forget <entry-id>` and exits 4.

The rest of the verb:

- `--type` takes `user`, `general`, `feedback` or `reference`, and defaults to `general`.
- `--forget <entry-id>` removes the entry whose id `--list` printed. An id that matches no entry prints `bots: memory-entry-unknown: <entry-id>` and exits 2.
- `--as <name>` records who wrote the fact. Without it the entry carries your OS user.
- `--list` on a file that does not exist prints `bots: no memory in <path>` and exits 0. A line that does not parse is skipped and counted, and the header adds `, 1 line skipped` or `, <n> lines skipped`.
- A fact that holds a stored secret is refused `bots: memory-secret: <name>` and exits 4, because a memory file reaches a prompt.

`memory: false` in a `BOT.md` keeps both files out of that bot's prompt, the shared one and the bot's own. The files stay on disk, and `bots remember --list` still reads them.

### 9.2 Secrets

A secret is one value stored under one name. A bot names one in `secrets:` and its run reads it from the environment as `SKILLED_BOT_SECRET_<NAME>`, the name upper-cased with each hyphen turned into an underscore.

`bots secret set <name>` reads the value from one piped line, or from a prompt with echo off when you run it at a terminal. It never reads the value from an argument, so the value never enters your shell history or another process's argument list.

```bash
printf '%s\n' "$VALUE" | bots secret set demo --store file
bots secret list
```

```text
bots: secret demo stored (file)
demo file <time> <time>
```

`$VALUE` holds your secret. The value never appears in any output: the set line names the name and the store, and the listing prints the name, the store, when it was created and when it last changed.

`--store` picks where the value lives. `keychain` uses the host's OS keychain, `file` writes a 0600 file under the identity's secrets folder, and with no flag the keychain is used when the host has one and the file otherwise. Without `--store`, a host with a keychain stores the value there and the set line ends `(keychain)`. A host with no keychain program refuses `--store keychain` with `bots: --store keychain: no keychain program on this host` and exits 2.

The rest of the group:

- `bots secret list` with nothing stored prints `bots: no secrets stored` and exits 0.
- `bots secret forget <name>` removes the name from the index and then from both stores. It prints `bots: secret <name> forgotten`, or `bots: secret <name> was not held` when the index never held it.
- A name is lowercase letters, digits and hyphens, at most 64 characters. Anything else prints `bots: secret-name-invalid: <name>` and exits 2.
- An empty value prints `bots: secret-empty: <name>` and exits 2. A value over 16,384 characters prints `bots: secret-too-long: the value is longer than 16384 characters` and exits 2.
- The macOS keychain holds at most 1984 bytes for one value, so a longer one prints `bots: secret-too-long: the keychain holds at most 1984 bytes for one value, use --store file` and exits 2.
- A store that did not keep the value prints `bots: secret-write-dropped: <detail>` and exits 4, and the index is not told otherwise.
- A forget that could not remove a value prints `bots: secret forget: <name> left the index, its <store> value was not removed (<reason>), run forget again` and exits 1.
- Moving a name from one store to the other removes the old value. When that removal fails, the set prints `bots: secret set: <name> stored in <store>, the old <store> value was not removed, run bots secret forget <name> and set it again`.

### 9.3 Skills

`skills:` names skill folders under `.skilled/skills/` of the Skilled tree. Each named `SKILL.md` reaches the prompt whole, inside its own labelled block, and the block names the skill's folder so a relative path in the body resolves against it.

Two byte caps refuse a body by name rather than cut it:

| Bound | Value |
|---|---|
| one `SKILL.md` | 16,384 bytes |
| every body of one list | 20,480 bytes |

A body over the first cap refuses the run `skill-too-large`, and a list that passes the second refuses it `skills-over-budget`, so in practice a bot carries one skill. A name with no `SKILL.md` refuses the run `skill-unknown`, and a repeated name is refused by the checker as `skills-duplicate`.

`bots skill propose <run-id> [--name <skill-name>]` turns one finished run into a draft `SKILL.md` and raises one review item. `--name` defaults to the run's bot id.

```bash
bots skill propose <run-id>
bots answer <item-id> confirm
```

```text
bots: proposal for skill digest written at proposals/<run-id>
bots: item <item-id> answered; skill-proposal review recorded
```

The draft and the record of what it read land in the state root's proposals folder, never in a checkout, because unreviewed content must not land in the repository. The item asks `Propose skill <name>?` and offers `confirm` and `reject`.

The draft is a starting point, not a finished skill. Its `description` reads `Proposed from run <run-id> of bot <bot-id>. Rewrite this line before the skill goes live.`, and its `allowed-tools` is `["Read"]`. Rewrite both before you use it.

A confirmed draft is not installed for you. Move it into `.skilled/skills/<name>/` yourself, so the folder name matches the `name` in its frontmatter.

The refusals on this path:

- `bots: run-record-missing: <run-id>` when no run record holds that id.
- `bots: review-already-exists: <run-id>` when the run already raised an item.
- `bots: --name takes a skill name`, then the usage text and exit 2, when `--name` is not lowercase letters, digits and hyphens.
- `bots: proposal-secret: <name>` when the draft would hold a stored secret.
- `bots: proposal-hidden-character: <code> at line <n>` when the draft holds a character a terminal does not show.
- `bots: proposal-stale: <name>` when you answer an item whose target changed since the proposal read it. The item stays open.

---

## 10. TROUBLESHOOTING

Every row below is a line the CLI prints or an exit code it returns. Find your line in the first column, read what it means, then take the action in the third.

| What you see | What it means | What to do |
|---|---|---|
| `exit 3`, and `bots: <id> run <run-id> failed: recursion-guard (class hub)` | you started the run from inside the same executor CLI, so the guard stopped it before the child could start another | start it from a plain terminal |
| `bots: child-write-refused` | a verb that would start, queue, schedule or answer work was called from inside a bot run | run that verb from your own shell or a script, never from a bot |
| `bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny` | `--scope always` and `--scope conversation` name a stored rule, and no store supplies one | `bots answer <item-id> yes --scope once` |
| `bots: <id> refused before dispatch (definition-missing)` | no `bots/<id>/BOT.md` at the path the run read, or the id is not a safe segment | create `bots/<id>/BOT.md`, or correct the id |
| `bots: <id> refused before dispatch (definition-malformed)` | the file parsed but its `id` is not the folder name, or the frontmatter did not parse | `node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .` |
| `bots: <id> refused before dispatch (definition-unapproved)` | no approval is recorded for the bot, so an unattended run has nothing to trust | `bots run <id>` once by hand |
| `bots: <id> refused before dispatch (definition-drifted)` | `bots/<id>/BOT.md` or `bots/config.json` changed since the approval, and the detail names the file, the approval and its instant | `bots enable <id>`, or `bots run <id>` by hand |
| `bots: <id> refused before dispatch (identity-unknown)` | the repository has no identity, so no state root could be resolved | set `"identity": "owner/name"` in `bots/config.json`, or add an origin remote |
| `bots: <id> refused before dispatch (run-folder-refused)` | the run folder could not be resolved, and the detail reads `skilled-tree-is-worktree` or `run-folder-not-ignored` | point `--skilled-tree` at the main checkout, or add the ignore line |
| `bots: <id> refused before dispatch (disabled)` | `bots disable <id>` was run, or the definition says `enabled: false` | `bots enable <id>` |
| `bots: <id> refused before dispatch (routine-fatigued)` | ten failed runs in a row switched the bot off | `bots enable <id>`, which also answers the item |
| `bots: <id> refused before dispatch (routine-completed)` | the routine's `until_check` exited 0 and recorded the outcome | `bots enable <id>` |
| `bots: <id> refused before dispatch (awaiting-decision-hold)` | an open item holds every later run of the bot, and the detail names the item | `bots answer <item-id> <text>` |
| `bots: <id> refused before dispatch (awaiting-resume-hold)` | an answered item's resume has not run yet, and the detail names the item | `bots drain` |
| `bots: <id> refused before dispatch (needs-you-unreadable)` | an item file does not read and may be this bot's, and the detail names the ids | repair or remove that item file |
| `bots: <id> refused before dispatch (needs-you-unlistable)` | the needs-you folder could not be listed, so an open item of this bot may be in it | check the folder's permissions |
| `bots: <id> refused before dispatch (resume-item-invalid)` | the item a resume names does not read, or its parked prompt does not name the parked tree | `bots inbox`, then answer the item again |
| `bots: <id> refused before dispatch (lease-held)` | another run of the bot holds the lease, and the detail names the pid | wait for that run, or check the pid |
| `bots: <id> refused before dispatch (paused)` | `bots pause <id>` was run | `bots resume <id>` |
| `bots: <id> refused before dispatch (precheck-failed)` | the precheck exited non-zero, was killed or ran past 60 seconds, and the detail reads `exit <n>`, `killed by <signal>` or `timed out after 60000 ms; its process group was ended` | run the `precheck` command by hand in the checkout |
| `bots: <id> refused before dispatch (precheck-silent)` | the precheck printed `[SILENT]`, so the run was skipped on purpose | nothing, the skip is the outcome you asked for |
| `bots: <id> refused before dispatch (posture-refused)` | the executor cannot honor the sandbox class, or the class is not one of the three | change `sandbox` or `runtime` in the `BOT.md` |
| `bots: <id> refused before dispatch (apps-unenforceable)` | `apps` is declared and `isolation` is `shared`, so a filtered config has no tree to narrow | set `isolation: worktree` |
| `bots: <id> refused before dispatch (apps-refused)` | the connector config did not read or write, and the detail names the reason | check `.utcp_config.json` |
| `bots: <id> refused before dispatch (body-secret)` | the body, a memory block, the question, the answer or the request prompt holds a stored secret, and the detail names the block and the secret | remove the literal from that file |
| `bots: <id> refused before dispatch (secret-unknown)` | the name in `secrets:` is not stored, and the detail names the command that stores it | `bots secret set <name>` |
| `bots: <id> refused before dispatch (secret-store-unreadable)` | the vault index or a stored value did not read | check the identity's secrets folder |
| `bots: <id> refused before dispatch (skill-unknown)` | a name in `skills:` has no `SKILL.md` | correct the name in `skills:` |
| `bots: <id> refused before dispatch (skill-unreadable)` | the body exists but did not read, and the detail names the name and the error code | check the file's permissions |
| `bots: <id> refused before dispatch (skill-too-large)` | one body is over 16,384 bytes, and the detail names the byte count | shorten the body |
| `bots: <id> refused before dispatch (skills-over-budget)` | the list passes 20,480 bytes, and the detail names the count it reached | carry one skill |
| `bots: <id> refused before dispatch (skill-changed)` | a body differs from the digest the install or the last approved run pinned | `bots run <id>` by hand, or `bots enable <id>` |
| `bots: <id> refused before dispatch (prompt-over-budget)` | the composed prompt is over its character bound, and the detail names the block and the count | shorten the body, drop a skill or shorten the request prompt |
| `bots: <id> refused before dispatch (read-only-unconfined)` | a read-only OpenCode child would run a write action the repository's config does not deny | change the repository's OpenCode config |
| `bots: <id> refused before dispatch (result-ledger-unbound)` | the result ledger could not be opened, and the detail names the reason | check the state root's authority folder |
| `bots: <id> refused before dispatch (worktree-refused)` | the worktree could not be made and nothing was kept, and the detail names the reason | check the worktree base in `bots/config.json` |
| `bots: <id> refused before dispatch (worktree-setup-failed)` | the worktree was half made and kept, and the detail names the reason | reclaim the kept tree with the worktree reaper that [README.md](./README.md) describes |
| `bots: <id> refused before dispatch (parked-worktree-missing)` | the tree a parked run kept is gone, or was not kept for its answer | answer the item again, or remove it |
| `bots: <id> refused before dispatch (resume-posture-changed)` | the isolation a resume would run differs from the parked run's, and the detail says which way | put `isolation` back, or run the bot by hand |
| `bots: <id> refused before dispatch (schedule-stale)` | the fired slot could not be accounted, and the detail names the reason | `bots schedule install <id>` again |
| `bots: channel-roster-missing: add an owner first` | `bots channel link` found no roster, so there is nobody to link the chat to | `bots channel roster add <name> --role owner` |
| `bots: channel-roster-owner: <name> is the owner` | you tried to remove the owner, and a roster with no owner has nobody to hand the host to | add another owner first, or leave the owner alone |
| `bots: answer-not-approver: <name>` | `--as` named someone the roster does not hold | `bots channel roster add <name>` |
| `bots: channel-listening: held by pid <pid>` | a listener already holds that channel, and two pollers on one channel draw a conflict | stop the other listener |
| `bots: channel-daemon-unreachable: <detail>` | the local `signal-cli` daemon is not up at the fixed address the transport reads | `signal-cli daemon --http 127.0.0.1:8080` |
| `bots: channel-unlinked: <channel>:<conversation>` | the chat is not linked, so the send has nowhere to go | `bots channel link <channel>` |
| `bots: channel-send-secret: the text holds a literal of <kind> <name>` | the text you asked to send holds a stored secret | remove the value from the text |
| `bots: secret-name-invalid: a whatsapp secret name is at most 48 characters` | the channel's secret name plus its longest suffix passes 64 characters | `bots channel link whatsapp --secret <shorter-name>` |

---

## 11. FAQ

### 11.1 Can one bot start another?

No. Every verb that would start, queue, schedule or answer work is refused inside a run with `bots: child-write-refused` and exit 2, so a bot cannot start a second bot. The bar reads the run marker in the child's environment. It stops the ordinary case and is not an authentication, so do not treat it as a security boundary. Chain them from your own script instead, the way Recipe 5 does: one bot writes a file, the next bot's `precheck` gates on that file, and one line of shell runs both. The chain runs exactly as often as you run the script.

### 11.2 Why did my scheduled bot not run after I edited it?

The run was refused `bots: <id> refused before dispatch (definition-drifted)`, because `bots/<id>/BOT.md` or `bots/config.json` changed since the approval the bot's unattended runs rely on. The refusal line names the file that changed, the approval it broke and that approval's instant. A new approval clears it, and one is written by `bots run <id>` by hand, by `bots enable <id>` or by `bots schedule install <id>`. Read the change first, then run one of those three.

### 11.3 Why does a run stop at exit 5?

Exit 5 means the run parked on a question instead of finishing, and the line it printed names the item. The bot holds every later run until you answer that item, and `bots answer <item-id> <text>` records your choice and queues the run that continues from the parked point. `bots drain` then runs that queued request. A run that parks again raises a second item, so one loop can ask several times.

### 11.4 Why was my answer refused?

Each refusal names itself. `bots: answer-not-approver: <name>` means the roster does not name you, `bots: item-expired: expired at <time>` means the item lapsed, and `bots: item-answered-differently: answered at <time>` means the item already holds another text or another scope. `bots: answer-secret: the answer holds a literal of <kind> <name>` means your text holds a stored secret, so remove the value and answer again.

### 11.5 Why is a fact I stored not in the prompt?

Two reasons. A `BOT.md` with `memory: false` keeps both memory files out of that bot's prompt, so the fact stays on disk and never reaches a run. A resumed run re-sends the parked prompt exactly as it was, so a fact you store while a run waits on an answer reaches the next fresh run and not the resumed one. `bots remember --list` shows what the file holds either way.

### 11.6 How do I stop a bot for good?

`bots disable <id>` stops every run of the bot and its installed schedule too, and the switch is read before the lease, so a disabled bot never starts. `bots schedule uninstall <id>` removes the launchd job and leaves the run folders and run records in place. Do both when you want the bot out of your day, because the disable stops a hand-typed run and the uninstall stops the schedule. `bots enable <id>` lifts the disable if you change your mind.

### 11.7 Why does a message from a chat not start a run at once?

A message from a linked chat queues one run request and stops there. Only the terminal transport drains its own chat runs, so a request from any other chat waits for `bots drain` or for the drain job that `bots schedule install drain` writes. Install that job and run `bots enable drain` once, and a new request wakes it within a minute.

---

## 12. RELATED DOCUMENTS

- [INSTALL-GUIDE.md](./INSTALL-GUIDE.md) sets the runtime up, builds the terminal screen and checks the install.
- [README.md](./README.md) is the folder's front door and names the four modes.
- [assets/bot-template.txt](./assets/bot-template.txt) is the `BOT.md` template with every key and its default.
- [skilled-bot-creation/SKILL.md](./skilled-bot-creation/SKILL.md) writes or edits a `BOT.md` from that template.
- [skilled-bot-execution/SKILL.md](./skilled-bot-execution/SKILL.md) starts a run, queues or drains a request and answers a needs-you item.
- [skilled-bot-scheduling/SKILL.md](./skilled-bot-scheduling/SKILL.md) installs or removes a schedule and enables, disables, pauses or resumes a bot.
- [skilled-bot-status/SKILL.md](./skilled-bot-status/SKILL.md) reads installed bots, last runs, deliveries, activity, routines and needs-you items.
- [feature-catalog/feature-catalog.md](./feature-catalog/feature-catalog.md) lists every feature with the file that backs it.

From an AI assistant, the four commands `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status` run the four modes for you.
