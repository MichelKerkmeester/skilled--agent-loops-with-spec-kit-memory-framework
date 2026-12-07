# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `8a7c5044b5741632101d4c583f50b6061b4c8976` to `8a7c5044b5741632101d4c583f50b6061b4c8976`, 0 first-parent commits
- Files: 354, of which 0 uncommitted or untracked
- Owners: 4
- Findings: 9 (P0 0, P1 1, P2 8), 7 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 9 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3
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
| pass | P1 | no | `D2-skill-package` | 0 | 2862 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 2412 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 294 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L3-1** P1 literal `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md:768`: The picker payload is described as having three keys and each conversation as carrying only conversationId and lastMessageAt. `bots chat --list --json` prints four top-level keys, adding `alias`, and each conversation carries `title` and `titleSource` as well; the screen draws those titles in the picker, so a reader of this contract cannot know the fields the verb prints.
  - Evidence: `rg -n "Its three keys are|version: 1, botId, alias|summaries.push\(\{ conversationId" .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md .skilled/bin/bots.cjs .skille...` exit 0: ...pt [--json] | --list [--json]] [--conversation <name>]`. bots.cjs:1167: process.stdout.write(`${JSON.stringify({ version: 1, botId, alias, conversations }, null, 2)}\n`); conversation.ts:938: summaries.push({ conversationId, lastMessageAt: newest.at, title: shown.title, titleSource: shown.source });
- **C-1** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/skill-proposal-review.md:147`: Sibling copy of L2-3 that the lane missed. The failure triage sends the reader to a `skill-proposals` constant in needs-you.ts. needs-you.ts defines no such constant: SKILL_PROPOSALS_BOT_ID is defined in label.ts (line 57) and skill-proposal.ts (line 321) stamps it as the item's botId, so a reader following the triage never finds the sentinel.
  - Evidence: `rg -n "SKILL_PROPOSALS_BOT_ID" .skilled/skills/system-skilled-bots/runtime/lib` exit 0: ... string[] = [DRAIN_SUFFIX, MEMORY_PROPOSALS_BOT_ID, SKILL_PROPOSALS_BOT_ID]; .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:21:import { SKILL_PROPOSALS_BOT_ID } from './label.js'; .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:321: botId: SKILL_PROPOSALS_BOT_ID,
- **C-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/skill-proposal-review.md:168`: The anchor table credits needs-you.ts with writing the review item and its sentinel. needs-you.ts only supplies writeNeedsYouItem; the item, with botId SKILL_PROPOSALS_BOT_ID, is built in skill-proposal.ts (lines 310-340) from the constant in label.ts, the same wrong attribution L2-3 records in memory-proposal-confirm.md.
  - Evidence: `rg -n "from .\./needs-you\.js.|botId: SKILL_PROPOSALS_BOT_ID" .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts` exit 0: 22:import { itemKind, needsYouExpiry, normalizeAnswer, readNeedsYouItem, writeNeedsYouItem } from './needs-you.js'; 321: botId: SKILL_PROPOSALS_BOT_ID,
- **L1-1** P2 judgment `.skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md:32`: This sentence enumerates the flags `bots ui` passes to the screen binary and omits three that it does pass: `--bell-failed`, `--no-mouse` and `--no-motion` (bots.cjs:3654, 3657, 3658). The catalog later describes `--bell-failed` and `--no-motion` only as binary flags, and never mentions `--no-mouse`, so a reader is left believing `bots ui --no-mouse` and `bots ui --bell-failed` are not forwarded, ...
  - Evidence: `rg -n "bell-failed|no-mouse|no-motion" .skilled/bin/bots.cjs` exit 0: ...AG_OPTIONS = new Set([... 'bell-failed', ... 'no-mouse', 'no-motion', ...]); 3654: if (parsed.options['bell-failed'] === true) args.push('--bell-failed'); 3657: if (parsed.options['no-mouse'] === true) args.push('--no-mouse'); 3658: if (parsed.options['no-motion'] === true) args.push('--no-motion');
- **L2-1** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/orphaned-claim-triage.md:105`: The doc explains the absent 'already claimed' line by saying the pass dispatches the put-back claim again. The drain does not dispatch it in that pass: retryRequest puts it back in the inbox with a notBefore 30 seconds or more ahead, the pass's inbox loop skips an entry that is not due, and the pass filters the name out of the reported claimedAtStart list. The request waits for its retry time inst...
  - Evidence: `rg -n "putBack|A claim put back|notDueYet" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` exit 0: ...it once its retry 606: const putBack = new Set<string>(); 631: putBack.add(name); 651: putBack.add(name); 685: if (notDueYet(folders, name, now())) { 807: return { ok: true, value: { lines, claimedAtStart: claimedAtStart.filter((name) => !putBack.has(name)), remaining: listInbox(folders).length } };

### D2 Topic checks pass

- **L2-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-multi-turn-markdown.md:96`: The doc says the run record names the route `llmgateway/glm-5.3-flash`. The record's posture.model is the bare model id the bot declared (`glm-5.3-flash`), set from executor.model; the run record has no route, selector or args field. The composed selector is written in the dispatch receipt beside the record, which is the file the state-root grep finds, as BOT-087 itself states.
  - Evidence: `rg -n "model: executor.model" .skilled/skills/system-skilled-bots/runtime/lib/posture.ts; echo "posture_exit=$?"; rg -n "route|selector|args" .skilled/skills/system-skilled-bots/runtime/lib/run-record...` exit 0: .skilled/skills/system-skilled-bots/runtime/lib/posture.ts:139: posture: { isolation: isolation.value, sandbox, executorKind: kind, model: executor.model, apps: [] }, posture_exit=0 record_exit=1
- **L3-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/status-branch-and-worktree.md:111`: Turn 6 says the meta query prints one line, `schemaVersion=2`. The index build writes three `meta` rows, `schemaVersion`, `builtAt` and `updatedAt`, and the unfiltered `SELECT key, value FROM meta` prints all three, so the documented single-line result never appears.
  - Evidence: `rg -n "SELECT key, value FROM meta|one line reading .schemaVersion|INSERT INTO meta" .skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/status-branch-and-worktree.md .skilled/sk...` exit 0: ...abaseSync}=require("node:sqlite");const db=new DatabaseSync(process.argv[1],{readOnly:true});for(const r of db.prepare("SELECT key, value FROM meta").all())console.log(r.key+"="+r.value)' "$W/state/index/status.sqlite" status-branch-and-worktree.md:111:- Expected: one line reading `schemaVersion=2`.

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/plain/BOT.md`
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

