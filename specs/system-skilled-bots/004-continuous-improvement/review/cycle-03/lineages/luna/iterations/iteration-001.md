# Review Iteration 001

## Dispatcher

- Session: fanout-luna-1796348560447-gbirdp, generation 1, lineage new.
- Executor: cli-codex, model gpt-6-luna.
- Target slice: /bots:create and /bots:run command assets inside the dispatcher-bound scope.
- Dimension: correctness.
- Operator review focus addressed: compared workflow command lines, subverb/argument contracts, auto/confirm parity, presentation text, metadata and exit-code mapping against the CLI and owning mode references.

## Files Reviewed

- [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-create-confirm.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-create-presentation.txt:1]
- [SOURCE: .skilled/commands/bots/create.md:1]
- [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:1]
- [SOURCE: .skilled/commands/bots/assets/bots-run-presentation.txt:1]
- [SOURCE: .skilled/commands/bots/run.md:1]

## Findings - New

### P0 Findings

- None.

### P1 Findings

- None.

### P2 Findings

1. **Channel setup is missing from the /bots:run workflow input contract** -- .skilled/commands/bots/assets/bots-run-auto.yaml:38; .skilled/commands/bots/assets/bots-run-confirm.yaml:40; .skilled/commands/bots/assets/bots-run-presentation.txt:22 -- The router lists channel setup, and the CLI parser accepts it, but the auto/confirm workflow and presentation input lists name only link, unlink, roster, list, send, drain and listen. This leaves the supported setup operation outside the guided input contract. [SOURCE: .skilled/commands/bots/run.md:15] [SOURCE: .skilled/bin/bots.cjs:128] [SOURCE: .skilled/bin/bots.cjs:506] [SOURCE: .skilled/bin/bots.cjs:521] [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:32]

Finding class: correctness
Scope proof: The mismatching workflow and presentation lines are in the pre-bound target; the router, CLI and mode packet were read as comparators only.
Affected surface hints: /bots:run channel setup; channel first-run onboarding; auto/confirm input parity.
Case: An operator requests /bots:run channel setup telegram; the router recognizes it, but the guided channel_args contract excludes setup, so the route may fail to resolve this supported operation. The CLI typed-yes prompt remains an inner safety gate.

## Traceability Checks

- spec_code: FAIL (hard). The /bots:run workflow/presentation contract omits a channel subverb supported by its router, CLI and owning mode packet. [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:38] [SOURCE: .skilled/commands/bots/run.md:15] [SOURCE: .skilled/bin/bots.cjs:506] [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:32]
- checklist_evidence: notApplicable. The declared 21-file scope is command docs, workflow/presentation assets and command metadata, with no acceptance checklist. [SOURCE: specs/system-skilled-bots/004-continuous-improvement/review/cycle-03/lineages/luna/review-scope-files.txt:1]
- skill_agent, agent_cross_runtime, feature_catalog_code and playbook_capability: notApplicable to this command-only pass; their surfaces are outside the declared scope.

## Integration Evidence

- .skilled/bin/bots.cjs:128, .skilled/bin/bots.cjs:506 and .skilled/bin/bots.cjs:521 show the CLI help and parser support channel setup.
- .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:32 describes channel setup and its typed-yes approval before installs.
- .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75 supplies the exit-code meanings matched by both run workflow variants.

## Edge Cases

- The lineage steer file was absent before this iteration. The packet handover and resource map are absent; implementation-summary.md, spec.md and decision-record.md were read during initialization.
- The generic channel_args pass-through may allow a caller to include setup despite its omission from the enumerated input list; this limits impact and supports P2 severity.
- Channel setup itself asks for a typed yes before any install, so its CLI safety gate remains present. This review found no command-file contradiction about that inner gate.
- The remaining 13 pre-bound command files are reserved for iteration 2 under maxIterations=2. This iteration does not claim coverage of them.

## Confirmed-Clean Surfaces

- Create auto/confirm use the same file target and leave the checker to /doctor:bots; confirm adds the declared draft-written checkpoint. [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:21] [SOURCE: .skilled/commands/bots/assets/bots-create-confirm.yaml:48]
- Run auto and confirm use the same command sequence and exit-code interpretation; confirm inserts its checkpoint before the first CLI verb. [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:49] [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:50] [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:57] [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75]
- The create command description and argument-hint match the /bots:create metadata entry; the run entry also matches. [SOURCE: .skilled/commands/bots/create.md:2] [SOURCE: .skilled/skills/system-skilled-bots/command-metadata.json:5] [SOURCE: .skilled/commands/bots/run.md:2] [SOURCE: .skilled/skills/system-skilled-bots/command-metadata.json:53]

## Ruled Out

- No create workflow path runs the bots CLI: both variants state they run no shell command/CLI verb, consistent with the router's no-Bash boundary.
- No missing run confirm gate: the checkpoint precedes every CLI command and matches the presentation point.
- No run exit-code mismatch: the command assets and run mode reference agree on codes 0 through 5.

## Next Focus

- Dimension: security
- Focus area: compare schedule, status and doctor command behavior with the CLI/runtime and owning mode packets; finish metadata alignment.
- Reason: verify read-only boundaries, confirmation gates, identifier/flag handling and the /doctor:bots checker path.
- Rotation status: correctness completed; security next, with traceability and maintainability remaining if the iteration cap permits.
- Blocked/productive carry-forward: direct command-to-handler tracing is productive; no approach is exhausted.
- Required evidence: command-file line plus contradicting CLI or mode-packet line for every reported mismatch.

## Verdict

P0=0, P1=0, P2=1; this pass contains no P0 or P1, so its iteration verdict is PASS. Convergence ratio: 1.0 (one new P2 weighted by one).

Review verdict: PASS
