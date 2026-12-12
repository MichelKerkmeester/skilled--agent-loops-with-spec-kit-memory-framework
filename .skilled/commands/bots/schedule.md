---
description: Preview, install or remove a cron bot's schedule or a listener, daemon, tunnel, intake or drain job, or enable, disable, pause or resume a bot. :auto/:confirm.
argument-hint: "<preview|install|uninstall|enable|disable|pause|resume> <bot-id|drain|listen:<channel>|daemon:signal|tunnel:whatsapp|intake:<provider>> [--repo <path>] [--skilled-tree <path>] [--full-access] [--port <n>] [--team <id>] [:auto|:confirm]"
allowed-tools: Read, Bash, Grep, Glob
---

# /bots:schedule Router

This command is a thin router. It separates execution routing from user-facing presentation.

## 0. REQUIRED INPUT

`/bots:schedule` needs an action and a bot id. When `$ARGUMENTS` does not carry them, stop and ask for them. Never infer a bot id from context or conversation history. The action is preview, install, uninstall, enable, disable, pause or resume.

The reserved id `drain` names this repository's queue-drain job. The id `intake:<provider>` names the webhook listener job for clickup, github or linear, and takes install, uninstall, enable and disable.

The id `listen:<channel>` names one bot channel's kept-alive listener job, on install, uninstall, enable and disable. The channel is telegram, slack, signal or whatsapp, and any other name is refused `listen-channel-invalid`. The id `daemon:signal` names the Signal daemon job and `tunnel:whatsapp` names the WhatsApp tunnel job, and both take the same four verbs. A plain install of either pins the host tool found on PATH, so an install with no tool, or a tunnel with no recorded kind, is refused `tool-path-invalid` or `tunnel-kind-invalid` and names `bots channel setup <channel>`.

Five optional flags pass through to the workflow. `--repo <path>` names the consumer checkout. `--skilled-tree <path>` names the primary Skilled checkout for `schedule install` and is passed only when the operator supplies it. `--full-access` applies to `schedule install` only: it keeps a definition's danger-full-access sandbox instead of capping it to workspace-write, and it needs a tty. `--port <n>` applies to `schedule install intake:<provider>` only, from 1024 to 65535. `--team <id>` applies to `schedule install intake:clickup` only and names the ClickUp team its poll reads.

---

## 1. ROUTER CONTRACT

Route /bots:schedule to its presentation contract and workflow YAML. Run one schedule or posture verb of the bots CLI, then read the bot's status row or, for a listener job, its channel's listener line.

Do not run any bots CLI verb from this document. The `skilled-bot-scheduling` packet of `system-skilled-bots` owns the schedule workflow, and the workflow YAML owns setup, execution mode and every command it runs.

---

## 2. OWNED ASSETS

| Purpose | Asset |
|---------|-------|
| Presentation source of truth | `.skilled/commands/bots/assets/bots-schedule-presentation.txt` |
| Auto workflow | `.skilled/commands/bots/assets/bots-schedule-auto.yaml` |
| Confirm workflow | `.skilled/commands/bots/assets/bots-schedule-confirm.yaml` |
| Mode contract | `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md` |

---

## 3. MODE ROUTING

- If any referenced asset is missing, stop and report the missing path.
- The YAML owns workflow behavior. The presentation contract owns user-visible wording and layout.

1. Parse `$ARGUMENTS` for attached suffixes: `:auto` sets `execution_mode = AUTONOMOUS`, `:confirm` sets `INTERACTIVE`, and no suffix uses the confirm workflow.
2. Treat the remaining tokens and flags as workflow inputs rather than execution modes.
3. Read `.skilled/commands/bots/assets/bots-schedule-presentation.txt` and run its setup resolution.
4. Load the workflow YAML bound to the resolved mode from the EXECUTION TARGETS table below.
5. Execute the selected YAML step by step.
6. Use the presentation contract, not this router, for user prompts, the setup display and result display.

---

## 4. EXECUTION TARGETS

| Mode | Target |
|------|--------|
| `:auto` | `.skilled/commands/bots/assets/bots-schedule-auto.yaml` |
| `:confirm` or omitted mode | `.skilled/commands/bots/assets/bots-schedule-confirm.yaml` |

---

## 5. PRESENTATION BOUNDARY

Startup questions, the setup display, checkpoint display, success and failure output, and next-step text live only in `.skilled/commands/bots/assets/bots-schedule-presentation.txt`.

The router must not invent visible wording for those surfaces. It selects the workflow YAML and the execution mode.

---

## 6. WORKFLOW SUMMARY

The bound workflow YAML (`bots-schedule-auto.yaml` for `:auto`, `bots-schedule-confirm.yaml` for `:confirm` or an omitted mode) loads the `skilled-bot-scheduling` mode contract and runs exactly one schedule or posture verb step by step.
`:auto` executes autonomously.
`:confirm` runs the same steps and stops once, before the verb runs, because an install writes and loads a launchd agent, or systemd user units on Linux.
All prompts, displays and result wording come from the presentation contract, not this router.
