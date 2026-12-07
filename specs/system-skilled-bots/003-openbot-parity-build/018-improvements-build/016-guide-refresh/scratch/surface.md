# Surface capture

Captured on commit 201b418b7207e6fc807fd2ce27f30332fb8563b5.

## bots --help

```text
usage: bots <verb> [id] [--repo <path>] [--skilled-tree <path>]

verbs:
  run <id> [--schedule-index <n>] [--as <name>]
                 run one bot now, in the shared checkout or, for a worktree
                 bot, in its own worktree; only the installed schedule passes
                 --schedule-index, so the run records the slot it fired for
  disable <id>   stop every run of a bot until enabled, and its installed schedule
  enable <id>    lift a disable; for an installed schedule, recheck it and let it fire
  pause <id>     hold a bot's runs after the lease until resumed
  resume <id>    lift a pause (not the resume of a parked run)
  inbox [--json] [--all]
                 list open and expired needs-you items, each with the kind of
                 action it approves, the rung that made the bot ask and the
                 scope granted; --all adds the answered ones, --json prints one document
  enqueue <id> --source <name> (--event-id <id> | --key <key>)
                 [--prompt <text>] [--origin <text>] [--fired-slot <slot>]
                 queue one run request; an event sent twice is a duplicate
  enqueue --git-commit <sha>
                 queue one request per bot with a git-hook trigger, when
                 bots/config.json sets gitHookTrigger (the post-commit hook)
  drain [--scheduled]
                 claim every queued request once, run it, and route the outcome;
                 --scheduled backs off after a setup fault (the drain job uses it)
  schedule install <id> [--full-access] [--port <n>] [--team <id>]
                 install a cron bot's schedule, held disabled until bots enable;
                 the id drain installs this repository's queue-drain job
                 the id listen:<channel> a kept-alive listener for that channel
                 and the id intake:<provider> a kept-alive webhook listener
                 that binds --port, from 1024 to 65535, else the port its last install
                 recorded, else 47800; a port another installed intake holds is refused
                 --team names the ClickUp team intake:clickup polls on a bot's poll start, kept on reinstall
                 --full-access lets a definition's danger-full-access sandbox run
                 and needs a tty
  schedule uninstall <id>
                 remove a schedule and sweep this repository's orphaned ones
  schedule preview <id>
                 print a cron bot's next five fire times in the local zone; writes nothing
  answer <item-id> <text> [--as <name>] [--scope once|deny|always] [--expires <hours>]
                 answer a needs-you item and queue the run that continues it, or
                 confirm or reject a memory or skill proposal, or dismiss a failure
                 notice; --as records who answered
                 and needs a tty unless it is you; --scope records what the
                 answer grants, once or deny, and a NO with no --scope records
                 deny; --scope always approves the item once and lets its bot
                 act on that kind of action without asking for --expires hours,
                 1 to 24, which it needs; conversation is refused grant-scope-unsupported
  grants list [--json]
                 list each live standing grant with its bot, kind and expiry
  grants revoke <grant-id>
                 end one standing grant now, so its bot asks again; both grant
                 verbs are refused inside a bot run
  skill propose <run-id> [--name <skill-name>]
                 write a draft SKILL.md and a proposal.json from one finished run
                 into the state root and raise one review item to answer with
                 confirm or reject; --name defaults to the run's bot id, and a
                 confirm installs the draft as .skilled/skills/<name>/SKILL.md
  chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]
                 talk to a bot: each message is one run, and its reply is the next
                 line of the conversation file. With neither option it opens a loop
                 that /exit or /quit leaves. --message - reads the text from stdin,
                 and a message that starts with @<bot-id> goes to that bot
  remember <fact> [--bot <id>] [--type <type>] [--as <name>]
                 add one fact to the shared memory file, or with --bot to that
                 bot's own; --type is user, general, feedback or reference
  remember --list [--bot <id>] [--json]
                 list the facts with their ids; --json prints one document
  remember --forget <entry-id> [--bot <id>]
                 remove the fact whose id --list printed
  channel link <channel> [--secret <name>] [--as <name>]
                 print a one-time code that a chat sends back to link itself to
                 you, or with --as to a roster member, which needs a tty unless
                 it is you; the channel is telegram, slack, signal or whatsapp and
                 --secret names the vault secret it reads, the channel name by default
  channel unlink <channel>
                 switch a channel off and remove its linked chats
  channel roster add <name> [--role owner|member]
  channel roster remove <name>
  channel roster list
                 the only way to write operators.json, who may answer from a chat;
                 --role defaults to member and an owner add replaces the owner
  channel list [--json]
                 each configured channel with its linked chats, queued sends and listener,
                 then one held line per chat holding a prompt and one notApprover line
                 per actor a chat refused; --json prints one document
  channel send <channel> <conversation> <text>
                 queue one test message to a linked chat and send it now
  channel drain
                 send every due queued message once; exits 1 when one failed or may
                 have landed, and never resends a message that may have landed
  channel listen <channel>
                 run one transport until stopped: telegram, slack, signal, whatsapp or terminal
  channel setup <channel> [--check [--json]] [--remove] [--secret <name>] [--as <name>]
                 [--tunnel quick|named|own] [--hostname <host>]
                 take a channel from nothing to a linked chat: store its secrets, start its jobs
                 and link this terminal's operator, asking a typed yes before any install;
                 --check reports each step and changes nothing, --remove undoes what setup did
  setup [--check [--json]] [--remove]
                 set this repository up for bots in one guided run: the runtime
                 dependencies, the state root, bots/config.json, a first bot from
                 a recipe and the drain job, then the screen and channel offers,
                 each host change after a typed yes; --check reports each step
                 and changes nothing, --remove undoes what setup did
  intake listen <provider> [--port <n>] [--secret <name>] [--team <id>]
                 run one webhook listener on 127.0.0.1 until stopped, for clickup, github
                 or linear; --port defaults to 47800 and --secret names the vault secret
                 that signs each event, <provider>-webhook by default
                 --team, for clickup only, polls that team on the slots of each bot's poll start
  secret set <name> [--store keychain|file]
                 store one secret in the vault, read from a prompt with echo off,
                 or one piped line, and never from an argument; --store picks
                 the keychain or a 0600 file, the keychain by default when the host has one
  secret list    print each stored name, its store and when it was set, never a value
  secret forget <name>
                 remove a secret from the vault and from both stores
  status [--json] [--rebuild] [--all] [--unregister <owner/name>]
                 show every installed bot, its last run and delivery, and open
                 needs-you items, from the status index; --rebuild rebuilds the
                 index from run records, --unregister hides an identity's rows
                 and deletes nothing, --all shows hidden identities too
  activity [--json]
                 what every bot is doing, grouped: needs you, working, scheduled,
                 done, stopped, failed and recurring, and --json prints one document
  routines [--json]
                 every bot with a routine block: its start, what it does, its
                 outcome, the switch it reads as and its failure streak
  runs [--json]
                 every run record newest first: when it was dispatched, the
                 repository, bot, run, exit, duration and cost, read-only
  workflow check [--json]
                 check the workflow files under bots/ with the definition checker,
                 read-only, and print only their lines; --json prints one document
  workflow approve <workflow-id> [--json]
                 approve one workflow file by its sha256 under the state root, so the
                 drain follows its chain until the file changes; refused inside a bot run
  ui [--ascii] [--bell]
                 open the terminal screen; the binary is built from .skilled/crates/bots-tui
                 with cargo build --release, NO_COLOR draws it without colour and
                 --ascii draws plain ASCII glyphs
                 --bell rings the terminal bell when more items wait

exit codes: 0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision

approvals: a bot asks before an action in this order, and the first answer wins:
  1. a kind of action: pay, credentials, delete, send, share or post
  2. a rule, 3. auto-review, 4. extra vigilant
rungs 2 to 4 are not implemented, because no store supplies them.
```

## Refusal names

351 rows. Every `reason: '<name>'` literal in the read scope, every cron refusal the translator returns through `refuse()`, every checker invariant id that no reason literal carries, and every `bots: <name>` line.

`REFUSAL_CAUSES` is not in this checkout. A search for it over the repository returns nothing, so the causes here come from the `reason` literals, the `CRON_REFUSALS` array, `HARD_INVARIANTS`, `ADVISORY_INVARIANTS` and `SKILL_INVARIANTS` in `bot-check.cjs`.

The `bots:` rows cover both the named refusal lines and the informational lines the CLI prints with the same prefix, because both carry a name after `bots: `. The Text column holds the source line, so the two read apart.

| Name | Where | Text or detail |
|---|---|---|
| `action-kind-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:274 | if (invalid !== undefined) return { ok: false, reason: 'action-kind-invalid', detail: invalid.slice(0, DECLARED_DETAIL_MAX) }; |
| `actor-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/actor.ts:99 | if (explicit === null) return { ok: false, reason: 'actor-invalid', detail: '--as takes a name' }; |
| `address-without-message` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:428 | if (rest.trim() === '') return { ok: false, reason: 'address-without-message', detail: `@${token}` }; |
| `answer-empty` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:338 | if (input.text.trim() === '') return { ok: false, reason: 'answer-empty' }; |
| `answer-not-approver` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:368 | if (approver === 'not-approver') return { ok: false, reason: 'answer-not-approver', detail: actor.value ?? 'unknown' }; |
| `answer-secret` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:453 | if (secret !== null) return { ok: false, reason: 'answer-secret', detail: `the answer holds a literal of ${secret.kind} ${secret.name}` }; |
| `apps-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:305 | if (detail !== null) return { ok: false, reason: 'apps-invalid', detail }; |
| `apps-refused` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:170 | 'apps-refused': { reason: 'apps-refused', class: 'author' }, |
| `apps-unenforceable` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:169 | 'apps-unenforceable': { reason: 'apps-unenforceable', class: 'author' }, |
| `apps-unknown-server` | .skilled/skills/system-skilled-bots/runtime/lib/apps.ts:159 | if (unknown.length > 0) return { ok: false, reason: 'apps-unknown-server', detail: unknown.join(', ') }; |
| `awaiting-decision-class-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:360 | if (exit.class !== 'operator') return { ok: false, reason: 'awaiting-decision-class-invalid' }; |
| `awaiting-decision-without-item` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:358 | return { ok: false, reason: 'awaiting-decision-without-item' }; |
| `body-secret` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:538 | if (match !== null) return { ok: false, reason: 'body-secret', detail: `message holds a literal of ${match.kind} ${match.name}` }; |
| `bot-exists` | .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:406 | if (existsSync(target)) return refuseLine(recipeName, { reason: 'bot-exists', detail: target }); |
| `bot-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:135 | if (!BOT_ID_PATTERN.test(botId)) return { ok: false, reason: 'bot-id-invalid' }; |
| `bot-id-reserved` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:136 | if (RESERVED_BOT_IDS.includes(botId)) return { ok: false, reason: 'bot-id-reserved', detail: botId }; |
| `bot-path-outside` | .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:393 | return refuseLine(recipeName, { reason: 'bot-path-outside', detail: target }); |
| `bot-unknown` | .skilled/bin/bots.cjs:962 | writeRefusal(process.stderr, rt, { reason: 'bot-unknown', detail: rt.conversation.cleanMessageText(parsed.id) }, parsed.options.json === true); |
| `bots: ${message}` | .skilled/bin/bots.cjs:305 | if (message) process.stderr.write(`bots: ${message}\n`); |
| `bots: ${result.reason}${detail}` | .skilled/bin/bots.cjs:737 | return `bots: ${result.reason}${detail}`; |
| `bots: a` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:581 | `bots: a named tunnel needs --hostname <host>: run cloudflared tunnel login, cloudflared tunnel create ${TUNNEL_NAME} and cloudflared tunnel route dns ${TUNNEL_NAME} <host>, add an ingress rule that sends <host> to http://127.0.0.1:8787 in ~/.cloudflared/config.yml, then run this again with --hostname <host>`, |
| `bots: an` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:575 | 'bots: an own tunnel needs --hostname <host>, the public host that forwards to http://127.0.0.1:8787; run this again with --hostname <host>', |
| `bots: answer` | .skilled/bin/bots.cjs:1218 | process.stderr.write(`bots: answer it with: bots answer ${line.run.itemId} <text>\n`); |
| `bots: approved` | .skilled/bin/bots.cjs:2987 | process.stdout.write(json ? `${JSON.stringify({ version: 1, workflowId, digest })}\n` : `bots: approved workflow ${workflowId} ${digest}\n`); |
| `bots: bot-id-invalid` | .skilled/bin/bots.cjs:1236 | process.stderr.write(`bots: bot-id-invalid: ${bot}\n`); |
| `bots: bot-unknown` | .skilled/bin/bots.cjs:1163 | process.stderr.write(`bots: bot-unknown: ${prepared.detail}\n`); |
| `bots: channel` | .skilled/bin/bots.cjs:1482 | io.stdout.write(`bots: channel ${line.channel}: ${line.key} ${line.state}${note}\n`); |
| `bots: channel-daemon-unreachable` | .skilled/bin/bots.cjs:1745 | io.stderr.write(`bots: channel-daemon-unreachable: ${probe.detail}\n`); |
| `bots: channel-listening` | .skilled/bin/bots.cjs:1660 | io.stderr.write(`bots: channel-listening: ${lease.detail}\n`); |
| `bots: channel-send-secret` | .skilled/bin/bots.cjs:1510 | io.stderr.write(`bots: channel-send-secret: the text holds a literal of ${hit.kind} ${hit.name}\n`); |
| `bots: channel-unlinked` | .skilled/bin/bots.cjs:1500 | io.stderr.write(`bots: channel-unlinked: ${name}:${conversation}\n`); |
| `bots: chat` | .skilled/bin/bots.cjs:1039 | process.stderr.write(`bots: chat ${chat.defaultBot} · conversation ${chat.conversationId} · ${count} messages · /help lists the commands\n`); |
| `bots: check` | .skilled/bin/bots.cjs:2605 | process.stdout.write(`bots: check: ${check.status}${check.reasons.length > 0 ? ` (${check.reasons.join(', ')})` : ''}\n`); |
| `bots: child-write-refused` | .skilled/bin/bots.cjs:1830 | return 'bots: child-write-refused: setup runs no write inside a bot run'; |
| `bots: create` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1012 | return `bots: create the Slack app from this link: https://api.slack.com/apps?new_app=1&manifest_yaml=${encodeURIComponent(text)}`; |
| `bots: delete` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1183 | if (channel === 'telegram') return ['bots: delete the bot with /deletebot in BotFather if you no longer need it']; |
| `bots: drain` | .skilled/bin/bots.cjs:800 | process.stderr.write(`bots: drain backing off until ${outcome.until} after: ${outcome.reason}\n`); |
| `bots: enabled` | .skilled/bin/bots.cjs:2602 | process.stdout.write(`bots: enabled and ${loaded ? 'loaded' : 'not loaded'}\n`); |
| `bots: entry` | .skilled/bin/bots.cjs:1314 | process.stdout.write(`bots: entry ${id} forgotten from ${path} (${entryCount} of ${limits.entries} entries, ${byteCount} of ${limits.bytes} bytes)\n`); |
| `bots: grant` | .skilled/bin/bots.cjs:849 | if (grant !== undefined) process.stdout.write(`bots: grant ${grant.grantId} lets ${grant.botId} ${grant.kind} without asking until ${grant.expiresAt}\n`); |
| `bots: held` | .skilled/bin/bots.cjs:2600 | process.stdout.write(`bots: held disabled (${hold}); nothing fires until: bots enable ${parsed.id}\n`); |
| `bots: identity-unknown` | .skilled/bin/bots.cjs:735 | return `bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote`; |
| `bots: installed` | .skilled/bin/bots.cjs:2598 | process.stdout.write(`bots: installed ${labels.join(', ')} at ${plistPaths.join(', ')}\n`); |
| `bots: intake` | .skilled/bin/bots.cjs:2341 | stderr.write(`bots: intake ${provider} listening on ${started.value.host}:${started.value.port}\n`); |
| `bots: item` | .skilled/bin/bots.cjs:852 | process.stdout.write(`bots: item ${itemId} answered; ${result.value.kind ?? 'decision'} review recorded\n`); |
| `bots: kept` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1246 | options.io.out(`bots: kept ${tool}`); |
| `bots: memory-entry-too-long` | .skilled/bin/bots.cjs:1244 | process.stderr.write(`bots: memory-entry-too-long: ${fact.length}\n`); |
| `bots: memory-entry-unknown` | .skilled/bin/bots.cjs:1307 | process.stderr.write(`bots: memory-entry-unknown: ${id}\n`); |
| `bots: memory-secret` | .skilled/bin/bots.cjs:1340 | process.stderr.write(`bots: memory-secret: ${match.name}\n`); |
| `bots: next` | .skilled/bin/bots.cjs:2604 | process.stdout.write(`bots: next fire: ${nextFire}\n`); |
| `bots: no` | .skilled/bin/bots.cjs:901 | process.stdout.write('bots: no live grants\n'); |
| `bots: nothing` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1209 | options.io.out(`bots: nothing to remove for ${options.channel}`); |
| `bots: npm` | .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:266 | lines.push("bots: npm runs each package's install scripts while it installs"); |
| `bots: only` | .skilled/bin/bots.cjs:2651 | process.stdout.write(n === 0 ? 'bots: no fire time in the next five years\n' : `bots: only ${n} fire time${n === 1 ? '' : 's'} in the next five years\n`); |
| `bots: open` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:752 | options.io.out(`bots: open https://t.me/${handle}`); |
| `bots: proposal` | .skilled/bin/bots.cjs:934 | process.stdout.write(`bots: proposal for skill ${result.value.name} written at proposals/${parsed.id}\n`); |
| `bots: read` | .skilled/bin/bots.cjs:2631 | process.stderr.write(`bots: read failed: ${parsed.id} BOT.md: ${read.reason}\n`); |
| `bots: rebuilt` | .skilled/bin/bots.cjs:2702 | info.write(`bots: rebuilt ${built.value.path}: ${runs} run row(s), ${items} item row(s)\n`); |
| `bots: recipes` | .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:628 | options.io.out('bots: recipes:'); |
| `bots: remove` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1182 | if (channel === 'signal') return ['bots: remove the linked device skilled-bots in Signal under Settings, Linked devices']; |
| `bots: removed` | .skilled/bin/bots.cjs:2579 | process.stdout.write(`bots: removed ${removed.join(', ')}\n`); |
| `bots: results` | .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:286 | return { status: 200, body: { ok: true, provider: adapter.provider, event: eventType, bots: results } }; |
| `bots: run` | .skilled/bin/bots.cjs:2582 | process.stdout.write('bots: run folders and run records were left in place\n'); |
| `bots: scan` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:325 | options.io.out('bots: scan the QR code signal-cli prints with Signal on your phone, under Settings, Linked devices'); |
| `bots: schedule-not-cron` | .skilled/bin/bots.cjs:2626 | process.stderr.write('bots: schedule-not-cron: drain has no bot schedule\n'); |
| `bots: secret` | .skilled/bin/bots.cjs:2442 | process.stdout.write(`bots: secret ${name} stored (${r.value.backend})\n`); |
| `bots: secret-empty` | .skilled/bin/bots.cjs:2550 | if (value === '') return { refusal: `bots: secret-empty: ${name}` }; |
| `bots: secret-name-invalid` | .skilled/bin/bots.cjs:2389 | process.stderr.write(`bots: secret-name-invalid: ${name}\n`); |
| `bots: secret-no-input` | .skilled/bin/bots.cjs:2499 | if (stopped) return { refusal: `bots: secret-no-input: ${name}` }; |
| `bots: secret-store-unreadable` | .skilled/bin/bots.cjs:1335 | process.stderr.write(`bots: secret-store-unreadable: ${allKnown.detail}\n`); |
| `bots: secret-too-long` | .skilled/bin/bots.cjs:2536 | return { refusal: `bots: secret-too-long: ${SECRET_PIPE_MAX_BYTES} piped bytes hold no newline` }; |
| `bots: send` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:749 | options.io.out(`bots: send this code to the bot within five minutes: ${started.value.code}`); |
| `bots: setup` | .skilled/bin/bots.cjs:2287 | if (mode === 'remove') stdout.write('bots: setup removed\n'); |
| `bots: setup-needs-tty` | .skilled/bin/bots.cjs:2079 | io.stderr.write('bots: setup-needs-tty: nothing changed\n'); |
| `bots: setup-step-failed` | .skilled/bin/bots.cjs:2098 | io.stderr.write(`bots: setup-step-failed: ${outcome.step}${detail}\n`); |
| `bots: setup-waiting` | .skilled/bin/bots.cjs:2100 | io.stderr.write(`bots: setup-waiting: ${outcome.step}${detail}\n`); |
| `bots: signal` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:846 | return `bots: signal daemon unreachable at ${SIGNAL_DAEMON_URL}: start it with bots enable daemon:signal`; |
| `bots: skill` | .skilled/bin/bots.cjs:855 | if (skill !== undefined) process.stdout.write(`bots: skill ${skill.name} ${skill.status} at ${skill.path}\n`); |
| `bots: slack` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:853 | return `bots: slack rejected a token: check secrets ${base} (xapp-) and ${base}${SLACK_BOT_SUFFIX} (xoxb-)`; |
| `bots: swept` | .skilled/bin/bots.cjs:2580 | if (swept.length > 0) process.stdout.write(`bots: swept orphaned ${swept.join(', ')}\n`); |
| `bots: telegram` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:850 | return `bots: telegram rejected the token in secret ${base}: set a new one with bots secret set ${base}`; |
| `bots: the` | .skilled/bin/bots.cjs:2622 | process.stderr.write(`bots: the preview modules did not load: ${error instanceof Error ? error.message : String(error)}\n`); |
| `bots: ui` | .skilled/bin/bots.cjs:3067 | process.stderr.write(`bots: ui did not start: ${run.error.message}\n`); |
| `bots: ui-contract-mismatch` | .skilled/bin/bots.cjs:3055 | process.stderr.write(`bots: ui-contract-mismatch: ${bin} speaks contract ${speaks}, this verb speaks contract ${contract}. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`); |
| `bots: ui-not-built` | .skilled/bin/bots.cjs:3044 | process.stderr.write(`bots: ui-not-built: no bots-ui binary at ${bin}. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data\n`); |
| `bots: ui-unavailable` | .skilled/bin/bots.cjs:3030 | process.stderr.write(`bots: ui-unavailable: no .skilled/crates/bots-tui in ${skilledTree}. The screen ships only in a source checkout, so build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data\n`); |
| `bots: unknown` | .skilled/bin/bots.cjs:1095 | process.stderr.write(`bots: unknown command: ${chat.rt.conversation.cleanMessageText(text.trim().split(/\s/)[0])}\n`); |
| `bots: warning` | .skilled/bin/bots.cjs:3387 | process.stderr.write(`bots: warning: no installed schedule found for ${id}; only the run-layer switch applies. If a schedule should exist, check bots/config.json stateRoot and XDG_STATE_HOME\n`); |
| `bots: whatsapp` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:301 | options.io.out(`bots: whatsapp verify token, enter it in the Meta panel now, it is not shown again: ${value}`); |
| `budget-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:259 | if (!isPlainObject(raw)) return { ok: false, reason: 'budget-invalid', detail: 'expected an object' }; |
| `chain-hash-drift` | .skilled/skills/system-skilled-bots/runtime/lib/chain.ts:281 | return { ok: false, reason: 'chain-hash-drift' }; |
| `chain-unapproved` | .skilled/skills/system-skilled-bots/runtime/lib/chain.ts:279 | if (input.approvedDigest === null) return { ok: false, reason: 'chain-unapproved' }; |
| `channel-approvals-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:115 | return { ok: false, reason: 'channel-approvals-invalid', detail: 'unreadable' }; |
| `channel-config-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:315 | return { ok: false, reason: 'channel-config-invalid', detail: 'unreadable' }; |
| `channel-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:519 | if (!isSafeSegment(channel)) return { ok: false, reason: 'channel-invalid', detail: channel }; |
| `channel-links-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:296 | return { ok: false, reason: 'channel-links-invalid', detail: 'unreadable' }; |
| `channel-listening` | .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:717 | return { ok: false, reason: 'channel-listening', detail: `held by pid ${held.pid}` }; |
| `channel-roster-missing` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:367 | if (approver === 'roster-missing' && surface === 'channel') return { ok: false, reason: 'channel-roster-missing', detail: 'a chat answer needs a roster that names an owner' }; |
| `channel-roster-owner` | .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:205 | return { ok: false, reason: 'channel-roster-owner', detail: `${name} is the owner` }; |
| `channel-unlinked` | .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:542 | if (record === undefined) return { ok: false, reason: 'channel-unlinked', detail: 'no link' }; |
| `checker-failed` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:791 | return { ok: false, reason: 'checker-failed', detail: failures.join('; ') \|\| `exit ${checked.exitCode}` }; |
| `checkout-has-no-commit` | .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:158 | if (head === null) return { ok: false, reason: 'checkout-has-no-commit', detail: input.checkoutRoot }; |
| `claim-lost` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:396 | if (pid !== null && pidAlive(pid)) return { ok: false, reason: 'claim-lost' }; |
| `claim-owner-failed` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:394 | if (errorCode(error) !== 'EEXIST') return { ok: false, reason: 'claim-owner-failed', detail: errorCode(error) }; |
| `config-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:284 | return { ok: false, reason: 'config-invalid', detail: 'not valid JSON' }; |
| `config-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:277 | return { ok: false, reason: 'config-unreadable', detail: code ?? 'unknown error' }; |
| `conversation-append-failed` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:292 | return { ok: false, reason: 'conversation-append-failed', detail: code ?? 'unknown' }; |
| `conversation-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:102 | if (!isSafeSegment(conversationId)) return { ok: false, reason: 'conversation-id-invalid', detail: conversationId }; |
| `cron-apple-not-on-battery` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:280 | : refuse('cron-apple-not-on-battery', 'a power condition has no calendar form'); |
| `cron-day-fields-and` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:245 | return refuse('cron-day-fields-and', 'cron needs both day fields to match here; launchd matches either'); |
| `cron-empty` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:194 | if (text === '') return refuse('cron-empty'); |
| `cron-field-count` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:207 | return refuse('cron-field-count', `expected ${FIELD_SPECS.length} fields, found ${parts.length}`); |
| `cron-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:133 | if (!NUMBER.test(text)) return refuse('cron-field-invalid', `${spec.name}: ${text}`); |
| `cron-macro-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:201 | if (expanded === undefined) return refuse('cron-macro-unknown', text); |
| `cron-over-cap` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:302 | return refuse('cron-over-cap', `${count} dictionaries exceed the cap of ${DICTIONARY_CAP}; split the schedule`); |
| `cron-percent-stdin` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:195 | if (text.includes('%')) return refuse('cron-percent-stdin', 'cron feeds text after % to stdin; launchd has no such channel'); |
| `cron-reboot` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:279 | ? refuse('cron-reboot', 'launchd RunAtLoad also fires on every load, not only at boot') |
| `cron-single-day-field-unverified` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:255 | 'cron-single-day-field-unverified', |
| `cron-value-out-of-range` | .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:136 | return refuse('cron-value-out-of-range', `${spec.name}: ${value} outside ${spec.min}-${spec.max}`); |
| `cursor-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:377 | return { ok: false, reason: 'cursor-invalid', detail: 'expected true or false' }; |
| `cursor-needs-cron` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:381 | return { ok: false, reason: 'cursor-needs-cron', detail: 'a cursor is handed only to a bot whose trigger is a cron start' }; |
| `cursor-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:174 | 'cursor-unreadable': { reason: 'cursor-unreadable', class: 'operator' }, |
| `daemon-channel-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:171 | return { ok: false, reason: 'daemon-channel-invalid', detail: `expected ${DAEMON_CHANNELS.join(', ')}` }; |
| `decision-marker-empty` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1744 | exit = { reason: 'decision-marker-empty', class: 'author', needsYouItemId: null, refusal: null }; |
| `decision-marker-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:122 | return { ok: false, reason: 'decision-marker-unreadable', detail: `${kind} prints ${format ?? 'no'} output the runner cannot read for a decision` }; |
| `definition-disabled` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1555 | return { ok: false, reason: 'definition-disabled', detail: `${input.botId}'s BOT.md says enabled: false` }; |
| `definition-drifted` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:153 | 'definition-drifted': { reason: 'definition-drifted', class: 'operator' }, |
| `definition-malformed` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:797 | return { ok: false, reason: 'definition-malformed', detail: 'definition-unreadable' }; |
| `definition-missing` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:150 | 'definition-missing': { reason: 'definition-missing', class: null }, |
| `definition-unapproved` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:152 | 'definition-unapproved': { reason: 'definition-unapproved', class: 'operator' }, |
| `definition-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:452 | return { ok: false, reason: 'definition-unreadable', detail: code ?? 'unknown error' } satisfies Refusal; |
| `delivery-channel-unknown` | .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:58 | 'delivery-channel-unknown', |
| `delivery-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:275 | return { ok: false, reason: 'delivery-invalid', detail: `expected ${LOCAL_ONLY} or an object` }; |
| `disabled` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:156 | disabled: { reason: 'disabled', class: null }, |
| `drain-stopped` | .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:443 | return { ok: false, reason: 'drain-stopped', detail: route.detail }; |
| `duplicate-id` | .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts:189 | return { ok: false, reason: 'duplicate-id', detail: `step ${step.id} appears more than once` }; |
| `empty-body` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:351 | if (body === '') return { ok: false, reason: 'empty-body' }; |
| `enabled-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:371 | return { ok: false, reason: 'enabled-invalid', detail: 'expected true or false' }; |
| `enqueue-rename-failed` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:177 | return { ok: false, reason: 'enqueue-rename-failed', detail: errorCode(error) }; |
| `event-id-missing` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:128 | return { ok: false, reason: 'event-id-missing', detail: 'give an event id or a key' }; |
| `event-source-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts:203 | return { ok: false, reason: 'event-source-unknown', detail: `start: ${parsed.detail ?? ''}` }; |
| `executor-config-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:133 | return { ok: false, reason: 'executor-config-invalid', detail: error instanceof Error ? error.message : String(error) }; |
| `executor-kind-native` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:96 | return { ok: false, reason: 'executor-kind-native', detail: 'a native child inherits the full environment' }; |
| `executor-kind-not-allowed` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:99 | return { ok: false, reason: 'executor-kind-not-allowed', detail: kind }; |
| `executor-kind-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:94 | if (!isExecutorKind(kind)) return { ok: false, reason: 'executor-kind-unknown', detail: kind }; |
| `file-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/chain.ts:119 | if (stat.isSymbolicLink()) return { ok: false, reason: 'file-invalid', detail: 'symlink' }; |
| `frontmatter-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:327 | return { ok: false, reason: 'frontmatter-invalid', detail: 'not valid YAML' }; |
| `grant-answer-is-no` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:349 | if (grantScopeFor(input.text, 'once') === 'deny') return { ok: false, reason: 'grant-answer-is-no', detail: input.text.trim() }; |
| `grant-expiry-over-cap` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:347 | if (hours > GRANT_MAX_HOURS) return { ok: false, reason: 'grant-expiry-over-cap', detail: String(hours) }; |
| `grant-expiry-required` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:346 | if (hours === null \|\| hours === undefined \|\| !Number.isInteger(hours) \|\| hours < 1) return { ok: false, reason: 'grant-expiry-required' }; |
| `grant-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518 | if (grantIdParts(grantId) === null) return { ok: false, reason: 'grant-id-invalid', detail: grantId }; |
| `grant-item-unsupported` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:428 | if (unsupported !== null) return { ok: false, reason: 'grant-item-unsupported', detail: unsupported }; |
| `grant-kind-too-wide` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:413 | if (input.kind === 'other') return { ok: false, reason: 'grant-kind-too-wide', detail: 'other' }; |
| `grant-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:522 | if ((error as NodeJS.ErrnoException \| null)?.code === 'ENOENT') return { ok: false, reason: 'grant-unknown', detail: grantId }; |
| `grant-unrevoked` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:523 | return { ok: false, reason: 'grant-unrevoked', detail: error instanceof Error ? error.message : String(error) }; |
| `grant-unwritten` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:428 | return { ok: false, reason: 'grant-unwritten', detail: error instanceof Error ? error.message : String(error) }; |
| `grants-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:496 | return { ok: false, reason: 'grants-unreadable', detail: error instanceof Error ? error.message : String(error) }; |
| `hostname-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1028 | ): { ok: false; reason: 'hostname-invalid'; detail: string } \| null { |
| `id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:335 | if (typeof raw.id !== 'string' \|\| !BOT_ID_PATTERN.test(raw.id)) return { ok: false, reason: 'id-invalid' }; |
| `identity-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:120 | if (!IDENTITY_PATTERN.test(identity)) return { ok: false, reason: 'identity-invalid', detail: 'expected owner/name' }; |
| `identity-missing` | .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:53 | 'identity-missing', |
| `identity-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/identity.ts:63 | if (!IDENTITY_PATTERN.test(pinned)) return { ok: false, reason: 'identity-unknown', detail: `${PINNED_IDENTITY_ENV} is not owner/name` }; |
| `index-binding-failed` | .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:234 | return { ok: false, reason: 'index-binding-failed', detail: error instanceof Error ? error.message : String(error) }; |
| `index-build-failed` | .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:767 | return { ok: false, reason: 'index-build-failed', detail: `${path}: ${errorText(error)}` }; |
| `index-missing` | .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:258 | if (!existsSync(path)) return { ok: false, reason: 'index-missing', detail: path }; |
| `index-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:265 | return { ok: false, reason: 'index-unreadable', detail: `${path}: ${errorText(error)}` }; |
| `intake-enqueue-failed` | .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:619 | if (!request.ok) return { ok: false, reason: 'intake-enqueue-failed' }; |
| `intake-event-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:227 | return { ok: false, reason: 'intake-event-invalid', detail: 'event name' }; |
| `intake-listen-failed` | .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:396 | resolve({ ok: false, reason: 'intake-listen-failed', detail: typeof code === 'string' ? code : 'unknown error' }); |
| `intake-poll-cursor-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:147 | return { ok: false, reason: 'intake-poll-cursor-unreadable' }; |
| `intake-poll-failed` | .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:677 | return { ok: false, reason: 'intake-poll-failed' }; |
| `intake-poll-team-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:359 | if (!CLICKUP_TEAM_ID_PATTERN.test(options.teamId)) return { ok: false, reason: 'intake-poll-team-invalid' }; |
| `intake-port-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1181 | if (input.port !== undefined && pre.agent !== 'intake') return { ok: false, reason: 'intake-port-invalid', detail: 'only an intake:<provider> id takes a port; nothing changed' }; |
| `intake-port-taken` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1190 | if (reserved !== undefined) return { ok: false, reason: 'intake-port-taken', detail: `port ${port} is held by ${reserved}; pick another with --port; nothing changed` }; |
| `intake-provider-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:199 | return { ok: false, reason: 'intake-provider-invalid', detail: `expected ${INTAKE_PROVIDERS.join(', ')}` }; |
| `intake-timestamp-stale` | .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:206 | return { ok: false, reason: 'intake-timestamp-stale', detail: 'missing' }; |
| `interpreter-unresolved` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:643 | return { ok: false, reason: 'interpreter-unresolved', detail: interpreter }; |
| `isolation-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:384 | return { ok: false, reason: 'isolation-invalid', detail: `expected one of ${ISOLATION_VALUES.join(', ')}` }; |
| `isolation-undeclared` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:473 | if (isolation === null) return { ok: false, reason: 'isolation-undeclared' }; |
| `item-answered-differently` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:444 | return { ok: false, reason: 'item-answered-differently', detail: `answered at ${stored.answeredAt}` }; |
| `item-bot-mismatch` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1024 | if (item.value.botId !== botId) return { ok: false, reason: 'item-bot-mismatch' }; |
| `item-busy` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:832 | if (Date.now() >= deadline) return { ok: false, reason: 'item-busy', detail: `held by pid ${busyPid} since ${busySince}` }; |
| `item-expired` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:436 | if (state === 'expired') return { ok: false, reason: 'item-expired', detail: `expired at ${item.expiresAt}` }; |
| `item-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:224 | if (!nonEmptyString(raw[key])) return { ok: false, reason: 'item-field-invalid', detail: key }; |
| `item-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:227 | if (!isSafeSegment(raw.id as string)) return { ok: false, reason: 'item-id-invalid' }; |
| `item-id-not-run-id` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:226 | if (raw.id !== raw.runId) return { ok: false, reason: 'item-id-not-run-id' }; |
| `item-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:219 | if (!isPlainObject(raw)) return { ok: false, reason: 'item-invalid', detail: 'expected an object' }; |
| `item-missing` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:376 | if (code === 'ENOENT') return { ok: false, reason: 'item-missing' }; |
| `item-not-answered` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:557 | if (item.answer === null) return { ok: false, reason: 'item-not-answered' }; |
| `item-unanswered` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:529 | if (input.item.answer === null) return { ok: false, reason: 'item-unanswered', detail: input.item.id }; |
| `item-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:370 | if (!isSafeSegment(input.itemId)) return { ok: false, reason: 'item-unknown', detail: input.itemId }; |
| `item-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:377 | return { ok: false, reason: 'item-unreadable', detail: code ?? 'unknown error' }; |
| `label-held-by-clone` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1379 | return { ok: false, reason: 'label-held-by-clone', detail: `${pre.label} is installed from ${clone}; uninstall it there first. Nothing changed` }; |
| `label-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:218 | if (identity === null \|\| !IDENTITY_PATTERN.test(identity)) return { ok: false, reason: 'label-invalid', detail: 'identity' }; |
| `label-kill-switch` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1371 | reason: 'label-kill-switch', |
| `label-not-hub` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:215 | if (!label.startsWith(LABEL_PREFIX)) return { ok: false, reason: 'label-not-hub' }; |
| `lease-held` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:164 | 'lease-held': { reason: 'lease-held', class: null }, |
| `listen-channel-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:157 | return { ok: false, reason: 'listen-channel-invalid', detail: `expected ${CONFIGURED_CHANNELS.join(', ')}` }; |
| `memory-entry-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:278 | if (invalid !== null) return { ok: false, reason: 'memory-entry-invalid', detail: invalid }; |
| `memory-entry-too-long` | .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:276 | if (text.length > MEMORY_LIMITS.text) return { ok: false, reason: 'memory-entry-too-long', detail: String(text.length) }; |
| `memory-entry-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:342 | if (!ENTRY_ID_PATTERN.test(id)) return { ok: false, reason: 'memory-entry-unknown', detail: id }; |
| `memory-full` | .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:240 | reason: 'memory-full', |
| `memory-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:374 | return { ok: false, reason: 'memory-invalid', detail: 'expected true or false' }; |
| `memory-secret` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:194 | if (secret !== null) return { ok: false, reason: 'memory-secret', detail: secret.name }; |
| `message-empty` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:422 | if (text.trim() === '') return { ok: false, reason: 'message-empty' }; |
| `message-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:200 | return { ok: false, reason: 'message-field-invalid', detail: 'schemaVersion' }; |
| `message-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:195 | if (!isPlainObject(raw)) return { ok: false, reason: 'message-invalid' }; |
| `missing-frontmatter` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:321 | if (!match) return { ok: false, reason: 'missing-frontmatter' }; |
| `missing-id` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:334 | if (raw.id === undefined \|\| raw.id === null \|\| raw.id === '') return { ok: false, reason: 'missing-id' }; |
| `missing-trigger` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:222 | if (raw === undefined \|\| raw === null) return { ok: false, reason: 'missing-trigger' }; |
| `needs-cycle` | .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts:248 | if (cycle !== null) return { ok: false, reason: 'needs-cycle', detail: cycle.join(' -> ') }; |
| `needs-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts:216 | reason: 'needs-unknown', |
| `needs-you-item-without-awaiting-decision` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:362 | if (exit.reason !== RESULT_EVENT_UNRECORDED) return { ok: false, reason: 'needs-you-item-without-awaiting-decision' }; |
| `parked-worktree-missing` | .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:585 | const missing = (detail: string): Result<void> => ({ ok: false, reason: 'parked-worktree-missing', detail }); |
| `path-not-absolute` | .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:315 | return { ok: false, reason: 'path-not-absolute', detail: name }; |
| `path-outside` | .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:238 | return { ok: false, reason: 'path-outside', detail: rel }; |
| `poll-conflict` | .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:130 | \| { ok: false; reason: 'poll-conflict' \| 'poll-failed'; detail: string }; |
| `poll-failed` | .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:692 | reason: 'poll-failed', |
| `posture-refused` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:824 | if (!posture.ok) return { ok: false, reason: 'posture-refused', detail: `${posture.reason}${posture.detail !== undefined ? `: ${posture.detail}` : ''}` }; |
| `posture-unhonorable` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:113 | reason: 'posture-unhonorable', |
| `precheck-failed` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:166 | 'precheck-failed': { reason: 'precheck-failed', class: null }, |
| `precheck-silent` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:167 | 'precheck-silent': { reason: 'precheck-silent', class: null }, |
| `prompt-over-budget` | .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:455 | reason: 'prompt-over-budget', |
| `proposal-draft-missing` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:630 | if (code === 'ENOENT') return { ok: false, reason: 'proposal-draft-missing', detail: name }; |
| `proposal-hidden-character` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:422 | return { ok: false, reason: 'proposal-hidden-character', detail: `${hidden.codePoint} at line ${hidden.line}` }; |
| `proposal-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:233 | return { ok: false, reason: 'proposal-invalid', detail: 'not valid JSON' }; |
| `proposal-missing` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:226 | if (code === 'ENOENT') return { ok: false, reason: 'proposal-missing' }; |
| `proposal-secret` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:418 | if (match !== null) return { ok: false, reason: 'proposal-secret', detail: match.name }; |
| `proposal-stale` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:507 | if (target.kind === 'error') return { ok: false, reason: 'proposal-stale', detail: `${name} (${target.code})` }; |
| `proposal-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:227 | return { ok: false, reason: 'proposal-unreadable', detail: code ?? 'unknown error' }; |
| `proposal-unwritten` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:460 | return { ok: false, reason: 'proposal-unwritten', detail: errorDetail(error) }; |
| `queue-entry-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:168 | return { ok: false, reason: 'queue-entry-invalid', detail: key }; |
| `queue-entry-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:205 | return { ok: false, reason: 'queue-entry-unknown', detail: key }; |
| `queue-key-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:349 | return { ok: false, reason: 'queue-key-invalid', detail: input.key }; |
| `queue-layout-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1276 | if (nested !== undefined) return { ok: false, reason: 'queue-layout-invalid', detail: `${nested} sits inside the watched folder` }; |
| `queue-move-failed` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:135 | return { ok: false, reason: 'queue-move-failed', detail: code }; |
| `read-only-unconfined` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:181 | 'read-only-unconfined': { reason: 'read-only-unconfined', class: 'environment' }, |
| `record-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:327 | if (!isOptionalNameList((record.posture as unknown as Record<string, unknown>).secretsUsed)) return { ok: false, reason: 'record-field-invalid', detail: 'posture.secretsUsed' }; |
| `record-field-missing` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:324 | if (!valid) return { ok: false, reason: 'record-field-missing', detail: group }; |
| `record-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:319 | if (!isPlainObject(raw)) return { ok: false, reason: 'record-invalid', detail: 'expected an object' }; |
| `record-missing` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:525 | if (code === 'ENOENT') return { ok: false, reason: 'record-missing' }; |
| `record-schema-unsupported` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:320 | if (raw.schemaVersion !== 1) return { ok: false, reason: 'record-schema-unsupported' }; |
| `record-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:526 | return { ok: false, reason: 'record-unreadable', detail: code ?? 'unknown error' }; |
| `registered-roots-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:743 | return { ok: false, reason: 'registered-roots-unreadable', detail: `${sharedStatePaths(stateRoot).registeredRoots}: ${detail}; repair or remove it. Nothing changed` }; |
| `request-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:267 | if (typeof raw.prompt !== 'string') return { ok: false, reason: 'request-field-invalid', detail: 'prompt' }; |
| `request-id-mismatch` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:293 | if (raw.id !== requestIdFor(raw.workflowId, raw.idempotencyKey)) return { ok: false, reason: 'request-id-mismatch' }; |
| `request-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:452 | return { ok: false, reason: 'request-invalid', detail: 'not valid JSON' }; |
| `request-kind-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:220 | if (!(REQUEST_KINDS as readonly string[]).includes(kind)) return { ok: false, reason: 'request-kind-invalid' }; |
| `request-name-mismatch` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:456 | if (name !== `${valid.value.id}.json`) return { ok: false, reason: 'request-name-mismatch' }; |
| `request-schema-unsupported` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:263 | if (raw.schemaVersion !== 1) return { ok: false, reason: 'request-schema-unsupported' }; |
| `request-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:446 | return { ok: false, reason: 'request-unreadable', detail: errorCode(error) }; |
| `reserved-id` | .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:59 | 'reserved-id', |
| `result-authority-denied` | .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:148 | return { ok: false, reason: 'result-authority-denied', detail: error instanceof Error ? error.message : String(error) }; |
| `result-binding-failed` | .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:163 | return { ok: false, reason: 'result-binding-failed', detail: error instanceof Error ? error.message : String(error) }; |
| `result-ledger-unbound` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:182 | 'result-ledger-unbound': { reason: 'result-ledger-unbound', class: 'environment' }, |
| `resume-item-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:224 | return { ok: false, reason: 'resume-item-id-invalid' }; |
| `resume-item-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:163 | 'resume-item-invalid': { reason: 'resume-item-invalid', class: 'operator' }, |
| `resume-key-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:227 | return { ok: false, reason: 'resume-key-invalid', detail: 'a resume request keys on its item id' }; |
| `resume-posture-changed` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:186 | 'resume-posture-changed': { reason: 'resume-posture-changed', class: 'author' }, |
| `resume-source-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:222 | if (input.source !== ANSWER_SOURCE) return { ok: false, reason: 'resume-source-invalid', detail: `expected ${ANSWER_SOURCE}` }; |
| `review-already-exists` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:428 | if (kind === 'skill-proposal') return { ok: false, reason: 'review-already-exists', detail: input.runId }; |
| `review-answer-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:185 | return { ok: false, reason: 'review-answer-invalid', detail: text }; |
| `routine-completed` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:158 | 'routine-completed': { reason: 'routine-completed', class: null }, |
| `routine-event-source-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:192 | return { ok: false, reason: 'routine-event-source-unknown', detail: `${String(raw.source)} is not one of ${EVENT_SOURCES.join(', ')}` }; |
| `routine-fatigued` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:157 | 'routine-fatigued': { reason: 'routine-fatigued', class: null }, |
| `routine-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:72 | if (!isPlainObject(raw)) return { ok: false, reason: 'routine-field-invalid', detail: 'routine' }; |
| `routine-floor-15-minutes` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:779 | return { ok: false, reason: 'routine-floor-15-minutes', detail: floorLine.slice(floorName.length) }; |
| `routine-starts-cron-not-first` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:112 | return { ok: false, reason: 'routine-starts-cron-not-first', detail }; |
| `routine-starts-empty` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:83 | return { ok: false, reason: 'routine-starts-empty', detail: 'routine.starts holds no entry' }; |
| `routine-starts-multiple` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:114 | return { ok: false, reason: 'routine-starts-multiple', detail }; |
| `routine-starts-multiple-cron` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:108 | return { ok: false, reason: 'routine-starts-multiple-cron', detail: `routine.starts holds ${starts.length} entries; several cron starts take no other start beside them` }; |
| `routine-tell-with-targets` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:255 | reason: 'routine-tell-with-targets', |
| `routine-trigger-conflict` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:341 | return { ok: false, reason: 'routine-trigger-conflict', detail: 'a routine renders its own trigger, so remove the trigger key' }; |
| `routine-until-check-without-outcome` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:143 | reason: 'routine-until-check-without-outcome', |
| `routine-until-shell-metacharacters` | .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:127 | reason: 'routine-until-shell-metacharacters', |
| `run-folder-not-ignored` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:864 | reason: 'run-folder-not-ignored', |
| `run-folder-refused` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:155 | 'run-folder-refused': { reason: 'run-folder-refused', class: 'environment' }, |
| `run-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:333 | if (!isSafeSegment(record.identity.runId)) return { ok: false, reason: 'run-id-invalid' }; |
| `run-record-missing` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:393 | if (read.reason === 'record-missing') return { ok: false, reason: 'run-record-missing', detail: input.runId }; |
| `runner-error` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1054 | return { kind: 'failed', reason: 'runner-error', class: failureClass, runId: seed.runId, recordPath: path, recursionGuard: false }; |
| `runner-unresolved` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:569 | return { ok: false, reason: 'runner-unresolved', detail: `${repoRunnerPath} not found; run bots from a checkout that holds .skilled/bin/bots.cjs or pass --repo <checkout>` }; |
| `runtime-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:252 | return { ok: false, reason: 'runtime-invalid', detail: 'expected an object with a kind' }; |
| `runtime-kind-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:494 | reason: 'runtime-kind-unknown', |
| `sandbox-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:104 | return { ok: false, reason: 'sandbox-invalid', detail: `expected one of ${SANDBOX_VALUES.join(', ')}` }; |
| `schedule-index-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:137 | if (!Number.isSafeInteger(scheduleIndex) \|\| scheduleIndex < 0) return { ok: false, reason: 'schedule-index-invalid' }; |
| `schedule-not-cron` | .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:216 | if (input.trigger.kind !== 'cron') return { ok: false, reason: 'schedule-not-cron', detail: input.trigger.kind }; |
| `schedule-stale` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:187 | 'schedule-stale': { reason: 'schedule-stale', class: 'operator' }, |
| `schedule-untranslatable` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:815 | if (!translated.ok) return { ok: false, reason: 'schedule-untranslatable', detail: translated.reason }; |
| `scope-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:341 | if (input.scope !== undefined && !standingAsked && !ANSWER_SCOPES.includes(input.scope as AnswerScope)) return { ok: false, reason: 'scope-invalid', detail: String(input.scope) }; |
| `secret-empty` | .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:318 | if (secret.value.trim() === '') return { ok: false, reason: 'secret-empty', detail: `${secretName} holds no value` }; |
| `secret-keychain-unavailable` | .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:170 | return { ok: false, reason: 'secret-keychain-unavailable', detail: 'no keychain program on this host' }; |
| `secret-name-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:415 | return { ok: false, reason: 'secret-name-invalid', detail: 'a secret name takes lowercase letters, digits and hyphens' }; |
| `secret-store-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:450 | if (!allKnown.ok) return { ok: false, reason: 'secret-store-unreadable', detail: allKnown.detail ?? 'the vault could not be read' }; |
| `secret-too-long` | .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:165 | return { ok: false, reason: 'secret-too-long', detail }; |
| `secret-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:172 | 'secret-unknown': { reason: 'secret-unknown', class: 'operator' }, |
| `secret-write-dropped` | .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:175 | return { ok: false, reason: 'secret-write-dropped', detail }; |
| `seen-marker-failed` | .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:519 | return { ok: false, reason: 'seen-marker-failed', detail: typeof code === 'string' ? code : 'unknown error' }; |
| `seen-prune-age-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:299 | return { ok: false, reason: 'seen-prune-age-invalid' }; |
| `setup-busy` | .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:259 | return { ok: false, reason: 'setup-busy', detail: lockFile }; |
| `setup-record-malformed` | .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:150 | return { ok: false, reason: 'setup-record-malformed', detail: path }; |
| `skill-changed` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:179 | 'skill-changed': { reason: 'skill-changed', class: 'operator' }, |
| `skill-exists` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:636 | if (proposal.revisionRead !== null) return { ok: false, reason: 'skill-exists', detail: name }; |
| `skill-target-unsafe` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:573 | return { ok: false, reason: 'skill-target-unsafe', detail: `${name} (${errorDetail(error)})` }; |
| `skill-too-large` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:177 | 'skill-too-large': { reason: 'skill-too-large', class: 'author' }, |
| `skill-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:175 | 'skill-unknown': { reason: 'skill-unknown', class: 'author' }, |
| `skill-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:176 | 'skill-unreadable': { reason: 'skill-unreadable', class: 'environment' }, |
| `skill-unwritten` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:726 | return { ok: false, reason: 'skill-unwritten', detail: errorDetail(error) }; |
| `skilled-tree-is-worktree` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:856 | if (isLinkedWorktree(tree)) return { ok: false, reason: 'skilled-tree-is-worktree' }; |
| `skilled-tree-missing` | .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:854 | if (!existsSync(input.skilledTree)) return { ok: false, reason: 'skilled-tree-missing' }; |
| `skilled-tree-refused` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:717 | return { ok: false, reason: 'skilled-tree-refused', detail: `${runFolder.reason}: ${input.skilledTree}; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` }; |
| `skills-duplicate` | .skilled/skills/system-skilled-bots/runtime/lib/skills.ts:97 | if (names.includes(entry)) return { ok: false, reason: 'skills-duplicate', detail: entry }; |
| `skills-name-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:399 | if (!SKILL_NAME_PATTERN.test(name)) return { ok: false, reason: 'skills-name-invalid', detail: name }; |
| `skills-over-budget` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:178 | 'skills-over-budget': { reason: 'skills-over-budget', class: 'author' }, |
| `skills-too-large` | .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:73 | 'skills-too-large', |
| `skills-unknown` | .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:72 | 'skills-unknown', |
| `slot-count-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts:132 | if (!Number.isInteger(count) \|\| count <= 0) return { ok: false, reason: 'slot-count-invalid' }; |
| `slot-range-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts:77 | return { ok: false, reason: 'slot-range-invalid' }; |
| `source-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:266 | if (typeof raw.source !== 'string' \|\| !SOURCE_PATTERN.test(raw.source)) return { ok: false, reason: 'source-invalid' }; |
| `step-bot-unknown` | .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts:82 | reason: 'step-bot-unknown' \| 'step-precheck-mismatch'; |
| `step-precheck-mismatch` | .skilled/skills/system-skilled-bots/runtime/lib/workflow.ts:330 | reason: 'step-precheck-mismatch', |
| `surface-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:354 | if (resolved === null) return { ok: false, reason: 'surface-invalid', detail: String(input.surface) }; |
| `switches-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:735 | return { ok: false, reason: 'switches-unreadable', detail: (error as NodeJS.ErrnoException \| null)?.code ?? String(error) }; |
| `target-unreadable` | .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:403 | if (target.kind === 'error') return { ok: false, reason: 'target-unreadable', detail: `${targetPath} (${target.code})` }; |
| `throttle-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:421 | if (!Number.isSafeInteger(input.throttleSeconds) \|\| input.throttleSeconds < 1) return { ok: false, reason: 'throttle-invalid' }; |
| `timeout` | .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:910 | : { clean: false, reason: 'timeout', detail: null, class: 'environment', runnerExit, stdout, stderr, elapsedMs, dispatched: true }; |
| `tool-path-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1169 | reason: 'tool-path-invalid', |
| `trigger-events-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:201 | return { ok: false, reason: 'trigger-events-invalid', detail: `expected 1 to ${EVENT_TYPES_MAX} event type names` }; |
| `trigger-expression-missing` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:233 | if (!nonEmptyString(raw.expression)) return { ok: false, reason: 'trigger-expression-missing' }; |
| `trigger-field-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:205 | if (!isPlainObject(raw.field)) return { ok: false, reason: 'trigger-field-invalid', detail: 'expected {path, equals}' }; |
| `trigger-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:223 | if (!isPlainObject(raw)) return { ok: false, reason: 'trigger-invalid', detail: 'expected an object' }; |
| `trigger-kind-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:225 | return { ok: false, reason: 'trigger-kind-invalid', detail: `expected one of ${TRIGGER_KINDS.join(', ')}` }; |
| `trigger-name-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:237 | return { ok: false, reason: 'trigger-name-invalid' }; |
| `trigger-not-cron` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:806 | return { ok: false, reason: 'trigger-not-cron', detail: `${input.botId} has a ${trigger.kind} trigger; nothing to schedule` }; |
| `tunnel-channel-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/label.ts:185 | return { ok: false, reason: 'tunnel-channel-invalid', detail: `expected ${TUNNEL_CHANNELS.join(', ')}` }; |
| `tunnel-kind-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1179 | if (!valid) return { ok: false, reason: 'tunnel-kind-invalid', detail: 'expected a quick tunnel or a named tunnel with a valid name: run bots channel setup whatsapp first; nothing changed' }; |
| `tunnel-name-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:567 | if (spec.kind === 'named' && (typeof spec.name !== 'string' \|\| !TUNNEL_NAME_PATTERN.test(spec.name))) return { ok: false, reason: 'tunnel-name-invalid' }; |
| `unknown` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:560 | { reason: 'unknown', class: 'environment', needsYouItemId: null, refusal: null }, |
| `unknown-key` | .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:197 | if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: unknown }; |
| `utcp-config-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/apps.ts:133 | return { ok: false, reason: 'utcp-config-invalid', detail: messageOf(error) }; |
| `utcp-config-missing` | .skilled/skills/system-skilled-bots/runtime/lib/apps.ts:128 | if (!existsSync(path)) return { ok: false, reason: 'utcp-config-missing', detail: path }; |
| `utcp-config-unrestored` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:984 | return { ok: false, reason: 'utcp-config-unrestored', detail: (restored.stderr ?? '').trim() \|\| 'git did not restore the file' }; |
| `utcp-config-unwritten` | .skilled/skills/system-skilled-bots/runtime/lib/apps.ts:88 | return { ok: false, reason: 'utcp-config-unwritten', detail: messageOf(error) }; |
| `version-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:368 | return { ok: false, reason: 'version-invalid', detail: 'expected X.Y.Z.W' }; |
| `workflow-id-invalid` | .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:2015 | if (!BOT_ID_PATTERN.test(input.workflowId)) return { ok: false, reason: 'workflow-id-invalid', detail: input.workflowId }; |
| `worktree-base-inside-checkout` | .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:332 | return { ok: false, reason: 'worktree-base-inside-checkout', detail: `${source} base ${base} is inside ${inside}` }; |
| `worktree-base-inside-skilled-tree` | .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:337 | return { ok: false, reason: 'worktree-base-inside-skilled-tree', detail: `${source} base ${base} is inside ${input.skilledTree}` }; |
| `worktree-base-unconfigured` | .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:321 | reason: 'worktree-base-unconfigured', |
| `worktree-kept-without-reason` | .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:474 | return { ok: false, reason: 'worktree-kept-without-reason' }; |
| `worktree-refused` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:183 | 'worktree-refused': { reason: 'worktree-refused', class: 'operator' }, |
| `worktree-setup-failed` | .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:184 | 'worktree-setup-failed': { reason: 'worktree-setup-failed', class: 'environment' }, |
| `worktree-shared-paths-unresolved` | .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:57 | 'worktree-shared-paths-unresolved', |

## Crate key table

110 rows, one per `Row` in `SHELL_ROWS`, `LIST_ROWS`, `OVERLAY_ROWS` and `CHAT_ROWS`. The `Row` fixtures under `#[cfg(test)]` at .skilled/crates/bots-tui/src/keys.rs:1382 are left out.

| Context | Key | When | Action | Label | Footer line | Where |
|---|---|---|---|---|---|---|
| Context::Main | KeyMatch::Exact(Key::Alt('1')) | &[] | Action::SelectTab(Tab::Activity) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:19 |
| Context::Main | KeyMatch::Exact(Key::Alt('2')) | &[] | Action::SelectTab(Tab::Inbox) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:27 |
| Context::Main | KeyMatch::Exact(Key::Alt('3')) | &[] | Action::SelectTab(Tab::Routines) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:35 |
| Context::Main | KeyMatch::Exact(Key::Alt('4')) | &[] | Action::SelectTab(Tab::Chat) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:43 |
| Context::Main | KeyMatch::Exact(Key::Char('[')) | &[] | Action::PrevTab | "[ ] cycle" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:51 |
| Context::Main | KeyMatch::Exact(Key::Char(']')) | &[] | Action::NextTab | "[ ] cycle" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:59 |
| Context::Main | KeyMatch::Exact(Key::Char('/')) | &[] | Action::OpenPalette | "/ commands" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:67 |
| Context::Main | KeyMatch::Exact(Key::Ctrl('p')) | &[] | Action::OpenPalette | "Ctrl+P commands" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:75 |
| Context::Main | KeyMatch::Exact(Key::Char('?')) | &[] | Action::OpenHelp | "? help" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:83 |
| Context::Main | KeyMatch::Exact(Key::Char('r')) | &[] | Action::Refresh | "r refresh" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:91 |
| Context::Main | KeyMatch::Exact(Key::Ctrl('c')) | &[] | Action::Exit(ExitKey::CtrlC) | "Ctrl+C exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:99 |
| Context::Main | KeyMatch::Exact(Key::Ctrl('l')) | &[] | Action::Redraw | "Ctrl+L redraw" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:107 |
| Context::Main | KeyMatch::Exact(Key::Ctrl('z')) | &[] | Action::Suspend | "Ctrl+Z suspend" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:115 |
| Context::Main | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Exit(ExitKey::CtrlD) | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:123 |
| Context::Main | KeyMatch::Exact(Key::Up) | &[When::ChatTab] | Action::MoveUp | "↑↓ scroll" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:731 |
| Context::Main | KeyMatch::Exact(Key::Down) | &[When::ChatTab] | Action::MoveDown | "↑↓ scroll" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:739 |
| Context::Main | KeyMatch::Exact(Key::PageUp) | &[When::ChatTab] | Action::PageUp | "PgUp/PgDn page" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:747 |
| Context::Main | KeyMatch::Exact(Key::PageDown) | &[When::ChatTab] | Action::PageDown | "PgUp/PgDn page" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:755 |
| Context::Main | KeyMatch::Exact(Key::Enter) | &[When::ChatTab] | Action::EnterText | "Enter type" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:763 |
| Context::Main | KeyMatch::Exact(Key::Char('b')) | &[When::ChatTab] | Action::ChatPick | "b bot" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:771 |
| Context::Inbox | KeyMatch::Exact(Key::Alt('1')) | &[] | Action::SelectTab(Tab::Activity) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:131 |
| Context::Inbox | KeyMatch::Exact(Key::Alt('2')) | &[] | Action::SelectTab(Tab::Inbox) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:139 |
| Context::Inbox | KeyMatch::Exact(Key::Alt('3')) | &[] | Action::SelectTab(Tab::Routines) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:147 |
| Context::Inbox | KeyMatch::Exact(Key::Alt('4')) | &[] | Action::SelectTab(Tab::Chat) | "Alt+1..4 tabs" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:155 |
| Context::Inbox | KeyMatch::Exact(Key::Char('[')) | &[] | Action::PrevTab | "[ ] cycle" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:163 |
| Context::Inbox | KeyMatch::Exact(Key::Char(']')) | &[] | Action::NextTab | "[ ] cycle" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:171 |
| Context::Inbox | KeyMatch::Exact(Key::Char('/')) | &[] | Action::OpenPalette | "/ commands" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:179 |
| Context::Inbox | KeyMatch::Exact(Key::Ctrl('p')) | &[] | Action::OpenPalette | "Ctrl+P commands" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:187 |
| Context::Inbox | KeyMatch::Exact(Key::Char('?')) | &[] | Action::OpenHelp | "? help" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:195 |
| Context::Inbox | KeyMatch::Exact(Key::Char('r')) | &[] | Action::Refresh | "r refresh" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:203 |
| Context::Inbox | KeyMatch::Exact(Key::Ctrl('c')) | &[] | Action::Exit(ExitKey::CtrlC) | "Ctrl+C exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:211 |
| Context::Inbox | KeyMatch::Exact(Key::Ctrl('l')) | &[] | Action::Redraw | "Ctrl+L redraw" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:219 |
| Context::Inbox | KeyMatch::Exact(Key::Ctrl('z')) | &[] | Action::Suspend | "Ctrl+Z suspend" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:227 |
| Context::Inbox | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Exit(ExitKey::CtrlD) | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:235 |
| Context::List | KeyMatch::Exact(Key::Up) | &[] | Action::MoveUp | "↑↓ jk select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:439 |
| Context::List | KeyMatch::Exact(Key::Down) | &[] | Action::MoveDown | "↑↓ jk select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:447 |
| Context::List | KeyMatch::Exact(Key::Char('k')) | &[] | Action::MoveUp | "↑↓ jk select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:455 |
| Context::List | KeyMatch::Exact(Key::Char('j')) | &[] | Action::MoveDown | "↑↓ jk select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:463 |
| Context::List | KeyMatch::Exact(Key::PageUp) | &[] | Action::PageUp | "PgUp/PgDn page" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:471 |
| Context::List | KeyMatch::Exact(Key::PageDown) | &[] | Action::PageDown | "PgUp/PgDn page" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:479 |
| Context::List | KeyMatch::Exact(Key::Enter) | &[When::InboxTab] | Action::OpenItem | "Enter open" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:487 |
| Context::List | KeyMatch::Exact(Key::Enter) | &[] | Action::Drill | "Enter open" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:495 |
| Context::Overlay | KeyMatch::Exact(Key::Up) | &[ | Action::MoveUp | "↑↓ move" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:507 |
| Context::Overlay | KeyMatch::Exact(Key::Down) | &[ | Action::MoveDown | "↑↓ move" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:520 |
| Context::Overlay | KeyMatch::Digit | &[ | Action::Pick(0) | "1-9 pick" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:533 |
| Context::Overlay | KeyMatch::Exact(Key::Char('t')) | &[ | Action::EnterText | "t type" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:546 |
| Context::Overlay | KeyMatch::Exact(Key::Char('n')) | &[ | Action::Deny | "n deny" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:559 |
| Context::Overlay | KeyMatch::Exact(Key::Char('y')) | &[ | Action::ApproveOnce | "y approve once" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:572 |
| Context::Overlay | KeyMatch::Exact(Key::Enter) | &[When::Confirming] | Action::GrantConfirm | "Enter confirm" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:586 |
| Context::Overlay | KeyMatch::Exact(Key::Esc) | &[When::Confirming] | Action::GrantBack | "Esc back" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:594 |
| Context::Overlay | KeyMatch::Printable | &[When::Typing] | Action::TypeChar(' ') | "type answer" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:602 |
| Context::Overlay | KeyMatch::Exact(Key::Enter) | &[When::Typing] | Action::SendText | "Enter send" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:610 |
| Context::Overlay | KeyMatch::Exact(Key::Backspace) | &[When::Typing] | Action::DeleteChar | "Bksp delete" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:618 |
| Context::Overlay | KeyMatch::Exact(Key::Esc) | &[When::NotConfirming] | Action::Close | "Esc close" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:626 |
| Context::Overlay | KeyMatch::Exact(Key::Left) | &[When::Typing] | Action::CaretLeft | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:634 |
| Context::Overlay | KeyMatch::Exact(Key::Right) | &[When::Typing] | Action::CaretRight | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:642 |
| Context::Overlay | KeyMatch::Exact(Key::Home) | &[When::Typing] | Action::CaretHome | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:650 |
| Context::Overlay | KeyMatch::Exact(Key::End) | &[When::Typing] | Action::CaretEnd | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:658 |
| Context::Overlay | KeyMatch::Exact(Key::Enter) | &[ | Action::PickRow | "Enter pick" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:666 |
| Context::Overlay | KeyMatch::Exact(Key::PageUp) | &[] | Action::PageUp | "PgUp/PgDn page" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:679 |
| Context::Overlay | KeyMatch::Exact(Key::PageDown) | &[] | Action::PageDown | "PgUp/PgDn page" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:687 |
| Context::Overlay | KeyMatch::Exact(Key::Ctrl('c')) | &[] | Action::Close | "Ctrl+C close" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:695 |
| Context::Overlay | KeyMatch::Exact(Key::Ctrl('l')) | &[] | Action::Redraw | "Ctrl+L redraw" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:703 |
| Context::Overlay | KeyMatch::Exact(Key::Ctrl('z')) | &[] | Action::Suspend | "Ctrl+Z suspend" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:711 |
| Context::Overlay | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Exit(ExitKey::CtrlD) | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:719 |
| Context::Palette | KeyMatch::Exact(Key::Up) | &[When::NotConfirming] | Action::PaletteUp | "↑↓ select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:243 |
| Context::Palette | KeyMatch::Exact(Key::Down) | &[When::NotConfirming] | Action::PaletteDown | "↑↓ select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:251 |
| Context::Palette | KeyMatch::Printable | &[When::NotConfirming] | Action::PaletteType(' ') | "type to filter" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:259 |
| Context::Palette | KeyMatch::Exact(Key::Backspace) | &[When::NotConfirming] | Action::PaletteDelete | "Bksp delete" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:267 |
| Context::Palette | KeyMatch::Exact(Key::Enter) | &[When::NotConfirming] | Action::PaletteRun | "Enter select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:275 |
| Context::Palette | KeyMatch::Exact(Key::Esc) | &[When::NotConfirming] | Action::Close | "Esc close" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:283 |
| Context::Palette | KeyMatch::Exact(Key::Enter) | &[When::Confirming] | Action::PaletteConfirm | "Enter confirm" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:291 |
| Context::Palette | KeyMatch::Exact(Key::Esc) | &[When::Confirming] | Action::PaletteBack | "Esc back" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:299 |
| Context::Palette | KeyMatch::Exact(Key::Char('y')) | &[When::Confirming] | Action::PaletteConfirm | "y run" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:307 |
| Context::Palette | KeyMatch::Exact(Key::Ctrl('c')) | &[] | Action::Close | "Ctrl+C close" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:315 |
| Context::Palette | KeyMatch::Exact(Key::Ctrl('l')) | &[] | Action::Redraw | "Ctrl+L redraw" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:323 |
| Context::Palette | KeyMatch::Exact(Key::Ctrl('z')) | &[] | Action::Suspend | "Ctrl+Z suspend" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:331 |
| Context::Palette | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Exit(ExitKey::CtrlD) | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:339 |
| Context::Chat | KeyMatch::Printable | &[When::Typing] | Action::TypeChar(' ') | "type message" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:779 |
| Context::Chat | KeyMatch::Exact(Key::Enter) | &[When::Typing, When::NotSending] | Action::SendText | "Enter send" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:787 |
| Context::Chat | KeyMatch::Exact(Key::Up) | &[When::Typing] | Action::ChatHistoryUp | "↑↓ history" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:795 |
| Context::Chat | KeyMatch::Exact(Key::Down) | &[When::Typing] | Action::ChatHistoryDown | "↑↓ history" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:803 |
| Context::Chat | KeyMatch::Exact(Key::Backspace) | &[When::Typing] | Action::DeleteChar | "Bksp delete" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:811 |
| Context::Chat | KeyMatch::Exact(Key::Esc) | &[When::Typing] | Action::Close | "Esc leave" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:819 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('u')) | &[When::Typing] | Action::ChatClear | "Ctrl+U clear" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:827 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('j')) | &[When::Typing] | Action::TypeChar('\n') | "Ctrl+J new line" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:835 |
| Context::Chat | KeyMatch::Exact(Key::Left) | &[When::Typing] | Action::CaretLeft | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:843 |
| Context::Chat | KeyMatch::Exact(Key::Right) | &[When::Typing] | Action::CaretRight | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:851 |
| Context::Chat | KeyMatch::Exact(Key::Home) | &[When::Typing] | Action::CaretHome | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:859 |
| Context::Chat | KeyMatch::Exact(Key::End) | &[When::Typing] | Action::CaretEnd | "←→ Home End move" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:867 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('c')) | &[When::Typing] | Action::Close | "Ctrl+C leave" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:875 |
| Context::Chat | KeyMatch::Exact(Key::Up) | &[When::Picking] | Action::MoveUp | "↑↓ select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:883 |
| Context::Chat | KeyMatch::Exact(Key::Down) | &[When::Picking] | Action::MoveDown | "↑↓ select" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:891 |
| Context::Chat | KeyMatch::Exact(Key::Enter) | &[When::Picking] | Action::ChatChoose | "Enter choose" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:899 |
| Context::Chat | KeyMatch::Exact(Key::Esc) | &[When::Picking] | Action::Close | "Esc close" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:907 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('c')) | &[When::Picking] | Action::Close | "Ctrl+C close" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:915 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('l')) | &[] | Action::Redraw | "Ctrl+L redraw" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:923 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('z')) | &[] | Action::Suspend | "Ctrl+Z suspend" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:931 |
| Context::Chat | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Exit(ExitKey::CtrlD) | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:939 |
| Context::Help | KeyMatch::Exact(Key::Up) | &[] | Action::HelpUp | "↑↓ scroll" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:347 |
| Context::Help | KeyMatch::Exact(Key::Down) | &[] | Action::HelpDown | "↑↓ scroll" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:355 |
| Context::Help | KeyMatch::Exact(Key::PageUp) | &[] | Action::HelpPageUp | "PgUp/PgDn page" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:363 |
| Context::Help | KeyMatch::Exact(Key::PageDown) | &[] | Action::HelpPageDown | "PgUp/PgDn page" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:371 |
| Context::Help | KeyMatch::Exact(Key::Char('?')) | &[] | Action::Close | "Esc/? close" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:379 |
| Context::Help | KeyMatch::Exact(Key::Esc) | &[] | Action::Close | "Esc/? close" | FooterLine::One | .skilled/crates/bots-tui/src/keys.rs:387 |
| Context::Help | KeyMatch::Exact(Key::Ctrl('c')) | &[] | Action::Close | "Ctrl+C close" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:395 |
| Context::Help | KeyMatch::Exact(Key::Ctrl('l')) | &[] | Action::Redraw | "Ctrl+L redraw" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:403 |
| Context::Help | KeyMatch::Exact(Key::Ctrl('z')) | &[] | Action::Suspend | "Ctrl+Z suspend" | FooterLine::Help | .skilled/crates/bots-tui/src/keys.rs:411 |
| Context::Help | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Exit(ExitKey::CtrlD) | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:419 |
| Context::TooSmall | KeyMatch::Exact(Key::Ctrl('d')) | &[] | Action::Quit | "Ctrl+D exit" | FooterLine::Two | .skilled/crates/bots-tui/src/keys.rs:427 |

## Screen footer, help panel and palette labels

Every label string the screen draws, with the line that holds it. A label with a placeholder is written as the format string the code holds, and the backticks keep the leading and trailing spaces the frame draws.

### Footer key labels

| Label | Where | Drawn by |
|---|---|---|
| `Alt+1..4 tabs` | .skilled/crates/bots-tui/src/keys.rs:19 | FooterLine::One in Context::Main |
| `[ ] cycle` | .skilled/crates/bots-tui/src/keys.rs:51 | FooterLine::One in Context::Main |
| `/ commands` | .skilled/crates/bots-tui/src/keys.rs:67 | FooterLine::Two in Context::Main |
| `? help` | .skilled/crates/bots-tui/src/keys.rs:83 | FooterLine::Two in Context::Main |
| `Ctrl+C exit` | .skilled/crates/bots-tui/src/keys.rs:99 | FooterLine::Two in Context::Main |
| `Ctrl+D exit` | .skilled/crates/bots-tui/src/keys.rs:123 | FooterLine::Two in Context::Main |
| `↑↓ scroll` | .skilled/crates/bots-tui/src/keys.rs:731 | FooterLine::One in Context::Main |
| `PgUp/PgDn page` | .skilled/crates/bots-tui/src/keys.rs:747 | FooterLine::One in Context::Main |
| `Enter type` | .skilled/crates/bots-tui/src/keys.rs:763 | FooterLine::One in Context::Main |
| `b bot` | .skilled/crates/bots-tui/src/keys.rs:771 | FooterLine::Two in Context::Main |
| `↑↓ jk select` | .skilled/crates/bots-tui/src/keys.rs:439 | FooterLine::One in Context::List |
| `Enter open` | .skilled/crates/bots-tui/src/keys.rs:487 | FooterLine::One in Context::List |
| `↑↓ move` | .skilled/crates/bots-tui/src/keys.rs:507 | FooterLine::One in Context::Overlay |
| `1-9 pick` | .skilled/crates/bots-tui/src/keys.rs:533 | FooterLine::One in Context::Overlay |
| `t type` | .skilled/crates/bots-tui/src/keys.rs:546 | FooterLine::One in Context::Overlay |
| `n deny` | .skilled/crates/bots-tui/src/keys.rs:559 | FooterLine::One in Context::Overlay |
| `y approve once` | .skilled/crates/bots-tui/src/keys.rs:572 | FooterLine::One in Context::Overlay |
| `Enter confirm` | .skilled/crates/bots-tui/src/keys.rs:586 | FooterLine::One in Context::Overlay |
| `Esc back` | .skilled/crates/bots-tui/src/keys.rs:594 | FooterLine::One in Context::Overlay |
| `type answer` | .skilled/crates/bots-tui/src/keys.rs:602 | FooterLine::One in Context::Overlay |
| `Enter send` | .skilled/crates/bots-tui/src/keys.rs:610 | FooterLine::One in Context::Overlay |
| `Bksp delete` | .skilled/crates/bots-tui/src/keys.rs:618 | FooterLine::One in Context::Overlay |
| `Esc close` | .skilled/crates/bots-tui/src/keys.rs:626 | FooterLine::One in Context::Overlay |
| `←→ Home End move` | .skilled/crates/bots-tui/src/keys.rs:634 | FooterLine::Two in Context::Overlay |
| `Enter pick` | .skilled/crates/bots-tui/src/keys.rs:666 | FooterLine::Two in Context::Overlay |
| `Ctrl+C close` | .skilled/crates/bots-tui/src/keys.rs:695 | FooterLine::Two in Context::Overlay |
| `↑↓ select` | .skilled/crates/bots-tui/src/keys.rs:243 | FooterLine::One in Context::Palette |
| `type to filter` | .skilled/crates/bots-tui/src/keys.rs:259 | FooterLine::One in Context::Palette |
| `Enter select` | .skilled/crates/bots-tui/src/keys.rs:275 | FooterLine::One in Context::Palette |
| `type message` | .skilled/crates/bots-tui/src/keys.rs:779 | FooterLine::One in Context::Chat |
| `↑↓ history` | .skilled/crates/bots-tui/src/keys.rs:795 | FooterLine::One in Context::Chat |
| `Esc leave` | .skilled/crates/bots-tui/src/keys.rs:819 | FooterLine::One in Context::Chat |
| `Ctrl+U clear` | .skilled/crates/bots-tui/src/keys.rs:827 | FooterLine::One in Context::Chat |
| `Ctrl+J new line` | .skilled/crates/bots-tui/src/keys.rs:835 | FooterLine::Two in Context::Chat |
| `Ctrl+C leave` | .skilled/crates/bots-tui/src/keys.rs:875 | FooterLine::Two in Context::Chat |
| `Enter choose` | .skilled/crates/bots-tui/src/keys.rs:899 | FooterLine::One in Context::Chat |
| `Esc/? close` | .skilled/crates/bots-tui/src/keys.rs:379 | FooterLine::One in Context::Help |

### Help panel labels

| Label | Where | Drawn by |
|---|---|---|
| `Alt+1..4 tabs` | .skilled/crates/bots-tui/src/keys.rs:19 | help panel row, Context::Main |
| `[ ] cycle` | .skilled/crates/bots-tui/src/keys.rs:51 | help panel row, Context::Main |
| `/ commands` | .skilled/crates/bots-tui/src/keys.rs:67 | help panel row, Context::Main |
| `Ctrl+P commands` | .skilled/crates/bots-tui/src/keys.rs:75 | help panel row, Context::Main |
| `? help` | .skilled/crates/bots-tui/src/keys.rs:83 | help panel row, Context::Main |
| `r refresh` | .skilled/crates/bots-tui/src/keys.rs:91 | help panel row, Context::Main |
| `Ctrl+C exit` | .skilled/crates/bots-tui/src/keys.rs:99 | help panel row, Context::Main |
| `Ctrl+L redraw` | .skilled/crates/bots-tui/src/keys.rs:107 | help panel row, Context::Main |
| `Ctrl+Z suspend` | .skilled/crates/bots-tui/src/keys.rs:115 | help panel row, Context::Main |
| `Ctrl+D exit` | .skilled/crates/bots-tui/src/keys.rs:123 | help panel row, Context::Main |
| `↑↓ scroll` | .skilled/crates/bots-tui/src/keys.rs:731 | help panel row, Context::Main |
| `PgUp/PgDn page` | .skilled/crates/bots-tui/src/keys.rs:747 | help panel row, Context::Main |
| `Enter type` | .skilled/crates/bots-tui/src/keys.rs:763 | help panel row, Context::Main |
| `b bot` | .skilled/crates/bots-tui/src/keys.rs:771 | help panel row, Context::Main |
| `↑↓ jk select` | .skilled/crates/bots-tui/src/keys.rs:439 | help panel row, Context::List |
| `Enter open` | .skilled/crates/bots-tui/src/keys.rs:487 | help panel row, Context::List |
| `↑↓ move` | .skilled/crates/bots-tui/src/keys.rs:507 | help panel row, Context::Overlay |
| `1-9 pick` | .skilled/crates/bots-tui/src/keys.rs:533 | help panel row, Context::Overlay |
| `t type` | .skilled/crates/bots-tui/src/keys.rs:546 | help panel row, Context::Overlay |
| `n deny` | .skilled/crates/bots-tui/src/keys.rs:559 | help panel row, Context::Overlay |
| `y approve once` | .skilled/crates/bots-tui/src/keys.rs:572 | help panel row, Context::Overlay |
| `Enter confirm` | .skilled/crates/bots-tui/src/keys.rs:586 | help panel row, Context::Overlay |
| `Esc back` | .skilled/crates/bots-tui/src/keys.rs:594 | help panel row, Context::Overlay |
| `type answer` | .skilled/crates/bots-tui/src/keys.rs:602 | help panel row, Context::Overlay |
| `Enter send` | .skilled/crates/bots-tui/src/keys.rs:610 | help panel row, Context::Overlay |
| `Bksp delete` | .skilled/crates/bots-tui/src/keys.rs:618 | help panel row, Context::Overlay |
| `Esc close` | .skilled/crates/bots-tui/src/keys.rs:626 | help panel row, Context::Overlay |
| `←→ Home End move` | .skilled/crates/bots-tui/src/keys.rs:634 | help panel row, Context::Overlay |
| `Enter pick` | .skilled/crates/bots-tui/src/keys.rs:666 | help panel row, Context::Overlay |
| `Ctrl+C close` | .skilled/crates/bots-tui/src/keys.rs:695 | help panel row, Context::Overlay |
| `↑↓ select` | .skilled/crates/bots-tui/src/keys.rs:243 | help panel row, Context::Palette |
| `type to filter` | .skilled/crates/bots-tui/src/keys.rs:259 | help panel row, Context::Palette |
| `Enter select` | .skilled/crates/bots-tui/src/keys.rs:275 | help panel row, Context::Palette |
| `y run` | .skilled/crates/bots-tui/src/keys.rs:307 | help panel row, Context::Palette |
| `type message` | .skilled/crates/bots-tui/src/keys.rs:779 | help panel row, Context::Chat |
| `↑↓ history` | .skilled/crates/bots-tui/src/keys.rs:795 | help panel row, Context::Chat |
| `Esc leave` | .skilled/crates/bots-tui/src/keys.rs:819 | help panel row, Context::Chat |
| `Ctrl+U clear` | .skilled/crates/bots-tui/src/keys.rs:827 | help panel row, Context::Chat |
| `Ctrl+J new line` | .skilled/crates/bots-tui/src/keys.rs:835 | help panel row, Context::Chat |
| `Ctrl+C leave` | .skilled/crates/bots-tui/src/keys.rs:875 | help panel row, Context::Chat |
| `Enter choose` | .skilled/crates/bots-tui/src/keys.rs:899 | help panel row, Context::Chat |
| `Esc/? close` | .skilled/crates/bots-tui/src/keys.rs:379 | help panel row, Context::Help |

### Palette labels

| Label | Where | Drawn by |
|---|---|---|
| ` Commands ` | .skilled/crates/bots-tui/src/view/mod.rs:387 | palette border title |
| ` {} of {} ` | .skilled/crates/bots-tui/src/view/mod.rs:384 | palette border, a row armed |
| ` {matches} matches ` | .skilled/crates/bots-tui/src/view/mod.rs:383 | palette border, no row armed |
| ` 0 matches ` | .skilled/crates/bots-tui/src/view/mod.rs:382 | palette border, empty list |
| `/{}` | .skilled/crates/bots-tui/src/view/mod.rs:405 | palette filter line |
| `Nothing matches {}.` | .skilled/crates/bots-tui/src/view/mod.rs:412 | palette body, filter matches nothing |
| `Send bots {} -- {}? Nothing is sent before Enter or y.` | .skilled/crates/bots-tui/src/view/mod.rs:158 | palette confirm line |
| `confirm  {line}` | .skilled/crates/bots-tui/src/view/mod.rs:163 | palette confirm line label |

### Header labels

| Label | Where | Drawn by |
|---|---|---|
| `bots \u{b7} {bots} \u{b7} index {age}` | .skilled/crates/bots-tui/src/view/header.rs:83 | header left |
| `1 bot` | .skilled/crates/bots-tui/src/view/header.rs:67 | header left, one bot |
| `{count} bots` | .skilled/crates/bots-tui/src/view/header.rs:69 | header left, any other count |
| `never` | .skilled/crates/bots-tui/src/view/header.rs:77 | header left, no index time |
| `?` | .skilled/crates/bots-tui/src/view/header.rs:80 | header left, unparsed index time |
| `status failed` | .skilled/crates/bots-tui/src/view/header.rs:90 | header right, failed status read |
| `stale {}` | .skilled/crates/bots-tui/src/view/header.rs:49 | header right, stale index |
| `listener down: {}` | .skilled/crates/bots-tui/src/view/header.rs:116 | header right, a listener down |
| `{} ago` | .skilled/crates/bots-tui/src/view/header.rs:41 | header age |
| `in {}` | .skilled/crates/bots-tui/src/view/header.rs:43 | header age, ahead |
| `{s}s` | .skilled/crates/bots-tui/src/view/header.rs:28 | header age unit, under a minute |
| `{}m` | .skilled/crates/bots-tui/src/view/header.rs:30 | header age unit, under an hour |
| `{}h` | .skilled/crates/bots-tui/src/view/header.rs:32 | header age unit, under a day |
| `{}d` | .skilled/crates/bots-tui/src/view/header.rs:34 | header age unit, a day or more |

### First-run page labels

| Label | Where | Drawn by |
|---|---|---|
| `First run \u{b7} no bot in this repository yet` | .skilled/crates/bots-tui/src/view/panes.rs:106 | first-run page title |
| `  {ok} bots CLI       answered the status read` | .skilled/crates/bots-tui/src/view/panes.rs:601 | first-run page line |
| `  {ok} status index   built` | .skilled/crates/bots-tui/src/view/panes.rs:596 | first-run page line |
| `  {miss} status index   not built yet: bots status --rebuild builds it` | .skilled/crates/bots-tui/src/view/panes.rs:597 | first-run page line |
| `  {miss} bot            none installed: /bots:create writes the first one` | .skilled/crates/bots-tui/src/view/panes.rs:603 | first-run page line |
| `  bots setup sets up this repository and its first bot.` | .skilled/crates/bots-tui/src/view/panes.rs:605 | first-run page line |
| `  The tabs fill in once a bot is installed.` | .skilled/crates/bots-tui/src/view/panes.rs:606 | first-run page line |
| `Detail` | .skilled/crates/bots-tui/src/view/panes.rs:486 | first-run page detail column, and every pane detail column |
| `No row selected.` | .skilled/crates/bots-tui/src/view/panes.rs:112 | first-run page detail column, and every pane detail column |

### Screen chrome labels

| Label | Where | Drawn by |
|---|---|---|
| `Keys \u{b7} {tab} tab` | .skilled/crates/bots-tui/src/state.rs:1563 | help panel border title |
| `Typing a message` | .skilled/crates/bots-tui/src/state.rs:1514 | help panel group heading |
| `Choosing a bot` | .skilled/crates/bots-tui/src/state.rs:1514 | help panel group heading |
| `Answering a prompt` | .skilled/crates/bots-tui/src/state.rs:1540 | help panel group heading |
| `Command menu` | .skilled/crates/bots-tui/src/state.rs:1551 | help panel group heading |
| ` \u{2191}{above} ` | .skilled/crates/bots-tui/src/view/mod.rs:485 | help panel border, rows hidden above |
| ` \u{2193}{below} ` | .skilled/crates/bots-tui/src/view/mod.rs:488 | help panel border, rows hidden below |
| ` \u{b7} ` | .skilled/crates/bots-tui/src/view/footer.rs:27 | footer label separator |
| `{} working{SEPARATOR}read {}` | .skilled/crates/bots-tui/src/view/footer.rs:119 | status row |
| `Re-run: {rerun}` | .skilled/crates/bots-tui/src/view/footer.rs:152 | status row, after a failed answer |
| `Second {key} quits` | .skilled/crates/bots-tui/src/state.rs:1242 | status row, exit hint |
| `Second {key} quits and drops the unsent draft to {}` | .skilled/crates/bots-tui/src/state.rs:1235 | status row, exit hint with a draft |
| `{key} again drops draft` | .skilled/crates/bots-tui/src/state.rs:1239 | status row, exit hint, narrow |
| `! {count} {noun} \u{b7} {} \u{2192} inbox` | .skilled/crates/bots-tui/src/view/banner.rs:68 | banner row |
| `pending approval` | .skilled/crates/bots-tui/src/view/banner.rs:63 | banner row, one item |
| `pending approvals` | .skilled/crates/bots-tui/src/view/banner.rs:65 | banner row, more than one |
| `1 Activity` | .skilled/crates/bots-tui/src/view/tabs.rs:18 | tab bar |
| `2 Inbox` | .skilled/crates/bots-tui/src/view/tabs.rs:19 | tab bar |
| `3 Routines` | .skilled/crates/bots-tui/src/view/tabs.rs:20 | tab bar |
| `4 Chat` | .skilled/crates/bots-tui/src/view/tabs.rs:21 | tab bar |
| `[{label}]` | .skilled/crates/bots-tui/src/view/tabs.rs:32 | tab bar, active tab |
| `Too small · Ctrl+D exit` | .skilled/crates/bots-tui/src/view/mod.rs:40 | too-small screen |
| ` Approval ` | .skilled/crates/bots-tui/src/view/overlay.rs:345 | answer overlay border, a decision |
| ` Question ` | .skilled/crates/bots-tui/src/view/overlay.rs:347 | answer overlay border, a choice |
| `ready` | .skilled/crates/bots-tui/src/view/overlay.rs:72 | answer overlay status line |
| `typing \u{b7} single-key shortcuts paused` | .skilled/crates/bots-tui/src/view/overlay.rs:73 | answer overlay status line |
| `sending\u{2026}  keys locked` | .skilled/crates/bots-tui/src/view/overlay.rs:74 | answer overlay status line |
| `This item is no longer open. Esc closes.` | .skilled/crates/bots-tui/src/view/overlay.rs:76 | answer overlay status line |
| `waiting for Enter \u{b7} nothing is written yet` | .skilled/crates/bots-tui/src/view/overlay.rs:381 | answer overlay status line, confirm |
| `Approve once` | .skilled/crates/bots-tui/src/state.rs:2924 | answer overlay row |
| `Approve and stop asking for {} from {} until {}` | .skilled/crates/bots-tui/src/state.rs:2932 | answer overlay row |
| `Deny` | .skilled/crates/bots-tui/src/state.rs:2939 | answer overlay row |
| `Type an answer\u{2026}` | .skilled/crates/bots-tui/src/state.rs:2940 | answer overlay row |
| `Approve this and stop asking for {} from {} until {}?` | .skilled/crates/bots-tui/src/view/overlay.rs:94 | answer overlay confirm line |
| `status` | .skilled/crates/bots-tui/src/view/overlay.rs:78 | answer overlay field label |
| `grant` | .skilled/crates/bots-tui/src/view/overlay.rs:247 | answer overlay field label |
| `confirm` | .skilled/crates/bots-tui/src/view/overlay.rs:267 | answer overlay field label |
| `answer` | .skilled/crates/bots-tui/src/view/overlay.rs:274 | answer overlay field label |
| `options` | .skilled/crates/bots-tui/src/view/overlay.rs:282 | answer overlay field label |
| `kind {} \u{b7} rung {}` | .skilled/crates/bots-tui/src/view/overlay.rs:249 | answer overlay grant line |
| `{} \u{b7} {} \u{b7} {}` | .skilled/crates/bots-tui/src/view/overlay.rs:312 | answer overlay head line |
| `  No activity yet.` | .skilled/crates/bots-tui/src/view/panes.rs:95 | activity pane, empty |
| `  A run appears here once a bot has run.` | .skilled/crates/bots-tui/src/view/panes.rs:96 | activity pane, empty |
| `  No open or expired items.` | .skilled/crates/bots-tui/src/view/panes.rs:101 | inbox pane, empty |
| `  A bot that needs an answer appears here.` | .skilled/crates/bots-tui/src/view/panes.rs:102 | inbox pane, empty |
| `  No routine yet.` | .skilled/crates/bots-tui/src/view/panes.rs:52 | routines pane, empty |
| `  A routine is the four-part block in a BOT.md: what it does,` | .skilled/crates/bots-tui/src/view/panes.rs:53 | routines pane, empty |
| `  when it starts, whether it acts or tells, and when it is done.` | .skilled/crates/bots-tui/src/view/panes.rs:54 | routines pane, empty |
| `  No rows yet. The last read failed.` | .skilled/crates/bots-tui/src/view/panes.rs:109 | list pane, failed read |
| `Expired items stay listed and cannot be answered.` | .skilled/crates/bots-tui/src/view/panes.rs:45 | inbox pane, expired item |
| `  No messages yet. The last read failed.` | .skilled/crates/bots-tui/src/view/panes.rs:58 | chat pane, failed read |
| `  No bots installed.` | .skilled/crates/bots-tui/src/view/panes.rs:61 | chat pane, no bot |
| `  No bot chosen. Press b to choose one.` | .skilled/crates/bots-tui/src/view/panes.rs:64 | chat pane, no bot chosen |
| `  No messages yet.` | .skilled/crates/bots-tui/src/view/panes.rs:67 | chat pane, empty |
| `  The bot you pick is the default bot of its own conversation.` | .skilled/crates/bots-tui/src/view/panes.rs:70 | chat pane, bot picker |
| `  Messages from the last successful read stay on screen.` | .skilled/crates/bots-tui/src/view/panes.rs:73 | chat pane, stale read |
