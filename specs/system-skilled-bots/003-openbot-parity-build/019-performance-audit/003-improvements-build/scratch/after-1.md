# Report: after-1

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| queue-drain-10-vault | runtime | wall | 5544.1 | ms | 3 | db4be5a53a3 | 4.92 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | max-rss | 138.7 | MB | 3 | db4be5a53a3 | 4.92 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | cpu | 2300 | ms | 3 | db4be5a53a3 | 4.92 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| npm-suite | suites | wall | 332490.3 | ms | 3 | db4be5a53a3 | 5.63 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 361.3 | MB | 3 | db4be5a53a3 | 5.63 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 453240 | ms | 3 | db4be5a53a3 | 5.63 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 1969.88 | s | 3 | db4be5a53a3 | 5.63 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | db4be5a53a3 | 5.63 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 0 | count | 3 | db4be5a53a3 | 5.63 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| cargo-suite | suites | wall | 21383.1 | ms | 3 | db4be5a53a3 | 3.42 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | max-rss | 126.9 | MB | 3 | db4be5a53a3 | 3.42 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | cpu | 8580 | ms | 3 | db4be5a53a3 | 3.42 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| chain-file | suites | wall | 24239.8 | ms | 3 | db4be5a53a3 | 3.03 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | max-rss | 288.4 | MB | 3 | db4be5a53a3 | 3.03 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | cpu | 16590 | ms | 3 | db4be5a53a3 | 3.03 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | case-duration | 6807.41 | ms | 3 | db4be5a53a3 | 3.03 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |

## Chain cleanup hook

The Vitest JSON reporter carries no hook duration, and Vitest counts afterEach inside the case duration, so the two-drain case's case-duration includes its afterEach(cleanupTemp) hook and no separate hook time is recorded.

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner-grants.vitest.ts | 168762 | 168762 |
| installer.vitest.ts | 133735 | 133738 |
| cli-run.vitest.ts | 117190 | 117192 |
| answer.vitest.ts | 107690 | 107692 |
| channel-transports.vitest.ts | 95028 | 95030 |
| isolation.vitest.ts | 90367 | 90368 |
| chain.vitest.ts | 87817 | 87817 |
| race.vitest.ts | 85966 | 85967 |
| runner.vitest.ts | 80424 | 80425 |
| runner-parking.vitest.ts | 74446 | 74447 |
