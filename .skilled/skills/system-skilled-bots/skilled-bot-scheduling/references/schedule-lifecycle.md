---
title: "Bot Schedules: Install, Enable, Pause and Uninstall"
description: "How a cron bot's launchd schedule is installed held disabled, enabled, paused, resumed and removed through the bots CLI."
trigger_phrases:
  - "schedule a bot"
  - "pause the bot"
  - "bot schedule lifecycle"
importance_tier: normal
contextType: reference
version: 1.0.13.0
---

# Bot Schedules: Install, Enable, Pause and Uninstall

A cron bot runs from a launchd agent that only the installer writes. This reference names the verbs that preview, install, hold and remove it.

---

## 1. OVERVIEW

### Purpose

Give the schedule mode the lifecycle of a scheduled bot, from a held install to its removal, so no schedule fires before the operator lifts the hold.

### When to Use

- Previewing a schedule's next fire times before it is installed.
- Installing a cron bot's schedule, the repository's queue-drain job, one bot channel's kept-alive listener job, one provider's event intake job, the Signal daemon job or the WhatsApp tunnel job.
- Enabling, disabling, pausing or resuming a bot.
- Removing a schedule and sweeping orphaned ones.

---

## 2. LIFECYCLE

| Verb | Does |
|------|------|
| `bots schedule preview <id>` | Prints the phrase, the cron, the local zone and the next five fire times of a cron start, reading only. A start that is not cron, and the id `drain`, are refused `schedule-not-cron` at exit 4, and nothing is written. A routine with several cron starts previews the merged slots of all of them, and the phrase names each start joined by and |
| `bots schedule install <id> [--full-access] [--port <n>] [--team <id>]` | Installs a cron bot's schedule, held disabled until `bots enable`, and approves the bot's current `BOT.md` and `bots/config.json` for its unattended runs. `--full-access` is the only way a definition's `danger-full-access` sandbox is honored. Without it the installer caps that sandbox to `workspace-write`, and the flag needs a tty. The id `drain` installs this repository's queue-drain job. The id `listen:<channel>` installs a kept-alive listener job that runs `bots channel listen <channel>`, for channel telegram, slack, signal or whatsapp, and its first install is held disabled the same way. Any other channel name is refused `listen-channel-invalid` at exit 4. The id `intake:<provider>` installs a kept-alive webhook listener job that runs `bots intake listen <provider>`, for provider clickup, github or linear, and its first install is held disabled the same way. Any other provider is refused `intake-provider-invalid` at exit 4. `--port` names the port it binds, from 1024 to 65535, and is refused with exit 2 on any other id. `--team` names the ClickUp team an `intake:clickup` job polls, 1 to 20 digits, and is refused `intake-poll-team-invalid` with exit 2 on any other id. A clickup intake installed with no team while a bot holds a cron start beside its clickup event start is refused `intake-poll-team-invalid` with exit 4. The id `daemon:signal` installs the Signal daemon job, which runs `signal-cli daemon --http 127.0.0.1:8080` with no account flag, and the id `tunnel:whatsapp` installs the WhatsApp tunnel job, the named `skilled-bots` tunnel by default and a quick tunnel on request, and any other channel name there is refused `daemon-channel-invalid` or `tunnel-channel-invalid`. A plain install of either pins the host tool found on PATH, and an install with no tool, or a tunnel with no recorded kind, is refused `tool-path-invalid` or `tunnel-kind-invalid` and names `bots channel setup <channel>` |
| `bots enable <id>` | Lifts a disable and clears the `completed` switch that a routine's until check sets, so a bot that reached its outcome runs again. It approves the bot's current `BOT.md` and `bots/config.json`, with or without a schedule. For an installed schedule it rechecks the schedule and lets it fire. On `listen:<channel>`, `intake:<provider>`, `daemon:signal` and `tunnel:whatsapp` it lifts the hold on that job, which has no definition to approve |
| `bots disable <id>` | Stops every run of a bot until enabled, and its installed schedule. On `listen:<channel>`, `intake:<provider>`, `daemon:signal` and `tunnel:whatsapp` it stops that job |
| `bots pause <id>` | Holds a bot's runs after the lease until resumed |
| `bots resume <id>` | Lifts a pause. It is not the resume of a parked run, which `bots answer` queues |
| `bots schedule uninstall <id>` | Removes a schedule and sweeps this repository's orphaned ones. On `listen:<channel>`, `intake:<provider>`, `daemon:signal` and `tunnel:whatsapp` it removes that job |

Each verb takes `--repo <path>` for the consumer checkout.

---

## 3. SAFETY

Installing writes a launchd agent into the user's `~/Library/LaunchAgents` and loads it on macOS, and a systemd user service and timer loaded with `systemctl --user` on Linux. A first install is always held disabled, so nothing fires until `bots enable`. Confirm the bot id and the repository before installing, and read `bots status` afterwards: an install whose recorded runner path no longer resolves shows as needing reinstall.

A channel listener's job is labelled `com.skilled.bots.<identity key>.listen-<channel>` and its install record sits at `installs/listen.<channel>.json`, so a bot's uninstall sweep never takes it for a bot's job. It runs `bots channel listen <channel>`, starts at login and restarts after any exit, with at least 60 seconds between starts. `bots status` prints each configured channel's listener line, and the terminal screen draws `listener down: <channels>` when one is down.

An event intake job follows the same rule. Its label ends `.intake-<provider>`, its install record sits at `installs/intake.<provider>.json`, and it runs `bots intake listen <provider>` on 127.0.0.1, port 47800 by default, with the signing secret read from the vault under `<provider>-webhook` by default. The job file holds no secret value, and `bots status` draws no bot row for it. Each installed intake job binds its own port. `bots schedule install intake:<provider> --port <n>` takes a whole number from 1024 to 65535, a reinstall with no `--port` keeps the port its record holds and a first install with none binds 47800. A port another installed intake job in the same state root already holds is refused `intake-port-taken`, naming that job, with exit 4. Ports 8080 and 8787 belong to the Signal daemon and the WhatsApp listener, so an install that names either is refused `intake-port-taken` the same way. A port out of range, or `--port` on any other id, is refused with exit 2. With `--team <id>` the clickup job also runs a poll pass on each slot of every bot's poll start, the cron start beside its clickup event start. A reinstall with no `--team` keeps the team its record holds, the job passes it as `--team` and the ClickUp token stays in the vault under `clickup-api`, never in the job file. A pass that fails logs `bots: intake clickup poll refused <reason>` and the next slot polls again.

The Signal daemon job and the WhatsApp tunnel job follow the same rule. Their labels end `.daemon-signal` and `.tunnel-whatsapp`, their records sit at `installs/daemon.signal.json` and `installs/tunnel.whatsapp.json`, and each record names the agent `daemon` or `tunnel` and pins its host tool's absolute path, because launchd starts a job with a bare PATH.

A scheduled or queued run uses only the `BOT.md` and `bots/config.json` an operator approved. After either file changes it is refused as `definition-drifted` until the change is reviewed and approved again with `bots enable <id>` or a hand-typed `bots run <id>`. Enabling therefore approves whatever the files say now, so read them first.

Every job file pins the state root and identity it was installed under, and a bot's job file carries the marker that lets it pass `--schedule-index`. A job file installed before those values existed exits 2 at every fire. Run `bots schedule install <id>` again to rewrite it. A reinstall records the full-access grant from the command line it is given, so reinstall a bot that was installed with `--full-access` with the flag again. Without it the record drops the grant and the bot's `danger-full-access` sandbox is capped to `workspace-write`.
