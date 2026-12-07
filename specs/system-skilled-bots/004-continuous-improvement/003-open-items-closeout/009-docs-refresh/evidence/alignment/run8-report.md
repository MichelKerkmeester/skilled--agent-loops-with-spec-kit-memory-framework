# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `7225bf9e5901f51b093c6015506b96b69c070bda` to `7225bf9e5901f51b093c6015506b96b69c070bda`, 0 first-parent commits
- Files: 354, of which 0 uncommitted or untracked
- Owners: 4
- Findings: 9 (P0 0, P1 2, P2 7), 9 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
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
| pass | P1 | no | `D2-skill-package` | 0 | 2839 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 2506 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 327 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **C-1** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/runs/run-control-and-recovery.md:45`: Sibling of L3-1. The catalog says a recovered orphan goes back with "the drain line reason `claim-recovered`", read as what the operator sees. The drain prints each line through formatDrainLine, which names a reason only for `quarantined` (request-drain.ts:260-262, printed at bots.cjs:960), so a recovered orphan prints `<request id> retry`; `claim-recovered` is only the in-memory DrainLine reason ...
  - Evidence: `sed -n "260,262p;652p" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts; sed -n "960p" .skilled/bin/bots.cjs` exit 0: ... `${line.requestId} quarantined: ${line.reason ?? 'unknown'}` : `${line.requestId} ${line.outcome}`; } lines.push({ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON, runId: null, run: null, reply: null }); for (const line of lines) process.stdout.write(`${drain.formatDrainLine(line)}\n`);
- **C-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/opt-in-orphan-recovery.md:15`: Sibling of L3-1. The scenario overview says the drain line says `retry` with the reason `claim-recovered`, but formatDrainLine prints a reason only for `quarantined` (request-drain.ts:260-262), so the printed line is `<request id> retry` with no reason, as the scenario own expected signal at line 31 already says.
  - Evidence: `sed -n "260,262p;652p" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` exit 0: ...n formatDrainLine(line: DrainLine): string { return line.outcome === 'quarantined' ? `${line.requestId} quarantined: ${line.reason ?? 'unknown'}` : `${line.requestId} ${line.outcome}`; } lines.push({ requestId, outcome: 'retry', reason: RECOVERED_CLAIM_REASON, runId: null, run: null, reply: null });
- **C-3** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-rename-key.md:150`: Sibling of L2-1. The triage line names opening the screen without `--mouse` as a cause of a dead click, but mouse capture is on by default and `--mouse` is a no-op (lib.rs:328-331). Capture is off only under `--no-mouse`, `TERM=dumb` (lib.rs:175-176) or a stdin or stdout that is not a terminal (lib.rs:182-183).
  - Evidence: `sed -n "328,331p;175,176p;182,183p" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` exit 0: ...mouse = false, pub fn with_env_mouse(mut self, term: Option<&OsStr>) -> Args { self.mouse = self.mouse && term != Some(OsStr::new("dumb")); pub fn with_tty_mouse(mut self, stdout_is_terminal: bool, stdin_is_terminal: bool) -> Args { self.mouse = self.mouse && stdout_is_terminal && stdin_is_terminal;
- **L2-1** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/compact-bots-column.md:146`: The triage sentence names opening the screen without `--mouse` as a cause of a dead click. Mouse capture is on by default and `--mouse` is an accepted no-op, so launching without it cannot disable clicks. The only flags/gates that turn capture off are `--no-mouse`, a `TERM` of `dumb`, and a stdout or stdin that is not a terminal.
  - Evidence: `grep -n 'The mouse is on by default\|"--mouse" => {}\|"--no-mouse" =>' .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` exit 0: 328: // The mouse is on by default, so `--mouse` changes nothing and stays accepted for the 330: "--mouse" => {} 331: "--no-mouse" => args.mouse = false,
- **L3-1** P2 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1089`: The guide says the drain line names `claim-recovered` for a recovered orphan. The drain prints only `<request id> retry` for a retry outcome: `formatDrainLine` emits the reason only for `quarantined`, and the recovery reason is carried in the request/record, not on the line.
  - Evidence: `rg -n "claim-recovered" .skilled/skills/system-skilled-bots/USER-GUIDE.md .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts; rg -n "export function formatDrainLine" -A2 .skilled/skills/...` exit 0: ...drain.ts:163:export const RECOVERED_CLAIM_REASON = 'claim-recovered'; request-drain.ts:260:export function formatDrainLine(line: DrainLine): string { 261- return line.outcome === 'quarantined' ? `${line.requestId} quarantined: ${line.reason ?? 'unknown'}` : `${line.requestId} ${line.outcome}`; 262-}

### D2 Topic checks pass

- **L3-2** P1 literal `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:54`: The reference lists the exit of `bots chat --message` as only 0, 1 and 5. A send whose request is deferred behind a busy bot is saved and exits 6: `sendMessage` returns `EXIT_CODES.waiting` on a `deferred` drain outcome. The same file's exit table and the mode README already document exit 6, so this sentence is stale.
  - Evidence: `rg -n "line.outcome === 'deferred'|EXIT_CODES.waiting" .skilled/bin/bots.cjs | head -5; rg -n "The exit of .--message. is the run's own" .skilled/skills/system-skilled-bots/skilled-bot-execution/refer...` exit 0: .skilled/bin/bots.cjs:1471: if (line.outcome === 'deferred') { .skilled/bin/bots.cjs:1473: return chat.rt.runner.EXIT_CODES.waiting; run-queue-and-answer.md:54: ... The exit of `--message` is the run's own: 0 completed, 1 failed and 5 parked on a question

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/worktree-and-delivery/desktop-delivery-recorded.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/README.md`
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
- `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/bad-budget/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/clean/bots/nightly-digest/BOT.md`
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
- `.skilled/skills/system-skilled-bots/scripts/fixtures/reserved-id/bots/nightly-digest/BOT.md`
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
- `.skilled/skills/system-skilled-bots/shared/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md`
- `.skilled/skills/system-skilled-bots/THIRD-PARTY-NOTICES.md`
- `README.md`

