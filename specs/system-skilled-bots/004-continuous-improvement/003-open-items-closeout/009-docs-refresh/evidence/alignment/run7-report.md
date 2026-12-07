# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `a82dde1b90ffb5828df474da3ceb9598431930b5` to `a82dde1b90ffb5828df474da3ceb9598431930b5`, 0 first-parent commits
- Files: 354, of which 0 uncommitted or untracked
- Owners: 4
- Findings: 18 (P0 0, P1 2, P2 16), 16 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 18 (0 handed off, 0 rebutted)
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
| pass | P1 | no | `D2-skill-package` | 0 | 2949 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 2558 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 303 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 literal `.skilled/commands/bots/assets/bots-status-confirm.yaml:50`: The confirm workflow says the activity and routines verbs take only --json, but the CLI's activity verb also accepts --explain <bot> (VERB_SPECS.activity options are json and explain, and the auto workflow at line 39 was corrected to say so). Only the routines verb is limited to --json. The same stale 'only --json' wording also remains in the flags inputs of both status YAMLs and the presentation ...
  - Evidence: `rg -n "activity \[--json\]|activity: \{ ids|options.explain|These two verbs" .skilled/bin/bots.cjs .skilled/commands/bots/assets/bots-status-auto.yaml .skilled/commands/bots/assets/bots-status-confirm...` exit 0: ...mands/bots/assets/bots-status-auto.yaml:39: - "... These two verbs take no --all, and the routines verb takes only --json; the activity verb also takes --explain <bot>." .skilled/commands/bots/assets/bots-status-confirm.yaml:50: - "... These two verbs take only --json, so --all is refused for them."
- **C-1** P2 literal `.skilled/commands/bots/assets/bots-status-auto.yaml:31`: Sibling copy of L1-2 that the lanes left without a fix: the flags input says activity takes only --json, but VERB_SPECS.activity accepts json and explain and the CLI help prints 'activity [--json] [--explain <bot>]'. The same file's line 39 already says the activity verb also takes --explain <bot>, so the file contradicts itself.
  - Evidence: `rg -n "only --json for activity|activity: \{ ids|' activity \[--json\]" .skilled/bin/bots.cjs .skilled/commands/bots/assets/bots-status-auto.yaml .skilled/commands/bots/assets/bots-status-confirm.yaml` exit 0: ...ty: { ids: 0, options: ['json', 'explain'] }, .skilled/commands/bots/assets/bots-status-auto.yaml:31: flags: "Optional. ... and only --json for activity and routines. ..." .skilled/commands/bots/assets/bots-status-confirm.yaml:33: flags: "Optional. ... and only --json for activity and routines. ..."
- **C-2** P2 literal `.skilled/commands/bots/assets/bots-status-confirm.yaml:33`: Sibling copy of L1-2 in the confirm workflow's flags input: it says activity takes only --json, while bots.cjs:285 accepts json and explain for activity.
  - Evidence: `rg -n "only --json for activity|activity: \{ ids|' activity \[--json\]" .skilled/bin/bots.cjs .skilled/commands/bots/assets/bots-status-auto.yaml .skilled/commands/bots/assets/bots-status-confirm.yaml` exit 0: ...ty: { ids: 0, options: ['json', 'explain'] }, .skilled/commands/bots/assets/bots-status-auto.yaml:31: flags: "Optional. ... and only --json for activity and routines. ..." .skilled/commands/bots/assets/bots-status-confirm.yaml:33: flags: "Optional. ... and only --json for activity and routines. ..."
- **C-3** P2 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1430`: Same class of error as L3-1, on the answer panel: the guide says the panel is capped at 100 columns and 17 rows and is 17 rows at 80x24. layout/overlay.rs sizes it with dock(main, rows): its height is the content rows plus a rule row and a blank row (from 20 pane rows), never more than the main pane, and its width is main.width - PANEL_MARGIN with no cap. PANEL_MAX_COLS is read only by state/help....
  - Evidence: `rg -n 'PANEL_MAX_COLS|PROMPT_MAX_ROWS' .skilled/skills/system-skilled-bots/runtime/bots-tui/src; rg -n 'fn dock' -A 14 .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs` exit 0: ...ay: `DETAIL_BAND`, `PROMPT_MAX_ROWS` and `PROMPT_LABEL` ... 179:pub fn dock(main: Rect, content_rows: u16) -> (Rect, Rect) { 180: let height = content_rows 181: .saturating_add(rule_rows(main)) 182: .saturating_add(gap_rows(main)) 183: .min(main.height); 189: main.width.saturating_sub(PANEL_MARGIN),
- **C-4** P2 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:704`: Sibling of L3-2 and L3-3 the lanes missed: the architecture says src/cli/ is the only module that starts a child process and every child is node bots.cjs. data.rs:544 spawns git ls-files for the @ file picker, external_editor.rs:223 spawns $VISUAL/$EDITOR, and cli/parse.rs run_helper (called from clipboard.rs and app.rs) starts clipboard and opener tools, so neither half holds.
  - Evidence: `rg -n 'Command::new' .skilled/skills/system-skilled-bots/runtime/bots-tui/src; rg -n 'fn run_helper|run_helper\(' .skilled/skills/system-skilled-bots/runtime/bots-tui/src` exit 0: ...ommand::new(program); src/cli/parse.rs:158:pub fn run_helper(program: &str, args: &[String], input: Option<&str>) -> Result<(), String> { src/clipboard.rs:120: match run_helper(&one.program, &one.args, Some(text)) { src/app.rs:181: if let Err(reason) = crate::cli::run_helper(&program, &args, None) {
- **C-5** P2 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:156`: The directory tree comment repeats the claim L3-2 fixes in src/README.md: src/cli/ is labelled the only module that starts a child process, while data.rs and external_editor.rs each spawn one.
  - Evidence: `rg -n 'Command::new' .skilled/skills/system-skilled-bots/runtime/bots-tui/src; rg -n 'fn run_helper|run_helper\(' .skilled/skills/system-skilled-bots/runtime/bots-tui/src` exit 0: ...ommand::new(program); src/cli/parse.rs:158:pub fn run_helper(program: &str, args: &[String], input: Option<&str>) -> Result<(), String> { src/clipboard.rs:120: match run_helper(&one.program, &one.args, Some(text)) { src/app.rs:181: if let Err(reason) = crate::cli::run_helper(&program, &args, None) {
- **C-6** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/README.md:17`: L3-3 fixed the boundary table at line 101 of this README but the overview paragraph keeps the same false claim: 'No other module in the crate builds a `Command`'. data.rs:544 and external_editor.rs:223 each build one.
  - Evidence: `rg -n 'Command::new' .skilled/skills/system-skilled-bots/runtime/bots-tui/src; rg -n 'fn run_helper|run_helper\(' .skilled/skills/system-skilled-bots/runtime/bots-tui/src` exit 0: ...ommand::new(program); src/cli/parse.rs:158:pub fn run_helper(program: &str, args: &[String], input: Option<&str>) -> Result<(), String> { src/clipboard.rs:120: match run_helper(&one.program, &one.args, Some(text)) { src/app.rs:181: if let Err(reason) = crate::cli::run_helper(&program, &args, None) {
- **C-7** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/README.md:3`: The frontmatter description calls cli/ 'The one folder that starts a child process', the same claim L3-3 corrects in the body; data.rs and external_editor.rs start children too.
  - Evidence: `rg -n 'Command::new' .skilled/skills/system-skilled-bots/runtime/bots-tui/src; rg -n 'fn run_helper|run_helper\(' .skilled/skills/system-skilled-bots/runtime/bots-tui/src` exit 0: ...ommand::new(program); src/cli/parse.rs:158:pub fn run_helper(program: &str, args: &[String], input: Option<&str>) -> Result<(), String> { src/clipboard.rs:120: match run_helper(&one.program, &one.args, Some(text)) { src/app.rs:181: if let Err(reason) = crate::cli::run_helper(&program, &args, None) {
- **L1-2** P2 literal `.skilled/commands/bots/assets/bots-status-presentation.txt:16`: The flags row tells the reader that activity accepts only --json, but bots activity also accepts --explain <bot>. The same sentence is copied into bots-status-auto.yaml:31 and bots-status-confirm.yaml:33.
  - Evidence: `rg -n "activity \[--json\]|activity: \{ ids|options.explain" .skilled/bin/bots.cjs` exit 0: .skilled/bin/bots.cjs:169: ' activity [--json] [--explain <bot>]', .skilled/bin/bots.cjs:285: activity: { ids: 0, options: ['json', 'explain'] }, .skilled/bin/bots.cjs:3157: if (typeof options.explain === 'string') {
- **L1-3** P2 literal `.skilled/commands/bots/assets/bots-run-presentation.txt:99`: The exit-6 next step sends the reader to /bots:status to 'Read the conversation again', but the status route runs only status, inbox, activity and routines, none of which reads a conversation; only bots chat --transcript/--list/--search does. The suggested command succeeds but cannot show the waiting message. The run route's own chat step only sends --message.
  - Evidence: `rg -n "When the verb is chat|--transcript|Run node .skilled/bin/bots.cjs status|activity --repo|routines --repo" .skilled/commands/bots/assets/bots-run-auto.yaml .skilled/commands/bots/assets/bots-sta...` exit 0: ...ines ..." .skilled/bin/bots.cjs:93: ' chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]', .skilled/commands/bots/assets/bots-run-auto.yaml:54: - "When the verb is chat, run node .skilled/bin/bots.cjs chat {bot_id} --message '{message}' --repo \"{repo}\"."
- **L1-4** P2 judgment `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:454`: The architecture says six sources feed the queue and enumerates them, but the routine continuation is a seventh: runner.ts defines CONTINUE_SOURCE = 'continue' and queues the next continuation through enqueueRequest. The run-control feature documents that continuation, so the count and the list are stale.
  - Evidence: `rg -n -i "six sources feed|Every producer|CONTINUE_SOURCE =|source: CONTINUE_SOURCE" .skilled/skills/system-skilled-bots/ARCHITECTURE.md .skilled/skills/system-skilled-bots/feature-catalog/requests/re...` exit 0: ...sage, a workflow step the drain queues and one provider's event intake) writes the same request record ... .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:226:export const CONTINUE_SOURCE = 'continue'; .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:2112: source: CONTINUE_SOURCE,
- **L1-5** P2 judgment `.skilled/skills/system-skilled-bots/feature-catalog/requests/request-queue.md:18`: The 'Every producer' list names six producers but omits the routine continuation, which the runner queues with source `continue` through the same request record. The list claims to be exhaustive, so the continuation belongs in it.
  - Evidence: `rg -n -i "six sources feed|Every producer|CONTINUE_SOURCE =|source: CONTINUE_SOURCE" .skilled/skills/system-skilled-bots/ARCHITECTURE.md .skilled/skills/system-skilled-bots/feature-catalog/requests/re...` exit 0: ...sage, a workflow step the drain queues and one provider's event intake) writes the same request record ... .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:226:export const CONTINUE_SOURCE = 'continue'; .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:2112: source: CONTINUE_SOURCE,
- **L3-1** P2 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1304`: The command-menu panel is described as taking the body's whole height, as `the body's width less two columns, capped at 100`, and as carrying its count on the top border as `<n> matches` / `<selected> of <n>` / `0 matches`. The code does none of the three: `menu()` builds a content-sized panel (`MENU_HEAD_ROWS` + entries + optional confirm) and `dock()` only clamps it to the pane, so a filtered me...
  - Evidence: `rg -n 'let count = format!|PANEL_MAX_COLS|as tall as its own content' src/components/palette_panel.rs src/style/metrics.rs src/state/help.rs src/layout/palette.rs` exit 0: ...pane, as tall as its own content. src/components/palette_panel.rs:125: let count = format!("{at} of {}", entries.len()); src/layout/palette.rs:83:/// The menu is as tall as its own content, so the panel takes its head, the entries the pane can src/state/help.rs:146: .min(usize::from(PANEL_MAX_COLS))

### D2 Topic checks pass

- **L3-2** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/README.md:18`: The module-responsibility sentence says `cli/` is the only module that starts a child process. Two production modules outside `cli/` spawn children: `data.rs` starts `git ls-files` for the `@` file picker (`list_files` is called from `app.rs`), and `external_editor.rs` starts `$VISUAL`/`$EDITOR` for `Ctrl+G`. The test import table `tests/architecture.rs` enforces no such rule, so the claim is fals...
  - Evidence: `rg -n 'Command::new\(git\)|Command::new\(program\)' src/data.rs src/external_editor.rs` exit 0: src/external_editor.rs:223: let status = Command::new(program) src/data.rs:544: let mut child = std::process::Command::new(git)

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
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/README.md`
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
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/ROUTER.md`

