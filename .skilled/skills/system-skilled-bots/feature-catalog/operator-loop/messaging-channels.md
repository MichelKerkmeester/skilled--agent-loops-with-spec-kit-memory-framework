---
title: "Messaging channels"
description: "Lets a roster member answer a bot's needs-you question from Telegram, Slack, Signal, WhatsApp or the terminal, with every prompt indexed, every send queued before it goes out and each channel's listener kept alive and shown as up or down."
trigger_phrases:
  - "messaging channels"
  - "bots channel"
  - "chat channel transports"
  - "answer a bot from chat"
version: 1.0.7.0
---

# Messaging channels

## 1. OVERVIEW

Lets a roster member answer a bot's needs-you question from Telegram, Slack, Signal, WhatsApp or the terminal, with every prompt indexed, every send queued before it goes out and each channel's listener kept alive and shown as up or down.

A team that works in a chat client answers where the question was asked instead of walking to the host, and only a person the roster names may answer or start a run from a chat.

---

## 2. HOW IT WORKS

`bots channel link <channel>` prints a one-time code on the host that lasts five minutes. Sending it from the chat links that chat to the actor who ran the verb, and `bots channel roster` names the owner and the members. A message whose sender is not the person the chat linked is dropped in silence, and a line from a linked actor the roster does not name queues nothing, and it is answered `M24` when it tries to start a run or `M14` when it answers. An answer from a chat records its surface on the item as `channel:<name>`, `channel:terminal` included, while `bots answer` and the screen record `terminal`.

A link completed from a group can carry one warning line beside the link reply, so the chat hears at link time that a prompt sent to a group cannot be answered there. Each of the four chat transports passes whether its chat is a group and sends the line after the link reply. A group message is still dropped before pairing, so today no reply carries it: the path is wired and latent.

`bots schedule install listen:<channel>` installs a kept-alive launchd job that runs `bots channel listen <channel>` for telegram, slack, signal or whatsapp, with `RunAtLoad` and `KeepAlive` true and a 60-second restart throttle. The label is `com.skilled.bots.<identity key>.listen-<channel>` and the install record is `installs/listen.<channel>.json`. As with a bot schedule, the first install is held disabled until `bots enable listen:<channel>`, and `bots disable listen:<channel>` and `bots schedule uninstall listen:<channel>` act on the job as they do on the drain job. A channel no listener job runs is refused `listen-channel-invalid`.

Signal and WhatsApp add one kept-alive job each, `daemon:signal` and `tunnel:whatsapp`, under the labels `com.skilled.bots.<identity key>.daemon-signal` and `.tunnel-whatsapp`, with records at `installs/daemon.signal.json` and `installs/tunnel.whatsapp.json`, and `bots enable`, `bots disable` and `bots schedule uninstall` act on them as they do on a listener job. The daemon job runs `signal-cli daemon --http 127.0.0.1:8080` with no account flag. The tunnel job runs the named `skilled-bots` tunnel by default and a quick tunnel on request, and each job pins its host tool's path at install, so a plain install takes the tool found on PATH and an install with no tool, or a tunnel with no recorded kind, is refused `tool-path-invalid` or `tunnel-kind-invalid`.

`bots channel setup <channel>` takes a channel from nothing to a linked chat in one command. It prints the channel's step sheet, installs a missing `signal-cli` or `cloudflared` with brew, stores the secrets with echo off, writes the channel config, probes the provider, adds the operator as the first roster owner, installs and enables the channel's jobs and links the chat, and every brew install and launchd job waits for one typed yes. A rerun re-checks every step from the top and resumes at the first that is not done, and `--check` reports each step's state from local state alone. `--remove` reverses the steps setup itself did. Progress sits in `setup.json` under the identity's state folder, holding secret names and never a value. The step sheets under `assets/channels/` hold the lines only the operator can follow, and setup prints each without its inline code marks, so an address reads bare in the terminal.

A listener's state comes from that channel's listen lease, which is up only while the lease's process is alive and started since boot, otherwise down. `bots channel list` prints `listener <channel> up since <instant>` or `listener <channel> down` after each channel row, then one `held <channel> <conversation> <count>` line per chat holding a prompt, one `window whatsapp <chatId> open until <instant>`, `closed since <instant>` or `unknown` line per linked WhatsApp chat and one `notApprover <actor> <count>` line per actor a chat refused. `--json` rows carry `held`, `listener` and `listenerSince`, and the document carries a top-level `notApprover` list of `{actor, failures, lastAttemptAt}` and a top-level `windows` list of `{channel, chatId, state, until, since}`.

A message that starts a run is answered once with `Received, run started.` before the run's own reply, so the person knows it arrived. Telegram also shows its typing action once and Signal sends one typing notice in a direct chat. Slack has no bot typing method and WhatsApp's would mark the message read, so those two send none.

Every prompt gets an approval index entry before it is sent, so a restart cannot lose the question a chat holds. Telegram and Slack show buttons and Signal, WhatsApp and the terminal take a numbered or YES or NO reply. A prompt holding a stored secret literal is withheld and never sent.

Slack and Telegram rewrite an answered prompt in place, so its last message ends with `Answered <answer> by <actor> from <where>.` and loses its buttons, whether the answer came from the chat or from the host. Every drain queues the rewrite of a prompt answered on the host before its pass. On Slack a run's later messages post in the thread of its first message. A WhatsApp send to a chat that has not written in 24 hours ends `failed` with `whatsapp-window-closed` before any call, and a chat with no recorded inbound is sent as before.

Every outbound message is a file in the send queue before it is sent, and `bots channel drain` sends due entries. A send whose result is uncertain is `unknown` and never retried. An operation a transport does not declare returns the explicit unsupported result and reaches no provider, which the conformance suite checks on every transport.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Script | The `channel` verb group: link, unlink, roster, list, send, drain, listen and setup |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts` | Shared | The adapter contract, the capability matrix, the config entry, the listen lease, its health read, the run receipt line, the WhatsApp last inbound record and window read and the line an answered prompt ends with |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts` | Shared | The pairing code, the link record, the operators.json roster and the group link warning |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts` | Shared | The approval index, the reply grammar a press or a typed line resolves and the rewrite of an answered prompt |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts` | Shared | The send queue, its idempotency keys, the forward-only state moves, the edit entries and the Slack thread of a run |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts` | Shared | The terminal transport, a line on stdin as the whole inbound path |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | Shared | The Telegram transport over a long poll, with its typing action and the prompt rewrite |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts` | Shared | The Slack transport over Socket Mode, with the prompt rewrite and the run thread |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts` | Shared | The Signal transport over a local signal-cli daemon, with its typing notice |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts` | Shared | The WhatsApp transport over the Cloud API webhook, which records each chat's last inbound and refuses a send outside its window |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | Shared | One ordered step table per channel, the check document, the plan a run with no tty prints and the removal that reverses what setup itself did |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | Shared | The step engine and the `setup.json` record, with one locked read and write per identity |
| `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts` | Shared | The host tool table, its PATH lookup, the brew install plan and the uninstall plan |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/channel.vitest.ts` | Vitest | The adapter contract, the config entry, the reply table and token redaction, with the listen lease and its health read |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts` | Vitest | The pairing code lockout, the actor a chat answers as and the group link warning |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-approval.vitest.ts` | Vitest | The approval index and the reply grammar against a temp state root |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-queue.vitest.ts` | Vitest | The send queue against a temp state root and a fake transport |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | Vitest | The link, unlink, roster, list and drain verbs through the CLI, with each listener, held count, refused actor and WhatsApp window, and the drain's rewrite of a prompt answered on the host |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | Vitest | The transports against recorded wire fixtures and loopback servers, with the WhatsApp window, the prompt rewrite and the Slack run thread |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts` | Vitest | The conformance rules over every transport and operation, with the run receipt and the typing action |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-support.ts` | Test harness | The temp state root, the scripted fake transport and the capability-matrix driver |
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts` | Vitest | The step engine and the record's shape, mode and lock, with the rule that a run re-checks every step live |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts` | Vitest | Each channel's step table against a fake host, a fake fetch and a fake job installer, with the step sheets and the Slack manifest read off disk |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts` | Vitest | The setup verb at its three boundaries: the bar a bot run meets, the plan a run with no tty prints and the typed yes |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/` | Fixture | The recorded wire exchanges each transport replays |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channel-setup/` | Fixture | Six recorded provider replies the setup probes replay |

---

## 4. SOURCE METADATA

- Group: Operator loop
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `operator-loop/messaging-channels.md`

Related references:
- [../scheduling/launchd-installer.md](../scheduling/launchd-installer.md) - the install that writes a channel's kept-alive listener job
- [run-delivery.md](run-delivery.md) - the delivery that queues a chat prompt
- [needs-you-answer.md](needs-you-answer.md) - the answer a chat records
