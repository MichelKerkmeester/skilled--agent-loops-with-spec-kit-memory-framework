# User guide delta: section 7 MESSAGING CLIENTS

Audit of `.skilled/skills/system-skilled-bots/USER-GUIDE.md` lines 956 to 1155 (`## 7. MESSAGING CLIENTS` through `### 7.8 When a send fails`) against the merged code in this checkout. Notes only. The guide is not edited here.

Method: every guide sentence that names a literal was read against the file that prints it. Line numbers before a quote are the guide's. Line numbers after a literal are the code's, read from the file itself.

Reading the "Wrong today" parts: a bullet that ends `No change needed` records a claim that was checked and holds against the merged code. Every other bullet is a claim the code contradicts or leaves incomplete, and it is the one to change.

Sources read in full: `USER-GUIDE.md` lines 956 to 1155, this packet's `spec.md` (Section map, Setup additions to the guides), `feature-catalog/operator-loop/messaging-channels.md`, `skilled-bot-execution/references/messaging-channels.md`, `.skilled/bin/bots.cjs` (the `channel` verb group and `setupVerb`), `runtime/lib/channel.ts`, `channel-link.ts`, `channel-queue.ts`, `channel-approval.ts`, `channel-terminal.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-setup.ts`, `setup-steps.ts`, `host-tools.ts`, `installer.ts`, `first-run-setup.ts`, `delivery.ts`, `status.ts`, `plist-render.ts`, `label.ts`, `assets/channels/{telegram,slack,signal,whatsapp}.md`, `.skilled/crates/bots-tui/src/view/header.rs`.

Known Limitations lists read: `002-cli-clarity` item 6 (`USER-GUIDE.md:985`, the empty `channel list` line with no teaching line), `012-channel-messages` item 6 (`USER-GUIDE.md:1100`, "no transport edits a prompt"), `011-declared-chain` item 6 (no declared-chain recipe, outside this range), `013-grants-and-skills` item 1 (grants, outside this range), `016-guide-refresh` item 2 (grants, outside this range).

---

## 7.1 Who may answer

#### 7.1 Who may answer Wrong today

- Line 962, `The roster is the list of people who may answer from a chat and start a run from one. It holds one owner and any members, and it is the only thing that decides whether an answer from a chat is recorded.` The last clause is incomplete. The roster also decides whether a run starts, and that gate runs before the address check, so a non-roster actor gets the run-start refusal for any line, addressed or not. `mayStartFromChat` is `isApprover` at `channel-link.ts:121-123`, and the gate sits ahead of the address test at `channel-telegram.ts:571-577` with the comment `// The gate runs before the address check, so the reply is the same for any address.`
- Line 989, `A chat answer meets two more refusals.` The answer path refuses more than the two roster lines. `REPLIES` at `channel.ts:859-875` also carries `M08` (`Item <itemId> already has this answer. Nothing changed.`), `M15` (`Item <itemId> expired at <instant>, so the answer was not recorded.`), `M16` (`Approvals are not taken in a group chat. Answer in a direct chat with the bot.`), `M18` (`Item <itemId> was already answered at <instant> from another surface. Your answer was not recorded.`), `M19` (`Item <itemId> is being answered elsewhere right now. Send your answer again in a few seconds.`) and `M20` (`Reply with a number from 1 to <highest>, or NO.`).

#### 7.1 Who may answer To add

- The roster gate on run starts. `mayStartFromChat` at `channel-link.ts:121-123` returns `isApprover`, whose three answers are `approver`, `not-approver` and `roster-missing` (`channel-link.ts:97-104`). A `not-approver` start is answered `M24` = `<actor> is not an owner or member of this host's roster, so no run was started.` (`channel.ts:874`). A `roster-missing` start is answered `M17` = `The host has no roster, so answers from a chat are refused. The operator runs bots channel roster add <name> --role owner.` (`channel.ts:870`).
- The gate is identical in all four chat transports: `channel-telegram.ts:576`, `channel-slack.ts:587`, `channel-signal.ts:457`, `channel-whatsapp.ts:489`, each reading `replyText = start === 'roster-missing' ? REPLIES.M17() : REPLIES.M24({ actor });`.
- The gate runs before the address check, so an unaddressed line from a non-roster actor gets `M24` and not the no-bot reply (`channel-telegram.ts:571-577`).
- The terminal's chat path is not gated this way, because its actor is the OS user: `channel-terminal.ts:233` passes `actor: osUser` to `answerItem`, and the chat path at `channel-terminal.ts:313-330` calls `prepareHumanMessage` with `by: osUser` and no roster read. The terminal's answer path is gated, and a non-roster OS user reads `M14` (`channel-terminal.ts:251`).
- The roster is written only by the three roster verbs: `bots channel roster add <name> [--role owner|member]`, `bots channel roster remove <name>` and `bots channel roster list` (`.skilled/bin/bots.cjs:111-115`).

---

## 7.2 Link and unlink

#### 7.2 Link and unlink Wrong today

- Lines 1004-1008, the example block:
  ```text
  bots: signal link code <code>, valid for 5 minutes
  signal enabled secret signal linked 0 queued 0
  signal disabled secret signal linked 0 queued 0
  ```
  The two channel rows are incomplete. `bots channel list` prints a listener line after every row: `listener ${row.name} ${row.listener === 'up' ? `up since ${row.listenerSince}` : 'down'}` at `.skilled/bin/bots.cjs:1453`. The block needs `listener signal down` after each row.
- Line 1014, `bots channel list prints one row per configured channel: the name, enabled or disabled, the secret name it reads, how many chats are linked and how many sends are queued.` Incomplete. After the rows the same read prints one `held <channel> <conversation> <count>` line per chat holding a prompt (`.skilled/bin/bots.cjs:1462`), one `window whatsapp <chatId> <state>` line per linked WhatsApp chat (`.skilled/bin/bots.cjs:1466`) and one `notApprover <actor> <failures>` line per actor a chat refused (`.skilled/bin/bots.cjs:1469`).
- Line 1014, `how many sends are queued`. The count is `queued` plus `sending` entries, not `queued` alone: `entries.filter((queued) => queued.channel === name && (queued.state === 'queued' || queued.state === 'sending')).length` at `.skilled/bin/bots.cjs:1421`.
- Line 1014, `With nothing configured it prints bots: no channel configured and exits 0.` Incomplete. The same read prints a teaching line under it: `A channel appears here once a chat is linked with bots channel link <channel>.` (`EMPTY_TEACHING.channels` at `.skilled/bin/bots.cjs:218`, written at `.skilled/bin/bots.cjs:1448-1449`). This is the line `002-cli-clarity` item 6 hands to this packet.
- Line 1012, `The code is six digits and it lasts five minutes.` Correct: `String(randomInt(0, 1_000_000)).padStart(6, '0')` at `channel-link.ts:443` and `LINK_CODE_TTL_MS = 5 * 60 * 1000` at `channel-link.ts:225`. No change needed.
- Line 1012, `A wrong code reads That code did not match. <n> more wrong codes lock this chat for 300 seconds.` Correct: `M12` at `channel.ts:865` and `PAIR_LOCKOUT_SECS = 300` at `channel-link.ts:555`. Incomplete in one way: the fifth wrong code gets its own line, `M13` = `This chat is locked for <seconds> more seconds after five wrong codes.` (`channel.ts:866`, sent at `channel-telegram.ts:510`).
- Line 1012, the link reply. The guide gives `Linked. This chat now answers as <actor>.` (`M10` at `channel.ts:863`) and never names the group warning that can follow it in the same reply. The warning is `This chat link was made from a group. A prompt sent to a group cannot be answered there, so answer it in a direct chat with the bot.` (`GROUP_LINK_WARNING` at `channel-link.ts:562`), appended as `${REPLIES.M10(...)}\n${pair.value.warning}` at `channel-telegram.ts:498`. The path is wired and latent: a code sent from a group is dropped before pairing at `channel-telegram.ts:474-477`, so today no reply carries the line.
- Line 1019, `It needs a tty unless the name is your own`. Incomplete. The refusal is `--as needs a tty` and it exits 2, not 4: `.skilled/bin/bots.cjs:347` returns `{ message: '--as needs a tty' }`, and a usage problem exits 2 at `.skilled/bin/bots.cjs:2124`.
- Line 1010, `An unlink also drops the channel's pending link code, so a code minted before it links nothing and a lockout stays.` Correct: `unlinkChannel` drops the code and keeps the lockout (`channel-link.ts:456-473`). No change needed.
- Line 1018, `--secret <name> names the vault secret the channel reads. Without it the channel name is the secret name, and a channel that already has an entry keeps the name it has.` Correct: `const name = secret ?? read.value.channels[input.channel]?.secret ?? input.channel;` at `channel-link.ts:433`. No change needed.

#### 7.2 Link and unlink To add

- The one-command path. `bots channel setup <channel> [--check [--json]] [--remove] [--secret <name>] [--as <name>] [--tunnel quick|named|own] [--hostname <host>]` takes a channel `from nothing to a linked chat: store its secrets, start its jobs and link this terminal's operator, asking a typed yes before any install` (`.skilled/bin/bots.cjs:127-131`).
- `--check` `reports each step and changes nothing`, `--remove` `undoes what setup did` (`.skilled/bin/bots.cjs:130-131`).
- `--secret <name>` names the base secret name. The flag wins, then the channel config's own entry, then the channel name: `baseName` at `channel-setup.ts:188-196`.
- `--as <name>` names the operator the first roster owner is attributed to. A name this machine cannot take is a usage mistake and exits 2 (`.skilled/bin/bots.cjs:2027-2034`).
- `--tunnel` takes `quick`, `named` or `own` and nothing else: `--tunnel takes quick, named or own` at `.skilled/bin/bots.cjs:492`. `--tunnel` and `--hostname` are WhatsApp only: `channel setup <channel> takes no --<flag>` at `.skilled/bin/bots.cjs:495`.
- `--check` and `--remove` are exclusive: `channel setup takes --check or --remove, not both` at `.skilled/bin/bots.cjs:486`. `--json` needs `--check`: `channel setup takes --json only with --check` at `.skilled/bin/bots.cjs:487`. `--remove` takes no `--secret`, `--tunnel` or `--hostname`: `channel setup --remove takes no --<flag>` at `.skilled/bin/bots.cjs:490`.
- The exit codes are `SETUP_EXIT = { done: 0, failed: 1, needsTty: 4, waiting: 5 }` at `setup-steps.ts:90`. `--check` exits 0 once every step settled and 1 otherwise (`checkExit` at `setup-steps.ts:469-471`).
- A run with no tty prints every command a yes would run and stops: `bots: setup-needs-tty: nothing changed` at `.skilled/bin/bots.cjs:2088`, exit 4.
- A run that stops on a step prints `bots: setup-step-failed: <step>: <detail>` (exit 1) or `bots: setup-waiting: <step>: <detail>` (exit 5) at `.skilled/bin/bots.cjs:2098-2100`. A run that finishes prints `bots: <channel> setup done` at `.skilled/bin/bots.cjs:2096`.
- A malformed `--hostname` is refused before any step: `bots: hostname-invalid: --hostname takes a host name such as bots.example.com, nothing changed` at `channel-setup.ts:1032-1033`, exit 4.
- The link code the setup prints is `bots: send this code to the bot within five minutes: <code>` at `channel-setup.ts:749`. An expired code prints `bots: the code expired, run this again for a new one` and leaves the step waiting, so the run exits 5 (`channel-setup.ts:765-766`, `setup-steps.ts:478-482`).
- Telegram also prints `bots: open https://t.me/<handle>` at `channel-setup.ts:752`.

---

## 7.3 Telegram

#### 7.3 Telegram Wrong today

- Line 1029, `bots channel listen telegram clears any webhook another host left, calls getMe once and prints bots: telegram ready as <name>. The name is the bot's username with the @ in front.` Correct: `deleteWebhook` then `getMe` at `channel-telegram.ts:404-408`, and `return { ok: true, name: `@${username}` }` at `channel-telegram.ts:412`. The listen verb prints `bots: ${name} ready as ${probe.name}` at `.skilled/bin/bots.cjs:1736`. No change needed.
- Line 1025, `A bot token is all or nothing, so there are no scopes to choose.` Correct. No change needed.
- Line 1027, `One, named telegram, holding the bot token.` Correct. No change needed.
- Line 1031, `A prompt arrives with one button per choice, and a press answers it. A yes and no prompt keeps the two words as its labels, and any other prompt numbers its choices.` Correct: `drawnButtonLabels` at `channel.ts:229-232` keeps `YES` and `NO` and numbers every other choice as `${index + 1}  ${choice}`. No change needed.
- Line 1029, `The transport long-polls getUpdates, so it needs no public URL and no open port.` Correct. No change needed.

No claim in this section is contradicted by the merged code. The section is incomplete in the two ways the next part lists.

#### 7.3 Telegram To add

- The kept-alive listener job. `bots schedule install listen:telegram` installs a job that runs `bots channel listen telegram`, held disabled until `bots enable listen:telegram` (`LISTEN_ID_PREFIX = 'listen:'` at `installer.ts:107`, `LISTEN_THROTTLE_SECONDS = 60` at `installer.ts:207`). The label is `com.skilled.bots.<identity key>.listen-telegram` (`buildListenLabel` at `label.ts:153-160`) and the install record is `installs/listen.telegram.json` (`recordKey` at `installer.ts:172-180`). A channel no listener job runs is refused `listen-channel-invalid` (`label.ts:157`).
- The one-command setup. `bots channel setup telegram` walks six steps in this order (`channel-setup.ts:962-969`):
  1. `secret:telegram`, command `bots secret set telegram` (`channel-setup.ts:261-263`).
  2. `config`, no command (`channel-setup.ts:341-343`).
  3. `probe`, no command (`channel-setup.ts:373-375`).
  4. `roster`, command `bots channel roster add <name> --role owner` (`channel-setup.ts:404-408`).
  5. `job:listen:telegram`, commands `bots schedule install listen:telegram` and `bots enable listen:telegram` (`channel-setup.ts:435-438`).
  6. `link`, command `bots channel link telegram` (`channel-setup.ts:726-728`).
- The shipped step sheet. `bots channel setup telegram` prints the `## Manual steps` section of `assets/channels/telegram.md` verbatim, once, before the first change, and only while some step is not settled (`manualLines` at `channel-setup.ts:977-996`, printed at `channel-setup.ts:1066`). The four lines are: open BotFather at `https://t.me/BotFather` and send `/newbot`, give the bot a name then a username that ends in bot, keep the token BotFather replies with, and when setup prints a link code open the bot's t.me link and send the code.
- Which steps are manual and their printed line. Telegram has no `manual` step, because only the two tool steps can end that way and Telegram has neither (`channel-setup.ts:223-226`). The `link` step ends `waiting`, not `manual`, on an expired code: `bots: the code expired, run this again for a new one` (`channel-setup.ts:765`).
- `--check` output. One line per step, `<id> <state>` or `<id> <state>: <detail>` (`.skilled/bin/bots.cjs:2066-2070`). The states are `done`, `missing`, `manual`, `skipped`, `failed` and `unavailable` (`STEP_STATES` at `setup-steps.ts:31`).
- `--check --json` output. One document `{version: 1, scope: "channel:telegram", steps: [{id, state, by, detail}], next}` where `by` is `setup`, `found` or null and `next` is `bots channel setup telegram` until every step settled, then null (`checkDocument` at `setup-steps.ts:449-461`, called at `channel-setup.ts:1112`).
- `--remove` output. `bots channel setup telegram --remove` uninstalls `job:listen:telegram`, unlinks the chat and forgets only the secrets setup stored, one confirmed plan at a time (`removeChannel` at `channel-setup.ts:1203-1257`). It prints `bots: nothing to remove for telegram` when the record holds no scope (`channel-setup.ts:1209`), `bots: nothing changed` on a declined yes (`channel-setup.ts:1219`), `bots: telegram removed` on success (`.skilled/bin/bots.cjs:2096`) and `bots: delete the bot with /deletebot in BotFather if you no longer need it` as the line it cannot undo (`channel-setup.ts:1183`).
- What stays after `--remove`: the bot itself, which only BotFather can delete, and the state root. `bots setup --remove` prints `bots: the state root stays at <path>; remove it by hand if you no longer need it` (`first-run-setup.ts:1356`).

---

## 7.4 Slack

#### 7.4 Slack Wrong today

- Line 1047, `Slack declares text and buttons and no thread, so one run's messages are not threaded together.` Contradicted. Slack declares `edit: true` at `channel.ts:178`, and a run's later messages post under the run's first message: `if (typeof intent.threadId === 'string' && intent.threadId !== '') payload.thread_ts = intent.threadId;` at `channel-slack.ts:947-948`, with the module comment `ts as thread_ts, so one thread holds the run.` at `channel-slack.ts:21`. The `threadId` field is declared at `channel.ts:73-74`.
- Line 1047, `Slack caps a button label at 75 code points, so a prompt whose drawn label is longer arrives as text and takes a typed reply.` Correct: `BUTTON_LABEL_MAX` is `{ slack: 75 }` at `channel.ts:219`. No change needed.
- Line 1045, `bots channel listen slack calls auth.test with the bot token, then apps.connections.open with the app token, and prints bots: slack ready as <name>. The name is the bot's user id.` Correct: `channel-slack.ts:404-414`, `return { ok: true, name: String(auth.body.user_id) }`. No change needed.
- Line 1043, `Two. The app-level xapp- token goes in slack and the bot xoxb- token goes in slack-bot. The bot token is read as the app secret name plus -bot, so the two names stay in step.` Correct: `SLACK_BOT_SUFFIX` is `-bot` (`channel-setup.ts:934`). No change needed.
- Line 1041, `An app with Socket Mode on and interactivity on. Socket Mode opens one outbound socket, so the app needs no public URL. Interactivity is what turns a button press into a block_actions event over that socket.` Correct. No change needed.

#### 7.4 Slack To add

- Slack threads. A run's later messages post in the thread of the run's first message (`channel-slack.ts:947-948`). The receipt line `Received, run started.` and a resumed run's outcome post as new top-level messages, because the receipt is queued before any run exists and a resumed run is a new run (`012-channel-messages` items 2 and 4).
- Edited prompts. Slack declares `edit: true` (`channel.ts:178`), so an answered prompt is rewritten in place with `chat.update` (`channel-slack.ts:903-925`). The rewrite ends with `Answered <answer> by <actor> from <where>.` (`answeredPromptLine` at `channel.ts:891-901`). A rewrite with no message id is refused `edit-target-missing` with `Slack chat.update needs the ts of the message it rewrites` (`channel-slack.ts:880-883`).
- The kept-alive listener job. `bots schedule install listen:slack` installs a job that runs `bots channel listen slack`, held disabled until `bots enable listen:slack` (`installer.ts:107`, `installer.ts:207`). The label is `com.skilled.bots.<identity key>.listen-slack` (`label.ts:153-160`) and the record is `installs/listen.slack.json` (`installer.ts:172-180`).
- The one-command setup. `bots channel setup slack` walks seven steps in this order (`channel-setup.ts:931-940`):
  1. `secret:slack`, command `bots secret set slack` (`channel-setup.ts:261-263`).
  2. `secret:slack-bot`, command `bots secret set slack-bot` (`channel-setup.ts:261-263`, suffix at `channel-setup.ts:934`).
  3. `config`, no command (`channel-setup.ts:341-343`).
  4. `probe`, no command (`channel-setup.ts:373-375`).
  5. `roster`, command `bots channel roster add <name> --role owner` (`channel-setup.ts:404-408`).
  6. `job:listen:slack`, commands `bots schedule install listen:slack` and `bots enable listen:slack` (`channel-setup.ts:435-438`).
  7. `link`, command `bots channel link slack` (`channel-setup.ts:726-728`).
- The shipped step sheet. `bots channel setup slack` prints the `## Manual steps` section of `assets/channels/slack.md` verbatim (`channel-setup.ts:977-996`, printed at `channel-setup.ts:1066`), then one extra line the sheet does not hold: `bots: create the Slack app from this link: https://api.slack.com/apps?new_app=1&manifest_yaml=<encoded>` (`slackCreateLink` at `channel-setup.ts:1005-1013`, printed at `channel-setup.ts:1067-1070`). The manifest is `assets/channels/slack-app-manifest.yaml`.
- Which steps are manual and their printed line. Slack has no tool step, so no `manual` step. The `link` step ends `waiting` on an expired code with `bots: the code expired, run this again for a new one` (`channel-setup.ts:765`).
- `--check` output. One line per step, `<id> <state>` or `<id> <state>: <detail>` (`.skilled/bin/bots.cjs:2066-2070`). The `probe` step's detail on a pass is `ready as <bot user id>` (`channel-setup.ts:388`).
- `--check --json` output. `{version: 1, scope: "channel:slack", steps: [{id, state, by, detail}], next}` with `next` = `bots channel setup slack` until every step settled (`setup-steps.ts:449-461`, `channel-setup.ts:1112`).
- `--remove` output. `bots channel setup slack --remove` uninstalls `job:listen:slack`, unlinks the chat and forgets only the secrets setup stored (`channel-setup.ts:1203-1257`). It prints `bots: nothing to remove for slack` (`channel-setup.ts:1209`), `bots: nothing changed` (`channel-setup.ts:1219`), `bots: slack removed` (`.skilled/bin/bots.cjs:2096`) and `bots: delete the app at https://api.slack.com/apps if you no longer need it` (`channel-setup.ts:1184`).
- What stays after `--remove`: the Slack app and its install, which belong to the workspace, and the state root (`first-run-setup.ts:1356`).

---

## 7.5 Signal

#### 7.5 Signal Wrong today

- Line 1069, `bots channel listen signal calls /api/v1/check on the daemon and prints bots: signal ready as <name>. The name is the account number.` Contradicted. Signal is the one transport marked `private: true` in the listen table (`.skilled/bin/bots.cjs:1380`), so the listen verb prints `bots: signal ready` with no name: `row.private === true ? `bots: ${name} ready` : `bots: ${name} ready as ${probe.name}`` at `.skilled/bin/bots.cjs:1736`. The reason is in the table comment: `A row marked private prints its ready line without the probed name, because that name is the account's phone number and the job writes this line to its log.` (`.skilled/bin/bots.cjs:1373-1376`). The reference page states the same: `The first stderr line reads bots: signal ready, without the account number` (`skilled-bot-execution/references/messaging-channels.md`, section 6).
- Line 1069, `A daemon that is not up prints bots: channel-daemon-unreachable: <detail> and exits 4.` Correct: `.skilled/bin/bots.cjs:1745-1746` writes `bots: channel-daemon-unreachable: ${probe.detail}` and returns `refused` = 4. No change needed.
- Line 1063, `A local signal-cli daemon that holds the account. Start it with signal-cli daemon --http 127.0.0.1:8080, the fixed address the transport reads. It listens on localhost only, so no public URL.` Correct: `SIGNAL_DAEMON_ADDRESS = '127.0.0.1:8080'` at `plist-render.ts:46`, and the daemon job runs `[toolPath, 'daemon', '--http', SIGNAL_DAEMON_ADDRESS]` at `plist-render.ts:255`. No change needed.
- Line 1065, `One, named signal, holding the account number in E.164 form.` Correct. No change needed.
- Line 1071, `A prompt arrives as text and ends with Reply YES or NO. or Reply with a number: and one numbered line per choice. A reply that is not a bare number or a bare yes or no stays a chat message.` Correct: `choiceBlock` at `delivery.ts:236-241` and `parseReply` at `channel-terminal.ts:283-291`. No change needed.

#### 7.5 Signal To add

- The two kept-alive jobs. `bots schedule install daemon:signal` runs `signal-cli daemon --http 127.0.0.1:8080` with no account flag (`DAEMON_ID_PREFIX = 'daemon:'` at `installer.ts:110`, `daemonProgramArguments` at `plist-render.ts:254-256`). `bots schedule install listen:signal` runs `bots channel listen signal` (`installer.ts:107`). Both are held disabled until `bots enable <id>` and both restart after any exit with at least 60 seconds between starts (`SERVICE_THROTTLE_SECONDS = 60` at `installer.ts:210`, `LISTEN_THROTTLE_SECONDS = 60` at `installer.ts:207`). The labels are `com.skilled.bots.<identity key>.daemon-signal` and `.listen-signal` (`label.ts:153-175`), and the records are `installs/daemon.signal.json` and `installs/listen.signal.json` (`installer.ts:172-180`).
- The one-command setup. `bots channel setup signal` walks eight steps in this order (`channel-setup.ts:919-929`):
  1. `tool:signal-cli`, command `brew install signal-cli` when brew is on PATH (`channel-setup.ts:210-212`, `host-tools.ts:97-101`).
  2. `secret:signal`, command `bots secret set signal`, and the step links this machine as a device first (`signalNumberStep` at `channel-setup.ts:316-319`).
  3. `config`, no command (`channel-setup.ts:341-343`).
  4. `job:daemon:signal`, commands `bots schedule install daemon:signal` and `bots enable daemon:signal` (`channel-setup.ts:435-438`).
  5. `probe`, no command (`channel-setup.ts:373-375`).
  6. `roster`, command `bots channel roster add <name> --role owner` (`channel-setup.ts:404-408`).
  7. `job:listen:signal`, commands `bots schedule install listen:signal` and `bots enable listen:signal` (`channel-setup.ts:435-438`).
  8. `link`, command `bots channel link signal` (`channel-setup.ts:726-728`).
- The shipped step sheet. `bots channel setup signal` prints the `## Manual steps` section of `assets/channels/signal.md` verbatim (`channel-setup.ts:977-996`, printed at `channel-setup.ts:1066`). The four lines are: have a phone with Signal on the number, scan the QR code `signal-cli link -n skilled-bots` prints, enter the account's number in E.164 form, and send the link code from your own Signal.
- Which steps are manual and their printed line. The `tool:signal-cli` step ends `manual` when brew is absent, with `install signal-cli from https://formulae.brew.sh/formula/signal-cli, then run this again` (`host-tools.ts:99`, printed at `channel-setup.ts:223-226`). The `secret:signal` step prints `bots: scan the QR code signal-cli prints with Signal on your phone, under Settings, Linked devices` before it waits (`channel-setup.ts:325`). A missing `signal-cli` fails the step with `signal-cli is not on PATH` (`channel-setup.ts:324`).
- `--check` output. One line per step, `<id> <state>` or `<id> <state>: <detail>` (`.skilled/bin/bots.cjs:2066-2070`). The `probe` step's detail on a pass is `probe passed`, because Signal is not a public handle (`channel-setup.ts:386-388`).
- `--check --json` output. `{version: 1, scope: "channel:signal", steps: [{id, state, by, detail}], next}` with `next` = `bots channel setup signal` until every step settled (`setup-steps.ts:449-461`, `channel-setup.ts:1112`).
- `--remove` output. `bots channel setup signal --remove` uninstalls `job:daemon:signal` and `job:listen:signal`, unlinks the chat and forgets only the secrets setup stored (`channel-setup.ts:1203-1257`). A `signal-cli` that setup installed goes only after its own typed yes, and one that was there before setup is never removed (`channel-setup.ts:1240-1251`). It prints `bots: nothing to remove for signal` (`channel-setup.ts:1209`), `bots: nothing changed` (`channel-setup.ts:1219`), `bots: kept signal-cli` on a declined uninstall (`channel-setup.ts:1246`), `bots: signal removed` (`.skilled/bin/bots.cjs:2096`) and `bots: remove the linked device skilled-bots in Signal under Settings, Linked devices` (`channel-setup.ts:1182`).
- What stays after `--remove`: the linked device on the phone and the registered number, and the state root (`first-run-setup.ts:1356`).

---

## 7.6 WhatsApp

#### 7.6 WhatsApp Wrong today

- Line 1085, `Meta delivers a free-form message only within 24 hours of the person's last message. Outside that window the API accepts the call and then reports the send as failed, so the queue entry ends failed and bots status shows the delivery as failed rather than delivered. No reason is named.` Contradicted. The runtime now refuses the send before any call and names the reason: `whatsapp-window-closed` with `WhatsApp window closed since <instant>: the chat has not written in 24 hours` at `channel-whatsapp.ts:979-990`. The window is `WHATSAPP_WINDOW_MS = 24 * 60 * 60 * 1000` at `channel.ts:773`, read by `whatsappWindow` at `channel.ts:839-844`. A chat with no recorded inbound reads `unknown` and is sent as before (`channel.ts:841`).
- Line 1085, `Answer inside the window, or answer on the host with bots answer.` Correct advice. No change needed.
- Line 1081, `a verify token you make up`. Contradicted for the one-command path. `bots channel setup whatsapp` generates the token itself: `const value = options.host.randomHex(32);` at `channel-setup.ts:298`, then prints `bots: whatsapp verify token, enter it in the Meta panel now, it is not shown again: <value>` at `channel-setup.ts:301`. The by-hand path still lets the operator invent one.
- Line 1083, `Set the webhook URL in the Meta app to the tunnel's public HTTPS URL with the verify token above, and subscribe to messages.` Incomplete. Setup prints the address to paste: `bots: whatsapp callback URL: https://<host>/` for a named tunnel and `bots: whatsapp callback URL: the trycloudflare address in the tunnel job's log` for a quick tunnel (`callbackLine` at `channel-setup.ts:655-661`, printed at `channel-setup.ts:748`).
- Line 1083, `bots channel listen whatsapp binds 127.0.0.1:8787 and logs bots: whatsapp listening on 127.0.0.1:8787.` Correct: `WHATSAPP_LISTEN_HOST = '127.0.0.1'` at `channel-whatsapp.ts:58`, `WHATSAPP_LISTEN_PORT = 8787` at `channel-whatsapp.ts:61`, and `log(`bots: whatsapp listening on ${WHATSAPP_LISTEN_HOST}:${port}`)` at `channel-whatsapp.ts:815`. No change needed.
- Line 1083, `After Meta's handshake the listener logs bots: whatsapp webhook verified. A wrong verify token answers 403.` Correct: `channel-whatsapp.ts:687` and `channel-whatsapp.ts:678-683`. No change needed.
- Line 1079, `The webhook listener binds 127.0.0.1:8787, so you also need an HTTPS tunnel that forwards a public URL to it. This is the one transport that needs a public URL.` Correct, and incomplete: the tunnel is now a job setup installs (`tunnel:whatsapp`), not only the operator's own (`installer.ts:112`, `channel-setup.ts:552-610`).
- Line 1081, `the longest suffix adds 16 characters, so a whatsapp secret name is at most 48 characters. A longer one is refused bots: secret-name-invalid: a whatsapp secret name is at most 48 characters and exits 4.` Correct: `channel-link.ts:417-419` builds `a ${input.channel} secret name is at most ${limit} characters`, and `.skilled/bin/bots.cjs:1569-1571` returns `refused` = 4. No change needed.
- Line 1085, `A prompt arrives as text and ends with Reply YES or NO. or Reply with a number: and one numbered line per choice.` Correct: WhatsApp declares `numberedReply: true` and `buttons: false` at `channel.ts:192-201`. No change needed.
- Line 1100, `A run queued from Telegram, Slack, Signal or WhatsApp waits for bots drain or for the drain job, so a listener that is up still leaves the run in the queue.` Contradicted. A listener drains its own channel: each inbound turn starts one drain pass and a 60 second tick follows (`.skilled/bin/bots.cjs:1640-1641`, `.skilled/bin/bots.cjs:1781`).
- Line 1102, `Each chat message is one run, and the reply is the next line the chat receives, so a typed line gets no receipt until the run finishes.` Contradicted. A message that starts a run is answered at once with `Received, run started.` (`RUN_RECEIPT_REPLY` at `channel.ts:885`), sent at `channel-telegram.ts:604`, `channel-slack.ts:615`, `channel-signal.ts:485` and `channel-whatsapp.ts:517`.
- Line 1102, `No transport declares an edit, so a prompt already sent is never rewritten.` Contradicted. Telegram and Slack declare `edit: true` (`channel.ts:168` and `channel.ts:178`), and an answered prompt is rewritten in place (`queuePromptEdit` at `channel-approval.ts:410-439`). Signal, WhatsApp and the terminal declare `edit: false` (`channel.ts:188`, `channel.ts:198`, `channel.ts:158`), so their prompts stay as sent. This is the line `012-channel-messages` item 6 hands to this packet.
- Line 1102, `An item answered on another surface stays as it was answered.` Contradicted for Telegram and Slack. Every drain queues the rewrite of a prompt answered on the host before its pass (`queueAnsweredPromptEdits` at `channel-approval.ts:450-468`, called from `drainHooks` at `.skilled/bin/bots.cjs:1585`), so the prompt's last message ends with `Answered <answer> by <actor> from <where>.` (`answeredPromptLine` at `channel.ts:891-901`).
- Line 1100, `A second listen on one channel is refused channel-listening, because two pollers on one channel draw a conflict and two sockets double every event.` Correct: `channel-listening` at `channel.ts:717` and `channel.ts:733`, written at `.skilled/bin/bots.cjs:1660`. No change needed.
- Line 1100, `An approval in a group chat is refused with Approvals are not taken in a group chat. Answer in a direct chat with the bot.` Correct: `M16` at `channel.ts:869`. No change needed.
- Line 1100, `A recorded answer reads Answer <choice> recorded for item <id> by <actor>. The run resumes.` Correct: `M07` at `channel.ts:860`. No change needed.
- Line 1100, `A message @<bot-id> <text> from a linked direct chat queues one run, and a message that names no bot gets the reply that starts This message names no bot this host runs.` Correct: `BOT_UNKNOWN_REPLY` at `channel-telegram.ts:77`. No change needed.

#### 7.6 WhatsApp To add

- The 24 hour window in `bots channel list`. One `window whatsapp <chatId> <state>` line per linked WhatsApp chat, with ` until <instant>` when open and ` since <instant>` when closed, and no detail when unknown (`.skilled/bin/bots.cjs:1464-1467`). The `--json` document carries a top-level `windows` list of `{channel, chatId, state, until, since}` (`.skilled/bin/bots.cjs:1444`).
- The window refusal. `whatsapp-window-closed` is the queue entry's `error.kind` and it is never retried (`channel-whatsapp.ts:984-989`). The advice is to ask the person to send any message in the chat, then send again, or to answer on the host with `bots answer` (`skilled-bot-execution/references/messaging-channels.md`, section 8).
- The receipt line. `Received, run started.` (`RUN_RECEIPT_REPLY` at `channel.ts:885`), sent once before the run's own reply (`channel-telegram.ts:604`, `channel-slack.ts:615`, `channel-signal.ts:485`, `channel-whatsapp.ts:517`). The terminal sends no receipt, because it drains its own chat runs in the same session.
- Edited prompts. Telegram and Slack rewrite an answered prompt in place. The rewrite ends with `Answered <answer> by <actor> from <where>.` (`answeredPromptLine` at `channel.ts:891-901`), where `<where>` is ` from the terminal`, ` from <channel>` or nothing (`channel.ts:895-899`). The answer is flattened to one line and cut at 120 code points with `…` (`channel.ts:892-894`). A rewrite with no message id is refused `edit-target-missing` (`channel-telegram.ts:814-817`, `channel-slack.ts:880-883`).
- The drain's rewrite of a host answer. Every drain queues the rewrite of a prompt answered on the host before its pass (`drainHooks` at `.skilled/bin/bots.cjs:1585`, `queueAnsweredPromptEdits` at `channel-approval.ts:450-468`).
- The group warning. `This chat link was made from a group. A prompt sent to a group cannot be answered there, so answer it in a direct chat with the bot.` (`GROUP_LINK_WARNING` at `channel-link.ts:562`), sent after the link reply (`channel-telegram.ts:498`). The path is wired and latent, because a code sent from a group is dropped before pairing (`channel-telegram.ts:474-477`).
- The two kept-alive jobs. `bots schedule install listen:whatsapp` runs `bots channel listen whatsapp` (`installer.ts:107`). `bots schedule install tunnel:whatsapp` runs the tunnel (`installer.ts:112`). The labels are `com.skilled.bots.<identity key>.listen-whatsapp` and `.tunnel-whatsapp` (`label.ts:153-187`), and the records are `installs/listen.whatsapp.json` and `installs/tunnel.whatsapp.json` (`installer.ts:172-180`).
- The tunnel kinds. `--tunnel` takes `quick`, `named` or `own` (`.skilled/bin/bots.cjs:492`). The default is `named`: `return options.tunnel ?? 'named';` at `channel-setup.ts:463-465`. A named tunnel runs `cloudflared tunnel run skilled-bots` (`TUNNEL_NAME = 'skilled-bots'` at `channel-setup.ts:62`, `tunnelProgramArguments` at `plist-render.ts:265-268`). A quick tunnel runs `cloudflared tunnel --url http://127.0.0.1:8787` (`WHATSAPP_LOCAL_URL` at `plist-render.ts:49`). An own tunnel installs no job at all (`channel-setup.ts:524`).
- `--hostname`. A named tunnel with no `--hostname` prints `bots: a named tunnel needs --hostname <host>: run cloudflared tunnel login, cloudflared tunnel create skilled-bots and cloudflared tunnel route dns skilled-bots <host>, add an ingress rule that sends <host> to http://127.0.0.1:8787 in ~/.cloudflared/config.yml, then run this again with --hostname <host>` and ends `manual` (`channel-setup.ts:579-583`). An own tunnel with no `--hostname` prints `bots: an own tunnel needs --hostname <host>, the public host that forwards to http://127.0.0.1:8787; run this again with --hostname <host>` and ends `manual` (`channel-setup.ts:573-578`).
- The quick tunnel warning. `bots: warning: a quick tunnel gets a new hostname on every start, so the Meta callback URL breaks after a restart; a named tunnel keeps it` (`channel-setup.ts:588-590`).
- The own tunnel warning. `bots: warning: an own tunnel is yours to keep running; setup installs no tunnel job and checks only the handshake` (`channel-setup.ts:943-946`), printed ahead of the yes at `channel-setup.ts:446`.
- The changed quick-tunnel URL line. A quick tunnel's callback URL is not a host the next start keeps, so setup names the log instead: `bots: whatsapp callback URL: the trycloudflare address in the tunnel job's log` (`channel-setup.ts:659`). A named tunnel prints `bots: whatsapp callback URL: https://<host>/` (`channel-setup.ts:660`).
- The handshake. Setup sends one GET on loopback and, when `--hostname` names a public host, a second through the tunnel (`channel-setup.ts:700-712`). A miss prints `bots: whatsapp handshake failed at <address>: HTTP <status>` or `bots: whatsapp handshake failed at <address>: <reason>` (`channel-setup.ts:632-644`). The address is printed without its query, so the verify token never reaches a line (`channel-setup.ts:628`).
- The one-command setup. `bots channel setup whatsapp` walks twelve steps in this order (`channel-setup.ts:942-960`):
  1. `tool:cloudflared`, command `brew install cloudflared` when brew is on PATH (`channel-setup.ts:210-212`, `host-tools.ts:97-101`).
  2. `secret:whatsapp`, command `bots secret set whatsapp` (`channel-setup.ts:261-263`).
  3. `secret:whatsapp-app-secret`, command `bots secret set whatsapp-app-secret` (`channel-setup.ts:261-263`).
  4. `secret:whatsapp-verify-token`, no command, generated and printed once (`verifyTokenStep` at `channel-setup.ts:291-294`).
  5. `secret:whatsapp-phone-number-id`, command `bots secret set whatsapp-phone-number-id` (`channel-setup.ts:261-263`).
  6. `config`, no command (`channel-setup.ts:341-343`).
  7. `probe`, no command (`channel-setup.ts:373-375`).
  8. `roster`, command `bots channel roster add <name> --role owner` (`channel-setup.ts:404-408`).
  9. `job:listen:whatsapp`, commands `bots schedule install listen:whatsapp` and `bots enable listen:whatsapp` (`channel-setup.ts:435-438`).
  10. `job:tunnel:whatsapp`, commands `bots schedule install tunnel:whatsapp` and `bots enable tunnel:whatsapp` once the record exists, else `bots channel setup whatsapp --tunnel named --hostname <host>` or `bots channel setup whatsapp --tunnel quick` (`tunnelPlan` at `channel-setup.ts:523-531`).
  11. `handshake`, no command (`channel-setup.ts:674-676`).
  12. `link`, command `bots channel link whatsapp` (`channel-setup.ts:726-728`).
- The shipped step sheet. `bots channel setup whatsapp` prints the `## Manual steps` section of `assets/channels/whatsapp.md` verbatim (`channel-setup.ts:977-996`, printed at `channel-setup.ts:1066`). The five lines are: create a Meta developer account, a business portfolio and an app with the WhatsApp product, copy the access token, the app secret and the phone number id, for a named tunnel run the three `cloudflared` commands and add the ingress rule, enter the callback URL and the verify token in the WhatsApp Configuration panel and subscribe the `messages` field, and send the link code to the business number.
- Which steps are manual and their printed line. Three steps can end `manual`:
  - `tool:cloudflared` with no brew: `install cloudflared from https://formulae.brew.sh/formula/cloudflared, then run this again` (`host-tools.ts:99`, printed at `channel-setup.ts:223-226`).
  - `job:tunnel:whatsapp` with `--tunnel named` and no `--hostname` (`channel-setup.ts:579-583`).
  - `job:tunnel:whatsapp` with `--tunnel own` and no `--hostname` (`channel-setup.ts:573-578`).
  A missing `cloudflared` fails the step with `cloudflared is not on PATH` (`channel-setup.ts:586`).
- `--check` output. One line per step, `<id> <state>` or `<id> <state>: <detail>` (`.skilled/bin/bots.cjs:2066-2070`). The `job:tunnel:whatsapp` detail is `<kind> tunnel at <host>` or `<kind> tunnel` (`tunnelDetail` at `channel-setup.ts:471-473`), and an own tunnel with a host reads `skipped` with `own tunnel at <host>` (`channel-setup.ts:563-566`).
- `--check --json` output. `{version: 1, scope: "channel:whatsapp", steps: [{id, state, by, detail}], next}` with `next` = `bots channel setup whatsapp` until every step settled (`setup-steps.ts:449-461`, `channel-setup.ts:1112`).
- `--remove` output. `bots channel setup whatsapp --remove` uninstalls `job:listen:whatsapp` and `job:tunnel:whatsapp`, unlinks the chat and forgets only the secrets setup stored (`channel-setup.ts:1203-1257`). A `cloudflared` that setup installed goes only after its own typed yes (`channel-setup.ts:1240-1251`). It prints `bots: nothing to remove for whatsapp` (`channel-setup.ts:1209`), `bots: nothing changed` (`channel-setup.ts:1219`), `bots: kept cloudflared` on a declined uninstall (`channel-setup.ts:1246`), `bots: whatsapp removed` (`.skilled/bin/bots.cjs:2096`) and `bots: remove the app in the Meta developer dashboard if you no longer need it` (`channel-setup.ts:1185`).
- What stays after `--remove`: the Meta app, the business portfolio and the phone number, and the state root (`first-run-setup.ts:1356`).

---

## 7.7 The terminal transport

#### 7.7 The terminal transport Wrong today

- Line 1106, `The terminal transport needs no account and no link, and an answer still needs a roster that names you.` Correct: the answer path calls `answerItem` with `actor: osUser` and a non-roster user reads `M14` (`channel-terminal.ts:233-251`). No change needed.
- Lines 1110-1120, the example block. Correct against `deliveryMessage` at `delivery.ts:210-228`: the title is `Skilled bot <botId>`, then `Run <runId>: needs your decision`, `Reason: <reason>`, `Needs-you item <id>: <question>` and `Record: <bots state>/<path>`. The last line is `choiceBlock(item, 'text')` at `delivery.ts:236-241`. No change needed.
- Line 1122, `The transport reads the open items when it starts and every 60 seconds after that`. Correct: `TERMINAL_TICK_MS = 60_000` at `channel-terminal.ts:113`, armed at `channel-terminal.ts:405`. No change needed.
- Line 1125, `A number past the highest choice reads Reply with a number from 1 to <n>, or NO.` Correct: `M20` at `channel.ts:873`, printed at `channel-terminal.ts:283-291`. No change needed.
- Line 1127, `With one bot in the checkout an unaddressed line goes to that bot. With several, the line must start with @<bot-id>, and a line that names no bot reads This message names no bot this host runs. Start it with @ and the bot id, for example @digest Which channel?` Correct: `channel-terminal.ts:313-322` and `BOT_UNKNOWN_REPLY` at `channel-terminal.ts:120`. No change needed.
- Line 1127, `The reply lands as <bot-id> › <reply>, with any further line indented by four spaces.` Correct: `printReply` at `channel-terminal.ts:202-206`. No change needed.
- Line 1129, `The terminal drains its own chat runs, so a message you type here is one run and its reply arrives in the same session.` Correct. No change needed.

No claim in this section is contradicted by the merged code.

#### 7.7 The terminal transport To add

- The terminal declares `sendText: true`, `receiveText: true`, `buttons: false`, `numberedReply: true`, `groupKnown: false`, `edit: false`, `react: false` and `file: false` (`CAPABILITY_MATRIX.terminal` at `channel.ts:152-161`). Signal and WhatsApp declare the same pair, so the terminal is the third transport that takes a numbered or YES or NO reply and draws no buttons.
- The terminal's chunk limit is 4,096 code points and its ack policy is `none` (`CHANNEL_DESCRIPTORS.terminal` at `channel.ts:206`).
- The terminal is not a `listen:<channel>` job. `CONFIGURED_CHANNELS` excludes it, so `bots schedule install listen:terminal` is refused `listen-channel-invalid` (`label.ts:156-158`).
- The terminal's answer surface is `channel:terminal`, not `terminal`: `surface: 'channel:terminal'` at `channel-terminal.ts:234`. `bots answer` on the host and the screen record `terminal` (`feature-catalog/operator-loop/messaging-channels.md`, section 2).

---

## 7.8 When a send fails

#### 7.8 When a send fails Wrong today

- Line 1151, `A count that keeps growing means the transport is down or rate limited, and no verb reports whether a listener is running, so a count that does not fall is the sign that none is.` Contradicted. `bots channel list` prints `listener <name> up since <instant>` or `listener <name> down` after every channel row (`.skilled/bin/bots.cjs:1453`), read from the channel's listen lease by `readListenerHealth` at `channel.ts:762-766`. `bots status` prints `listener <identity> <channel> up since <instant>` or `listener <identity> <channel> down` (`status.ts:912-914`), and the terminal screen's header shows `listener down: <channels>` (`header.rs:102-116`).
- Line 1151, `The same read prints one notApprover <actor> <n> line per actor a chat refused, and nothing about the prompts a chat is holding.` Contradicted in its second half. The same read prints one `held <channel> <conversation> <count>` line per chat holding a prompt (`.skilled/bin/bots.cjs:1455-1463`). The `notApprover` half is correct: `notApprover <actor> <failures>` at `.skilled/bin/bots.cjs:1469`, and `--json` carries `lastAttemptAt` from `notApprover[actor].lastAt` at `.skilled/bin/bots.cjs:1444`.
- Lines 1141-1145, the example block:
  ```text
  bots: channel signal: <key> is unknown: the send may have landed, so it is not retried
  bots: channel signal: <key> unknown
  signal enabled secret signal linked 1 queued 0
  ```
  The third line is incomplete. The listener line follows it: `listener signal down` (`.skilled/bin/bots.cjs:1453`).
- Line 1133, `bots channel send <channel> <conversation> <text> queues one message to a linked chat and sends it now. It prints bots: channel <name>: <key> <state> and exits 1 unless the state is delivered.` Correct: `.skilled/bin/bots.cjs:1531-1533`. No change needed.
- Line 1147, `The first line is the uncertain send. The transport could not tell whether the provider took the message, so the entry ends unknown and it is never retried. The second line is the entry's state. bots channel drain prints nothing here and exits 0, because an entry that already ended unknown is not due again.` Correct: `m21Line` at `channel-queue.ts:468-470` and the drain exit at `.skilled/bin/bots.cjs:1489`. No change needed.
- Line 1149, `bots channel drain sends every due entry once and exits 1 when one ended failed or unknown in that pass. The wait before each attempt is 0 s, 5 s, 25 s, 2 min and 10 min, one row per attempt. The first row is zero, so a new entry is due at once and only a retry waits. An entry gets five attempts before it ends failed.` Correct: `BACKOFF_MS = [0, 5000, 25000, 120000, 600000]` at `channel-queue.ts:32` and the drain exit at `.skilled/bin/bots.cjs:1489`. No change needed.
- Line 1153, `A send to a chat that is not linked is refused bots: channel-unlinked: <channel>:<conversation> and exits 4. A text that holds a stored secret is refused bots: channel-send-secret: the text holds a literal of <kind> <name> and exits 4. A second send of the same text to the same chat within the same UTC clock minute is the same key, so it enqueues nothing and sends nothing again.` Correct: `.skilled/bin/bots.cjs:1500`, `.skilled/bin/bots.cjs:1510` and `sendKey` at `channel-queue.ts:144-148`. No change needed.

#### 7.8 When a send fails To add

- Listener health in `bots channel list`. The line is `listener <name> up since <instant>` or `listener <name> down` (`.skilled/bin/bots.cjs:1453`). The state comes from the channel's listen lease, which is up only while the lease's process is alive: `readListenerHealth` returns `{ state: 'up', since: held.startedAt, pid: held.pid }` or `{ state: 'down' }` (`channel.ts:755-766`). A lease whose process is gone reads as down and is left in place, because the next listener reclaims it (`channel.ts:757-761`).
- Listener health in `bots status`. `listener <identity> <channel> up since <instant>` or `listener <identity> <channel> down` (`status.ts:912-914`). The `--json` payload carries a `listeners` list of `{identity, channel, state, since}` (`status.ts:177-178`, `status.ts:537-567`).
- Listener health in the screen header. The header shows `listener down: <channels>` while any channel's listener is down, and nothing while every listener is up (`header.rs:101-116`). The flag is drawn in the warning colour beside `status failed` (`header.rs:128`).
- Held prompts. One `held <channel> <conversation> <count>` line per chat holding a prompt, sorted by channel then conversation (`.skilled/bin/bots.cjs:1455-1463`). The `--json` rows carry `held` (`.skilled/bin/bots.cjs:1425`).
- `notApprover` and `lastAttemptAt`. One `notApprover <actor> <failures>` line per actor with a refusal on record, sorted by name (`.skilled/bin/bots.cjs:1469`). The `--json` document carries a top-level `notApprover` list of `{actor, failures, lastAttemptAt}` (`.skilled/bin/bots.cjs:1444`). Only an actor with `failures > 0` is listed (`.skilled/bin/bots.cjs:1427-1429`).
- The no-channel teaching line. With nothing configured, `bots channel list` prints `bots: no channel configured` and then `A channel appears here once a chat is linked with bots channel link <channel>.` (`.skilled/bin/bots.cjs:1448-1449`, `EMPTY_TEACHING.channels` at `.skilled/bin/bots.cjs:218`).
- The `--json` document shape. `{version: 1, channels: [{name, enabled, secret, linkedChats, queueDepth, held, listener, listenerSince}], notApprover: [{actor, failures, lastAttemptAt}], windows: [{channel, chatId, state, until, since}]}` (`.skilled/bin/bots.cjs:1425`, `.skilled/bin/bots.cjs:1444`).
- The drain's own exit. `bots channel drain` exits 1 when one entry ended `failed` or `unknown` in that pass, and 0 otherwise, including when an entry merely stays queued (`.skilled/bin/bots.cjs:1489-1490`). A refusal on the drain path prints `bots: <reason>: <detail>` and exits 4 (`.skilled/bin/bots.cjs:1485-1487`).
- A listener drains its own channel. Each inbound turn starts one drain pass and a 60 second tick follows, so a prompt leaves the queue while a listener runs (`.skilled/bin/bots.cjs:1640-1641`, `.skilled/bin/bots.cjs:1781`). This contradicts line 1100 of the guide, recorded under 7.6 above.
