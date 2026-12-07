# User guide delta: section 8 LOOPS AND WORKFLOWS

Audit of `.skilled/skills/system-skilled-bots/USER-GUIDE.md` lines 1157 to 1529 (`## 8. LOOPS AND WORKFLOWS` through the end of `### Recipe 5`) against the merged code in this checkout. Notes only. The guide is not edited here.

Method: every guide sentence that names a literal was read against the file that prints it. Line numbers before a quote are the guide's. Line numbers after a literal are the code's, read from the file itself. The intake, `workflow check`, `workflow approve`, `enqueue`, `drain`, `secret set` and `channel setup --check` were run for real in a `mktemp -d` world against loopback. The launchd install blocks were read from the code and not run, because this session may not call `launchctl`.

Reading the "Wrong today" parts: a bullet that ends `No change needed` records a claim that was checked and holds against the merged code. Every other bullet is a claim the code contradicts or leaves incomplete, and it is the one to change.

Sources read in full: `USER-GUIDE.md` lines 1157 to 1529, this packet's `spec.md` (Section map, Setup additions to the guides, D7 precheck), `.skilled/bin/bots.cjs` (the `workflow`, `intake`, `enqueue`, `drain`, `answer`, `grants`, `routines` and `schedule` verbs and the child bar), `scripts/bot-check.cjs`, `runtime/lib/workflow.ts`, `chain.ts`, `event-intake.ts`, `event-adapters.ts`, `event-poll-clickup.ts`, `request-record.ts`, `request-queue.ts`, `request-drain.ts`, `definition.ts`, `routine.ts`, `routine-state.ts`, `installer.ts`, `plist-render.ts`, `label.ts`, `state-root.ts`, `status.ts`, `run-record.ts`, `approval-ladder.ts`, `answer.ts`, `channel-setup.ts`, `assets/recipes/{clickup-code-review,review-then-fix,artifact-hand-off}`, `runtime/tests/{event-intake,chain,workflow}.vitest.ts` and `runtime/tests/fixtures/event-intake/`.

Known Limitations lists read: `011-declared-chain` items 4, 6 and 7 (a parked step ends its chain run, no declared-chain recipe, only a queued run starts a chain). `002-cli-clarity` item 6 names `USER-GUIDE.md:699`, `:916`, `:917` and `:985`, all outside this range. `012-channel-messages` item 6 names `USER-GUIDE.md:1100`, outside this range. `001-trust-gates`, `003-screen-fixes`, `009-screen-commands`, `014-trigger-extensions` and `015-create-mode-rename` name no line of this range.

---

## The three questions

### Can a chat or intake event start a chain?

A chat message starts no chain. An intake event does.

- `followChain` returns an empty list for any request whose `kind` is not `run` or whose `source` is `chat`: `if (request.kind !== 'run' || request.source === CHAT_SOURCE) return [];` at `runtime/lib/request-drain.ts:319`, with `CHAT_SOURCE = 'chat'` at `runtime/lib/conversation.ts:32`.
- An intake request is `kind: 'run'` with `source: adapter.provider` (`runtime/lib/event-intake.ts:266-276`), so it reaches `workflowsStartedBy(context.checkoutRoot, request.workflowId)` at `runtime/lib/request-drain.ts:321`. A bot that is the first step of an approved workflow therefore starts a chain run when its intake request completes.
- A commit request has the same shape, `kind: 'run'` with `source: COMMIT_SOURCE` (`runtime/lib/request-queue.ts:240-262`, `COMMIT_SOURCE = 'git-commit'` at `runtime/lib/request-record.ts:42`), so it starts a chain too.
- A `bots run` and a scheduled fire start no chain, because neither goes through the drain. `followChain` is called from `drainQueue` alone, at `runtime/lib/request-drain.ts:450`.
- A resume starts no chain, because its `kind` is `resume` (`runtime/lib/request-record.ts:33`).

### What happens when the workflow file changes?

The chain stops there and nothing is printed.

- `planChain` refuses `chain-hash-drift` when the file's digest differs from the approved one: `if (input.fileDigest === null || input.fileDigest !== input.approvedDigest) { return { ok: false, reason: 'chain-hash-drift' }; }` at `runtime/lib/chain.ts:280-282`.
- `queueReadySteps` returns an empty list on that refusal and writes no progress: `const plan = planChain(...)` then `if (!plan.ok) return [];` at `runtime/lib/request-drain.ts:274-275`.
- The drain discards the list `followChain` returns, so no line names the drift: `if (outcome?.kind === 'completed') followChain(chainContext, request, outcome.runId);` at `runtime/lib/request-drain.ts:450`.
- The approval is unchanged, so the operator runs `bots workflow approve <workflow-id>` again to resume the chain. `approveWorkflow` writes the new digest at `runtime/lib/installer.ts:2014-2026`.
- `bots workflow check` does not report the drift. It reads the file and its steps and never reads the approval (`scripts/bot-check.cjs:191-214`).

### What a step that parks does

The chain waits, and the resumed run never moves it.

- Only a `completed` outcome calls `followChain`: `if (outcome?.kind === 'completed') followChain(...)` at `runtime/lib/request-drain.ts:450`, with the comment `// Only a completed run moves a chain on. A parked run waits for its answer and starts nothing.` at `runtime/lib/request-drain.ts:449`.
- A parked run routes to `done` (`case 'awaiting-decision': return { kind: 'done' };` at `runtime/lib/request-drain.ts:172-173`), so its request leaves the queue and its step is never added to `progress.completed`.
- The answer queues a `resume` request (`runtime/lib/request-record.ts:33`), and `followChain` returns an empty list for it at `runtime/lib/request-drain.ts:319`. So the step never completes in that chain run and every step that needs it is never queued.
- This is `011-declared-chain` item 4, confirmed against the code.

---

## 8.0 The section opening

#### 8.0 The section opening Wrong today

- Line 1159, `A workflow is two or more bots where one bot's work feeds the next.` Wrong. A workflow is now one declared file, `bots/<workflow-id>.workflow.yaml`, beside the bot folders (`runtime/lib/chain.ts:102-104`, `WORKFLOW_FILE_SUFFIX = '.workflow.yaml'` at `runtime/lib/workflow.ts:28`). It holds one or more steps, so a one-step workflow is valid: `if (!Array.isArray(rawSteps) || rawSteps.length === 0)` is the only length rule (`runtime/lib/workflow.ts:143-146`).
- Line 1159, `Both are built from the same parts: a start, a gate, a question and a stop.` Incomplete. A workflow file also carries `what` and `steps`, and each step carries `id`, `bot`, `precheck` and `needs` (`WORKFLOW_KEYS` at `runtime/lib/workflow.ts:34`, `STEP_KEYS` at `runtime/lib/workflow.ts:37`).
- Line 1161, `A bot cannot start, queue, schedule or answer another bot.` Incomplete. `intake` is refused too: `CHILD_REFUSED_VERBS` holds `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain`, `schedule` and `intake` (`.skilled/bin/bots.cjs:283`).
- Line 1161, `The runtime refuses those verbs inside a run with bots: child-write-refused and exit 2.` Incomplete. The bare line `bots: child-write-refused` is printed for the `CHILD_REFUSED_VERBS` set only (`.skilled/bin/bots.cjs:3160-3162`). `intake` prints `bots: child-write-refused: intake runs no write inside a bot run` (`.skilled/bin/bots.cjs:1883`), and `setup`, `grants` and `workflow approve` carry their own detail (`.skilled/bin/bots.cjs:1830`, `:1899`, `:1916`).
- Line 1161, `The bar reads the run marker in the child's environment.` Incomplete. It reads `SKILLED_BOT_RUN_ID` or `AI_SESSION_CHILD=1`: `const runId = env.SKILLED_BOT_RUN_ID;` then `return env.AI_SESSION_CHILD === '1';` at `.skilled/bin/bots.cjs:323-327`.
- Line 1161, `Every loop and every chain of bots is therefore driven from outside a run: by a schedule, by the queue, by a commit, by a chat or by your own script.` Incomplete. An intake event drives a run too (`runtime/lib/event-intake.ts:266-276`), and the drain follows a declared chain on its own (`runtime/lib/request-drain.ts:450`).

#### 8.0 The section opening To add

- The workflow file. Path `bots/<workflow-id>.workflow.yaml`, beside the bot folders (`runtime/lib/chain.ts:102-104`). Three keys: `what`, `start`, `steps` (`runtime/lib/workflow.ts:34`). A step has four keys: `id`, `bot`, `precheck`, `needs` (`runtime/lib/workflow.ts:37`). A `.workflow.yml` name is listed and refused by name, never skipped (`LISTED_SUFFIXES` at `runtime/lib/workflow.ts:31`).
- A minimal valid file, checked for real in a `mktemp -d` world:

  ```yaml
  what: collect the notes, then write the update
  steps:
    - id: collect
      bot: collect
    - id: write
      bot: writer
      precheck: test -f notes/collected.md
      needs: [collect]
  ```

- `start` is optional and takes an event start only: `start: {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}`. A `start` that is not an event start is refused `workflow.file-invalid` with the detail `start: expected an event start` (`runtime/lib/workflow.ts:197`). A source outside `EVENT_SOURCES` is refused `workflow.event-source-unknown` (`runtime/lib/workflow.ts:202-203`), and `EVENT_SOURCES` holds `clickup` alone (`runtime/lib/definition.ts:38`).
- `start` is checked and nothing reads it at run time. `chainStartStep` reads `workflow.steps[0]` and never `workflow.start` (`runtime/lib/chain.ts:170-174`), and no other module reads the field.
- `precheck` on a step must equal the precheck the named bot's `BOT.md` declares, or the checker fails `workflow.step-precheck-mismatch` (`runtime/lib/workflow.ts:330-334`).
- `needs` orders the steps and is checked for an unknown name (`workflow.needs-unknown`) and for a loop (`workflow.needs-cycle`) (`runtime/lib/workflow.ts:216-262`).
- The intake. `bots intake listen <provider> [--port <n>] [--secret <name>] [--team <id>]` runs `one webhook listener on 127.0.0.1 until stopped, for clickup, github or linear` (`.skilled/bin/bots.cjs:138-143`).
- The chain. `bots workflow approve <workflow-id>` approves one file by its sha256 under the state root, and the drain follows its chain until the file changes (`.skilled/bin/bots.cjs:167-169`).
- The tunnel pointer. The intake binds `127.0.0.1` only (`INTAKE_HOST` at `runtime/lib/event-intake.ts:43`), so a hosted provider needs a public address. The new tunnel subsection carries that.

---

## 8.1 What you can build with

#### 8.1 What you can build with Wrong today

- Line 1177, `| The runtime passing one bot's output to another | No | Hand over a file, a commit or --prompt text from your own script |`. The `No` is wrong. The drain now queues the next step when the previous step completes, so the runtime does connect one bot's completion to the next bot's run (`runtime/lib/request-drain.ts:297-330`). The artifact itself is still a file, so the `How you use it` cell keeps its point and the `Exists` cell changes.
- Line 1178, `| One file that defines a multi-bot workflow with branches or joins | No | No definition key does this. Chain bots from a script or the queue |`. Wrong on both cells. `bots/<workflow-id>.workflow.yaml` is one file that defines a multi-bot workflow, and `needs` gives branches and joins: two steps that both need `one` branch, and a step that needs `[one, two]` joins (`runtime/tests/chain.vitest.ts:181-192` for the join, `:230-239` for the branches). The checker prints the chain line for it (`scripts/bot-check.cjs:212`).
- Line 1179, `| Stored approval rules, auto-review or extra vigilant | No | --scope always is refused with grant-scope-unsupported |`. Wrong. `--scope always` is accepted and writes a standing grant: `ANSWER_SCOPES` holds `once`, `deny` and `always` (`.skilled/bin/bots.cjs:277`), and `STANDING_SCOPE = 'always'` at `runtime/lib/answer.ts:76`. The refusal `grant-scope-unsupported` is for `--scope conversation` alone (`UNSUPPORTED_SCOPES` at `.skilled/bin/bots.cjs:275`, the line at `:340`). Auto-review and extra vigilant are still not implemented: `NOT_IMPLEMENTED_RUNGS = ['rule', 'auto-review', 'extra-vigilant']` at `runtime/lib/approval-ladder.ts:34`.
- Line 1180, `| An HTTP trigger of its own | No | No trigger kind takes HTTP. The WhatsApp webhook serves WhatsApp only |`. Wrong on both cells. `trigger: {kind: event, source: clickup, events: [...]}` is a trigger kind that takes an HTTP event (`runtime/lib/definition.ts:52`, `:186-217`), and `bots intake listen clickup` serves it on loopback (`runtime/lib/event-intake.ts:43-52`).
- Line 1182, `The nine Yes rows are the parts you build with. The five No rows are the shapes people ask for first, and each one has a way around it that costs a line of shell rather than a new key.` Both counts are wrong today, before any change. The table holds ten `Yes` rows (lines 1167 to 1176) and four `No` rows (lines 1177 to 1180). The second sentence is also wrong for the workflow file, which is a new file rather than a line of shell.
- Line 1184, `A BOT.md holds sixteen frontmatter keys and none of them names a second bot: id, trigger, routine, runtime, budget, enabled, memory, delivery, isolation, sandbox, secrets, apps, skills, precheck, spec_folder and version.` Wrong count and an incomplete list. `FRONTMATTER_KEYS` holds seventeen, and `cursor` is the one the guide leaves out (`runtime/lib/definition.ts:130-149`, `'cursor'` at `:138`).
- Line 1184, `A key outside that set is refused unknown-key, so a workflow key is never quietly ignored.` Misleading now. A workflow is not a `BOT.md` key at all, it is a separate file at `bots/<workflow-id>.workflow.yaml` (`runtime/lib/chain.ts:102-104`). The `unknown-key` refusal still holds for a stray `BOT.md` key (`runtime/lib/definition.ts:130-149`).
- Line 1186, `run, enqueue, drain, schedule, answer, enable, disable, pause, resume and skill print bots: child-write-refused and exit 2 when they are called from inside a run.` Incomplete. `intake` belongs in that list (`CHILD_REFUSED_VERBS` at `.skilled/bin/bots.cjs:283`), and it prints the detail form, not the bare line.
- Line 1186, `remember, chat, status --unregister, status --rebuild, secret and channel add their own detail after the same name`. Incomplete. `setup`, `intake`, `grants` and `workflow approve` also carry their own detail: `bots: child-write-refused: setup runs no write inside a bot run` (`.skilled/bin/bots.cjs:1830`), `bots: child-write-refused: intake runs no write inside a bot run` (`:1883`), `bots: child-write-refused: grants is refused inside a bot run` (`:1899`), `bots: child-write-refused: workflow runs no write inside a bot run` (`:1916`).
- Line 1186, `The read forms stay open, so a bot can still read bots status, bots inbox, bots remember --list, bots chat --transcript, bots chat --list, bots secret list and bots channel list.` Incomplete in two ways. `bots grants list` is refused, list form included: `grantsBarRefusal` refuses every form (`.skilled/bin/bots.cjs:1897-1900`). `bots workflow check` stays open and is not named: it is dispatched before the child bar (`.skilled/bin/bots.cjs:3132`).
- Line 1168, `| An end condition and a failure stop | Yes | until_check exit 0 sets the bot completed. Ten failed runs in a row disable it and raise one item |`. Incomplete. Ten is the default of the `fatigueThreshold` key, not a fixed number: `DEFAULT_FATIGUE_THRESHOLD = 10` at `runtime/lib/repo-config.ts:105`, read at `runtime/lib/runner.ts:1906`.
- Line 1167, `| A cron start through launchd | Yes | routine.starts or trigger: {kind: cron}, then bots schedule install |`. Correct. No change needed.
- Line 1169, `| A queue of run requests | Yes | bots enqueue, bots drain, bots schedule install drain |`. Correct. No change needed.
- Line 1170, `| A commit as an event | Yes | trigger: {kind: git-hook} plus gitHookTrigger: true in bots/config.json |`. Correct: `enqueueCommit` returns nothing unless `config.value.gitHookTrigger` is true (`runtime/lib/request-queue.ts:247`). No change needed.
- Line 1171, `| A chat-started run | Yes | bots chat, @<bot-id>, a linked chat, the terminal transport |`. Correct. No change needed.
- Line 1172, `| A question inside a run | Yes | The bot prints [NEEDS-DECISION] , the run parks at exit 5 and bots answer resumes it |`. Correct: `awaitingDecision: 5` at `runtime/lib/runner.ts:145`. No change needed.
- Line 1173, `| A gate before a run | Yes | precheck: a non-zero exit or [SILENT] output skips the run |`. Correct: `PRECHECK_SILENT_MARKER = '[SILENT]'` at `runtime/lib/runner.ts:194`. No change needed.
- Line 1174, `| Facts shared between bots | Yes | bots remember. A bot's [REMEMBER] <type> <fact> line is only a proposal you confirm |`. Correct: `REMEMBER_MARKER = '[REMEMBER] '` at `runtime/lib/dispatch.ts:53`. No change needed.
- Line 1175, `| Skills in the prompt, and a skill drafted from a run | Yes | skills: and bots skill propose |`. Correct. No change needed.
- Line 1176, `| A bot that starts, queues, schedules or answers another bot | No | Refused with bots: child-write-refused and exit 2 |`. Correct, and `intake` joins the same set. No change needed beyond the verb list above.

#### 8.1 What you can build with To add

- The four rows that flip from `No` to `Yes`, each with the literal that earns it. These are edits to rows already in the table, not new rows:
  - Line 1177 becomes `| The runtime passing one bot's output to another | Yes | The drain queues the next step when the previous step completes. The artifact is still a file |` (`runtime/lib/request-drain.ts:297-330`).
  - Line 1178 becomes `| One file that defines a multi-bot workflow with branches or joins | Yes | bots/<workflow-id>.workflow.yaml with what, start and steps, then bots workflow check |` (`runtime/lib/workflow.ts:28-37`, `.skilled/bin/bots.cjs:164-166`).
  - Line 1180 becomes `| An HTTP trigger of its own | Yes | trigger: {kind: event, source: clickup, events: [...]} and bots intake listen clickup |` (`runtime/lib/definition.ts:38`, `runtime/lib/event-intake.ts:43-52`).
  - Line 1179 stays `No`, because auto-review and extra vigilant are still not implemented (`NOT_IMPLEMENTED_RUNGS` at `runtime/lib/approval-ladder.ts:34`). Its `How you use it` cell changes to `bots answer <item-id> yes --scope always --expires <hours>` writes a standing grant, while auto-review and extra vigilant are not implemented (`runtime/lib/answer.ts:76`, `.skilled/bin/bots.cjs:849`).
- The one genuinely new row, which has no row today:
  - `| A status poll beside the webhook | Yes | bots intake listen clickup --team <id>, with the clickup-api token in the vault |` (`runtime/lib/event-intake.ts:426`, `.skilled/bin/bots.cjs:2350-2357`).
- The new counts. After the three flips and the one new row, the table holds fourteen `Yes` rows and one `No` row. The one `No` row is `A bot that starts, queues, schedules or answers another bot`. The sentence about "a way around it that costs a line of shell" needs to go, because the workflow file is a new file rather than a line of shell.
- The seventeen keys, in the order `FRONTMATTER_KEYS` holds them: `id`, `trigger`, `routine`, `runtime`, `budget`, `enabled`, `memory`, `cursor`, `delivery`, `isolation`, `sandbox`, `secrets`, `apps`, `skills`, `precheck`, `spec_folder`, `version` (`runtime/lib/definition.ts:130-149`). `cursor` is the key the guide leaves out, and it is the one that moves a bot's place in a document forward after a completed run (`runtime/lib/runner.ts:1775-1785`).
- The full refusal list, split by the line each prints:
  - Bare `bots: child-write-refused`, exit 2: `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain`, `schedule`, `intake` (`.skilled/bin/bots.cjs:283`, `:3160-3162`). `intake` is caught by its own bar first, so it prints the detail form.
  - Detail form, exit 2: `bots: child-write-refused: setup runs no write inside a bot run` (`:1830`), `bots: child-write-refused: intake runs no write inside a bot run` (`:1883`), `bots: child-write-refused: grants is refused inside a bot run` (`:1899`), `bots: child-write-refused: workflow runs no write inside a bot run` (`:1916`), `bots: child-write-refused: channel runs no write inside a bot run` (`:2128`), `bots: child-write-refused: remember runs no write inside a bot run` (`:3142`), `bots: child-write-refused: chat runs no write inside a bot run` (`:3149`), `bots: child-write-refused: status runs no write inside a bot run` (`:3155`), `bots: child-write-refused: secret runs no write inside a bot run` (`:3167`).
  - The read forms that stay open: `bots status`, `bots status --json`, `bots status --all`, `bots inbox`, `bots remember --list`, `bots chat --transcript`, `bots chat --list`, `bots secret list`, `bots channel list`, `bots workflow check` (`.skilled/bin/bots.cjs:3132`, `:3141`, `:3148`, `:3154`, `:3166`).
- The `fatigueThreshold` key. `bots/config.json` takes a positive integer, default 10 (`runtime/lib/repo-config.ts:105`, `:230-232`). The item's question reads `This bot failed <threshold> runs in a row. Enable it again?` (`runtime/lib/routine-state.ts:427`).

---

## Recipe 1: A nightly job that ends itself

#### Recipe 1 Wrong today

- Line 1258, the `bots routines` sample row `digest\tdaily 02:00\tact\tthe report is filed\t-\tenabled\tstreak 0`. Wrong. The row has eight fields and the second is `what`: `const fields = [row.botId, row.what, row.starts[0].summary ?? '-', row.does, row.until ?? '-', ..., row.switch, \`streak ${row.failureStreak}\`];` at `.skilled/bin/bots.cjs:2899`. The row for this bot reads `digest\tthe nightly report\tdaily 02:00\tact\tthe report is filed\t-\tenabled\tstreak 0`.
- Line 1261, `The bots routines row reads left to right as the bot id, its first start, does, until, the instant the outcome was recorded, the switch and the failure streak.` Wrong order and one field short. The order is the bot id, `what`, the first start, `does`, `until`, the instant, the switch and the streak (`.skilled/bin/bots.cjs:2899`).
- Line 1281, `Stops when: until_check exits 0.` Incomplete. A `[SILENT]` output counts as met too: `const met = checked === null || checked.cause === 'precheck-silent';` at `runtime/lib/runner.ts:1864`.
- Line 1281, `A check that exits non-zero, times out or cannot start writes nothing, so a missing report never switches the bot off.` Correct: only `met` writes the outcome and the switch (`runtime/lib/runner.ts:1866-1868`). No change needed.
- Line 1283, `Ten failed runs in a row switch the bot off and raise one item that asks This bot failed 10 runs in a row. Enable it again?` Incomplete. Ten is the default of `fatigueThreshold` (`runtime/lib/repo-config.ts:105`), and the question can read `This bot failed <n> runs in a row, most often <reason>. Enable it again?` (`runtime/lib/routine-state.ts:428`).
- Line 1283, `A refused run is not a failure, so it never adds to the ten, and a completed run clears the streak.` Correct: the streak is read only for a failed run (`runtime/lib/runner.ts:1872-1877`). No change needed.
- Line 1283, `Run bots enable digest and the bot is enabled again. The enable also answers the item.` Correct: the enable answers `state.fatigueItemId` (`.skilled/bin/bots.cjs:3335-3345`). No change needed.
- Line 1190, `the failure stop that switches the bot off after ten failed runs`. Same threshold point as line 1283.
- Line 1261, `After each completed run the runtime runs until_check in your checkout`. Incomplete. The check runs in the checkout, or in the identity's state folder when the checkout is gone: `const cwd = existsSync(context.checkoutRoot) ? context.checkoutRoot : identityStatePaths(context.stateRoot, context.identity).base;` at `runtime/lib/runner.ts:1861`.
- Lines 1234-1248, the install block. Correct against the code: `bots: installed <label> at <path>` (`.skilled/bin/bots.cjs:2598`), `bots: held disabled (<hold>); nothing fires until: bots enable <id>` (`:2600`), `bots: next fire: <nextFire>` (`:2604`), `bots: check: <status>` (`:2605`). No change needed.
- Line 1254, `bots: digest no longer disabled`. Correct: `bots: ${parsed.id} ${set ? kind : \`no longer ${kind}\`}` at `.skilled/bin/bots.cjs:3365`. No change needed.
- Line 1274, `bots: digest refused before dispatch (routine-completed)`. Correct: `bots: ${id} refused before dispatch (${outcome.cause})${detail}` at `.skilled/bin/bots.cjs:3088`, with `routine-completed` at `runtime/lib/runner.ts:158`. No change needed.
- Line 1277, `bots: removed <label>` and line 1278, `bots: run folders and run records were left in place`. Correct: `.skilled/bin/bots.cjs:2579` and `:2582`. No change needed.
- Line 1217, `bots routines`. Correct verb name (`.skilled/bin/bots.cjs:157-160`). No change needed.

#### Recipe 1 To add

- The `fatigueThreshold` key with its default, so the reader can change the ten: `"fatigueThreshold": 10` in `bots/config.json` (`runtime/lib/repo-config.ts:105`, `:230-232`).
- The `most often <reason>` variant of the failure question (`runtime/lib/routine-state.ts:428`).
- The `[SILENT]` case for `until_check`, which records the outcome the same way exit 0 does (`runtime/lib/runner.ts:1864`).
- The `what` column in the `bots routines` row, and the eight-field order (`.skilled/bin/bots.cjs:2899`).

---

## Recipe 2: A queue worker fed by a script or CI

#### Recipe 2 Wrong today

- Line 1324, `Nothing in bots status counts quarantined requests, so that line is the only report you get.` Wrong. `bots status` prints one line per quarantine reason: `quarantined\t<identity>\t<reason>\t<count>\t<requestIds>` at `runtime/lib/status.ts:916`, built from `quarantineByReason` at `runtime/lib/status.ts:572`.
- Line 1324, `A run record keeps the request id and no event id, so keep the event id in your own log beside the request id the enqueue printed.` Wrong on the first clause. The run record keeps the event key: `eventKey: request.idempotencyKey` at `runtime/lib/request-drain.ts:406`, declared as `eventKey` at `runtime/lib/run-record.ts:102` with the comment `The idempotency key of the queued request that started the run.` The key for an event is `<source>:<event-id>` (`runtime/lib/request-record.ts:123-127`). The advice to keep the event id still holds for the printed line, because no verb prints `eventKey`: `formatRunLine` prints seven fields and none is the key (`runtime/lib/run-history.ts:102-108`).
- Line 1324, `A request that arrives while the bot is held by an open question is quarantined rather than replayed, and the drain line reads <request-id> quarantined: held-needs-you.` Correct: `HELD_REASON = 'held-needs-you'` at `runtime/lib/request-drain.ts:117`, routed at `:180`, printed by `formatDrainLine` at `:206-208`. No change needed.
- Line 1322, `The first run approves the definition, because a queued run uses only an approved definition.` Correct: a manual run writes the approval with `by: 'manual-run'` (`runtime/lib/runner.ts:1191-1194`), and a non-manual request is checked first (`runtime/lib/runner.ts:1181-1184`). No change needed.
- Line 1322, `The second enqueue is the same event id, so it queues nothing and prints duplicate with the id of the request already waiting.` Correct: `bots: duplicate <request-id>` at `.skilled/bin/bots.cjs:752-755`. No change needed.
- Line 1326, `bots drain exits 1 when requests remain for the next pass, and prints bots: <n> request(s) remain in the watched folder for the next pass.` Correct: `.skilled/bin/bots.cjs:821-824`, exit `EXIT_CODES.runFailure` which is 1 (`runtime/lib/runner.ts:141`). No change needed.
- Line 1328, `The post-commit hook runs the same enqueue on every commit once bash .skilled/scripts/install-git-hooks.sh installs it from the repository root.` Correct: the hook runs `env -u AI_SESSION_CHILD node "$SOURCE_ROOT/bin/bots.cjs" enqueue --git-commit "$__pc_bots_sha" --repo "$REPO_ROOT"` and swallows every failure (`.skilled/scripts/git-hooks/post-commit:153`). Incomplete in one way: the hook prints nothing, so the `bots: triage enqueued <request-id>` line in the block at line 1339 comes from the hand-typed command and never from the hook.
- Line 1316, `bots: enqueued <request-id>` and line 1317, `bots: duplicate <request-id>`. Correct: `.skilled/bin/bots.cjs:754`. No change needed.
- Line 1339, `bots: triage enqueued <request-id>`. Correct for `bots enqueue --git-commit`, which prefixes the bot id: `printEnqueued(\`${botId} \`, one)` at `.skilled/bin/bots.cjs:768`. No change needed.
- Line 1319, `<request-id> ran`. Correct: `formatDrainLine` prints `${line.requestId} ${line.outcome}` (`runtime/lib/request-drain.ts:207`). No change needed.
- Line 1344, `Stops when: the queue is empty. A queue bot has no end condition of its own, so it runs once per request and waits.` Correct. No change needed.

#### Recipe 2 To add

- The `bots status` quarantine line, with its five tab-separated fields (`runtime/lib/status.ts:916`).
- The `eventKey` field of the run record, and the fact that no verb prints it (`runtime/lib/run-record.ts:102`, `runtime/lib/run-history.ts:102-108`).
- The intake as a third producer beside the script and CI, which is the same queue: `bots intake listen clickup` enqueues one request per matching bot (`runtime/lib/event-intake.ts:266-281`).
- The `--source chain` refusal, so a reader does not try to pose as a chain step: `bots: enqueue --source chain is written only by the drain`, exit 2 (`.skilled/bin/bots.cjs:386`).

---

## Recipe 3: An approval loop

#### Recipe 3 Wrong today

- Line 1395, `--scope once grants the one action, and --scope always is refused bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny.` Wrong. `--scope always` is accepted and writes a standing grant (`ANSWER_SCOPES` at `.skilled/bin/bots.cjs:277`, `STANDING_SCOPE = 'always'` at `runtime/lib/answer.ts:76`). It needs `--expires <hours>`, a whole number from 1 to 24, or it refuses `grant-expiry-required` (`runtime/lib/answer.ts:344-347`, `GRANT_MAX_HOURS = 24` at `runtime/lib/state-root.ts:361`). The refusal the guide quotes does not exist in the code. The one that does is `bots: grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always`, exit 2, for `--scope conversation` (`.skilled/bin/bots.cjs:340`).
- Line 1395, `A run that parks again raises a second item, so one loop can ask several times.` Correct. No change needed.
- Line 1391, `The inbox row names the item, the bot, the kind of action it approves, the rung that made the bot ask and the scope granted.` Correct: `open\t<item-id>\t<bot>\t<kind>\t<rung>\t<scope>\tcreated <time>\texpires <time>` at `.skilled/bin/bots.cjs:3284`. No change needed.
- Line 1381, the inbox row `open\t<item-id>\treviewer\tother\tbot\t-\tcreated <time>\texpires <time>`. Correct. No change needed.
- Line 1386, `bots: item <item-id> answered; resume request <request-id> enqueued`. Correct: `.skilled/bin/bots.cjs:859`. No change needed.
- Line 1377, `bots: reviewer run <run-id> is waiting on a decision: item <item-id>. See bots inbox.` Correct: `.skilled/bin/bots.cjs:3085`. No change needed.
- Line 1393, `A different answer sent later from a chat gets the reply Item <item-id> was already answered at <time> from another surface. Your answer was not recorded.` Correct: `M18` at `runtime/lib/channel.ts:871`. No change needed.
- Line 1369, `bots answer <item-id> yes --scope once`. Correct. No change needed.

#### Recipe 3 To add

- `--scope always` with `--expires <hours>`. The flag pair records the answer once and writes a standing grant for the item's bot and action kind (`runtime/lib/answer.ts:26-32`). The hours are a whole number from 1 to 24 (`runtime/lib/answer.ts:344-347`, `runtime/lib/state-root.ts:361`).
- The printed grant line: `bots: grant <grant-id> lets <bot-id> <kind> without asking until <expiresAt>` (`.skilled/bin/bots.cjs:849`).
- `bots grants list`, which prints one row per live grant: `<grant-id>\t<bot-id>\t<kind>\tuntil <expiresAt>\tby <grantedBy>` (`.skilled/bin/bots.cjs:906`), or `bots: no live grants` plus a teaching line (`:901-902`).
- `bots grants revoke <grant-id>`, which prints `bots: grant <grant-id> revoked; its bot asks again` (`.skilled/bin/bots.cjs:879`).
- The `--scope conversation` refusal, exit 2 (`.skilled/bin/bots.cjs:340`), and `--scope takes once, deny or always` for any other value (`:341`).
- `--expires` beside any scope but `always` refuses `--expires needs --scope always` (`.skilled/bin/bots.cjs:344`).
- `bots grants list` is refused inside a bot run, list form included (`.skilled/bin/bots.cjs:1897-1900`).

---

## Recipe 4: A conversation that learns

#### Recipe 4 Wrong today

- Line 1399, `Uses: memory: true, bots chat, the [REMEMBER] marker, the proposal item and bots remember.` Misleading. `memory` defaults to true (`runtime/lib/definition.ts:419`), so the key changes nothing here. It gates whether the memory files reach a freshly composed prompt (`runtime/lib/runner.ts:1415-1423`), and it does not gate the `[REMEMBER]` proposal, which is read from any completed run's answer (`runtime/lib/runner.ts:1787`).
- Line 1457, `The kind and rung columns are read from the fact's own words, so yours may read other and bot.` Incomplete. The kind is classified from the question `Remember this fact for <bot-id>: <fact>`, not from the fact alone: `const question = \`Remember this fact for ${input.botId}: ${fact}\`;` then `classifyAction(question)` at `runtime/lib/runner.ts:1801-1802`.
- Line 1457, `The runtime reads the first one in the reply, raises one item per message and writes no fact until you answer confirm.` Correct: `parseRememberMarker` reads the first line (`runtime/lib/dispatch.ts:690-702`), and the item is raised with `options: ['confirm', 'reject']` (`runtime/lib/runner.ts:1813`). Incomplete in one way: only a completed run may propose a fact, so a parked or failed run raises no item (`runtime/lib/runner.ts:1786-1787`).
- Line 1457, `a line with no type word raises no item`. Correct: an unknown or missing type records `remember-type-invalid` and raises nothing (`runtime/lib/runner.ts:1789-1792`). No change needed.
- Line 1457, `the file's bounds of 60 entries and 3,600 bytes`. Correct: `MEMORY_LIMITS = Object.freeze({ entries: 60, bytes: 3600, text: 400 })` at `runtime/lib/memory.ts:25`. No change needed.
- Line 1438, `bots: entry 1 in <path> (1 of 60 entries, <n> of 3600 bytes)`. Correct: `.skilled/bin/bots.cjs:1355`. No change needed.
- Line 1442, `bots: <path> (1 of 60 entries, <n> of 3600 bytes)` and line 1443, the row `\t<code>\tgeneral\t<time>\t<user>\tbots remember\t<fact>`. Correct: `.skilled/bin/bots.cjs:1296` and `:1298`. No change needed.
- Line 1447, the inbox row `open\t<item-id>\tmemory-proposals\tpost\tkind\t-\tcreated <time>\texpires <time>`. Correct: `MEMORY_PROPOSALS_BOT_ID = 'memory-proposals'` at `runtime/lib/label.ts:54`, used at `runtime/lib/runner.ts:1810`. No change needed.
- Line 1454, `bots: item <item-id> answered; memory-proposal review recorded`. Correct: `.skilled/bin/bots.cjs:852` with `kind: 'memory-proposal'` at `runtime/lib/answer.ts:180`. No change needed.
- Line 1459, `--type takes user, general, feedback or reference, and --forget <entry-id> removes one. Leave --bot off to write the shared file every bot reads.` Correct: `MEMORY_TYPES` at `.skilled/bin/bots.cjs:271`, `--forget takes an entry id` at `:369`. No change needed.
- Line 1429, `· writer · working…` and line 1431, `writer › <reply>`. Correct: `.skilled/bin/bots.cjs:1193` and `:1214`. No change needed.
- Line 1461, `Stops when: you stop chatting. Each message is one run, so the loop lasts as long as you keep sending.` Correct. No change needed.

#### Recipe 4 To add

- The fact that `memory: true` is the default, and what it actually gates: the shared file and the bot's own file reach a freshly composed prompt, and a resumed run re-sends its parked prompt as it was (`runtime/lib/runner.ts:1415-1423`).
- The fact that only a completed run may propose a fact (`runtime/lib/runner.ts:1786-1787`).
- The `remember-type-invalid` cause, which is what a line with no type word records (`runtime/lib/runner.ts:1789-1792`).
- The `memory-entry-too-long` refusal for a fact over 400 characters (`runtime/lib/memory.ts:25`, `.skilled/bin/bots.cjs:1244`).

---

## Recipe 5: Two bots in a row, chained by your script

#### Recipe 5 Wrong today

- Line 1529, `Stops when: your script ends. Nothing in the runtime holds the two bots together, so the chain runs exactly as often as you run the script.` True for this script chain and wrong for the section, which now has a declared chain the runtime does hold together (`runtime/lib/request-drain.ts:297-330`). This is `011-declared-chain` item 6. The sentence needs a pointer to the declared chain, and the recipe keeps its own claim.
- Line 1519, `A command run inside a bot run has SKILLED_BOT_RUN_ID set, and every verb that would queue or start work is refused`. Incomplete. `AI_SESSION_CHILD=1` marks a child too (`.skilled/bin/bots.cjs:323-327`), and `intake` is in the refused set (`:283`).
- Line 1517 and line 1529 repeat the same sentence word for word: `In a script, write node .skilled/bin/bots.cjs in place of bots, because a shell alias does not reach a script.` One of the two goes.
- Line 1505, `The first command exits 4 because the file is not there yet. It still approves the definition, which is all the queued run needs.` Correct: the manual approval is written before the precheck runs (`runtime/lib/runner.ts:1191-1194`, `:1348`), and a refusal exits 4 (`runtime/lib/runner.ts:144`). No change needed.
- Line 1502, `bots: writer refused before dispatch (precheck-failed): exit 1`. Correct: `.skilled/bin/bots.cjs:3088` with the detail `exit ${code}` at `runtime/lib/runner.ts:658`. No change needed.
- Line 1515, `A precheck that prints [SILENT] skips the run the same way and records precheck-silent.` Correct: `runtime/lib/runner.ts:659-660`. No change needed.
- Line 1526, `bots: child-write-refused`. Correct for `enqueue` (`.skilled/bin/bots.cjs:3160-3162`). No change needed.
- Line 1496, `bots run collect && bots enqueue writer --source pipeline --key "$(date +%F)" && bots drain`. Correct. No change needed.
- Line 1510, `bots: enqueued <request-id>`. Correct. No change needed.
- Line 1465, `Uses: Two bots, a file hand-off, a precheck gate and one line of shell.` Correct for this recipe. No change needed.

#### Recipe 5 To add

- A closing pointer to the declared chain, which is the runtime-held version of this recipe: `bots/<workflow-id>.workflow.yaml`, `bots workflow approve <workflow-id>`, then a queued run of the first step's bot (`runtime/lib/chain.ts:34-37`, `runtime/lib/request-drain.ts:297-330`).
- The `--source chain` refusal, so a reader does not try to write a chain step by hand: `bots: enqueue --source chain is written only by the drain`, exit 2 (`.skilled/bin/bots.cjs:386`).
- The `AI_SESSION_CHILD=1` marker beside `SKILLED_BOT_RUN_ID` (`.skilled/bin/bots.cjs:323-327`).

---

## Recipe 6: A review that starts when a task changes status (new)

#### Recipe 6 To add

- The heading is fixed by D8: `### Recipe 6: A review that starts when a task changes status`.
- The bot comes from the shipped recipe `clickup-code-review` (`assets/recipes/clickup-code-review/recipe.json:2`), copied by `/bots:create <bot-id> --recipe clickup-code-review` (`.skilled/commands/bots/create.md:19`). The recipe's two parameters are `bot_id` (required) and `review_status` (optional, default `code review`) (`assets/recipes/clickup-code-review/recipe.json:5-22`).
- The BOT.md the recipe writes, with `review_status` filled:

  ```markdown
  ---
  id: <bot-id>
  trigger: {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}
  runtime: {kind: cli-codex}
  budget: {maxIterations: 6, timeoutSeconds: 900}
  isolation: shared
  delivery: local-only
  version: 1.0.0.0
  ---
  ```

  The trigger line is `assets/recipes/clickup-code-review/BOT.md:4`, the budget line `:6`, the body `:11`.
- The operator commands the recipe prints and never runs (`assets/recipes/clickup-code-review/recipe.json:24-29`):
  - `bots secret set clickup-webhook`
  - `bots enable <bot-id>`
  - `bots schedule install intake:clickup`
  - `bots schedule install drain`
- `bots secret set clickup-webhook` reads the value from a prompt with echo off or one piped line and prints `bots: secret clickup-webhook stored (file)` or `(keychain)` (`.skilled/bin/bots.cjs:2442`). The default secret name is `<provider>-webhook` (`runtime/lib/event-intake.ts:55-57`).
- `bots enable <bot-id>` approves the definition with `by: 'enable'` (`runtime/lib/installer.ts:1546`), lifts the disable and prints `bots: <bot-id> no longer disabled` (`.skilled/bin/bots.cjs:3365`). An event bot has no cron start, so the enable also prints `bots: warning: no installed schedule found for <bot-id>; only the run-layer switch applies. If a schedule should exist, check bots/config.json stateRoot and XDG_STATE_HOME` (`.skilled/bin/bots.cjs:3387`).
- `bots schedule install intake:clickup` installs the kept-alive listener job. The label is `com.skilled.bots.<owner>_<name>.intake-clickup` (`runtime/lib/label.ts:201`, `LABEL_PREFIX = 'com.skilled.bots.'` at `:30`, `INTAKE_PART_PREFIX = 'intake-'` at `:45`). The job runs `bots intake listen clickup --port <n> --repo <checkout> --skilled-tree <tree>` (`runtime/lib/plist-render.ts:232-247`). A first install is held disabled and prints `bots: held disabled (first-install); nothing fires until: bots enable intake:clickup` (`.skilled/bin/bots.cjs:2600`).
- The port. `--port` takes a whole number from 1024 to 65535 (`.skilled/bin/bots.cjs:576`). Without it the job keeps the port its last install recorded, else 47800 (`runtime/lib/installer.ts:1184-1188`, `DEFAULT_INTAKE_PORT = 47800` at `runtime/lib/event-intake.ts:46`). A port another installed intake holds is refused `intake-port-taken: port <n> is held by <holder>; pick another with --port; nothing changed` (`runtime/lib/installer.ts:1193`). The Signal daemon's 8080 and the WhatsApp listener's 8787 are reserved (`runtime/lib/installer.ts:126-129`, `SIGNAL_DAEMON_ADDRESS = '127.0.0.1:8080'` at `runtime/lib/plist-render.ts:46`, `WHATSAPP_LISTEN_PORT = 8787` at `runtime/lib/channel-whatsapp.ts:61`).
- `bots schedule install drain` installs the queue-drain job, which is what runs the request the intake queues (`.skilled/bin/bots.cjs:60-62`).
- The ClickUp signature. Header `x-signature`, no prefix, HMAC-SHA256 over the raw body bytes, lower-case hex (`runtime/lib/event-adapters.ts:90-91`, `runtime/lib/event-adapters.ts:180-187`). The secret is the vault value named by `--secret`, default `clickup-webhook` (`runtime/lib/event-intake.ts:55-57`, `:314`).
- The ClickUp body shape, from the recorded fixture (`runtime/tests/fixtures/event-intake/clickup-task-status.json`): `event`, `history_items[0].id`, `history_items[0].field`, `history_items[0].date`, `history_items[0].after.status`, `task_id`, `webhook_id`. The event id is `<webhook_id>:<history_items[0].id>` (`runtime/lib/event-adapters.ts:96-109`), and the idempotency key is `clickup:<webhook_id>:<history_items[0].id>` (`runtime/lib/request-record.ts:123-127`).
- The prompt the event renders is two lines, `event: <event>` and `task_id: <task_id>` (`promptFields: ['event', 'task_id']` at `runtime/lib/event-adapters.ts:95`, rendered by `renderEventFields` at `runtime/lib/request-record.ts:316-330`). The recorded test asserts `event: taskStatusUpdated\ntask_id: 1vj37mc` (`runtime/tests/event-intake.vitest.ts:208`).
- The filter. `field: {path: history_items.0.after.status, equals: "code review"}` takes only the status the recipe names (`runtime/lib/request-record.ts:388-391`). An event the filter does not take is answered 200 with `"bots":[]` and enqueues nothing (`runtime/lib/event-intake.ts:244-247`).
- The listener's printed lines, run for real against loopback:
  - `intake: listening on 127.0.0.1:<port> for clickup` (`runtime/lib/event-intake.ts:401`)
  - `bots: intake clickup listening on 127.0.0.1:<port>` (`.skilled/bin/bots.cjs:2341`)
  - `intake: clickup GET /healthz 200 healthz` (`runtime/lib/event-intake.ts:349`, `:353`)
  - `intake: clickup POST / 200 taskStatusUpdated enqueued=1 duplicate=0 paused=0 disabled=0` (`runtime/lib/event-intake.ts:349`, `:198`)
  - `intake: clickup POST / 401 intake-signature-invalid` (`runtime/lib/event-intake.ts:226`)
- The answers, run for real: `{"ok":true}` 200 on `GET /healthz`, `{"ok":true,"provider":"clickup","event":"taskStatusUpdated","bots":[{"botId":"<bot-id>","outcome":"enqueued","requestId":"rq-<32 hex>"}]}` 200 on a signed post, the same body with `"outcome":"duplicate"` on a resend, `{"ok":false,"reason":"intake-signature-invalid"}` 401 on a bad signature, `{"ok":false,"reason":"intake-method-not-allowed"}` 405 on `GET /`, `{"ok":false,"reason":"intake-not-found"}` 404 on any other path (`runtime/lib/event-intake.ts:225-252`, `:353-385`).
- The 2xx cases. A duplicate, a filtered event, an event no bot takes, and a paused or disabled bot all answer 200, so a provider never retries them (`runtime/lib/event-intake.ts:244-247`, `:262-272`). A bad signature and a stale timestamp answer 401 so it may (`runtime/lib/event-intake.ts:226`, `:237`).
- The body bound. 1 MiB, `INTAKE_BODY_LIMIT_BYTES = 1_048_576` (`runtime/lib/event-adapters.ts:38`). A larger body answers 413 `intake-body-too-large` (`runtime/lib/event-intake.ts:225`, `:374`).
- The loopback bind. `INTAKE_HOST = '127.0.0.1'` (`runtime/lib/event-intake.ts:43`), bound at `:417`. A port another process holds refuses `bots: intake-listen-failed: EADDRINUSE`, exit 4 (`runtime/lib/event-intake.ts:396`, run for real).
- The secret is resolved once, before the port is bound, so a listener that cannot read its secret never takes a request (`runtime/lib/event-intake.ts:313-318`). A missing secret refuses `bots: secret-unknown: clickup-webhook is not stored, run bots secret set clickup-webhook`, exit 4 (run for real). An empty one refuses `secret-empty` (`runtime/lib/event-intake.ts:318`).
- The intake is refused inside a bot run: `bots: child-write-refused: intake runs no write inside a bot run`, exit 2 (`.skilled/bin/bots.cjs:1883`, run for real).
- The `--port` and `--team` refusals, run for real: `bots: --port takes a port from 1 to 65535` exit 2 (`.skilled/bin/bots.cjs:615`), `bots: intake listen needs a provider: clickup, github, linear` exit 2 (`:611`), `bots: intake listen takes clickup, github, linear` exit 2 (`:612`), `bots: intake-poll-team-invalid: --team is taken only by intake listen clickup` exit 2 (`:620`), `bots: intake-poll-team-invalid: --team takes a ClickUp team id of 1 to 20 digits` exit 2 (`:621`).
- What GitHub and Linear do. The listener serves all three (`INTAKE_PROVIDERS = ['clickup', 'github', 'linear']` at `runtime/lib/event-adapters.ts:23`), and a bot's event start may name `clickup` alone (`EVENT_SOURCES = ['clickup']` at `runtime/lib/definition.ts:38`). So a GitHub or Linear listener starts and answers 200 with `"bots":[]` for every event, because no bot can declare that source. Run for real: `{"ok":true,"provider":"github","event":"pull_request","bots":[]}` 200, and `{"ok":true,"provider":"linear","event":"Issue","bots":[]}` 200. Their signature facts, for the record: GitHub uses `x-hub-signature-256` with the `sha256=` prefix and reads the event name from `x-github-event` and the id from `x-github-delivery` (`runtime/lib/event-adapters.ts:114-126`). Linear uses `linear-signature` with no prefix, signs `webhookTimestamp` in UNIX milliseconds with a 60 second tolerance, reads the event name from the body's `type` and the id from `linear-delivery` (`runtime/lib/event-adapters.ts:129-141`). A stale Linear timestamp answers 401 `intake-timestamp-stale` (run for real).

---

## Recipe 7: A chain the drain follows (new)

#### Recipe 7 To add

- The heading is fixed by D8: `### Recipe 7: A chain the drain follows`.
- The workflow file, `bots/pipeline.workflow.yaml`, with the three keys and the four step keys (`runtime/lib/workflow.ts:34`, `:37`):

  ```yaml
  what: collect the notes, then write the update
  steps:
    - id: collect
      bot: collect
    - id: write
      bot: writer
      precheck: test -f notes/collected.md
      needs: [collect]
  ```

- `bots workflow check` prints only the workflow lines and exits 0 when none fails, 1 when one fails and 2 when the checker cannot finish (`.skilled/bin/bots.cjs:164-166`, `:2957`). Run for real on the file above:

  ```text
  PASS: workflow: bots/pipeline.workflow.yaml parses as pipeline with 2 step(s)
  PASS: workflow-steps: bots/pipeline.workflow.yaml: every step names a parsed bot and the precheck it declares
  PASS: workflow-chain: bots/pipeline.workflow.yaml: the drain follows 2 step(s) from collect under the step cap of 8, once an operator approves the file's sha256
  ```

  The three lines are `scripts/bot-check.cjs:199`, `:202` and `:212`. With no workflow file the verb prints `INFO: workflow: no bots/<workflow-id>.workflow.yaml file to check` and exits 0 (`.skilled/bin/bots.cjs:2953`). With no `bots/` folder it prints `bots: definitions-missing: <path> is not a folder` and exits 2 (run for real).
- The seven hard ids, each run for real: `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle`, `workflow.event-source-unknown` (`scripts/bot-check.cjs:75-81`). Two examples with their exact text:
  - `FAIL: workflow.step-bot-unknown: bots/bad.workflow.yaml: step one names bot ghost, which has no parsed bots/ghost/BOT.md` (`runtime/lib/workflow.ts:321-325`).
  - `FAIL: workflow.needs-cycle: bots/bad.workflow.yaml: needs-cycle (one -> two -> one)` (`runtime/lib/workflow.ts:248`).
- The two advisories, `WARN` by default and `FAIL` under `--strict`: `workflow.quarantined-events` and `workflow.seen-folder-large` (`scripts/bot-check.cjs:90`). The first names the quarantined event requests and their folder (`scripts/bot-check.cjs:226`). The second fires over 5000 seen markers (`SEEN_FOLDER_ADVISORY_LIMIT = 5000` at `runtime/lib/workflow.ts:54`, `scripts/bot-check.cjs:229-230`).
- `bots workflow approve <workflow-id>` prints `bots: approved workflow <workflow-id> sha256:<64 hex>` and exits 0 (`.skilled/bin/bots.cjs:2987`, run for real). It writes the digest under the state root at `<state root>/<identity>/approvals/workflows/<workflow-id>.json` (`runtime/lib/state-root.ts:335-337`). A missing file refuses `bots: workflow.file-invalid: ENOENT`, exit 4. An unsafe id refuses `bots: workflow-id-invalid: <id>`, exit 4 (both run for real). Inside a bot run it refuses `bots: child-write-refused: workflow runs no write inside a bot run`, exit 2 (`.skilled/bin/bots.cjs:1916`, run for real).
- The chain starts only from a queued run of the first step's bot. `followChain` is called from `drainQueue` alone (`runtime/lib/request-drain.ts:450`), and `workflowsStartedBy` matches the workflow whose first step names that bot (`runtime/lib/chain.ts:185-193`). A `bots run` and a scheduled fire start no chain. A chat message starts none. An intake event and a commit do.
- The step cap is 8, the first step included: `CHAIN_STEP_CAP = 8` (`runtime/lib/chain.ts:34`), applied at `runtime/lib/chain.ts:290`. The checker prints `INFO: workflow-chain: <path>: the drain follows 8 of its 9 steps from <id> and refuses the rest, because the step cap is 8` for a nine-step file (run for real, `scripts/bot-check.cjs:210`).
- The chain request's source is `chain` (`CHAIN_SOURCE = 'chain'` at `runtime/lib/chain.ts:37`), its key is `chain:<workflow-id>:<chain-run-id>:<step-id>` (`runtime/lib/chain.ts:142-144`), and its origin is `workflow:<workflow-id>` (`runtime/lib/request-drain.ts:282`). The chain run's id is the run id of the first step's run (`runtime/lib/request-drain.ts:324`).
- `bots enqueue --source chain` is refused, exit 2: `bots: enqueue --source chain is written only by the drain` (`.skilled/bin/bots.cjs:386`, run for real).
- The hash drift. An edit after approval stops the chain at that point and prints nothing (`runtime/lib/chain.ts:280-282`, `runtime/lib/request-drain.ts:274-275`, `:450`). The operator runs `bots workflow approve <workflow-id>` again.
- A step that parks. The chain waits and the resumed run never moves it, because the resume request's kind is `resume` (`runtime/lib/request-drain.ts:319`, `:449-450`).
- The drain prints one line per request and nothing for a chain step it queues: `<request-id> ran` (`runtime/lib/request-drain.ts:206-208`), and `followChain`'s return value is discarded (`runtime/lib/request-drain.ts:450`).
- The progress file is `<state root>/<identity>/chains/<workflow-id>/<chain-run-id>.json`, written under a lock at `<progress file>.lock` (`runtime/lib/chain.ts:213-217`, `:347-348`).

---

## The tunnel subsection (new)

#### The tunnel subsection To add

- The heading sits under `## 8. LOOPS AND WORKFLOWS` (D7). The intake binds `127.0.0.1` only (`INTAKE_HOST` at `runtime/lib/event-intake.ts:43`), so a hosted provider cannot reach it without a public address. That is the gap the subsection closes.
- The precheck is the D7 precheck in `spec.md`, and it exits 1 when the intake health check does not answer:

  ```bash
  curl -fsS -o /dev/null "$BOTS_INTAKE_URL/healthz" || exit 1
  ```

  The path is `HEALTH_PATH = '/healthz'` (`runtime/lib/event-intake.ts:49`), and a live listener answers `{"ok":true}` 200 on `GET` (`runtime/lib/event-intake.ts:353`, run for real).
- The shipped tunnel job is `tunnel:whatsapp` (`TUNNEL_ID_PREFIX = 'tunnel:'` at `runtime/lib/installer.ts:113`, `runtime/lib/channel-setup.ts:553`). It is installed by `bots channel setup whatsapp --tunnel quick|named|own --hostname <host>` (`.skilled/bin/bots.cjs:127-128`).
- The three kinds are `quick`, `named` and `own` (`TunnelKind` at `runtime/lib/channel-setup.ts:59`). `--tunnel` takes those three and nothing else: `--tunnel takes quick, named or own` (`.skilled/bin/bots.cjs:492`). `--tunnel` and `--hostname` are WhatsApp only: `channel setup <channel> takes no --<flag>` (`.skilled/bin/bots.cjs:495`).
- `named` is the default (`runtime/lib/channel-setup.ts:463-465`). A named tunnel needs `--hostname`, and without it setup prints `bots: a named tunnel needs --hostname <host>: run cloudflared tunnel login, cloudflared tunnel create skilled-bots and cloudflared tunnel route dns skilled-bots <host>, add an ingress rule that sends <host> to http://127.0.0.1:8787 in ~/.cloudflared/config.yml, then run this again with --hostname <host>` and stops at `manual` (`runtime/lib/channel-setup.ts:580-583`, `TUNNEL_NAME = 'skilled-bots'` at `:62`).
- A quick tunnel prints `bots: warning: a quick tunnel gets a new hostname on every start, so the Meta callback URL breaks after a restart; a named tunnel keeps it` (`runtime/lib/channel-setup.ts:587-589`).
- An own tunnel installs no job and needs `--hostname`: `bots: an own tunnel needs --hostname <host>, the public host that forwards to http://127.0.0.1:8787; run this again with --hostname <host>` (`runtime/lib/channel-setup.ts:574-577`).
- The tunnel job's local target is `http://127.0.0.1:8787` (`WHATSAPP_LOCAL_URL` at `runtime/lib/plist-render.ts:49`, `WHATSAPP_LISTEN_PORT = 8787` at `runtime/lib/channel-whatsapp.ts:61`).
- `bots channel setup whatsapp --check` prints one line per step as `<step-id> <state>[: <detail>]` (`.skilled/bin/bots.cjs:2066-2068`). The tunnel step's id is `job:tunnel:whatsapp`, and with nothing installed the line reads `job:tunnel:whatsapp missing` (run for real, `runtime/lib/channel-setup.ts:553`, `:568`). The states are `done`, `missing`, `manual`, `skipped`, `failed` and `unavailable` (`STEP_STATES` at `runtime/lib/setup-steps.ts:31`).
- `bots channel setup whatsapp --remove` undoes what setup did and prints `bots: nothing to remove for whatsapp` when there is nothing (`runtime/lib/channel-setup.ts:1209`). `bots setup --remove` is the repository-wide form (`.skilled/bin/bots.cjs:132-137`).
- The tunnel is not the intake's own job. The intake job is `intake:<provider>` and the tunnel job is `tunnel:whatsapp`, and the two are separate installs (`runtime/lib/installer.ts:116`, `:114`). A reader who wants a hosted provider to reach the intake needs a tunnel in front of the intake's port, and the shipped tunnel job forwards to 8787, so the subsection must say which port the reader's own tunnel has to forward to.
