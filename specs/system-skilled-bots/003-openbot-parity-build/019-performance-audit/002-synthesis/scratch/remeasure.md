# Report: remeasure

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| cli-help | runtime | wall | 30 | ms | 3 | 4cde0025d48 | 5.10 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-help | runtime | max-rss | 53.3 | MB | 3 | 4cde0025d48 | 5.10 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-help | runtime | cpu | 20 | ms | 3 | 4cde0025d48 | 5.10 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-status-json | runtime | wall | 244 | ms | 3 | 4cde0025d48 | 6.33 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-json | runtime | max-rss | 141 | MB | 3 | 4cde0025d48 | 6.33 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-json | runtime | cpu | 380 | ms | 3 | 4cde0025d48 | 6.33 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | wall | 291.7 | ms | 3 | 4cde0025d48 | 5.98 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | max-rss | 143.1 | MB | 3 | 4cde0025d48 | 5.98 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | cpu | 490 | ms | 3 | 4cde0025d48 | 5.98 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | wall | 842.5 | ms | 3 | 4cde0025d48 | 5.90 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | max-rss | 169.4 | MB | 3 | 4cde0025d48 | 5.90 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | cpu | 720 | ms | 3 | 4cde0025d48 | 5.90 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | wall | 5356.7 | ms | 3 | 4cde0025d48 | 5.85 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | max-rss | 138.5 | MB | 3 | 4cde0025d48 | 5.85 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | cpu | 1990 | ms | 3 | 4cde0025d48 | 5.85 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | cpu-pct | 0 | % | 3 | 4cde0025d48 | 5.15 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | rss | 93.5 | MB | 3 | 4cde0025d48 | 5.15 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | rss-slope | -165.06 (first 107.7 MB, last 92.4 MB, warm-up 75 s) | MB/h | 3 | 4cde0025d48 | 5.15 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | idle-wakeups | 0.26 | per-s | 3 | 4cde0025d48 | 5.15 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | cpu-time | 90 | ms | 3 | 4cde0025d48 | 5.15 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-listener-idle | jobs | cpu-pct | 0 | % | 3 | 4cde0025d48 | 3.70 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | rss | 102.8 | MB | 3 | 4cde0025d48 | 3.70 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | rss-slope | 3.2 (first 117 MB, last 103.1 MB, warm-up 75 s) | MB/h | 3 | 4cde0025d48 | 3.70 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | idle-wakeups | 1.38 | per-s | 3 | 4cde0025d48 | 3.70 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | cpu-time | 190 | ms | 3 | 4cde0025d48 | 3.70 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | cpu-pct | 0 | % | 3 | 4cde0025d48 | 6.62 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | rss | 102.5 | MB | 3 | 4cde0025d48 | 6.62 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | rss-slope | -8.13 (first 117.7 MB, last 102.4 MB, warm-up 75 s) | MB/h | 3 | 4cde0025d48 | 6.62 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | idle-wakeups | 1.3 | per-s | 3 | 4cde0025d48 | 6.62 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | cpu-time | 140 | ms | 3 | 4cde0025d48 | 6.62 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | cpu-pct | 0 | % | 3 | 4cde0025d48 | 4.07 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | rss | 94.3 | MB | 3 | 4cde0025d48 | 4.07 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | rss-slope | 8.07 (first 109.6 MB, last 94.6 MB, warm-up 75 s) | MB/h | 3 | 4cde0025d48 | 4.07 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | idle-wakeups | 0.13 | per-s | 3 | 4cde0025d48 | 4.07 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | cpu-time | 90 | ms | 3 | 4cde0025d48 | 4.07 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| ui-idle | screen | ready | 94 | ms | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-pct | 0 | % | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss | 4.2 | MB | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss-slope | 0 (first 3.6 MB, last 4.2 MB, warm-up 75 s) | MB/h | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | idle-wakeups | 15 | per-s | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-time | 410 | ms | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | first-frame | 86 | ms | 3 | 4cde0025d48 | 4.28 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | max-rss | 13.7 | MB | 3 | 4cde0025d48 | 4.28 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | cpu | 30 | ms | 3 | 4cde0025d48 | 4.28 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | cpu-per-key | 0.6 | ms | 3 | 4cde0025d48 | 4.49 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | max-rss | 4.1 | MB | 3 | 4cde0025d48 | 4.49 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | exit-after-close | >= 30 | s | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | exited | 0 | count | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | cpu-after-close | 30010 | ms | 3 | 4cde0025d48 | 4.26 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| npm-suite | suites | wall | 284695.2 | ms | 3 | 4cde0025d48 | 4.64 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 380.4 | MB | 3 | 4cde0025d48 | 4.64 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 551790 | ms | 3 | 4cde0025d48 | 4.64 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 3319.79 | s | 3 | 4cde0025d48 | 4.64 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | 4cde0025d48 | 4.64 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 0 | count | 3 | 4cde0025d48 | 4.64 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| cargo-suite | suites | wall | 32684.8 | ms | 3 | 4cde0025d48 | 3.31 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | max-rss | 111.1 | MB | 3 | 4cde0025d48 | 3.31 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | cpu | 6500 | ms | 3 | 4cde0025d48 | 3.31 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| chain-file | suites | wall | 24244.9 | ms | 3 | 4cde0025d48 | 4.43 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | max-rss | 288.8 | MB | 3 | 4cde0025d48 | 4.43 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | cpu | 16500 | ms | 3 | 4cde0025d48 | 4.43 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | case-duration | 6934.37 | ms | 3 | 4cde0025d48 | 4.43 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |

A median that starts with >= is censored: in at least one run the screen had not exited when the window closed, so the true value is larger.

## Chain cleanup hook

The Vitest JSON reporter carries no hook duration, and Vitest counts afterEach inside the case duration, so the two-drain case's case-duration includes its afterEach(cleanupTemp) hook and no separate hook time is recorded.

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner.vitest.ts | 283594 | 283597 |
| installer.vitest.ts | 205184 | 205190 |
| answer.vitest.ts | 201117 | 201120 |
| channel-transports.vitest.ts | 197134 | 197138 |
| cli-run.vitest.ts | 196174 | 196176 |
| chain.vitest.ts | 169225 | 169227 |
| isolation.vitest.ts | 161489 | 161491 |
| event-intake.vitest.ts | 133016 | 133020 |
| first-run-setup.vitest.ts | 117040 | 117044 |
| race.vitest.ts | 115675 | 115676 |
