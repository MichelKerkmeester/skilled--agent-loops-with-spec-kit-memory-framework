# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `744bb64dcea268a4f6c9dfc77b7517477274f8c5` to `744bb64dcea268a4f6c9dfc77b7517477274f8c5`, 0 first-parent commits
- Files: 350, of which 42 uncommitted or untracked
- Owners: 4
- Findings: 13 (P0 0, P1 8, P2 5), 12 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 13 (0 handed off, 0 rebutted)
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
| pass | P1 | no | `D2-skill-package` | 0 | 595 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 1169 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 300 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **C1** P1 literal `.skilled/skills/system-skilled-bots/feature-catalog/runs/definition-approval.md:27`: `What Gets Approved` says an approval is the hash of the bot's `BOT.md` and the checkout's `bots/config.json`, and `What Gets Refused` names only those two files for `definition-drifted`. The code hashes a third file: `approveDefinition` records `agentsDigest(...)` for `bots/<id>/AGENTS.md`, and `checkApproval` adds `bots/<id>/AGENTS.md` to the `changed` list, so an edit to a bot's AGENTS.md is re...
  - Evidence: `grep -n "agentsDigest" .skilled/skills/system-skilled-bots/runtime/lib/approval.ts` exit 0: 127: agentsDigest: agentsDigest(input.checkoutRoot, input.botId), 166: ...((approval.agentsDigest ?? ABSENT_DIGEST) !== agentsDigest(input.checkoutRoot, input.botId) ? [`bots/${input.botId}/AGENTS.md`] : []),
- **L1-1** P1 literal `.skilled/commands/bots/assets/bots-run-auto.yaml:31`: The `verb` input claims `run` is the default verb "when the first token is a bot id". The CLI has no default verb: `parseArgs` requires a known verb and refuses anything else, so `bots <bot-id>` prints `unknown verb: <id>` to stderr and exits 2 with the usage text. The step that actually runs a bot (line 50) correctly emits `run <bot-id>`, so the default claim is the only wrong part and it misdesc...
  - Evidence: `out=$(node .skilled/bin/bots.cjs nightly-report --repo "$PWD" 2>&1); code=$?; echo "exit=$code"; echo "$out" | head -1` exit 0: exit=2 bots: unknown verb: nightly-report
- **L1-2** P1 literal `.skilled/commands/bots/assets/bots-run-confirm.yaml:33`: Same wrong default as the auto workflow: the `verb` input says `run` is the default when the first token is a bot id. `parseArgs` refuses every non-verb token with `unknown verb: <verb>` and exit 2, so there is no positional fallback to `run`; the verb must always be spelled.
  - Evidence: `grep -n "if (!spec) return { error: \`unknown verb" .skilled/bin/bots.cjs` exit 0: 647: if (!spec) return { error: `unknown verb: ${verb}` };
- **L1-3** P1 literal `.skilled/commands/bots/assets/bots-run-presentation.txt:15`: The presentation contract's Auto Resolution Table repeats the nonexistent default verb: "run (the default when the first token is a bot id)". The CLI's `parseArgs` never treats an unknown first token as `run`; it returns `unknown verb: <token>` and `usageExit` returns 2, so a resolved verb of a bare bot id would fail.
  - Evidence: `out=$(node .skilled/bin/bots.cjs nightly-report --repo "$PWD" 2>&1); code=$?; echo "exit=$code"; echo "$out" | head -1` exit 0: exit=2 bots: unknown verb: nightly-report
- **C2** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/runs/run-control-and-recovery.md:57`: The `stall_minutes` refusal is enumerated as `cli-pi`, `cli-cursor`, `cli-devin` and `cli-mistral-vibe`. The code's set has five members and the first is `native`, which is the default runtime kind a definition gets when it names no `runtime` block, so this is exactly the case a reader is most likely to hit. A bot with no runtime block and `stall_minutes` set is refused `definition.stall_minutes-u...
  - Evidence: `T=$(mktemp -d); mkdir -p "$T/bots/nat"; printf -- '---\nid: nat\ntrigger: {kind: manual}\nstall_minutes: 5\nisolation: shared\ndelivery: local-only\n---\nBody.\n' > "$T/bots/nat/BOT.md"; printf '{"ide...` exit 0: exit=1 FAIL: definition.stall_minutes-unsupported: bots/nat/BOT.md: stall_minutes-unsupported (native writes nothing until it ends, so a stall cannot be told from work)
- **C3** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/foundations/repository-config-and-identity.md:26`: `Config Reading` enumerates what `bots/config.json` can carry and leaves out `drainLanes`, the one key of the eleven the reader accepts that the page never names. `repo-config.ts` parses it as an integer from 1 to 8 and refuses any other value `drainLanes-invalid`, and four other in-scope docs describe it (`feature-catalog/runs/run-control-and-recovery.md` line 61, `feature-catalog.md` line 284, `...
  - Evidence: `grep -n "'drainLanes'" .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts; grep -rn "drainLanes" --include=*.md .skilled/skills/system-skilled-bots/feature-catalog/foundations/` exit 0: 120: 'drainLanes', 251: if ('drainLanes' in raw) { 253: if (!isPositiveInteger(lanes) || lanes > DRAIN_LANES_MAX) return invalid('drainLanes', `expected an integer from 1 to ${DRAIN_LANES_MAX}`); (no match in feature-catalog/foundations)
- **C4** P2 literal `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/README.md:34`: The verb synopsis reads `bots schedule install <id> --repo <path> [--full-access] [--port <n>]`, which offers `--port` to every id the section goes on to list: a bot id, `drain`, `listen:<channel>`, `daemon:signal` and `tunnel:whatsapp`. `--port` is taken only by `intake:<provider>`, the one id this README never names, and every other id refuses it with exit 2, so the documented form cannot run fo...
  - Evidence: `out=$(env -u AI_SESSION_CHILD node .skilled/bin/bots.cjs schedule install nightly-report --port 48000 --repo "$PWD" 2>&1); code=$?; echo "exit=$code"; echo "$out" | head -2` exit 0: exit=2 bots: intake-port-invalid: --port is taken only by schedule install intake:<provider>

### D2 Topic checks pass

- **L1-6** P1 literal `.skilled/commands/README.txt:279`: The confirm-mode FAQ says a create confirm workflow "pauses at each step", contradicting the sentence immediately before it and the workflow it routes to. `bots-create-confirm.yaml` carries exactly one `checkpoint:` block (`draft_written`, after the BOT.md draft and before the handoff), and `create.md` section 6 states `:confirm` runs the same steps and "stops once". A reader planning around a per...
  - Evidence: `grep -c "checkpoint:" .skilled/commands/bots/assets/bots-create-confirm.yaml` exit 0: 1

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml`
- `.skilled/skills/system-skilled-bots/assets/screenshots/components/index.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/foundations/capability-report.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/foundations/repository-config-and-identity.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/requests/request-queue.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/routines/routine-layer.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/definition-approval.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/executor-posture-and-secret-guard.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/run-record-and-result-ledger.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/worktree-isolation.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/scheduling/cron-translation.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/scheduling/missed-slot-accounting.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-filter-utcp-config.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-unknown-server.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/agents-md-approval-and-bounds.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/agents-md-before-every-chat.md`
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
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-delete-and-prune.md`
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
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-to-busy-bot-waits.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-working-then-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/grants-on-the-item.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-first-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-multi-turn-markdown.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/working-place-line.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/worktree-and-delivery/worktree-run-cleans-up.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/answer_flow/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/common/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/gallery/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/README.md`
- `.skilled/skills/system-skilled-bots/runtime/tests/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/ROUTER.md`
- `.skilled/skills/system-skilled-bots/THIRD-PARTY-NOTICES.md`

