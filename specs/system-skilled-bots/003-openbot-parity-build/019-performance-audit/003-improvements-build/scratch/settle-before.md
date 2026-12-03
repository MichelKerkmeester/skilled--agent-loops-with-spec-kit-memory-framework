# Report: settle-before

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| npm-suite | suites | wall | 306099.3 | ms | 3 | 51cbcfbe0e0 | 4.81 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 380.2 | MB | 3 | 51cbcfbe0e0 | 4.81 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 463440 | ms | 3 | 51cbcfbe0e0 | 4.81 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 1814.02 | s | 3 | 51cbcfbe0e0 | 4.81 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | 51cbcfbe0e0 | 4.81 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 0 | count | 3 | 51cbcfbe0e0 | 4.81 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner-grants.vitest.ts | 137458 | 137459 |
| installer.vitest.ts | 107475 | 107478 |
| cli-run.vitest.ts | 94248 | 94250 |
| isolation.vitest.ts | 91957 | 91958 |
| answer.vitest.ts | 85887 | 85889 |
| race.vitest.ts | 83734 | 83734 |
| runner-parking.vitest.ts | 75540 | 75541 |
| secrets.vitest.ts | 75357 | 75360 |
| chain.vitest.ts | 73120 | 73122 |
| channel-transports.vitest.ts | 72175 | 72177 |
