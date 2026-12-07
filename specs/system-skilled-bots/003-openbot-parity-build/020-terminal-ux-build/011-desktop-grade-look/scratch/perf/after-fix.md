# Report: after-fix

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| ui-redraw | screen | cpu-per-key | 0.45 | ms | 3 | 8a936980899 | 4.50 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | max-rss | 4.9 | MB | 3 | 8a936980899 | 4.50 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
