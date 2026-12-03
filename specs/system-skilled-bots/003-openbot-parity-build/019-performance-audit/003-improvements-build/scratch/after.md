# Report: after

One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root. idle-wakeups is the kernel's package-idle plus interrupt wake-ups per second, read with proc_pid_rusage, about two per timer tick. rss-slope is the least-squares slope of the RSS samples after the warm-up, the later of 30 s or the first quarter of the soak. A single RSS step inside that window dominates the slope, so each rss-slope median carries the median first and last RSS and the warm-up beside it.

| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |
|------|---------|--------|--------|------|------|------|------|---------|
| cli-help | runtime | wall | 28.1 | ms | 3 | db4be5a53a3 | 3.89 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-help | runtime | max-rss | 53.3 | MB | 3 | db4be5a53a3 | 3.89 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-help | runtime | cpu | 10 | ms | 3 | db4be5a53a3 | 3.89 | `node .skilled/bin/bots.cjs --help --repo {checkout}` |
| cli-status-json | runtime | wall | 189.2 | ms | 3 | db4be5a53a3 | 3.85 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-json | runtime | max-rss | 130.8 | MB | 3 | db4be5a53a3 | 3.85 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-json | runtime | cpu | 290 | ms | 3 | db4be5a53a3 | 3.85 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-200 | runtime | wall | 108.3 | ms | 3 | db4be5a53a3 | 3.41 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-200 | runtime | max-rss | 101.6 | MB | 3 | db4be5a53a3 | 3.41 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-200 | runtime | cpu | 140 | ms | 3 | db4be5a53a3 | 3.41 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-2000 | runtime | wall | 112.5 | ms | 3 | db4be5a53a3 | 3.08 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-2000 | runtime | max-rss | 107.7 | MB | 3 | db4be5a53a3 | 3.08 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-2000 | runtime | cpu | 140 | ms | 3 | db4be5a53a3 | 3.08 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-20000 | runtime | wall | 165.2 | ms | 3 | db4be5a53a3 | 1.99 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-20000 | runtime | max-rss | 194.8 | MB | 3 | db4be5a53a3 | 1.99 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-status-seed-20000 | runtime | cpu | 190 | ms | 3 | db4be5a53a3 | 1.99 | `node .skilled/bin/bots.cjs status --json --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | wall | 171.8 | ms | 3 | db4be5a53a3 | 2.15 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | max-rss | 120.3 | MB | 3 | db4be5a53a3 | 2.15 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| cli-drain-empty | runtime | cpu | 270 | ms | 3 | db4be5a53a3 | 2.15 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | wall | 805.8 | ms | 3 | db4be5a53a3 | 2.22 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | max-rss | 168.7 | MB | 3 | db4be5a53a3 | 2.22 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| bot-run-stub | runtime | cpu | 710 | ms | 3 | db4be5a53a3 | 2.22 | `node .skilled/bin/bots.cjs run manual-ok --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | wall | 5354.2 | ms | 3 | db4be5a53a3 | 2.22 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | max-rss | 138.4 | MB | 3 | db4be5a53a3 | 2.22 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10 | runtime | cpu | 2160 | ms | 3 | db4be5a53a3 | 2.22 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | wall | 5376.4 | ms | 3 | db4be5a53a3 | 2.21 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | max-rss | 138.7 | MB | 3 | db4be5a53a3 | 2.21 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| queue-drain-10-vault | runtime | cpu | 2170 | ms | 3 | db4be5a53a3 | 2.21 | `node .skilled/bin/bots.cjs drain --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | cpu-pct | 0 | % | 3 | db4be5a53a3 | 1.85 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | rss | 88.9 | MB | 3 | db4be5a53a3 | 1.85 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | rss-slope | -143.27 (first 100.4 MB, last 87.9 MB, warm-up 75 s) | MB/h | 3 | db4be5a53a3 | 1.85 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | idle-wakeups | 0.28 | per-s | 3 | db4be5a53a3 | 1.85 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-intake-idle | jobs | cpu-time | 70 | ms | 3 | db4be5a53a3 | 1.85 | `node .skilled/bin/bots.cjs intake listen clickup --port {port} --repo {checkout} --skilled-tree {tree}` |
| soak-listener-idle | jobs | cpu-pct | 0 | % | 3 | db4be5a53a3 | 2.19 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | rss | 99.7 | MB | 3 | db4be5a53a3 | 2.19 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | rss-slope | 34.54 (first 109.7 MB, last 101.1 MB, warm-up 75 s) | MB/h | 3 | db4be5a53a3 | 2.19 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | idle-wakeups | 1.37 | per-s | 3 | db4be5a53a3 | 2.19 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-idle | jobs | cpu-time | 250 | ms | 3 | db4be5a53a3 | 2.19 | `node -e <listener program> telegram .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | cpu-pct | 0 | % | 3 | db4be5a53a3 | 1.78 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | rss | 99.4 | MB | 3 | db4be5a53a3 | 1.78 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | rss-slope | 24.86 (first 109.5 MB, last 100.4 MB, warm-up 75 s) | MB/h | 3 | db4be5a53a3 | 1.78 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | idle-wakeups | 1.3 | per-s | 3 | db4be5a53a3 | 1.78 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-slack | jobs | cpu-time | 220 | ms | 3 | db4be5a53a3 | 1.78 | `node -e <listener program> slack .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | cpu-pct | 0 | % | 3 | db4be5a53a3 | 1.74 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | rss | 100.1 | MB | 3 | db4be5a53a3 | 1.74 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | rss-slope | 23.75 (first 109.5 MB, last 101.1 MB, warm-up 75 s) | MB/h | 3 | db4be5a53a3 | 1.74 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | idle-wakeups | 1.36 | per-s | 3 | db4be5a53a3 | 1.74 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| soak-listener-whatsapp | jobs | cpu-time | 220 | ms | 3 | db4be5a53a3 | 1.74 | `node -e <listener program> whatsapp .skilled/bin/bots.cjs {checkout} {fixtures} {port}` |
| ui-idle | screen | ready | 107 | ms | 3 | db4be5a53a3 | 3.85 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-pct | 0.1 | % | 3 | db4be5a53a3 | 3.85 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss | 4.3 | MB | 3 | db4be5a53a3 | 3.85 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | rss-slope | 2.22 (first 3.6 MB, last 4.4 MB, warm-up 75 s) | MB/h | 3 | db4be5a53a3 | 3.85 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | idle-wakeups | 8.41 | per-s | 3 | db4be5a53a3 | 3.85 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-idle | screen | cpu-time | 240 | ms | 3 | db4be5a53a3 | 3.85 | `/usr/bin/python3 pty-open.py --scenario idle -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | first-frame | 113 | ms | 3 | db4be5a53a3 | 3.33 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | max-rss | 13 | MB | 3 | db4be5a53a3 | 3.33 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-inbox-large | screen | cpu | 30 | ms | 3 | db4be5a53a3 | 3.33 | `/usr/bin/python3 pty-open.py --scenario inbox --hold 5 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | cpu-per-key | 0.4 | ms | 3 | db4be5a53a3 | 3.44 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-redraw | screen | max-rss | 4 | MB | 3 | db4be5a53a3 | 3.44 | `/usr/bin/python3 pty-open.py --scenario redraw --keys 200 --rate 20 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | exit-after-close | 0.19 | s | 3 | db4be5a53a3 | 3.06 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | exited | 1 | count | 3 | db4be5a53a3 | 3.06 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| ui-dead-tty | screen | cpu-after-close | 130 | ms | 3 | db4be5a53a3 | 3.06 | `/usr/bin/python3 pty-open.py --scenario dead-tty --after 30 -- bots-ui --repo {screenRepo} --skilled-tree {screenTree}` |
| npm-suite | suites | wall | 258135.4 | ms | 3 | db4be5a53a3 | 6.17 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | max-rss | 357 | MB | 3 | db4be5a53a3 | 6.17 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | cpu | 456940 | ms | 3 | db4be5a53a3 | 6.17 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | test-sum | 1523.59 | s | 3 | db4be5a53a3 | 6.17 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | timeouts | 0 | count | 3 | db4be5a53a3 | 6.17 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| npm-suite | suites | failed | 0 | count | 3 | db4be5a53a3 | 6.17 | `npm test -- --reporter=json --outputFile={out}/vitest.json` |
| cargo-suite | suites | wall | 21080.2 | ms | 3 | db4be5a53a3 | 5.50 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | max-rss | 126.8 | MB | 3 | db4be5a53a3 | 5.50 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| cargo-suite | suites | cpu | 7920 | ms | 3 | db4be5a53a3 | 5.50 | `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| chain-file | suites | wall | 25187.4 | ms | 3 | db4be5a53a3 | 4.89 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | max-rss | 284.3 | MB | 3 | db4be5a53a3 | 4.89 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | cpu | 16760 | ms | 3 | db4be5a53a3 | 4.89 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |
| chain-file | suites | case-duration | 6935.44 | ms | 3 | db4be5a53a3 | 4.89 | `npx vitest run tests/chain.vitest.ts --no-coverage --reporter=json --outputFile={out}/vitest.json` |

## Chain cleanup hook

The Vitest JSON reporter carries no hook duration, and Vitest counts afterEach inside the case duration, so the two-drain case's case-duration includes its afterEach(cleanupTemp) hook and no separate hook time is recorded.

## Ten slowest npm suite files

Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.

| File | Test time ms | Span ms |
|------|--------------|---------|
| runner-grants.vitest.ts | 128309 | 128312 |
| installer.vitest.ts | 95829 | 95835 |
| cli-run.vitest.ts | 87938 | 87943 |
| answer.vitest.ts | 79653 | 79657 |
| isolation.vitest.ts | 73505 | 73507 |
| race.vitest.ts | 69438 | 69438 |
| channel-transports.vitest.ts | 66424 | 66429 |
| runner.vitest.ts | 63205 | 63206 |
| runner-parking.vitest.ts | 61709 | 61710 |
| secrets.vitest.ts | 61173 | 61176 |
