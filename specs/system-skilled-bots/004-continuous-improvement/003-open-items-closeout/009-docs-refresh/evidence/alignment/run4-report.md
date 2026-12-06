# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `744bb64dcea268a4f6c9dfc77b7517477274f8c5` to `744bb64dcea268a4f6c9dfc77b7517477274f8c5`, 0 first-parent commits
- Files: 350, of which 52 uncommitted or untracked
- Owners: 4
- Findings: 9 (P0 0, P1 1, P2 8), 6 literal, 0 inferred, 0 outside the scope; 1 more overturned by the critic and not counted
- Open findings: 9 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 350 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 3, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P1 | no | `D2-skill-package` | 0 | 558 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 1082 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 266 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:817`: The child-refusal table says 'Every form of eleven verbs' are refused inside a bot run and lists answer, enable, skill, run, disable, pause, resume, enqueue, drain, schedule, intake, omitting `stop`. `CHILD_REFUSED_VERBS` holds twelve verbs and includes `stop`, and the main dispatch refuses every one of them with `child-write-refused` (exit 2). The same document's verb table at line 103 also recor...
  - Evidence: `sed -n '316p' .skilled/bin/bots.cjs` exit 0: const CHILD_REFUSED_VERBS = new Set(['answer', 'enable', 'skill', 'run', 'disable', 'pause', 'resume', 'stop', 'enqueue', 'drain', 'schedule', 'intake']);
- **L1-2** P2 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:815`: The 'What stays open' cell for `bots chat` names only `--transcript`. The child check refuses a chat only when none of `--transcript`, `--list` or `--search` is given, so `--list` and `--search` stay open as reads too; the file's own verb table at line 96 says so ('`--transcript`, `--list` and `--search` are reads and stay open'). A reader taking the table as the list of open read forms would beli...
  - Evidence: `sed -n '3749p' .skilled/bin/bots.cjs` exit 0: if (parsed.verb === 'chat' && parsed.options.transcript !== true && parsed.options.list !== true && parsed.options.search === undefined && isBotChild(process.env)) {
- **L2-1** P2 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-over-budget.md:128`: The doc pins the checker's shipped output as "sk-git is 32668 bytes, over 16384", but the checker reads the live skill tree (the doc says so itself: "The checker reads skill bodies from its own tree, four folders above the script"), and the current `.skilled/skills/sk-git/SKILL.md` is 33589 bytes, so the printed line is "sk-git is 33589 bytes, over 16384". An operator running turn 6 against the st...
  - Evidence: `node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large | grep '^FAIL: skills-too-large'` exit 0: FAIL: skills-too-large: nightly-digest: sk-git is 33589 bytes, over 16384 (and `wc -c .skilled/skills/sk-git/SKILL.md` prints 33589)
- **NEW-1** P2 literal `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:696`: The `bots: child-write-refused` row enumerates the verbs that print the bare line and omits `stop`, though `stop` is in `CHILD_REFUSED_VERBS` and reaches the same generic refusal that writes only `bots: child-write-refused` (no verb suffix). The two parallel lists in USER-GUIDE (lines 1880 and 2373) both carry `stop`, so this row is the only one that is short a verb. The same cell's read list is a...
  - Evidence: `sed -n '316p;3767,3770p' .skilled/bin/bots.cjs` exit 0: const CHILD_REFUSED_VERBS = new Set(['answer', 'enable', 'skill', 'run', 'disable', 'pause', 'resume', 'stop', 'enqueue', 'drain', 'schedule', 'intake']); ... if (CHILD_REFUSED_VERBS.has(parsed.verb) && isBotChild(process.env)) { process.stderr.write('bots: child-write-refused\n'); return 2;
- **NEW-2** P2 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:93`: The `bots chat` verb-table row names the refused forms as 'A send, a reset, a delete and a prune', leaving out a rename. The chat child check fires for any chat call that carries none of `--transcript`, `--list` or `--search`, so `bots chat <id> --rename <title>` inside a bot run is refused `child-write-refused` with exit 2, exactly as a reset or a prune is. A reader takes the row as the complete ...
  - Evidence: `AI_SESSION_CHILD=1 node .skilled/bin/bots.cjs chat pb-nope --rename "New title"` exit 2: bots: child-write-refused: chat runs no write inside a bot run
- **NEW-3** P2 judgment `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1880`: The guide's list of read forms that stay open inside a bot run (section 8.1 at line 1880, repeated in the reference section at line 2373) names `bots chat --transcript` and `bots chat --list` but not `bots chat --search`, which the child check keeps open beside them. The same guide documents `--search` as a read at line 808, so an author reading the in-run list concludes a search from inside a bot...
  - Evidence: `sed -n '3749p' .skilled/bin/bots.cjs; sed -n '808p' .skilled/skills/system-skilled-bots/USER-GUIDE.md | cut -c1-90` exit 0: if (parsed.verb === 'chat' && parsed.options.transcript !== true && parsed.options.list !== true && parsed.options.search === undefined && isBotChild(process.env)) { - `--search <text>` prints every stored message that holds the text in any of the bot's conversations

### D2 Topic checks pass

- **L1-3** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:486`: The catalog states the interactive chat loop opens when neither `--message` nor `--transcript` is given. The code returns before the loop for every one-shot form: `--list`, `--search`, `--prune`, `--rename`, `--reset` and `--delete` each dispatch their own verb and never reach `chatLoop`. Only a call carrying none of `--message`, `--transcript`, `--list`, `--search`, `--rename`, `--reset`, `--dele...
  - Evidence: `sed -n '1110,1124p' .skilled/bin/bots.cjs` exit 0: ...ons.prune === true) return pruneVerb(...); ... if (parsed.options.transcript === true) return transcriptVerb(...); if (parsed.options.reset === true || parsed.options.delete === true) return removeVerb(chat); if (parsed.options.rename !== undefined) return renameVerb(...); ... return chatLoop(chat);
- **L3-2** P2 judgment `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1151`: The guide presents the `ui-not-built` refusal as a verbatim line ("The three lines read:" in 6.7, and the same quote in 6.1), but the CLI's line carries one more clause after the build command: ", or on macOS download the checked release with bots ui --download". The quoted text omits that clause and ends the build path with a period instead of a comma, so the documented line is not the line the v...
  - Evidence: `rg -n "ui-not-built" .skilled/bin/bots.cjs` exit 0: ...binary at ${bin}. Build it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, or on macOS download the checked release with bots ui --download. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data\n`);

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

### refuted

- **L3-1** P1 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:995`: The guide says a bot run's lease reads stale "after 20 minutes with no refresh", but the runner hands the lease a TTL of 10 minutes (LEASE_HEARTBEAT_TTL_MS = 10 * 60_000), refreshed every 15 s, so a run that dies without releasing its lease frees its bot after 10 minutes, not 20. An operator waiting out a stuck lease using the documented figure waits twice as long as the code requires. [D1, L3]
  - Evidence: `rg -n "LEASE_HEARTBEAT_TTL_MS = " .skilled/skills/system-skilled-bots/runtime/lib/runner.ts; rg -n "after 20 minutes with no refresh" .skilled/skills/system-skilled-bots/USER-GUIDE.md | cut -c1-40` exit 0: 170:const LEASE_HEARTBEAT_TTL_MS = 10 * 60_000; 995:A run holds its bot's lease from bef
  - Critic override: refuted, lane severity P1. The lease's stale rule is twice the TTL, not the TTL. `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:170` sets `LEASE_HEARTBEAT_TTL_MS = 10 * 60_000` and its own doc comment at line 164 says 'The lease a run holds lives this long past its last heartbeat, and reads as stale after twice that'. The rule is implemented in `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts...

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/commands/doctor/assets/doctor-install-presentation.txt`
- `.skilled/commands/doctor/assets/doctor-setup-presentation.txt`
- `.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/messaging-channels.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-items.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/run-delivery.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/requests/request-queue.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/executor-posture-and-secret-guard.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/run-control-and-recovery.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/run-record-and-result-ledger.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/worktree-isolation.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/status/status-index.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/working-place/working-place-line.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/activity-groups-seven-ids.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/actor-on-answer-and-record.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-filter-utcp-config.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-unknown-server.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-authoring/author-and-check-bot.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-authoring/checker-reports-defects.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-authoring/native-runtime-refused.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/agents-md-approval-and-bounds.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/agents-md-before-every-chat.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/alias-address-and-display.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/alias-uniqueness-and-status.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-and-rename.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-cut-and-secret-free.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-goes-with-its-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-alias-bots-column.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-alias-rows-and-notices.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-alias-test-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-at-alias-completion.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-chat-alias-and-title.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-picker-conversation-titles.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-rename-key.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-rename-refusals.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-title-test-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-untrusted-title.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/telegram-alias-address.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/channels/queue-unknown-not-retried.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/at-bot-routing.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-non-approver.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-appends-one-message.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-line-stays-with-its-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-send.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-first-send-and-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-fixture-transcripts-render.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-list-and-search.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-long-markdown-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-markdown-links.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-multi-turn-and-history.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-refused-send.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-scroll-and-jump-to-bottom.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-select-and-copy-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-switch-bot.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/grants-on-the-item.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-first-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-multi-turn-markdown.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/answer_flow/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/common/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/gallery/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/README.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/bad-budget/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/cron-untranslatable/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/duplicate-id/bots/nightly-digest-copy/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/duplicate-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/empty-body/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/executor-kind-native/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/identity-invalid/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-invalid/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-undeclared/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/missing-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/missing-trigger/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/no-identity/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/posture-unhonorable/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/timeout-over-bound/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/unknown-executor-kind/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/unknown-trigger-kind/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-clean/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-clean/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-duplicate-id/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-duplicate-id/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-event-source-unknown/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-event-source-unknown/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-file-invalid/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-file-invalid/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-cycle/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-cycle/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-unknown/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-unknown/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-bot-unknown/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-bot-unknown/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-precheck-mismatch/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-precheck-mismatch/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/worktree-shared-paths-unresolved/bots/nightly-digest/BOT.md`

