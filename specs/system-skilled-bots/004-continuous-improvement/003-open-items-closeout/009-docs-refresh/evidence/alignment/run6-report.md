# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `25ccc2fe2985d9e51fc289515d8a1de2c90cd530` to `25ccc2fe2985d9e51fc289515d8a1de2c90cd530`, 0 first-parent commits
- Files: 354, of which 0 uncommitted or untracked
- Owners: 4
- Findings: 33 (P0 0, P1 7, P2 26), 27 literal, 0 inferred, 0 outside the scope; 1 more overturned by the critic and not counted
- Open findings: 33 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3, L4
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 354 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 3, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P1 | no | `D2-skill-package` | 0 | 3044 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 2188 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 287 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 literal `.skilled/commands/bots/status.md:3`: The argument hint offers `--all` after every view, but the CLI refuses it for activity and routines: `bots activity --all` and `bots routines --all` exit 2 with `activity takes no --all` / `routines takes no --all`. Only status and inbox accept `--all`.
  - Evidence: `node .skilled/bin/bots.cjs activity --all >/dev/null 2>&1; echo "activity_exit=$?"; node .skilled/bin/bots.cjs routines --all >/dev/null 2>&1; echo "routines_exit=$?"` exit 0: activity_exit=2 routines_exit=2
- **L1-2** P1 literal `.skilled/commands/bots/assets/bots-status-presentation.txt:34`: The usage line presents `--all` as valid for activity and routines. The CLI accepts it only for status and inbox; `bots activity --all` and `bots routines --all` exit 2.
  - Evidence: `node .skilled/bin/bots.cjs activity --all >/dev/null 2>&1; echo "activity_exit=$?"; node .skilled/bin/bots.cjs routines --all >/dev/null 2>&1; echo "routines_exit=$?"` exit 0: activity_exit=2 routines_exit=2
- **L1-3** P1 judgment `.skilled/commands/README.txt:143`: The `/bots:status` invocation offers `--all` after `activity` and `routines`, but both refuse it with exit 2. The same wrong hint is in the status command frontmatter and its presentation contract.
  - Evidence: `node .skilled/bin/bots.cjs activity --all >/dev/null 2>&1; echo "activity_exit=$?"; node .skilled/bin/bots.cjs routines --all >/dev/null 2>&1; echo "routines_exit=$?"` exit 0: activity_exit=2 routines_exit=2
- **L1-4** P1 literal `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:48`: The schedules row says the cost is macOS because the installer writes a launchd agent and calls launchctl. The installer also supports Linux, where defaultSeams returns the systemd seams, and line 62 of the same guide documents Linux systemd timers.
  - Evidence: `rg -n "platform === 'linux'|systemdSeams" .skilled/skills/system-skilled-bots/runtime/lib/installer.ts` exit 0: 91:import { runSystemctl, systemdSeams } from './systemd-seams.js'; 492: if (platform === 'linux') { 493: return { ...systemdSeams({ accountHome: home, configHome: join(home, '.config'), systemctl: runSystemctl }), checker: runChecker };
- **L3-1** P1 judgment `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/README.md:115`: The style guide says the sheet has 26 inks and names three operator-turn inks (`band`, `band_text`, `band_mark`) and four state-chip inks (`chip_question`, `chip_question_text`, `chip_failed`, `chip_failed_text`). `Inks` in `src/style/look.rs` has 21 fields and none of those seven exists; the sheet says the transcript draws the operator's turn plain, with no band, and the state chips are gone. Lin...
  - Evidence: `printf 'inks='; sed -n '148,193p' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs | rg -c 'pub [a-z_]+: Colour'; printf 'stale='; rg -n '^\s+band:|chip_question|chip_failed' .sk...` exit 0: inks=21 stale= 0
- **C-1** P2 literal `.skilled/skills/system-skilled-bots/SKILL.md:53`: The hub SKILL.md repeats the invariant L1-6 and L1-8 flag in the catalog docs: every signal anchored on bot or needs-you. hub-router.json carries the ordered keyword `~link chat` in the skilled-bot-execution-aliases class, which holds neither word. The lanes fixed the two catalog copies and missed this one.
  - Evidence: `rg -n "~link chat" .skilled/skills/system-skilled-bots/hub-router.json | cut -c1-30; rg -n "Every signal is anchored on the word bot" .skilled/skills/system-skilled-bots/SKILL.md | cut -c1-60` exit 0: 59: "keywords": ["run the 53:Every signal is anchored on the word bot or the
- **C-2** P2 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:422`: ARCHITECTURE.md repeats the claim L1-7 flags in four-mode-hub-routing.md: the create aliases include workflow and loop. mode-registry.json create aliases and the hub-router.json create classes carry no workflow or loop keyword. `make a workflow` exists only as a command bridge in command-metadata.json, which the advisor reads, not the hub.
  - Evidence: `rg -n -i "workflow|loop" .skilled/skills/system-skilled-bots/hub-router.json | rg -v classes; rg -n "make a workflow" .skilled/skills/system-skilled-bots/command-metadata.json` exit 0: 55: "skilled-bot-creation-workflow": { (class name only; keywords: bot.md, new bot, bots:create, bot template) 15: "make a workflow",
- **C-3** P2 literal `.skilled/skills/system-skilled-bots/runtime/README.md:85`: The bots.cjs row says the CLI maps run outcomes to exit codes 0 to 5. The CLI returns EXIT_CODES.waiting (6) for a chat message queued behind a busy bot, and its own usage text lists exit 6. This is the same stale range L4-2 fixes in runtime/lib/README.md, in a doc no lane flagged.
  - Evidence: `rg -n "EXIT_CODES.waiting" .skilled/bin/bots.cjs; rg -n "waiting: 6" .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` exit 0: 1473: return chat.rt.runner.EXIT_CODES.waiting; 47: waiting: 6,
- **C-4** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md:164`: No lane reviewed this playbook. Its scenario runs as written (store exit 0, log line `token: [redacted: pb-token]`, postRunCauses secret-in-output, delivery not-attempted, pb-paste exit 4 body-secret with the exact expected line). One anchor row is wrong: definition.ts has no body-secret check; the refusal is in runner.ts, which scans the body, AGENTS.md, memory, question, answer and request promp...
  - Evidence: `rg -n "body-secret" .skilled/skills/system-skilled-bots/runtime/lib/definition.ts .skilled/skills/system-skilled-bots/runtime/lib/runner.ts` exit 0: runner.ts:1563: return refusalRecord(context.stateRoot, seed, 'body-secret', `${label} holds a literal of ${match.kind} ${match.name}`, null, nonce); (no hit in definition.ts)
- **L1-10** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md:34`: The contract describes `delivery` as local-only or a list of targets. The parser accepts only `local-only` or a plain object with `targets` and `onFailure`; a bare list is refused `delivery-invalid: expected local-only or an object`.
  - Evidence: `rg -n "or a list of targets|expected local-only or an object" .skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md .skilled/skills/system-skilled-bots/runtime/lib/...` exit 0: bot-definition-contract.md:34: `delivery` is either `local-only`, which sends nothing, or a list of targets with an optional separate list for failures. definition.ts:296: return { ok: false, reason: 'delivery-invalid', detail: `expected ${LOCAL_ONLY} or an object` };
- **L1-11** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-list-and-search.md:106`: The expected list lines stop at the time, but the list appends a title column derived from the conversation's first human message. Both conversations here therefore list a title after the time.
  - Evidence: `rg -n "const title = conversation.title|const shown = conversationTitle" .skilled/bin/bots.cjs .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` exit 0: bots.cjs:1177: const title = conversation.title !== null ? ` ${conversation.title}` : ''; conversation.ts:937: const shown = conversationTitle(stateRoot, identity, conversationId, messages, known);
- **L1-12** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-delete-and-prune.md:122`: The final list line omits the title column. The remaining `pb-chat` conversation was started with `first talk`, and `bots chat --list` appends that derived title after the time.
  - Evidence: `rg -n "const title = conversation.title|const shown = conversationTitle" .skilled/bin/bots.cjs .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` exit 0: bots.cjs:1177: const title = conversation.title !== null ? ` ${conversation.title}` : ''; conversation.ts:937: const shown = conversationTitle(stateRoot, identity, conversationId, messages, known);
- **L1-13** P2 literal `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:506`: The configuration key table lists the policy keys but omits `drainLanes`, which the config reader accepts as a whole number from 1 to 8 and which the run-control feature documents.
  - Evidence: `rg -n "drainLanes" .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md; echo "guide_exit=$?"; rg -n "drainLanes" .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` exit 0: guide_exit=1 repo-config.ts:69: drainLanes?: number; repo-config.ts:120: 'drainLanes', repo-config.ts:251: if ('drainLanes' in raw) { repo-config.ts:253: if (!isPositiveInteger(lanes) || lanes > DRAIN_LANES_MAX) return invalid('drainLanes', `expected an integer from 1 to ${DRAIN_LANES_MAX}`);
- **L1-14** P2 literal `.skilled/commands/bots/assets/bots-status-auto.yaml:39`: The workflow says activity and routines take only `--json`. The activity verb's option table also accepts `--explain <bot>`, which the CLI handles and which the activity feature documents.
  - Evidence: `rg -n "These two verbs take only --json" .skilled/commands/bots/assets/bots-status-auto.yaml; rg -n "activity: \{ ids: 0" .skilled/bin/bots.cjs` exit 0: bots-status-auto.yaml:39: ... These two verbs take only --json, so --all is refused for them. bots.cjs:285: activity: { ids: 0, options: ['json', 'explain'] },
- **L1-5** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:486`: The chat exit-code list omits exit 6. The CLI defines `waiting: 6` and `sendMessage` returns it when the queued request is deferred; the detailed conversation doc lists exit 6.
  - Evidence: `rg -n "waiting: 6" .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts; rg -n "0 completed, 1 failed, 2 usage, 4 refused and 5 parked" .skilled/skills/system-skilled-bots/feature-catalog/fe...` exit 0: run-context.ts:47: waiting: 6, feature-catalog.md:486: ... The exit is the run's own, 0 completed, 1 failed, 2 usage, 4 refused and 5 parked ...
- **L1-6** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:468`: The catalog says every hub signal is anchored on bot or needs-you. The execution vocabulary class also holds the ordered keyword `~link chat`, which contains neither word, so a request matching only that signal can route to execution without naming a bot.
  - Evidence: `rg -n '"~link chat"' .skilled/skills/system-skilled-bots/hub-router.json` exit 0: 59: "keywords": [..., "~chat bot", "~link chat", "~bot memory", "~bot remember"]
- **L1-7** P2 judgment `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26`: The create aliases are said to include workflow, loop and recipe. The create aliases in mode-registry.json and the create keywords in hub-router.json are `bot recipe` and `a bot from a recipe` (plus `make a bot that triggers when`); they carry no workflow or loop keyword, so a prompt naming only a workflow or loop does not route to create through the hub.
  - Evidence: `rg -n '"aliases": \["author a bot"|"keywords": \["author a bot"' .skilled/skills/system-skilled-bots/mode-registry.json .skilled/skills/system-skilled-bots/hub-router.json` exit 0: ..., "bot definition", "edit a bot", "bot recipe", "a bot from a recipe", "make a bot that triggers when"], hub-router.json:53: "keywords": ["author a bot", "write a bot", "create a bot", "new bot.md", "bot definition", "edit a bot", "bot recipe", "a bot from a recipe", "make a bot that triggers when"]
- **L1-8** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:28`: The hub-routing doc says every signal is anchored on bot or needs-you. The execution class also carries the ordered keyword `~link chat`, so the stated invariant does not hold.
  - Evidence: `rg -n '"~link chat"' .skilled/skills/system-skilled-bots/hub-router.json` exit 0: 59: "keywords": [..., "~chat bot", "~link chat", "~bot memory", "~bot remember"]
- **L1-9** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md:89`: This source-files row describes the activity playbook as checking seven row fields, but the activity row carries ten fields and the playbook itself checks ten.
  - Evidence: `rg -n "seven row fields|ten-field rows|ten fields" .skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md .skilled/skills/system-skilled-bots/manual-testing-playbook/activity/...` exit 0: activity-report.md:89: ... The seven ids in one fixed order and the seven row fields activity-groups-seven-ids.md:3: ... their ten-field rows. activity-groups-seven-ids.md:15: ... their ten-field rows. activity-groups-seven-ids.md:31: ... every JSON row carries ten fields.
- **L4-1** P2 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:363`: The cron-not-first refusal does not require three or more starts. routine.ts returns routine-starts-cron-not-first for any multi-start routine that is neither all-cron nor one cron beside one event, when its single cron start is not first (routine.ts:111,116); a two-entry starts: [manual, cron] file fails it, as the shipped routine-starts-cron-not-first fixture (two entries) does.
  - Evidence: `grep -n "starts.length > 1 && !allCron\|cronCount === 1 && starts" .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` exit 0: 111: if (starts.length > 1 && !allCron && !cronBesideEvent) { 116: if (cronCount === 1 && starts[0]?.kind !== 'cron') {

### D2 Topic checks pass

- **L3-2** P1 judgment `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/README.md:49`: The layout guide says `mod.rs` declares four modules, and its directory tree and key-files table list only frame, pane, overlay and palette. `layout/mod.rs` declares five modules: `chat`, `frame`, `overlay`, `palette` and `pane`. `layout/chat.rs` exists and holds the chat transcript line, row, window and viewer measurement code, but the guide omits it entirely.
  - Evidence: `printf 'layout_mods='; rg -c '^pub mod ' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/mod.rs; printf 'layout_rs='; ls .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout...` exit 0: layout_mods=5 layout_rs= 6
- **L4-2** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:80`: run-context.ts holds exit code 6 (waiting: 6, a chat message saved and queued behind a busy bot), and the CLI's USAGE block, USER-GUIDE and skilled-bot-execution all list seven codes 0-6. The range '0 to 5' is stale; the runner.ts row on line 79 repeats it.
  - Evidence: `grep -n "waiting: 6" .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` exit 0: 47: waiting: 6,

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

### duplicate

- **L4-8** P2 judgment `.skilled/skills/system-skilled-bots/runtime/tests/README.md:37`: The FILES section presents the suite inventory, but it names 78 of the 101 .vitest.ts files in the folder. 23 suites are absent, including chain.vitest.ts, drain-lanes.vitest.ts, first-run-setup.vitest.ts, event-poll-clickup.vitest.ts, provider-wait.vitest.ts, postcheck.vitest.ts, recipe-gate.vitest.ts, until-continue.vitest.ts and the four orphan-*.vitest.ts files, so a reader cannot find the tes... [D2, L4]
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/tests && echo "total=$(ls *.vitest.ts | wc -l | tr -d ' ')" && echo "named=$(grep -oE '[a-z0-9-]+\.vitest\.ts' README.md | sort -u | wc -l | tr -d ' ')"` exit 0: total=101 named=78
  - Critic override: duplicate, lane severity P2. Same doc, same line 37 and same gap as L3-5: runtime/tests/README.md FILES table names 78 of 101 .vitest.ts suites. Both lanes measured documented=78 actual=101.

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`

