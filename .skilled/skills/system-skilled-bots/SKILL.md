---
name: system-skilled-bots
description: "Parent hub for four bot modes: create, run, schedule and status of file-defined headless bots. Routes by workflowMode through mode-registry.json."
allowed-tools: [Read, Write, Edit, Bash, Grep, Glob]
version: 1.0.0.0
metadata:
  family: system
---

<!-- Keywords: system-skilled-bots, mode-registry, hub-router, workflowMode, packetKind, skilled-bot-creation, skilled-bot-execution, skilled-bot-scheduling, skilled-bot-status, headless-bot, bot-md, bots-cli, launchd, bots chat, bots channel, bots remember, bots skill propose, bots activity, bots routines, bots ui, vault, memory, routines -->

# Skilled Bots Hub (system-skilled-bots)

One skill, four bot modes, one advisor identity. A bot is a `BOT.md` file under a repository's `bots/` folder, run headless by hand, on a launchd schedule or from a queued request. The hub reads `hub-router.json` to resolve a `workflowMode` and delegates through `mode-registry.json`. It holds no per-mode logic: each mode keeps its contract in its own packet, and the runtime under `runtime/` holds every rule the modes call.

**Version authority.** This file's `version` matches the newest entry under `changelog/`. The hub metadata files carry the same value.

---

## 1. WHEN TO USE

Use this hub for a request about a file-defined bot: writing one, running one, putting one on a schedule or reading what the bots did. This table lists all 4 mode packets.

| Mode | Use it for | Packet | Command |
|------|------------|--------|---------|
| **skilled-bot-creation** | Write or edit a `BOT.md` from the shipped template or a recipe. The check runs under `/doctor:bots` | `skilled-bot-creation/` | `/bots:create` |
| **skilled-bot-execution** | Run a bot, queue a run, drain the queue or answer a needs-you item, plus `bots chat`, `bots channel`, `bots remember` and `bots skill propose` | `skilled-bot-execution/` | `/bots:run` |
| **skilled-bot-scheduling** | Preview, install or remove a bot's launchd schedule or one bot channel's listener job, and pause, resume, enable or disable a bot | `skilled-bot-scheduling/` | `/bots:schedule` |
| **skilled-bot-status** | Read installed bots, last runs, deliveries and the needs-you inbox, plus `bots activity`, `bots routines` and the `bots ui` screen | `skilled-bot-status/` | `/bots:status` |

`bots inbox` belongs to status and `bots answer` belongs to run. Neither has a mode of its own.

`bots chat` belongs to run as well. Each message it sends is one bot run, and the thread is kept in a conversation file under the state root.

`bots channel` belongs to run as well. It links a chat on Telegram, Slack, Signal or WhatsApp to a roster member, so a needs-you item is answered from the chat where it was asked, and `bots channel setup <channel>` takes one channel from nothing to that linked chat. `bots setup` is the command to run first: it takes a whole repository from nothing to a first bot and the drain job, then offers the terminal screen and each channel, every change after a typed yes.

`bots ui` belongs to status too. It opens the terminal screen, a live status surface over the same reads that can also answer a needs-you item.

`bots schedule install listen:<channel>` belongs to schedule. It installs a kept-alive job that runs `bots channel listen <channel>` for one bot channel, and `bots status` prints one `listener` line per configured channel. `bots schedule install daemon:signal` and `bots schedule install tunnel:whatsapp` install the Signal daemon and the WhatsApp tunnel, and `bots enable`, `bots disable` and `bots schedule uninstall` take those ids too.

### When NOT to Use

- A request that never names a bot, such as running tests, scheduling a meeting or reading a build status. Those belong to other skills.
- Checking a repository's bot definitions as a doctor task. Use `/doctor:bots`, which runs the definition checker read-only. `bots workflow check` runs the same checker and prints only the workflow file lines.
- Changing the bots runtime itself. That is code work under `runtime/`, not a mode of this hub.

---

## 2. SMART ROUTING

`hub-router.json` scores the request against its vocabulary classes. It then selects one `workflowMode`, an ordered bundle or a defer outcome. `mode-registry.json` maps that mode to its packet folder. The root [`ROUTER.md`](./ROUTER.md) holds the hub's routing directive and its fallback checklist, so read it before selecting a packet.

Every signal is anchored on the word bot or the bot-only term needs-you, because bare verbs like run, schedule and status also name unrelated work, and a noun that names no bot, such as messaging channel or skill proposal, would capture requests this hub cannot serve. A bot request that names no mode defers: ask which mode the reader means, using the table above.

---

## 3. HOW IT WORKS

### Terms

- **`workflowMode`**: the public mode key the hub resolves to one bot packet.
- **`packetKind`**: the axis a mode sits on. Every mode here is `workflow`.
- **`backendKind`**: which backend runs the mode. `template-scaffold` for create, `bots-cli` for the three modes that run a verb of `.skilled/bin/bots.cjs`.
- **advisor routing class**: how the advisor finds a mode. Every mode here is `metadata`, so the advisor routes this hub and the hub picks the mode.
- **needs-you item**: a question a run parked for the operator. Status lists it, and run answers it.
- **`defer`**: the outcome that asks for disambiguation when a bot request names no mode.

### Layout

```text
system-skilled-bots/
  SKILL.md
  README.md
  mode-registry.json
  hub-router.json
  ROUTER.md
  description.json
  graph-metadata.json
  leaf-manifest.json
  changelog/
  manual-testing-playbook/
  feature-catalog/  the current-state feature inventory
  benchmark/
  shared/
  assets/          the BOT.md template
  scripts/         the definition checker
  runtime/         the bots runtime and its tests
  skilled-bot-creation/
  skilled-bot-execution/
  skilled-bot-scheduling/
  skilled-bot-status/
```

### Companion metadata

- `mode-registry.json` owns the workflow mode, packet kind, backend kind, tool surface, packet identity, aliases and advisor routing class.
- `hub-router.json` owns stage-one policy, signals, vocabulary classes and tie-break order.
- `ROUTER.md` owns the hub routing directive and the stage-two maps that pick the selected mode's leaves.
- `description.json` and the single hub `graph-metadata.json` provide advisor discovery without a second identity for any mode.
- `leaf-manifest.json` is generated from packet resources. Never hand-edit it.

---

## 4. RULES

### ALWAYS

- Resolve packets through `mode-registry.json`. Packet roots are never hardcoded in routing logic.
- Keep this hub thin. Command and runtime behavior belongs in the packet and in `runtime/`.
- Keep registry modes and router signal keys bidirectionally aligned.
- Replay a real prompt through both routing stages, and each alias against an out-of-domain phrase, whenever aliases or signal classes change.

### NEVER

- Never add a second packet array or a second advisor identity for a hub member.
- Never anchor an alias on a bare verb such as run, schedule or status.
- Never restate a runtime rule here. The runtime owns every field rule, path and default.

### ESCALATE IF

- A new bot verb fits none of the four modes.
- Registry modes, stage-one signals or generated manifest entries disagree.
- A mode needs a tool its `toolSurface` does not grant.

---

## 5. REFERENCES

- [`mode-registry.json`](mode-registry.json): canonical mode identity and tool surface.
- [`hub-router.json`](hub-router.json): stage-one policy and signal classes.
- [`ROUTER.md`](ROUTER.md): the hub routing directive and its fallback checklist.
- [`README.md`](README.md): operator-facing hub overview.
- [`INSTALL-GUIDE.md`](INSTALL-GUIDE.md): the install steps and their checks.
- [`USER-GUIDE.md`](USER-GUIDE.md): how to use the CLI, the terminal app, the messaging clients and bot workflows.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) and [`assets/architecture-map.html`](assets/architecture-map.html): how every part connects, as built and as planned, with the HTML system map.
- [`feature-catalog/feature-catalog.md`](feature-catalog/feature-catalog.md): current-state feature inventory.
- [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md): the adapted third-party sources and their licences.

The `.skilled/skills/system-skilled-bots/runtime/bots-tui` Rust crate is written and reviewed against `sk-code` through its [`sk-code-skilled`](../sk-code/sk-code-skilled/SKILL.md) surface, whose Rust set lives in [`references/rust/`](../sk-code/sk-code-skilled/references/rust/) and [`assets/checklists/rust-checklist/`](../sk-code/sk-code-skilled/assets/checklists/rust-checklist/). That set holds no rendering or terminal-state rules for ratatui or crossterm yet, so read [`skilled-bot-status/references/terminal-screen.md`](skilled-bot-status/references/terminal-screen.md) for how the screen draws and holds its state.
