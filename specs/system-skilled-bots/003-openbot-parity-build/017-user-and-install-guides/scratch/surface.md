# Surface capture

Captured from the checkout at /Users/michelkerkmeester/worktrees/public/596-openbot-017-guides-build at commit `ba5e43cfd1b`.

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
  schedule install <id> [--full-access]
                 install a cron bot's schedule, held disabled until bots enable;
                 the id drain installs this repository's queue-drain job
                 --full-access lets a definition's danger-full-access sandbox run
                 and needs a tty
  schedule uninstall <id>
                 remove a schedule and sweep this repository's orphaned ones
  answer <item-id> <text> [--as <name>] [--scope once|deny]
                 answer a needs-you item and queue the run that continues it, or
                 confirm or reject a memory or skill proposal; --as records who answered
                 and needs a tty unless it is you; --scope records what the
                 answer grants, once or deny, and a NO with no --scope records
                 deny; always and conversation are refused grant-scope-unsupported
                 because stored approval rules are not supported
  skill propose <run-id> [--name <skill-name>]
                 write a draft SKILL.md and a proposal.json from one finished run
                 into the state root and raise one review item to answer with
                 confirm or reject; --name defaults to the run's bot id, and you
                 move a confirmed draft into .skilled/skills/<name>/ yourself
  chat <id> [--message <text> | --transcript [--json]] [--conversation <name>]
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
                 each configured channel with its linked chats and queued sends,
                 then one notApprover line per actor a chat refused; --json prints one document
  channel send <channel> <conversation> <text>
                 queue one test message to a linked chat and send it now
  channel drain
                 send every due queued message once; exits 1 when one failed or may
                 have landed, and never resends a message that may have landed
  channel listen <channel>
                 run one transport until stopped: telegram, slack, signal, whatsapp or terminal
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
  ui [--ascii]   open the terminal screen; the binary is built from .skilled/crates/bots-tui
                 with cargo build --release, NO_COLOR draws it without colour and
                 --ascii draws plain ASCII glyphs

exit codes: 0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision

approvals: a bot asks before an action in this order, and the first answer wins:
  1. a kind of action: pay, credentials, delete, send, share or post
  2. a rule, 3. auto-review, 4. extra vigilant
rungs 2 to 4 are not implemented, because no store supplies them.
```

## Refusal names

| Name | First file:line | Literal line |
|---|---|---|
| `action-kind-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:112` | return { ok: false, reason: 'action-kind-invalid', detail: value.slice(0, DECLARED_DETAIL_MAX) }; |
| `actor-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/actor.ts:99` | if (explicit === null) return { ok: false, reason: 'actor-invalid', detail: '--as takes a name' }; |
| `address-without-message` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:428` | if (rest.trim() === '') return { ok: false, reason: 'address-without-message', detail: `@${token}` }; |
| `answer-empty` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:274` | if (input.text.trim() === '') return { ok: false, reason: 'answer-empty' }; |
| `answer-not-approver` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:292` | if (approver === 'not-approver') return { ok: false, reason: 'answer-not-approver', detail: actor.value ?? 'unknown' }; |
| `answer-secret` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:348` | if (secret !== null) return { ok: false, reason: 'answer-secret', detail: `the answer holds a literal of ${secret.kind} ${secret.name}` }; |
| `apps-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:248` | if (detail !== null) return { ok: false, reason: 'apps-invalid', detail }; |
| `apps-refused` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:165` | 'apps-refused': { reason: 'apps-refused', class: 'author' }, |
| `apps-unenforceable` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:164` | 'apps-unenforceable': { reason: 'apps-unenforceable', class: 'author' }, |
| `apps-unknown-server` | `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:159` | if (unknown.length > 0) return { ok: false, reason: 'apps-unknown-server', detail: unknown.join(', ') }; |
| `awaiting-decision-class-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:348` | if (exit.class !== 'operator') return { ok: false, reason: 'awaiting-decision-class-invalid' }; |
| `awaiting-decision-hold` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:154` | 'awaiting-decision-hold': { reason: STOP.blockedStop as string, class: null }, |
| `awaiting-decision-without-item` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:346` | return { ok: false, reason: 'awaiting-decision-without-item' }; |
| `awaiting-resume-hold` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:155` | 'awaiting-resume-hold': { reason: STOP.blockedStop as string, class: null }, |
| `body-secret` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:538` | if (match !== null) return { ok: false, reason: 'body-secret', detail: `message holds a literal of ${match.kind} ${match.name}` }; |
| `bot-id-invalid` | `.skilled/bin/bots.cjs:992` | process.stderr.write(`bots: bot-id-invalid: ${bot}\n`); |
| `bot-id-reserved` | `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:106` | if (RESERVED_BOT_IDS.includes(botId)) return { ok: false, reason: 'bot-id-reserved', detail: botId }; |
| `bot-unknown` | `.skilled/bin/bots.cjs:736` | process.stderr.write(`bots: bot-unknown: ${rt.conversation.cleanMessageText(parsed.id)}\n`); |
| `budget-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:202` | if (!isPlainObject(raw)) return { ok: false, reason: 'budget-invalid', detail: 'expected an object' }; |
| `channel-approvals-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:113` | return { ok: false, reason: 'channel-approvals-invalid', detail: 'unreadable' }; |
| `channel-config-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:306` | return { ok: false, reason: 'channel-config-invalid', detail: 'unreadable' }; |
| `channel-daemon-unreachable` | `.skilled/bin/bots.cjs:1457` | io.stderr.write(`bots: channel-daemon-unreachable: ${probe.detail}\n`); |
| `channel-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:519` | if (!isSafeSegment(channel)) return { ok: false, reason: 'channel-invalid', detail: channel }; |
| `channel-links-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:265` | return { ok: false, reason: 'channel-links-invalid', detail: 'unreadable' }; |
| `channel-listening` | `.skilled/bin/bots.cjs:1375` | io.stderr.write(`bots: channel-listening: ${lease.detail}\n`); |
| `channel-roster-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:291` | if (approver === 'roster-missing' && surface === 'channel') return { ok: false, reason: 'channel-roster-missing', detail: 'a chat answer needs a roster that names an owner' }; |
| `channel-roster-owner` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:176` | return { ok: false, reason: 'channel-roster-owner', detail: `${name} is the owner` }; |
| `channel-send-secret` | `.skilled/bin/bots.cjs:1227` | io.stderr.write(`bots: channel-send-secret: the text holds a literal of ${hit.kind} ${hit.name}\n`); |
| `channel-unlinked` | `.skilled/bin/bots.cjs:1217` | io.stderr.write(`bots: channel-unlinked: ${name}:${conversation}\n`); |
| `checker-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:603` | return { ok: false, reason: 'checker-failed', detail: failures.join('; ') \|\| `exit ${checked.exitCode}` }; |
| `checkout-has-no-commit` | `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:158` | if (head === null) return { ok: false, reason: 'checkout-has-no-commit', detail: input.checkoutRoot }; |
| `child-write-refused` | `.skilled/bin/bots.cjs:1543` | if (!read && isBotChild(env)) { stderr.write('bots: child-write-refused: channel runs no write inside a bot run\n'); return 2; } |
| `claim-lost` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:323` | if (pid !== null && pidAlive(pid)) return { ok: false, reason: 'claim-lost' }; |
| `claim-owner-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:321` | if (errorCode(error) !== 'EEXIST') return { ok: false, reason: 'claim-owner-failed', detail: errorCode(error) }; |
| `config-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:163` | if (!isPlainObject(raw)) return { ok: false, reason: 'config-invalid', detail: 'expected a JSON object' }; |
| `config-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:247` | return { ok: false, reason: 'config-unreadable', detail: code ?? 'unknown error' }; |
| `conversation-append-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:292` | return { ok: false, reason: 'conversation-append-failed', detail: code ?? 'unknown' }; |
| `conversation-id-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:102` | if (!isSafeSegment(conversationId)) return { ok: false, reason: 'conversation-id-invalid', detail: conversationId }; |
| `decision-marker-empty` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1669` | exit = { reason: 'decision-marker-empty', class: 'author', needsYouItemId: null, refusal: null }; |
| `decision-marker-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:122` | return { ok: false, reason: 'decision-marker-unreadable', detail: `${kind} prints ${format ?? 'no'} output the runner cannot read for a decision` }; |
| `definition-disabled` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1221` | return { ok: false, reason: 'definition-disabled', detail: `${input.botId}'s BOT.md says enabled: false` }; |
| `definition-drifted` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:148` | 'definition-drifted': { reason: 'definition-drifted', class: 'operator' }, |
| `definition-malformed` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:609` | return { ok: false, reason: 'definition-malformed', detail: 'definition-unreadable' }; |
| `definition-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:145` | 'definition-missing': { reason: 'definition-missing', class: null }, |
| `definition-unapproved` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:147` | 'definition-unapproved': { reason: 'definition-unapproved', class: 'operator' }, |
| `definition-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:382` | return { ok: false, reason: 'definition-unreadable', detail: code ?? 'unknown error' } satisfies Refusal; |
| `delivery-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:218` | return { ok: false, reason: 'delivery-invalid', detail: `expected ${LOCAL_ONLY} or an object` }; |
| `disabled` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:151` | disabled: { reason: 'disabled', class: null }, |
| `drain-stopped` | `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:312` | return { ok: false, reason: 'drain-stopped', detail: route.detail }; |
| `empty-body` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:294` | if (body === '') return { ok: false, reason: 'empty-body' }; |
| `enabled-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:314` | return { ok: false, reason: 'enabled-invalid', detail: 'expected true or false' }; |
| `enqueue-rename-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:165` | return { ok: false, reason: 'enqueue-rename-failed', detail: errorCode(error) }; |
| `event-id-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:122` | return { ok: false, reason: 'event-id-missing', detail: 'give an event id or a key' }; |
| `executor-config-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:133` | return { ok: false, reason: 'executor-config-invalid', detail: error instanceof Error ? error.message : String(error) }; |
| `executor-kind-native` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:96` | return { ok: false, reason: 'executor-kind-native', detail: 'a native child inherits the full environment' }; |
| `executor-kind-not-allowed` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:99` | return { ok: false, reason: 'executor-kind-not-allowed', detail: kind }; |
| `executor-kind-unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:94` | if (!isExecutorKind(kind)) return { ok: false, reason: 'executor-kind-unknown', detail: kind }; |
| `frontmatter-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:270` | return { ok: false, reason: 'frontmatter-invalid', detail: 'not valid YAML' }; |
| `id-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:278` | if (typeof raw.id !== 'string' \|\| !BOT_ID_PATTERN.test(raw.id)) return { ok: false, reason: 'id-invalid' }; |
| `identity-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:90` | if (!IDENTITY_PATTERN.test(identity)) return { ok: false, reason: 'identity-invalid', detail: 'expected owner/name' }; |
| `identity-unknown` | `.skilled/bin/bots.cjs:576` | return `bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote`; |
| `index-binding-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:232` | return { ok: false, reason: 'index-binding-failed', detail: error instanceof Error ? error.message : String(error) }; |
| `index-build-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:749` | return { ok: false, reason: 'index-build-failed', detail: `${path}: ${errorText(error)}` }; |
| `index-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:256` | if (!existsSync(path)) return { ok: false, reason: 'index-missing', detail: path }; |
| `index-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:263` | return { ok: false, reason: 'index-unreadable', detail: `${path}: ${errorText(error)}` }; |
| `interpreter-unresolved` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:481` | return { ok: false, reason: 'interpreter-unresolved', detail: interpreter }; |
| `isolation-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:320` | return { ok: false, reason: 'isolation-invalid', detail: `expected one of ${ISOLATION_VALUES.join(', ')}` }; |
| `isolation-undeclared` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:403` | if (isolation === null) return { ok: false, reason: 'isolation-undeclared' }; |
| `item-answered-differently` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:339` | return { ok: false, reason: 'item-answered-differently', detail: `answered at ${stored.answeredAt}` }; |
| `item-bot-mismatch` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1007` | if (item.value.botId !== botId) return { ok: false, reason: 'item-bot-mismatch' }; |
| `item-busy` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:612` | if (Date.now() >= deadline) return { ok: false, reason: 'item-busy', detail: `held by pid ${busyPid} since ${busySince}` }; |
| `item-expired` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:334` | if (state === 'expired') return { ok: false, reason: 'item-expired', detail: `expired at ${item.expiresAt}` }; |
| `item-field-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:195` | if (!nonEmptyString(raw[key])) return { ok: false, reason: 'item-field-invalid', detail: key }; |
| `item-id-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:198` | if (!isSafeSegment(raw.id as string)) return { ok: false, reason: 'item-id-invalid' }; |
| `item-id-not-run-id` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:197` | if (raw.id !== raw.runId) return { ok: false, reason: 'item-id-not-run-id' }; |
| `item-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:190` | if (!isPlainObject(raw)) return { ok: false, reason: 'item-invalid', detail: 'expected an object' }; |
| `item-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:329` | if (code === 'ENOENT') return { ok: false, reason: 'item-missing' }; |
| `item-not-answered` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:510` | if (item.answer === null) return { ok: false, reason: 'item-not-answered' }; |
| `item-unanswered` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:475` | if (input.item.answer === null) return { ok: false, reason: 'item-unanswered', detail: input.item.id }; |
| `item-unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:294` | if (!isSafeSegment(input.itemId)) return { ok: false, reason: 'item-unknown', detail: input.itemId }; |
| `item-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:330` | return { ok: false, reason: 'item-unreadable', detail: code ?? 'unknown error' }; |
| `label-held-by-clone` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1048` | return { ok: false, reason: 'label-held-by-clone', detail: `${pre.label} is installed from ${clone}; uninstall it there first. Nothing changed` }; |
| `label-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:132` | if (identity === null \|\| !IDENTITY_PATTERN.test(identity)) return { ok: false, reason: 'label-invalid', detail: 'identity' }; |
| `label-kill-switch` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1040` | reason: 'label-kill-switch', |
| `label-not-hub` | `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:129` | if (!label.startsWith(LABEL_PREFIX)) return { ok: false, reason: 'label-not-hub' }; |
| `lease-held` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:159` | 'lease-held': { reason: 'lease-held', class: null }, |
| `memory-entry-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:259` | if (invalid !== null) return { ok: false, reason: 'memory-entry-invalid', detail: invalid }; |
| `memory-entry-too-long` | `.skilled/bin/bots.cjs:1000` | process.stderr.write(`bots: memory-entry-too-long: ${fact.length}\n`); |
| `memory-entry-unknown` | `.skilled/bin/bots.cjs:1063` | process.stderr.write(`bots: memory-entry-unknown: ${id}\n`); |
| `memory-full` | `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:228` | reason: 'memory-full', |
| `memory-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:317` | return { ok: false, reason: 'memory-invalid', detail: 'expected true or false' }; |
| `memory-secret` | `.skilled/bin/bots.cjs:1096` | process.stderr.write(`bots: memory-secret: ${match.name}\n`); |
| `message-empty` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:422` | if (text.trim() === '') return { ok: false, reason: 'message-empty' }; |
| `message-field-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:200` | return { ok: false, reason: 'message-field-invalid', detail: 'schemaVersion' }; |
| `message-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:195` | if (!isPlainObject(raw)) return { ok: false, reason: 'message-invalid' }; |
| `missing-frontmatter` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:264` | if (!match) return { ok: false, reason: 'missing-frontmatter' }; |
| `missing-id` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:277` | if (raw.id === undefined \|\| raw.id === null \|\| raw.id === '') return { ok: false, reason: 'missing-id' }; |
| `missing-trigger` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:167` | if (raw === undefined \|\| raw === null) return { ok: false, reason: 'missing-trigger' }; |
| `needs-you-item-without-awaiting-decision` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:350` | if (exit.reason !== RESULT_EVENT_UNRECORDED) return { ok: false, reason: 'needs-you-item-without-awaiting-decision' }; |
| `needs-you-unlistable` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:157` | 'needs-you-unlistable': { reason: STOP.blockedStop as string, class: 'environment' }, |
| `needs-you-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:156` | 'needs-you-unreadable': { reason: STOP.blockedStop as string, class: 'operator' }, |
| `parked-worktree-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:585` | const missing = (detail: string): Result<void> => ({ ok: false, reason: 'parked-worktree-missing', detail }); |
| `path-not-absolute` | `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:180` | return { ok: false, reason: 'path-not-absolute', detail: name }; |
| `paused` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:160` | paused: { reason: STOP.userPaused as string, class: null }, |
| `poll-conflict` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:122` | \| { ok: false; reason: 'poll-conflict' \| 'poll-failed'; detail: string }; |
| `poll-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:650` | reason: 'poll-failed', |
| `posture-refused` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:634` | if (!posture.ok) return { ok: false, reason: 'posture-refused', detail: `${posture.reason}${posture.detail !== undefined ? `: ${posture.detail}` : ''}` }; |
| `posture-unhonorable` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:113` | reason: 'posture-unhonorable', |
| `precheck-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:161` | 'precheck-failed': { reason: 'precheck-failed', class: null }, |
| `precheck-silent` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:162` | 'precheck-silent': { reason: 'precheck-silent', class: null }, |
| `prompt-over-budget` | `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:430` | reason: 'prompt-over-budget', |
| `proposal-hidden-character` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:368` | return { ok: false, reason: 'proposal-hidden-character', detail: `${hidden.codePoint} at line ${hidden.line}` }; |
| `proposal-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:218` | return { ok: false, reason: 'proposal-invalid', detail: 'not valid JSON' }; |
| `proposal-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:211` | if (code === 'ENOENT') return { ok: false, reason: 'proposal-missing' }; |
| `proposal-secret` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:364` | if (match !== null) return { ok: false, reason: 'proposal-secret', detail: match.name }; |
| `proposal-stale` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:453` | if (target.kind === 'error') return { ok: false, reason: 'proposal-stale', detail: `${name} (${target.code})` }; |
| `proposal-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:212` | return { ok: false, reason: 'proposal-unreadable', detail: code ?? 'unknown error' }; |
| `proposal-unwritten` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:406` | return { ok: false, reason: 'proposal-unwritten', detail: errorDetail(error) }; |
| `queue-entry-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:152` | return { ok: false, reason: 'queue-entry-invalid', detail: key }; |
| `queue-entry-unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:184` | return { ok: false, reason: 'queue-entry-unknown', detail: key }; |
| `queue-key-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:307` | return { ok: false, reason: 'queue-key-invalid', detail: input.key }; |
| `queue-layout-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:986` | if (nested !== undefined) return { ok: false, reason: 'queue-layout-invalid', detail: `${nested} sits inside the watched folder` }; |
| `queue-move-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:123` | return { ok: false, reason: 'queue-move-failed', detail: code }; |
| `read-only-unconfined` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:175` | 'read-only-unconfined': { reason: 'read-only-unconfined', class: 'environment' }, |
| `record-field-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:315` | if (!isOptionalNameList((record.posture as unknown as Record<string, unknown>).secretsUsed)) return { ok: false, reason: 'record-field-invalid', detail: 'posture.secretsUsed' }; |
| `record-field-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:312` | if (!valid) return { ok: false, reason: 'record-field-missing', detail: group }; |
| `record-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:307` | if (!isPlainObject(raw)) return { ok: false, reason: 'record-invalid', detail: 'expected an object' }; |
| `record-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:495` | if (code === 'ENOENT') return { ok: false, reason: 'record-missing' }; |
| `record-schema-unsupported` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:308` | if (raw.schemaVersion !== 1) return { ok: false, reason: 'record-schema-unsupported' }; |
| `record-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:496` | return { ok: false, reason: 'record-unreadable', detail: code ?? 'unknown error' }; |
| `registered-roots-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:582` | return { ok: false, reason: 'registered-roots-unreadable', detail: `${sharedStatePaths(stateRoot).registeredRoots}: ${detail}; repair or remove it. Nothing changed` }; |
| `request-field-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:205` | if (typeof raw.prompt !== 'string') return { ok: false, reason: 'request-field-invalid', detail: 'prompt' }; |
| `request-id-mismatch` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:231` | if (raw.id !== requestIdFor(raw.workflowId, raw.idempotencyKey)) return { ok: false, reason: 'request-id-mismatch' }; |
| `request-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:379` | return { ok: false, reason: 'request-invalid', detail: 'not valid JSON' }; |
| `request-kind-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:158` | if (!(REQUEST_KINDS as readonly string[]).includes(kind)) return { ok: false, reason: 'request-kind-invalid' }; |
| `request-name-mismatch` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:383` | if (name !== `${valid.value.id}.json`) return { ok: false, reason: 'request-name-mismatch' }; |
| `request-schema-unsupported` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:201` | if (raw.schemaVersion !== 1) return { ok: false, reason: 'request-schema-unsupported' }; |
| `request-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:373` | return { ok: false, reason: 'request-unreadable', detail: errorCode(error) }; |
| `result-authority-denied` | `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:148` | return { ok: false, reason: 'result-authority-denied', detail: error instanceof Error ? error.message : String(error) }; |
| `result-binding-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts:163` | return { ok: false, reason: 'result-binding-failed', detail: error instanceof Error ? error.message : String(error) }; |
| `result-ledger-unbound` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:176` | 'result-ledger-unbound': { reason: 'result-ledger-unbound', class: 'environment' }, |
| `resume-item-id-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:162` | return { ok: false, reason: 'resume-item-id-invalid' }; |
| `resume-item-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:158` | 'resume-item-invalid': { reason: 'resume-item-invalid', class: 'operator' }, |
| `resume-key-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:165` | return { ok: false, reason: 'resume-key-invalid', detail: 'a resume request keys on its item id' }; |
| `resume-posture-changed` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:180` | 'resume-posture-changed': { reason: 'resume-posture-changed', class: 'author' }, |
| `resume-source-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:160` | if (input.source !== ANSWER_SOURCE) return { ok: false, reason: 'resume-source-invalid', detail: `expected ${ANSWER_SOURCE}` }; |
| `review-already-exists` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:374` | if (kind === 'skill-proposal') return { ok: false, reason: 'review-already-exists', detail: input.runId }; |
| `review-answer-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:163` | return { ok: false, reason: 'review-answer-invalid', detail: text }; |
| `routine-completed` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:153` | 'routine-completed': { reason: 'routine-completed', class: null }, |
| `routine-fatigued` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:152` | 'routine-fatigued': { reason: 'routine-fatigued', class: null }, |
| `routine-field-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:72` | if (!isPlainObject(raw)) return { ok: false, reason: 'routine-field-invalid', detail: 'routine' }; |
| `routine-floor-15-minutes` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:601` | return { ok: false, reason: 'routine-floor-15-minutes', detail: floorLine.slice(floorName.length) }; |
| `routine-starts-cron-not-first` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:100` | return { ok: false, reason: 'routine-starts-cron-not-first', detail }; |
| `routine-starts-empty` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:83` | return { ok: false, reason: 'routine-starts-empty', detail: 'routine.starts holds no entry' }; |
| `routine-starts-multiple` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:102` | return { ok: false, reason: 'routine-starts-multiple', detail }; |
| `routine-starts-multiple-cron` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:98` | if (cronCount >= 2) return { ok: false, reason: 'routine-starts-multiple-cron', detail }; |
| `routine-tell-with-targets` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:225` | reason: 'routine-tell-with-targets', |
| `routine-trigger-conflict` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:284` | return { ok: false, reason: 'routine-trigger-conflict', detail: 'a routine renders its own trigger, so remove the trigger key' }; |
| `routine-until-check-without-outcome` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:131` | reason: 'routine-until-check-without-outcome', |
| `routine-until-shell-metacharacters` | `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:115` | reason: 'routine-until-shell-metacharacters', |
| `run-folder-not-ignored` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:538` | reason: 'run-folder-not-ignored', |
| `run-folder-refused` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:150` | 'run-folder-refused': { reason: 'run-folder-refused', class: 'environment' }, |
| `run-id-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:321` | if (!isSafeSegment(record.identity.runId)) return { ok: false, reason: 'run-id-invalid' }; |
| `run-record-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:340` | if (read.reason === 'record-missing') return { ok: false, reason: 'run-record-missing', detail: input.runId }; |
| `runner-error` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1037` | return { kind: 'failed', reason: 'runner-error', class: failureClass, runId: seed.runId, recordPath: path, recursionGuard: false }; |
| `runner-unresolved` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:427` | return { ok: false, reason: 'runner-unresolved', detail: repoRunnerPath }; |
| `runtime-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:195` | return { ok: false, reason: 'runtime-invalid', detail: 'expected an object with a kind' }; |
| `runtime-kind-unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:424` | reason: 'runtime-kind-unknown', |
| `sandbox-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:104` | return { ok: false, reason: 'sandbox-invalid', detail: `expected one of ${SANDBOX_VALUES.join(', ')}` }; |
| `schedule-index-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:107` | if (!Number.isSafeInteger(scheduleIndex) \|\| scheduleIndex < 0) return { ok: false, reason: 'schedule-index-invalid' }; |
| `schedule-not-cron` | `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:212` | if (input.trigger.kind !== 'cron') return { ok: false, reason: 'schedule-not-cron', detail: input.trigger.kind }; |
| `schedule-stale` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:181` | 'schedule-stale': { reason: 'schedule-stale', class: 'operator' }, |
| `schedule-untranslatable` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:625` | if (!translated.ok) return { ok: false, reason: 'schedule-untranslatable', detail: translated.reason }; |
| `scope-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:276` | if (input.scope !== undefined && !ANSWER_SCOPES.includes(input.scope)) return { ok: false, reason: 'scope-invalid', detail: String(input.scope) }; |
| `secret-empty` | `.skilled/bin/bots.cjs:1741` | if (value === '') return { refusal: `bots: secret-empty: ${name}` }; |
| `secret-keychain-unavailable` | `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:170` | return { ok: false, reason: 'secret-keychain-unavailable', detail: 'no keychain program on this host' }; |
| `secret-name-invalid` | `.skilled/bin/bots.cjs:1580` | process.stderr.write(`bots: secret-name-invalid: ${name}\n`); |
| `secret-no-input` | `.skilled/bin/bots.cjs:1690` | if (stopped) return { refusal: `bots: secret-no-input: ${name}` }; |
| `secret-store-unreadable` | `.skilled/bin/bots.cjs:1091` | process.stderr.write(`bots: secret-store-unreadable: ${allKnown.detail}\n`); |
| `secret-too-long` | `.skilled/bin/bots.cjs:1727` | return { refusal: `bots: secret-too-long: ${SECRET_PIPE_MAX_BYTES} piped bytes hold no newline` }; |
| `secret-unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:167` | 'secret-unknown': { reason: 'secret-unknown', class: 'operator' }, |
| `secret-write-dropped` | `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:175` | return { ok: false, reason: 'secret-write-dropped', detail }; |
| `seen-marker-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:157` | return { ok: false, reason: 'seen-marker-failed', detail: errorCode(error) }; |
| `skill-changed` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:173` | 'skill-changed': { reason: 'skill-changed', class: 'operator' }, |
| `skill-too-large` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:171` | 'skill-too-large': { reason: 'skill-too-large', class: 'author' }, |
| `skill-unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:169` | 'skill-unknown': { reason: 'skill-unknown', class: 'author' }, |
| `skill-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:170` | 'skill-unreadable': { reason: 'skill-unreadable', class: 'environment' }, |
| `skilled-tree-is-worktree` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:530` | if (isLinkedWorktree(tree)) return { ok: false, reason: 'skilled-tree-is-worktree' }; |
| `skilled-tree-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:528` | if (!existsSync(input.skilledTree)) return { ok: false, reason: 'skilled-tree-missing' }; |
| `skilled-tree-refused` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:556` | return { ok: false, reason: 'skilled-tree-refused', detail: `${runFolder.reason}${hint}` }; |
| `skills-duplicate` | `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:97` | if (names.includes(entry)) return { ok: false, reason: 'skills-duplicate', detail: entry }; |
| `skills-name-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:346` | if (!SKILL_NAME_PATTERN.test(name)) return { ok: false, reason: 'skills-name-invalid', detail: name }; |
| `skills-over-budget` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:172` | 'skills-over-budget': { reason: 'skills-over-budget', class: 'author' }, |
| `slot-range-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts:75` | return { ok: false, reason: 'slot-range-invalid' }; |
| `source-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:204` | if (typeof raw.source !== 'string' \|\| !SOURCE_PATTERN.test(raw.source)) return { ok: false, reason: 'source-invalid' }; |
| `surface-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:278` | if (!ANSWER_SURFACES.includes(input.surface)) return { ok: false, reason: 'surface-invalid', detail: String(input.surface) }; |
| `switches-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:574` | return { ok: false, reason: 'switches-unreadable', detail: (error as NodeJS.ErrnoException \| null)?.code ?? String(error) }; |
| `target-unreadable` | `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:350` | if (target.kind === 'error') return { ok: false, reason: 'target-unreadable', detail: `${targetPath} (${target.code})` }; |
| `throttle-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:286` | if (!Number.isSafeInteger(input.throttleSeconds) \|\| input.throttleSeconds < 1) return { ok: false, reason: 'throttle-invalid' }; |
| `timeout` | `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:866` | : { clean: false, reason: 'timeout', detail: null, class: 'environment', runnerExit, stdout, stderr, elapsedMs, dispatched: true }; |
| `trigger-expression-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:178` | if (!nonEmptyString(raw.expression)) return { ok: false, reason: 'trigger-expression-missing' }; |
| `trigger-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:168` | if (!isPlainObject(raw)) return { ok: false, reason: 'trigger-invalid', detail: 'expected an object' }; |
| `trigger-kind-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:170` | return { ok: false, reason: 'trigger-kind-invalid', detail: `expected one of ${TRIGGER_KINDS.join(', ')}` }; |
| `trigger-name-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:182` | return { ok: false, reason: 'trigger-name-invalid' }; |
| `trigger-not-cron` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:618` | return { ok: false, reason: 'trigger-not-cron', detail: `${input.botId} has a ${trigger.kind} trigger; nothing to schedule` }; |
| `ui-contract-mismatch` | `.skilled/bin/bots.cjs:2000` | process.stderr.write(`bots: ui-contract-mismatch: ${bin} speaks contract ${speaks}, this verb speaks contract ${contract}. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`); |
| `ui-not-built` | `.skilled/bin/bots.cjs:1990` | process.stderr.write(`bots: ui-not-built: no bots-ui binary at ${bin}. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`); |
| `ui-unavailable` | `.skilled/bin/bots.cjs:1985` | process.stderr.write(`bots: ui-unavailable: no .skilled/crates/bots-tui in ${skilledTree}. The screen ships only in a source checkout, so build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`); |
| `unknown` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:543` | { reason: 'unknown', class: 'environment', needsYouItemId: null, refusal: null }, |
| `unknown-key` | `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:197` | if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: unknown }; |
| `utcp-config-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:133` | return { ok: false, reason: 'utcp-config-invalid', detail: messageOf(error) }; |
| `utcp-config-missing` | `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:128` | if (!existsSync(path)) return { ok: false, reason: 'utcp-config-missing', detail: path }; |
| `utcp-config-unrestored` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:967` | return { ok: false, reason: 'utcp-config-unrestored', detail: (restored.stderr ?? '').trim() \|\| 'git did not restore the file' }; |
| `utcp-config-unwritten` | `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:88` | return { ok: false, reason: 'utcp-config-unwritten', detail: messageOf(error) }; |
| `version-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:311` | return { ok: false, reason: 'version-invalid', detail: 'expected X.Y.Z.W' }; |
| `workflow-id-invalid` | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:203` | if (typeof raw.workflowId !== 'string' \|\| !isSafeSegment(raw.workflowId)) return { ok: false, reason: 'workflow-id-invalid' }; |
| `worktree-base-inside-checkout` | `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:332` | return { ok: false, reason: 'worktree-base-inside-checkout', detail: `${source} base ${base} is inside ${inside}` }; |
| `worktree-base-inside-skilled-tree` | `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:337` | return { ok: false, reason: 'worktree-base-inside-skilled-tree', detail: `${source} base ${base} is inside ${input.skilledTree}` }; |
| `worktree-base-unconfigured` | `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:321` | reason: 'worktree-base-unconfigured', |
| `worktree-kept-without-reason` | `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:444` | return { ok: false, reason: 'worktree-kept-without-reason' }; |
| `worktree-refused` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:177` | 'worktree-refused': { reason: 'worktree-refused', class: 'operator' }, |
| `worktree-setup-failed` | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:178` | 'worktree-setup-failed': { reason: 'worktree-setup-failed', class: 'environment' }, |

## Run refusal causes

`.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:144-182`

```ts
export const REFUSAL_CAUSES = Object.freeze({
  'definition-missing': { reason: 'definition-missing', class: null },
  'definition-malformed': { reason: 'definition-malformed', class: 'author' },
  'definition-unapproved': { reason: 'definition-unapproved', class: 'operator' },
  'definition-drifted': { reason: 'definition-drifted', class: 'operator' },
  'identity-unknown': { reason: 'identity-unknown', class: 'operator' },
  'run-folder-refused': { reason: 'run-folder-refused', class: 'environment' },
  disabled: { reason: 'disabled', class: null },
  'routine-fatigued': { reason: 'routine-fatigued', class: null },
  'routine-completed': { reason: 'routine-completed', class: null },
  'awaiting-decision-hold': { reason: STOP.blockedStop as string, class: null },
  'awaiting-resume-hold': { reason: STOP.blockedStop as string, class: null },
  'needs-you-unreadable': { reason: STOP.blockedStop as string, class: 'operator' },
  'needs-you-unlistable': { reason: STOP.blockedStop as string, class: 'environment' },
  'resume-item-invalid': { reason: 'resume-item-invalid', class: 'operator' },
  'lease-held': { reason: 'lease-held', class: null },
  paused: { reason: STOP.userPaused as string, class: null },
  'precheck-failed': { reason: 'precheck-failed', class: null },
  'precheck-silent': { reason: 'precheck-silent', class: null },
  'posture-refused': { reason: 'posture-refused', class: 'author' },
  'apps-unenforceable': { reason: 'apps-unenforceable', class: 'author' },
  'apps-refused': { reason: 'apps-refused', class: 'author' },
  'body-secret': { reason: 'body-secret', class: 'author' },
  'secret-unknown': { reason: 'secret-unknown', class: 'operator' },
  'secret-store-unreadable': { reason: 'secret-store-unreadable', class: 'environment' },
  'skill-unknown': { reason: 'skill-unknown', class: 'author' },
  'skill-unreadable': { reason: 'skill-unreadable', class: 'environment' },
  'skill-too-large': { reason: 'skill-too-large', class: 'author' },
  'skills-over-budget': { reason: 'skills-over-budget', class: 'author' },
  'skill-changed': { reason: 'skill-changed', class: 'operator' },
  'prompt-over-budget': { reason: 'prompt-over-budget', class: 'author' },
  'read-only-unconfined': { reason: 'read-only-unconfined', class: 'environment' },
  'result-ledger-unbound': { reason: 'result-ledger-unbound', class: 'environment' },
  'worktree-refused': { reason: 'worktree-refused', class: 'operator' },
  'worktree-setup-failed': { reason: 'worktree-setup-failed', class: 'environment' },
  'parked-worktree-missing': { reason: 'parked-worktree-missing', class: 'operator' },
  'resume-posture-changed': { reason: 'resume-posture-changed', class: 'author' },
  'schedule-stale': { reason: 'schedule-stale', class: 'operator' },
} as const satisfies Record<string, { reason: string; class: FailureClass | null }>);
```

## Printed lines

### `describeOutcome` (.skilled/bin/bots.cjs:2022-2037)

```js
function describeOutcome(id, outcome) {
  switch (outcome.kind) {
    case 'completed':
      return `bots: ${id} run ${outcome.runId} completed`;
    case 'failed':
      return `bots: ${id} run ${outcome.runId} failed: ${outcome.reason} (class ${outcome.class ?? 'none'})`;
    case 'awaiting-decision':
      return `bots: ${id} run ${outcome.runId} is waiting on a decision: item ${outcome.itemId}. See bots inbox.`;
    case 'refused': {
      const detail = outcome.detail ? `: ${outcome.detail}` : '';
      return `bots: ${id} refused before dispatch (${outcome.cause})${detail}`;
    }
    default:
      return `bots: ${id} ended`;
  }
}
```

### `answerVerb` (.skilled/bin/bots.cjs:657-683)

```js
function answerVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  const result = rt.answer.answerItem({
    checkoutRoot,
    skilledTree,
    itemId: parsed.id,
    text: parsed.args[0],
    env: process.env,
    resolveEnv,
    surface: 'terminal',
    actor: parsed.options.as === undefined ? undefined : parsed.options.as.trim(),
    scheduled: process.env[SCHEDULED_FIRE_ENV] === '1',
    scope: parsed.options.scope,
  });
  if (!result.ok) {
    process.stderr.write(`${describeRefusal(result)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const { status, requestId, itemId } = result.value;
  // A review item settles in place and queues no resume, so it reports the kind that settled it.
  if (status === 'reviewed') {
    process.stdout.write(`bots: item ${itemId} answered; ${result.value.kind ?? 'decision'} review recorded\n`);
    return 0;
  }
  const sent = status === 'duplicate' ? 'duplicate: already queued' : 'enqueued';
  process.stdout.write(`bots: item ${itemId} answered; resume request ${requestId} ${sent}\n`);
  return 0;
}
```

### `scheduleVerb` (.skilled/bin/bots.cjs:1763-1967)

```js
function scheduleVerb(rt, parsed, checkoutRoot, skilledTree) {
  const input = { checkoutRoot, skilledTree, botId: parsed.id };
  if (parsed.args[0] === 'uninstall') {
    const result = rt.installer.uninstallSchedule(input);
    if (!result.ok) return installerRefusal(rt, result);
    const { removed, swept, leftDisabled, steps } = result.value;
    printSteps(steps);
    process.stdout.write(`bots: removed ${removed.join(', ')}\n`);
    if (swept.length > 0) process.stdout.write(`bots: swept orphaned ${swept.join(', ')}\n`);
    for (const label of leftDisabled) process.stdout.write(`bots: ${label} stays in the scheduler's disabled list (harmless with no job file)\n`);
    process.stdout.write('bots: run folders and run records were left in place\n');
    return 0;
  }
  const result = rt.installer.installSchedule({ ...input, fullAccess: parsed.options['full-access'] === true });
  if (!result.ok) return installerRefusal(rt, result);
  if (result.value.recordedOnly !== undefined) {
    process.stdout.write(`bots: ${parsed.id} has a ${result.value.recordedOnly.triggerKind} trigger, so full access is recorded and no schedule is installed\n`);
    return 0;
  }
  const { labels, plistPaths, hold, loaded, steps, nextFire, check } = result.value;
  printSteps(steps);
  process.stdout.write(`bots: installed ${labels.join(', ')} at ${plistPaths.join(', ')}\n`);
  if (hold !== null) {
    process.stdout.write(`bots: held disabled (${hold}); nothing fires until: bots enable ${parsed.id}\n`);
  } else {
    process.stdout.write(`bots: enabled and ${loaded ? 'loaded' : 'not loaded'}\n`);
  }
  process.stdout.write(`bots: next fire: ${nextFire}\n`);
  process.stdout.write(`bots: check: ${check.status}${check.reasons.length > 0 ? ` (${check.reasons.join(', ')})` : ''}\n`);
  return 0;
}

// ─────────────────────────────────────────────────────────────────────────────
// 11. STATUS & SCREEN VERBS
// ─────────────────────────────────────────────────────────────────────────────

// The status modules are loaded here and nowhere else, so a native SQLite binding
// that fails to load can only break status, never a kill switch such as disable.
async function statusVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const { options } = parsed;
  let status;
  let repoConfig;
  let stateRootModule;
  try {
    [status, repoConfig, stateRootModule] = await Promise.all([runtimeModule('status'), runtimeModule('repo-config'), runtimeModule('state-root')]);
  } catch (error) {
    process.stderr.write(`bots: the status modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const config = repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    process.stderr.write(`${describeRefusal(config)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  // The state root the installed jobs use, resolved under the job's environment like every other verb.
  const stateRoot = stateRootModule.userStateRoot(config.value, resolveEnv);
  const input = { stateRoot, env: process.env, includeRetired: options.all === true };
  const indexFailure = (result) => {
    process.stderr.write(`bots: ${result.reason}${result.detail ? `: ${result.detail}` : ''}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  };
  if (options.unregister !== undefined) {
    const result = status.unregisterIdentity({ ...input, identity: options.unregister });
    if (!result.ok) return result.reason === 'identity-invalid' ? usageExit(`--unregister takes owner/name: ${options.unregister}`) : indexFailure(result);
    const { identity, createdFile } = result.value;
    process.stdout.write(`bots: ${identity} unregistered: its rows are hidden from status; nothing was deleted\n`);
    if (createdFile) process.stdout.write('bots: no registered-roots file existed, so this wrote the first one\n');
    return 0;
  }
  const info = options.json === true ? process.stderr : process.stdout;
  if (options.rebuild === true) {
    const built = status.rebuildStatusIndex(input);
    if (!built.ok) return indexFailure(built);
    const { runs, items, skipped } = built.value;
    info.write(`bots: rebuilt ${built.value.path}: ${runs} run row(s), ${items} item row(s)\n`);
    for (const file of skipped) process.stderr.write(`bots: ${file} did not read and was left out\n`);
  }
  const report = status.statusReport(input);
  if (!report.ok) return indexFailure(report);
  if (options.json === true) {
    process.stdout.write(`${JSON.stringify(report.value, null, 2)}\n`);
  } else {
    for (const line of status.formatStatus(report.value)) process.stdout.write(`${line}\n`);
  }
  return 0;
}

// The activity read reads the same index status builds, so it loads the status
// modules the same way and formats through the pure activity module, which keeps
// the grouping rules out of this file.
async function activityVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const { options } = parsed;
  let status;
  let repoConfig;
  let stateRootModule;
  let activityModule;
  try {
    [status, repoConfig, stateRootModule, activityModule] = await Promise.all([
      runtimeModule('status'),
      runtimeModule('repo-config'),
      runtimeModule('state-root'),
      runtimeModule('activity'),
    ]);
  } catch (error) {
    process.stderr.write(`bots: the status modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const config = repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    process.stderr.write(`${describeRefusal(config)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  // The state root the installed jobs use, resolved under the job's environment like every other verb.
  const stateRoot = stateRootModule.userStateRoot(config.value, resolveEnv);
  const report = status.activityReport({ stateRoot, env: process.env });
  if (!report.ok) {
    process.stderr.write(`bots: ${report.reason}${report.detail ? `: ${report.detail}` : ''}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  if (options.json === true) {
    process.stdout.write(`${JSON.stringify(report.value, null, 2)}\n`);
    return 0;
  }
  const lines = activityModule.formatActivity(report.value);
  if (lines.length === 0) {
    process.stdout.write('bots: no activity\n');
    return 0;
  }
  for (const line of lines) process.stdout.write(`${line}\n`);
  return 0;
}

// The routine read loads the definition, routine and routine-state modules
// itself, so a routine that does not read can only break this verb. It reads
// the state root and never creates one: a bot with no state yet is a bot whose
// routine has not run, which is a row and not an error.
async function routinesVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  const { options } = parsed;
  const fs = require('node:fs');
  let definition;
  let routineModule;
  let routineState;
  let contract;
  try {
    [definition, routineModule, routineState, contract] = await Promise.all([
      runtimeModule('definition'),
      runtimeModule('routine'),
      runtimeModule('routine-state'),
      runtimeModule('contract'),
    ]);
  } catch (error) {
    process.stderr.write(`bots: the routine modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    process.stderr.write(`${describeRefusal(context)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;
  let names;
  try {
    names = fs.readdirSync(path.join(checkoutRoot, 'bots'));
  } catch {
    names = [];
  }
  const botIds = names.filter((name) => fs.existsSync(rt.runner.definitionPath(checkoutRoot, name))).sort();
  const rows = [];
  for (const botId of botIds) {
    const read = definition.readDefinition(rt.runner.definitionPath(checkoutRoot, botId));
    if (!read.ok) {
      process.stderr.write(`bots: ${botId} did not read: ${read.reason}\n`);
      continue;
    }
    const routine = read.value.routine;
    if (routine === null) continue;
    // A damaged file reads as every field null, so its row shows the switches
    // alone and never claims an outcome was reached.
    const { state, damaged } = routineState.readRoutineState(stateRoot, identity, botId);
    if (damaged) process.stderr.write(`bots: routine state ${botId} did not read\n`);
    rows.push({
      botId,
      what: routine.what,
      starts: routine.starts.map((start) => ({ ...start, summary: routineModule.describeStart(start) })),
      does: routine.does,
      until: routine.until,
      untilMetAt: state.untilMetAt,
      failureStreak: routineState.failureStreak(stateRoot, identity, botId),
      switch: routineState.routineSwitch(stateRoot, identity, botId, state),
    });
  }
  if (options.json === true) {
    process.stdout.write(`${JSON.stringify({ version: contract.PAYLOAD_CONTRACT, routines: rows }, null, 2)}\n`);
    return 0;
  }
  if (rows.length === 0) {
    process.stdout.write('bots: no routines\n');
    return 0;
  }
  for (const row of rows) {
    const fields = [row.botId, row.starts[0].summary ?? '-', row.does, row.until ?? '-', row.untilMetAt ?? '-', row.switch, `streak ${row.failureStreak}`];
    process.stdout.write(`${fields.join('\t')}\n`);
  }
  return 0;
}
```

### `uiVerb` (.skilled/bin/bots.cjs:1973-2016)

```js
async function uiVerb(parsed) {
  const fs = require('node:fs');
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  const skilledTree = path.resolve(parsed.options['skilled-tree'] || DEFAULT_SKILLED_TREE);
  // A test seam only: the shipped path resolves the binary from the skilled tree.
  const override = process.env.BOTS_UI_BIN;
  let bin;
  if (typeof override === 'string' && override !== '') {
    bin = path.resolve(override);
  } else {
    const crateDir = path.join(skilledTree, '.skilled', 'crates', 'bots-tui');
    if (!fs.existsSync(crateDir)) {
      process.stderr.write(`bots: ui-unavailable: no .skilled/crates/bots-tui in ${skilledTree}. The screen ships only in a source checkout, so build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`);
      return 4;
    }
    bin = path.join(crateDir, 'target', 'release', 'bots-ui');
    if (!fs.existsSync(bin)) {
      process.stderr.write(`bots: ui-not-built: no bots-ui binary at ${bin}. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`);
      return 4;
    }
  }
  const contract = await readPayloadContract();
  const version = spawnSync(bin, ['--version'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 10000 });
  const firstLine = typeof version.stdout === 'string' ? version.stdout.split('\n')[0] : '';
  const match = /\scontract (\d+)\s*$/.exec(firstLine);
  const speaks = version.error !== undefined || firstLine === '' || match === null ? 'unknown' : match[1];
  if (speaks !== String(contract)) {
    process.stderr.write(`bots: ui-contract-mismatch: ${bin} speaks contract ${speaks}, this verb speaks contract ${contract}. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml\n`);
    return 4;
  }
  // The binary reads no environment variable of its own, so the two display
  // choices travel as flags.
  const args = ['--repo', checkoutRoot, '--skilled-tree', skilledTree];
  const noColor = process.env.NO_COLOR;
  if (typeof noColor === 'string' && noColor !== '') args.push('--mono');
  if (parsed.options.ascii === true) args.push('--ascii');
  const run = spawnSync(bin, args, { stdio: 'inherit' });
  if (run.error) {
    process.stderr.write(`bots: ui did not start: ${run.error.message}\n`);
    return 1;
  }
  if (run.signal) return 128 + require('node:os').constants.signals[run.signal];
  return run.status;
}
```

### `bots: ` writes in `channelVerb`, `secretVerb`, `rememberVerb` and `skillVerb`

```text
.skilled/bin/bots.cjs:708: process.stdout.write(`bots: proposal for skill ${result.value.name} written at proposals/${parsed.id}\n`);
.skilled/bin/bots.cjs:992: process.stderr.write(`bots: bot-id-invalid: ${bot}\n`);
.skilled/bin/bots.cjs:1000: process.stderr.write(`bots: memory-entry-too-long: ${fact.length}\n`);
.skilled/bin/bots.cjs:1024: process.stderr.write(`bots: bot-id-invalid: ${bot}\n`);
.skilled/bin/bots.cjs:1048: process.stdout.write(`bots: no memory in ${path}\n`);
.skilled/bin/bots.cjs:1052: process.stdout.write(`bots: ${path} (${read.entries.length} of ${limits.entries} entries, ${read.byteCount} of ${limits.bytes} bytes${skipped})\n`);
.skilled/bin/bots.cjs:1063: process.stderr.write(`bots: memory-entry-unknown: ${id}\n`);
.skilled/bin/bots.cjs:1070: process.stdout.write(`bots: entry ${id} forgotten from ${path} (${entryCount} of ${limits.entries} entries, ${byteCount} of ${limits.bytes} bytes)\n`);
.skilled/bin/bots.cjs:1091: process.stderr.write(`bots: secret-store-unreadable: ${allKnown.detail}\n`);
.skilled/bin/bots.cjs:1096: process.stderr.write(`bots: memory-secret: ${match.name}\n`);
.skilled/bin/bots.cjs:1111: process.stdout.write(`bots: entry ${index} in ${path} (${entryCount} of ${limits.entries} entries, ${byteCount} of ${limits.bytes} bytes)\n`);
.skilled/bin/bots.cjs:1114: process.stderr.write(`bots: ${error instanceof Error ? error.message : String(error)}\n`);
.skilled/bin/bots.cjs:1179: if (rows.length === 0) io.stderr.write('bots: no channel configured\n');
.skilled/bin/bots.cjs:1199: io.stdout.write(`bots: channel ${line.channel}: ${line.key} ${line.state}${note}\n`);
.skilled/bin/bots.cjs:1203: io.stderr.write(`bots: ${report.refusal.reason}: ${report.refusal.detail}\n`);
.skilled/bin/bots.cjs:1217: io.stderr.write(`bots: channel-unlinked: ${name}:${conversation}\n`);
.skilled/bin/bots.cjs:1227: io.stderr.write(`bots: channel-send-secret: the text holds a literal of ${hit.kind} ${hit.name}\n`);
.skilled/bin/bots.cjs:1245: io.stderr.write(`bots: ${report.refusal.reason}: ${report.refusal.detail}\n`);
.skilled/bin/bots.cjs:1250: io.stdout.write(`bots: channel ${name}: ${key} ${state}\n`);
.skilled/bin/bots.cjs:1274: io.stderr.write('bots: no roster\n');
.skilled/bin/bots.cjs:1284: if (result.ok && !result.value.removed) io.stderr.write(`bots: ${second} is not on the roster\n`);
.skilled/bin/bots.cjs:1580: process.stderr.write(`bots: secret-name-invalid: ${name}\n`);
.skilled/bin/bots.cjs:1602: process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`);
.skilled/bin/bots.cjs:1606: process.stdout.write('bots: no secrets stored\n');
.skilled/bin/bots.cjs:1617: process.stderr.write('bots: --store keychain: no keychain program on this host\n');
.skilled/bin/bots.cjs:1629: process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`);
.skilled/bin/bots.cjs:1633: process.stdout.write(`bots: secret ${name} stored (${r.value.backend})\n`);
.skilled/bin/bots.cjs:1638: process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`);
.skilled/bin/bots.cjs:1643: process.stderr.write(`bots: secret forget: ${name} left the index, its ${backend} value was not removed (${reason}), run forget again\n`);
.skilled/bin/bots.cjs:1646: process.stdout.write(r.value.held ? `bots: secret ${name} forgotten\n` : `bots: secret ${name} was not held\n`);
```

## Two refusals the guides quote

```text
.skilled/bin/bots.cjs:67: '                 deny; always and conversation are refused grant-scope-unsupported',
.skilled/bin/bots.cjs:268: if (UNSUPPORTED_SCOPES.has(options.scope)) return { message: 'grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny' };
.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:45: /** Named so a reader sees what is refused. The command line raises grant-scope-unsupported, because no rule store lands, so this module raises nothing. */
.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:252: reason: 'routine-floor-15-minutes',
.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:597: const floorName = 'FAIL: routine-floor-15-minutes: ';
.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:601: return { ok: false, reason: 'routine-floor-15-minutes', detail: floorLine.slice(floorName.length) };
.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:68: 'routine-floor-15-minutes',
.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:300: if (floor.ok) pass('routine-floor-15-minutes', `${shown}: "${bot.trigger.expression}" fires at most every 15 minutes`);
```

The `grant-scope-unsupported` detail text does not contain the words `this phase`.

## Terminal screen keys

| Where | Key | Action |
|---|---|---|
| Main screen and inbox | `Alt+1` to `Alt+4` | Pick the Activity, Inbox, Routines or Chat tab |
| Main screen and inbox | `[` and `]` | Cycle tabs, the fallback where Alt does not reach the terminal, such as macOS Terminal |
| Main screen and inbox | `Ctrl+P` or `?` | Open the command palette |
| Main screen and inbox | `Ctrl+C` | Exit |
| Main screen and inbox | `Ctrl+D` | Exit |
| Chat tab | `Up` and `Down` | Scroll the transcript one line |
| Chat tab | `PgUp` and `PgDn` | Scroll the transcript one window |
| Chat tab | `Enter` | Start typing a message to the chosen bot |
| Chat tab | `b` | Open the bot picker |
| Chat, typing | Any printable character | Add it to the message |
| Chat, typing | `Enter` | Send the message, unless a send is already out |
| Chat, typing | `Up` and `Down` | Recall an earlier sent line, or go back to the draft |
| Chat, typing | `Backspace` | Delete the last character |
| Chat, typing | `Esc` or `Ctrl+C` | Leave typing and keep the draft |
| Chat, typing | `Ctrl+D` | Exit |
| Chat, bot picker | `Up` and `Down` | Select the bot above or below |
| Chat, bot picker | `Enter` | Choose the bot and read its conversation |
| Chat, bot picker | `Esc` or `Ctrl+C` | Close the picker and keep the bot chosen before |
| Chat, bot picker | `Ctrl+D` | Exit |
| A list | `Up` and `Down` | Select the row above or below |
| A list | `PgUp` and `PgDn` | Page up or down |
| A list | `Enter` | Open the selected item, on the inbox tab |
| Command palette | `Up` and `Down` | Select the entry above or below |
| Command palette | Any printable character | Filter the list |
| Command palette | `Backspace` | Delete the last filter character |
| Command palette | `Enter` | Run the selected entry |
| Command palette | `Esc` | Close the palette |
| Command palette | `Ctrl+C` | Close the palette |
| Command palette | `Ctrl+D` | Exit |
| Answer overlay | `y` | Approve once |
| Answer overlay | `n` | Deny |
| Answer overlay | `1` to `9` | Pick a numbered option |
| Answer overlay | `t` | Start a typed answer |
| Answer overlay | Any printable character, while typing | Add it to the typed answer |
| Answer overlay | `Enter`, while typing | Send the typed answer |
| Answer overlay | `Backspace`, while typing | Delete the last character |
| Answer overlay | `Esc` | Close the overlay |
| Answer overlay | `Ctrl+C` | Close the overlay |
| Answer overlay | `Ctrl+D` | Exit |
| Too-small screen | `Ctrl+D` | Exit |

`[`, `]`, `?` and the tab keys are text while you type, so press `Esc` first to change tabs. A paste is added to the message with each line break as a space and never sends it.

## Diff since the plan

```text
 .skilled/bin/bots.cjs                              |   7 +-
 .skilled/crates/bots-tui/src/cli.rs                |  45 ++
 .skilled/crates/bots-tui/src/lib.rs                |   5 +-
 .../system-skilled-bots/runtime/lib/README.md      |   4 +-
 .../system-skilled-bots/runtime/lib/answer.ts      |  10 +-
 .../runtime/lib/channel-approval.ts                |  34 +-
 .../runtime/lib/channel-queue.ts                   | 454 +++++++++++++++------
 .../runtime/lib/channel-slack.ts                   |  14 +-
 .../runtime/lib/channel-terminal.ts                |   7 +-
 .../runtime/lib/channel-whatsapp.ts                |   5 +-
 .../system-skilled-bots/runtime/lib/channel.ts     |  16 +
 .../runtime/lib/conversation.ts                    |   8 +-
 .../system-skilled-bots/runtime/lib/delivery.ts    |   6 +-
 .../system-skilled-bots/runtime/lib/dispatch.ts    |  17 +-
 .../system-skilled-bots/runtime/lib/installer.ts   |  14 +-
 .../runtime/lib/request-drain.ts                   |  28 +-
 .../runtime/lib/request-queue.ts                   | 114 +++++-
 .../system-skilled-bots/runtime/lib/runner.ts      |  12 +-
 18 files changed, 615 insertions(+), 185 deletions(-)
```
