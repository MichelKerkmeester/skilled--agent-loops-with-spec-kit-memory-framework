---
title: "skilled-bot-scheduling"
description: "Schedule mode of system-skilled-bots: install or remove a cron bot's launchd schedule, and enable, disable, pause or resume a bot."
version: 1.0.9.0
---

# skilled-bot-scheduling

> The schedule mode of `system-skilled-bots`. It prints a cron bot's next fire times, installs its launchd schedule, or its systemd user units on Linux, held disabled, lifts or sets the holds on a bot, and removes a schedule, all through `.skilled/bin/bots.cjs`.

---

## 1. OVERVIEW

The schedule mode decides when a bot may fire. A cron bot runs from a launchd agent, or systemd user units on Linux, that only the installer writes, and a first install is always held disabled, so nothing fires until the operator lifts the hold. The table names what it covers and what it hands to the sibling modes.

| Aspect | What it gives you |
|---|---|
| **Use it for** | A request to put a cron bot on its schedule, to install the queue-drain job, to keep one bot channel's listener alive or to keep the Signal daemon or the WhatsApp tunnel alive. A request to preview the next fire times of a cron bot's schedule. A request to enable, disable, pause or resume a bot. A request to remove a bot's schedule |
| **Command** | `/bots:schedule` |
| **Tools** | Read, Bash, Grep, Glob. Bash runs only the `bots.cjs` schedule verbs |
| **Hands off** | Running a bot, which the run mode owns. Reading whether a schedule is installed, which the status mode owns |

Every schedule request reaches this mode through the hub's `skilled-bot-scheduling` signal, or through `/bots:schedule`. The mode holds no routing logic of its own, and its `ROUTER.md` selects the one lifecycle reference it loads.

---

## 2. VERBS

Each verb takes `--repo <path>` for the consumer checkout. `bots schedule install` also takes `--full-access`.

```text
bots schedule preview <id> --repo <path>
bots schedule install <id> --repo <path> [--full-access]
bots schedule install intake:<provider> --repo <path> [--port <n>]
bots enable <id> --repo <path>
bots disable <id> --repo <path>
bots pause <id> --repo <path>
bots resume <id> --repo <path>
bots schedule uninstall <id> --repo <path>
```

`bots schedule preview` prints the phrase, the cron, the local zone and the next five fire times of a cron start and writes nothing. It refuses `schedule-not-cron` at exit 4 for a start that is not cron, and for the id `drain`. `bots schedule install` installs a cron bot's schedule held disabled. The id `drain` installs the repository's queue-drain job. The id `listen:<channel>` installs a kept-alive listener job that runs `bots channel listen <channel>`, held disabled on its first install the same way, and `bots enable`, `bots disable` and `bots schedule uninstall` take the same id. Any other channel name is refused `listen-channel-invalid`. The id `daemon:signal` installs the Signal daemon job, which runs `signal-cli daemon --http 127.0.0.1:8080` with no account flag, and the id `tunnel:whatsapp` installs the WhatsApp tunnel job, the named `skilled-bots` tunnel by default and a quick tunnel on request, and both take the enable, disable and uninstall verbs too. A plain install of either pins the host tool found on PATH, and an install with no tool, or a tunnel with no recorded kind, is refused `tool-path-invalid` or `tunnel-kind-invalid` and names `bots channel setup <channel>`. `--full-access` is the only way a definition's `danger-full-access` sandbox is honored, because without it the installer caps that sandbox to `workspace-write`. The flag needs a tty, and `bots schedule uninstall` and `bots schedule preview` refuse it. `bots enable` lifts a disable and rechecks an installed schedule. `bots disable` stops every run of a bot until it is enabled. `bots pause` and `bots resume` hold and release a bot's runs after the lease. `bots schedule uninstall` removes a schedule and sweeps this repository's orphaned ones.

---

## 3. SAFETY

Installing writes a launchd agent into the user's `~/Library/LaunchAgents` and loads it, or on Linux writes systemd user units and loads them with `systemctl --user`. Confirm the bot id and the repository before an install, and never write a plist or call launchctl by hand, because only the installer does that. Never enable a schedule the operator has not asked to enable.

After any verb, read `bots status` and report the bot's row. An install whose recorded runner path no longer resolves shows as needing reinstall, and that row is the signal to escalate rather than retry.

---

## 4. HOW TO USE

1. Confirm the bot id and the repository.
2. Run the one verb the request names, with `--repo <path>`. Add `--full-access` to an install that must keep a declared `danger-full-access` sandbox.
3. Read `bots status` afterwards and report the bot's row.
4. Name the next step: a first install needs `bots enable` before anything fires.

---

## 5. FILES

- `SKILL.md`: the schedule workflow, its rules and its success criteria.
- `ROUTER.md`: the packet machine router.
- `references/schedule-lifecycle.md`: the schedule verbs and their contract.
- `changelog/`: release notes for this packet.

---

## 6. VERIFICATION

The hub's structural gate verifies the packet's shape:

```bash
node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots
```

The run passes when it ends with `OK: parent-skill-check`. A routing replay with a real schedule request confirms the hub selects this mode, because the structural gate asserts presence and never reachability.

---

## 7. RELATED

- [`SKILL.md`](./SKILL.md): the schedule workflow, its rules and its success criteria.
- [`ROUTER.md`](./ROUTER.md): this packet's machine router.
- [`references/schedule-lifecycle.md`](./references/schedule-lifecycle.md): the schedule verbs and their contract.
- [`../README.md`](../README.md): the hub overview with all four modes.
- [`../mode-registry.json`](../mode-registry.json): the packet registration this mode resolves through.
