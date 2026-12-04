# Report: tx07-before

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| ui-idle | screen | ready | 106 | ms | 3 | 2613b488f3e | 2.20 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-pct | 0.1 | % | 3 | 2613b488f3e | 2.20 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss | 4.7 | MB | 3 | 2613b488f3e | 2.20 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss-slope | 1.01 (first 3.9 MB, last 4.7 MB, warm-up 75 s) | MB/h | 3 | 2613b488f3e | 2.20 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | idle-wakeups | 8.41 | per-s | 3 | 2613b488f3e | 2.20 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-time | 260 | ms | 3 | 2613b488f3e | 2.20 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |

## Against the baseline

The run's median beside the baseline median of the same case and metric, read from baseline.md. A lower time is faster.

| Case | Metric | Median | Baseline median | Unit | Head | Baseline head |
|------|--------|--------|-----------------|------|------|---------------|
| ui-idle | ready | 106 | 88 | ms | 2613b488f3e | 1c74b82d78d |
