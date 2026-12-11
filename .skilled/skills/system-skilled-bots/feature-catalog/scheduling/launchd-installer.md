---
title: "launchd installer"
description: "Installs a cron bot, the queue-drain job, a channel's kept-alive listener, one provider's event intake, the Signal daemon or the WhatsApp tunnel as a launchd agent through one preflighted transaction, held disabled on first install."
trigger_phrases:
  - "launchd installer"
  - "bots schedule install"
  - "install a bot schedule"
  - "/bots:schedule"
version: 1.0.15.0
---

# launchd installer (bots schedule install)

## 1. OVERVIEW

Installs a cron bot, the queue-drain job, a channel's kept-alive listener, one provider's event intake, the Signal daemon or the WhatsApp tunnel as a launchd agent through one preflighted transaction, held disabled on first install.

The installer is the one module that writes a job file into `~/Library/LaunchAgents` or calls `launchctl`. A schedule is the moment an unattended agent gains a trigger, so every install reruns its preflight and refuses before it writes anything. The schedule mode drives it through `bots schedule install`, `bots schedule preview`, `bots schedule uninstall`, `bots enable` and `bots disable`. `bots schedule preview <id>` is a pure read: it prints `bots: <id> fires <phrase> (<cron>) in <zone>`, then the next five fire times as `  YYYY-MM-DD Ddd HH:MM` in the local zone, and it writes nothing and touches no launchd. When fewer than five fire times exist it prints `bots: only <n> fire time(s) in the next five years`, and `bots: no fire time in the next five years` when none does. A start that is not cron, or `drain`, is refused `schedule-not-cron` with exit 4. A missing bot definition in `bots schedule preview <id>` is refused with `bots: read failed: <id> BOT.md: definition-missing` and exit 4. `bots schedule` stays refused inside a bot run.

---

## 2. HOW IT WORKS

### Preflight And Transaction

Every install checks the runner, the stop switches, the repository identity, the registered-roots file, the definition checker and the bot's posture first, and a drain, listener or service install, which has no definition, skips those two. When the checkout has no `.skilled/bin/bots.cjs`, install is refused as `bots: runner-unresolved: <path> is missing; install Skilled in that checkout or link its .skilled folder, then run this again` with exit 4 before the host job file is touched. A registered-roots file that does not read is refused as `registered-roots-unreadable` before anything is written, because the transaction registers the checkout only after the job is in place. The write is one transaction: render the job to a private temp file, lint it, boot out the old job, move the file into place, bootstrap, print and read back. Every path in a rendered job is absolute and resolved at install time, the interpreter included, because launchd starts a job with a bare `PATH` and no home expansion.

### Held First Install

A first install is held disabled through launchd's own disable override, set before the job file lands, so a login that loads every file in the folder still skips it. The install record says whether a hold came from a first install, from the definition or from an operator, because launchd's disabled list shows them the same way. `bots enable` rechecks the schedule and lifts the hold, and no path uses the `load` subcommand, whose flags can override or ignore a disable. A listener job's first install is held the same way, and `bots enable listen:<channel>` lifts it.

### Labels And Job Environment

A label carries the repository identity, the bot id and the schedule index under the `com.skilled.bots.` prefix, and it parses back so status and the uninstall sweep can tell whose job a file is. The id `drain` is reserved for the one queue-drain job per identity, which watches the request inbox, throttles its fires and backs off after repeated failures. The id `listen:<channel>` is one channel's kept-alive listener job, which runs `bots channel listen <channel>` for telegram, slack, signal or whatsapp under the label `com.skilled.bots.<identity key>.listen-<channel>`. Its job carries `RunAtLoad` and `KeepAlive` true and a 60-second restart throttle, so a listener that exits at once is relaunched at most once a minute and one that dies survives a crash and a reboot. The label parses back as its own kind, so the uninstall sweep never takes it for a bot whose definition is gone, and a channel no listener job runs is refused `listen-channel-invalid` by the label grammar. The id `intake:<provider>` is one provider's kept-alive webhook listener job, which runs `bots intake listen <provider>` for clickup, github or linear under the label `com.skilled.bots.<identity key>.intake-<provider>`, with the same `RunAtLoad`, `KeepAlive` and 60-second restart throttle. Its job names the provider and holds no secret value, because the listener reads the signing secret from the vault when it starts, and a provider the intake does not serve is refused `intake-provider-invalid` by the label grammar. Its job passes `--port`, the port its install named with `--port`, else the one its record holds, else 47800, and an install whose port another installed intake job in the same state root holds is refused `intake-port-taken`. The id `daemon:signal` is one service job, the Signal daemon, under the label `com.skilled.bots.<identity key>.daemon-signal`, and `tunnel:whatsapp` is the other, the WhatsApp tunnel, under `.tunnel-whatsapp`. The daemon job runs `signal-cli daemon --http 127.0.0.1:8080` with no account flag. The tunnel job runs the named `skilled-bots` tunnel by default and `cloudflared tunnel --url http://127.0.0.1:8787` on request. Both pin their host tool's absolute path, because launchd starts a job with a bare PATH, so an install with no tool on PATH and none given is refused `tool-path-invalid`, and a tunnel install with no recorded kind is refused `tunnel-kind-invalid`. A channel no service job serves is refused `daemon-channel-invalid` or `tunnel-channel-invalid`. The job environment is built in one place, and an install refuses when the installing shell and that environment would resolve a different identity or state root. Every job pins the state root in `SKILLED_BOTS_STATE_ROOT` and the identity in `SKILLED_BOTS_IDENTITY`. Both outrank `bots/config.json`, which a run could edit, and the read-back checks that the installed file carries them. A bot job also sets `SKILLED_BOTS_SCHEDULED_FIRE=1`, the marker without which `bots run --schedule-index` exits 2. A job file installed before these values existed exits 2 when it fires, and `bots schedule install <id>` rewrites it.

### On Linux: systemd User Units

On Linux the installer's seam answers through systemd user units, so the preflight, the transaction, the holds and the read-back are the same code as on macOS. The job file is still the rendered property list, kept under `~/.config/skilled-bots/jobs` and read back without `plutil`. `bootstrap` renders it into units under `~/.config/systemd/user` and runs `systemctl --user enable --now` on the trigger: a oneshot service and a timer with one `OnCalendar=` line per calendar entry, two when an entry holds both a date and a weekday so it fires on either as cron and launchd do, or `OnActiveSec` and `OnUnitActiveSec` for an interval. A calendar timer carries `Persistent=true`, so a fire missed while the machine was off runs once at the next boot, which launchd does not do (it catches up only a fire missed while the Mac slept). systemd ignores `Persistent=` on an interval timer, so an interval timer carries none and counts its interval again from boot. A value holding a control character is refused `systemd-job-invalid` before any unit is written. The drain job becomes a path unit with `DirectoryNotEmpty=` on the inbox and a service that sleeps out the 60-second throttle, and a listener, intake, daemon or tunnel job becomes a service with `Restart=always`. A held label is kept in `held-labels.json` beside the job files and writes no unit, as launchd loads nothing for a disabled label, so a first install leaves nothing for systemd to start. `bots disable` disables the trigger and removes its units, and `bots enable` writes them again. Every call is `systemctl --user`, never root, and every path comes from the account's home. The user manager runs timers only while the account is logged in, unless the operator runs `loginctl enable-linger "$USER"` once.

### Full Access Grant

A definition cannot grant itself full access. `bots schedule install <id> --full-access` is the only way a declared `danger-full-access` sandbox is honored, and without the grant the installer caps that sandbox to `workspace-write` before it renders a job. The command line refuses the flag without a tty (`bots: --full-access needs a tty`), and `bots schedule uninstall` takes no `--full-access`. The grant is recorded in the install record as `fullAccess`, and a bot's job file carries `SKILLED_BOTS_FULL_ACCESS=1` on a scheduled fire. A run reads the grant from the install record, so a record that does not read, or one written before the field existed, grants nothing. A reinstall records the grant from the command line it is given, so a bot installed with the flag is reinstalled with the flag again. The drain job never carries the grant, which belongs to one bot. A bot whose trigger is not cron has no job file to write, so an install with the grant records it and stops, and without the grant that install is refused `trigger-not-cron`.

### Approval

An install approves the exact `BOT.md` bytes its preflight vetted and the current `bots/config.json`. `bots enable` approves the files as they are now, and for a bot with no installed schedule it only writes that approval and lifts the disable switch, so the bot's queued requests may run.

### Install Records And Uninstall

Before any job is installed, an absolute `SKILLED_BOTS_STATE_ROOT` from the shell is kept as the state root, so the verbs, the install record and the installed job all use the root the shell named.

Each install writes a record under the user-level state root naming what the job runs, the real path it resolved to, the kind of `.skilled` tree and a vendored tree's pin. It also pins the bot's executor: the absolute path a plain `/bin/sh` resolves for the executor binary in the installing shell, or null when none resolves. launchd starts a job with a bare PATH, so a scheduled fire runs with the pinned executor's folder and the interpreter's folder put first on its PATH, as long as the definition still names that kind. The drain job's record pins every executor the shell resolves, and a scheduled drain pass puts all their folders first on the PATH its runs get, so a bot that is only enabled still finds its executor. The job file itself carries no PATH. A read-only check compares each record with the tree as it is now and names a reinstall reason such as a missing or retargeted runner, a pinned executor that is gone, a changed kind or pin and a changed identity or state root. A listener job's record sits under the key `listen.<channel>`, which no bot id can take, and it names the agent `listen` with a null executor and a null schedule, because a listener runs no bot definition. An event intake job's record sits under the key `intake.<provider>` and names the agent `intake` with the same nulls. A service job's record sits under `daemon.<channel>` or `tunnel.<channel>` and names the agent `daemon` or `tunnel` with the same nulls, and a tunnel record also carries the tunnel kind it ran. `bots schedule uninstall` removes a schedule and sweeps this identity's orphaned jobs, `bots schedule uninstall listen:<channel>` removes that one listener job, the same verb on `intake:<provider>` removes that intake job, and the same verb on `daemon:signal` or `tunnel:whatsapp` removes that service job.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Shared | Preflight, install transaction, hold, enable, disable, uninstall sweep, install records, the full-access grant, the drain job, each channel's kept-alive listener job, each provider's event intake job and the Signal daemon and WhatsApp tunnel jobs |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Shared | Renders bot, drain, listener, intake, daemon and tunnel job files with absolute paths, the pinned values and the fire marker, and reads a schedule and the pins back |
| `.skilled/skills/system-skilled-bots/runtime/lib/approval.ts` | Shared | The approval install and enable write |
| `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts` | Shared | Reads a job property list without `plutil` and renders it into systemd service, timer and path units |
| `.skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts` | Shared | The Linux seams: each launchctl verb of the transaction answered through `systemctl --user`, and the held-label file |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Shared | Label grammar, the reserved drain id, the listener, intake, daemon and tunnel labels and label parsing |
| `.skilled/bin/bots.cjs` | Handler | The `schedule`, `enable` and `disable` verbs |
| `.skilled/commands/bots/schedule.md` | Handler | The `/bots:schedule` command router |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Vitest | Install transaction, disabled default, preflight refusals with `registered-roots-unreadable`, pinned state root and identity, the full-access grant, the approval install and enable write, the kept-alive listener job and the daemon and tunnel jobs |
| `.skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts` | Vitest | Golden systemd units, the calendar mapping and quoting, and a whole install, enable, disable and uninstall through the Linux seams with a fake `systemctl` |
| `.github/workflows/bots-runtime.yml` | Automated test | The `bots-systemd` job runs that suite on Linux and parses every golden calendar with `systemd-analyze` |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/systemd-timer-backend.md` | Manual playbook | A schedule installed through the Linux seams writes a persistent timer, enables, fires its service command and is removed, with no unit on the host |
| `.skilled/skills/system-skilled-bots/runtime/tests/label.vitest.ts` | Vitest | Bot labels, drain labels and foreign labels. The listener, daemon and tunnel labels are exercised through `installer.vitest.ts` |
| `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md` | Reference | The schedule lifecycle verbs and their safety notes |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/schedule-weekday-bot.md` | Manual playbook | Routes a schedule request to the schedule mode |

---

## 4. SOURCE METADATA

- Group: Scheduling
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `scheduling/launchd-installer.md`

Related references:
- [cron-translation.md](cron-translation.md) - the dictionaries a job file carries
- [missed-slot-accounting.md](missed-slot-accounting.md) - what a scheduled fire records before it runs
