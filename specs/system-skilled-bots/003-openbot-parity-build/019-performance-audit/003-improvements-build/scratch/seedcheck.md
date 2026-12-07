# Report: seedcheck

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| cli-status-seed-200 | runtime | wall | 139.4 | ms | 3 | 4cde0025d48 | 6.21 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-200 | runtime | max-rss | 112.3 | MB | 3 | 4cde0025d48 | 6.21 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-200 | runtime | cpu | 170 | ms | 3 | 4cde0025d48 | 6.21 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-2000 | runtime | wall | 145.8 | ms | 3 | 4cde0025d48 | 5.55 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-2000 | runtime | max-rss | 123.7 | MB | 3 | 4cde0025d48 | 5.55 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-2000 | runtime | cpu | 180 | ms | 3 | 4cde0025d48 | 5.55 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-20000 | runtime | wall | 227.1 | ms | 3 | 4cde0025d48 | 4.52 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-20000 | runtime | max-rss | 204.1 | MB | 3 | 4cde0025d48 | 4.52 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-20000 | runtime | cpu | 260 | ms | 3 | 4cde0025d48 | 4.52 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
