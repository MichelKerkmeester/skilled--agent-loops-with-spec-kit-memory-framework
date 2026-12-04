DEEP-REVIEW
Resolved route: mode=review; target_agent=@deep-review; execution=single_review_iteration; state_source=externalized_files; do_not_switch_mode=true

## STATE

STATE SUMMARY (auto-generated):
Iteration: 1 of 2
Dimension: correctness
Prior Findings: P0=0 P1=0 P2=0
Dimension Coverage: none (0/4)
Traceability: core=pending overlay=pending
Resource Map Coverage: resource-map.md not present; skipping coverage gate.
Coverage Age: 0
Last 2 ratios: N/A -> N/A
Stuck count: 0
Provisional Verdict: PENDING hasAdvisories=false

Review Iteration: 1 of 2
Mode: review
Dimension: correctness
Review Target: system-skilled-bots slash commands and their assets: /bots:create, /bots:run, /bots:schedule, /bots:status and /doctor:bots command docs, their auto/confirm workflow YAML and presentation assets, and the command metadata, checked against .skilled/bin/bots.cjs, runtime/ and the mode packets
Review Scope Files: 21 files per deep-review-config.json reviewScopeFiles
Prior Findings: P0=0 P1=0 P2=0

## PIVOT LINEAGE

none yet

Swept or saturated review directions that MUST NOT be re-entered:
none yet

## SHARED DOCTRINE

Load .skilled/skills/sk-code/sk-code-review/references/review-core.md before final severity calls.

## REVIEW DIMENSIONS

correctness, security, traceability, maintainability

Operator review focus (cover it in addition to the dimension of this iteration, and say in the narrative how you addressed it): Mismatches between the bots slash commands (command docs, auto/confirm YAML, presentation text, command-metadata.json) and the real bots CLI (.skilled/bin/bots.cjs, runtime/), the /doctor:bots checker and the owning mode packets. Check each command line a step would run: verb, subcommand, flags, argument order, ids (listen:<channel>, daemon:signal, tunnel:whatsapp, intake:<provider>, drain), exit codes, parsed refusal lines, script paths. Check auto and confirm YAML agree, presentation matches the workflow, argument-hint and description match command-metadata.json and the CLI, read-only commands run no mutating verb, and confirm-mode gates exist. Report only mismatches tied to a command file and line plus the contradicting code or mode-packet line. No style preferences.

## VERDICTS / SEVERITY / STATE FILES / OUTPUT CONTRACT

Per deep-review agent contract: iteration file iterations/iteration-001.md, delta deltas/iter-001.jsonl, state record via append gateway, final line "Review verdict: PASS|CONDITIONAL|FAIL".
