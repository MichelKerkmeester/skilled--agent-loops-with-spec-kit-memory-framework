# Report: z2-pair-head

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| ui-inbox-large | screen | first-frame | 108 | ms | 3 | 5add8dcc7e9 | 5.67 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | max-rss | 13.1 | MB | 3 | 5add8dcc7e9 | 5.67 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | cpu | 30 | ms | 3 | 5add8dcc7e9 | 5.67 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
