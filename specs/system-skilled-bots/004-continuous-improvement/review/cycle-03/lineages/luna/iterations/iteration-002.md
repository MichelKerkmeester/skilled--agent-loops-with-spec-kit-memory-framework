# Review Iteration 002

## Dispatcher

- Session: fanout-luna-1796348560447-gbirdp, generation 1, lineage new.
- Executor: cli-codex, model gpt-6-luna.
- Target slice: schedule, status and doctor command assets plus command metadata inside the dispatcher-bound scope.
- Dimension: security.
- Operator review focus addressed: compared command lines, identifiers, flags, argument hints, auto/confirm parity, presentation, exit mapping and checker paths against the CLI and owning mode packets; checked read-only boundaries and confirm gates.

## Files Reviewed

- [SOURCE: specs/system-skilled-bots/004-continuous-improvement/review/cycle-03/lineages/luna/steer.md] (checked before iteration; absent)
- [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-schedule-confirm.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-schedule-presentation.txt:1]
- [SOURCE: .skilled/commands/bots/schedule.md:1]
- [SOURCE: .skilled/commands/bots/assets/bots-status-auto.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-status-confirm.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-status-presentation.txt:1]
- [SOURCE: .skilled/commands/bots/status.md:1]
- [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:1]
- [SOURCE: .skilled/commands/doctor/assets/doctor-bots-confirm.yaml:1]
- [SOURCE: .skilled/commands/doctor/assets/doctor-bots-presentation.txt:1]
- [SOURCE: .skilled/commands/doctor/bots.md:1]
- [SOURCE: .skilled/skills/system-skilled-bots/command-metadata.json:1]

## Findings - New

### P0 Findings

- None.

### P1 Findings

- None.

### P2 Findings

1. **Carried forward: Channel setup is missing from the /bots:run workflow input contract** -- .skilled/commands/bots/assets/bots-run-auto.yaml:38; .skilled/commands/bots/assets/bots-run-confirm.yaml:40; .skilled/commands/bots/assets/bots-run-presentation.txt:22 -- The router, CLI and mode packet expose channel setup, while both workflow inputs and the presentation input list name only link, unlink, roster, list, send, drain and listen. The generic channel_args pass-through may still allow the subverb, so this remains P2. [SOURCE: .skilled/commands/bots/run.md:15] [SOURCE: .skilled/bin/bots.cjs:506] [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:32]

Finding class: correctness
Scope proof: The mismatching workflow and presentation lines are in the pre-bound target; the router, CLI and mode packet are read-only comparators.
Affected surface hints: /bots:run channel setup; channel first-run onboarding; auto/confirm input parity.
Case: An operator requests /bots:run channel setup telegram; the router recognizes it, but the guided channel_args contract excludes setup, so the route may fail to resolve this supported operation. The CLI typed-yes prompt remains an inner safety gate.

2. **The status argument hint overstates where --all is accepted** -- .skilled/commands/bots/status.md:3; .skilled/skills/system-skilled-bots/command-metadata.json:156 -- Both hints list --all beside every view, while the CLI allows it only for status and inbox and the mode packet says the same. The status workflow input separately documents this restriction, so the mismatch leads to a usage refusal rather than a broader read. [SOURCE: .skilled/commands/bots/assets/bots-status-auto.yaml:31] [SOURCE: .skilled/bin/bots.cjs:194] [SOURCE: .skilled/bin/bots.cjs:255] [SOURCE: .skilled/bin/bots.cjs:256] [SOURCE: .skilled/bin/bots.cjs:257] [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md:52]

Finding class: correctness
Scope proof: The argument hint and metadata are in the pre-bound command-file target; the status CLI parser and owning mode packet are read-only comparators.
Affected surface hints: /bots:status argument-hint; command-metadata.json /bots:status entry; activity and routines flags.
Case: `/bots:status activity --all` is suggested by the generic hint and metadata, but the activity parser accepts only --json and refuses --all.

## Traceability Checks

- spec_code: FAIL (hard). The /bots:status argument hint and metadata allow `--all` for every view, while the CLI and status mode allow it only for `status` and `inbox`. [SOURCE: .skilled/commands/bots/status.md:3] [SOURCE: .skilled/skills/system-skilled-bots/command-metadata.json:156] [SOURCE: .skilled/bin/bots.cjs:255] [SOURCE: .skilled/bin/bots.cjs:256] [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md:52]
- checklist_evidence: notApplicable. The declared 21-file target contains command docs, workflow/presentation assets and metadata, not an acceptance checklist. [SOURCE: specs/system-skilled-bots/004-continuous-improvement/review/cycle-03/lineages/luna/review-scope-files.txt:1]
- skill_agent, agent_cross_runtime, feature_catalog_code and playbook_capability: notApplicable to this command-only pass; their surfaces are outside the declared scope.

## Integration Evidence

- `.skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md:52-53` limits `--all` to `status` and `inbox`; `.skilled/bin/bots.cjs:194,255-257` gives `activity` and `routines` only `--json`.
- `.skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md:53,68-70` restricts the route to four read verbs and excludes `--rebuild`/`--unregister`; `.skilled/commands/bots/assets/bots-status-auto.yaml:38-43` and `bots-status-confirm.yaml:49-54` use those reads and name rebuild as an operator action only.
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md:38-46` defines preview, install, job identifiers, enable/disable, pause/resume, uninstall and exit codes; `.skilled/bin/bots.cjs:596-604,3439-3456` confirms the argument parser and job-only enable/disable path.
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:19-25,414-429` confirms the positional checkout root, optional `--strict`, and exit codes 0/1/2 used by `doctor-bots-auto.yaml:36-39` and `doctor-bots-confirm.yaml:47-50`.
- `.skilled/bin/bots.cjs:2120-2130` confirms `setup --check --json` reads local state and returns its check status; both doctor workflow variants invoke that form with `--repo`.
- Schedule, status and doctor confirm YAMLs place their checkpoint before the first CLI/checker command; each presentation contract describes that same point.

## Edge Cases

- The lineage steer file was absent before this iteration. The reviewed command scope was unchanged from its dispatcher-bound manifest.
- The status workflow itself limits `--all` correctly, and the CLI refuses the over-broad hint combination; impact is a usage error, supporting P2 severity.
- The status command uses only the four documented read verbs. Its YAML and router disclose that status/activity reads can refresh the status index; the review found no hidden mutating verb or route to `--rebuild`/`--unregister`.
- The doctor checker and `setup --check --json` are read-only; the setup leg does not change the checker-derived STATUS. Confirm mode adds a checkpoint before checks.
- The command metadata contains the four `/bots:*` hub commands; `/doctor:bots` routes through the separate doctor route table, so its absence from that hub metadata list was not treated as a mismatch.
- No command, runtime, CLI or mode-packet files were modified.

## Confirmed-Clean Surfaces

- Schedule auto and confirm share the same command sequence, identifiers, optional flags and exit mapping; confirm adds one checkpoint before the verb. The presentation contract matches both.
- Status auto and confirm share the four read verbs and flag restrictions; confirm inserts one checkpoint before the read. The presentation and status mode agree on read-only behavior.
- Doctor auto and confirm use the same checker path, positional root, strict flag, setup-check command and status mapping; confirm inserts one checkpoint before the checker.
- `/bots:schedule` and `/bots:status` descriptions and argument hints match their entries in `command-metadata.json`. The `/bots:create` and `/bots:run` entries were checked in iteration 1.
- Checker exit 0/1/2 maps to pass/warn/fail as the checker documents. `setup --check --json` exit 0/1 is rendered as complete/step-left without changing the checker status.

## Ruled Out

- No schedule install flag-order mismatch: the CLI parser accepts the YAML's `--repo`, `--full-access`, `--port` and `--team` forms, with the stated action/id restrictions.
- No supported-job identifier mismatch: `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>` and `drain` are described consistently across the command workflow and scheduling mode; unsupported flag/action combinations are refused by the CLI.
- No read-only workflow invokes a mutating verb. Status uses `status`, `activity`, `inbox` and `routines`; doctor uses the checker and `setup --check --json`.
- No missing confirm checkpoint or auto/confirm command divergence in schedule, status or doctor.
- No doctor checker script-path, root-argument, strict-flag or exit-code mismatch.
- No metadata mismatch for the four `/bots:*` command descriptions and hints; the status hint's accepted-flag scope is the one exception, tracked above.

## Next Focus

- Dimension: traceability
- Focus area: reconcile the remaining cross-references across the 21 command files, CLI and mode packets.
- Reason: traceability and maintainability remain unreviewed, but the configured two-iteration cap is reached after this pass.
- Rotation status: correctness and security completed; traceability next; maintainability remains unreviewed.
- Blocked/productive carry-forward: direct command-to-handler tracing was productive; the max-iteration stop prevents another pass.
- Required evidence: command-file line plus contradicting CLI or mode-packet line for every reported mismatch.

## Verdict

P0=0, P1=0, P2=2 active; no active P0 or P1 remains, so the iteration verdict is PASS. The status-hint mismatch is a usage refusal; the existing run finding remains open. Promotion still has the `spec_code` traceability gate failure recorded above. New severity weight is 1 against 2 active P2 findings, for a convergence ratio of 0.5.

Review verdict: PASS
