# Iteration 8: The run route's exit-code map against each verb's real exits

## Focus

Broadening pass. The `/bots:run` route reads every verb's exit code against one table and maps 1 to "run failure". This iteration checks that table against the CLI's per-verb return paths, starting with `drain`, whose exit 1 the USER-GUIDE gives a different meaning.

## Findings

1. **`/bots:run drain` reports STATUS=FAIL "run failure" when the drain succeeded and left requests for the next pass.** The route's exit step reads one table — "0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision, 6 a chat message saved and waiting" — and ends with STATUS=FAIL on any of 1, 2, 3 or 4 [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:58-59]. The drain verb returns the run-failure code when requests remain: after printing the lines it writes `bots: <n> request(s) remain in the watched folder for the next pass` and returns `EXIT_CODES.runFailure` [SOURCE: .skilled/bin/bots.cjs:974-976]. The USER-GUIDE states that meaning directly: a pass that finds a deferred request's time has not come "prints the count left in the watched folder and exits 1" [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:712]. The reference the route tells the executor to read does not list drain's exit 1 at all; its drain row stops after the quarantine causes [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:44]. The concrete failure: an operator runs `/bots:run drain` while one request waits on a busy bot; the CLI prints the deferral and "1 request(s) remain", exits 1, and the route reports STATUS=FAIL "run failure", so a healthy pass that did exactly what the guide says looks broken. Why the current design is not enough: the exit table is per-route, not per-verb, and exit 1 already means three different things across the eight verbs (a failed run, requests left, a grant-list read failure), so no single mapping is right. Smallest change: special-case `drain` in the exit step — exit 1 means requests remain, so quote the stderr line and end STATUS=OK (or WARN), leaving every other verb's exit 1 as failure — in both run YAMLs, and add the meaning to the reference's drain row. History check: not in a decision record; the 004 cycles covered drain logic and the CLI text, not the command route's exit map.

## Ruled Out

- One exit table per verb in the route. It would be accurate but repeats the CLI's whole enum; the only divergence found is drain's exit 1, so one exception is the smaller fix.
- Changing the CLI to return 0 when requests remain. Exit 1 is the documented signal the drain job and scripts rely on; the command route is what misreads it.

## Dead Ends

- The other seven verbs' exit meanings match the table: run and enqueue use 0/1/2/3/4, answer adds 5, chat adds 6, skill propose settles at 0/4. No second divergence found.
- `drain --scheduled` is the job's form and never runs through the command; its back-off path returns 0 by design, so the route's `drain` step is the only one affected.

## Edge Cases

- Ambiguous input: none; the CLI return path and the guide agree on drain's exit 1.
- Contradictory evidence: the route's table and the CLI disagree, and the CLI plus the guide settle it.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/commands/bots/assets/bots-run-auto.yaml:58-59`
- `.skilled/commands/bots/assets/bots-run-confirm.yaml:69-70`
- `.skilled/bin/bots.cjs:974-976`
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:712`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:44`

## Assessment

- New information ratio: 1.0
- Questions addressed: the run route's exit-code table against the verbs it covers
- Questions answered: none open

## Reflection

- What worked and why: following the route's "read the exit code against the reference" instruction into the reference and then into `drainVerb` showed that the reference itself never states drain's exit 1, so the route had no correct source even if it wanted one.
- What did not work and why: the first assumption was that exit 1 meant a failed run for every verb; the CLI's return path shows exit 1 is overloaded, and the guide is the only place that says so.
- What I would do differently: enumerate each verb's return paths in the CLI before trusting a route-level exit table; the table is the kind of copy that drifts silently.

## Recommended Next Focus

The run route's success template: it carries no field for the CLI's stdout, which is the reply for `chat` and the request id for `enqueue`. That is the last command-surface defect this lineage has not read.
