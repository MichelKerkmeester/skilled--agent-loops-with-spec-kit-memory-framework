# Iteration 1: bots CLI verbs, messages, exit codes and help texts that caused operator friction

## Focus
Frontier node F-1-002. The iteration asked which `bots` CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what the smallest change is that removes each friction point. Scope read: `.skilled/bin/bots.cjs`, the 013 scratch run results, and the 015 review registry and fix ledger.

## Actions Taken
1. Read the 013 scratch failure ledger and the verb/record map to find which CLI surfaces the operator actually drove and where the run stalled.
2. Read the 013 verdict rows for the activity, answer and channel scenarios to see which CLI behaviours the operator had to work around.
3. Read the `bots` CLI usage block, the verb spec table, the argument parser and the help dispatch path in `.skilled/bin/bots.cjs`.
4. Read the runtime exit-code table and the two refusal messages the 013 run hit (`skilled-tree-is-worktree`, `runner-unresolved`).
5. Read the 015 fix ledger to separate friction that the fix pass already closed from friction still open.

## Findings
1. `bots <verb> --help` prints the entire flat usage block rather than a page for the verb asked about: the parser returns `{ help: true }` and the dispatcher writes `${USAGE}`, and `USAGE` is one array of roughly one hundred lines covering all nineteen verbs. The operator must scan the whole table to find one verb's options. [SOURCE: .skilled/bin/bots.cjs:1537] [SOURCE: .skilled/bin/bots.cjs:30]
2. An unknown verb produces `unknown verb: <verb>` with no nearest-match suggestion, and the 013 baseline probe recorded exactly that line with exit 2 for all nine verbs the build added. A did-you-mean line would remove the guess-and-retry loop. [SOURCE: .skilled/bin/bots.cjs:454] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verb-and-record-map.md:7]
3. `--skilled-tree` is a per-invocation flag with no persisted default, so the operator re-passes it on every call, and the refusal only hints at it in a parenthetical: `' (pass --skilled-tree naming the primary checkout)'` appended to the `skilled-tree-is-worktree` reason. The 013 run hit this refusal twice and both scenarios had to be rewritten around it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:555] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:530]
4. Exit code 2 is used for policy refusals as well as usage errors: `child-write-refused` returns 2 from six call sites, while the documented table reserves 2 for usage and 4 for a refusal before dispatch. A script cannot tell a typo from a policy refusal without parsing prose. [SOURCE: .skilled/bin/bots.cjs:1543] [SOURCE: .skilled/bin/bots.cjs:130]
5. Every `--json` flag is a read path (`inbox`, `status`, `activity`, `routines`, `channel list`, `remember --list`, `chat --transcript`) and no verb emits a machine-readable error envelope, so a caller must parse the `bots: <reason>: <detail>` prose line to branch on a failure. [SOURCE: .skilled/bin/bots.cjs:175] [SOURCE: .skilled/bin/bots.cjs:186]
6. The `checker-failed` versus `routine-floor-15-minutes` naming mismatch that 013 filed as a product defect against phase 002 is closed: the 015 fix pass landed it and the ledger row reads `pass`, so it is not an open opportunity. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:5]
7. `--as` needs a tty unless the name is the operator's own, so an unattended script cannot answer a needs-you item on a roster member's behalf; the 013 verdict row records the tty requirement and the exit 2 on a foreign name as the expected behaviour rather than a defect. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:4] [SOURCE: .skilled/bin/bots.cjs:2096]

## Ruled Out
- Reading the 015 review report for CLI friction as a primary source: the report's CLI mentions are P2 notes on already-fixed rows, so the fix ledger and the 013 transcripts carried the evidence instead.
- Treating the `checker-failed` naming mismatch as an open opportunity: the fix ledger shows it landed, so it was demoted to a confirmation finding.

## Dead Ends
- Searching the 015 registry for a CLI-specific finding class: the registry stores `file` and `severity` but no claim text for the P2 rows, so it cannot be used to rank CLI friction on its own.

## Edge Cases
- Ambiguous input: none. The node named the three sources and all three were readable.
- Contradictory evidence: none. The 013 failure ledger and the 015 fix ledger agree that the floor-refusal naming defect is closed.
- Missing dependencies: the 015 registry's P2 rows carry an empty claim field, so the fix ledger was used as the fallback source for what each row was about.
- Partial success: none. All five planned reads succeeded.

## Sources Consulted
- `.skilled/bin/bots.cjs:30`
- `.skilled/bin/bots.cjs:130`
- `.skilled/bin/bots.cjs:175`
- `.skilled/bin/bots.cjs:186`
- `.skilled/bin/bots.cjs:454`
- `.skilled/bin/bots.cjs:1537`
- `.skilled/bin/bots.cjs:1543`
- `.skilled/bin/bots.cjs:2096`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:555`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:530`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:9`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verb-and-record-map.md:7`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:4`
- `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:5`

## Assessment
- New information ratio: 0.93
- Questions addressed: Which bots CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what is the smallest change that removes each friction point?
- Questions answered: Which bots CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what is the smallest change that removes each friction point?

## Reflection
- What worked and why: reading the 013 failure ledger before the CLI source turned the source read into a targeted check of five named surfaces, so each finding landed on a line that the operator had actually exercised.
- What did not work and why: the 015 registry's P2 rows carry no claim text, so the registry alone could not rank CLI friction; the fix ledger had to carry that role.
- What I would do differently: read the 013 transcripts for the two rewritten scenarios before the CLI source, because the rewrite notes name the exact refusal strings the operator met.

## Recommended Next Focus
Frontier node F-1-004: where the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer.
