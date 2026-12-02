# Iteration 8: Suites surface — where the npm suite's wall time goes

## Focus
The runtime npm suite's shape: how much of its 206114.9 ms wall is parallelism, how much is serial work inside one file, and which files set the floor. Baseline rows read: `npm-suite` (wall 206114.9 ms, max-rss 359.7 MB, cpu 491530 ms, test-sum 2697.46 s, timeouts 0, failed 1) and the ten-slowest-files table.

## Actions Taken
1. Read `vitest.config.ts` for the pool, the parallelism and the timeout settings.
2. Read `package.json` for the test script and the dependency set.
3. Counted the suite's files and read the three largest test files.
4. Computed the parallelism ratio, the average core count and the top-ten share from the baseline rows.
5. Web search for vitest's default pool and its file-parallelism behaviour.

## Findings
1. The suite's 2697.46 s of summed test time runs in 206114.9 ms of wall, a 13.09× ratio, so about thirteen files are in flight at once. (baseline case `npm-suite`) The suite holds 67 `*.vitest.ts` files, so the ratio is a worker count, not a per-file figure.
2. Average CPU is 2.38 cores across the wall, 491530 ms of CPU over 206114.9 ms, so the suite is not CPU-bound: thirteen files in flight on 2.38 cores means the files spend most of their time waiting rather than computing. (baseline case `npm-suite`)
3. Each file's span is within 1 to 5 ms of its own test time, so files run in parallel with each other and the tests inside one file run serially. (baseline ten-slowest table) That is vitest's default shape: `pool: 'forks'` with file parallelism on and no `concurrent` in the config. [SOURCE: https://vitest.dev/guide/parallelism] [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15]
4. The wall time is set by the slowest file, not by the worker count: `runner.vitest.ts` at 212658 ms of test time is 1.03× the 206114.9 ms median wall, so no extra worker can shorten the suite. (baseline case `npm-suite`, ten-slowest table) The same holds for `installer.vitest.ts` at 187489 ms and `cli-run.vitest.ts` at 178598 ms, which are close enough behind to matter once the first is split.
5. The ten slowest files hold 1593614 ms, 59.1 % of the 2697.46 s test-sum, so splitting those ten is the only lever that moves the wall. (baseline case `npm-suite`, ten-slowest table) The remaining 57 files share the other 40.9 %.

## Ruled Out
- Raising the worker count as a fix: the wall is 1.03× the slowest file, so more workers cannot shorten it.
- A CPU-bound suite: 2.38 average cores against thirteen files in flight means the suite waits.

## Dead Ends
- What the files wait on cannot be split from the baseline, because the reporter records durations and not the child processes or timers inside them.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: the slowest file's 212658 ms exceeds the 206114.9 ms median wall; resolved as run-to-run variance, since the per-file table is one run and the wall is a median of three.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15`
- `.skilled/skills/system-skilled-bots/runtime/package.json`
- https://vitest.dev/guide/parallelism
- https://vitest.dev/guide/improving-performance
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (case `npm-suite`, ten-slowest table)

## Assessment
- New information ratio: 0.90
- Questions addressed: Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?
- Questions answered: none fully; the npm half is answered, the cargo half and the timeout question are not.

## Reflection
- What worked and why: dividing the test-sum by the wall and the CPU by the wall gave the parallelism and the core count in two operations, which turns four baseline rows into a shape without a measurement.
- What did not work and why: trying to name what the files wait on has no evidence path, because the reporter records durations only.
- What I would do differently: compute the top-ten share before reading the config, because 59.1 % in ten files makes the config question secondary.

## Recommended Next Focus
The cargo suite: where `cargo-suite`'s 32194.1 ms and 6090 ms of CPU go across the crate's test binaries, and whether the 110.3 MB max-rss is the compiler or the tests.
