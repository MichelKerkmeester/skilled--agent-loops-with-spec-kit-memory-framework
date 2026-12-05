---
title: "system-skilled-bots"
description: "Parent hub for four bot modes: create, run, schedule and status of file-defined headless bots, routed by workflowMode through mode-registry.json."
trigger_phrases:
  - "system-skilled-bots"
  - "skilled bots hub"
  - "headless bots"
version: 1.0.19.0
---

# system-skilled-bots

> One advisor identity, four bot modes and one routing table that sends each bot request to the mode that owns it.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What it delivers |
|---|---|
| **Use it for** | File-defined headless bots: writing a `BOT.md`, running a bot, putting it on a launchd schedule and reading what it did and what it needs. The runtime also ships the terminal screen, routines, the activity report, shared and per-bot memory, the vault, per-bot apps, per-bot skills, skill proposals, conversations and the messaging channels |
| **Invoke with** | A request that names a bot, or `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status` |
| **Routes to** | Four workflow packets through `mode-registry.json` and `hub-router.json` |
| **Produces** | The selected mode's result, or a disambiguation question when the request names no mode |

### What It Does

A bot is one `BOT.md` under a repository's `bots/` folder. The runtime under `runtime/` runs it by hand, from a launchd schedule or from a queued request, and keeps every piece of control state outside the consumer checkout. This hub is the route into that runtime: `hub-router.json` scores the request and picks one mode, and `mode-registry.json` maps that mode to its packet folder. The hub itself holds no per-mode logic.

A bot whose isolation is `worktree` runs in a numbered sk-git worktree. A tree the run keeps, for a needs-you answer or after a failed setup, stays until someone reclaims it: run `.skilled/bin/worktree-reaper.sh --numbered` by hand, which removes the numbered trees its own rules allow. No schedule runs the reaper.

Every routing signal names a bot or the bot-only term needs-you, so a request to run tests, schedule a meeting or read a build status never reaches the hub.

The runtime ships more than the four verbs the modes are named for. Each surface below belongs to one mode, and that mode's packet holds its contract, apart from the vault, which no mode runs.

- **Status** opens the terminal screen with `bots ui`, a live surface over the same reads that can also answer a needs-you item. The [screen captures](./assets/screenshots/terminal-screen/index.md) show every state of it as the app draws today. The [component reference](./assets/screenshots/components/index.md) names each visual part of the screen with its file, states and style roles.
- **Status** reads the activity report with `bots activity`, which groups every bot as needs you, working, scheduled, done, stopped, failed or recurring.
- **Status** lists routines with `bots routines`: each bot's purpose, its start, what it does, its outcome, the switch it reads as, its failure streak and, under `--json`, its next fire, last run, last fire and missed slots.
- **Runs** lists every run record newest first with `bots runs`, its bot, exit, duration and cost, a read that writes nothing.
- **Run** writes memory with `bots remember`, one fact at a time to the shared file or to a bot's own.
- **Run** turns a finished run into a skill proposal with `bots skill propose`, a draft `SKILL.md` the operator confirms or rejects through one needs-you item.
- **Run** keeps a conversation with `bots chat`, one append-only file per thread, where each message is one run.
- **Run** links a chat with `bots channel` on Telegram, Slack, Signal or WhatsApp, so a needs-you item is answered from the chat where it was asked. `bots channel setup <channel>` runs every step of that setup, and `bots channel listen` also runs a terminal transport, which answers items without a link. `bots setup` is the command to run first: it takes a whole repository from nothing to a first bot and the drain job, then offers the terminal screen and each channel, every change after a typed yes.
- **Schedule** keeps a channel's listener alive with `bots schedule install listen:<channel>`, a job held disabled until `bots enable listen:<channel>`. `daemon:signal` and `tunnel:whatsapp` install the Signal daemon and the WhatsApp tunnel the same way.
- **Create** declares per-bot apps in the `apps` field, so a run reaches only the connector servers the bot names.
- **Create** names skill folders in the `skills` field, and each one's `SKILL.md` reaches the bot prompt whole, inside its own labelled block.
- **Create** names a vault entry in the `secrets` field. The operator runs `bots secret set`, `bots secret list` and `bots secret forget` directly in a terminal, because `set` reads the value from a prompt with echo off, and no mode or command runs them.

---

## 2. MODES AND PACKETS

| Packet | Kind | Use it for | Pointer |
|---|---|---|---|
| `skilled-bot-creation/` | workflow | Write or edit a `BOT.md` from the template or a recipe, including its routine block, its `apps` list, its `skills` list and its `secrets` names. The check runs under `/doctor:bots` | [`README.md`](./skilled-bot-creation/README.md) |
| `skilled-bot-execution/` | workflow | Run a bot, queue or drain runs, answer a needs-you item, write memory, propose a skill, hold a conversation and set up or link a chat channel | [`README.md`](./skilled-bot-execution/README.md) |
| `skilled-bot-scheduling/` | workflow | Preview, install or remove a schedule, and enable, disable, pause or resume a bot | [`README.md`](./skilled-bot-scheduling/README.md) |
| `skilled-bot-status/` | workflow | Read status, the activity report, routines, last runs, deliveries and the needs-you inbox, then open the terminal screen | [`README.md`](./skilled-bot-status/README.md) |

The tie-break order is status, create, schedule, then run, so a request that names two modes reads before it acts.

---

## 3. NAVIGATION

| File | What it holds | Why it matters |
|---|---|---|
| [`mode-registry.json`](./mode-registry.json) | The single source of truth for every mode | Resolve which packet owns a request |
| [`hub-router.json`](./hub-router.json) | Stage-one signals, vocabulary and tie-break order | See how a request scores against each mode |
| [`ROUTER.md`](./ROUTER.md) | Stage-two intent and resource maps | See which leaves a selected mode loads |
| [`leaf-manifest.json`](./leaf-manifest.json) | The generated inventory of routed leaves | Find the reference files a mode loads |
| [`assets/bot-template.txt`](./assets/bot-template.txt) | The `BOT.md` template | Start a new bot from it |
| [`INSTALL-GUIDE.md`](./INSTALL-GUIDE.md) | The install steps, each with its check | Set the runtime up on a new machine |
| [`USER-GUIDE.md`](./USER-GUIDE.md) | Task-led help for the CLI, the terminal app, the messaging clients and bot workflows | Learn how to use the bots day to day |
| [`ARCHITECTURE.md`](./ARCHITECTURE.md) and [`assets/architecture-map.html`](./assets/architecture-map.html) | How every part of the bots connects, as built and as planned, in ASCII diagrams and one HTML system map | See where behavior lives and what a change touches |
| [`scripts/bot-check.cjs`](./scripts/bot-check.cjs) | The read-only definition checker | Prove a `bots/` folder and its workflow files before anything installs it |
| [`feature-catalog/feature-catalog.md`](./feature-catalog/feature-catalog.md) | The current-state feature inventory with source and test anchors | Find which module and test back a bot capability |
| [`THIRD_PARTY_NOTICES.md`](./THIRD_PARTY_NOTICES.md) | Every file in this skill that lifts code or rules from a third-party project, with its source path, its licence and what changed | Check what is lifted and under which licence before you reuse or redistribute it |

### Code standards

The `.skilled/skills/system-skilled-bots/runtime/bots-tui` Rust crate is written and reviewed against `sk-code` through its `sk-code-skilled` surface, so its rules are [`references/rust/`](../sk-code/sk-code-skilled/references/rust/) and [`assets/checklists/rust-checklist/`](../sk-code/sk-code-skilled/assets/checklists/rust-checklist/). That surface holds no rendering or terminal-state rules for ratatui or crossterm yet, so read [`skilled-bot-status/references/terminal-screen.md`](skilled-bot-status/references/terminal-screen.md) for how the screen draws and holds its state.

---

## 4. CHANGELOG

Releases live in `changelog/` with one file per release, named `v[version].md`.

| Release | Entry |
|---|---|
| 1.0.0.0 | [`changelog/v1.0.0.0.md`](./changelog/v1.0.0.0.md) |

---

## 5. VERIFICATION

Run the parent-skill check on the hub and read the subject line before the verdict:

```bash
node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots
```

The run passes when it ends with `OK: parent-skill-check`. Then replay a real bot request through both routing stages, because the check asserts presence and never reachability.
