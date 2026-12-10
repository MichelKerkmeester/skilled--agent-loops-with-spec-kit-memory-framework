# Iteration 12: `/bots:run` result path

Timestamp: 2026-12-09 22:53:44 UTC

## Focus
Frontier node F-1-004 (depth 1, scope runtime/lib (installer, systemd-seams, systemd-render, plist-render, event-intake, event-adapters, routine, delivery, status)): Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.

The strategy's Next Focus F-2-008 repeats the exhausted recovery/prune-API search. Following iteration 11's recommendation, I checked one of the four `/bots` commands from input resolution through CLI result handling. This is a narrow operator-visible-output check, not a new queue or runtime recovery search.

## Findings
1. **Observation — `/bots:run` preserves the meaningful exit outcomes and next steps.** The router separates execution from presentation, and its workflow reads the CLI exit code; the presentation contract prints the code and meaning, quotes CLI output on failure, and directs exit 5 to `/bots:status` and exit 6 to the chat transcript; the reference and CLI agree that exit 5 means a parked needs-you item and exit 6 means a saved chat message waiting for a free bot (`.skilled/commands/bots/run.md:38-73`, `.skilled/commands/bots/assets/bots-run-presentation.txt:70-102`, `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75-90`, `.skilled/bin/bots.cjs:204-209`). I found no result-path failure that meets the packet's recommendation bar, so no change is recommended from this check. This does not claim that every command or every runtime execution path is failure-free. [SOURCE: .skilled/commands/bots/run.md:38-73; .skilled/commands/bots/assets/bots-run-presentation.txt:70-102; .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75-90; .skilled/bin/bots.cjs:204-209]

## Ruled Out
- Adding a new exit-5 or exit-6 result message to `/bots:run`; the existing presentation already distinguishes each outcome and names its next step.

## Dead Ends
- None. The run command's router, workflow and presentation assets were present and internally aligned for the reviewed exit outcomes.

## Edge Cases
- Ambiguous input: F-1-004 is the required parent marker; I selected the `/bots:run` result surface from iteration 11's next-focus recommendation. The strategy's F-2-008 is not retried because its recovery/prune search is exhausted.
- Contradictory evidence: None found in the reviewed route, presentation contract, exit-code reference and CLI usage text.
- Missing dependencies: None.
- Partial success: This is a bounded documentation and source-path check. It confirms the represented result mapping but does not execute a bot or validate runtime delivery.
- Convergence telemetry: The graph returned STOP_BLOCKED with source-diversity and uncovered-question blockers. The configured stop policy is max-iterations, so this vote does not stop the run before the twelfth iteration.

## Sources Consulted
- `.skilled/commands/bots/run.md:38-73`
- `.skilled/commands/bots/assets/bots-run-auto.yaml:1-2,44-59`
- `.skilled/commands/bots/assets/bots-run-presentation.txt:70-102`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75-90`
- `.skilled/bin/bots.cjs:204-209`
- `.skilled/commands/deep/assets/deep-research.yaml:1100-1150`
- `deep-research-config.json` (lineage-local configuration; max-iterations stop policy)

## Assessment
- New information ratio: 0.5
- Questions addressed: Does the `/bots:run` result path hide the distinct outcomes for a parked question or a message queued behind a busy bot?
- Questions answered: Yes. Exit 5 and exit 6 remain distinct in the CLI contract, user-visible result and next-step guidance.

## Reflection
- What worked and why: Reading the router, selected workflow, presentation contract and CLI exit-code reference together let me check whether the user-visible result stays connected to the runtime outcome.
- What did not work and why: None of the reviewed sources showed a failure; this pass closes only the `/bots:run` result surface and does not generalize to the other three commands.
- What I would do differently: If future evidence shows a mismatch, trace that exact code through the selected command workflow and presentation asset before proposing a change.

## Recommended Next Focus
The configured 12-iteration cap is reached. Synthesize the evidence from all iteration files, rank only recommendations with a concrete failure, `path:line` evidence, a reason the current design is insufficient and a smallest change, and keep remaining observations out of the recommendation list.
