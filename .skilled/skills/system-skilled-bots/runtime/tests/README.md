---
title: "system-skilled-bots runtime tests"
description: "Vitest suites, shared test worlds and the post-commit hook harness for the system-skilled-bots runtime."
trigger_phrases:
  - "skilled bots runtime tests"
  - "bots vitest suites"
---

# system-skilled-bots / runtime / tests

---

## 1. OVERVIEW

This folder is the executable test surface for the bots runtime. Each .vitest.ts file covers one `lib/` module or one end-to-end behavior of a verb. Five support files build the temp worlds those suites share. One shell harness drives the post-commit hook leg.

Every test works in temp folders outside the checkout: a temp state root, temp repositories, a temp Skilled tree and a temp agents folder. Executors are stubs first on a PATH that holds nothing else, and `launchctl` is answered by an in-process stand-in. Channel suites send through a scripted fake transport, so no test opens a socket. No test calls a model or the real scheduler, and none writes the operator's state root or agents folder.

---

## 2. DIRECTORY TREE

```text
tests/
├── fixtures/                 # BOT.md inputs, stub binaries and child drivers
├── support.ts                # Temp worlds and isolated git
├── runner-support.ts         # Runner worlds with a stub codex on PATH
├── queue-support.ts          # Queue folders, records and one drain pass
├── status-support.ts         # Run records, install records and a launchctl stand-in
├── channel-support.ts        # Channel worlds, a fake transport and the conformance driver
├── post-commit-leg.test.sh   # Hook harness, run by hand
└── *.vitest.ts               # One suite per module or behavior
```

---

## 3. FILES

### Support

| File | Responsibility |
|---|---|
| `support.ts` | Creates temp state roots, temp repositories and a temp Skilled tree, and runs git with a temp HOME and no system config. |
| `runner-support.ts` | Builds runner worlds from `fixtures/bots/` with the stub executors from `fixtures/stub-executor/` first on PATH. |
| `queue-support.ts` | Names a world's queue folders and run records, writes needs-you items to the state root and runs one drain pass with the recursion guard's host reads pinned empty. |
| `status-support.ts` | Builds run records, needs-you items, install records with their job files and a stand-in for `launchctl`, all in temp folders. |
| `channel-support.ts` | Builds a temp state root with the bots CLI pointed at it, a scripted fake transport that opens no socket, the capability-matrix driver and a fake platform standing where each provider's API stands. The fake platform answers the Telegram and Slack edit calls, and a conformance edit case names a message id in each channel's own form. |

### Contracts and Schedule

| File | Responsibility |
|---|---|
| `definition.vitest.ts` | Worked BOT.md shapes, rejected definitions, isolation resolution, the author template, executor bounds and the event start. |
| `repo-config.vitest.ts` | `readRepoConfig` defaults, the `fatigueThreshold` key with its default of 10 and named refusals. |
| `identity.vitest.ts` | The shared resolver shape, `identityGuard`, two checkouts of one origin and `identityKey`. |
| `identity-refusal.vitest.ts` | A repository with no remote and no declared identity cannot enqueue and writes nothing. |
| `state-root.vitest.ts` | `userStateRoot`, the user-level layout, run folders and placement guards. |
| `approval.vitest.ts` | Unattended runs refuse a bot nobody approved and a `BOT.md` or bots config changed since approval, never run a planted precheck and run again once a manual run approves the change. |
| `run-record.vitest.ts` | Record validation, the `awaiting-decision` exit and worktree evidence. The event key and workflow fields. |
| `switches.vitest.ts` | The disable and pause stop files. |
| `needs-you.vitest.ts` | Needs-you item validation, derived state and the `failure-notice` kind that holds no bot. |
| `cron-translator.vitest.ts` | Cron field forms expanded to calendar dictionaries with each refusal asserted by id, plus the preview of a cron string's next five fire times in its zone. |
| `slot-lister.vitest.ts` | Slot listing under a fixed time zone across both daylight-saving changes of 2026, checked against a minute-by-minute cron walk. |
| `slot-accounting.vitest.ts` | Grace windows, lateness classes and skipped-slot summaries on records the runner writes. |
| `label.vitest.ts` | Bot labels, drain labels and the refusal to parse foreign labels. |

### Runner, Dispatch and Isolation

| File | Responsibility |
|---|---|
| `runner.vitest.ts` | Manual runs, refusals before dispatch, a timed-out precheck ended with its whole process group, stops during dispatch, needs-you decisions and lineage cleanup. |
| `cli-run.vitest.ts` | `bots run --schedule-index` is a usage error unless the scheduled-fire marker is set, the job values stay out of the child and the precheck, and the run usage text names both the shared checkout and the worktree. It also runs the routines text row, the routines clock payload and `bots schedule preview` with its five slots, its fewer-than-five line and its `schedule-not-cron` exit. |
| `cli-logic.vitest.ts` | `bots stop` ending a live run and saying there is nothing to stop for an idle bot, `bots activity --explain` printing every row of a bot with its reason and detail, and `bots runs show` printing what one run did with its answer in text and as JSON, plus the refusal of a run id no record names. `bots status --json` counting the open items of other identities without naming their questions, and a chat message to a busy bot saying the message waits instead of ending with no reply. |
| `runner-hardening.vitest.ts` | A run that throws or cannot record its result ends with one record and a released lease, and an unreadable needs-you item holds the bot without dispatch. |
| `runner-kill.vitest.ts` | A run killed mid-dispatch holds its lease while alive, then is reclaimed and closed as unknown once its owner is proved gone by pid and start token. |
| `postcheck.vitest.ts` | The `postcheck` key parsed beside the precheck and refused when empty. A run that claimed success fails when its postcheck exits non-zero and counts in the streak, a run whose postcheck exits 0 stays completed with the check run in the working folder, no postcheck runs after a failed run, and the request of a run that failed its postcheck quarantines at once. |
| `run-control.vitest.ts` | `bots stop` answering there is no live run for an idle bot and ending a live run that names the operator and stays out of the streak, a stop request read only for the run it names, and a live run given a progress field from its output log without its text. A child that writes nothing for its stall bound ends the run and is classed stalled, and the request of a run an operator stopped quarantines rather than running again. |
| `run-logic-review.vitest.ts` | A stalled run kept out of the failure streak, a run that reports on stderr and still works left alone, and a stall bound refused for a kind that writes nothing until it ends. A provider wait with no queue behind it counts toward the streak and tells the failure targets on a manual run, while a queued run leaves it to the queue. `bots stop` says stopped only for a run the stop ended, the until continuation series carries through a parked continuation and its resume, and `bots runs show` refuses another repository's run without `--all` and is refused inside a bot run. |
| `leftover-child.vitest.ts` | A dead run's child that still works, shown in the activity read as a leftover child that holds the bot and ended by `bots stop`. A child whose group outlives SIGKILL is never reported ended. |
| `side-file-before-token.vitest.ts` | The child a run spawns is named in the lease side file before its start token is read, so a run that dies inside the `ps` read still leaves a child the next drain can see. |
| `dispatch.vitest.ts` | The secret-literal detector, the bot prompt, the decision marker parser and the final answer reader. |
| `dispatch-group.vitest.ts` | The bots dispatch awaits an asynchronous audited runner that runs the child in its own process group, so a timed-out run ends the grandchild its executor started after a 5-second kill grace. The event loop keeps turning while it runs, so the lease heartbeat lands. A run's 10-minute lease records the owner start token in `owner_start_token`. |
| `no-update.vitest.ts` | The no-update marker read only at the start of a line. A run that reports no update completes, marks its record and tells no declared target, while a run with news still tells its targets, the reply to a chat that asked is kept, and the quiet outcome is named on the activity row. |
| `posture.vitest.ts` | The posture matrix over executor kinds. |
| `result-ledger.vitest.ts` | Result events through the append gateway, stored once per key. |
| `isolation.vitest.ts` | Worktree placement, removal, a tree kept for gitignored changes, worktree runs through the runner and a parked worktree run with its resume. |
| `session-resume.vitest.ts` | Each executor kind that can name its session mapped to its arguments and every other kind mapped to none. A pi bot runs under the session id its record keeps and reopens that session after the answer, a claude session resumes only while the harness still holds its transcript, and a kind with no session flag gets no session and a cold resume. |
| `delivery.vitest.ts` | Target resolution, the one notice a failure streak gets, the fatigue threshold reached through a run and the desktop channel sent to a stub that counts calls. |
| `import-closure.vitest.ts` | The module graph of a light verb. `status`, `installer`, `event-intake`, `run-context`, `run-history`, `needs-you` and `request-queue` reach none of `runner`, `request-drain`, `answer` or `channel-whatsapp`, and every listener entry reaches no runner either. Each light verb prints the document and the exit a full load prints. Started from `bots.cjs`, `status`, `activity`, `runs`, `routines`, `inbox`, an empty `drain` and each listener load no runner module, and every listener refuses `secret-unknown` before it binds a port. |

### Request Pipeline

| File | Responsibility |
|---|---|
| `request-record.vitest.ts` | The idempotency key comes from the event, never the body, and a resume keys on its item. |
| `request-queue.vitest.ts` | Every queue move is one rename between sibling folders. Quarantined requests grouped by reason. |
| `pid-reuse.vitest.ts` | A claim whose owner pid now belongs to a later process reads as orphaned. An owner sidecar with no `startToken` keeps the pid rule, and a claim records the `startToken` of the process that took it. |
| `lease-refresh-window.vitest.ts` | A holder refreshing its lease in a tight loop in its own process is never displaced by a second acquirer, because the refresh renames a fresh record over the lease. |
| `lease-heartbeat.vitest.ts` | The lease heartbeat moves forward while the executor works, and a reclaimed lease whose pid is alive under another start time closes the killed run's record. |
| `live-run-token.vitest.ts` | The activity read lists no working run for a lease whose pid is alive under another start time, and a lease with no token keeps the pid rule. |
| `orphan-triage.vitest.ts` | An orphaned claim triaged by its dispatch evidence. An orphan no run ever started returns to the inbox with one more attempt and runs once it is due, while an orphan a lease side file names, one a recorded run names, or an undispatched orphan with no attempt left quarantines. |
| `orphan-race.vitest.ts` | A pass carrying on with the watched folder after another pass quarantined the orphan it was about to take. |
| `orphan-recovery.vitest.ts` | Opt-in recovery of an orphan that had started, read as a boolean and off by default. An opted-in bot's orphan goes back to the queue naming the interrupted run, twice through real passes without spending attempts and quarantined the third, and the recovery run is told what it is and reopens the interrupted run's pi session. A bot that did not opt in still quarantines its orphan, and a recovery whose evidence named no run names none and reopens no session. |
| `orphan-live-child.vitest.ts` | An orphan whose child's group still lives is not recovered, is neither retried nor quarantined on a bot without recovery, and keeps a new run off the bot's lease. A child past its deadline ends the way a timeout does and the request is then recovered, and the child a run spawns is recorded in the lease side file. |
| `dedupe.vitest.ts` | One source event sent twice with a changed payload runs once. |
| `quarantine.vitest.ts` | Every refused request leaves the watched folder with its reason and is never replayed. |
| `retry.vitest.ts` | A failing request runs at most the retry bound, then quarantines. Each retry waits before it runs again. A run that already ran or an author error quarantines at once, and a missing executor stops the pass without spending an attempt. |
| `busy-wait.vitest.ts` | A `lease-held` or `awaiting-resume-hold` refusal sends a request back as `deferred` with a `notBefore` time and no attempt counted, and a chat request waits the same way. The wait doubles with each deferral up to 15 minutes, and a request still waiting after six hours quarantines as `wait-bound`. A failed run still counts its attempt and waits before each retry. |
| `provider-wait.vitest.ts` | A rate-limited run recorded under its own reason with the marker it matched, a plain crash kept a crash, and a queued run's provider waits left out of the failure streak. The request goes back with a long not-before time and no attempt counted, a request inside the retry bound is never quarantined while the provider stays down, the wait is named on the queued request's activity row, and a chat request waits rather than quarantining. |
| `race.vitest.ts` | Two drain processes released together against one request leave exactly one run. |
| `drain-lanes.vitest.ts` | `drainLanes` read from the config and refused outside 1 to 8. A quick bot runs beside a slow one when lanes are configured, two bots that write the shared checkout share one serial lane, one bot's requests run one after another inside its lane, the cap holds, and no `drainLanes` key runs serial. |
| `injection-scan.vitest.ts` | The six injection rules and their severities, ordinary messages with no warning, the list on the request and the run record, a malformed list refused on read-back, a flagged request still run and the `runs show` warning line. |
| `systemd-backend.vitest.ts` | Golden systemd units for a calendar bot, an interval bot, the drain and a listener, the calendar mapping and the quoting, the property-list reader against `plutil` on macOS, and a whole install, enable, disable and uninstall through the Linux seams with a fake `systemctl`. |
| `ui-release.vitest.ts` | The release manifest, the target map, each verify refusal, a download from a release folder that installs an executable only when verified, the release step's two commands and the typed yes of `bots ui --download` with its refusals. |
| `capability-report.vitest.ts` | One row per catalog feature from a vitest report and a cargo log: pass only when every listed test passed, fail on any failure, not run for a feature with no automated test or a missing result, and the shipped catalog read with no results. |
| `payload-contract.vitest.ts` | The chat transcript, the conversation list and the inbox with grants printed by a real CLI, held to their frozen shapes in `fixtures/payload-shapes.json` under one payload contract, every key of the crate's samples still printed, and the keys a crate sample still lacks named exactly. |
| `queue-property.vitest.ts` | A `fast-check` property test over random enqueue, claim, crash, retry and drain sequences, with seed 20261205 and 60 runs. A request sits in one folder. No request is dispatched again once a run of it has completed or a drain died holding it. Attempts stay within the retry bound. Every request ends in done or quarantine. |
| `queued-run.vitest.ts` | A drained request's prompt reaches the run, and the runner writes its record once. |
| `resume.vitest.ts` | Resume requests keyed by the needs-you item, drained like any request, and scheduled or queued runs held while an answered item waits for its resume. |
| `answer.vitest.ts` | `bots answer` records the answer before one resume request, refuses any answer but `dismiss` on a failure notice, and items can expire. The surface stored on the answer. |
| `event-intake.vitest.ts` | The three adapter rows, the listener's size, signature and timestamp checks, one request per matched bot, the seen marker prune at start and the `intake:<provider>` job install. |
| `event-poll-clickup.vitest.ts` | The ClickUp poll fetcher failing closed. A first pass records the time and sends no request, a newer or damaged cursor is refused untouched, a pass enqueues the entry and advances the cursor, entries changed since the cursor or entered exactly at it are skipped, every page is read to the last, time in status is asked in chunks of 100 ids, and a 429 backs off by its `Retry-After` or fails closed after three retries. The token stays out of every output while the intake polls on the slots of the poll start, arms the next slot, waits at most one day on one timer and names a bot the floor left out once. |

### Installer, Status and Checker

| File | Responsibility |
|---|---|
| `installer.vitest.ts` | The install transaction, the disabled default, preflight with its `registered-roots-unreadable` refusal, uninstall, the drain job, the pinned state root and identity, the approval install and enable write, and job environments resolved from other shells. Also a channel listener's kept-alive job, its `listen.<channel>` record key and its refusal of a channel no listener job runs. Also the held `daemon:signal` and `tunnel:whatsapp` jobs with their `daemon.signal` and `tunnel.whatsapp` records, the daemon's loopback address and its lack of an account argument, a quick and a named tunnel command line with no token, the tool taken from PATH, a tunnel reinstall keeping the kind its record holds, and the `tool-path-invalid` and `tunnel-kind-invalid` refusals. |
| `setup-bootstrap.vitest.ts` | Stage one of `bots setup` driven in process with a fake Node version, a fake resolver and a fake runner, so no case runs npm or touches a real tree. The check names the missing deps with both `npm ci` commands and never the module error, a ready tree proceeds and prints nothing, a node outside the engines range fails before any npm call, and a yes runs exactly the two calls in order after the consent names the tree's real path and says npm runs install scripts. A failed first call stops before the second, and a recheck that still finds tsx missing fails. |
| `cli-setup.vitest.ts` | The `bots setup` verb driven in process with no tty, so the plan prints one command per line, `setup-needs-tty` exits 4 and the state root stays byte-identical. The guards refuse a bot child before any parse or check and a missing dependency before the runtime loads, `--check` prints one line per step with its exit and its `--json` document, a record entry with no undo is refused by name, a `skilledTree` the config step writes is the tree the later steps use, and the FS-11 doctor routes reach setup read-only with no writing form. |
| `first-run-setup.vitest.ts` | The first run walked end to end over a temp checkout. FS-03 config is shown and written only after yes, with an identity two remote-less repos do not share and state folders at 0700, FS-04 lands a first bot from the default recipe that the real checker passes, FS-05 installs and enables the drain job after one yes and takes it back when enable fails, FS-06 offers the commit trigger only for a git-hook bot, FS-07 builds the screen from source and offers `brew install rust` when cargo is missing, FS-08 asks one question per channel, and FS-10 removes only what setup itself did. Every write and delete stays inside the checkout. |
| `status-index.vitest.ts` | Index build and rebuild parity, retention bounds and what retention never deletes. The row count of one identity. |
| `status.vitest.ts` | Reading `launchctl print`, every row state, needs-you rows, the routine next fire, the reinstall flag and unregister. Each configured channel's listener in the report and its text line. The rule that a listener job draws no bot row. The duration part on a row, quarantined requests by reason and the count `--unregister` hid. |
| `run-history.vitest.ts` | Run records newest first with the tie order between two runs of one instant and an unmeasured duration or cost kept null, and the `bots runs` verb in text, in JSON and inside a bot run. |
| `bot-check.vitest.ts` | Runs `../../scripts/bot-check.cjs` on a temp copy of every fixture under `../../scripts/fixtures/` and checks one defect per hard invariant, a folder that differs from its bot id included, and the workflow fixtures with their seven hard ids and two advisories. |
| `recipe-gate.vitest.ts` | The six shipped recipes, each with its plain-text definition and `recipe.json` and no markdown, filled with their samples so the definition checker passes every one, and a fill that keeps the origin comment and prints the operator commands. The gate fails the recipe whose definition carries an unknown frontmatter key, lost its origin line or gained a fourth parameter key. A fill refuses an invalid, parent-relative or absolute bot id, a bots or bot folder that is a link, a dangling `BOT.md` link, a value holding a line feed or carriage return or a shell command, a second fill of one id, an unknown recipe and an undeclared parameter. |
| `post-commit-leg.test.sh` | Commits through the real post-commit hook in temp repositories and counts what lands in the watched folder of a temp state root. Vitest does not collect it. |

### Channels

| File | Responsibility |
|---|---|
| `channel.vitest.ts` | The undeclared-operation refusal, the message model, the config entry, every reply golden and a token redacted in a URL. Listener health read from the listen lease, up while the lease's process is alive and started since boot. |
| `channel-approval.vitest.ts` | A press resolved after a restart, refused past `expiresAt` and refused from a group, the fall-through to `answerItem`, the reply grammar and the rule that answers only a delivered prompt. |
| `channel-conformance.vitest.ts` | The capability matrix walked one case per transport and operation, an undeclared operation returning the unsupported result without reaching a platform, a declared operation returning one receipt under one key, and the hardening rows. Every transport queues the receipt line before a started run's own reply. Telegram and Signal also send their typing action once. Every chat transport answers on its own named surface. The edit rows run on Telegram and Slack, and a run's later message reaches the wire threaded on Slack alone. |
| `channel-link.vitest.ts` | A chat locked after five wrong codes and a chat whose actor is off the roster refused. A link completed from a group carrying one warning line. |
| `channel-queue.vitest.ts` | An uncertain send recorded as unknown, the backoff ladder, a prompt holding a secret withheld, the button and text forms and the reply target. |
| `channel-transports.vitest.ts` | The Telegram, Slack, terminal, Signal and WhatsApp transports against their wire tables, the credential probe before the first poll, the shared send rules and the golden set. The receipt line a started run gets and the Signal typing notice. The WhatsApp window that refuses a send outside 24 hours with no call, the in-place rewrite of an answered prompt on Slack and Telegram with the whole answer line, an edit with no message id that reaches no platform, and a Slack run threaded under its first message in its own chat. |
| `cli-channel.vitest.ts` | `bots channel link`, `unlink`, `roster`, `list`, `send` and `drain` with their exit codes. In `list`, the listener line, the held counts, the `notApprover` document and the WhatsApp window lines with their `windows` document, plus enable and disable of a listener id. A drain that rewrites a prompt answered on the host. |
| `cli-intake.vitest.ts` | `bots intake listen` refused `child-write-refused` in every form inside a bot run before its own argument checks, the usage refusals, a listener on loopback under the default secret name and a secret the vault does not hold. |
| `cli-json-error.vitest.ts` | A refusal under `--json` is one object on stderr with the prose reason, its class from `REFUSAL_CAUSES` and the same exit code. |

### Channel Setup

| File | Responsibility |
|---|---|
| `setup-steps.vitest.ts` | The setup record written at 0600 in the identity folder with `setup.lock` beside it and no secret value in it, the resume at the first step whose live check fails even when the record says it was done, a waiting step ending the walk before a later step is checked, setup kept as the author of a step a later check finds done, a check that applies nothing and writes nothing, the `setup-record-malformed` refusal for a bad record or a later schema version, and `setup-busy` while another setup holds the lock. |
| `channel-setup.vitest.ts` | A stopped setup resumed at the probe with no stored secret asked for again, a host tool installed only after a typed yes and a second yes before `brew uninstall`, the shipped Slack manifest and a step sheet per channel, secrets walked through the vault with the WhatsApp verify token shown once, the probe naming the exact failing secret or daemon address, the link code and its wait, the handshake and callback URL on loopback and through a tunnel, every planted value kept inside the secrets folder under the state root and `--remove` reversing only what setup itself did. |
| `cli-channel-setup.vitest.ts` | The verb driven in process with no tty and a fetch that throws, so no case reaches a network or a host change. `child-write-refused` with exit 2 for all five forms inside a bot run and no usage line printed, the pending commands with `setup-needs-tty` and exit 4 leaving the state root byte-identical, a line per step from `--check` with its exit and its `--json` document, a malformed hostname refused with exit 4 and `confirmChange` taking only a typed yes after the commands print. |

### Conversation and Chat

| File | Responsibility |
|---|---|
| `conversation.vitest.ts` | The nine-key message, the append-only file at mode 0600, the eight routing rules, the id block with its escape and bound, the injection rows and two appenders interleaving. |
| `cli-chat.vitest.ts` | `bots chat` appending a human and a bot message, routing an addressed message, the `bot-unknown` and usage exits, `/exit`, `transcript`, the parked and failed forms, a duplicate message id, the resumed reply, a stored secret refused and a three-line paste. |
| `bot-identity.vitest.ts` | A conversation title derived from the first human message with the address dropped, cut at a word under the cap and removed by a reset, `bots chat --rename` with `--list` and `--search`, and an empty, long or secret title refused. An alias parsed with the id grammar and resolved after an id, `@alias` routing a chat message with the alias in the reply and notice, and the checker failing a duplicate alias or an alias equal to an id. `AGENTS.md` placed before the body and after the memory, read as a regular file under its cap, a file over the cap or holding a secret refusing the run, and a file added after approval drifting an unattended run. A title checked against every stored value at display and cut on a character boundary, with bidi overrides and zero-width characters dropped. |

### Memory, Skills and Secrets

| File | Responsibility |
|---|---|
| `memory.vitest.ts` | The shared and per-bot append, the bound, `list`, `forget`, the owner-only rule, the line grammar, a torn line, a stored secret refused and the state root. The optional run field. |
| `skills.vitest.ts` | `parseSkillList` and its refusals, `loadSkills` with the per-skill and total caps and the pinned digest, and `renderSkillsPrompt` with a closing tag escaped. |
| `skill-proposal.vitest.ts` | `writeProposal` writing the draft then the proposal then the item, its refusals, the repair of an interrupted proposal and the pin that refuses a stale target. |
| `secret-matcher.vitest.ts` | The indexed matcher finding the same stretches as a per-value scan, overlapping matches merged and touching ones kept apart, and `findSecretLiteral` in one pass. |
| `secrets.vitest.ts` | The file and keychain backends, the index reader, the write rule and its orphans, the known-secret map, the scratch keychain, injection and its keys, the post-run scan, the vault boundary, the dispatch env gate, the leak surfaces, an unreadable vault and the `secret` verb. |

### Activity, Actor and Approval

| File | Responsibility |
|---|---|
| `activity.vitest.ts` | The group order, the empty read, one data set compared against the screen's own sample, the refresh on read and the row sources. |
| `actor.vitest.ts` | The actor resolution matrix, the pinned operator and the adversarial rows. |
| `action-kind.vitest.ts` | `classifyAction` over the six kinds in order, a whole-word match only, the declaration tokens removed before the scan and the `ACTION` line taking the declared kind as a floor. |
| `approval-ladder.vitest.ts` | `decideApproval` with the first answer winning, never returning rungs 2 to 4, the 21-row matrix, the scope rule and the adversarial questions. |

### Apps, Routines and the Screen

| File | Responsibility |
|---|---|
| `apps.vitest.ts` | The apps declaration and its refusals, resolution against the UTCP config, the filtered file written into the run folder and the worktree root with its restore, the record, the child environment and the `apps-refused` and `apps-unenforceable` refusals. |
| `routine.vitest.ts` | The routine block, the trigger rendered from the first start, the fifteen-minute floor, the `does` to delivery mapping and each parse refusal by name and the event start. |
| `routine-state.vitest.ts` | The state file at mode 0600, the `until` outcome, the fatigue streak and its one item, the repository threshold and the question that names the most frequent reason, the last run the file records, a refusal with no failure class, runs counted only after `enabledAt`, the streak read from one records listing and the repair of an interrupted write. |
| `until-continue.vitest.ts` | The continue count parsed and refused outside 1 to 10 or without an `until` check. One continuation keyed by the series after an unmet check, the series stopping at its count, nothing queued when the check is met or the routine sets no count, and a continuation refused once a newer run of the bot has started. |
| `workflow.vitest.ts` | The workflow file shape and its refusals, the cross-file step check, the `bots workflow check` verb with its exit codes and `--json` document, and the precheck gate that starts no run. |
| `chain.vitest.ts` | WF-10. The step after one completes queued exactly once, even before the finished step leaves the claimed folder, a step waiting for every step it needs, two workflows one run starts kept apart, and nothing queued once the workflow file drifted or no workflow is approved. The approval owner-only and hashed from the bytes it parsed, the chain lock waited on then taken over, and a ninth step, a second queueing of one step, a chain start from chat or a resume, a continuation after a failed step and a progress file that is torn or names another chain all refused. `bots enqueue` and `bots drain` are refused with exit 2 inside a bot run. The workflow and step recorded on the run the chain queued. |
| `cli-ui.vitest.ts` | `bots ui` handing the screen binary the resolved repo and the Skilled tree, passing its exit code through, `--mono` under `NO_COLOR`, `--ascii`, the `ui-unavailable`, `ui-not-built` and `ui-contract-mismatch` refusals and the unknown-option exit. |
| `ui-window.vitest.ts` | Where `bots ui` opens: the current terminal by default, a new ghostty, wezterm, kitty or Terminal window when `--terminal` names one, the argv each window gets and a named terminal that runs in place where there is no desktop, each case on a fake filesystem and env so no window opens. |

### Command Assets

| File | Responsibility |
|---|---|
| `command-assets.vitest.ts` | Every CLI call a `/bots:*` workflow asset names, parsed by the exported `parseArgs` so an unknown verb, option or extra argument fails. The reverse direction holds every option of an owned verb to a step that names it or a waiver with its reason, a stale waiver fails, and every CLI verb is either owned by a route or recorded as CLI or screen only. |
| `hub-routing.vitest.ts` | The plural `bots runs` scored through the hub's compiled router and its built snapshot lands on the status mode, and `bots run` with a bot name on the run mode, so the run keyword's prefix match cannot take the status phrase. |

### Suite Shape

| File | Responsibility |
|---|---|
| `suite-shape.vitest.ts` | The two projects the config declares. Both hold a numeric worker cap and `process` never gets more than `light`. The group orders are 0 and 1. Every .vitest.ts file in this folder is matched by exactly one project. |

---

## 4. VALIDATION

Run from the repository root. Vitest collects only the .vitest.ts files.

```bash
cd .skilled/skills/system-skilled-bots/runtime && npm test
```

Expected result: every suite passes and Vitest exits 0.

The suite runs as two projects. `light` holds the files that start no process and runs first with 8 workers. `process` holds every other suite file and runs after it with 6. Whether a file starts a process decides the split, and `suite-shape.vitest.ts` holds the split to a partition.

The hook harness is a separate script. It prints one `PASS:` or `FAIL:` line per row and exits 0 only when every row passes.

```bash
bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh
```

---

## 5. RELATED

- [Runtime overview](../README.md)
- [Runtime library](../lib/README.md)
- [Test fixtures](fixtures/README.md)
- [Checker fixtures](../../scripts/fixtures/README.md)

<!-- readme-check
allow-count Five support files | the five support files are named in the DIRECTORY TREE and the Support table, and the folder also holds the .vitest.ts suites and the shell harness
-->
