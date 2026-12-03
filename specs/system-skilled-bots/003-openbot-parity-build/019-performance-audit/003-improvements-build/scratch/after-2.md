# Report: after-2

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| queue-drain-10-vault | runtime | wall | 5502.9 | ms | 3 | db4be5a53a3 | 3.96 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | max-rss | 138.6 | MB | 3 | db4be5a53a3 | 3.96 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | cpu | 2270 | ms | 3 | db4be5a53a3 | 3.96 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
