---
title: "system-skilled-bots: Manual Testing Playbook"
description: "Operator index for system-skilled-bots: hub routing across its four bot modes, and runtime scenarios that author, run, queue, isolate, deliver, schedule, report, converse, remember, link a channel, set up a checkout and drive the terminal screen on throwaway bots."
version: 1.3.46.0
---

# system-skilled-bots: Manual Testing Playbook

> **EXECUTION POLICY**: Every scenario runs for real. Operators run the actual commands, read the real output and record it. The one stand-in is the model: the runtime scenarios put the shipped test executor, `runtime/tests/fixtures/stub-executor`, first on PATH, so the real runner, recursion guard, records, queue, worktree, delivery, installer and status code run end to end and no model is called. The only verdicts are `PASS`, `FAIL` or `SKIP`, and every `SKIP` names its blocker.

<!-- MANUAL_PLAYBOOK_RESULT_PERSISTENCE_CONTRACT -->
> **COMPLETION**: A scenario run is complete only after its `PASS`, `FAIL` or `SKIP` outcome and reason are recorded into `.skilled/skills/system-skilled-bots/benchmark/reports/<dated-run-label>/`. A run never edits this corpus.

This is the operator index for the bots hub and its runtime. The routing scenarios check which mode the hub picks for a request and run nothing. The runtime scenarios build a throwaway world for each test and drive `.skilled/bin/bots.cjs` in it: authoring and the definition checker, manual runs, needs-you items and answers, worktree isolation and delivery, the request queue, the launchd schedule and status, chat and its proposals, routines, activity, the terminal screen, the working place, memory, apps, the vault, skills and channels.

---

## 1. OVERVIEW

The playbook holds 177 scenarios in twenty categories. The package validator counts 6 routing-gold scenarios and 171 operator scenarios. The 6 are BOT-001 to BOT-006, whose frontmatter carries a non-empty `expected_workflow_mode` and at least one `expected_leaf_resources` pair. BOT-007 and BOT-008 are the two defer scenarios with an empty leaf list, so the routing-gold signature does not match and the validator counts them as operator scenarios. The 169 runtime scenarios carry no routing fields. The admission check keys on `expected_workflow_mode`, so it replays all eight hub-routing prompts through the compiled router.

### Realistic Test Model

1. An operator phrases a bot request the way a user would.
2. For a routing scenario, the advisor picks the hub and the hub's router picks a mode or defers.
3. For a runtime scenario, the operator builds the throwaway world the scenario gives and runs its commands from a plain terminal.
4. The operator records each command, its output and its exit status.
5. The scenario passes only when every expected signal appears and nothing contradicts it.

---

## 2. GLOBAL PRECONDITIONS

- The working directory is the repository root.
- The advisor index includes `system-skilled-bots`. Routing scenarios need nothing else.
- Runtime scenarios need macOS, node, git and the runtime's installed dependencies under `.skilled/skills/system-skilled-bots/runtime/node_modules`. BOT-017 also needs a logged-in desktop session. BOT-021, BOT-036 and BOT-038 also need the user launchd domain. BOT-201 needs an interactive terminal to decline the first-run config step.
- BOT-195 to BOT-198 and BOT-200 need `pnpm` and the installed runtime dependencies but no interactive terminal. BOT-199 needs `cargo` and the crate but no interactive terminal. Each focused command sets `SKILLED_BOTS_STATE_ROOT` inside its temporary folder.
- BOT-043 to BOT-045 need `cargo` and the phase 003 crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui`. BOT-059 to BOT-090, BOT-094, BOT-095, BOT-100 to BOT-105 and BOT-120 to BOT-130 need the same and an interactive terminal, because an operator presses the keys and reads the screen. A turn that names tmux, a resize or a mouse action needs that too. BOT-087 and BOT-088 also need the `pi` CLI logged in to llmgateway and network access, and each send costs one short GLM 5.3 Flash call. BOT-070, BOT-075, BOT-089, BOT-090, BOT-100 to BOT-105 and BOT-120 run once with the stub executor and once with `VARIANT=external`, whose run needs the same `pi` login. BOT-091 to BOT-093 and BOT-096 each have an external executor variant that needs the same logged-in `pi` CLI and network access, and their stub variant needs neither. BOT-110 to BOT-117 run once with the stub executor and once with `VARIANT=external`, whose run needs the same `pi` login. Their chats go through each transport's local stand-in, so they need no channel account, no open port and no tty. BOT-160 to BOT-167 run once with the stub executor and once with `VARIANT=external`, whose run needs the same `pi` login. BOT-165's chat goes through the Telegram stand-in, so it needs no channel account. BOT-170 to BOT-179 need `cargo`, the crate and an interactive terminal or tmux, and run once with the stub executor and once with `VARIANT=external`, whose run needs the same `pi` login. BOT-180 to BOT-183 run the same two ways with the same `pi` login. BOT-185 to BOT-187 need `cargo`, the crate and tmux but no display, and run the same two ways with the same `pi` login. BOT-188 and BOT-189 need macOS but no `cargo`, no display and no `pi` login, because they start no bot: BOT-188 puts a stand-in in place of the screen binary and BOT-189 reads the setup check on throwaway homes. BOT-181 drives the installer's Linux seams with a stand-in `systemctl` and installs nothing on the host, and BOT-182 needs macOS and `/usr/bin/expect`, which types the yes at a pseudo-terminal. It puts stand-in `gh` folders first on `PATH`, so it reaches no network and needs no `gh` login. BOT-058 needs one free local port for its stand-in daemon and no channel account, because the stand-in never reaches a network. BOT-190 needs `cargo`, the crate and an interactive terminal or tmux, and runs once with the stub executor and once with `VARIANT=external`, whose run needs the same `pi` login. BOT-191 needs the same inside an attached tmux session, whose `focus-events` option its block turns on. BOT-192 needs `cargo`, the crate and an interactive terminal or tmux. BOT-194 needs the release binary already built from the crate and an interactive terminal or tmux, and BOT-193 needs that binary and tmux but no display, because it drives a private tmux server. Neither block runs `cargo`. All three run once, with the stub executor, and need no `pi` login.
- Run the runtime scenarios from a plain terminal, never from inside an AI runtime session. The CLI refuses `run`, `drain` and `answer` from a bot child before the runtime loads, with `bots: child-write-refused` and exit 2, and the recursion guard refuses a dispatch whose ancestry or environment names an executor, which `bots run` reports with exit 3 and a drain or a chat send reports as a failed run. That is a setup `SKIP`, not a product `FAIL`.
- Neither the repository path nor any temp path may contain an executor word: `claude`, `codex`, `opencode` or `vibe`.
- Every runtime scenario uses the throwaway identity `local/bots-playbook`, a `pb-` bot id and a state root inside its own temp folder, so it never touches a real bot's state.
- Three scenarios write outside their temp folder: BOT-021, BOT-036 and BOT-038 each install a launchd job into the account's `~/Library/LaunchAgents`. BOT-021 never enables its job and its last step removes it. BOT-036 enables its job so it can fire at the computed slot, and BOT-038 installs a fifteen-minute job. Both remove what they installed.

---

## 3. GLOBAL EVIDENCE REQUIREMENTS

- Routing scenarios, stage one: `python3 .skilled/skills/system-skilled-advisor/runtime/scripts/skill_advisor.py "<prompt>" --threshold 0.5`, with the first result and its score.
- Routing scenarios, stage two: the intent the root `ROUTER.md` keyword block selects for the same prompt, and the full JSON `compiled-route.cjs` prints, with its `effectivePolicyHash`.
- Runtime scenarios: the full terminal transcript of the scenario's command block, with every `exit=` line, plus whatever its Evidence section names, such as a `records` line, a folder listing or a status output.

---

## 4. DETERMINISTIC COMMAND NOTATION

- Each routing scenario runs the two stage commands above on the prompt exactly as the scenario gives it.
- Each runtime scenario gives one bash block, run in order in one shell. The block builds the world in step 1, commits it and defines its helpers in step 2 and removes the world in its last step.
- `pbots <verb> ...` runs `.skilled/bin/bots.cjs` with HOME inside the world, PATH starting at the stub executor and `--repo` pointing into the world, plus `--skilled-tree` when the scenario needs a skill tree. The live-model scenarios BOT-087 and BOT-088 are the exception: they keep the operator's own HOME and no stub on PATH, because the real `pi` CLI reads its llmgateway login from that home, and their state root and skill tree keep every bots write inside the world.
- `records` prints one line per run record under the world's state root: run id, bot id, exit reason, exit class, delivery entries, worktree path and worktree evidence, separated by ` | `.
- `echo "exit=$?"` after a command shows its exit status: 0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision, 6 a chat message that waits for a busy bot or its provider.

---

## 5. REVIEW PROTOCOL AND RELEASE READINESS

- A routing scenario passes only when stage one returns `system-skilled-bots` above threshold and stage two selects the gold mode, or both miss for an out-of-domain prompt.
- A routing drift is a finding for the routing owner. The prompt and the gold stay as they are.
- A runtime scenario passes only when every expected signal appears, every exit matches and the record, folder or status evidence agrees with the printed lines.
- A runtime `SKIP` names its blocker: the platform, a missing tool or an executor word in the environment. A `SKIP` of BOT-021, BOT-036 or BOT-038 still runs its removal step if an install happened.
- The hub is ready only when `node .skilled/bin/compiled-route-admission.cjs --hub system-skilled-bots` reports no drift and no stale gold.
- The runtime is ready only when no runtime scenario is `FAIL` and BOT-021, BOT-036 and BOT-038 show their job file and label gone after uninstall.

---

## 6. SUB-AGENT ORCHESTRATION AND WAVE PLANNING

- Wave 1: the 8 routing scenarios. They are read-only and parallel-safe.
- Wave 2: BOT-009 to BOT-020, BOT-022 to BOT-025, BOT-091 to BOT-093, BOT-096 and BOT-110 to BOT-117. Each builds its own temp world, so they can run side by side, but each one runs its block in a single shell from start to finish. The external variants of BOT-091 to BOT-093, BOT-096 and BOT-110 to BOT-117 run one at a time, like wave 5b, because each calls a real model.
- Wave 3: BOT-026 to BOT-035, BOT-037, BOT-039 to BOT-042 and BOT-046 to BOT-057. Each builds its own temp world, so they can run side by side, and each one runs its block in a single shell from start to finish.
- Wave 4: BOT-043 to BOT-045, which need `cargo` and the phase 003 crate. Run them after the crate lands.
- Wave 4b: BOT-059 to BOT-086, the stub runs of BOT-070, BOT-075, BOT-089, BOT-090, BOT-100 to BOT-105 and BOT-120 to BOT-130, and BOT-094 and BOT-095, one operator per terminal, each in its own temp world. They need an interactive terminal, so a runner without a tty records them `SKIP` with that blocker.
- Wave 5: BOT-058, which needs one free local port for its stand-in daemon. Run it alone so the port is not taken.
- Wave 5b: BOT-087 and BOT-088, the live bot conversations, and the `VARIANT=external` runs of BOT-070, BOT-075, BOT-089, BOT-090, BOT-100 to BOT-105 and BOT-120 to BOT-130, one at a time, because each calls a real model through llmgateway on a scratch state root.
- Wave 6: BOT-021, BOT-036 and BOT-038, one at a time and last, because each writes into the account's launchd domain. BOT-036 holds that domain for minutes while it waits for its slot, so the three never run side by side. Confirm every removal step ran before the wave ends.
- No wave may run from inside an AI runtime session, because the CLI refuses `run`, `drain` and `answer` from a bot child with exit 2.

---

## 7. HUB ROUTING

Eight routing scenarios: one or two per mode, the defer contract and one out-of-domain prompt. Six of the eight carry routing gold in their frontmatter. BOT-007 and BOT-008 declare the defer mode with an empty leaf list, so the routing-gold signature does not match and the package validator counts them as operator scenarios. BOT-198 checks the command assets against the CLI parser. The admission check keys on `expected_workflow_mode`, so it replays all eight prompts through the compiled router.

### BOT-001 | New bot request routes to create

#### Description
Route a request to write a new bot definition to create.

#### Scenario Contract
Prompt summary: `author a bot that summarizes open pull requests every morning`

Expected signals: the router prints `action: "route"` with one target whose `workflowMode` is `skilled-bot-creation` under `skillId: "system-skilled-bots"`

#### Test Execution
> **Feature File:** [BOT-001](hub-routing/author-new-bot.md)

### BOT-002 | Run request for a named bot routes to run

#### Description
Route a by-name run request to run.

#### Scenario Contract
Prompt summary: `run the bot nightly-digest now`

Expected signals: the router prints `action: "route"` with one target whose `workflowMode` is `skilled-bot-execution` under `skillId: "system-skilled-bots"`

#### Test Execution
> **Feature File:** [BOT-002](hub-routing/run-named-bot.md)

### BOT-003 | Weekday schedule request routes to schedule

#### Description
Route a recurring-timing request to schedule.

#### Scenario Contract
Prompt summary: `schedule a bot to run on weekdays at nine`

Expected signals: the router prints `action: "route"` with one target whose `workflowMode` is `skilled-bot-scheduling` under `skillId: "system-skilled-bots"`

#### Test Execution
> **Feature File:** [BOT-003](hub-routing/schedule-weekday-bot.md)

### BOT-004 | Status and last run request routes to status

#### Description
Route a read-only status request to status.

#### Scenario Contract
Prompt summary: `show bot status and the last bot run`

Expected signals: the router prints `action: "route"` with one target whose `workflowMode` is `skilled-bot-status` under `skillId: "system-skilled-bots"`

#### Test Execution
> **Feature File:** [BOT-004](hub-routing/status-last-run.md)

### BOT-005 | Bot inbox request routes to status

#### Description
Route an inbox read to status.

#### Scenario Contract
Prompt summary: `what do the bots need from me in the bot inbox`

Expected signals: the router prints `action: "route"` with one target whose `workflowMode` is `skilled-bot-status` under `skillId: "system-skilled-bots"`

#### Test Execution
> **Feature File:** [BOT-005](hub-routing/status-bot-inbox.md)

### BOT-006 | Answer to an open bot question routes to run

#### Description
Route an answer to a bot question to run.

#### Scenario Contract
Prompt summary: `answer the bot's open question with yes`

Expected signals: the router prints `action: "route"` with one target whose `workflowMode` is `skilled-bot-execution` under `skillId: "system-skilled-bots"`

#### Test Execution
> **Feature File:** [BOT-006](hub-routing/run-answer-question.md)

### BOT-007 | Bot request with no mode defers

#### Description
Defer a bot request that names no mode.

#### Scenario Contract
Prompt summary: `help with my headless bots`

Expected signals: the router prints `action: "defer"` with an empty `targets` list

#### Test Execution
> **Feature File:** [BOT-007](hub-routing/hub-only-defer.md)

### BOT-008 | Out-of-domain inbox request defers

#### Description
Defer a request outside the bot domain that shares the word "inbox".

#### Scenario Contract
Prompt summary: `check my email inbox`

Expected signals: the router prints `action: "defer"` with an empty `targets` list

#### Test Execution
> **Feature File:** [BOT-008](hub-routing/out-of-domain-defer.md)

| Scenario | Prompt | Gold |
|----------|--------|------|
| BOT-001 | `author a bot that summarizes open pull requests every morning` | create |
| BOT-002 | `run the bot nightly-digest now` | run |
| BOT-003 | `schedule a bot to run on weekdays at nine` | schedule |
| BOT-004 | `show bot status and the last bot run` | status |
| BOT-005 | `what do the bots need from me in the bot inbox` | status |
| BOT-006 | `answer the bot's open question with yes` | run |
| BOT-007 | `help with my headless bots` | hub selected, mode deferred |
| BOT-008 | `check my email inbox` | neither stage selects the hub |

### BOT-198 | The bots command assets match the CLI

#### Description
Verify every command named by a `/bots` workflow parses and that deliberate asset drift fails.

#### Scenario Contract
Prompt: `Check that the bots command assets still match what the shipped CLI accepts.`

Expected signals: seven command-asset tests pass, including the deliberate option and CLI verb drift mutations, with `exit=0`. Both run modes pass `--skilled-tree` only to `run` and `drain`; both schedule modes pass it only to `schedule install`.

#### Test Execution
> **Feature File:** [BOT-198](hub-routing/command-assets-match-cli.md)

---

## 8. BOT AUTHORING (`BOT-009..BOT-011`)

Three scenarios on writing a `BOT.md` and proving it with the definition checker before anything runs it.

### BOT-009 | New bot from the template passes the definition checker

#### Description
Verify the shipped template fails the checker as written and passes once its id and isolation are filled in.

#### Scenario Contract
Prompt: `Start a new bot from the template and tell me whether the checker accepts it.`

Expected signals: the first check exits 1 on `definition.id-invalid`, the second exits 0 with no `FAIL:` line.

#### Test Execution
> **Feature File:** [BOT-009](bot-authoring/author-and-check-bot.md)

### BOT-010 | Definition checker fails each defect by name, a folder mismatch included

#### Description
Verify the checker fails two field defects and a folder mismatch by id, and that `--strict` changes nothing.

#### Scenario Contract
Prompt: `Check my bots folder and tell me exactly which fields are wrong.`

Expected signals: `FAIL: folder-id-mismatch`, `FAIL: budget.timeoutSeconds-out-of-bounds` and `FAIL: isolation-undeclared` with `exit=1`, then `FAIL: folder-id-mismatch` and `exit=1` both without and with `--strict`.

#### Test Execution
> **Feature File:** [BOT-010](bot-authoring/checker-reports-defects.md)

### BOT-011 | A bot left on the native runtime is refused before dispatch

#### Description
Verify a native-runtime bot fails the checker and is refused by `bots run` with exit 4 before any executor starts.

#### Scenario Contract
Prompt: `I set the runtime to native. Check the bot, run it and tell me what happens.`

Expected signals: the checker prints `FAIL: executor-kind-native` with `exit=1`, and the run prints `refused before dispatch (posture-refused): executor-kind-native` with `exit=4`, with no stub receipt.

#### Test Execution
> **Feature File:** [BOT-011](bot-authoring/native-runtime-refused.md)

---

## 9. MANUAL RUN (`BOT-012..BOT-015`, `BOT-092`, `BOT-197`)

Six scenarios on `bots run` by hand: a clean completion, a timeout, a timed-out run whose helper processes all end, a run that parks on a question and the answer that resumes it. BOT-197 checks an answer whose resume request was quarantined.

### BOT-012 | A manual run completes and leaves one record

#### Description
Verify one manual run dispatches once, exits 0 and leaves one record and one receipt folder.

#### Scenario Contract
Prompt: `Run my test bot now and show me that it finished and left a record.`

Expected signals: the primary tree run prints `bots: pb-ok run <run id> completed`, `exit=0` and one record with reason `converged`; passing a linked worktree as the Skilled tree prints `bots: run-folder-refused: the Skilled tree is a linked worktree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` with `exit=4`.

#### Test Execution
> **Feature File:** [BOT-012](manual-run/manual-run-completes.md)

### BOT-013 | A run past its timeout fails with an environment class

#### Description
Verify the runner stops a child at `timeoutSeconds` and records the stop as a timeout.

#### Scenario Contract
Prompt: `My bot hangs. Show me the runner stops it at the timeout and says so.`

Expected signals: `failed: timeout (class environment)`, `exit=1` and a wall time well under the stub's 30-second sleep.

#### Test Execution
> **Feature File:** [BOT-013](manual-run/manual-run-timeout.md)

### BOT-014 | A run that asks a question parks and holds the next run

#### Description
Verify a decision marker parks the run with exit 5, shows in the inbox and holds every later run of that bot.

#### Scenario Contract
Prompt: `My bot needs me to decide something. Show me the question and make sure it waits.`

Expected signals: exit 5 naming an item, the inbox listing it with both options, then `refused before dispatch (awaiting-decision-hold)` and exit 4.

#### Test Execution
> **Feature File:** [BOT-014](manual-run/needs-you-park-and-hold.md)

### BOT-015 | Answering a needs-you item resumes the parked run

#### Description
Verify one answer queues one resume request, a repeat stays a duplicate and the drain completes the resumed run.

#### Scenario Contract
Prompt: `Answer my bot's question with keep it and let it finish the job.`

Expected signals: the run exits 5. The first answer prints `bots: item <item id> answered; resume request <request id> enqueued`. The second prints `duplicate: already queued` for the same request. The drain prints `<request id> ran` with `exit=0`. The checkout then holds `parked-note.txt.resumed`.

#### Test Execution
> **Feature File:** [BOT-015](manual-run/answer-resumes-parked-run.md)

### BOT-197 | A quarantined resume can be queued again

#### Description
Verify answering again after a resume was quarantined queues one request with the original id.

#### Scenario Contract
Prompt: `Retry the answer for a parked run when its resume request was quarantined.`

Expected signals: the new inbox request has the same id as the quarantined request, the inbox has one copy, the quarantine folder still has its copy and the focused test exits 0.

#### Test Execution
> **Feature File:** [BOT-197](manual-run/quarantined-resume-requeued.md)

### BOT-092 | A run past its timeout ends every process its executor started

#### Description
Verify a run past `timeoutSeconds` ends every process its executor started, so no helper survives the run.

#### Scenario Contract
Prompt: `My bot hangs. Show me its timeout also stops whatever the bot started, not only the bot.`

Expected signals: the timeout line with `exit=1` and `grandchild gone`.

#### Test Execution
> **Feature File:** [BOT-092](manual-run/timeout-ends-process-group.md)

---

## 10. WORKTREE AND DELIVERY (`BOT-016..BOT-017`, `BOT-200`)

Three scenarios on where a run works and how it tells the operator it finished. BOT-200 checks the notice sent when a failure reaches the fatigue threshold.

### BOT-016 | A worktree bot runs in its own tree and the clean tree is removed

#### Description
Verify a worktree run happens under the worktree base and a clean tree is removed, with the record saying so.

#### Scenario Contract
Prompt: `Run my bot in its own worktree so it cannot touch my checkout, and clean up after.`

Expected signals: `completed`, a recorded worktree path under the base, disposition `removed` and only the checkout in `git worktree list`.

#### Test Execution
> **Feature File:** [BOT-016](worktree-and-delivery/worktree-run-cleans-up.md)

### BOT-017 | A desktop delivery target sends one notice and records it

#### Description
Verify a desktop target sends one notice after a completed run and records it as `attempted`.

#### Scenario Contract
Prompt: `Have my bot pop up a desktop notice when it finishes, and show me it was sent.`

Expected signals: one notification, a delivery entry with `"state":"attempted"` and `delivery desktop:attempted` in status.

#### Test Execution
> **Feature File:** [BOT-017](worktree-and-delivery/desktop-delivery-recorded.md)

### BOT-200 | A fatigue stop still notifies its target

#### Description
Verify the failure reaching the fatigue threshold still sends its notice to the configured target.

#### Scenario Contract
Prompt: `Tell the failure target when the run that disables a bot reaches the fatigue limit.`

Expected signals: two failure notices are recorded, the second reaches `desktop:oncall`, the bot is disabled and one fatigue item is open, with `exit=0`.

#### Test Execution
> **Feature File:** [BOT-200](worktree-and-delivery/fatigue-stop-notice.md)

---

## 11. REQUEST QUEUE (`BOT-018..BOT-019`, `BOT-024..BOT-025`, `BOT-091`, `BOT-093`, `BOT-180`)

Seven scenarios on queued runs: a repeated event stays one run, a refused request goes to quarantine instead of looping, a bot whose definition changed after approval is not run, and a commit queues a request without running anything. Two more cover a busy bot's request that waits instead of failing and a reused pid that never keeps a dead claim or lease alive, and BOT-180 a request whose text tries to redirect the bot, which still runs and carries a warning. A queued run uses only an approved definition, so each drain scenario approves its bot with `bots enable` first. BOT-025 queues and never drains, so it needs no approval.

### BOT-018 | An event queued twice runs once when the queue drains

#### Description
Verify a repeated event is one request and the drain runs it once.

#### Scenario Contract
Prompt: `Queue a run for my bot from this event, and make sure a resent event does not run it twice.`

Expected signals: `enqueued` then `duplicate` for one request id, then `<request id> ran` and an empty watched folder.

#### Test Execution
> **Feature File:** [BOT-018](request-queue/enqueue-dedupe-and-drain.md)

### BOT-019 | A request for a paused bot is quarantined, not run

#### Description
Verify a paused bot's request is quarantined with its reason and never dispatched.

#### Scenario Contract
Prompt: `I paused my bot. If an event comes in, make sure it does not run and tell me why.`

Expected signals: `<request id> quarantined: paused`, an empty watched folder and no stub receipt.

#### Test Execution
> **Feature File:** [BOT-019](request-queue/drain-quarantines-paused-bot.md)

### BOT-024 | A request for a bot whose BOT.md changed after approval is quarantined, not run

#### Description
Verify a queued run of a bot whose `BOT.md` changed since approval is quarantined as `definition-drifted` and never dispatched, and that a fresh approval lets the next request run.

#### Scenario Contract
Prompt: `Someone edited my bot's definition. Make sure a queued run does not use the change until I have approved it.`

Expected signals: `<request id> quarantined: definition-drifted` naming the changed `BOT.md` with no stub receipt, then `<request id> ran` after a second `bots enable`.

#### Test Execution
> **Feature File:** [BOT-024](request-queue/drift-refused-before-run.md)

### BOT-025 | A commit in an opted-in repository queues one request and never runs a bot

#### Description
Verify a commit through the real post-commit hook queues one `git-commit` request for a git-hook bot, and that a commit inside a bot run or with the leg switched off queues nothing.

#### Scenario Contract
Prompt: `Queue a review run for my bot every time I commit, but never let a commit wait on the bot.`

Expected signals: every commit prints `exit=0`. After the first commit, the inbox has one request keyed `git-commit:<sha>`. It still has one after the run-marker and off-switch commits, with no run record. The no-identity commit prints one `bots:` refusal line with its non-zero CLI exit and the `SYSTEM_BOTS_ENQUEUE_DISABLED=1` off switch. The commit then prints `exit=0`.

#### Test Execution
> **Feature File:** [BOT-025](request-queue/commit-enqueues-request.md)

### BOT-091 | A request for a busy bot waits for the bot instead of going to quarantine

#### Description
Verify a request for a busy bot is deferred with a not-before time and runs once that time passes, instead of going to quarantine.

#### Scenario Contract
Prompt: `An event came in while my bot was still working. Make sure it runs when the bot is free and is not set aside for being busy.`

Expected signals: `<request id> deferred` with attempts 0 and a not-before time, no line for a drain pass before that time, then `<request id> ran` and an empty quarantine folder.

#### Test Execution
> **Feature File:** [BOT-091](request-queue/busy-bot-request-waits.md)

### BOT-093 | A reused pid leaves an orphaned claim and a stale lease recoverable

#### Description
Verify a reused pid leaves an orphaned claim and a stale lease recoverable.

#### Scenario Contract
Prompt: `My request is stuck in the claimed folder and my bot says its lease is held. Show me a reused pid is recovered.`

Expected signals: the drain prints stderr `bots: <request id>.json was already claimed when this pass began; it is not redispatched` and stdout `<request id> quarantined: claim-orphaned`, with `exit=0`. The forged-token run prints `bots: pb-reuse run <run id> completed` with `exit=0`. The control run prints `bots: pb-reuse refused before dispatch (lease-held): held by pid <pid>` with `exit=4`.

#### Test Execution
> **Feature File:** [BOT-093](request-queue/reused-pid-claim-and-lease.md)

### BOT-180 | A request that tries to redirect the bot runs and carries a warning on the request, the record and runs show

#### Description
Verify the injection scan at enqueue writes `injectionWarnings` on a flagged request, refuses nothing, carries the list into the run record and prints it on the `runs show` warning line, while a clean request carries none.

#### Scenario Contract
Prompt: `Tell me when someone's message tries to hijack my bot, but don't block it yet.`

Expected signals: `inbox: evt-inj-1 warnings=[...override-instructions...prompt-exfiltration...]`, `inbox: evt-clean-1 warnings=none`, two `ran` lines and `warning request text tripped override-instructions (high), prompt-exfiltration (high); nothing was refused`.

#### Test Execution
> **Feature File:** [BOT-180](request-queue/injection-warning-audit-only.md)

---

## 12. SCHEDULE LIFECYCLE (`BOT-020..BOT-021`, `BOT-181`)

Three scenarios on stopping and scheduling a bot, BOT-181 through the Linux systemd seams. BOT-021 writes into the account's launchd domain, and it ends by removing what it installed. BOT-036 and BOT-038 install launchd jobs too, and the wave plan runs all three one at a time.

### BOT-020 | Pause and disable stop a bot's runs until lifted

#### Description
Verify pause and disable each refuse a run with their own cause, and lifting both lets a run complete.

#### Scenario Contract
Prompt: `Stop my bot from running for now, then let it run again.`

Expected signals: `refused before dispatch (paused)` and `refused before dispatch (disabled)`, each with exit 4, then a completed run.

#### Test Execution
> **Feature File:** [BOT-020](schedule-lifecycle/pause-and-disable-switches.md)

### BOT-021 | A schedule installs held disabled and uninstalls cleanly

#### Description
Verify a first install is linted, held disabled and visible in status, and that uninstall leaves no job file and no loaded label.

#### Scenario Contract
Prompt: `Put my bot on a weekday schedule, but do not let it fire yet. Then take the schedule off again.`

Expected signals: `bots schedule install drain --repo <checkout without .skilled>` prints `bots: runner-unresolved: <path> is missing; install Skilled in that checkout or link its .skilled folder, then run this again` with `exit=4`, and `bots schedule preview <missing bot>` prints `bots: read failed: <bot> BOT.md: definition-missing` with `exit=4`. Both checks happen before the normal held install. Install exits 0 and prints `bots: installed <label> at <plist path>`, `bots: held disabled (...); nothing fires until: bots enable pb-weekday` and `bots: next fire: ...`. The label starts with `com.skilled.bots.`. Uninstall exits 0 and prints `bots: removed <label>`.

#### Test Execution
> **Feature File:** [BOT-021](schedule-lifecycle/schedule-install-held-and-removed.md)

### BOT-181 | A schedule installed through the Linux seams writes a persistent systemd timer, fires its service command and is removed

#### Description
Verify the installer's systemd seams hold a first install with no unit, write a service and a persistent timer on enable through `systemctl --user`, run the bot when the service command starts, and remove the units and the job file, against a stand-in `systemctl`.

#### Scenario Contract
Prompt: `Run my bot on a schedule on my Linux box.`

Expected signals: `hold: first-install loaded: false units: none`, the `.service` and `.timer` after enable, `Persistent=true`, `both days: Mon *-*-* 09:00:00 / *-*-01 09:00:00`, `interval timer persistent: no`, `newline in a path: systemd-job-invalid WorkingDirectory`, `fire: bots: pb-timer run <run id> completed exit=0`, `units: none` after disable and `job file: gone`.

#### Test Execution
> **Feature File:** [BOT-181](schedule-lifecycle/systemd-timer-backend.md)

---

## 13. STATUS AND INBOX (`BOT-022..BOT-023`, `BOT-183`, `BOT-195..BOT-196`)

Five scenarios on reading what the bots did and what they need, including BOT-183 through the capability report and focused checks for failed intake notes and done-request retention.

### BOT-022 | Status says when its index is stale and a rebuild catches up

#### Description
Verify status flags a stale index after a newer run and a rebuild shows that run.

#### Scenario Contract
Prompt: `Show me what my bot did last, and tell me if that answer is out of date.`

Expected signals: the first status shows `index built ...` and a `pb-status` row with `last <first run id> converged`. The read after the needs-you path becomes a file shows a line starting `stale:` that ends with `run bots status --rebuild` and still names the first run. The rebuild prints `bots: rebuilt <index path>: 2 run row(s), 0 item row(s)` and a row with `last <second run id> converged`, with no `stale:` line.

#### Test Execution
> **Feature File:** [BOT-022](status-and-inbox/status-stale-and-rebuild.md)

### BOT-023 | Status and the inbox agree on an open needs-you item

#### Description
Verify text status, JSON status and the inbox all report the parked item under one id.

#### Scenario Contract
Prompt: `What do my bots need from me right now? Give it to me as JSON too.`

Expected signals: the run exits 5 and names an item id. Text status prints a `needs-you` line with that item id ending `see bots inbox` and appends `delivery slack:queued`. The JSON parses and holds the item id. The inbox lists the same id as `open`.

#### Test Execution
> **Feature File:** [BOT-023](status-and-inbox/status-json-open-item.md)

### BOT-195 | Status names a failed intake's last exit

#### Description
Verify status names a loaded intake and its last non-zero exit code.

#### Scenario Contract
Prompt: `Tell me why the loaded ClickUp intake is not running cleanly.`

Expected signals: status prints `note: intake:clickup is loaded and its last run exited with code 4` and the focused test exits 0.

#### Test Execution
> **Feature File:** [BOT-195](status-and-inbox/intake-failure-note.md)

### BOT-196 | Rebuild keeps only the newest done requests

#### Description
Verify status index rebuild retains only the newest done requests within its bound.

#### Scenario Contract
Prompt: `Keep the newest completed requests and preserve anything still in another queue state.`

Expected signals: done requests `rq-b.json` and `rq-c.json` remain. `rq-a.json` is removed. Claimed, seen and quarantine fixtures remain. The focused test exits 0.

#### Test Execution
> **Feature File:** [BOT-196](status-and-inbox/done-request-retention.md)

### BOT-183 | The capability report reads pass only when every listed test passed, fail on a failure and not run otherwise

#### Description
Verify `scripts/capability-report.cjs` joins the shipped catalog to a real vitest report and a cargo log, reads pass, fail and not run as named, exits 1 on a failure and reads every feature as not run with no results.

#### Scenario Contract
Prompt: `Which of my bot features actually have passing tests right now?`

Expected signals: `foundations/capability-report ... pass`, `requests/request-queue ... pass automated 5/5`, `terminal-screen/terminal-screen ... fail`, `features 36: pass 2, fail 1, not run 33` with `report: exit=1`, and `no results: 36 not run of 36`.

#### Test Execution
> **Feature File:** [BOT-183](status-and-inbox/capability-report-rows.md)

---

## 14. CONVERSATIONS (`BOT-026..BOT-034`, `BOT-077..BOT-089`, `BOT-096`, `BOT-105`, `BOT-110..BOT-117`)

32 scenarios on `bots chat`. Eighteen drive the CLI: one message and its transcript, the at-bot address, the parked answer and its scope, the grants on the item, the two proposals, the two channel paths, a fixture conversation sent to a busy bot, a three-turn fixture conversation on each of Telegram, Slack, Signal and WhatsApp through the transport's local stand-in, the reset that keeps memory, the list and search, the delete and prune, and a message queued behind a running one. The rest are conversations an operator holds in the terminal screen: the first send, the working state, a long markdown reply, a reply holding a link, a refused and a failed send, several turns, switching bots, copying a reply, scrolling a long thread, the seeded fixture transcripts and two live bot conversations on a real model.

### BOT-026 | A chat message appends one human and one bot message

#### Description
Verify a chat message appends one human and one bot message.

#### Scenario Contract
Prompt: `Send my bot a message and show me it answered, with the conversation saved.`

Expected signals: `pb-chat › stub done` with `exit=0`, a transcript object carrying `"version":1` and two messages whose `role` values are `human` and `bot`, a line count of `2` and one `pb-chat` record.

#### Test Execution
> **Feature File:** [BOT-026](conversations/chat-appends-one-message.md)

### BOT-027 | An at-bot address routes the message and an unknown bot is refused

#### Description
Verify an at-bot address routes the message and an unknown bot is refused.

#### Scenario Contract
Prompt: `Send this to my other bot, and tell me when I name a bot that does not exist.`

Expected signals: the first send prints `pb-other › stub done` with `exit=0`, the second prints `bots: bot-unknown: pb-missing` with `exit=4`, the transcript holds two messages whose `botId` is `pb-other` and the line count is `2`.

#### Test Execution
> **Feature File:** [BOT-027](conversations/at-bot-routing.md)

### BOT-028 | A parked chat run is answered with scope once and the resume replies

#### Description
Verify a parked chat run is answered with scope once and the resume replies.

#### Scenario Contract
Prompt: `My bot asked me something in chat. Answer it and let it finish, then show me the whole exchange.`

Expected signals: the send exits 5 with `pb-ask › needs you: Keep the parked edit? (item <item id>)` and `bots: answer it with: bots answer <item id> <text>`, the item's `answer.scope` is `once`, the answer prints `resume request <request id> enqueued` with `exit=0`, the drain prints `<request id> ran` and the transcript holds three messages.

#### Test Execution
> **Feature File:** [BOT-028](conversations/park-answer-scope-once.md)

### BOT-029 | A denied scope records a denial and an unsupported scope is refused

#### Description
Verify a denied scope records a denial and an unsupported scope is refused.

#### Scenario Contract
Prompt: `I said no to my bot twice. Show me both refusals were recorded as refusals, and that a scope it does not support is rejected instead of stored.`

Expected signals: the first answer exits 0 and its grant reads `deny`, the `--scope conversation` answer exits 2 with `bots: grant-scope-unsupported` and the item stays open, the bare `no` answer exits 0 and its grant reads `deny`, and both run records carry a `request.grant` object whose scope is `deny`.

#### Test Execution
> **Feature File:** [BOT-029](conversations/scope-deny-and-unsupported.md)

### BOT-030 | The grant rides on the item, on the inbox line and on the resumed run

#### Description
Verify the grant rides on the item, on the inbox line and on the resumed run.

#### Scenario Contract
Prompt: `Before I answer my bot, show me what kind of action it is asking about. Then show me the same thing after I answer.`

Expected signals: the plain inbox line carries the action kind, the rung and `-` for the scope, the JSON row carries a `grants` object with six keys, the copied item lists with `grants` reading `null`, and the resumed run's `request.grant` names the same item id and kind.

#### Test Execution
> **Feature File:** [BOT-030](conversations/grants-on-the-item.md)

### BOT-031 | A remember line becomes a proposal and only confirm appends it

#### Description
Verify a remember line becomes a proposal and only confirm appends it.

#### Scenario Contract
Prompt: `My bot wants to remember something. Show me the proposal, refuse a bad answer, then let me confirm one and reject another.`

Expected signals: the run ends `completed` with exit 0, the inbox lists one `memory-proposal` item under `memory-proposals` with both options, the bad answer exits 4 with `review-answer-invalid`, the confirm appends one entry naming the operator and `bot:pb-ask`, and the reject leaves the entry count unchanged.

#### Test Execution
> **Feature File:** [BOT-031](conversations/memory-proposal-confirm.md)

### BOT-032 | A skill proposal writes a draft and a review item, and a stale target is refused

#### Description
Verify a skill proposal writes a draft and a review item, and a stale target is refused.

#### Scenario Contract
Prompt: `My bot wrote something worth keeping as a skill. Draft it, show me the draft, then refuse it because I changed the file in the meantime.`

Expected signals: the propose exits 0 and prints the proposal folder, `proposal.json` holds six keys with `revisionRead` reading `null`, the inbox lists one `skill-proposal` item under `skill-proposals`, the unknown run id exits 4 with `run-record-missing`, and the answer exits 4 with `proposal-stale` while the item stays open.

#### Test Execution
> **Feature File:** [BOT-032](conversations/skill-proposal-review.md)

### BOT-033 | A link code needs a roster owner, and a terminal chat answers a prompt by number

#### Description
Verify a link code needs a roster owner, and a terminal chat answers a prompt by number.

#### Scenario Contract
Prompt: `Link my terminal chat to my bot, then answer its question with a number and let it finish.`

Expected signals: the send exits 4 with `channel-unlinked`, the first link exits 4 with `channel-roster-missing`, the second link prints six digits, the pending code names the operator as its actor, the prompt prints with numbered choices, the `1` answers the item with the scope `once` and the drain prints one `ran` line.

#### Test Execution
> **Feature File:** [BOT-033](conversations/channel-link-and-reply.md)

### BOT-034 | A chat whose actor left the roster cannot answer an item

#### Description
Verify a chat whose actor left the roster cannot answer an item.

#### Scenario Contract
Prompt: `I removed myself from the channel roster. Show me my chat can no longer answer my bot, and that the bot is still waiting.`

Expected signals: the list prints one owner and one member, the last-owner removal exits 4 with `channel-roster-owner`, the answer prints reply M14 for the operator and exits 0, the item is still open with a null answer and the drain prints no `ran` line.

#### Test Execution
> **Feature File:** [BOT-034](conversations/channel-non-approver.md)

### BOT-077 | The first chat send draws the human turn, the working line and the reply

#### Description
Verify the first chat send draws the human turn, the working line and the reply.

#### Scenario Contract
Prompt: `Send my bot a first message from the screen and show me it answered, then show me the conversation that was saved.`

Expected signals: the composer row `❯   Message pb-chat` before the send. The working line `⠋ pb-chat · working… 0s · Esc to stop` and the pane's title `pb-chat · 0 messages · working` while the send is out. The operator's turn `▎ hello there` with the sender line `  <account> → pb-chat · now`. The reply `● stub done` with `  pb-chat · now`. The pane's title `pb-chat · hello there · 2 messages`. `exit=0` and one transcript object carrying `"version": 1`, `"conversationId": "pb-chat"` and two messages whose `"role"` values are `human` then `bot`.

#### Test Execution
> **Feature File:** [BOT-077](conversations/chat-first-send-and-reply.md)

### BOT-078 | A send out draws the working line and the waiting draft sends once the reply lands

#### Description
Verify a send out draws the working line and the waiting draft sends once the reply lands.

#### Scenario Contract
Prompt: `Send my bot a check and show me it is working while it waits, keep my next line typed meanwhile, and send it once the reply lands.`

Expected signals: the working line draws a spinner frame and `pb-chat · working… 0s · Esc to stop` with the frames stepping every 250 ms and the seconds climbing, the composer's row holds the prompt alone and the status bar swaps its `Enter send` label for `Enter queue` while the send is out, a second `Enter` sends nothing and holds the line on the row above the composer as `  queued · and the release notes`, the reply `● Checked the three merges. All green.` lands whole after about six seconds under the operator's turn `▎ check main` with `  <account> → pb-chat · now` under it, the queued row goes and its line goes out as the second turn the moment that reply lands, the caption on the pane's first row counts `pb-chat · check main · 4 messages` once both exchanges have landed, and the transcript read holds four messages in order.

#### Test Execution
> **Feature File:** [BOT-078](conversations/chat-working-then-reply.md)

### BOT-079 | A long markdown reply draws its blocks, scrolls and rewraps

#### Description
Verify a long markdown reply draws its blocks, scrolls under its markers, searches the line its window hides and rewraps with the hangs kept.

#### Scenario Contract
Prompt: `Ask my bot how the rollout is tracked, then let me read its long answer scrolled and rewrapped.`

Expected signals: the pane's title on its first row, `pb-chat · 0 messages · working`, with the working line `⠋ pb-chat · working… 0s · Esc to stop` under it. The landed title `pb-chat · how is the rollout tracked? · 2 messages`. The operator's turn `▎ how is the rollout tracked?` with `  <account> → pb-chat · now` under it. The reply's heading `● Worker Queue Rollout` with no hash, its bullets on `◦` with the nested one two cells further in, its ordered rows `  1.`, `  2.` and `  3.`, its task rows `  ✓ Shadow mode enabled in staging` and `  ○ Production canary tenants selected`, the code row `  node scripts/queue/drain.js --tenant canary --dry-run`, and the reply's facts line `  pb-chat · now` as the newest row at 120 columns by 44 rows. No notice row above the composer's rule, with `✓ pb-chat done` on the status bar's right end. The 80-column window's first row `  ↑ 3 lines above · PgUp · how is the rollout tracked?`, its last row `  ↓ 12 more lines · Ctrl+O read all` at rest. After one `Up` the same first conversation row stands, the window's last row is `  ↓ Jump to bottom · End` and eleven rows of the conversation sit between the markers. A second `Up` puts one earlier blank row on top and the marker reads `2 lines above`, `PgUp` carries the window to the transcript's top with two blank rows, the operator's turn on the third row and the heading on the sixth, and `End` puts the below marker back. `Ctrl+F` opens the transcript search, whose line reads `  search: runbook · 1 match · Enter jump · Esc close` while the word is typed and `  search: runbook · 1 of 1 · n N match · Esc end search` after `Enter`. Its jump draws the row `  The drain command the runbook ships is the one to use:` in a window that opens on `  ↑ 16 lines above`, with `  ↓ Jump to bottom · End` on the window's last row and no more-lines marker standing, and `Esc` puts the window back at rest on the below marker. The 80-column status bar `Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit`. The wrapped rows `  owns its own gate:`, `      every hour` and `    WORKER_QUEUE_V2` at 60 columns. `exit=0` and a transcript of two messages whose roles are `human` then `bot`.

#### Test Execution
> **Feature File:** [BOT-079](conversations/chat-long-markdown-reply.md)

### BOT-080 | A send to a disabled bot draws the refused run's turn and the send's exit line, and the next send after enable works

#### Description
Verify a send to a disabled bot draws the refused run's turn and the send's exit line, and the next send after enable works.

#### Scenario Contract
Prompt: `Send my bot a message while it is disabled, show me the refusal on the screen, then enable it and show me the next message gets through.`

Expected signals: the working line `⠋ pb-chat · working… 0s · Esc to stop` and the pane's title `pb-chat · 0 messages · working` on the pane's first row while the send is out. The refused run's turn `✗ failed: disabled` with the facts line `  pb-chat · now` under the pane's title `pb-chat · are you there · 2 messages`. The notice row `✗ bots: chat --message exited 1 · Enter sends it again`. The sent line back in the draft as `❯ are you there`, then the composer's words `❯   Message pb-chat` once `Ctrl+U` clears it, with that line kept as the newest history line. `bots: pb-chat no longer disabled` with `exit=0` from the second shell and the same two turns redrawn after `r`. The reply `● stub done` with `  pb-chat · now` under the pane's title `pb-chat · are you there · 4 messages` and the refused send's notice row cleared to a blank row. `exit=0` and one transcript object carrying `"version": 1`, `"conversationId": "pb-chat"` and four messages whose texts are `are you there`, `failed: disabled`, `still there?` and `stub done`.

#### Test Execution
> **Feature File:** [BOT-080](conversations/chat-refused-send.md)

### BOT-081 | A failed chat send draws the failed turn and the notice row, and the resend lands the reply

#### Description
Verify a failed chat send draws the failed turn and the notice row, and the resend lands the reply.

#### Scenario Contract
Prompt: `Send my bot a line, show me the failure on the screen when the run fails, then send the same line again once the executor works and show me both replies were kept.`

Expected signals: the working line `⠋ pb-chat · working… 0s · Esc to stop` and the pane's title `pb-chat · 0 messages · working` on the pane's first row while the send is out. The failed turn `✗ failed: crash` with the facts line `  pb-chat · now` under the pane's title `pb-chat · run the report · 2 messages`. The notice row `✗ bots: chat --message exited 1: partial output · Enter sends it again`. The kept draft `❯ run the report`, the composer's empty input row `❯   Message pb-chat` inside its frame once `Ctrl+U` clears that draft, then the draft `❯ run the report` back after `Up`. The pane's title `pb-chat · run the report · 4 messages` on the pane's first row with the reply `● The report is ready.`, the notice row cleared and `✓ pb-chat done` at the status bar's right end. `exit=0` and one transcript object carrying `"version": 1`, `"conversationId": "pb-chat"` and four messages whose texts are `run the report`, `failed: crash`, `run the report` and `The report is ready.`.

#### Test Execution
> **Feature File:** [BOT-081](conversations/chat-failed-send.md)

### BOT-082 | Several chat turns, the history walk and the clear that keeps its line

#### Description
Verify several chat turns, the history walk and the clear that keeps its line.

#### Scenario Contract
Prompt: `Send my bot a few messages one after another, then use the arrow keys to pull an older one back, correct it, clear a draft without losing it, send a two-line message, and show me the conversation that was saved.`

Expected signals: the pane's title climbs `pb-chat · one · 2 messages`, `pb-chat · one · 4 messages`, `pb-chat · one · 6 messages`, and the third reply pushes the oldest line under the earlier marker `  ↑ 6 lines above · PgUp · one`. The composer recalls `❯ three`, then `❯ two`, then `❯ three` again across `Up`, `Up`, `Down` with nothing sent. The edited send lands `▎ three again` with its sender line `  <account> → pb-chat · now` under the pane's title `pb-chat · one · 8 messages`. `Ctrl+U` falls back to the empty typing row `❯   Message pb-chat` and `Up` brings `❯ spare line` back. The two-line draft draws `❯ first line` over `  second line` and lands as one turn under the pane's title `pb-chat · one · 10 messages` with the marker `  ↑ 18 lines above · PgUp · three`. `Second Ctrl+D quits`, then `exit=0` and `messages=10` with five `human` and five `bot` entries, the ninth carrying `"first line\nsecond line"`.

#### Test Execution
> **Feature File:** [BOT-082](conversations/chat-multi-turn-and-history.md)

### BOT-083 | Switching bots in the chat gives each bot its own conversation

#### Description
Verify switching bots in the chat gives each bot its own conversation.

#### Scenario Contract
Prompt: `Show me each bot's own conversation when I switch between them, and tell me where a line that names another bot goes.`

Expected signals: at the open the pane's title reads `pb-chat · 0 messages` with the composer row `❯   Message pb-chat`. The picker draws the title `choose a bot`, the rows `❯ pb-chat` and `  pb-two` and the note `  The bot you pick is the default bot of its own conversation.` After the pick the pane's title reads `pb-two · 0 messages` with the block heading `pb-two · 2 bots ready`, the line `No run yet` and the send line `send to pb-two`, and the composer row reads `❯   Message pb-two` once it takes the keys back. The turns `▎ hi two` and `● stub done` draw under `pb-two · hi two · 2 messages`, and `▎ hi one` comes back under `pb-chat · hi one · 2 messages` after the switch back. The same title survives `Esc` and `Ctrl+C` in the picker. The draft row `❯ draft kept` draws on `pb-two`, and the addressed turns `▎ @pb-two hi there` and `● stub done` draw under `pb-chat · hi one · 4 messages` with their facts lines naming `pb-two`. Both transcript objects name `"botId"` `pb-chat` for the first two messages and `pb-two` for the addressed pair.

#### Test Execution
> **Feature File:** [BOT-083](conversations/chat-switch-bot.md)

### BOT-084 | A copied reply returns through the composer as text or as one chip

#### Description
Verify a copied reply returns through the composer as text or as one chip.

#### Scenario Contract
Prompt: `Copy a line out of my bot's reply, paste it back into the message box, and send it.`

Expected signals: the reply row `● Run cargo test --locked in the crate folder, then open target/release/bots-ui.` whole on one row. `Copied 78 characters with pbcopy` after the triple click and `pbpaste` printing the reply's own text, its mark left out. `Copied 22 characters with pbcopy` after the double click and `pbpaste` printing the path without the full stop. The composer row `❯ target/release/bots-ui` after the short paste. The chip row `❯ target/release/bots-ui[pasted 12 lines]` and the row `❯ target/release/bots-ui` after one `Backspace`. The working line `⠋ pb-chat · working… 0s · Esc to stop` and the caption on the pane's first row `pb-chat · how do I test it? · 2 messages · working` while the send is out. The human turn `▎ target/release/bots-ui` with the sender line `  <account> → pb-chat · now` and the reply again under the pane's title `pb-chat · how do I test it? · 4 messages`. `exit=0` and four messages, human, bot, human, bot, from the read.

#### Test Execution
> **Feature File:** [BOT-084](conversations/chat-select-and-copy-reply.md)

### BOT-085 | A scrolled conversation keeps its place and Jump to bottom returns

#### Description
Verify a scrolled conversation keeps its place and Jump to bottom returns.

#### Scenario Contract
Prompt: `Scroll back through this long conversation, show me a reply landing without my window jumping, and get me back to the newest line in one key.`

Expected signals: the pane's title `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`, naming the bot, the conversation's own title and the count. `  ↑ 282 lines above · PgUp · Three open questions before tomorrow: do we hold the collaborati…` under ten blank rows, with a blank row and the two newest turns under it: the count of display lines above the window, then the newest operator line above it. Two `PgUp` presses lowering that count to `266` and then `250`, with `  ↓ 1 newer message · Jump to bottom · End` and then `  ↓ 3 newer messages · Jump to bottom · End` on the window's last row under a blank row. The same title reading `40 messages · working` after the send and `41 messages · working` on the poll that brings the sent line in, then `42 messages` with no working word once the reply lands, with no `Esc` pressed while the send is out. The window still on the older turns it was reading across the landing, the jump marker counting `5`. After `Esc` and `End`, the newest rows `▎ ping`, `  <account> → pb-chat · now`, `● new reply while you read` and `  pb-chat · now` ending the window, four blank rows above `  ↑ 282 lines above · PgUp`, and no notice row above the composer. `  ↓ Jump to bottom · End` with no count after one wheel notch. `exit=0` and a transcript of 42 messages whose last two are a `human` `ping` and a `bot` `new reply while you read`.
Focused test signal: `composer_page_keys_scroll_and_keep_the_draft` passes with `exit=0` and confirms `PgUp` and `PgDn` preserve the typed draft and caret.

#### Test Execution
> **Feature File:** [BOT-085](conversations/chat-scroll-and-jump-to-bottom.md)

### BOT-086 | The conversation fixtures render their transcript rows as built

#### Description
Verify the conversation fixtures render their transcript rows as built.

#### Scenario Contract
Prompt: `Seed each conversation fixture the crate ships into my bot's chat, one at a time, and show me the transcript rows each one draws.`

Expected signals: the pane titles `pb-chat · give me the sprint 47 wrap-up before the retro · 6 messages`, `pb-chat · Morning! I picked up the webhook ingest ticket. Can you… · 12 messages`, `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`, `pb-chat · did the nightly build for the payments service finish? · 12 messages` and `pb-chat · how did the release branch hold up overnight? · 6 messages`, and the wide fixture's caption `pb-chat · おはようございます。今日はリリース判定の日なので、まず朝会のメモを共有します 🇯🇵 …` with its count cut at 100 columns. Headings drawn without their hashes, bullets on the sheet's `◦`, task rows on the sheet's `✓` and `○`, the blockquote behind its `▎` bar, the table as aligned columns over a rule and the `---` as a rule. The seven code tags each coloured by its kind with no fence row and no language tag on screen, and `Alt+H` taking the colour off and back on with every character unchanged. The long paragraphs breaking only between words. CJK, the flag, the family emoji, the keycaps and the skin tone each two cells wide with the rows below undrifted and the no-space line broken at forty-six characters a row. `✗ failed: executor exited 1`, `● needs you: Deploy to staging now? (item 20261130T101500Z-1a2b3c4d)` and the fields panel rows `title         did the nightly build for the payments service finish?` and `redacted      deploy-token`. `● (empty reply)` for both replies with nothing to say and the blank rows kept under the whitespace reply. `exit=0` and a transcript of six messages from the last read.

#### Test Execution
> **Feature File:** [BOT-086](conversations/chat-fixture-transcripts-render.md)

### BOT-087 | The first live conversation through the screen

#### Description
Verify the first live conversation through the screen.

#### Scenario Contract
Prompt: `Talk to my bot for real from the screen, show me its answer, and show me the evidence that says which model it called.`

Expected signals: the composer row `❯   Message pb-live` inside its rounded frame, under the pane's title `pb-live · 0 messages`. The pane's title `pb-live · 0 messages · working` and the working line `⠋ pb-live · working… <elapsed> · Esc to stop` while the call is out, with an elapsed count that grows. The operator's turn, then one bot turn opening on `●` with a non-empty first line and the facts line `  pb-live · now`, under the pane's title `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…`, the bot, the title the list read takes from the question and the count, cut where the 80 columns run out. `Second Ctrl+D quits` on the first exit key. `exit=0` on the transcript read with two messages whose `"role"` values are `human` then `bot`. `exit=0` on both state listings, with the identity folder inside each, and one `llmgateway/glm-5.3-flash` line from the route search.

#### Test Execution
> **Feature File:** [BOT-087](conversations/live-bot-first-conversation.md)

### BOT-088 | A live bot draws a markdown reply, the follow-up carries the turn before and the drag copies the code block

#### Description
Verify a live bot draws a markdown reply, the follow-up carries the turn before and the drag copies the code block.

#### Scenario Contract
Prompt: `Chat with my bot for real: ask it for three uses of a terminal UI as a markdown list with a bash example, ask which of those three is the most common, then drag over the code block to copy it.`

Expected signals: the smoke send prints `· pb-live · working…`, the audit line and `pb-live › ` with one sentence, then `exit=0`. The screen opens with `pb-live · Reply with one short sentence: what is a terminal UI? · 2 messages` as the caption on the Chat pane's first row, the conversation's own title among its parts, and the composer in typing mode. The markdown reply draws the three items on the sheet's list glyph and its bash block's `export` and each double-quoted string in their code colours, the one plain block look across one `Alt+H` press and the colours back on the next. The follow-up reply names one of the three uses. The drag leaves `Copied N characters with pbcopy` on the status bar. `Second Ctrl+D quits`, then `exit=0` with `messages=6`, the grep printing `llmgateway/glm-5.3-flash` and the `ls` showing the runs stayed in the world.

#### Test Execution
> **Feature File:** [BOT-088](conversations/live-bot-multi-turn-markdown.md)

### BOT-089 | A failed send's line returns only to the conversation it was sent from

#### Description
Verify a failed send's line goes into no draft of another conversation of the same bot, while the failure is named and the line stays recallable.

#### Scenario Contract
Prompt: `Send my bot a line, switch to another of its conversations while it runs, and show me the failed line does not end up in that other conversation's draft.`

Expected signals: after the switch the caption on the pane's first row reads `pb-chat · 2 messages` over the seeded line `hello side`. After the failure the composer row on `side` reads `❯ Enter to type` at rest or `❯   Message pb-chat` once `Enter` focuses it, never `❯ run the report`. The notice row above the composer names `bots: chat --message exited 1`. `Up` draws `❯ run the report`. `exit=0` for both reads, `pb-chat`'s own conversation holding `run the report` and a bot message whose text starts `failed: `, and `side` holding only its seeded messages.
Focused test signal: `tx_06_a_failed_send_draws_no_resend_key_on_another_conversation` passes, with no resend key on `side` and the key on the originating conversation with its draft.

#### Test Execution
> **Feature File:** [BOT-089](conversations/chat-failed-line-stays-with-its-conversation.md)

### BOT-096 | A chat message to a busy bot waits and is answered once the bot is free

#### Description
Verify a fixture conversation's first line, sent while its bot is inside another run, waits with no reply and no quarantine and gets one answer after the run, and that its second line is answered at once.

#### Scenario Contract
Prompt: `I wrote to my bot while it was still busy with a job. Make sure my message gets one answer when it is free, and nothing is thrown away.`

Expected signals: the first send prints `· pb-chatwait · working…` and `bots: pb-chatwait is busy with another run; your message waits and runs when it is free`, no `pb-chatwait ›` line and `exit=6`. The watched folder holds one request with `"attempts": 0`, `"deferrals": 1` and a `"notBefore"`. The transcript then holds one message, `human`. The drain after the run prints `<request id> ran` with `exit=0`, and the transcript holds `human,bot`. The second send prints `pb-chatwait › <reply>` and `exit=0`, and the transcript holds `human,bot,human,bot`. The quarantine folder lists nothing.

#### Test Execution
> **Feature File:** [BOT-096](conversations/chat-to-busy-bot-waits.md)

### BOT-105 | A markdown link in a reply draws its text and then its target, and the target opens

#### Description
Verify, over a two-turn test conversation, that a markdown link in a reply draws as its text then its target in brackets.

#### Scenario Contract
Prompt: `Show links in a bot reply as readable text with the address beside it.`

Expected signals: both replies draw a row holding `the handbook (https://example.com/docs)`; no row holds `[the handbook]` or `](https://`; the raw transcript keeps the markdown link in both bot turns.

#### Test Execution
> **Feature File:** [BOT-105](conversations/chat-markdown-links.md)


### BOT-110 | A Telegram chat follows its own conversation across three turns

#### Description
Verify a three-line fixture conversation sent through the Telegram transport's local stand-in is stored in one conversation and each later run is handed the earlier lines and their replies.

#### Scenario Contract
Prompt: `I talk to my bot on Telegram. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`

Expected signals: one conversation id per turn, three drains naming `ran`, roles `human,bot,human,bot,human,bot`; stub prompts holding turn 1 in 3 runs and a reply in 2; live replies naming teal and Ada.

#### Test Execution
> **Feature File:** [BOT-110](conversations/telegram-chat-follows-its-history.md)


### BOT-111 | A Slack chat follows its own conversation across three turns

#### Description
Verify the same fixture conversation on Slack, and that a line sent inside a thread is a conversation of its own answered in that thread.

#### Scenario Contract
Prompt: `I talk to my bot on Slack. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`

Expected signals: three answered pairs in the chat, a thread id with `-t`, the thread's delivery `slack:D0STANDIN1#1764104800.000100`, and with the stub a thread prompt holding no chat line.

#### Test Execution
> **Feature File:** [BOT-111](conversations/slack-chat-follows-its-history.md)


### BOT-112 | A Signal chat follows its own conversation across three turns

#### Description
Verify the same fixture conversation on Signal through the transport's local stand-in.

#### Scenario Contract
Prompt: `I talk to my bot on Signal. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`

Expected signals: three answered pairs in one conversation, the stub counts 3 and 2, live replies naming teal and Ada.

#### Test Execution
> **Feature File:** [BOT-112](conversations/signal-chat-follows-its-history.md)


### BOT-113 | A WhatsApp chat follows its own conversation across three turns

#### Description
Verify the same fixture conversation on WhatsApp through the transport's own webhook on a loopback port.

#### Scenario Contract
Prompt: `I talk to my bot on WhatsApp. When I ask a follow-up, it should remember what I said a moment ago in the same chat.`

Expected signals: three answered pairs in one conversation, the stub counts 3 and 2, live replies naming teal and Ada.

#### Test Execution
> **Feature File:** [BOT-113](conversations/whatsapp-chat-follows-its-history.md)


### BOT-114 | A chat reset clears its conversation and keeps the bot's memory

#### Description
Verify `/reset` from a chat and `bots chat --reset` remove only the conversation file, the next message starts fresh, a bot run cannot reset, and the memory file keeps its bytes.

#### Scenario Contract
Prompt: `Clear what I said to my bot in this chat and start over, but keep what it remembers about me.`

Expected signals: `History cleared. Memory kept.`, an empty roles line, `memory unchanged` twice, `child-write-refused` with `exit=2` in a bot run and `removed pb-chat` outside it, and an empty roles line after a reset sent while a run works.

#### Test Execution
> **Feature File:** [BOT-114](conversations/chat-reset-keeps-memory.md)


### BOT-115 | Chat list names each conversation's channel and search finds stored text literally

#### Description
Verify the list prints a channel column and the search is literal, case-insensitive, newest first, under one second and open inside a bot run.

#### Scenario Contract
Prompt: `Which of my bot's chats mentioned the deploy? Show me the lines, from Telegram and from the shell.`

Expected signals: list rows with `cli` and `telegram`, `human hits: 2`, `pattern hits: 0`, `search ms:` under 1000 and the in-run search exiting 0.

#### Test Execution
> **Feature File:** [BOT-115](conversations/chat-list-and-search.md)


### BOT-116 | Chat delete removes one conversation and prune removes only the old ones

#### Description
Verify a prune with a missing or bad day count exits 2 before any remove, a bot run may not prune, the prune removes only old conversations and the delete one named conversation.

#### Scenario Contract
Prompt: `Delete my standup chat with the bot, and clear out any of its conversations older than a month.`

Expected signals: four refusals with `exit=2` and three files left, `removed old-talk`, `removed standup`, and a final list of one row.

#### Test Execution
> **Feature File:** [BOT-116](conversations/chat-delete-and-prune.md)


### BOT-117 | A chat message queued behind a running one sees that run's reply

#### Description
Verify a second line sent while the first line's run works is answered with the first reply in view and its own line last.

#### Scenario Contract
Prompt: `I asked my bot something and sent a follow-up before it answered. The follow-up should be answered knowing the first answer.`

Expected signals: `first run still working`, roles `human,human,bot` then `human,human,bot,bot`, the stub order line `true`, a live second reply naming the first reply's fruit, then two lines sent before any run answered in send order, and a line sent while the bot is busy answered before the later line of its chat.

#### Test Execution
> **Feature File:** [BOT-117](conversations/queued-message-sees-reply-ahead.md)


---

## 15. ROUTINES (`BOT-035..BOT-039`)

Five scenarios on the routine block, the cron slot computed from the current clock, the until check, the fifteen-minute floor and fatigue after ten failures.

### BOT-035 | A routine block renders on the routines verb and its conflicts are refused

#### Description
Verify a routine block renders on the routines verb and its conflicts are refused.

#### Scenario Contract
Prompt: `Show me every routine in this repo with what it does and when it runs, then tell me why these two bots are rejected.`

Expected signals: the empty list exits 0, the valid bot renders one row with its what, its summary, `act` and its until, the JSON object carries all twelve fields and the two conflicts exit 4 with `definition-malformed` naming `routine-trigger-conflict` and `routine-tell-with-targets`.

#### Test Execution
> **Feature File:** [BOT-035](routines/routine-block-renders.md)

### BOT-036 | A cron start fires at the slot computed from the current clock

#### Description
Verify a cron start fires at the slot computed from the current clock.

#### Scenario Contract
Prompt: `Set my bot to run two minutes from now, wait for it, and show me it actually ran. Then show me why a one-minute schedule is rejected.`

Expected signals: the summary names the computed hour and minute, the install holds the job disabled and prints a next-fire line reading `UNKNOWN`, one run record exists after the slot and the one-minute cron is refused `routine-floor-15-minutes` by the checker with exit 1 and by the install with exit 4.

#### Test Execution
> **Feature File:** [BOT-036](routines/cron-start-fires-at-computed-slot.md)

### BOT-037 | An until check sets completed only when it exits zero

#### Description
Verify an until check sets completed only when it exits zero.

#### Scenario Contract
Prompt: `My bot should stop once its summary exists. Run it until that happens, then show me it refuses to run again.`

Expected signals: the first record carries `until.met` false, the second carries true with `untilMetAt` stamped, the routine row reads `completed`, the next run exits 4 with `routine-completed` and the prose-only bot exits 0 and stays enabled and the two malformed bots exit 4 with `definition-malformed` naming their own reason.

#### Test Execution
> **Feature File:** [BOT-037](routines/until-outcome-completes.md)

### BOT-038 | A cron under fifteen minutes is refused by the checker and by the install

#### Description
Verify a cron under fifteen minutes is refused by the checker and by the install.

#### Scenario Contract
Prompt: `Show me the shortest schedule my bot is allowed to have, and that anything faster is rejected before it is installed.`

Expected signals: the checker prints `FAIL: routine-floor-15-minutes` for the five-minute and fourteen-minute bots and exits 1, the installer exits 4 with `routine-floor-15-minutes` for both, the fifteen-minute bot installs with exit 0 and the list holds one row.

#### Test Execution
> **Feature File:** [BOT-038](routines/floor-fifteen-minutes.md)

### BOT-039 | Ten consecutive failures fatigue a bot and one enable brings it back

#### Description
Verify ten consecutive failures fatigue a bot and one enable brings it back.

#### Scenario Contract
Prompt: `My bot keeps failing. Show me it stops after ten tries, then turn it back on and show me it runs again.`

Expected signals: the tenth run sets `switch` to `fatigued` with `failureStreak` reading `10`, the inbox lists the first failure's notice and the tenth run's fatigue item under `pb-fail`, the next run exits 4 with `routine-fatigued`, the enable exits 0 and answers the fatigue item, and the row returns to `enabled` with a zero streak.

#### Test Execution
> **Feature File:** [BOT-039](routines/fatigue-after-ten-failures.md)

---

## 16. ACTIVITY (`BOT-040..BOT-042`)

Three scenarios on the grouped activity view, the JSON inbox fields and the actor on the answer and the record.

### BOT-040 | Activity prints its rows under the seven ids in one fixed order

#### Description
Verify activity prints its rows under the seven ids in one fixed order.

#### Scenario Contract
Prompt: `Show me everything my bots are doing, grouped, and in the same order every time.`

Expected signals: the plain output carries the groups `needs_you`, `done`, `stopped` and `failed` in that order with no `working`, `scheduled` or `recurring` heading, and the JSON output carries the same four groups with `id`, `title` and `rows`, each row carrying `botId`, `identity`, `state`, `at`, `actor`, `runId`, `schedule`, `reason`, `detail` and `progress`.

#### Test Execution
> **Feature File:** [BOT-040](activity/activity-groups-seven-ids.md)

### BOT-041 | The JSON inbox carries eleven fields and hides an answered item until all is asked

#### Description
Verify the JSON inbox carries eleven fields and hides an answered item until all is asked.

#### Scenario Contract
Prompt: `Show me my open questions as JSON, then show me the one I answered, then show me one that timed out.`

Expected signals: the first read carries one row with eleven fields, the second carries no row, the third carries the answered row with its answer, and the fourth carries the copied row reading `expired`.

#### Test Execution
> **Feature File:** [BOT-041](activity/inbox-json-item-fields.md)

### BOT-042 | The actor rides on the run record and the answer names its approver

#### Description
Verify the actor rides on the run record and the answer names its approver.

#### Scenario Contract
Prompt: `Show me who asked for each run and who approved it, and show me a script cannot pretend to be someone else.`

Expected signals: the first record's `actor` is the OS user, the foreign `--as` exits 2 with `bots: --as needs a tty`, the self `--as` exits 0, the resumed record carries `actor` and `answeredBy`, and the activity row prints the actor.

#### Test Execution
> **Feature File:** [BOT-042](activity/actor-on-answer-and-record.md)

---

## 17. TERMINAL SCREEN (`BOT-043..BOT-045`, `BOT-059..BOT-076`, `BOT-090`, `BOT-094..BOT-095`, `BOT-100..BOT-104`, `BOT-120..BOT-130`, `BOT-182`, `BOT-185..BOT-194`, `BOT-199`)

52 scenarios. BOT-043 to BOT-045 cover the `ui` refusal, the inbox pane keys and the drawn key set and run without a tty. BOT-059 to BOT-076 have an operator open `bots-ui` and press the keys: start-up, the welcome forms, the composer, the notice row, tabs, help and the command menu, the detail view, themes, mono and ASCII, markdown, status signals, the mouse, selection and copy, links, small terminals and the phone sizes. BOT-090 checks that a long link costs one OSC 8 pair per row. BOT-094 and BOT-095 are the two real-window checks the operator runs, each with a headless part an agent runner can run, so a run with no display records the window turns `SKIP` and reports the frames it read. BOT-100 to BOT-104 cover the keys that take the operator to what needs them: the next-waiting key and the answer that moves on, the bots column in attention order with its click and keys, the unseen-run mark, the notice that names the item and the footer that leads with the selected row's action. BOT-120 checks the frame itself: the tab strip, the titled panes and the status bar of keys, at two sizes and under mono and ASCII. BOT-121 folds the quiet Activity groups when the list outgrows its pane, BOT-122 draws the compact bots column from 107 columns and BOT-123 lists every defined bot with a never-run bot last. BOT-124 checks the reason and class a failed row names and the weight of a fresh done run, BOT-125 the no-motion switch and BOT-126 the quotes, task items, tables and rules a chat reply draws. BOT-127 checks the compact tiles that tell bots apart, BOT-128 the marker under a reply taller than the transcript, BOT-129 the live follow of a light or dark switch, BOT-130 the stop verb, the working row's progress and the count of what waits elsewhere, BOT-182 the verified release download of `bots ui --download` and BOT-185 the open-transcript chat look read headless from tmux: the framed input, the status line, the one chip on the tab strip, the icons and the ASCII stand-ins. BOT-186 checks that Esc stops the chat's own send, draws it as stopped by you and leaves another bot's run alone and BOT-187 that the working line names the step the send's run reached beside the seconds. BOT-188 checks that plain `bots ui` draws in the current terminal, that a window opens only for a named terminal at a desktop and that a named terminal runs in place inside tmux, without a TTY, over SSH and inside a window it opened and BOT-189 the setup check's font row and its install after a yes. BOT-190 checks the health page `Alt+S` opens, with its calm line and the block a held bot gets and BOT-191 the focus reports that keep a run new and the bell quiet while the operator looks at the screen. BOT-192 checks the span a working run has worked, the `quiet` word of a run whose output stopped and the `Needs a look` of a dead run's leftover child, BOT-193 the command menu's `answer` entries for waiting questions and its first-letters match, BOT-194 the `a ask` key that opens Chat on a failed run with an unsent question and sets a typed draft aside and BOT-199 that the quarantine cause line takes priority over an earlier generic chat warning.

### BOT-043 | The ui verb refuses a missing crate and a missing binary, and the crate is MIT and Apache-2.0

#### Description
Verify the ui verb refuses a missing crate and a missing binary, and the crate is MIT and Apache-2.0.

#### Scenario Contract
Prompt: `Show me what happens when the screen is not built, and prove the crate carries the right licence.`

Expected signals: the first run exits 4 with `ui-unavailable`, the second exits 4 with `ui-not-built` and the build command, the stub run exits with the stub's own code, the licence line reads `license = "MIT AND Apache-2.0"` and the source search finds no copied header.

#### Test Execution
> **Feature File:** [BOT-043](terminal-screen/screen-refuses-without-binary.md)

### BOT-044 | The inbox pane answers with y and n and a closed input writes nothing

#### Description
Verify the inbox pane answers with y and n and a closed input writes nothing.

#### Scenario Contract
Prompt: `Show me that y approves and n refuses, that nothing else refuses, and that closing the screen answers nothing.`

Expected signals: the test passes, the argv log holds `--scope once` and `--scope deny` lines, no other key produces an answer line, and the closed-input case leaves the item open.

#### Test Execution
> **Feature File:** [BOT-044](terminal-screen/inbox-pane-answers.md)

### BOT-045 | Every bound key is drawn in the frame that binds it

#### Description
Verify every bound key is drawn in the frame that binds it.

#### Scenario Contract
Prompt: `Show me every key the screen binds is on the screen, and that the four tabs are there.`

Expected signals: both tests pass, the source search finds the four status bar labels, the `Enter open` label, the seven overlay labels with `n deny` before `y approve once`.

#### Test Execution
> **Feature File:** [BOT-045](terminal-screen/banner-and-overlay.md)

### BOT-059 | Start-up opens on Chat with the composer focused

#### Description
Verify start-up opens on Chat with the composer focused.

#### Scenario Contract
Prompt: `Open the bots screen and show me it starts on Chat with the composer taking what I type, that a message can start with a digit, and that two Ctrl+D presses leave.`

Expected signals: `pb-chat · 1 bot ready`, `No run yet`, `type + Enter`, `Alt+1 2 3`, `?`, `Esc /`, `click` and `Message pb-chat` on the launch frame; the draft `1 2 3 ?` in the composer with the Chat tab still active and no help panel; the `Ctrl+U clear` row in the key list after Ctrl+U and `?`; `Enter to type` in the composer after the second Esc; an unchanged frame after `1`; the screen closing after the second Ctrl+D; an empty transcript.

#### Test Execution
> **Feature File:** [BOT-059](terminal-screen/startup-chat-first.md)

### BOT-060 | The welcome block, the first run page and the bot last chatted with

#### Description
Verify the welcome block, the first run page and the bot last chatted with.

#### Scenario Contract
Prompt: `Show me what the screen says before any bot exists, and that it remembers the bot I talked to last.`

Expected signals: with `--skilled-tree /nonexistent-tree`, Activity, Inbox and Routines show the failed status read instead of `Loading`, and Chat shows the read error instead of `No bots in this repository yet.`; on the normal tree the Chat welcome reads `No bots in this repository yet.` and `Create one with /bots:create.`; the Activity pane draws the page's title `Your AI teammate`, the sentence `No bot in this repository yet.`, the check lines `bots CLI answered the status read`, `status index built` and `bot none installed`, and the setup line `bots setup sets up this repository and its first bot.`; the second visit names `pb-chat · 2 bots ready` with the picker closed; the picker marks `pb-chat` then `pb-two` under the pane title `choose a bot`; the reply `stub done` lands and the third visit reads the pane title `pb-two · 2 messages` with the conversation drawn and no picker.

#### Test Execution
> **Feature File:** [BOT-060](terminal-screen/startup-welcome-and-last-bot.md)

### BOT-061 | The composer edits, stashes and holds a draft without sending it

#### Description
Verify the composer edits, stashes and holds a draft without sending it.

#### Scenario Contract
Prompt: `Show me that the chat composer can write and edit a multi line message, set it aside and get it back, and never send it.`

Expected signals: the composer draws one, two, three and six rows and never seven. The top edge of the composer's frame opens `╭─ pb-chat ─`, ends `stash ─╮` only while the draft is set aside and ends `↑ 1 more line ─╮` for the seventh row. Every edit and put back lands the named word. The pane's caption reads `pb-chat · 0 messages` at every turn. The transcript read prints `"messages": []` with `exit=0`.

#### Test Execution
> **Feature File:** [BOT-061](terminal-screen/composer-editing-and-stash.md)

### BOT-062 | A send out draws the working line and a refusal holds the composer

#### Description
Verify a send out draws the working line and a refusal holds the composer.

#### Scenario Contract
Prompt: `Send my bot a slow question and show me it is working while it waits, then show me what the composer does once the bot is gone.`

Expected signals: the working line draws a spinner frame and `pb-chat · working…` with the elapsed seconds while the composer's row holds the prompt alone and a second Enter sends nothing, the reply `● done after a pause` lands after about eight seconds, the stored conversation holds both turns, and after the drop the refused send keeps the draft while the next poll's read is refused with the notice row reading `✗ pb-chat is not a bot in this repository. · Esc r retry` over `Press b to choose another bot, or run /bots:create.`, and the send's own line, `✗ bots: bot-unknown: pb-chat · Enter sends it again`, passes for the frame before that poll, and at rest the notice row reads `✗ pb-chat is not a bot in this repository. · r retry` while the composer reads `❯ bot-unknown: pb-chat` and the status bar offers no `Enter type`.

#### Test Execution
> **Feature File:** [BOT-062](terminal-screen/composer-held-and-sending.md)

### BOT-063 | The notice row above the composer names a failed send and a failed read

#### Description
Verify the notice row above the composer names a failed send and a failed read.

#### Scenario Contract
Prompt: `Show me why my chat message and my conversation read both failed, on the row above the composer, and which key fixes each one.`

Expected signals: the failed bot turn drawn under the mark `✗` with a text beginning `failed: `, the notice row reading `✗ bots: chat --message exited 1 · Enter sends it again`, the kept line drawn in the draft as `❯ will fail` after each failed send, a second failed turn after that line is sent again, no notice row after the stub's successful send while the status bar reads `✓ pb-chat done`, the failed read's row ending `· r retry` at rest and `· Esc r retry` while typing, and no notice row once the file is readable again.

#### Test Execution
> **Feature File:** [BOT-063](terminal-screen/notice-row.md)

### BOT-064 | Every tab key reaches its tab and a drill returns to its row

#### Description
Verify every tab key reaches its tab and a drill returns to its row.

#### Scenario Contract
Prompt: `Show me that every tab key lands on its tab, that the bar counts what waits, and that a drill into an item brings me back to the row I left.`

Expected signals: the park prints `bots: pb-ask run <run id> is waiting on a decision: item <item id>. See bots inbox.` with `exit=5`. Activity shows the parked run as `needs-you`. The tab bar draws `1 Activity`, `2 Inbox (1)`, `3 Routines` and `4 Chat` as each key lands. `]` and `[` wrap at both ends. The prompt lists `1. ship now`, `2. wait for review`, `3. Deny` and `4. Type an answer…`. The status bar names `↑↓ move` first, then `1-9 pick`, `t type`, `n deny`, `Esc close` and `Ctrl+D exit`. After the prompt closes, the tab bar carries `from Activity` and the status bar holds `Esc back`. The return lands on the same row. The tab bar's right end reads `read 0s ago` again after `r`. `Ctrl+L` redraws the same frame and the draft survives `Alt+2`. The inbox read holds one open item with a null answer.
Focused test signal: `the_label_reads_the_shown_tabs_own_read` passes with `exit=0` and a tab with no successful read has no read age.

#### Test Execution
> **Feature File:** [BOT-064](terminal-screen/tabs-and-navigation.md)

### BOT-065 | The help panel lists the tab you are on and the command menu runs nothing until a confirm line is confirmed

#### Description
Verify the help panel lists the tab you are on and the command menu runs nothing until a confirm line is confirmed.

#### Scenario Contract
Prompt: `Show me the bots screen's help panel and command menu: the key list ? opens on the Chat tab and on the Activity tab, the menu / and Ctrl+P open with its filter and arrows, Esc cancelling a verb's confirm line before it runs, and Ctrl+C asking once before it quits.`

Expected signals: the Chat key list opening on ` Alt+1..4 tabs` with no title row above it, its Chat-only rows `Enter type`, `b bot`, `Home End jump` and `Ctrl+P commands`, the `Typing a message`, `Choosing a bot` and `Command menu` headings reached by paging, the Activity list holding ` ↑↓ select` and ` Enter open` and no Chat row, ` Commands` with `1 of 22` and the filter line ` /`, the same menu on Ctrl+P, the filter line ` /pau` with `1 of 1`, the line ` confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`, its removal on Esc with the menu still open, `Second Ctrl+C quits` at the status bar's right end once, and `screen exit=0` with no pause switch file and an empty `"messages"` array.

#### Test Execution
> **Feature File:** [BOT-065](terminal-screen/help-and-command-menu.md)

### BOT-066 | The d key draws the row's detail three ways and docks the Chat fields

#### Description
Verify the d key draws the row's detail three ways and docks the Chat fields.

#### Scenario Contract
Prompt: `Show me d opens the selected row's detail over the body, that it does nothing once the detail column draws, that a tall narrow list docks four of its lines, and that on Chat it docks the conversation's fields.`

Expected signals: the Activity pane titled `Activity · 1 needs you` on its rule, the heading `Needs you 1` and the pb-ask row with the parked question under its name; the page over the whole body after `d`, titled `pb-ask · 1 needs you` on its rule, the question and `Waiting for your answer · Alt+2 → inbox`, with `d/Esc close` on the status bar; the list back after Esc and after a second `d`; the detail pane beside the list at 110 columns with `d` changing nothing; the dock's rule and its four lines at 90x40, the third reading `Waiting for your answer · Alt+2 → inbox`; the fields panel under the transcript on Chat with its `Detail` line, `conversation` and `default bot` naming `pb-ask`, a `messages` field reading `2` and `answer in` reading `Inbox, Alt+2`; `screen exit=0`; and the inbox read holding one item whose `state` reads `open`.

#### Test Execution
> **Feature File:** [BOT-066](terminal-screen/detail-view.md)

### BOT-067 | Themes and the theme list

#### Description
Verify themes and the theme list.

#### Scenario Contract
Prompt: `Show me the four themes on the real screen, show me a theme name being refused, and let me pick one from the list without relaunching.`

Expected signals: each launch draws its own quiet ink, its own fills and its own amount of colour; the refusal prints `bots-ui: unknown theme: neon (system, dark, light or mono)` and the usage line with `exit=2`; the list draws the title `Theme` over the rows `System`, `Dark`, `Light` and `Mono` with `❯` on the launch theme, and its status bar names `↑↓ preview`, `Enter keep`, `Esc restore` and `Ctrl+D exit`; `Down` repaints the whole screen; `Esc` gives the opening theme back; `Enter` keeps `Light`; `NO_COLOR=1` draws `❯ Mono` alone; the closing reads hold the three sent lines and no checkout change.
Additional expected signal: with Inbox active, `Alt+T` opens the Theme list overlay and closing it leaves Inbox active.

#### Test Execution
> **Feature File:** [BOT-067](terminal-screen/themes-and-theme-list.md)

### BOT-068 | Mono and ASCII sources

#### Description
Verify mono and ASCII sources.

#### Scenario Contract
Prompt: `Show me every way the screen gives up colour and still reads the same, and the mode that swaps its symbols for ASCII.`

Expected signals: the four mono launches each draw the frame with no colour and the list as `Theme` and `❯ Mono`; the piped bytes hold no sequence that sets a colour and no `^[[?1000h`; the empty `NO_COLOR` launch draws colour and the list as `Theme`, `❯ System`, `  Dark`, `  Light` and `  Mono`; the forced mono launch offers `❯ Mono` alone although `--theme dark` named a theme; the `--ascii` frame draws `+` corners and `-` rules on each pane, `^v` for the arrows on the status bar, and `>` marks.

#### Test Execution
> **Feature File:** [BOT-068](terminal-screen/mono-and-ascii-sources.md)

### BOT-069 | A reply's markdown and fenced code draw as structure, and Alt+H drops the code colour

#### Description
Verify a reply's markdown and fenced code draw as structure, and Alt+H drops the code colour.

#### Scenario Contract
Prompt: `Show me how a reply's markdown and code draw on the screen, and prove Alt+H turns the code colour off and back on without changing a character.`

Expected signals: the reply's first row reads `Everything` with no hash, its bullets open on `◦` and never on `-` or `*`, the paragraph draws its words with no star and no backtick, the rust, python and diff blocks draw their runs without a fence character, the untagged block and the table row draw as plain text with their own characters kept, the quoted line opens on the sheet's bar `▎` with no `>` in the row, the link draws its text then its target with no bracket, and the first `Alt+H` leaves every drawn character in its column while the block runs lose their inks, with the second `Alt+H` putting them back.

#### Test Execution
> **Feature File:** [BOT-069](terminal-screen/markdown-and-code-rendering.md)

### BOT-070 | The status bar, the bell and the terminal title

#### Description
Verify the status bar, the bell and the terminal title.

#### Scenario Contract
Prompt: `Show me a run finishing, a copy landing and an item waiting for me, ring when something needs me, and leave my terminal title alone on the way out.`

Expected signals: the title reads `bots` on the launch frame; the status bar's right end reads `✓ pb-chat done` for about five seconds after the reply lands, then goes blank while the tab strip keeps `read <age>`; the toast reads `Copied <n> characters with <tool>`, `Copied 4 characters with pbcopy` for the stub's `done`, for about three seconds; the ask prints `bots: answer it with: bots answer <item id> <text>` and exits 5; within one poll the tab strip reads `2 Inbox (1)` and the status bar names no count, the title reads `! 1 waiting - bots` and one notification named `bots: pb-release asks: Ship the release notes now or wait for review?` posts on iTerm2, WezTerm or Ghostty, or the plain bell rings elsewhere; `Esc` then `Ctrl+C` once reads `Second Ctrl+C quits` for one to two seconds; the second `Ctrl+D`, pressed while the hint stands, closes the screen and the old title comes back; the transcript holds the two turns and the inbox holds one open item.

#### Test Execution
> **Feature File:** [BOT-070](terminal-screen/status-signals-and-bell.md)

### BOT-071 | The wheel moves one step at a time and the terminal keeps its own selection

#### Description
Verify the wheel moves one step at a time and the terminal keeps its own selection.

#### Scenario Contract
Prompt: `Let me scroll my chat and my lists with the wheel, one line at a time, and tell me how I still select and copy text with my terminal.`

Expected signals: the transcript's bottom row naming `Jump to bottom` and `End` once it is scrolled, its top row counting the lines above the cut with `lines above` and `PgUp`, and every row between the two markers holding a line of the conversation. The draft still in the composer after the wheel. The focus mark `❯` walking the two `pb-chat` rows under the `Done 2` heading. The help panel's `Mouse` section with `wheel scroll` and the one native-select row this terminal uses. The `Commands` title's position and the focus mark `❯` moving one entry per notch. The terminal's own selection painted over the dragged cells with no `Copied` line on the status bar, and no `Mouse` section under `--no-mouse` or `TERM=dumb`.

#### Test Execution
> **Feature File:** [BOT-071](terminal-screen/mouse-capture-and-wheel.md)

### BOT-072 | Every mouse click target answers where the pointer names it

#### Description
Verify every mouse click target answers where the pointer names it.

#### Scenario Contract
Prompt: `Show me every thing a mouse click does on the bot screen, and the clicks that do nothing.`

Expected signals: the picker click picks its bot and closes the picker. The `type + Enter`, `?` and `Esc /` clicks focus the composer, open help and open the menu. The tab word and the tab label select their tabs. The composer cell focuses at rest and places the caret while typing, so `hi` with a click and an `X` reads `hXi`. The heading and the blank row select nothing and a menu-open row click changes nothing. The answer click lands `wait for review` and closes the item, leaving the group heading `Closed 1` and the row's end word `answered`. The menu entry click opens `confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`. The `Esc close` click closes the menu. The theme click keeps `Dark`. The marker clicks jump to the top of the transcript and back. The waiting notice draws with no failed mark and no key, so a click on its row sends nothing. The refused notice reads `✗ bots: bot-unknown: pb-gone · Enter sends it again`, whose key click sends the kept line into the same refusal with no turn appended and the draft kept, while at rest the key reads `Enter type` and its click focuses the composer.

#### Test Execution
> **Feature File:** [BOT-072](terminal-screen/mouse-click-targets.md)

### BOT-073 | Every selection the body marks is copied, and the status bar names the path it took

#### Description
Verify every selection the body marks is copied, and the status bar names the path it took.

#### Scenario Contract
Prompt: `Show me selecting and copying text on the bot screen, every path a copy can take, and what the screen says when a copy fails.`

Expected signals: the reversed cells, `Copied 9 characters with pbcopy`, `pbpaste` printing `stub done`, `Copied 4 characters with pbcopy` for the word, the same 9 for the line because the turn's mark stays out of a transcript copy, `Copied 9 characters, sent with OSC 52`, `Copied 9 characters with pbcopy and tmux` with `tmux show-buffer` printing the text, `✗ Copy failed: pbcopy not found`, and no toast at all with nothing selected.

#### Test Execution
> **Feature File:** [BOT-073](terminal-screen/selection-and-copy-paths.md)

### BOT-074 | A modified click opens a reply's link and a missing opener says why

#### Description
Verify a modified click opens a reply's link and a missing opener says why.

#### Scenario Contract
Prompt: `Open the links in my bot's replies with a click, and tell me on the status bar why when nothing opens.`

Expected signals: the reply row `Docs at https://example.com/docs and the file src/app.rs` under the mark `●`. The browser opening `https://example.com/docs` with no status bar line after the modified click. No selection ink and no copy line after the plain click. The link drawn reversed as one word and a `Copied 24 characters with` line after the double-click. No toast after the file path click, and `Open failed: open not found` on macOS or `Open failed: xdg-open not found` elsewhere after the second launch.

#### Test Execution
> **Feature File:** [BOT-074](terminal-screen/link-cmd-click.md)

### BOT-075 | Every size from the floor to a wide desktop draws its own frame

#### Description
Verify every size from the floor to a wide desktop draws its own frame.

#### Scenario Contract
Prompt: `Show me what my screen does when I shrink and grow the terminal, and that what I typed is still there afterwards.`

Expected signals: `Too small · Ctrl+D exit` alone at 23x8 and at 24x7. The three bands with a pane of four text rows at 24x8. The list alone at 60x24 with the status bar drawing whole labels only. The detail pane beside the list at 100x24 with `d` drawing nothing. The bots column under its caption `Bots 1` at 132x30, with `pb-chat` inside it, no state mark after a bot at rest and no `▌` mark and no `┬` tee anywhere. The caption `pb-chat · resize check · 2 messages` on the chat pane's first row with the turns just above the composer and the empty rows above them at 140x40 and at 60x24. The tab strip in its full, right-hand-free, compact and compact bare forms at 140, 55, 40 and 24 columns, with the age of the screen's read at its right end while the form has room for it. `❯ draft survives` in the composer after the resize round trip. `Second Ctrl+D quits and drops the unsent draft to pb-chat` at the right end of the status bar on the first `Ctrl+D`. The transcript read printing the sent line and `stub done` with `exit=0`.

#### Test Execution
> **Feature File:** [BOT-075](terminal-screen/short-and-narrow-terminals.md)

### BOT-076 | The phone sizes dock the detail, bare the composer and say a failed read on the status bar

#### Description
Verify the phone sizes dock the detail, bare the composer and say a failed read on the status bar.

#### Scenario Contract
Prompt: `Show me my screen the way a phone sees it: the docked detail and the answer panel in portrait, the bare composer in landscape, and where the ask and a failed read are said.`

Expected signals: the dock's rule, four detail lines and blank row at 46x36. `Activity · 1 needs you` opening the Activity title and no count on the status bar. The chat caption `pb-chat · hello · 2 messages` on the pane's first row with no rule around the chat pane, the bot, then the conversation's own title taken from its first human line, then the count, with `▎ hello` and `● stub done` above the top edge of the composer's frame. The panel's `  1. ship now`, `  2. wait for review`, `  3. Deny` and `  4. Type an answer…` under one rule at the bottom of the main pane. At 92x12 the eight text rows with the composer as one bare row and `● stub done` in view. `✗ pb-chat is not a bot in this repository.` at the status bar's right end after the failed read. `  Messages from the last successful read stay on screen.` under the turns. `❯ bot-unknown: pb-chat` at rest with no `Enter type` on the status bar. The constants printed with their lines. The item still open in the JSON.

#### Test Execution
> **Feature File:** [BOT-076](terminal-screen/phone-grid.md)

### BOT-090 | A long link costs one OSC 8 pair per row, not one per cell

#### Description
Verify a reply of long links reaches the terminal with one OSC 8 pair per run of link cells, every open closed.

#### Scenario Contract
Prompt: `Show me that a chat reply full of long links does not flood my terminal with link escape bytes.`

Expected signals: the six link rows draw whole in the transcript; the count prints `opens=<n> closes=<n>` with both numbers equal and at least `6`, and `single=0`; `bytes=<b>` stays under `200000`.

#### Test Execution
> **Feature File:** [BOT-090](terminal-screen/link-bytes-per-row.md)

### BOT-094 | The desktop-grade look reads in a real terminal window at the desktop size and both phone grids

#### Description
Verify the desktop-grade look reads in a real terminal window at the desktop size and both phone grids.

#### Scenario Contract
Prompt: `Show me the look in my own terminal window, so I can see the raised panels and the colours for myself, and prove the phone sizes still draw right without opening a window at all.`

Expected signals: `140` and `40` from `tput`. The composer's frame standing on the page, its top edge opening `╭─ pb-chat ─` and its row reading `❯   Message pb-chat`. The selection band the sidebar's shown bot stands on and the one the list's selected row stands on, with the detail column beside the list standing on the page. A grey block from the 24-bit probe with `TERM_PROGRAM` and `COLORTERM` printed beside it. Ten tab switches and a chat scroll with no torn frame and no `?2026`. The dock under its rule at 46x36 and the bare composer row at 92x12. Three headless greps that each print a count of 1 or more with `exit=0`, for the pane's caption at 140x40 and at 46x36 and for the composer row at 92x12. The operator's one line naming the display, the terminal and its version, `TERM_PROGRAM`, true colour, mode 2026 and the date.

#### Test Execution
> **Feature File:** [BOT-094](terminal-screen/real-window-look.md)

### BOT-095 | The seven main screens captured by hand from a real terminal window

#### Description
Verify the seven main screens captured by hand from a real terminal window.

#### Scenario Contract
Prompt: `Take the seven window shots the build skipped, by hand, and show me the seven screens they are pictures of.`

Expected signals: `exit=0` from the build with the world path printed. `run exit=5` with the line that says the run waits on a decision, and `chat exit=0`. A count of 1 or more and `exit=0` from each of the seven greps. `140` and `40` from the two `tput` lines. Seven files named `window-<nn>-<name>.png` under `$SHOTS`, and `7` from the count line. Each picture's rows equal to its text file's rows, and the same seven files in `terminal-screen/desktop/` after the copy.

#### Test Execution
> **Feature File:** [BOT-095](terminal-screen/real-window-captures.md)

### BOT-100 | One key opens the next question that waits, and an answer moves on to the one after

#### Description
Verify `Alt+N` reaches the next waiting question from any tab and wraps, and an answer on a prompt it opened moves on by itself.

#### Scenario Contract
Prompt: `Take me to the next thing that needs me, and after I answer it take me to the one after.`

Expected signals: both parks print `exit=5`; the first `Alt+N` shows the Inbox tab with the prompt naming `pb-ask-a`; the second names `pb-ask-b`; the third names `pb-ask-a` again; after the first `y` lands the prompt names `pb-ask-b` with no key pressed; after the second `y` lands no prompt is open and the status bar reads `nothing waits on you`; the closing inbox read lists no open item.
Additional expected signals: a per-item `half` draft survives moving away and returning and survives closing and reopening the prompt. The Inbox count drops while each answer is pending and does not count it as waiting.

#### Test Execution
> **Feature File:** [BOT-100](terminal-screen/next-waiting-and-advance.md)

### BOT-101 | The bots column puts the bot that needs you first, and a click or Alt+J and Alt+K switch bots

#### Description
Verify the bots column sorts by attention and that a click on a bot line and `Alt+J` and `Alt+K` switch the shown bot.

#### Scenario Contract
Prompt: `Show the bot that needs me at the top of the bots list, and let me switch bots from that list.`

Expected signals: the `pb-alpha` run prints `exit=0` and the park prints `exit=5`. The column's caption on its first row reads `Bots 2` with the `pb-zed` line above the `pb-alpha` line. Each `Alt+J` or `Alt+K` changes the bot the caption on the chat pane's first row names, between `pb-zed` and `pb-alpha`. The click on the `pb-alpha` line makes that caption name `pb-alpha`.

#### Test Execution
> **Feature File:** [BOT-101](terminal-screen/bots-column-attention-order.md)

### BOT-102 | A run that ends while you look elsewhere is marked new until you look at its bot

#### Description
Verify a run that ends while another bot is shown marks its bot `new` and counts on the Activity tab until that bot is shown.

#### Scenario Contract
Prompt: `Tell me which bots finished something since I last looked at them.`

Expected signals: the second shell prints `exit=0`; within one poll the `pb-note` line ends with `new` and the tab strip reads `1 Activity (1)`; once the chat shows `pb-note` the line has no `new` and the tab strip reads `1 Activity` with no count.

#### Test Execution
> **Feature File:** [BOT-102](terminal-screen/unseen-run-mark.md)

### BOT-103 | A notice names the bot and the question that waits, and a failed run posts its own under --bell-failed

#### Description
Verify each new waiting item posts one notice naming its bot and question, and a failed run posts one under `--bell-failed`.

#### Scenario Contract
Prompt: `Tell me which bot needs me and what it asks when a notification comes in, and tell me when a run fails.`

Expected signals: the park prints `exit=5` and the failing run a non-zero exit; the byte count prints `asks=1 failed=1 count=0`.

#### Test Execution
> **Feature File:** [BOT-103](terminal-screen/notices-by-item.md)

### BOT-104 | The footer leads with the key that acts on the selected row and names one exit key

#### Description
Verify the footer leads with `Enter answer` on a needs-you Activity row and `Enter open` on Inbox, and names one exit key.

#### Scenario Contract
Prompt: `Show me in the footer what Enter does on the row I am on.`

Expected signals: at 60x30 the Chat footer keeps `Enter send` and `? every key` before `Esc leave`, and the empty Inbox footer omits `Enter open` and `↑↓ select`; the park prints `exit=5`; on Activity with the needs-you row selected the status bar names `Enter answer` first, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, with no `·` between the pairs; `Enter` opens the prompt for `pb-ask`, and the bar names `Esc close` while the panel stands; on Inbox with a row selected the bar names `Enter open` first, with the same labels after it; the bar is the screen's one bottom row, with no second line under it and no `Ctrl+C exit` drawn.

#### Test Execution
> **Feature File:** [BOT-104](terminal-screen/footer-row-action.md)

### BOT-120 | The screen draws three bands, titled panes and a status bar of keys

#### Description
Verify the screen draws three bands, titled panes and a status bar of keys.

#### Scenario Contract
Prompt: `Show me the screen's frame: where the tabs, the panes and the keys stand, and where the counts went.`

Expected signals: the park prints `exit=5`. Row 0 holds the brand, the tabs with `2 Inbox (1)` and `read <age> ago` at its right end. Row 1 carries `Bots 1`, `╭─ Activity · 1 needs you ─` and `╭─ pb-ask · 1 needs you ─` at 132x30. The last row starts `Enter answer` and holds no `needs you`. At 80x24 the Activity pane stands alone. After `d` the rule reads `pb-ask · 1 needs you`. `Second Ctrl+D quits` at the bar's right end. Under `--ascii` the corners draw `+` and the sides `|`.

#### Test Execution
> **Feature File:** [BOT-120](terminal-screen/crisp-panes.md)

### BOT-121 | The Activity list folds its quiet groups when it outgrows the pane

#### Description
Verify the Activity list folds its quiet groups when it outgrows the pane.

#### Scenario Contract
Prompt: `Keep what needs me on one screen when the activity list gets long.`

Expected signals: the park prints `exit=5` and each finishing run `exit=0`; at 80x12 the list shows `Needs you 1` open and `▸ Done 4` on one line with no `✓` row under it; with the selection on the heading the line reads `❯ Done 4` and the four `✓` rows draw under it; back on the question the heading reads `▸ Done 4` again; at 120x40 `Done 4` draws with no fold mark and its four rows; under `--ascii` the folded heading reads `+ Done 4`.

#### Test Execution
> **Feature File:** [BOT-121](terminal-screen/activity-fold.md)

### BOT-122 | From 107 columns the bots column draws one line per bot beside the detail pane

#### Description
Verify from 107 columns the bots column draws one line per bot beside the detail pane.

#### Scenario Contract
Prompt: `Show me all my bots at a glance on a laptop-width terminal.`

Expected signals: the park prints `exit=5` and the run `exit=0`. At 107x30 row 1 starts `      │ ╭─ Activity` and carries `╭─ asker · 1 needs you ─`. Row 2 starts `   A ●│` with the `A` on the selection band (`[A]` under mono) and row 3 `   N  │`. At 120x30 the same. At 106x30 row 1 starts ` ╭─ Activity` with no six-column pane. At 132x30 row 1 starts `   Bots 2`. After a click on the `N` tile the detail pane's rule names `noter`.

#### Test Execution
> **Feature File:** [BOT-122](terminal-screen/compact-bots-column.md)

### BOT-123 | The bots column lists every defined bot and a bot that never ran stands last

#### Description
Verify the bots column lists every defined bot and a bot that never ran stands last.

#### Scenario Contract
Prompt: `Show me every bot in this repository, even the ones that have not run yet.`

Expected signals: the park prints `exit=5` and the run `exit=0`. Row 1 carries `Bots 3`. The column lists `pb-ask` first, `pb-note` second and `pb-zeta ○` last with `No run yet` on the line under it. Under `--ascii` the last bot reads `pb-zeta .`.

#### Test Execution
> **Feature File:** [BOT-123](terminal-screen/every-defined-bot.md)

### BOT-124 | A failed row names its reason and class, and a fresh done run draws heavier

#### Description
Verify a failed row names its reason and class, and a fresh done run draws heavier.

#### Scenario Contract
Prompt: `Show me which finished runs are new, and why a run failed.`

Expected signals: the first runs print a non-zero exit for pb-fail and `exit=0` for pb-note. The Failed group holds `✗ pb-fail` with the one line `crash · class environment` under it, the reason and class that run's own `failed:` line printed, and no third line. After the second pb-note run the newest `✓ pb-note` row carries the bold sequence on its glyph and name in `capture-pane -e`. After `Alt+J` shows pb-note its glyph drops that bold while its name keeps only the weight the selection band gives every selected row.

#### Test Execution
> **Feature File:** [BOT-124](terminal-screen/failed-reason-and-fresh-done.md)

### BOT-125 | The no-motion switch holds the working mark still

#### Description
Verify the no-motion switch holds the working mark still.

#### Scenario Contract
Prompt: `Stop the working spinner from animating.`

Expected signals: under `--no-motion` both reads of the working line start `◑ pb-chat · working…`. Under `BOTS_NO_MOTION=1` the same. With neither the two reads show different spinner frames from `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`.

#### Test Execution
> **Feature File:** [BOT-125](terminal-screen/no-motion.md)

### BOT-126 | A chat reply draws quotes, task items, tables and rules as structure

#### Description
Verify a chat reply draws quotes, task items, tables and rules as structure.

#### Scenario Contract
Prompt: `Send my bot a question and show me its table and checklist laid out properly.`

Expected signals: the reply draws `Percentile  Legacy worker  Queue v2`, a line of `─` under it, `p50         120 ms         96 ms` and `p99         980 ms         890 ms`, with no `|` on those rows; `▎ Fewer handoffs, smaller diffs.`; `✓ Shadow mode enabled` and `○ Canary tenants selected`; a `---` line draws as a rule across the reply; under `--ascii` the quote reads `| Fewer handoffs, smaller diffs.` and the task marks are `+` and `.`.

#### Test Execution
> **Feature File:** [BOT-126](terminal-screen/markdown-structure.md)

### BOT-127 | A compact tile names its bot by the shortest leading part no other bot shares

#### Description
Verify a compact tile names its bot by the shortest leading part no other bot shares.

#### Scenario Contract
Prompt: `Show me which bot is which in the narrow bots column.`

Expected signals: the compact column holds five bot lines whose tiles read `PA`, `PB`, `A1`, `A2` and `D`, one per line in some order; every line keeps its state glyph `○` in the column's last inner cell; no two lines read the same tile.

#### Test Execution
> **Feature File:** [BOT-127](terminal-screen/compact-tile-prefix.md)

### BOT-128 | A reply taller than the transcript says how much of it is below

#### Description
Verify a reply taller than the transcript says how much of it is below.

#### Scenario Contract
Prompt: `Show me when a long reply does not fit on screen.`

Expected signals: after the reply lands the transcript shows `tall line 01`; the row right after the last shown `tall line` reads `↓ <n> more lines · Ctrl+O read all` where `<n>` is forty less the lines shown; after `Ctrl+O` and `End` the viewer shows `tall line 40`; a short reply sent next draws no such marker.

#### Test Execution
> **Feature File:** [BOT-128](terminal-screen/more-below-marker.md)

### BOT-129 | The screen follows a light or dark switch of the terminal while keys pass through whole

#### Description
Verify the screen follows a light or dark switch of the terminal while keys pass through whole.

#### Scenario Contract
Prompt: `Make the bots screen follow my terminal when it switches between light and dark.`

Expected signals: turn 1: `stdin.txt` names a terminal other than `ctty.txt`, `light.txt` differs from `before.txt` in its colour sequences one second after the light report, `dark.txt` holds the colour sequences of `before.txt` again, the composer reads `abcdefghi` after the light report and `abcdefghijkl` after the dark one, no row holds `997` or `[?`, the widest row of `wide.txt` is 119 cells after the resize, the pane less the frame's one blank page column, and the log holds `ESC[?2031h` and a later `ESC[?2031l`; turn 2 under `--theme dark`: the two reads are identical apart from the `read <age> ago` label, the log holds no `ESC[?2031h`, `stdin.txt` names a terminal other than `ctty.txt` too and the screen quits on `Ctrl+D`; turn 3 with no report sent: two reads taken five seconds apart are identical apart from that label, and the log holds `ESC]11;?` exactly once.

#### Test Execution
> **Feature File:** [BOT-129](terminal-screen/theme-follow.md)

### BOT-130 | The command menu stops a run, a working row says what it is doing, and waits elsewhere are counted

#### Description
Verify the command menu stops a run, a working row says what it is doing, and waits elsewhere are counted.

#### Scenario Contract
Prompt: `Stop my slow bot from the screen and show me what it is doing and what waits in my other repositories.`

Expected signals: the Activity tab's working row for `pb-slow` has a second line reading `no output yet` or starting `last ` and ending in `B`, `KB` or `MB`; the tab strip's right end reads `1 waiting elsewhere`; the command menu lists `stop` right after `run` with `bots stop -- pb-slow`; `Enter` draws `confirm  Send bots stop -- pb-slow?`; after `y` the run leaves Working and lands in Failed with the reason `stopped-by-operator`, the runtime's record of an operator stop (BOT-145).

#### Test Execution
> **Feature File:** [BOT-130](terminal-screen/run-progress-elsewhere-and-stop.md)


### BOT-182 | bots ui --download installs a verified release binary after a typed yes, and refuses a tampered one with nothing installed

#### Description
Verify `bots ui --download` reads a typed yes at a pseudo-terminal, installs the binary only when its SHA-256 matches the release manifest, the contract matches and `gh attestation verify` passes, refuses a failed attestation and a missing gh, refuses a tampered binary with nothing written and refuses without a terminal.

#### Scenario Contract
Prompt: `Get me the terminal screen without installing Rust.`

Expected signals: `bots: bots-ui 0.1.0 (contract 1, <target>) verified sha256 <hex>, installed at <path>`, `gh called with: attestation verify <private copy>/... --repo ... --signer-workflow .../bots-ui-release.yml --source-ref refs/heads/main`, `installed: bots-ui 0.1.0 contract 1`, `bots: ui-checksum-mismatch` with `skilled2 target: absent`, `bots: ui-attestation-failed` and `bots: ui-attestation-unavailable` each with an absent target, and `bots: ui-download-needs-terminal` with exit 4.

#### Test Execution
> **Feature File:** [BOT-182](terminal-screen/ui-download-verified-release.md)

### BOT-185 | The chat draws as an open transcript with a framed input, a status line and one chip on the tab strip

#### Description
Verify the chat tab draws with no box, a bar before your line and a dot before a reply, a rounded input frame naming the bot with a status line naming the branch and the count, the tab strip and the key row with no fill but the active tab's chip, the keys dropping below width 90, a ten-line draft held to six rows, icons only under `--nerd-font` and plain ASCII under `--ascii`.

#### Scenario Contract
Prompt: `Show me the chat screen and prove it looks like the agent apps: no boxes, a framed input and a status line.`

Expected signals: `found: look answer`, `▎` before `hello look` and `●` before `look answer`, `╭─ pb-look`, a status row holding `main`, `2 messages` and `Enter send` at 132x30 and no `Enter` at 80x24, `box corners: 0`, `row 1 fills: 1` before ` 4 Chat `, `last row fills: 0`, `↑ 4 more lines` with `draft rows shown: 6`, `bot icon: 1  branch icon: 1` under `--nerd-font`, and under `--ascii` the marks `|` and `+`, `+- pb-look` and `non-ascii cells: 0`.

#### Test Execution
> **Feature File:** [BOT-185](terminal-screen/claude-code-look.md)

### BOT-186 | Esc stops the chat's own send, draws it as stopped by you and leaves another bot's run alone

#### Description
Verify Esc on a chat send that is out stops that send's run, the working line reads `stopping…` with no stop key, a second Esc does nothing, the turn reads `stopped by you` behind the stopped mark, the line does not come back into the input, the run record says `stopped-by-operator` and another bot's run goes on.

#### Scenario Contract
Prompt: `Stop the bot's answer while it is still working and show me it stopped only that run.`

Expected signals: `found: Esc to stop`, `pb-stop · stopping…` with `stop key left: 0`, `found: stopped by you` and `found: Enter send`, `⊘ stopped by you`, `Message pb-stop`, `Esc leave`, `raw failure rows: 0`, `stopped-by-operator` on the `pb-stop` status row, and in the stub variant `other run alive: yes`.

#### Test Execution
> **Feature File:** [BOT-186](terminal-screen/chat-stop-send.md)

### BOT-187 | The chat's working line names the step its run reached beside the seconds

#### Description
Verify the working line reads the bot, the step, the seconds and the stop key while a send is out, that the step follows the run's event types in the stub variant and stays on `working` for a plain-text log, and that no progress line reaches a notice or the transcript.

#### Scenario Contract
Prompt: `Show me what the bot is doing while it works on my message.`

Expected signals: every working row reads `pb-step · <step>… <n>s · Esc to stop` with rising seconds, `steps seen:` holding `starting`, `writing` and `finishing` in order in the stub variant and `working,` in the external variant, the reply in the final frame and `progress rows: 0`.

#### Test Execution
> **Feature File:** [BOT-187](terminal-screen/chat-send-progress.md)

---

### BOT-188 | bots ui draws in the current terminal and opens a window only for a named terminal

#### Description
Verify plain `bots ui` runs the screen in the current terminal at a desktop TTY, a named terminal runs in place without a TTY, over SSH and inside a window it opened, `--terminal here` runs in place, `--nerd-font` reaches the screen, an unknown `--terminal` is refused, and a named terminal that is not installed exits 2 naming the terminals found.

#### Scenario Contract
Prompt: `Open the bots screen in the terminal I am in, and in a new window only when I name a terminal, never in tmux or over SSH.`

Expected signals: `default: exit=7` with `--nerd-font` passed, `no tty: exit=7`, `here+nerd: exit=7` with `--nerd-font` passed, `unknown: exit=2` with `--terminal takes ghostty, wezterm, kitty, terminal, here`, `ssh: exit=7`, `marker: exit=7`, and `missing: exit=2` with `ui-terminal-missing: kitty is not installed; found`.

#### Test Execution
> **Feature File:** [BOT-188](terminal-screen/ui-own-window.md)

---

### BOT-189 | The setup check names JetBrainsMono Nerd Font and offers its install only after a yes

#### Description
Verify `bots setup --check --json` carries a `font` row that passes with a JetBrainsMono Nerd Font file in the home font folder and reads missing with the brew cask command without one, and that setup with no TTY shows the command and installs nothing.

#### Scenario Contract
Prompt: `Tell me if the font the bots screen needs is missing, and how to get it.`

Expected signals: `without: missing brew install --cask font-jetbrains-mono-nerd-font`, `with: done`, `setup: exit=4` with the brew command and `setup-needs-tty: nothing changed`, and `fonts after setup: 0`.

#### Test Execution
> **Feature File:** [BOT-189](terminal-screen/setup-font-row.md)

### BOT-190 | Alt+S opens a health page that names what each bot needs and reads calm when nothing does

#### Description
Verify `Alt+S` and the command menu's `Alt+S health` entry open a health page that reads `Nothing needs a look.` while no bot needs a look, a bot that has never run included, gives a held bot a block naming its state word and its holder, and closes on Esc and `Alt+S`.

#### Scenario Contract
Prompt: `Show me what my bots need from me, and tell me when nothing does.`

Expected signals: the first page draws the title `Health` and the one line `Nothing needs a look.`, and the park's last line of output names the item id, with `exit=5` on the line after it. The second page draws `pb-ask · held` and under it `held by <item id>` with the id the park printed, and no line for `pb-chat`. Each close leaves the page gone and the screen open.

#### Test Execution
> **Feature File:** [BOT-190](terminal-screen/health-page.md)

### BOT-191 | The screen keeps a run new while you look away, and rings only when you are not looking

#### Description
Verify the screen asks its terminal for focus reports, keeps the shown bot's run `new` while its tmux pane has lost the focus, posts no notice while the pane is focused and one while it is not, and turns the reports off when it exits.

#### Scenario Contract
Prompt: `Only ping me about my bots when I'm not already looking at the screen, and don't mark things seen while I'm away.`

Expected signals: the `pb-note` run prints `exit=0`, and with the second pane focused the `pb-note` line ends with `new` and the tab strip reads `1 Activity (1)`. Once the screen's pane is focused both clear. Both parks print `exit=5`. The count prints `focus-on=1 focus-off=1 asks-a=0 asks-b=1`.

#### Test Execution
> **Feature File:** [BOT-191](terminal-screen/focus-aware-bell-and-seen.md)

### BOT-192 | A working run says how long it worked, a quiet run says so, and a held bot shows its age

#### Description
Verify a working run's Activity row and bots-column entry state the span it has worked, a run whose log has been still past five minutes leads its progress line with `quiet <span>`, and a run that died while its executor child holds the bot reads `Needs a look` with the run's age on its name line.

#### Scenario Contract
Prompt: `Tell me how long each run has worked, whether one has gone quiet, and which one still holds its bot after it died.`

Expected signals: the bots column draws `◑ Working 43m` under `pb-work` and `◑ Needs a look` under `pb-held`, whose name line carries `43m`. The Activity title reads `Activity · 2 working`. `pb-work`'s row ends `43m` with `quiet 6m · last output · 2.0 KB` under it, and `pb-held`'s row ends `43m` with a second line starting `leftover-child · child pid <pid> of a run` and cut by `…`. The detail pane reads `<bot> · working` over `working · 43m`. Two `Ctrl+D` presses leave the screen.

#### Test Execution
> **Feature File:** [BOT-192](terminal-screen/working-run-age-and-quiet-reason.md)

### BOT-193 | The command menu offers each waiting question as an answer entry and finds a key by its first letters

#### Description
Verify a waiting item draws in the command menu as `answer` beside `<bot>: <question>`, after the commands and before the keys, that choosing the entry lands on the Inbox prompt `Alt+N` opens with nothing sent, and that typing `nw` lists the answer above `Alt+N next waiting`, whose matched letters draw bold, with `Enter` armed only once an arrow picks the row.

#### Scenario Contract
Prompt: `Show me which question my bot is waiting on, and let me pick it from the command menu instead of pressing Alt+N until I reach it.`

Expected signals: the `answer` row reads `pb-digest: Can you unwrap it?` directly under `bot` with `go to pb-digest on the Chat tab` and directly over `? help` with `Open this list of keys for the tab you are on`. `/answer` leaves `1 of 1` and an armed `❯ answer`. `Enter` lands on `2 Inbox (1)` with the prompt `Permission needed  pb-digest · <age>` and `Can you unwrap it?`. `Alt+N` opens the same prompt and the inbox line still starts `open`. `/nw` lists `answer` above `Alt+N next waiting` with `1 of 2`, the `n` of `next` and the `w` of `waiting` opening `\x1b[1m`, and `Enter` changes nothing. Two `Down` presses mark `Alt+N next waiting` under `2 of 2`, and `Enter` opens the same prompt.

#### Test Execution
> **Feature File:** [BOT-193](terminal-screen/menu-answer-entries-and-initials.md)

### BOT-194 | A failed run offers `a ask` and opens Chat with an unsent question, setting a typed draft aside

#### Description
Verify that on a failed run of a chat bot the footer draws `a ask`, that `a` opens Chat on that bot with `Run <run id> failed: crash (environment). What went wrong?` in typing mode, and that a typed draft is set aside by the rule `Ctrl+S` uses rather than overwritten, with a second press leaving the composer as it stands.

#### Scenario Contract
Prompt: `A bot run failed. Let me ask it what went wrong without losing the line I was typing.`

Expected signals: the run prints `bots: pb-fail run <run id> failed: crash (class environment)` and `exit=1`. The first footer line names `a ask` on the Chat tab at rest and on the Inbox tab with the `pb-fail` notice selected. `a` opens the Chat pane titled `pb-fail · 0 messages` with `Run <run id> failed: crash (environment). What went wrong?` in the composer, `stash` on its top edge and `Your draft is set aside; Ctrl+S brings it back` at the status bar's right end. `Ctrl+S` puts `half a line` back. A second `a` leaves it there and says `The composer holds a draft and a set-aside one, so the question was not written`.

#### Test Execution
> **Feature File:** [BOT-194](terminal-screen/failed-run-ask-draft.md)

### BOT-199 | The chat notice prefers the quarantine cause

#### Description
Verify the quarantine cause line wins over an earlier generic warning in the chat notice.

#### Scenario Contract
Prompt: `Show the reason my chat request was quarantined.`

Expected signals: the selected line reads `bots: abc123 quarantined: target-mismatch` and the focused test exits 0.

#### Test Execution
> **Feature File:** [BOT-199](terminal-screen/quarantine-cause-line.md)

---

## 18. WORKING PLACE (`BOT-046..BOT-047`)

Two scenarios on the working-place line the prompt carries and the branch and tree status prints.

### BOT-046 | The prompt names the working place, its branch and the run folder

#### Description
Verify the prompt names the working place, its branch and the run folder.

#### Scenario Contract
Prompt: `Show me what my bot is told about where it works, for a shared run, a worktree run and a detached checkout.`

Expected signals: the shared line names the checkout and its branch, the worktree line names the tree, the detached line carries no branch clause, and each record's `evidence.branch` matches its line.

#### Test Execution
> **Feature File:** [BOT-046](working-place/working-place-line.md)

### BOT-047 | Status prints the branch and the worktree the last run recorded

#### Description
Verify status prints the branch and the worktree the last run recorded.

#### Scenario Contract
Prompt: `Show me which branch and which tree each of my bots last ran on, including the one that never ran.`

Expected signals: the shared row carries `branch <name>`, the worktree row carries `worktree <path>`, every JSON row carries both keys as a string or null, the row whose run was refused carries neither part and the index reports schema version `2`.

#### Test Execution
> **Feature File:** [BOT-047](working-place/status-branch-and-worktree.md)

---

## 19. MEMORY (`BOT-048..BOT-050`)

Three scenarios on `remember`, the injected memory block and the file bounds.

### BOT-048 | Remember appends one line, lists it and forgets it by id

#### Description
Verify remember appends one line, lists it and forgets it by id.

#### Scenario Contract
Prompt: `Remember two things for me, show me the list, then forget the first one and show me the list again.`

Expected signals: each append prints its 1-based index, the list prints both entries with their 8-hex ids and the file path with counts, the JSON object carries seven keys and an `id` on each entry, the forget by id prints the removed entry's id, the number and the unknown id each exit 2 and the second list holds no entry.

#### Test Execution
> **Feature File:** [BOT-048](memory/remember-appends-and-lists.md)

### BOT-049 | The memory block reaches the prompt and a false flag keeps it out

#### Description
Verify the memory block reaches the prompt and a false flag keeps it out.

#### Scenario Contract
Prompt: `Show me my notes reaching my bot, then show me a bot that is told to ignore them.`

Expected signals: the first prompt carries two `<memory file="...">` blocks with the shared one first, the second carries none, the third exits 4 with `memory-invalid`, and the fourth carries the shared block alone.

#### Test Execution
> **Feature File:** [BOT-049](memory/memory-block-injected.md)

### BOT-050 | The memory file refuses a sixty-first entry, a long text and an unsafe bot id

#### Description
Verify the memory file refuses a sixty-first entry, a long text and an unsafe bot id.

#### Scenario Contract
Prompt: `Fill my notes to the limit, show me the next one is refused, and show me the file is private.`

Expected signals: the append past the bound exits 4 with `memory-full` naming the path and both counts and the forget command that frees a line, the two checksums match, the long text exits 2 with `memory-entry-too-long`, the folder reads `700` and the file `600`, and the unsafe id is refused `bot-id-invalid` with exit 2.

#### Test Execution
> **Feature File:** [BOT-050](memory/memory-bound-refuses.md)

---

## 20. APPS (`BOT-051..BOT-052`)

Two scenarios on the apps filter and an unknown server name.

### BOT-051 | A bot's apps filter the run's utcp config and reach the child

#### Description
Verify a bot's apps filter the run's utcp config and reach the child.

#### Scenario Contract
Prompt: `Show me my bot only gets the two servers it asked for, and show me the file it actually reads.`

Expected signals: the first run's filtered config holds two templates, its record carries the two names and its environment names the filtered path, and the second run's filtered config holds none and its record carries an empty list.

#### Test Execution
> **Feature File:** [BOT-051](apps/apps-filter-utcp-config.md)

### BOT-052 | An unknown app name is refused by name and the checker fails on it

#### Description
Verify an unknown app name is refused by name and the checker fails on it.

#### Scenario Contract
Prompt: `I typed the server names wrong. Show me every name you cannot find, and show me the checker catches it before the bot runs.`

Expected signals: the first run exits 4 with both unknown names in the detail, the checker prints one `FAIL:` line naming `apps-unknown-server` and exits 1, both malformed bots exit 4 with `apps-invalid`, and the shared bot exits 4 with `apps-unenforceable`.

#### Test Execution
> **Feature File:** [BOT-052](apps/apps-unknown-server.md)

---

## 21. VAULT (`BOT-053..BOT-055`)

Three scenarios on `secret set`, the secret reaching the child and the redaction of a printed secret.

### BOT-053 | Secret set reads stdin, list prints no value and forget is idempotent

#### Description
Verify secret set reads stdin, list prints no value and forget is idempotent.

#### Scenario Contract
Prompt: `Store a token for me, show me the list without showing the token, then remove it twice.`

Expected signals: the store exits 0, the list names the entry and prints no value, the argument form exits 2, the empty value exits 2 with `secret-empty`, both forgets exit 0 and the closed stdin exits 2 with `secret-no-input`.

#### Test Execution
> **Feature File:** [BOT-053](vault/secret-set-and-list.md)

### BOT-054 | A named secret reaches the child environment and the record names it

#### Description
Verify a named secret reaches the child environment and the record names it.

#### Scenario Contract
Prompt: `Give my bot its token, show me it arrived, and show me the record names the token without holding it.`

Expected signals: the first run exits 0, the receipt carries `SKILLED_BOT_SECRET_PB_TOKEN` with the value, the record's `posture.secretsUsed` reads `["pb-token"]`, the absent name exits 4 with `secret-unknown` and the malformed name is refused `secret-name-invalid`.

#### Test Execution
> **Feature File:** [BOT-054](vault/secret-reaches-child.md)

### BOT-055 | A secret printed by the child is redacted and the run is not delivered

#### Description
Verify a secret printed by the child is redacted and the run is not delivered.

#### Scenario Contract
Prompt: `My bot printed its token by accident. Show me the log is cleaned, the run is held, and a token in the bot file is refused.`

Expected signals: the log line reads the redaction marker rather than the value, the record carries `secret-in-output`, the delivery is withheld, and the second run exits 4 with `body-secret`.

#### Test Execution
> **Feature File:** [BOT-055](vault/secret-in-output-redacted.md)

---

## 22. SKILLS (`BOT-056..BOT-057`)

Two scenarios on the skill block and the two byte caps.

### BOT-056 | A named skill's body reaches the prompt inside its own block

#### Description
Verify a named skill's body reaches the prompt inside its own block.

#### Scenario Contract
Prompt: `Give my bot the notes skill, show me the body arrived in its own block, and show me a missing skill is refused.`

Expected signals: the prompt carries one `<skill_content name="pb-notes">` block holding the body, the block sits after the memory block and before the standing body, the missing name exits 4 with `skill-unknown`, and the checker prints one `FAIL:` line naming it.

#### Test Execution
> **Feature File:** [BOT-056](skills/skills-list-injects-body.md)

### BOT-057 | Both byte caps refuse before the prompt is built

#### Description
Verify both byte caps refuse before the prompt is built.

#### Scenario Contract
Prompt: `Show me the skill size caps refusing, tell me which skill crossed the list cap, and show me a duplicate name refused.`

Expected signals: the body at 16,384 bytes runs, the body at 16,385 bytes exits 4 with `skill-too-large`, the list at 20,481 bytes exits 4 with `skills-over-budget` naming `pb-sum-b`, the duplicate exits 4 with `definition-malformed` and the detail `skills-duplicate`, the bad name exits 4 with `definition-malformed` and the detail `skills-name-invalid`, and the checker prints one `FAIL: skills-too-large` line and one `FAIL: skills-over-budget` line.

#### Test Execution
> **Feature File:** [BOT-057](skills/skills-over-budget.md)

---

## 23. CHANNELS (`BOT-058`, `BOT-184`)

Two scenarios: the durable send queue, the `unknown` state and the channel list, with the listener line the list prints, and the step sheet `bots channel setup` prints without inline code marks.

### BOT-058 | A queued send is written before the I/O and an unknown send is never retried

#### Description
Verify a queued send is written before the I/O and an unknown send is never retried.

#### Scenario Contract
Prompt: `Show me a send that lands in the queue first, show me an uncertain send is never retried, and show me the queue depth in the channel list.`

Expected signals: one file in `queue/`, the entry holding `unknown`, the stand-in's request log holding one line after two drain passes, the `signal` line of `channel list` holding a `1` and a `listener signal down` line under it, no token value anywhere under `queue/` and `DELIVERY_CHANNELS` holding five names.

#### Test Execution
> **Feature File:** [BOT-058](channels/queue-unknown-not-retried.md)

### BOT-184 | Channel setup prints its step sheet without inline code marks

#### Description
Verify channel setup prints the sheet's manual steps with the BotFather address bare and no backtick, and writes nothing when the first prompt gets no answer.

#### Scenario Contract
Prompt: `Set up Telegram for my bots and show me the steps I have to do myself.`

Expected signals: the shipped sheet holding the address in backticks, the printed first step reading `1. Open BotFather at https://t.me/BotFather and send /newbot.`, no backtick in the printed output, the token prompt after the four steps and no channel config under the state root.

#### Test Execution
> **Feature File:** [BOT-184](channels/setup-sheet-prints-plain.md)

---
## 24. RUN CONTROL (`BOT-140..BOT-155`)

Sixteen scenarios on controlling and recovering runs: a provider outage that waits, a postcheck that decides the run, a no-update answer that sends nothing, an orphaned claim judged by its dispatch evidence, a resumed run that reopens its harness session, `bots stop`, drain lanes, the stall watchdog and live progress, a routine that continues to its count, `bots activity --explain`, `bots runs show`, the count of items waiting in other repositories, the screen's failed-run bell the notice a chat sender gets when the bot is busy, the opt-in recovery of an interrupted request, and a dead run's child that still works shown in `bots activity` and ended by `bots stop`. Each runs once with the stub executor and once with `VARIANT=external` on pi GLM 5.3 Flash, and BOT-140 and BOT-153 carry a scripted test conversation.

### BOT-140 | A run refused by its model provider waits for the provider instead of failing

#### Description
Verify a provider refusal makes the request wait at least ten minutes with no attempt counted, that the record names the cause, and that a chat sender is told the message waits.

#### Scenario Contract
Prompt: `My bot hit its usage limit overnight. Do not throw the work away, wait for the provider and tell me.`

Expected signals: stub: `<request id> deferred`, the request with `"waitCause": "provider-unavailable"`, `"attempts": 0` and a not-before time ten minutes on, a record `provider-unavailable | environment | usage limit`, and the chat notice; external: `<request id> ran` and a `converged` record.

#### Test Execution
> **Feature File:** [BOT-140](run-control/provider-outage-waits.md)

### BOT-141 | A bot's postcheck turns a clean run into a failed one when the check fails

#### Description
Verify a failing postcheck fails a clean run with `postcheck-failed` and class `author`, and a passing one leaves it completed.

#### Scenario Contract
Prompt: `Only call my bot's run done when its check passes.`

Expected signals: `failed: postcheck-failed (class author)` with exit 1 for the first, `completed` with exit 0 for the second, and the records to match.

#### Test Execution
> **Feature File:** [BOT-141](run-control/postcheck-decides-the-run.md)

### BOT-142 | A run that answers with the no-update marker is recorded as no update and delivers nothing

#### Description
Verify a `[NO-UPDATE]` answer completes the run, records `noUpdate` and shows in the run detail and the explain line.

#### Scenario Contract
Prompt: `If my bot has nothing new, it should say nothing.`

Expected signals: `completed` with exit 0, a record with `noUpdate=true`, `runs show` with `no update`, and an explain line ending `no-update`.

#### Test Execution
> **Feature File:** [BOT-142](run-control/no-update-run-sends-nothing.md)

### BOT-143 | A claim whose drain died is retried when it never dispatched and set aside when it may have

#### Description
Verify an orphan with no dispatch evidence is retried and one with a lease side file naming it is quarantined.

#### Scenario Contract
Prompt: `My drain crashed mid-pass. Rerun what never started, and set aside what may already have run.`

Expected signals: `<first id> retry` and `<second id> quarantined: claim-orphaned`, the first back in the inbox with `"attempts": 1`, the second in quarantine with a reason file naming the lease side file.

#### Test Execution
> **Feature File:** [BOT-143](run-control/orphaned-claim-triage.md)

### BOT-144 | An answered run reopens the harness session its question was asked in

#### Description
Verify the resume of an answered run reopens the session its question was asked in.

#### Scenario Contract
Prompt: `When I answer my bot's question it should continue where it stopped, not start over.`

Expected signals: exit 5 and a question, then a resume record with `"resumed":true` and the same session id, and with the stub `--resume <id>` in the second call.

#### Test Execution
> **Feature File:** [BOT-144](run-control/answered-run-reopens-its-session.md)

### BOT-145 | bots stop ends a live run and records it as stopped by the operator

#### Description
Verify `bots stop` ends a live run, the record names the stop, and a stop with nothing running exits 4.

#### Scenario Contract
Prompt: `My bot is stuck on a long run. Stop it now.`

Expected signals: `bots: pb-long run <run id> stopped` with exit 0 and the run line `failed: stopped-by-operator (class operator)`. With no live run, `bots stop pb-long` prints `bots: no-live-run: pb-long has no run in flight` with exit 4; `/bots:run stop pb-long` ends `STATUS=OK` and quotes that CLI line.

#### Test Execution
> **Feature File:** [BOT-145](run-control/stop-ends-a-live-run.md)

### BOT-146 | With drainLanes set, a quick bot runs beside a slow one instead of waiting for it

#### Description
Verify two bots that cannot collide start within seconds of each other with lanes set, and one after the other without.

#### Scenario Contract
Prompt: `My quick bot should not wait for the slow one.`

Expected signals: with lanes, the two dispatch times are under 5 seconds apart; without, the second starts after the first ends.

#### Test Execution
> **Feature File:** [BOT-146](run-control/drain-lanes-run-bots-side-by-side.md)

### BOT-147 | A run that writes nothing for its stall bound is ended as stalled, and a live run shows its progress

#### Description
Verify a silent run is ended as `stalled` after its bound and that a working row shows its progress.

#### Scenario Contract
Prompt: `Tell me when my bot is stuck, and stop it when it has been silent too long.`

Expected signals: stub: a working row with `progress` and `no output yet`, then a run ended as `stalled` about 60 seconds in; external: a `cli-pi` bot refused `stall_minutes-unsupported`.

#### Test Execution
> **Feature File:** [BOT-147](run-control/stall-watchdog-and-progress.md)

### BOT-148 | A routine whose until check is not met continues at once, up to its count

#### Description
Verify an unmet check queues continuations up to the count and then stops.

#### Scenario Contract
Prompt: `Keep going until the notes are tidy, but no more than twice.`

Expected signals: a `continue` request after each of the first two runs and none after the third, the first drain exiting 1 with the next continuation waiting, three `converged` records.

#### Test Execution
> **Feature File:** [BOT-148](run-control/until-continues-to-its-count.md)

### BOT-149 | bots activity --explain prints why each of a bot's rows is where it is

#### Description
Verify every activity row carries `reason`, `detail` and `progress`, and `--explain` prints the reason as a sentence.

#### Scenario Contract
Prompt: `Why did my bot fail? Just tell me.`

Expected signals: JSON rows with the three keys, an explain line naming the failure and its class, and the no-activity line for the idle bot.

#### Test Execution
> **Feature File:** [BOT-149](run-control/activity-explains-each-row.md)

### BOT-150 | bots runs show prints what one run did, its answer included

#### Description
Verify `runs show` prints a run's exit and answer in text and JSON, and refuses an unknown id.

#### Scenario Contract
Prompt: `What did my bot answer in its last run?`

Expected signals: `run <run id>`, `exit converged`, an `answer:` block, the same in JSON, and `run-unknown` with exit 4.

#### Test Execution
> **Feature File:** [BOT-150](run-control/runs-show-one-run.md)

### BOT-151 | bots status --json counts the questions waiting in other repositories without naming them

#### Description
Verify the status payload counts the other identity's open item and carries none of its text.

#### Scenario Contract
Prompt: `Does any of my other repositories have a bot waiting on me?`

Expected signals: `waitingElsewhere: [{"identity":"local/bots-other","waiting":1}]` and no question text.

#### Test Execution
> **Feature File:** [BOT-151](run-control/status-counts-items-elsewhere.md)

### BOT-152 | bots ui --bell-failed and --no-motion pass their switches to the screen binary

#### Description
Verify `--bell-failed` and `--no-motion` reach the binary when typed and not otherwise.

#### Scenario Contract
Prompt: `Ring the bell when one of my bots fails.`

Expected signals: `argv:` with `--bell-failed` for the first open, without it for the second, and with `--no-motion` for the third.

#### Test Execution
> **Feature File:** [BOT-152](run-control/ui-bell-failed-passthrough.md)

### BOT-153 | A chat message to a busy bot says it waits instead of ending with no reply

#### Description
Verify a chat line to a busy bot prints the waiting notice and is answered by a later drain.

#### Scenario Contract
Prompt: `I messaged my bot while it was busy. Tell me it will get to it.`

Expected signals: the busy notice with exit 6, then `ran` from the later drain and the roles `human,bot`.

#### Test Execution
> **Feature File:** [BOT-153](run-control/chat-to-busy-bot-waits.md)

### BOT-154 | A bot that opts in runs an interrupted request again as a recovery that checks what already happened

#### Description
Verify an opted-in orphan with dispatch evidence is re-queued as a recovery and the recovery run is told what it recovers, while a bot without the key still quarantines.

#### Scenario Contract
Prompt: `My report bot was interrupted. Run it again, but have it check what it already sent first.`

Expected signals: `<a> retry` and `<b> quarantined: claim-orphaned`, the request naming `r-interrupted`, then a run whose record names `recoveryOf r-interrupted` and whose prompt carries the recovery line.

#### Test Execution
> **Feature File:** [BOT-154](run-control/opt-in-orphan-recovery.md)

### BOT-155 | A dead run's child that still works shows in bots activity and bots stop ends it

#### Description
Verify a run killed while its executor child works leaves that child visible as a working `leftover-child` row, holding the bot, and that `bots stop` ends its process group and says so.

#### Scenario Contract
Prompt: `My bot's runner crashed but something still holds the bot. Show me what and stop it.`

Expected signals: a `working` row with `reason leftover-child`, a second run refused `lease-held`, `bots: pb-held leftover child pid <pid> of run <run id> ended` with exit 0, and a second stop with exit 4.

#### Test Execution
> **Feature File:** [BOT-155](run-control/leftover-child-shown-and-stopped.md)

---

## 25. BOT IDENTITY (`BOT-160..BOT-167`, `BOT-170..BOT-179`)

Eighteen scenarios on who a bot is and what its sessions are called: a conversation named by its first message and renamed by the operator, the title that goes with a reset or a delete, the cut and the secret scan on a title, an alias that addresses a bot and is shown in its replies, the checker's alias uniqueness and the alias in the status payload, an alias addressed from a Telegram chat, the per-bot `AGENTS.md` before the body in every chat, and the approval and size bound that guard it. BOT-170 to BOT-179 carry the same names onto the terminal screen: the bots column and its tiles, the list rows and detail heads, the Chat pane title, the picker, a hostile title, the `t` rename and its refusals, the at-sign bot names, and two scripted conversations. Each runs once with the stub executor and once with `VARIANT=external` on pi GLM 5.3 Flash, and every chat-facing one carries a scripted test conversation.

### BOT-160 | A conversation is named by its first message and renamed by the operator

#### Description
Verify a new conversation lists its first message as its title, that `bots chat <id> --rename <title>` replaces it in the list, its JSON and a search, that a title starting with a dash is taken as the title, and that renaming a conversation that does not exist is refused.

#### Scenario Contract
Prompt: `Name my chat sessions so I can tell them apart, and let me rename one.`

Expected signals: a list line ending `  Plan the release notes for Friday`, `renamed pb-chat: Release notes`, a list line ending `  Release notes`, `json: title=Release notes source=operator`, a search line starting `pb-chat [Release notes]`, `missing: exit=4`, `renamed pb-chat: -draft notes` with `dash: exit=0` and `novalue: exit=2`.

#### Test Execution
> **Feature File:** [BOT-160](bot-identity/chat-title-and-rename.md)

### BOT-161 | A reset or a delete drops the title with its conversation

#### Description
Verify `--reset` and `--delete` remove a renamed conversation's title file with it, and the next first message names a reset conversation again.

#### Scenario Contract
Prompt: `When I clear a chat, drop its old name too.`

Expected signals: `removed pb-chat`, no `pb-chat` file left, a list line ending `  second topic`, `removed standup` and no `standup` file left.

#### Test Execution
> **Feature File:** [BOT-161](bot-identity/chat-title-goes-with-its-conversation.md)

### BOT-162 | A long first message is cut to a short title and a secret never becomes one

#### Description
Verify a long first message lists as a title of at most 60 characters ending in an ellipsis, a first message holding a stored value shows no title in the list or the chat loop's opening line, a rename holding it is refused `title-secret`, and a list with an unreadable vault answers with titles withheld.

#### Scenario Contract
Prompt: `Keep my session names short and never show a secret in one.`

Expected signals: a title ending `…` of at most 60 characters, `pb-secret title=none`, and `title-secret` with exit 4 naming the key only.

#### Test Execution
> **Feature File:** [BOT-162](bot-identity/chat-title-cut-and-secret-free.md)

### BOT-163 | An alias addresses a bot like its id and is shown in its replies

#### Description
Verify `@<alias>` and `bots chat <alias>` reach the bot that carries the alias, the reply and notice show the alias, the records keep the id, and an unknown alias is refused.

#### Scenario Contract
Prompt: `Let me call my bot by a nickname and address it that way.`

Expected signals: `ada › ` replies with `· ada · working…`, `bots: bot-unknown: nobody` with exit 4, records naming `pb-other`, and `list: botId=pb-other alias=ada conversations=pb-other,pb-chat`.

#### Test Execution
> **Feature File:** [BOT-163](bot-identity/alias-address-and-display.md)

### BOT-164 | The checker refuses a shared alias and an alias that is an id, and status carries the alias

#### Description
Verify the checker fails `duplicate-alias` and `alias-id-clash`, passes a unique alias, and that `bots status --json` carries the alias on the bot row and in `checkout.aliases`.

#### Scenario Contract
Prompt: `Stop me from giving two bots the same nickname.`

Expected signals: `FAIL: duplicate-alias` and `FAIL: alias-id-clash` with exit 1, `PASS: alias` with exit 0, and `status: row=ada scope={"pb-two":"ada"}`.

#### Test Execution
> **Feature File:** [BOT-164](bot-identity/alias-uniqueness-and-status.md)

### BOT-165 | A Telegram chat addresses a bot by its alias

#### Description
Verify a Telegram line addressed `@<alias>` through the transport's own inbound path is stored and queued under the bot id and answered by the drain.

#### Scenario Contract
Prompt: `Let me message my bot by its nickname from Telegram.`

Expected signals: `requests=1` on the send, `ran` with exit 0 on the drain, and `stored: human=pb-chat bot=pb-chat count=2`.

#### Test Execution
> **Feature File:** [BOT-165](bot-identity/telegram-alias-address.md)

### BOT-166 | A bot's AGENTS.md comes before its body in every chat

#### Description
Verify `bots/<id>/AGENTS.md` reaches every chat run's prompt ahead of the body, the checker reports it, and a real model follows it in each reply.

#### Scenario Contract
Prompt: `Give my bot a personality file it always follows.`

Expected signals: `PASS: agents-md`, two sends with exit 0, and `prompts with persona before body: 2 of 2` or `replies ending AHOY: 2 of 2`.

#### Test Execution
> **Feature File:** [BOT-166](bot-identity/agents-md-before-every-chat.md)

### BOT-167 | An edited AGENTS.md waits for approval and an oversized one is refused

#### Description
Verify an `AGENTS.md` changed after the enable makes the next chat fail `definition-drifted` until `bots enable`, and a file over 8,192 bytes refuses a run and fails the checker.

#### Scenario Contract
Prompt: `Make sure nothing can change my bot's personality behind my back.`

Expected signals: `pb-chat › failed: definition-drifted` with exit 1, a reply with exit 0 after the enable, `agents-md-too-large` with exit 4 on the run and `check: exit=1`.

#### Test Execution
> **Feature File:** [BOT-167](bot-identity/agents-md-approval-and-bounds.md)

### BOT-170 | The bots column and its compact tiles name a bot by its alias

#### Description
Verify the full bots column names each bot by its alias and the compact tiles are the shortest unique part of the alias, with a bot that has none keeping its id.

#### Scenario Contract
Prompt: `Show my bots by the nicknames I gave them in the bots column.`

Expected signals: a welcome block reading `helper · 3 bots ready` and `send to helper`, full column lines `helper`, `hal` and `pb-plain`, and compact tiles `HE`, `HA` and `P`.

#### Test Execution
> **Feature File:** [BOT-170](bot-identity/screen-alias-bots-column.md)

### BOT-171 | The Activity, Inbox and status bar rows name a bot by its alias and the detail heads keep the id

#### Description
Verify the Activity row, the Inbox item, the finished-run line and the Chat ask row draw the alias, and the detail heads read the alias with the id.

#### Scenario Contract
Prompt: `Use the nicknames on the Activity and Inbox tabs too.`

Expected signals: ` helper done`, Activity rows `helper` and `asker`, the head `helper (pb-chat)`, the confirm line `Send bots pause to helper (pb-chat)?`, and in the stub variant `asker (pb-ask)` and `asker asks: Ship the release now?`.

#### Test Execution
> **Feature File:** [BOT-171](bot-identity/screen-alias-rows-and-notices.md)

### BOT-172 | The Chat pane names its bot by alias and its conversation by title

#### Description
Verify the Chat pane title reads the alias and the conversation title, the turns and composer name the alias, and the fields keep the id.

#### Scenario Contract
Prompt: `Show which bot and which session I am in at the top of the chat.`

Expected signals: `helper · Plan the release notes for Friday · 2 messages`, a reply line starting `helper ·` and `default bot  helper (pb-chat)`.

#### Test Execution
> **Feature File:** [BOT-172](bot-identity/screen-chat-alias-and-title.md)

### BOT-173 | The bot picker lists a bot with its id and a conversation by its title

#### Description
Verify the picker reads `<alias> (<id>)` and `<title> (<name>)`, and the chosen conversation's title reaches the pane title.

#### Scenario Contract
Prompt: `Let me pick a session by its name.`

Expected signals: `helper (pb-chat)`, `hal (pb-hal)`, `pb-plain`, `Standup notes (standup)` and `helper · Standup notes · 2 messages`.

#### Test Execution
> **Feature File:** [BOT-173](bot-identity/screen-picker-conversation-titles.md)

### BOT-174 | A hostile, long or wide conversation title draws safely inside the pane

#### Description
Verify a title holding an escape and a direction override draws as plain text with no effect, and a wide title is cut inside the pane's text columns at three widths.

#### Scenario Contract
Prompt: `Make sure a strange session title cannot break my screen.`

Expected signals: `Ship evil plan` with the screen not cleared, and a wide caption ending `…` on one row, its last cell at or left of the composer frame's `╮` column, at 80, 120 and 140 columns.

#### Test Execution
> **Feature File:** [BOT-174](bot-identity/screen-untrusted-title.md)

### BOT-175 | The t key renames the conversation on screen and Esc cancels

#### Description
Verify `t` opens a title prompt, `Enter` renames through the CLI and the pane follows, `Esc` runs nothing, and the key is on the status bar and in help.

#### Scenario Contract
Prompt: `Let me rename this chat from the screen.`

Expected signals: `t title`, `title: _ · Enter rename · Esc cancel`, `Renamed to Release notes`, `helper · Release notes · 2 messages`, `title: Paste notes_` after a paste, and the caption still on `helper` after a click on `hal` with the prompt open.

#### Test Execution
> **Feature File:** [BOT-175](bot-identity/screen-rename-key.md)

### BOT-176 | A refused rename shows the CLI's reason on the notice row and keeps the title

#### Description
Verify an empty, a too-long, a secret-holding and a missing-conversation rename each show the CLI's line on the notice row and change no title.

#### Scenario Contract
Prompt: `Tell me when a rename is refused and why.`

Expected signals: `bots: chat --rename needs a title`, `bots: title-too-long: 81 of 80 characters`, `bots: title-secret` and `bots: conversation-missing: pb-plain`.

#### Test Execution
> **Feature File:** [BOT-176](bot-identity/screen-rename-refusals.md)

### BOT-177 | The at-sign list offers bot aliases and ids before the files

#### Description
Verify `@` and a letter list matching aliases then ids as `@<name>` rows ahead of the files, `Enter` inserts one, and a bare `@` lists files only.

#### Scenario Contract
Prompt: `Help me address another bot by its nickname while I type.`

Expected signals: `@helper` and `@hal` ahead of `hello.txt`, `@helper` in the draft, three `@pb-` rows, and no `@` row for a bare `@`.

#### Test Execution
> **Feature File:** [BOT-177](bot-identity/screen-at-alias-completion.md)

### BOT-178 | A scripted conversation addresses bots by alias and id from the screen

#### Description
Verify through a scripted three-line conversation that `@<alias>` and `@<id>` reach the addressed bot under its alias and an unknown address is refused.

#### Scenario Contract
Prompt: `Let me talk to another bot by its nickname from the chat screen.`

Expected signals: two operator facts lines reading `<account> → hal · <age>`, two replies starting `hal ·`, and `bots: bot-unknown: nobody` with the line back in the draft.

#### Test Execution
> **Feature File:** [BOT-178](bot-identity/screen-alias-test-conversation.md)

### BOT-179 | A scripted conversation names itself, is renamed from the screen and keeps the name

#### Description
Verify through a scripted conversation that the first message titles the pane, `t` renames it, and a later message keeps the rename.

#### Scenario Contract
Prompt: `Name my new chat for me, and let me rename it from the screen.`

Expected signals: `helper · Plan the release notes for Friday · 2 messages`, `helper · Release notes · 2 messages`, `helper · Release notes · 4 messages` and `"titleSource": "operator"`.

#### Test Execution
> **Feature File:** [BOT-179](bot-identity/screen-title-test-conversation.md)

---

## 26. FOUNDATIONS (`BOT-201`)

One scenario checks the interactive first-run setup contract when the operator declines a step.

### BOT-201 | A declined first-run setup step returns one waiting result

#### Description
Verify declining the config write reports the waiting step once, exits 5 and does not print the no-tty `nothing changed` message.

#### Scenario Contract
Prompt: `Start setting up this checkout, but leave the config unwritten when it asks.`

Expected signals: `bots: setup-waiting: config: setup-waiting` with `exit=5`, no `bots: nothing changed` line and `config absent exit=0`.

#### Test Execution
> **Feature File:** [BOT-201](foundations/first-run-setup-declined-step-waits.md)

---

## 27. AUTOMATED TEST CROSS-REFERENCE

The runtime's vitest suite covers the same behavior with stubbed hosts. These scenarios add the real terminal, the real launchd domain and the real desktop.

| Test Module | Coverage | Playbook Overlap |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts` | Definition checker invariants | BOT-009, BOT-010 |
| `.skilled/skills/system-skilled-bots/runtime/tests/posture.vitest.ts` | Posture refusals | BOT-011 |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts` | Manual runs and records | BOT-012, BOT-013, BOT-020 |
| `.skilled/skills/system-skilled-bots/runtime/tests/needs-you.vitest.ts` | Parking and holds | BOT-014 |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Answers and resume requests | BOT-015 |
| `.skilled/skills/system-skilled-bots/runtime/tests/isolation.vitest.ts` | Bot worktrees | BOT-016 |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Delivery claims and states | BOT-017 |
| `.skilled/skills/system-skilled-bots/runtime/tests/dedupe.vitest.ts` | Duplicate events and drains | BOT-018 |
| `.skilled/skills/system-skilled-bots/runtime/tests/quarantine.vitest.ts` | Quarantine routing | BOT-019 |
| `.skilled/skills/system-skilled-bots/runtime/tests/approval.vitest.ts` | Unapproved and drifted definitions | BOT-018, BOT-019, BOT-024 |
| `.skilled/skills/system-skilled-bots/runtime/tests/switches.vitest.ts` | Pause and disable switches | BOT-020 |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Install, hold and uninstall | BOT-021 |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Status rows and staleness | BOT-022, BOT-023 |
| `.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` | The post-commit enqueue leg through the real hook | BOT-025 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts` | Chat transcripts and the at-bot address | BOT-026, BOT-027 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | The chat verb and its transcript | BOT-026 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/bot-identity.vitest.ts` | Session titles, the rename, the alias and the per-bot AGENTS.md | BOT-160 to BOT-164, BOT-166, BOT-167 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The terminal screen's alias and title draws, the rename prompt and its refusals, and the at-sign bot names | BOT-170 to BOT-179 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/approval-ladder.vitest.ts` | The approval rung and the answer scope | BOT-028, BOT-029 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/action-kind.vitest.ts` | The action kind on the item and the inbox line | BOT-030 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/routine.vitest.ts` | Routine blocks, cron slots, until and the floor | BOT-035, BOT-036, BOT-037, BOT-038 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts` | Fatigue and the routine switches | BOT-039 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts` | Activity groups and the JSON inbox | BOT-040, BOT-041 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/actor.vitest.ts` | The actor on the record and the answer | BOT-042 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | The ui refusal and the build command | BOT-043 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/cli_client.rs` | The client and the stub binary | BOT-043 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/answer_flow.rs` | The inbox pane keys | BOT-044 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | The drawn key set | BOT-045 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | The four tabs | BOT-045 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/health.rs` | The health page's blocks, its down-listener lines, its calm line and the calm words it shares with the bots column, an older payload and its printable text | BOT-190 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs` | The bell that waits for the terminal to lose focus | BOT-191 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/activity.rs` | The working row's age cell | BOT-192 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs` | The menu's `answer` entries oldest first and the landing `Alt+N` gives. The failed-run question, its bot and the set-aside draft | BOT-193, BOT-194 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | The first-letters rank and the arrow that arms it. The footer, help and menu rows for `a ask` | BOT-193, BOT-194 |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-record.vitest.ts` | The working-place line on the record | BOT-046 |
| `.skilled/skills/system-skilled-bots/runtime/tests/dispatch.vitest.ts` | The working-place line in the prompt | BOT-046 |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | The branch and the tree on the status row | BOT-047 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/memory.vitest.ts` | Memory append, block and bounds | BOT-048, BOT-049, BOT-050 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/apps.vitest.ts` | The apps filter and unknown servers | BOT-051, BOT-052 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts` | Secret set and list | BOT-053 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/secret-matcher.vitest.ts` | Redaction and the literal check | BOT-054, BOT-055 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/skills.vitest.ts` | Skill loading and the two byte caps | BOT-056, BOT-057 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts` | The skill proposal and its review item | BOT-032 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts` | The link code and the roster | BOT-033, BOT-034 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/channel-approval.vitest.ts` | The approval index and the reply grammar | BOT-033 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/channel-queue.vitest.ts` | The durable send queue and the unknown state | BOT-058 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts` | The step sheets, the Slack manifest and the sheet lines setup prints without inline code marks | BOT-184 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/busy-wait.vitest.ts` | Busy bot waits | BOT-091, BOT-096 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/dispatch-group.vitest.ts` | Process group and heartbeat lease | BOT-092 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/pid-reuse.vitest.ts` | Reused pid claims | BOT-093 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/lease-refresh-window.vitest.ts` | A lease never looks free while its holder refreshes it | BOT-091 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/lease-heartbeat.vitest.ts` | Heartbeat during a dispatch and a reused owner pid | BOT-092, BOT-093 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/live-run-token.vitest.ts` | Working runs judged by the lease start token | BOT-093 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts` | A second message carries the first and its reply on every transport; reset, refusal, redelivery and threads | BOT-110, BOT-111, BOT-112, BOT-113, BOT-114 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts` | Channel conversation id, dispatch render, remove, search, prune and isolation | BOT-114, BOT-115, BOT-116, BOT-117 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | The chat history verbs and the channel column | BOT-114, BOT-115, BOT-116 |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts` | Render at dispatch and the cleared-message fallback | BOT-117 |
| `.skilled/skills/system-skilled-bots/runtime/tests/injection-scan.vitest.ts` | The injection rules, the warning on the request and the record, and the `runs show` line | BOT-180 |
| `.skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts` | Golden systemd units and the install transaction through the Linux seams | BOT-181 |
| `.skilled/skills/system-skilled-bots/runtime/tests/ui-release.vitest.ts` | The release manifest, its verify refusals and the typed yes of `bots ui --download` | BOT-182 |
| `.skilled/skills/system-skilled-bots/runtime/tests/capability-report.vitest.ts` | Every report verdict, the exit codes and the shipped catalog read | BOT-183 |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | The loaded intake note and its last non-zero exit | BOT-195 |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | The done-request retention bound | BOT-196 |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Requeueing a quarantined resume under the same id | BOT-197 |
| `.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts` | Workflow commands, owned options and deliberate drift | BOT-198 |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs` | Choosing the quarantine cause over a generic chat warning | BOT-199 |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | The fatigue-threshold notice to a failure target | BOT-200 |

---

## 28. FEATURE CATALOG CROSS-REFERENCE INDEX

The hub's feature inventory lives in [`../feature-catalog/feature-catalog.md`](../feature-catalog/feature-catalog.md). Each scenario maps to the catalog entry it exercises most directly, and every row names that entry. Five catalog entries have no dedicated scenario: repository config and identity, state layout, cron translation, missed-slot accounting and the run record and result ledger. The runtime vitest suite covers them in `identity.vitest.ts`, `repo-config.vitest.ts`, `state-root.vitest.ts`, `cron-translator.vitest.ts`, `slot-accounting.vitest.ts`, `run-record.vitest.ts` and `result-ledger.vitest.ts`.

| Feature ID | Feature Name | Category | Feature File | Catalog Entry |
|---|---|---|---|---|
| BOT-001 | New bot request routes to create | Hub Routing | [BOT-001](hub-routing/author-new-bot.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-002 | Run request for a named bot routes to run | Hub Routing | [BOT-002](hub-routing/run-named-bot.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-003 | Weekday schedule request routes to schedule | Hub Routing | [BOT-003](hub-routing/schedule-weekday-bot.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-004 | Status and last run request routes to status | Hub Routing | [BOT-004](hub-routing/status-last-run.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-005 | Bot inbox request routes to status | Hub Routing | [BOT-005](hub-routing/status-bot-inbox.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-006 | Answer to an open bot question routes to run | Hub Routing | [BOT-006](hub-routing/run-answer-question.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-007 | Bot request with no mode defers | Hub Routing | [BOT-007](hub-routing/hub-only-defer.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-008 | Out-of-domain inbox request defers | Hub Routing | [BOT-008](hub-routing/out-of-domain-defer.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-009 | New bot from the template passes the definition checker | Bot Authoring | [BOT-009](bot-authoring/author-and-check-bot.md) | [bot-definition-contract](../feature-catalog/definition/bot-definition-contract.md) |
| BOT-010 | Definition checker fails each defect by name | Bot Authoring | [BOT-010](bot-authoring/checker-reports-defects.md) | [definition-checker](../feature-catalog/definition/definition-checker.md) |
| BOT-011 | A bot left on the native runtime is refused before dispatch | Bot Authoring | [BOT-011](bot-authoring/native-runtime-refused.md) | [executor-posture-and-secret-guard](../feature-catalog/runs/executor-posture-and-secret-guard.md) |
| BOT-012 | A manual run completes and leaves one record | Manual Run | [BOT-012](manual-run/manual-run-completes.md) | [bot-runner](../feature-catalog/runs/bot-runner.md) |
| BOT-013 | A run past its timeout fails with an environment class | Manual Run | [BOT-013](manual-run/manual-run-timeout.md) | [bot-runner](../feature-catalog/runs/bot-runner.md) |
| BOT-014 | A run that asks a question parks and holds the next run | Manual Run | [BOT-014](manual-run/needs-you-park-and-hold.md) | [needs-you-items](../feature-catalog/operator-loop/needs-you-items.md) |
| BOT-015 | Answering a needs-you item resumes the parked run | Manual Run | [BOT-015](manual-run/answer-resumes-parked-run.md) | [needs-you-answer](../feature-catalog/operator-loop/needs-you-answer.md) |
| BOT-016 | A worktree bot runs in its own tree and the clean tree is removed | Worktree And Delivery | [BOT-016](worktree-and-delivery/worktree-run-cleans-up.md) | [worktree-isolation](../feature-catalog/runs/worktree-isolation.md) |
| BOT-017 | A desktop delivery target sends one notice and records it | Worktree And Delivery | [BOT-017](worktree-and-delivery/desktop-delivery-recorded.md) | [run-delivery](../feature-catalog/operator-loop/run-delivery.md) |
| BOT-018 | An event queued twice runs once when the queue drains | Request Queue | [BOT-018](request-queue/enqueue-dedupe-and-drain.md) | [request-queue](../feature-catalog/requests/request-queue.md) |
| BOT-019 | A request for a paused bot is quarantined, not run | Request Queue | [BOT-019](request-queue/drain-quarantines-paused-bot.md) | [queue-drain](../feature-catalog/requests/queue-drain.md) |
| BOT-020 | Pause and disable stop a bot's runs until lifted | Schedule Lifecycle | [BOT-020](schedule-lifecycle/pause-and-disable-switches.md) | [stop-switches](../feature-catalog/operator-loop/stop-switches.md) |
| BOT-021 | A schedule installs held disabled and uninstalls cleanly | Schedule Lifecycle | [BOT-021](schedule-lifecycle/schedule-install-held-and-removed.md) | [launchd-installer](../feature-catalog/scheduling/launchd-installer.md) |
| BOT-022 | Status says when its index is stale and a rebuild catches up | Status And Inbox | [BOT-022](status-and-inbox/status-stale-and-rebuild.md) | [status-index](../feature-catalog/status/status-index.md) |
| BOT-023 | Status and the inbox agree on an open needs-you item | Status And Inbox | [BOT-023](status-and-inbox/status-json-open-item.md) | [status-and-inbox-report](../feature-catalog/status/status-and-inbox-report.md) |
| BOT-024 | A request for a bot whose BOT.md changed after approval is quarantined | Request Queue | [BOT-024](request-queue/drift-refused-before-run.md) | [definition-approval](../feature-catalog/runs/definition-approval.md) |
| BOT-025 | A commit in an opted-in repository queues one request | Request Queue | [BOT-025](request-queue/commit-enqueues-request.md) | [commit-triggered-requests](../feature-catalog/requests/commit-triggered-requests.md) |
| BOT-026 | A chat message appends one human and one bot message | Conversations | [BOT-026](conversations/chat-appends-one-message.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-027 | An at-bot address routes the message and an unknown bot is refused | Conversations | [BOT-027](conversations/at-bot-routing.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-028 | A parked chat run is answered with scope once and the resume replies | Conversations | [BOT-028](conversations/park-answer-scope-once.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-029 | A denied scope records a denial and an unsupported scope is refused | Conversations | [BOT-029](conversations/scope-deny-and-unsupported.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-030 | The grant rides on the item, on the inbox line and on the resumed run | Conversations | [BOT-030](conversations/grants-on-the-item.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-031 | A remember line becomes a proposal and only confirm appends it | Conversations | [BOT-031](conversations/memory-proposal-confirm.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-032 | A skill proposal writes a draft and a review item, and a stale target is refused | Conversations | [BOT-032](conversations/skill-proposal-review.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-033 | A terminal chat links with a one-time code and answers a prompt by number | Conversations | [BOT-033](conversations/channel-link-and-reply.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-034 | A chat whose actor left the roster cannot answer an item | Conversations | [BOT-034](conversations/channel-non-approver.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-035 | A routine block renders on the routines verb and its conflicts are refused | Routines | [BOT-035](routines/routine-block-renders.md) | [routine-layer](../feature-catalog/routines/routine-layer.md) |
| BOT-036 | A cron start fires at the slot computed from the current clock | Routines | [BOT-036](routines/cron-start-fires-at-computed-slot.md) | [routine-layer](../feature-catalog/routines/routine-layer.md) |
| BOT-037 | An until check sets completed only when it exits zero | Routines | [BOT-037](routines/until-outcome-completes.md) | [routine-layer](../feature-catalog/routines/routine-layer.md) |
| BOT-038 | A cron under fifteen minutes is refused by the checker and by the install | Routines | [BOT-038](routines/floor-fifteen-minutes.md) | [routine-layer](../feature-catalog/routines/routine-layer.md) |
| BOT-039 | Ten consecutive failures fatigue a bot and one enable brings it back | Routines | [BOT-039](routines/fatigue-after-ten-failures.md) | [routine-layer](../feature-catalog/routines/routine-layer.md) |
| BOT-040 | Activity prints its rows under the seven ids in one fixed order | Activity | [BOT-040](activity/activity-groups-seven-ids.md) | [activity-report](../feature-catalog/activity/activity-report.md) |
| BOT-041 | The JSON inbox carries eleven fields and hides an answered item until all is asked | Activity | [BOT-041](activity/inbox-json-item-fields.md) | [activity-report](../feature-catalog/activity/activity-report.md) |
| BOT-042 | The actor rides on the run record and the answer names its approver | Activity | [BOT-042](activity/actor-on-answer-and-record.md) | [activity-report](../feature-catalog/activity/activity-report.md) |
| BOT-043 | The ui verb refuses a missing crate and a missing binary, and the crate is MIT and Apache-2.0 | Terminal Screen | [BOT-043](terminal-screen/screen-refuses-without-binary.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-044 | The inbox pane answers with y and n and a closed input writes nothing | Terminal Screen | [BOT-044](terminal-screen/inbox-pane-answers.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-045 | Every bound key is drawn in the frame that binds it | Terminal Screen | [BOT-045](terminal-screen/banner-and-overlay.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-046 | The prompt names the working place, its branch and the run folder | Working Place | [BOT-046](working-place/working-place-line.md) | [working-place-line](../feature-catalog/working-place/working-place-line.md) |
| BOT-047 | Status prints the branch and the worktree the last run recorded | Working Place | [BOT-047](working-place/status-branch-and-worktree.md) | [working-place-line](../feature-catalog/working-place/working-place-line.md) |
| BOT-048 | Remember appends one line, lists it and forgets it by id | Memory | [BOT-048](memory/remember-appends-and-lists.md) | [bot-memory](../feature-catalog/memory/bot-memory.md) |
| BOT-049 | The memory block reaches the prompt and a false flag keeps it out | Memory | [BOT-049](memory/memory-block-injected.md) | [bot-memory](../feature-catalog/memory/bot-memory.md) |
| BOT-050 | The memory file refuses a sixty-first entry, a long text and an unsafe bot id | Memory | [BOT-050](memory/memory-bound-refuses.md) | [bot-memory](../feature-catalog/memory/bot-memory.md) |
| BOT-051 | A bot's apps filter the run's utcp config and reach the child | Apps | [BOT-051](apps/apps-filter-utcp-config.md) | [per-bot-apps](../feature-catalog/apps/per-bot-apps.md) |
| BOT-052 | An unknown app name is refused by name and the checker fails on it | Apps | [BOT-052](apps/apps-unknown-server.md) | [per-bot-apps](../feature-catalog/apps/per-bot-apps.md) |
| BOT-053 | Secret set reads stdin, list prints no value and forget is idempotent | Vault | [BOT-053](vault/secret-set-and-list.md) | [secret-vault](../feature-catalog/vault/secret-vault.md) |
| BOT-054 | A named secret reaches the child environment and the record names it | Vault | [BOT-054](vault/secret-reaches-child.md) | [secret-vault](../feature-catalog/vault/secret-vault.md) |
| BOT-055 | A secret printed by the child is redacted and the run is not delivered | Vault | [BOT-055](vault/secret-in-output-redacted.md) | [secret-vault](../feature-catalog/vault/secret-vault.md) |
| BOT-056 | A named skill's body reaches the prompt inside its own block | Skills | [BOT-056](skills/skills-list-injects-body.md) | [bot-skills](../feature-catalog/skills/bot-skills.md) |
| BOT-057 | Both byte caps refuse before the prompt is built | Skills | [BOT-057](skills/skills-over-budget.md) | [bot-skills](../feature-catalog/skills/bot-skills.md) |
| BOT-058 | A queued send is written before the I/O and an unknown send is never retried | Channels | [BOT-058](channels/queue-unknown-not-retried.md) | [messaging-channels](../feature-catalog/operator-loop/messaging-channels.md) |
| BOT-091 | A request for a busy bot waits for the bot instead of going to quarantine | Request Queue | [BOT-091](request-queue/busy-bot-request-waits.md) | [queue-drain](../feature-catalog/requests/queue-drain.md) |
| BOT-092 | A run past its timeout ends every process its executor started | Manual Run | [BOT-092](manual-run/timeout-ends-process-group.md) | [bot-runner](../feature-catalog/runs/bot-runner.md) |
| BOT-093 | A reused pid leaves an orphaned claim and a stale lease recoverable | Request Queue | [BOT-093](request-queue/reused-pid-claim-and-lease.md) | [queue-drain](../feature-catalog/requests/queue-drain.md) |
| BOT-094 | The desktop-grade look reads in a real terminal window at the desktop size and both phone grids | Terminal Screen | [BOT-094](terminal-screen/real-window-look.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-095 | The seven main screens captured by hand from a real terminal window | Terminal Screen | [BOT-095](terminal-screen/real-window-captures.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-096 | A chat message to a busy bot waits and is answered once the bot is free | Conversations | [BOT-096](conversations/chat-to-busy-bot-waits.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-100 | One key opens the next question that waits, and an answer moves on to the one after | Terminal Screen | [BOT-100](terminal-screen/next-waiting-and-advance.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-101 | The bots column puts the bot that needs you first, and a click or Alt+J and Alt+K switch bots | Terminal Screen | [BOT-101](terminal-screen/bots-column-attention-order.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-102 | A run that ends while you look elsewhere is marked new until you look at its bot | Terminal Screen | [BOT-102](terminal-screen/unseen-run-mark.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-103 | A notice names the bot and the question that waits, and a failed run posts its own under --bell-failed | Terminal Screen | [BOT-103](terminal-screen/notices-by-item.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-104 | The footer leads with the key that acts on the selected row and names one exit key | Terminal Screen | [BOT-104](terminal-screen/footer-row-action.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-105 | A markdown link in a reply draws its text and then its target, and the target opens | Conversations | [BOT-105](conversations/chat-markdown-links.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-110 | A Telegram chat follows its own conversation across three turns | Conversations | [BOT-110](conversations/telegram-chat-follows-its-history.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-111 | A Slack chat follows its own conversation across three turns | Conversations | [BOT-111](conversations/slack-chat-follows-its-history.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-112 | A Signal chat follows its own conversation across three turns | Conversations | [BOT-112](conversations/signal-chat-follows-its-history.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-113 | A WhatsApp chat follows its own conversation across three turns | Conversations | [BOT-113](conversations/whatsapp-chat-follows-its-history.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-114 | A chat reset clears its conversation and keeps the bot's memory | Conversations | [BOT-114](conversations/chat-reset-keeps-memory.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-115 | Chat list names each conversation's channel and search finds stored text literally | Conversations | [BOT-115](conversations/chat-list-and-search.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-116 | Chat delete removes one conversation and prune removes only the old ones | Conversations | [BOT-116](conversations/chat-delete-and-prune.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-117 | A chat message queued behind a running one sees that run's reply | Conversations | [BOT-117](conversations/queued-message-sees-reply-ahead.md) | [bot-conversations](../feature-catalog/conversations/bot-conversations.md) |
| BOT-120 | The screen draws three bands, titled panes and a status bar of keys | Terminal Screen | [BOT-120](terminal-screen/crisp-panes.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-121 | The Activity list folds its quiet groups when it outgrows the pane | Terminal Screen | [BOT-121](terminal-screen/activity-fold.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-122 | From 107 columns the bots column draws one line per bot beside the detail pane | Terminal Screen | [BOT-122](terminal-screen/compact-bots-column.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-123 | The bots column lists every defined bot and a bot that never ran stands last | Terminal Screen | [BOT-123](terminal-screen/every-defined-bot.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-124 | A failed row names its reason and class, and a fresh done run draws heavier | Terminal Screen | [BOT-124](terminal-screen/failed-reason-and-fresh-done.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-125 | The no-motion switch holds the working mark still | Terminal Screen | [BOT-125](terminal-screen/no-motion.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-126 | A chat reply draws quotes, task items, tables and rules as structure | Terminal Screen | [BOT-126](terminal-screen/markdown-structure.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-127 | A compact tile names its bot by the shortest leading part no other bot shares | Terminal Screen | [BOT-127](terminal-screen/compact-tile-prefix.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-128 | A reply taller than the transcript says how much of it is below | Terminal Screen | [BOT-128](terminal-screen/more-below-marker.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-129 | The screen follows a light or dark switch of the terminal while keys pass through whole | Terminal Screen | [BOT-129](terminal-screen/theme-follow.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-130 | The command menu stops a run, a working row says what it is doing, and waits elsewhere are counted | Terminal Screen | [BOT-130](terminal-screen/run-progress-elsewhere-and-stop.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-140 | A run refused by its model provider waits for the provider instead of failing | Run Control | [BOT-140](run-control/provider-outage-waits.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-141 | A bot's postcheck turns a clean run into a failed one when the check fails | Run Control | [BOT-141](run-control/postcheck-decides-the-run.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-142 | A run that answers with the no-update marker is recorded as no update and delivers nothing | Run Control | [BOT-142](run-control/no-update-run-sends-nothing.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-143 | A claim whose drain died is retried when it never dispatched and set aside when it may have | Run Control | [BOT-143](run-control/orphaned-claim-triage.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-144 | An answered run reopens the harness session its question was asked in | Run Control | [BOT-144](run-control/answered-run-reopens-its-session.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-145 | bots stop ends a live run and records it as stopped by the operator | Run Control | [BOT-145](run-control/stop-ends-a-live-run.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-146 | With drainLanes set, a quick bot runs beside a slow one instead of waiting for it | Run Control | [BOT-146](run-control/drain-lanes-run-bots-side-by-side.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-147 | A run that writes nothing for its stall bound is ended as stalled, and a live run shows its progress | Run Control | [BOT-147](run-control/stall-watchdog-and-progress.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-148 | A routine whose until check is not met continues at once, up to its count | Run Control | [BOT-148](run-control/until-continues-to-its-count.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-149 | bots activity --explain prints why each of a bot's rows is where it is | Run Control | [BOT-149](run-control/activity-explains-each-row.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-150 | bots runs show prints what one run did, its answer included | Run Control | [BOT-150](run-control/runs-show-one-run.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-151 | bots status --json counts the questions waiting in other repositories without naming them | Run Control | [BOT-151](run-control/status-counts-items-elsewhere.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-152 | bots ui --bell-failed and --no-motion pass their switches to the screen binary | Run Control | [BOT-152](run-control/ui-bell-failed-passthrough.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-153 | A chat message to a busy bot says it waits instead of ending with no reply | Run Control | [BOT-153](run-control/chat-to-busy-bot-waits.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-154 | A bot that opts in runs an interrupted request again as a recovery that checks what already happened | Run Control | [BOT-154](run-control/opt-in-orphan-recovery.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-155 | A dead run's child that still works shows in bots activity and bots stop ends it | Run Control | [BOT-155](run-control/leftover-child-shown-and-stopped.md) | [run-control-and-recovery](../feature-catalog/runs/run-control-and-recovery.md) |
| BOT-160 | A conversation is named by its first message and renamed by the operator | Bot Identity | [BOT-160](bot-identity/chat-title-and-rename.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-161 | A reset or a delete drops the title with its conversation | Bot Identity | [BOT-161](bot-identity/chat-title-goes-with-its-conversation.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-162 | A long first message is cut to a short title and a secret never becomes one | Bot Identity | [BOT-162](bot-identity/chat-title-cut-and-secret-free.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-163 | An alias addresses a bot like its id and is shown in its replies | Bot Identity | [BOT-163](bot-identity/alias-address-and-display.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-164 | The checker refuses a shared alias and an alias that is an id, and status carries the alias | Bot Identity | [BOT-164](bot-identity/alias-uniqueness-and-status.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-165 | A Telegram chat addresses a bot by its alias | Bot Identity | [BOT-165](bot-identity/telegram-alias-address.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-166 | A bot's AGENTS.md comes before its body in every chat | Bot Identity | [BOT-166](bot-identity/agents-md-before-every-chat.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-167 | An edited AGENTS.md waits for approval and an oversized one is refused | Bot Identity | [BOT-167](bot-identity/agents-md-approval-and-bounds.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-170 | The bots column and its compact tiles name a bot by its alias | Bot Identity | [BOT-170](bot-identity/screen-alias-bots-column.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-171 | The Activity, Inbox and status bar rows name a bot by its alias and the detail heads keep the id | Bot Identity | [BOT-171](bot-identity/screen-alias-rows-and-notices.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-172 | The Chat pane names its bot by alias and its conversation by title | Bot Identity | [BOT-172](bot-identity/screen-chat-alias-and-title.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-173 | The bot picker lists a bot with its id and a conversation by its title | Bot Identity | [BOT-173](bot-identity/screen-picker-conversation-titles.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-174 | A hostile, long or wide conversation title draws safely inside the pane | Bot Identity | [BOT-174](bot-identity/screen-untrusted-title.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-175 | The t key renames the conversation on screen and Esc cancels | Bot Identity | [BOT-175](bot-identity/screen-rename-key.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-176 | A refused rename shows the CLI's reason on the notice row and keeps the title | Bot Identity | [BOT-176](bot-identity/screen-rename-refusals.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-177 | The at-sign list offers bot aliases and ids before the files | Bot Identity | [BOT-177](bot-identity/screen-at-alias-completion.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-178 | A scripted conversation addresses bots by alias and id from the screen | Bot Identity | [BOT-178](bot-identity/screen-alias-test-conversation.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-179 | A scripted conversation names itself, is renamed from the screen and keeps the name | Bot Identity | [BOT-179](bot-identity/screen-title-test-conversation.md) | [bot-identity-and-titles](../feature-catalog/conversations/bot-identity-and-titles.md) |
| BOT-180 | A request that tries to redirect the bot runs and carries a warning on the request, the record and runs show | Request Queue | [BOT-180](request-queue/injection-warning-audit-only.md) | [request-queue](../feature-catalog/requests/request-queue.md) |
| BOT-181 | A schedule installed through the Linux seams writes a persistent systemd timer, fires its service command and is removed | Schedule Lifecycle | [BOT-181](schedule-lifecycle/systemd-timer-backend.md) | [launchd-installer](../feature-catalog/scheduling/launchd-installer.md) |
| BOT-182 | bots ui --download installs a verified release binary after a typed yes, and refuses a tampered one with nothing installed | Terminal Screen | [BOT-182](terminal-screen/ui-download-verified-release.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-183 | The capability report reads pass only when every listed test passed, fail on a failure and not run otherwise | Status And Inbox | [BOT-183](status-and-inbox/capability-report-rows.md) | [capability-report](../feature-catalog/foundations/capability-report.md) |
| BOT-184 | Channel setup prints its step sheet without inline code marks | Channels | [BOT-184](channels/setup-sheet-prints-plain.md) | [messaging-channels](../feature-catalog/operator-loop/messaging-channels.md) |
| BOT-185 | The chat draws as an open transcript with a framed input, a status line and one chip on the tab strip | Terminal Screen | [BOT-185](terminal-screen/claude-code-look.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-186 | Esc stops the chat's own send, draws it as stopped by you and leaves another bot's run alone | Terminal Screen | [BOT-186](terminal-screen/chat-stop-send.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-187 | The chat's working line names the step its run reached beside the seconds | Terminal Screen | [BOT-187](terminal-screen/chat-send-progress.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-188 | bots ui draws in the current terminal and opens a window only for a named terminal | Terminal Screen | [BOT-188](terminal-screen/ui-own-window.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-189 | The setup check names JetBrainsMono Nerd Font and offers its install only after a yes | Terminal Screen | [BOT-189](terminal-screen/setup-font-row.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-190 | Alt+S opens a health page that names what each bot needs and reads calm when nothing does | Terminal Screen | [BOT-190](terminal-screen/health-page.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-191 | The screen keeps a run new while you look away, and rings only when you are not looking | Terminal Screen | [BOT-191](terminal-screen/focus-aware-bell-and-seen.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-192 | A working run says how long it worked, a quiet run says so, and a held bot shows its age | Terminal Screen | [BOT-192](terminal-screen/working-run-age-and-quiet-reason.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-193 | The command menu offers each waiting question as an answer entry and finds a key by its first letters | Terminal Screen | [BOT-193](terminal-screen/menu-answer-entries-and-initials.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-194 | A failed run offers `a ask` and opens Chat with an unsent question, setting a typed draft aside | Terminal Screen | [BOT-194](terminal-screen/failed-run-ask-draft.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-195 | Status names a failed intake's last exit | Status And Inbox | [BOT-195](status-and-inbox/intake-failure-note.md) | [status-and-inbox-report](../feature-catalog/status/status-and-inbox-report.md) |
| BOT-196 | Rebuild keeps only the newest done requests | Status And Inbox | [BOT-196](status-and-inbox/done-request-retention.md) | [status-index](../feature-catalog/status/status-index.md) |
| BOT-197 | A quarantined resume can be queued again | Manual Run | [BOT-197](manual-run/quarantined-resume-requeued.md) | [needs-you-answer](../feature-catalog/operator-loop/needs-you-answer.md) |
| BOT-198 | The bots command assets match the CLI | Hub Routing | [BOT-198](hub-routing/command-assets-match-cli.md) | [four-mode-hub-routing](../feature-catalog/hub-routing/four-mode-hub-routing.md) |
| BOT-199 | The chat notice prefers the quarantine cause | Terminal Screen | [BOT-199](terminal-screen/quarantine-cause-line.md) | [terminal-screen](../feature-catalog/terminal-screen/terminal-screen.md) |
| BOT-200 | A fatigue stop still notifies its target | Worktree And Delivery | [BOT-200](worktree-and-delivery/fatigue-stop-notice.md) | [run-delivery](../feature-catalog/operator-loop/run-delivery.md) |
| BOT-201 | A declined first-run setup step returns one waiting result | Foundations | [BOT-201](foundations/first-run-setup-declined-step-waits.md) | [first-run-setup](../feature-catalog/foundations/first-run-setup.md) |
