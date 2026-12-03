# Report: rerun-1

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| queue-drain-10-vault | runtime | wall | 5431.7 | ms | 3 | 4cde0025d48 | 6.07 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | max-rss | 139.6 | MB | 3 | 4cde0025d48 | 6.07 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | cpu | 2170 | ms | 3 | 4cde0025d48 | 6.07 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| npm-suite | suites | wall | 277242.1 | ms | 3 | 4cde0025d48 | 5.19 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 433.3 | MB | 3 | 4cde0025d48 | 5.19 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 556960 | ms | 3 | 4cde0025d48 | 5.19 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 3166.55 | s | 3 | 4cde0025d48 | 5.19 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | 4cde0025d48 | 5.19 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 0 | count | 3 | 4cde0025d48 | 5.19 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| cargo-suite | suites | wall | 32552.8 | ms | 3 | 4cde0025d48 | 3.50 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | max-rss | 111.4 | MB | 3 | 4cde0025d48 | 3.50 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | cpu | 6460 | ms | 3 | 4cde0025d48 | 3.50 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| chain-file | suites | wall | 23928.3 | ms | 3 | 4cde0025d48 | 2.93 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | max-rss | 289.3 | MB | 3 | 4cde0025d48 | 2.93 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | cpu | 16630 | ms | 3 | 4cde0025d48 | 2.93 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | case-duration | 6856.29 | ms | 3 | 4cde0025d48 | 2.93 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |

## Chain cleanup hook

The Vitest JSON reporter carries no hook duration, and Vitest counts afterEach inside the case duration, so the two-drain case's case-duration includes its afterEach(cleanupTemp) hook and no separate hook time is recorded.

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner.vitest.ts | 293373 | 293381 |
| installer.vitest.ts | 214151 | 214156 |
| answer.vitest.ts | 207833 | 207837 |
| cli-run.vitest.ts | 203303 | 203305 |
| channel-transports.vitest.ts | 202899 | 202903 |
| chain.vitest.ts | 179407 | 179409 |
| isolation.vitest.ts | 167767 | 167769 |
| event-intake.vitest.ts | 137284 | 137286 |
| race.vitest.ts | 121279 | 121279 |
| first-run-setup.vitest.ts | 117442 | 117445 |
