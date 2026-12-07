# Baseline

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| cli-help | runtime | wall | 31.5 | ms | 3 | 1c74b82d78d | 5.40 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-help | runtime | max-rss | 53.1 | MB | 3 | 1c74b82d78d | 5.40 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-help | runtime | cpu | 20 | ms | 3 | 1c74b82d78d | 5.40 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-status-json | runtime | wall | 268.2 | ms | 3 | 1c74b82d78d | 5.36 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-json | runtime | max-rss | 146.5 | MB | 3 | 1c74b82d78d | 5.36 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-json | runtime | cpu | 410 | ms | 3 | 1c74b82d78d | 5.36 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | wall | 345.6 | ms | 3 | 1c74b82d78d | 5.21 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | max-rss | 139.4 | MB | 3 | 1c74b82d78d | 5.21 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | cpu | 560 | ms | 3 | 1c74b82d78d | 5.21 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | wall | 1170.9 | ms | 3 | 1c74b82d78d | 5.20 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | max-rss | 169.4 | MB | 3 | 1c74b82d78d | 5.20 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | cpu | 790 | ms | 3 | 1c74b82d78d | 5.20 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | wall | 7209.7 | ms | 3 | 1c74b82d78d | 5.28 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | max-rss | 138.5 | MB | 3 | 1c74b82d78d | 5.28 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | cpu | 1970 | ms | 3 | 1c74b82d78d | 5.28 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | cpu-pct | 0 | % | 3 | 1c74b82d78d | 4.68 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | rss | 93.2 | MB | 3 | 1c74b82d78d | 4.68 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | rss-slope | -156.27 (first 105.9 MB, last 92.1 MB, warm-up 75 s) | MB/h | 3 | 1c74b82d78d | 4.68 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | idle-wakeups | 0.27 | per-s | 3 | 1c74b82d78d | 4.68 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | cpu-time | 60 | ms | 3 | 1c74b82d78d | 4.68 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-listener-idle | jobs | cpu-pct | 0 | % | 3 | 1c74b82d78d | 5.36 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | rss | 102.4 | MB | 3 | 1c74b82d78d | 5.36 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | rss-slope | 2.68 (first 116.4 MB, last 102.7 MB, warm-up 75 s) | MB/h | 3 | 1c74b82d78d | 5.36 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | idle-wakeups | 1.38 | per-s | 3 | 1c74b82d78d | 5.36 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | cpu-time | 150 | ms | 3 | 1c74b82d78d | 5.36 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | cpu-pct | 0 | % | 3 | 1c74b82d78d | 4.49 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | rss | 102.3 | MB | 3 | 1c74b82d78d | 4.49 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | rss-slope | -7.58 (first 116.8 MB, last 102.2 MB, warm-up 75 s) | MB/h | 3 | 1c74b82d78d | 4.49 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | idle-wakeups | 1.31 | per-s | 3 | 1c74b82d78d | 4.49 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | cpu-time | 170 | ms | 3 | 1c74b82d78d | 4.49 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | cpu-pct | 0 | % | 3 | 1c74b82d78d | 5.02 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | rss | 94.1 | MB | 3 | 1c74b82d78d | 5.02 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | rss-slope | 8.14 (first 107.3 MB, last 94.3 MB, warm-up 75 s) | MB/h | 3 | 1c74b82d78d | 5.02 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | idle-wakeups | 0.14 | per-s | 3 | 1c74b82d78d | 5.02 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | cpu-time | 60 | ms | 3 | 1c74b82d78d | 5.02 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| ui-idle | screen | ready | 88 | ms | 3 | 1c74b82d78d | 4.77 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-pct | 0 | % | 3 | 1c74b82d78d | 4.77 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss | 4.3 | MB | 3 | 1c74b82d78d | 4.77 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss-slope | 0 (first 3.6 MB, last 4.3 MB, warm-up 75 s) | MB/h | 3 | 1c74b82d78d | 4.77 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | idle-wakeups | 14.78 | per-s | 3 | 1c74b82d78d | 4.77 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-time | 240 | ms | 3 | 1c74b82d78d | 4.77 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | first-frame | 90 | ms | 3 | 1c74b82d78d | 5.64 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | max-rss | 13.8 | MB | 3 | 1c74b82d78d | 5.64 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | cpu | 30 | ms | 3 | 1c74b82d78d | 5.64 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | cpu-per-key | 0.5 | ms | 3 | 1c74b82d78d | 5.12 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | max-rss | 4.1 | MB | 3 | 1c74b82d78d | 5.12 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | exit-after-close | >= 30 | s | 3 | 1c74b82d78d | 6.21 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | exited | 0 | count | 3 | 1c74b82d78d | 6.21 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | cpu-after-close | 29980 | ms | 3 | 1c74b82d78d | 6.21 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| npm-suite | suites | wall | 206114.9 | ms | 3 | 1c74b82d78d | 5.67 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 359.7 | MB | 3 | 1c74b82d78d | 5.67 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 491530 | ms | 3 | 1c74b82d78d | 5.67 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 2697.46 | s | 3 | 1c74b82d78d | 5.67 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | 1c74b82d78d | 5.67 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 1 | count | 3 | 1c74b82d78d | 5.67 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| cargo-suite | suites | wall | 32194.1 | ms | 3 | 1c74b82d78d | 6.56 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | max-rss | 110.3 | MB | 3 | 1c74b82d78d | 6.56 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | cpu | 6090 | ms | 3 | 1c74b82d78d | 6.56 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| chain-file | suites | wall | 31507.2 | ms | 3 | 1c74b82d78d | 5.09 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | max-rss | 302 | MB | 3 | 1c74b82d78d | 5.09 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | cpu | 17670 | ms | 3 | 1c74b82d78d | 5.09 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | case-duration | 8684.23 | ms | 3 | 1c74b82d78d | 5.09 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |

A median that starts with >= is censored: in at least one run the screen had not exited when the window closed, so the true value is larger.

## Chain cleanup hook

The Vitest JSON reporter carries no hook duration, and Vitest counts afterEach inside the case duration, so the two-drain case's case-duration includes its afterEach(cleanupTemp) hook and no separate hook time is recorded.

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner.vitest.ts | 212658 | 212661 |
| installer.vitest.ts | 187489 | 187494 |
| cli-run.vitest.ts | 178598 | 178601 |
| channel-transports.vitest.ts | 175901 | 175905 |
| isolation.vitest.ts | 168275 | 168277 |
| chain.vitest.ts | 167277 | 167278 |
| answer.vitest.ts | 160977 | 160979 |
| race.vitest.ts | 122745 | 122747 |
| delivery.vitest.ts | 117656 | 117657 |
| cli-chat.vitest.ts | 102038 | 102039 |
