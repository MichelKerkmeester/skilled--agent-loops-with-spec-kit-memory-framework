# Report: after-skip

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| ui-idle | screen | ready | 156 | ms | 3 | a3c9430a71a | 4.06 | `/usr/bin/python3 pty-open.py --scenario idle -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-pct | 0.2 | % | 3 | a3c9430a71a | 4.06 | `/usr/bin/python3 pty-open.py --scenario idle -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss | 4.9 | MB | 3 | a3c9430a71a | 4.06 | `/usr/bin/python3 pty-open.py --scenario idle -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss-slope | 6.96 (first 4.3 MB, last 5 MB, warm-up 30 s) | MB/h | 3 | a3c9430a71a | 4.06 | `/usr/bin/python3 pty-open.py --scenario idle -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | idle-wakeups | 8.64 | per-s | 3 | a3c9430a71a | 4.06 | `/usr/bin/python3 pty-open.py --scenario idle -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-time | 120 | ms | 3 | a3c9430a71a | 4.06 | `/usr/bin/python3 pty-open.py --scenario idle -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | cpu-per-key | 0.65 | ms | 3 | a3c9430a71a | 2.86 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | max-rss | 4.8 | MB | 3 | a3c9430a71a | 2.86 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | first-frame | 162 | ms | 3 | a3c9430a71a | 2.74 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | max-rss | 12.1 | MB | 3 | a3c9430a71a | 2.74 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | cpu | 30 | ms | 3 | a3c9430a71a | 2.74 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- /usr/bin/env BOTS_NO_BG_QUERY=1 bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
