# User guide delta: sections 1, 2, 3 and 12

Audit of `.skilled/skills/system-skilled-bots/USER-GUIDE.md` lines 24 to 370 and 1736 to 1747 (`## 1. OVERVIEW`, `## 2. QUICK START`, `## 3. WRITE A BOT`, `## 12. RELATED DOCUMENTS`) against the merged code in this checkout. Notes only. The guide is not edited here.

Method: every guide sentence that names a literal was read against the file that prints it. Line numbers before a quote are the guide's. Line numbers after a literal are the code's, read from the file itself. Every `bash` block and every sample output in the range was run again in a `mktemp -d` world built from this folder's `scratch/world.sh`, with `scratch/host-fakes.cjs` loaded so no real scheduler, keychain or network is reached.

Reading the "Wrong today" parts: a bullet that ends `No change needed` records a claim that was checked and holds against the merged code. Every other bullet is a claim the code contradicts or leaves incomplete, and it is the one to change.

Sources read in full: `USER-GUIDE.md` lines 24 to 370 and 1736 to 1747, this packet's `spec.md` (Section map, Setup additions to the guides), `runtime/lib/definition.ts`, `routine.ts`, `cron-translator.ts`, `installer.ts`, `event-intake.ts`, `event-adapters.ts`, `dispatch.ts`, `runner.ts`, `state-root.ts`, `repo-config.ts`, `status.ts`, `delivery.ts`, `posture.ts`, `skills.ts`, `secrets.ts`, `identity.ts`, `routine-state.ts`, `first-run-setup.ts`, `setup-steps.ts`, `scripts/bot-check.cjs`, `scripts/recipe-instantiate.cjs`, `assets/bot-template.txt`, `assets/recipes/README.md` and all six `assets/recipes/*/recipe.json`, `.skilled/commands/bots/create.md` with `assets/bots-create-presentation.txt`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts` and `executor-audit.ts`.

Known Limitations lists read: `002-cli-clarity` item 6 (`USER-GUIDE.md:699`, `916`, `917` and `985`, all outside this range), `011-declared-chain` item 6 (no declared-chain recipe, section 8), `012-channel-messages` item 6 (`USER-GUIDE.md:1100`, section 7), `014-trigger-extensions` item 17 (`USER-GUIDE.md:223`, the stale `routine-starts-multiple-cron` detail, in this range), `016-guide-refresh` items 2 and 3 (the grant verbs and the steps not run, outside this range).

---

## 1. OVERVIEW

#### 1. OVERVIEW Wrong today

- Line 26, `A bot is a folder `bots/<id>/` holding one `BOT.md`.` Correct: `definitionPath` joins `bots`, the id and `BOT.md` at `definition.ts:441-443`. No change needed.
- Line 26, `Its frontmatter says when the bot starts and how it runs, its body holds the standing instructions every run carries, and an executor CLI on your machine does the work.` Correct: the frontmatter is parsed into a trigger, a runtime block and the rest at `definition.ts:320-437`, the body is `match[2].trim()` at `definition.ts:350`, and an empty body is refused `empty-body` at `definition.ts:351`. No change needed.
- Lines 28 to 43, the "I want to..." table. Incomplete. It stops at Recipe 5 and has no row for the two recipes D8 adds, `### Recipe 6: A review that starts when a task changes status` and `### Recipe 7: A chain the drain follows` (`spec.md`, D8). It also has no row for setting a repository up, which is now the first thing section 2 asks for.
- Lines 30 to 43, the table's `Go to` column. Every target section number still exists: `rg -c '^## [0-9]+\. '` over the guide prints `12` and the headings run 1 to 12. No change needed.

#### 1. OVERVIEW To add

- Two table rows for the new recipes, in the same shape as lines 37 to 41: `| review a task when its status changes | 8. LOOPS AND WORKFLOWS, Recipe 6 |` and `| follow a chain the drain starts | 8. LOOPS AND WORKFLOWS, Recipe 7 |`. The recipe headings are fixed by D8.
- One row for the setup path, because section 2 now leads with it: `| set a repository up for bots | 2. QUICK START |`. The verb is `bots setup [--check [--json]] [--remove]` (`.skilled/bin/bots.cjs:132`).
- The spec's section map names no change for User 1 beyond the recipes. The two rows above are the whole addition.

---

## 2. QUICK START

#### 2.1 Write it Wrong today

- Line 49, `By the end you have one bot that runs by hand and a status read that shows what it did.` Incomplete. `bots setup` now writes the first bot for you, so the by-hand path at lines 53 to 79 is the alternative and not the only route. The setup bot step writes `bots/<bot-id>/BOT.md` from a recipe (`first-run-setup.ts:608-700`) and its check reads `bot done: found <ids>` (`first-run-setup.ts:611-613`).
- Line 56, `mkdir -p bots/digest`. Correct and still needed for the by-hand path. No change needed.
- Lines 61 to 70, the sample `BOT.md`. Correct: it parses and the checker passes it with exit 0. Verified in the world. No change needed.
- Line 74, `it uses lowercase letters, digits and hyphens`. Incomplete. The id must also start with a letter or a digit: `BOT_ID_PATTERN = /^[a-z0-9][a-z0-9-]*$/` at `definition.ts:119`, refused `id-invalid` at `definition.ts:335`. A leading hyphen is refused.
- Line 74, `It must match the folder name`. Correct: `if (folder !== bot.id) fail('folder-id-mismatch', ...)` at `bot-check.cjs:297`.
- Line 76, `cli-codex is one of the executor kinds, and it can write.` Correct. `EXECUTOR_KINDS` holds nine kinds at `executor-config.ts:11-21`, and `cli-codex` is one of the three that honor `workspace-write` (`posture.ts:59-65`, and the refusal at `posture.ts:113-115` names `cli-codex, cli-cursor, cli-deepseek-harness`). No change needed.
- Line 79, `The body, everything after the second `---`, is the standing instruction every run carries. An empty body is refused.` Correct: `empty-body` at `definition.ts:351`. No change needed.

#### 2.1 Write it To add

- The setup path first, as the spec's Setup additions ask: `bots setup` leads the quick start. One sentence on what it does, copied from the verb's own help: `set this repository up for bots in one guided run: the runtime dependencies, the state root, bots/config.json, a first bot from a recipe and the drain job, then the screen and channel offers, each host change after a typed yes` (`.skilled/bin/bots.cjs:133-136`).
- The recipe menu it prints, so a reader knows a bot arrives without writing one: `bots: recipes:` then one `  <name> (default): <summary>` line per recipe, then `Recipe [nightly-report]: ` (`first-run-setup.ts:628-632`). The default is `nightly-report` (`first-run-setup.ts:74`).
- The by-hand path stays, marked as the alternative. The spec's Setup additions say `The existing steps stay as the by-hand path` for the install guide's section 3, and the same reading applies here.

#### 2.2 Check it Wrong today

- Lines 89 to 96, the sample output. Correct, all six lines, in that order, exit 0. Verified in the world against the sample `BOT.md` at lines 61 to 70. No change needed.
- Line 98, `Every line reads `PASS` and the command exits 0 when the file is ready.` Incomplete. The checker also prints `WARN:` and `INFO:` lines, and both leave the exit at 0: `lines.push(`WARN: ${id}: ...`)` at `bot-check.cjs:174` and `lines.push(`INFO: ${id}: ...`)` at `bot-check.cjs:167`. An `INFO: apps-unknown-server: <path> is not there, so no server name can be checked` line appears whenever a bot declares `apps` and the checkout has no `.utcp_config.json` (`bot-check.cjs:329`).
- Line 98, `The identity line names your own `owner/name` from `bots/config.json`, so yours reads differently from the one above.` Incomplete. The identity can come from four places, and the line names which: `PASS: identity: <identity> (from <source>)` at `bot-check.cjs:254`, where the source is `job` from `SKILLED_BOTS_IDENTITY` (`identity.ts:29`, `identity.ts:64`), `config` (`identity.ts:67`), `env` or `origin` (`identity.ts:76`).
- Line 98, `A `FAIL` line names the invariant that broke and the command exits 1.` Incomplete. Exit 1 is one of three. The checker exits 2 when the target is missing or the audit cannot finish: `FAIL: target-missing: <path> is not a folder` at `bot-check.cjs:179`, `FAIL: usage: node bot-check.cjs <checkout-root> [--strict]` at `bot-check.cjs:419` and `FAIL: checker-error: <message>` at `bot-check.cjs:427`, each returning 2. The exit contract is stated at `bot-check.cjs:22-25`.
- Line 83, `Run the definition checker over the repository. It only reads.` Correct: the module header says `It only reads.` at `bot-check.cjs:17`. No change needed.

#### 2.2 Check it To add

- The `--strict` flag, which the guide never names: `node bot-check.cjs <checkout-root> [--strict]` (`bot-check.cjs:20`). It turns the two advisory findings from `WARN` into `FAIL` and never changes a hard failure (`bot-check.cjs:24-25`, `bot-check.cjs:172-175`). The two advisory ids are `workflow.quarantined-events` and `workflow.seen-folder-large` (`bot-check.cjs:90`).
- The three exit codes as one line: `0` when every hard invariant passes, `1` on any failure, `2` when the target is missing or the audit cannot finish (`bot-check.cjs:22-25`).
- The `INFO` and `WARN` prefixes beside `PASS` and `FAIL`, since the guide's own sentence says every line reads `PASS`. The four prefixes are built at `bot-check.cjs:166-175`.
- The spec's section map names no change for User 2 beyond the setup lead. These three are the checker facts the section's own sentence needs to be true.

#### 2.3 Run it Wrong today

- Lines 108 to 111, the sample output. Correct: `[executor-audit] child stdout <n> bytes, not echoed` then `bots: digest run <run-id> completed`. Verified in the world. The audit line is written at `executor-audit.ts:1643` and the completed line at `.skilled/bin/bots.cjs:3081`. No change needed.
- Line 113, `Every run, drain and chat message prints it before its own line.` Correct: the runner always dispatches with `echoStdout: false` (`dispatch.ts:880`), so every dispatch prints the audit line. No change needed.
- Line 113, `A run that fails prints `bots: digest run <run-id> failed: <reason> (class <class>)` instead`. Correct in shape. The literal is `bots: ${id} run ${outcome.runId} failed: ${outcome.reason} (class ${outcome.class ?? 'none'})` at `.skilled/bin/bots.cjs:3083`, so a failure with no class prints `(class none)`. Verified in the world: `bots: digest run 20261202T165714Z-18bca066 failed: crash (class environment)`.
- Line 113, `a run that stops before it starts prints `bots: digest refused before dispatch (<cause>)``. Incomplete. The line carries the cause's detail after a colon when there is one: `bots: ${id} refused before dispatch (${outcome.cause})${detail}` at `.skilled/bin/bots.cjs:3088`, where `detail` is `: <detail>` (`bots.cjs:3087`). Verified: `bots: digest refused before dispatch (precheck-failed): exit 1`.
- Line 113, the run id. Correct: a UTC timestamp and a short suffix, as in `20261202T164455Z-c3e9a03b`. No change needed.

#### 2.3 Run it To add

- The third outcome the section never names: a run that parks a question prints `bots: <id> run <run-id> is waiting on a decision: item <item-id>. See bots inbox.` (`.skilled/bin/bots.cjs:3085`), and exits 5. The exit codes are `0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision` (`.skilled/bin/bots.cjs:176`).
- The refusal causes a reader meets first, each a fixed word: `precheck-failed`, `precheck-silent`, `secret-unknown`, `apps-unenforceable`, `cursor-unreadable`, `disabled`, `routine-fatigued`, `routine-completed` (`runner.ts:148-190`).
- The spec's section map names no change for User 2 beyond the setup lead. These two are what the section's own sentence needs to be complete.

#### 2.4 Read the result Wrong today

- Lines 123 to 126, the sample output. Wrong. The row is missing its last field. `bots status` appends `duration <n>m` after `branch` (`status.ts:908`), and the world prints `ok\tlocal/bots-guide\tdigest\t<path>\tlast <run-id> converged\tdelivery local-only:not-attempted\tbranch main\tduration 0m`. The sample needs `duration 0m` on the end.
- Line 128, `The second line is one bot, with its fields separated by tabs`. Incomplete. A `needs-you` row can follow the bot row, with its own shape: `needs-you\t<identity>\t<botId>\titem <item-id>\trun <run-id>\texpires <instant>\tsee bots inbox` (`status.ts:894-896`). Verified in the world after a failed run.
- Lines 130 to 136, the field list. Incomplete. The row can also carry `previous <path>` (`status.ts:899`), `flags <a,b>` when more than one state applies (`status.ts:902`), `held by <run-id>` (`status.ts:903`), `needs-reinstall (<labels>): <fix>` (`status.ts:904`), `worktree <path>` (`status.ts:907`) and `duration <n>m` (`status.ts:908`). The world printed `held by 20261202T165714Z-18bca066` and `duration 0m` on one row.
- Line 130, `ok is the row's state. A row shows the first state that applies to it, and ok is the last in that order, so ok means nothing else applied.` Correct: `BOT_ROW_STATES` runs `retired, missing, unreadable, needs-reinstall, held, completed, launchd-failed, run-folder-gone, unknown, never-run, ok` (`status.ts:70-82`) and the row takes the first match (`status.ts:362`). No change needed.
- Line 134, `converged is the reason a completed run records.` Correct: the world prints `last 20261202T164455Z-c3e9a03b converged`. No change needed.
- Line 135, `delivery local-only:not-attempted is the delivery channel and what happened to it.` Correct: `delivery <channel>:<state>` at `status.ts:901`, and `local-only` resolves to the single no-send entry (`delivery.ts:167-176`). No change needed.
- Line 128, `The first line says when the status index was built and where it lives.` Correct: `index built <builtAt> (<indexPath>)` at `status.ts:890`. No change needed.
- The section never names the empty read. `bots status` on a world with no bot prints `no bots and no open needs-you items` (`status.ts:892`) then `A bot appears here once it has run or its schedule is installed.` (`.skilled/bin/bots.cjs:2711`, the text at `bots.cjs:212-220`).

#### 2.4 Read the result To add

- The `duration <n>m` field, so the sample row matches what the verb prints (`status.ts:908`).
- The `needs-you` row shape, because a first run that fails raises one (`status.ts:894-896`). The world printed it after a `STUB:exit=3` run.
- The empty read's two lines: `no bots and no open needs-you items` (`status.ts:892`) and `A bot appears here once it has run or its schedule is installed.` (`.skilled/bin/bots.cjs:2711`).
- The spec's section map names no change for User 2 beyond the setup lead. These three are what the section's own sample needs to be true.

---

## 3. WRITE A BOT

#### 3. WRITE A BOT Wrong today

- Line 142, `A `BOT.md` carries one frontmatter key per decision.` Incomplete. The key set is fixed and closed at 17 names, and a name outside it is refused `unknown-key` with the bare name as the detail (`definition.ts:130-149`, `definition.ts:331-332`). The 17 are `id`, `trigger`, `routine`, `runtime`, `budget`, `enabled`, `memory`, `cursor`, `delivery`, `isolation`, `sandbox`, `secrets`, `apps`, `skills`, `precheck`, `spec_folder` and `version` (`definition.ts:130-149`). Sections 3.1 to 3.7 name 11 of them, and section 2.1 names `id` and `runtime`, so `enabled`, `cursor`, `spec_folder` and `version` are named nowhere in the guide.
- Line 142, `Every refusal below is quoted as the checker or the CLI prints it`. Correct for every refusal the section quotes. Each was run in the world and each line matched. No change needed.
- Line 142, `so run the checker after each change`. Correct: the checker imports the same predicates the runner does (`bot-check.cjs:8-17`). No change needed.

#### 3. WRITE A BOT To add

- The key count and the four names the guide never mentions, each with its rule and its refusal:
  - `enabled` defaults to `true` and takes `true` or `false`, refused `FAIL: definition.enabled-invalid: bots/digest/BOT.md: enabled-invalid (expected true or false)` (`definition.ts:370-372`). `false` holds an installed schedule with the reason `definition` (`installer.ts:1383`) and makes `bots enable` refuse `definition-disabled: <id>'s BOT.md says enabled: false` (`installer.ts:1555`). A hand-typed `bots run` still runs, verified in the world.
  - `cursor` defaults to `false` and takes `true` or `false`, refused `FAIL: definition.cursor-invalid: bots/digest/BOT.md: cursor-invalid (expected true or false)` (`definition.ts:376-378`). It is section 3.1's material and is covered there.
  - `spec_folder` takes a non-empty string, refused `FAIL: definition.spec_folder-invalid: bots/digest/BOT.md: spec_folder-invalid (expected a non-empty string)` (`definition.ts:386-390`, `definition.ts:284-288`). It reaches the child as `Bound spec folder: <path>. Treat it as the answer to the spec folder question.` (`dispatch.ts:513`), or `Bound spec folder: none. Write no spec documents.` when absent (`dispatch.ts:512`).
  - `version` takes `X.Y.Z.W`, refused `FAIL: definition.version-invalid: bots/digest/BOT.md: version-invalid (expected X.Y.Z.W)` (`definition.ts:367-369`). It describes the file and not the bot, so it is checked and dropped (`definition.ts:143-145`).
- The template is the one page that carries all 17 with their defaults: `assets/bot-template.txt` lines 1 to 53. Section 12 already links it.

#### 3.1 Choose when it starts Wrong today

- Line 146, `The four trigger kinds are:`. Wrong. There are five: `TRIGGER_KINDS = ['cron', 'queue', 'git-hook', 'manual', 'event']` at `definition.ts:32`. The table at lines 148 to 153 has no `event` row.
- Lines 148 to 153, the table. Incomplete. The `event` row is missing. Its `Starts when` is the intake enqueues a request for a matching provider event, and its `Needs` is `source` and `events`, with an optional `field` (`definition.ts:152-158`, `definition.ts:190-224`).
- Line 155, `holds its one `starts` entry`. Wrong. A routine takes one start, several cron starts, or one cron start beside one event start (`routine.ts:100-115`). Two cron starts alone pass: the world checked `0 2 * * *` and `0 14 * * *` together and every line read `PASS`, exit 0.
- Line 155, `names the `until` outcome in prose`. Incomplete. `until` is optional and may be absent (`routine.ts:120-135`). Only `what`, `starts` and `does` are required (`routine.ts:22`, `routine.ts:78-118`).
- Line 155, `may add an `until_check` command whose exit 0 switches the bot off once the outcome holds`. Correct: the check runs only after a completed run and exit 0 sets the `completed` switch (`runner.ts:1858-1872`), which refuses later runs `routine-completed` (`runner.ts:1231`). No change needed.
- Lines 182 to 192, the first sample output. Correct, all nine lines, in that order, exit 0. Verified in the world. No change needed.
- Line 194, `A cron start under 15 minutes is refused.` Correct but incomplete. The floor is read over the merged slots of several cron starts (`routine.ts:300-309`) and over a poll start too, the cron start beside an event start (`bot-check.cjs:358-371`).
- Lines 206 to 216, the second sample output. Correct, all nine lines, in that order, exit 1. Verified in the world. No change needed.
- Line 218, `The floor is 900 seconds, and it binds every cron trigger, with or without a routine block.` Correct: `ROUTINE_FLOOR_SECONDS = 900` at `routine.ts:45`. No change needed.
- Line 223, `Two cron starts: `FAIL: definition.routine-starts-multiple-cron: bots/digest/BOT.md: routine-starts-multiple-cron (routine.starts holds 2 entries; one start is supported)``. Wrong on both the trigger and the detail. Two cron starts alone now pass. The refusal fires only when several cron starts sit beside another start kind, and the detail is `routine.starts holds <n> entries; several cron starts take no other start beside them` (`routine.ts:108`). The world printed `FAIL: definition.routine-starts-multiple-cron: bots/digest/BOT.md: routine-starts-multiple-cron (routine.starts holds 3 entries; several cron starts take no other start beside them)` for two cron starts plus one event start. This is the line `014-trigger-extensions` item 17 hands to this packet.
- Lines 222, 224, 225 and 226, the other four refusals. Correct, each verified in the world with the exact text. No change needed.
- Line 220, `The other refusals this key gives:`. Incomplete. Four more exist and none is named: `routine-starts-empty` (`routine.ts:83`), `routine-starts-multiple` (`routine.ts:114`), `routine-starts-cron-not-first` (`routine.ts:112`), and the event start's own three (`definition.ts:192`, `definition.ts:201`, `definition.ts:205`, `definition.ts:210`, `definition.ts:213`).

#### 3.1 Choose when it starts To add

- The fifth kind, as a table row: `| `event` | the intake enqueues a request for a matching provider event | `source` and `events`, and optionally `field` |`. The kind list is `definition.ts:32` and the fields are `definition.ts:152-158`.
- The event start's exact frontmatter, copied from the template: `- {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}` (`assets/bot-template.txt:19`).
- The event start's field rules, each with its refusal:
  - `source` must be one of `EVENT_SOURCES = ['clickup']` (`definition.ts:38`). Any other name is refused `FAIL: definition.routine-event-source-unknown: bots/digest/BOT.md: routine-event-source-unknown (starts[0]: github is not one of clickup)` (`definition.ts:192`, wrapped at `routine.ts:91-93`). Verified in the world.
  - `events` holds 1 to 20 names (`EVENT_TYPES_MAX = 20` at `definition.ts:44`), each at most 128 characters and matching `^[A-Za-z][A-Za-z0-9_.:-]*$` (`definition.ts:126-127`). A bad list is refused `FAIL: definition.routine-field-invalid: bots/digest/BOT.md: routine-field-invalid (starts[0]: trigger-events-invalid)` (`definition.ts:201`, wrapped at `routine.ts:94`). Verified in the world with `events: []`.
  - `field` is optional and takes exactly `path` and `equals` (`definition.ts:205-216`). `path` is one to eight dotted segments of letters, digits, underscores or hyphens (`request-record.ts:338`). `equals` is a non-empty string of at most 256 characters (`EVENT_EQUALS_MAX_LENGTH = 256` at `definition.ts:128`). A bad `field` is refused `FAIL: definition.routine-field-invalid: bots/digest/BOT.md: routine-field-invalid (starts[0]: trigger-field-invalid)` (`definition.ts:205`, `definition.ts:210`, `definition.ts:213`, wrapped at `routine.ts:94`). An extra key is refused `FAIL: definition.routine-field-invalid: bots/digest/BOT.md: routine-field-invalid (starts[0]: unknown-key)` (`definition.ts:207-208`). All three verified in the world.
  - An event start renders no schedule, so the checker prints no `schedule` line and no `label` line for it. The world printed six lines and exit 0 for an event-only bot.
- The poll start, which is the one shape that mixes the two: one cron start beside one event start (`routine.ts:102-105`). The event stays the trigger (`routine.ts:176-178`) and the cron is when the intake polls the provider (`routine.ts:100-101`). The cron never runs the bot by itself. The checker prints the cron's own `schedule` line and its floor line, and the world printed `PASS: schedule: bots/digest/BOT.md: "*/15 * * * *" translates to 4 calendar dictionaries` and `PASS: routine-floor-15-minutes: bots/digest/BOT.md: "*/15 * * * *" fires at most every 15 minutes`.
- The poll start's two operator commands and their refusals:
  - `bots intake listen clickup --team <id>` (`bots.cjs:138`). Without a stored signing secret it refuses `bots: secret-unknown: clickup-webhook is not stored, run bots secret set clickup-webhook` (verified in the world). With one it prints `bots: intake clickup listening on 127.0.0.1:47800` (`bots.cjs:2341`) and `bots: intake clickup polls team <id> on each bot's poll start` (`bots.cjs:2356`). The default port is `47800` (`event-intake.ts:46`) and the health path is `/healthz` (`event-intake.ts:49`).
  - `bots schedule install intake:clickup` refuses without `--team` when a poll start exists: `bots: intake-poll-team-invalid: a bot holds a cron start beside its clickup event start, so the intake needs --team <id> to poll; nothing changed` (`installer.ts:1207`). Verified in the world.
- The two refusals a poll start meets that a plain cron bot does not: `bots: schedule-not-cron: <id> has a event start, so it has no schedule to preview` (`bots.cjs:2636`) and `bots: trigger-not-cron: <id> has a event trigger; nothing to schedule` (`bots.cjs`, the `trigger-not-cron` line). Both verified in the world. The guide should not promise `bots schedule preview` for a poll start.
- The several-cron-start shape, with its merged floor and its one job:
  - Two cron starts alone pass. The world checked `0 2 * * *` and `0 14 * * *` and every line read `PASS`, exit 0.
  - The checker names both expressions on one line: `PASS: schedule: bots/digest/BOT.md: "0 2 * * *" and "0 14 * * *" translates to 2 calendar dictionaries` (`bot-check.cjs:368`).
  - The floor line switches to the plural verb: `PASS: routine-floor-15-minutes: bots/digest/BOT.md: "0 2 * * *" and "0 14 * * *" fire at most every 15 minutes` (`bot-check.cjs:370`).
  - The merged floor refusal: `FAIL: routine-floor-15-minutes: bots/digest/BOT.md: the merged slots of "0 2 * * *" and "10 2 * * *" are under the 900-second floor` (`routine.ts:307`). Verified in the world.
  - The starts merge into one job. The install record carries `schedule.expressions` beside `schedule.expression`: the world read `{"expression":"0 2 * * *","expressions":["0 2 * * *","0 14 * * *"],"scheduleIndex":0}`.
  - `bots schedule preview` lists the merged slots: `bots: digest fires daily 02:00 and daily 14:00 (0 2 * * * and 0 14 * * *) in Europe/Amsterdam` then one `  <slot>` line per fire (`bots.cjs:2647-2648`). Verified in the world.
- The four refusals the section does not name, each verified in the world:
  - `FAIL: definition.routine-starts-empty: bots/digest/BOT.md: routine-starts-empty (routine.starts holds no entry)` (`routine.ts:83`).
  - `FAIL: definition.routine-starts-multiple: bots/digest/BOT.md: routine-starts-multiple (routine.starts holds 2 entries; a routine takes one start, cron starts only or one cron start beside one event start)` (`routine.ts:114`).
  - `FAIL: definition.routine-starts-cron-not-first: bots/digest/BOT.md: routine-starts-cron-not-first (routine.starts holds 2 entries; a routine takes one start, cron starts only or one cron start beside one event start)` (`routine.ts:112`).
  - `FAIL: definition.cursor-needs-cron: bots/digest/BOT.md: cursor-needs-cron (a cursor is handed only to a bot whose trigger is a cron start)` (`definition.ts:381`).
- The cursor, which is the one key a polling bot needs and the guide never names:
  - `cursor: true` hands a cron bot `SKILLED_BOT_CURSOR`, the value of the last `[CURSOR] <value>` line its last completed run printed (`runner.ts:238`, `runner.ts:1392-1397`). The template states it at `assets/bot-template.txt:30-32`.
  - Only the last tagged line counts, and a value must be 1 to 1024 characters with no control character (`state-root.ts:544-587`). A value that fails either rule stores nothing rather than an earlier one (`state-root.ts:577-587`).
  - Only a completed run stores it, so a failed or parked run leaves the next run where the last completed one stopped (`runner.ts:1774-1780`).
  - A cursor file that does not read refuses the fire rather than being replaced: `bots: digest refused before dispatch (cursor-unreadable): not json` (`runner.ts:1395`, `state-root.ts:612`). Verified in the world with a damaged file, exit 4.
  - The hand-off was verified in the world: with a stored cursor the child's environment carried `SKILLED_BOT_CURSOR` set to the stored value, and with no stored cursor the variable was absent.
  - `cursor: true` on any trigger other than cron is refused `cursor-needs-cron` (`definition.ts:380-382`).

#### 3.2 Choose where it works Wrong today

- Line 230, `isolation takes `worktree` or `shared`.` Correct: `ISOLATION_VALUES` is those two, and the refusal names them (`definition.ts:384`). No change needed.
- Line 232, `Omit the key and the run reads `defaultIsolation` from `bots/config.json`.` Correct: `resolveIsolation` reads the definition's field then the config's (`definition.ts:470-474`). No change needed.
- Line 235, the `isolation-undeclared` line. Correct, verified in the world. No change needed.
- Line 241, the `definition.isolation-invalid` line. Correct, verified in the world. No change needed.
- Line 244, `A tree a run keeps, after a failed setup or a parked question, stays until you reclaim it with the worktree reaper that [README.md](./README.md) describes.` Correct: `README.md` names `.skilled/bin/worktree-reaper.sh --numbered` and says no schedule runs it, and the script exists at `.skilled/bin/worktree-reaper.sh`. No change needed.

#### 3.2 Choose where it works To add

- Nothing. The spec's section map names no change for User 3 beyond the recipes, the event start, the cursor and several cron starts, and all four land in 3.1. The section's four claims hold against the merged code.

#### 3.3 Choose what it may touch Wrong today

- Line 248, `sandbox names the sandbox class the executor must honor: `read-only`, `workspace-write` or `danger-full-access`.` Correct: `SANDBOX_VALUES` at `posture.ts:39`. No change needed.
- Line 248, `Leave it out and the run uses `workspace-write`.` Correct: `resolveSandboxMode` returns `workspace-write` for an undeclared class, and the world printed `PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write` for a bot with no `sandbox` key. No change needed.
- Line 248, `A definition cannot grant itself full access, so `danger-full-access` in a `BOT.md` reads as `workspace-write` unless the bot was installed with `bots schedule install <id> --full-access`.` Correct: `posture.ts:107-108` and the flag's own help at `.skilled/bin/bots.cjs:67-68`. No change needed.
- Line 253, the `sandbox-invalid` line. Correct, verified in the world. No change needed.
- Line 259, the `posture-unhonorable` line. Correct, verified in the world with `cli-claude-code` and `workspace-write`. No change needed.
- Line 262, `apps names the connector servers the run may reach, by `manual_call_templates[].name` from the checkout's `.utcp_config.json`.` Correct: `resolveApps` reads that file and the checker names it at `bot-check.cjs:330`. No change needed.
- Line 265, `FAIL: apps-unknown-server: bots/digest/BOT.md: gitlab`. Correct when the checkout has a `.utcp_config.json`. Verified in the world with `{"manual_call_templates": [{"name": "github"}]}` and `apps: [gitlab]`, which printed exactly that line and exit 1. Incomplete in one way: with no `.utcp_config.json` the same check prints `INFO: apps-unknown-server: <path> is not there, so no server name can be checked` and the exit stays 0 (`bot-check.cjs:329`). Verified in the world.
- Line 271, the `apps-unenforceable` line. Correct, verified in the world. No change needed.
- Line 274, `A `shared` bot that declares no `apps` still reaches every server, so `apps` only narrows a run that has its own worktree.` Correct: the refusal fires only when `apps` is declared and the isolation is not `worktree` (`runner.ts:1362-1372`). No change needed.

#### 3.3 Choose what it may touch To add

- The `INFO` form of the `apps` check, because a reader who declares `apps` in a checkout with no `.utcp_config.json` sees it and the guide's only sample is the `FAIL`: `INFO: apps-unknown-server: <path> is not there, so no server name can be checked` (`bot-check.cjs:329`).
- The spec's section map names no change for User 3 beyond the four 3.1 items. This one line is what the section's own sample needs to be complete.

#### 3.4 Choose what it carries Wrong today

- Line 278, `memory defaults to `true`. `false` keeps the shared memory file and the bot's own out of its prompt.` Correct: `memory: raw.memory ?? true` at `definition.ts:417`. No change needed.
- Line 281, the `definition.memory-invalid` line. Correct, verified in the world. No change needed.
- Line 284, `One body over 16,384 bytes refuses the run `skill-too-large`, and a list whose bodies pass 20,480 bytes refuses it `skills-over-budget`, so in practice a bot carries one skill.` Correct: `SKILL_MAX_BYTES = 16_384` at `skills.ts:29` and `SKILLS_TOTAL_MAX_BYTES = 20_480` at `skills.ts:32`. No change needed.
- Line 287, the `definition.skills-duplicate` line. Correct, verified in the world. No change needed.
- Line 290, `A name with no `SKILL.md` is refused `FAIL: skills-unknown: digest: sk-doc`.` Correct in shape: `fail(SKILL_INVARIANTS[loaded.reason] ?? loaded.reason, `${bot.id}: ${loaded.detail}`)` at `bot-check.cjs:340`, and the world printed `FAIL: skills-unknown: digest: no-such-skill`. The example name `sk-doc` reads as a skill that exists, so it is a confusing example and not a wrong line.
- Line 290, `A body over the cap is refused `FAIL: skills-too-large: ...`, and the line names the byte count and the 16,384 cap.` Correct: the detail is `<name> is <bytes> bytes, over 16384` (`skills.ts:117`). No change needed.
- Line 292, `The child reads the value as `SKILLED_BOT_SECRET_<NAME>`, the name upper-cased with each hyphen turned into an underscore.` Correct: `SECRET_ENV_PREFIX + name.toUpperCase().replace(/-/g, '_')` at `secrets.ts:206-208`. No change needed.
- Line 295, the `definition.secret-name-invalid` line. Correct, verified in the world. No change needed.
- Line 301, the `secret-unknown` line. Correct, verified in the world. No change needed.
- Line 284, `skills names skill folders under `.skilled/skills/` of the Skilled tree.` Correct: the checker reads the tree it ships in (`bot-check.cjs:100-102`) and the runner reads the `skilledTree` config key. No change needed.

#### 3.4 Choose what it carries To add

- Nothing. The spec's section map names no change for User 3 beyond the four 3.1 items. Every claim in this section holds against the merged code.
- One optional fix, not a wrong claim: line 290's example name `sk-doc` is a skill that exists, so a reader cannot tell the line is about a missing name. A name that does not exist, such as `no-such-skill`, reads as the world's own output.

#### 3.5 Choose who hears about it Wrong today

- Line 306, `the channels are `desktop`, `telegram`, `slack`, `signal` and `whatsapp`.` Correct: `DELIVERY_CHANNELS` at `delivery.ts:49`. No change needed.
- Line 306, `A failed run goes to `onFailure` when you declare one.` Incomplete. Only the first failure in a row tells the declared targets. A streak above one sends nothing until the fatigue stop raises its own item: `const quiet = failed && (exit.refusal === undefined || exit.refusal === null) && failureStreak !== null && failureStreak > 1` at `delivery.ts:172`, and the declared list is emptied when `quiet` holds (`delivery.ts:173`).
- Line 306, `A refusal that is not a failure, such as a disabled bot or a skipped precheck, tells nobody.` Correct: `if (exit.refusal !== undefined && exit.refusal !== null && exit.class === null) return [{ ...NO_SEND_ENTRY }];` at `delivery.ts:168`, and the module comment names the same three cases at `delivery.ts:152-153`. No change needed.
- Line 311, the `definition.delivery-invalid` line. Correct, verified in the world. No change needed.
- Line 317, the `delivery-channel-unknown` line. Correct, verified in the world. No change needed.
- Line 306, `A target is `<channel>` or `<channel>:<address>`.` Correct: `parseTarget` splits on the first colon and reports `known` from the channel list (`delivery.ts:146`). No change needed.

#### 3.5 Choose who hears about it To add

- The one-failure-in-a-row rule, because it changes what an operator sees: a second failure in a row sends nothing to the declared targets (`delivery.ts:172-173`). The spec's section map puts `one failure notice` in User 5, so the writer may cross-reference rather than restate it here.
- The spec's section map names no change for User 3 beyond the four 3.1 items. This one rule is what the section's own sentence needs to be true.

#### 3.6 Skip a run when there is nothing to do Wrong today

- Line 322, `precheck is a command the run executes first, in the checkout, with a 60-second timeout.` Correct: `PRECHECK_TIMEOUT_MS = 60_000` at `runner.ts:196`, run through `/bin/sh -c` in the checkout at `runner.ts:629`. No change needed.
- Line 322, `A non-zero exit skips the run, and so does `[SILENT]` anywhere in its output.` Correct: `PRECHECK_SILENT_MARKER = '[SILENT]'` at `runner.ts:194` and the stdout test at `runner.ts:659`. No change needed.
- Line 322, `A skipped run is a refusal rather than a failure, so it tells nobody.` Correct: both causes carry `class: null` (`runner.ts:166-167`) and a classless refusal returns the no-send entry (`delivery.ts:168`). No change needed.
- Line 327, the `precheck-failed` line. Correct, verified in the world. No change needed.
- Line 333, the `precheck-silent` line. Correct, verified in the world. No change needed.
- Line 336, the timeout line. Correct: `timed out after ${timeoutMs} ms; its process group was ended` at `runner.ts:656`. No change needed.

#### 3.6 Skip a run when there is nothing to do To add

- Nothing. The spec's section map names no change for User 3 beyond the four 3.1 items. Every claim in this section holds against the merged code.
- One fact the section leaves out and the workflow file needs: a workflow step that names this bot must name this same precheck, or the checker fails the step `workflow.step-precheck-mismatch` (`bot-check.cjs:76`, and the template states it at `assets/bot-template.txt:47`). That is section 8's material.

#### 3.7 Set its limits Wrong today

- Lines 342 to 346, the budget table. Correct: `DEFAULT_BUDGET` is `maxIterations: 10`, `maxDurationMinutes: 120`, `timeoutSeconds: 900` (`definition.ts:109-114`), and the timeout bound is 3600 (`definition.ts:498-505`). No change needed.
- Line 351, the `definition.budget-invalid` line. Correct, verified in the world. No change needed.
- Line 357, the `definition.budget.maxIterations-invalid` line. Correct, verified in the world. No change needed.
- Line 363, the `definition.unknown-key` line. Correct, verified in the world. No change needed.
- Line 369, the `budget.timeoutSeconds-out-of-bounds` line. Correct, verified in the world. No change needed.
- Line 340, `budget holds three limits, and each one has a default`. Correct: `parseBudget` refuses any key outside `DEFAULT_BUDGET` (`definition.ts:262`). No change needed.
- The section never names the config-side limit that stops a bot for good. `fatigueThreshold` is a `bots/config.json` key, not a `BOT.md` key: `How many failed runs in a row switch a routine bot off` (`repo-config.ts:59-60`), default `10` (`repo-config.ts:105`), refused `FAIL: config.fatigueThreshold-invalid: bots/config.json: fatigueThreshold-invalid (expected a positive integer)` (`repo-config.ts:231`, verified in the world). At the threshold the bot raises one needs-you item `This bot failed <n> runs in a row, most often <reason>. Enable it again?` (`routine-state.ts:426-429`), reads `fatigued` in `bots routines` (`routine-state.ts:451-458`) and refuses a run `routine-fatigued` (`runner.ts:157`, `runner.ts:1227-1229`).

#### 3.7 Set its limits To add

- `fatigueThreshold`, with its default, its refusal and what reaching it does. The spec's section map puts `the threshold` in User 5, so the writer may land it there and cross-reference from here. It must appear in one of the two, because the completion criterion greps both guides for the literal.
- The spec's section map names no change for User 3 beyond the four 3.1 items. This key is the one limit the section's own heading covers and the guide never names.

---

## 12. RELATED DOCUMENTS

#### 12. RELATED DOCUMENTS Wrong today

- Line 1738, `[INSTALL-GUIDE.md](./INSTALL-GUIDE.md) sets the runtime up, builds the terminal screen and checks the install.` Correct: the file exists and its ten H2 sections cover those three. No change needed.
- Line 1739, `[README.md](./README.md) is the folder's front door and names the four modes.` Correct: `README.md` names `create`, `run`, `schedule` and `status` and the four packets at `README.md:9` and `README.md:44-49`. No change needed.
- Line 1740, `[assets/bot-template.txt](./assets/bot-template.txt) is the `BOT.md` template with every key and its default.` Correct: the template carries all 17 keys with a comment per key, `cursor` at lines 30 to 32 and `version` at line 51. No change needed.
- Lines 1741 to 1744, the four mode packets. Correct: each `SKILL.md` exists. No change needed.
- Line 1745, `[feature-catalog/feature-catalog.md](./feature-catalog/feature-catalog.md) lists every feature with the file that backs it.` Correct: the file exists. No change needed.
- Line 1747, `From an AI assistant, the four commands `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status` run the four modes for you.` Correct: the four command files exist under `.skilled/commands/bots/`. No change needed.
- The list is incomplete. It names no page for the recipe gallery, no page for the field reference and no page for the architecture map, and all three exist and are the pages a reader of sections 2 and 3 needs.

#### 12. RELATED DOCUMENTS To add

- `[assets/recipes/README.md](./assets/recipes/README.md)` is the recipe gallery: six recipes, each with its `BOT.md` and its `recipe.json`, and the `/bots:create --recipe <name>` route that copies one (`assets/recipes/README.md:14-30`).
- `[skilled-bot-creation/references/bot-definition.md](./skilled-bot-creation/references/bot-definition.md)` is every field a `BOT.md` may carry and what the runtime does with it (`assets/recipes/README.md:96`).
- `[ARCHITECTURE.md](./ARCHITECTURE.md)` and `[assets/architecture-map.html](./assets/architecture-map.html)` are the module map and the connection map. Both exist and both are the pages a reader needs to see how the verbs in sections 2 and 3 connect.
- `/doctor:bots` is the read-only definition check the create route hands off to (`create.md:21`, `create.md:73`). Section 2.2 runs the checker script directly, so the command route is worth one line here.
- The spec's section map names no change for User 12. These four are what the section's own purpose needs, since every one of them is a page the guide's sections 2 and 3 now depend on.

---

## Recipes through `/bots:create --recipe <name>`

This is section 3's material by the spec's section map (`User 3 | Recipes through /bots:create, the event start, the cursor, several cron starts`). It has no `###` heading of its own in the guide, so it lands under `## 3. WRITE A BOT` as a new H3.

The route: `/bots:create <bot-id> [--repo <path>] [--recipe <name>] [:auto|:confirm]` (`create.md:3`). With `--recipe <name>` it copies one recipe from `.skilled/skills/system-skilled-bots/assets/recipes/`, fills the recipe's parameters and ends by printing the recipe's operator commands, running none of them (`create.md:19`, `create.md:71`). `:confirm` asks each parameter with its prompt and `:auto` takes its defaults (`bots-create-presentation.txt:17`). The success block prints `Operator commands (this route runs none of them, so run each yourself):` then one `  <command>` line per command (`bots-create-presentation.txt:76-77`).

The script route: `node .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs <recipe-name> <checkout-root> [--samples] [--param <name>=<value>]... [--recipes-dir <path>]` (`recipe-instantiate.cjs:14-15`). It prints `WROTE: <path>` then one `COMMAND: <command>` line per operator command (`recipe-instantiate.cjs:410-411`). It refuses a value outside `^[A-Za-z0-9 ._/*,@+-]+$` (`recipe-instantiate.cjs:49`) and a bot that already exists. The gate form is `node recipe-instantiate.cjs --check [--recipes-dir <path>]` (`recipe-instantiate.cjs:16`), which prints `PASS: <recipe-name>` or `FAIL: <recipe-name>: <reason>: <detail>` per recipe (`recipe-instantiate.cjs:295`, `recipe-instantiate.cjs:274`).

The six recipes, each with its parameters and its defaults, read from its own `recipe.json`:

| Recipe | Parameters (required first) | Defaults | Starts |
|---|---|---|---|
| `artifact-hand-off` | `bot_id` (required), `artifact_path`, `output_path` | `notes/collected.md`, `notes/weekly-update.md` | queue `hand-off` |
| `ci-queue-worker` | `bot_id` (required), `queue_name` | `ci` | queue `ci` |
| `clickup-code-review` | `bot_id` (required), `review_status` | `code review` | event `clickup` `taskStatusUpdated` |
| `commit-reviewer` | `bot_id` (required), `branch`, `schedule` | `main`, `0 * * * *` | cron `0 * * * *` |
| `nightly-report` | `bot_id` (required), `report_path`, `schedule` | `reports/nightly.md`, `0 2 * * *` | cron `0 2 * * *` |
| `review-then-fix` | `bot_id` (required), `target_path` | `src` | manual |

The `bot_id` prompt is `Bot id: lowercase letters, digits and hyphens` in all six. The `schedule` prompt is `When it runs, as a five-field cron expression that fires at most every 15 minutes` in the two that carry it. `nightly-report` is the default the setup bot step offers (`first-run-setup.ts:74`).

---

## The two sample `BOT.md` files, checked line by line

Both sample outputs in the range were run again in the world and both match the guide exactly. This is the evidence for the `No change needed` bullets in 2.2 and 3.1.

Section 2.2, the manual bot at guide lines 61 to 70, exit 0:

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
```

Section 3.1, the routine bot at guide lines 159 to 174, exit 0:

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
PASS: schedule: bots/digest/BOT.md: "0 2 * * *" translates to 1 calendar dictionaries
PASS: routine-floor-15-minutes: bots/digest/BOT.md: "0 2 * * *" fires at most every 15 minutes
PASS: label: bots/digest/BOT.md: com.skilled.bots.local_2fbots-guide.digest.0
```

Section 3.1, the same bot with `*/5 * * * *`, exit 1:

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
PASS: schedule: bots/digest/BOT.md: "*/5 * * * *" translates to 12 calendar dictionaries
FAIL: routine-floor-15-minutes: bots/digest/BOT.md: "*/5 * * * *" is under the 900-second floor
PASS: label: bots/digest/BOT.md: com.skilled.bots.local_2fbots-guide.digest.0
```

---

## Open questions

- `fatigueThreshold` has two homes in the spec. The section map puts `the threshold` in User 5 and this brief asks for it in the range 1 to 3. It is a `bots/config.json` key and not a `BOT.md` key, so 3.7 is the nearest heading in this range. The writer should land it once and cross-reference, because the completion criterion greps both guides for the literal and a duplicate would read as two different limits.
- `bots schedule preview` refuses a poll start with `bots: schedule-not-cron: <id> has a event start, so it has no schedule to preview` (`bots.cjs:2636`), even though the poll start holds a cron expression. That is the merged behavior and the guide should not promise otherwise. Whether the refusal is the intended end state is not this packet's call.
- The interactive `bots setup` path could not be driven to its last line here. The CLI's terminal reader returns `EAGAIN` under a pty when the answer arrives in the same read as the prompt, so the run stopped at the config step on two of three attempts. The `bots: setup done; next:` block is cited from `first-run-setup.ts:1087-1089` and not from a transcript. A run on a real terminal would confirm it.
