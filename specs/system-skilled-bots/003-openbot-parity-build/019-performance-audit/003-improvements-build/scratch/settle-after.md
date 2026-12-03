# Report: settle-after

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| npm-suite | suites | wall | 383135.5 | ms | 3 | 05610f859e3 | 5.15 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 410.8 | MB | 3 | 05610f859e3 | 5.15 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 458360 | ms | 3 | 05610f859e3 | 5.15 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 1975.27 | s | 3 | 05610f859e3 | 5.15 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | 05610f859e3 | 5.15 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 0 | count | 3 | 05610f859e3 | 5.15 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner.vitest.ts | 268946 | 268950 |
| installer.vitest.ts | 128643 | 128646 |
| cli-run.vitest.ts | 112720 | 112722 |
| channel-transports.vitest.ts | 110669 | 110671 |
| answer.vitest.ts | 108999 | 109001 |
| chain.vitest.ts | 92414 | 92416 |
| race.vitest.ts | 86483 | 86484 |
| isolation.vitest.ts | 86477 | 86479 |
| cli-chat.vitest.ts | 74418 | 74418 |
| event-intake.vitest.ts | 73026 | 73028 |
