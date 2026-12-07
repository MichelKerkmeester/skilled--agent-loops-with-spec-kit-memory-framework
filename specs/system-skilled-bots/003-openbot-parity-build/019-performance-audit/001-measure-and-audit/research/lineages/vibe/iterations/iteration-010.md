# Iteration 10: Suites surface — timeouts, load and the chain re-measure

## Focus
The timeout and load question on the suites surface, and the two-drain chain case as a re-measure rather than a cause. Baseline rows read: `npm-suite` (timeouts 0, failed 1, wall 206114.9 ms), `chain-file` (wall 31507.2 ms, max-rss 302 MB, cpu 17670 ms, case-duration 8684.23 ms).

## Actions Taken
1. Read `chain.vitest.ts` for the two-drain case, its per-round cleanup, its case timeout and its follower-killing hook.
2. Read `vitest.config.ts` for the suite-wide `testTimeout`.
3. Checked whether the two follow-up commits are ancestors of the measured head.
4. Read `implementation-summary.md`'s existing chain-fix row for the recorded answer.
5. Read the two baseline rows against each other.

## Findings
1. The head holds the 018.011 follow-up of Q056: `e2e280de03a` moves the cleanup into each round at `chain.vitest.ts:530` under a 180 s case timeout at `chain.vitest.ts:532`, and `47836223195` kills every follower still live when a case ends at `chain.vitest.ts:142`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:530] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:532] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:142] Both commits are ancestors of the measured head, so the baseline row is a re-measure under the fix.
2. `chain-file`'s 8684.23 ms case-duration is therefore the case's own time under the fix rather than a hook timeout, and the row is a re-measure rather than a reproduction of the incident. (baseline case `chain-file`) The topic's instruction to treat it as a re-measure is satisfied by the head state, not by the number.
3. The file's 31507.2 ms wall against its 8684.23 ms case-duration is 3.6×, so most of the file's cost is vitest startup, collection and the other 24 cases rather than the two-drain case. (baseline case `chain-file`) That is the same shape as the suite: one file's wall is its own startup plus its tests.
4. `npm-suite` records `timeouts` 0 under the 30 s `testTimeout`, so no test hit the timeout in any of the three runs, and the single `failed` is the known two-drain defect rather than a load-induced timeout. [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15] (baseline case `npm-suite`)
5. The 180 s case timeout is six times the config's 30 s default, so the case is deliberately exempt from the suite-wide bound, which is the mechanism that keeps a slow round from failing the gate. [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:532] [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15] The exemption is per case, so it does not loosen any other test.

## Ruled Out
- A load-induced timeout in the baseline: `timeouts` is 0 across three runs, so no test hit the bound.
- Researching the two-drain cause: the topic excludes it and the head already holds the fix.

## Dead Ends
- The hook's own duration is not recorded, because vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time; the baseline's own note says the same.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: no separate hook duration exists in the reporter, so the hook's share of the 8684.23 ms cannot be read.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:142`, `:530`, `:532`
- `.skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/implementation-summary.md:85`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `npm-suite`, `chain-file`)

## Assessment
- New information ratio: 0.90
- Questions addressed: Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?
- Questions answered: none fully; the timeout half is answered, the per-file half was answered in iteration 8.

## Reflection
- What worked and why: checking the two commits as ancestors settled the re-measure question in one command, which is stronger evidence than reading the summary's claim.
- What did not work and why: separating the hook's share of the case duration has no evidence path, because the reporter folds hooks into the case.
- What I would do differently: check the ancestry before reading the case, because the head state decides whether the row is a re-measure at all.

## Recommended Next Focus
The screen hang-up contradiction: the crate's own `hangup_the_screen_exits_when_its_terminal_hangs_up` test asserts a SIGHUP exit while `ui-dead-tty` records none, and the harness states it never claims the terminal as the controlling one.
