---
title: "Research: RAM and CPU audit of skilled bots"
description: "Two lineages and 13 iterations merged into eighteen ranked opportunities across the runtime, the long-lived jobs, the screen and the suites, each traced from the measured baseline to code."
importance_tier: "important"
contextType: "research"
---
# Research: RAM and CPU audit of skilled bots

Two lineages ran the same topic and this document merges them. Every number names its baseline case in `scratch/baseline.md` (head `1c74b82d78d`, median of three runs). Product claims carry a source tag with a path and a line. Web claims carry their URL. Derived numbers are marked as inferences. Where the lineages disagreed, the ruling in the Divergence Map governs.

---

## 1. METADATA

| Field | Value |
|-------|-------|
| Run | fan-out root, two lineages |
| Lineages | `vibe` cli-mistral-vibe deepseek-flash 12 iterations, `fable` cli-claude-code claude-fable-5-2 high 1 iteration |
| Spec folder | `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit` |
| Iterations | 13 in total, stop policy `max-iterations` |
| Stop reason | `maxIterationsReached` in both lineages |
| Date | 2026-12-02 |
| Baseline | `scratch/baseline.md`, head `1c74b82d78d` |

---

## 2. INVESTIGATION REPORT

### Request Summary

Audit RAM and CPU use across four surfaces of skilled bots and rank the improvements: the bots CLI and runtime, the launchd jobs that stay up, the terminal screen and the two test suites. The `vibe` lineage ran twelve iterations on `cli-mistral-vibe` with `deepseek-flash` and worked surface by surface before it closed on a cross-surface ranking. The `fable` lineage ran one iteration on `cli-claude-code` with `claude-fable-5-2` at high effort and made one pass over all four surfaces. This document merges both into one root.

### Method

Each outlier in the measured baseline was traced to the code that produces it. The `fable` lineage read the vendored crossterm 0.29.0 source to explain the hang-up case. The `vibe` lineage read the harness fixture to establish what the screen rows do and do not count. Web searches checked the known costs of crossterm, ratatui, tsx, vitest and better-sqlite3. No suite, soak or measurement was run by either lineage, no host tool was called and no product file was changed.

### Key Findings

1. The screen never exits when its terminal closes without a hang-up signal, and it holds one core while it lingers (`ui-dead-tty`: exited 0 of 3, cpu-after-close 29980 ms in 30 s). Crossterm 0.29.0 loops on a zero-byte read inside its own read loop, so the input thread never returns to its poll.
2. Every CLI verb except help pays about 237 ms, 390 ms of CPU and 93 MB to register tsx and import sixteen modules [INFERENCE: `cli-status-json` minus `cli-help`].
3. The idle screen refreshes every 5000 ms, and one refresh issues the inbox read, at most one tab read and the status read [SOURCE: .skilled/crates/bots-tui/src/state.rs:951] [SOURCE: .skilled/crates/bots-tui/src/state.rs:985]. The screen's steady cost is the CLI cold start times its refresh rate.
4. The npm suite runs about 13 files at once on about 2.4 busy cores, which stretches one file at least 5.3 times against its standalone time [INFERENCE: `npm-suite` and `chain-file` rows].
5. The Node listeners idle at near zero CPU but hold 93 to 102 MB each (`soak-intake-idle`, `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`), about 392 MB across the four soaks.
6. No memory growth is visible in any soak. Each rss-slope reflects one downward step.
7. The Signal daemon and the tunnel are not Node processes and no baseline case covers either one, so their idle cost is unquantified rather than zero.

### Recommendations

The ranked table is in section 11. Eighteen rows, merged from both lineages, each with the baseline case that proves it and a plan seed.

---

## 3. EXECUTIVE OVERVIEW

### Executive Summary

Two faults cost the most for the least work. The screen spins forever on a closed terminal, and the npm suite oversubscribes the machine. Behind them sits one structural cost: the runtime is TypeScript loaded through tsx in every process, which sets the floor for every command, every kept-alive job, every screen refresh and every CLI call a test makes. Removing that loader from the run path is the largest single gain and it compounds across three surfaces.

### How the surfaces load each other

```
screen (bots-ui) --every 5000 ms--> 1 to 3 CLI processes --each--> tsx + 16 modules
launchd jobs     --each start-----> 1 CLI process         --each--> tsx + 16 modules
npm suite        --per call-------> 1 CLI process         --each--> tsx + 16 modules
```

### Quick Reference

| Surface | Largest measured cost | Case |
|---------|----------------------|------|
| runtime | 345.6 ms wall, 560 ms CPU, 139.4 MB to drain an empty queue | `cli-drain-empty` |
| jobs | 93.2 to 102.4 MB resident per idle listener | the four soak cases |
| screen | one core held after the terminal closes, no exit | `ui-dead-tty` |
| suites | 206114.9 ms wall for 2697.46 s of summed test time | `npm-suite` |

### Research Sources

The baseline, the harness case table, the CLI, the runtime lib, the crate, the vendored crossterm 0.29.0 source and thirteen web pages. Section 16 lists them.

---

## 4. CORE ARCHITECTURE

### Runtime

- The CLI registers the tsx ESM hook [SOURCE: .skilled/bin/bots.cjs:632] and imports sixteen `.ts` modules in one batch for every main verb [SOURCE: .skilled/bin/bots.cjs:635] [SOURCE: .skilled/bin/bots.cjs:2858].
- The help branch returns above the loader, so `cli-help` measures bare Node plus the CLI's own parse [SOURCE: .skilled/bin/bots.cjs:2797].
- Every command starts git once to find the checkout root [SOURCE: .skilled/bin/bots.cjs:612], and `state-root.ts` and `isolation.ts` each spawn `git` again [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:179].
- Status loads its three modules late [SOURCE: .skilled/bin/bots.cjs:2383], opens the index and reads it whole [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:456] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:414], and runs one launchd print per bot label [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:343].
- The drain claims and runs requests one after another in one process [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:366] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:394]. The serial loop is a deliberate safety property, so two requests never overlap [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:379].
- A run starts a shell for its precheck [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:621] and git for tree state and identity [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:968] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518].
- Every run reads every stored secret before it checks a body [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1403], and each run spawns one executor child that is itself a Node script [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:757].
- The lease heartbeat is a 15 s interval that is `unref`'d, so it never holds the process open [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts:63].

### Jobs

- The installer renders six job shapes. A cron job sets `RunAtLoad: false` with a `StartInterval` or `StartCalendarInterval`. The drain job sets `QueueDirectories` on the inbox with `RunAtLoad: false`. Four kept-alive shapes set `RunAtLoad: true` and `KeepAlive: true` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:383] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462].
- The drain job is event-driven: QueueDirectories on the inbox with a 60 s throttle and no interval [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:426] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:203].
- Listener and intake jobs are kept alive, one process each [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:501].
- The Signal daemon and the tunnel are third-party binaries, kept alive the same way [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:251] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:263].
- The drain job's backoff is one file read at start and one file write on failure, with exponential windows capped by `DRAIN_BACKOFF_MAX_SECONDS` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1902] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1926].
- Each kept-alive job resolves its secret once at startup and holds the value for the life of the process [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:313].

### Screen

- An input thread polls crossterm every 100 ms and sends a tick every second [SOURCE: .skilled/crates/bots-tui/src/event.rs:24] [SOURCE: .skilled/crates/bots-tui/src/event.rs:103].
- The main loop waits on its channel with a 250 ms timeout, takes every waiting message, then draws once [SOURCE: .skilled/crates/bots-tui/src/app.rs:308] [SOURCE: .skilled/crates/bots-tui/src/app.rs:323] [SOURCE: .skilled/crates/bots-tui/src/app.rs:328].
- A tick refreshes every 5000 ms by starting CLI reads on a worker [SOURCE: .skilled/crates/bots-tui/src/state.rs:930] [SOURCE: .skilled/crates/bots-tui/src/state.rs:985] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:245]. One refresh issues the inbox read, at most one tab read and the status read [SOURCE: .skilled/crates/bots-tui/src/state.rs:951].
- The screen holds no state of its own. Each read is a CLI process [SOURCE: .skilled/crates/bots-tui/src/cli.rs:75].
- The pane draws only the visible window [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:913] but walks every item once per frame to count the open ones [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:858].
- The screen enables bracketed paste, the alternate screen and cursor hiding. It enables no mouse or focus reporting [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:80].

### Suites

- The npm suite sets no pool and no worker limit, only a 30 s test timeout [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:11] [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15].
- Shared helpers start the CLI as a child process per call [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:127] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/channel-support.ts:132].
- The crate's pty tests hold fixed sleeps and bound a hang-up exit at 3 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1249] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1067].
- The crate has seven test binaries holding 114 `#[test]` functions, and cargo runs the binaries one after another while the tests inside one binary run in parallel threads [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1] [SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:1].

---

## 5. TECHNICAL SPECIFICATIONS

### Runtime numbers

| Case | Wall ms | CPU ms | Max RSS MB | Reading |
|------|---------|--------|------------|---------|
| `cli-help` | 31.5 | 20 | 53.1 | A bare Node process with no runtime loaded |
| `cli-status-json` | 268.2 | 410 | 146.5 | Loader, sixteen modules, SQLite and a 200-run index |
| `cli-drain-empty` | 345.6 | 560 | 139.4 | Loader and modules to find nothing queued |
| `bot-run-stub` | 1170.9 | 790 | 169.4 | One stub run |
| `queue-drain-10` | 7209.7 | 1970 | 138.5 | Ten stub runs, one after another |

- [INFERENCE: the loader and module graph cost about 237 ms wall, 390 ms CPU and 93 MB, from `cli-status-json` minus `cli-help`.]
- [INFERENCE: CPU above wall in `cli-drain-empty` means more than one thread works during start.]
- [INFERENCE: one queued request costs about 686 ms wall but 141 ms CPU, from `queue-drain-10` minus `cli-drain-empty` over ten requests, so about four fifths of it is waiting on child processes.]
- The native SQLite binding is light: `cli-status-json` max-rss is 7.1 MB above `cli-drain-empty`.
- RSS does not grow with queue length: `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB.
- The tsx loader is a per-process floor of roughly 50 ms on every verb that is not `--help`, about 16 percent of `cli-status-json` (https://www.pkgpulse.com/guides/tsx-vs-ts-node-vs-bun-running-typescript-directly-2026).
- `cli-drain-empty` costs more than `cli-status-json` while doing strictly less work, because the drain resolves the job environment and the bot context before it finds the queue empty [SOURCE: .skilled/bin/bots.cjs:748] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:340].
- `bot-run-stub`'s 1170.9 ms minus the about 268 ms startup leaves about 900 ms for one manual run, while `queue-drain-10`'s 7209.7 ms over ten requests is about 721 ms per request, so a queued run is cheaper than a manual one because the manual path also writes the definition approval before the lease [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1183].

### Jobs numbers

| Case | CPU % | CPU time ms | RSS MB | Wake-ups per s | rss-slope MB/h (first, last, warm-up) |
|------|-------|-------------|--------|----------------|----------------------------------------|
| `soak-intake-idle` | 0 | 60 | 93.2 | 0.27 | -156.27 (105.9 MB, 92.1 MB, 75 s) |
| `soak-listener-idle` | 0 | 150 | 102.4 | 1.38 | 2.68 (116.4 MB, 102.7 MB, 75 s) |
| `soak-listener-slack` | 0 | 170 | 102.3 | 1.31 | -7.58 (116.8 MB, 102.2 MB, 75 s) |
| `soak-listener-whatsapp` | 0 | 60 | 94.1 | 0.14 | 8.14 (107.3 MB, 94.3 MB, 75 s) |

- Every soak ends 13 to 15 MB below its first RSS. [INFERENCE: each slope's sign reflects where one downward step fell inside the fit window, so none of the four shows growth.]
- [INFERENCE: 40 to 49 MB per listener above `cli-help` is loader and module weight.] The listen verb receives the fully loaded runtime [SOURCE: .skilled/bin/bots.cjs:1541] and the intake verb loads it before its own module [SOURCE: .skilled/bin/bots.cjs:2059].
- Telegram long-polls with a 30 s timeout [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:58], which fits the higher wake-up rate of `soak-listener-idle`.
- The intake is an HTTP server with no timer of its own and wakes 0.27 per s [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:337].
- The 25 ms channel state lock poll is bounded to a 2 s write-path wait, so it is not the source of the idle figure [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:377] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:524].
- The four kept-alive jobs are a sum, not a shared figure: 93.2 MB intake, 102.4 MB telegram, 102.3 MB slack and 94.1 MB whatsapp, about 392 MB resident before any run.

### Screen numbers

| Case | Reading |
|------|---------|
| `ui-idle` | ready 88 ms, cpu-pct 0, cpu-time 240 ms, rss 4.3 MB, rss-slope 0 (first 3.6 MB, last 4.3 MB, warm-up 75 s), idle-wakeups 14.78 per s |
| `ui-inbox-large` | first-frame 90 ms, max-rss 13.8 MB, cpu 30 ms at 5000 items |
| `ui-redraw` | cpu-per-key 0.5 ms, max-rss 4.1 MB |
| `ui-dead-tty` | exited 0 of 3, exit-after-close >= 30 s, cpu-after-close 29980 ms |

- [INFERENCE: the 100 ms input poll gives 10 wake-ups per s and the 250 ms loop wake gives 4, which predicts 14 against the 14.78 measured in `ui-idle`.]
- [INFERENCE: two CLI reads per 5000 ms at the `cli-status-json` cost is about 820 ms CPU per 5 s, near 16 percent of one core, and three reads near 25 percent.] `ui-idle` counts the screen alone, so no baseline row holds this.
- The harness replaces `bots.cjs` in the screen tree with a shim, so the 0 percent CPU and 240 ms figures exclude the child cost [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs:1641].
- `ui-inbox-large`'s 13.8 MB against `ui-idle`'s 4.3 MB is the 5000-item payload held in memory, about 9.5 MB for 5000 items or roughly 1.9 KB per item.
- A frame with no change is nearly free: ratatui renders into a cell buffer and flushes only the cells that differ, and the published benchmark for a no-change diff at 16 rows is about 2.3 microseconds (https://github.com/ratatui/ratatui/pull/2276) (https://ratatui.rs/faq/).

### Suites numbers

| Case | Reading |
|------|---------|
| `npm-suite` | wall 206114.9 ms, cpu 491530 ms, test-sum 2697.46 s, max-rss 359.7 MB, timeouts 0, failed 1 |
| `cargo-suite` | wall 32194.1 ms, cpu 6090 ms, max-rss 110.3 MB |
| `chain-file` | wall 31507.2 ms, cpu 17670 ms, max-rss 302 MB, case-duration 8684.23 ms (a re-measure, cause out of scope) |

- [INFERENCE: test-sum over wall is 13.1 and cpu over wall is 2.4 in `npm-suite`, so most summed test time is waiting.]
- [INFERENCE: `chain.vitest.ts` sums 167277 ms inside `npm-suite` against 31507.2 ms wall alone in `chain-file`, at least 5.3 times longer. A case that needs more than about 5.6 s alone would cross the 30 s timeout at that factor.]
- [INFERENCE: 81 percent of the `cargo-suite` wall is idle.]
- The ten slowest files hold 1593614 ms, 59.1 percent of the 2697.46 s test-sum.
- `runner.vitest.ts` at 212658 ms is 1.03 times the 206114.9 ms wall, and its own time is stretched by the same contention that stretches `chain.vitest.ts`, so the file is not a fixed floor.
- `npm-suite` records `timeouts` 0 under the 30 s `testTimeout`, so no test hit the bound in any of the three runs, and the single `failed` is the known two-drain defect [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15].
- The head holds the 018.011 follow-up of Q056: `e2e280de03a` moves the cleanup into each round at `chain.vitest.ts:530` under a 180 s case timeout at `chain.vitest.ts:532`, and `47836223195` kills every follower still live when a case ends at `chain.vitest.ts:142` [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:530] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:532].
- `chain-file`'s 8684.23 ms case-duration is the case's own time under the fix rather than a hook timeout, and the file's 31507.2 ms wall against it is 3.6 times, so most of the file's cost is vitest startup, collection and the other 24 cases.

---

## 6. CONSTRAINTS & LIMITATIONS

- The `fable` lineage ran one iteration. The topic asks for two per surface across the whole run, so the second pass per surface belongs to the sibling lineage.
- No measurement was taken by either lineage. Every inference above is arithmetic on baseline rows and needs a case of its own before a phase closes on it.
- The soak window is 120 s. It cannot show a leak of a few MB per hour.
- The baseline has no case for the Signal daemon, the tunnel, the screen's child reads or the screen's 10 ms child wait.
- `cli-status-json` was measured at one seed size, 200 runs.
- The ratatui web check was not run inside the `fable` tool budget. The screen's redraw findings rest on the baseline and the code.
- Web sources disagree on when Node type stripping became default. It does not change the recommendation, because the lib's `.js` import specifiers block the flag-only path either way.
- The harness replaces `bots.cjs` in the screen tree with a shim, so the screen's per-tick child cost sits outside the baseline.
- Three splits cannot be derived from the baseline: the 237 ms runtime gap by module, the about 721 ms per run between the child launch and the bookkeeping and cargo's freshness check from the test binaries. Each case records one total.
- No recommendation lets a bot start, queue, schedule or answer another bot, and none adds a desktop app, a research skip list or a browser computer per bot.

---

## 7. INTEGRATION PATTERNS

- **Screen to CLI.** The screen holds no state of its own. Each read is a CLI process [SOURCE: .skilled/crates/bots-tui/src/cli.rs:75], so the screen's steady cost is the CLI's cold start times its refresh rate. A refresh lands every 5000 ms [SOURCE: .skilled/crates/bots-tui/src/state.rs:985] and issues the inbox read, at most one tab read and the status read [SOURCE: .skilled/crates/bots-tui/src/state.rs:951]. `issue_fetch` refuses a second fetch while one is in flight, so a slow CLI throttles the refresh rather than piling children up [SOURCE: .skilled/crates/bots-tui/src/state.rs:1735].
- **launchd to CLI.** Each job start is a CLI process. A drain that finds nothing still pays the full cold start (`cli-drain-empty`).
- **Tests to CLI.** A helper call is a CLI process, so the suite's wall time carries the cold start once per call, under 13-way contention.
- **Screen child wait.** While a child runs, the wait loop wakes every 10 ms [SOURCE: .skilled/crates/bots-tui/src/cli.rs:31] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:272]. [INFERENCE: about 100 wake-ups per s for the life of the child.]
- **Drain and waiting requests.** A request stopped by a held lease or a pending resume [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:136] goes back to the inbox unchanged [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:470]. [INFERENCE: launchd keeps a QueueDirectories job demanded while the folder is not empty, so the drain restarts once per 60 s throttle window while that request waits. This launchd behaviour was not confirmed on the web in this run.]
- **Drain backoff.** A failing drain costs one extra file read per start and never a timer, and a clean pass removes the file [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1902] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1926].

---

## 8. IMPLEMENTATION GUIDE

Suggested order, each step a phase of its own:

1. **PF-01** first. It is a correctness fault with a measured case and a small fix.
2. **PF-02** next. It is config only and it makes every later suite run a cleaner signal.
3. **PF-03** before **PF-05**. Per-verb imports are cheap, and they show how much of the cold start is module weight and how much is the loader.
4. **PF-05**, then **PF-06**, which reuses its emitted entry.
5. **PF-04** after PF-05, because a cheaper CLI changes how much the refresh costs.
6. **PF-08** and **PF-09** next, since both cut a cost that repeats on every drain start.
7. **PF-07**, **PF-10** and **PF-11** as capacity allows. PF-11 waits for PF-02's re-measure.
8. The Low rows last, in any order.

Each phase starts by re-running its baseline case at the new head, so the delta rests on two measurements from the same harness.

---

## 9. CODE EXAMPLES & SNIPPETS

### The loop that spins (crossterm 0.29.0, `src/event/source/unix/mio.rs`, lines 95 to 120, local cargo registry copy)

```rust
loop {
    match self.tty_fd.read(&mut self.tty_buffer) {
        Ok(read_count) => {
            if read_count > 0 { /* feed the parser */ }
        }
        Err(e) => {
            if e.kind() == io::ErrorKind::WouldBlock { break; }
            else if e.kind() == io::ErrorKind::Interrupted { continue; }
        }
    };
    if let Some(event) = self.parser.next() { return Ok(Some(event)); }
}
```

A zero-byte read is `Ok(0)`. It feeds nothing, breaks nothing and loops. Any error other than the two named is dropped and loops too.

### The loop that could notice (the screen's own main loop)

```rust
let msg = match app.rx.recv_timeout(Duration::from_millis(250)) {
    Ok(msg) => msg,
    Err(mpsc::RecvTimeoutError::Timeout) => match crate::event::signal_message() {
        Some(msg) => msg,
        None => continue,
    },
```

[SOURCE: .skilled/crates/bots-tui/src/app.rs:308] The timeout branch already runs four times a second. It checks for a signal and nothing else.

### The refresh that sets the cadence

```rust
pub fn refresh(state: &mut State) -> Vec<Effect> {
    let mut effects = Vec::new();
    if state.identity_pending() {
        if let Some(effect) = issue_fetch(&mut state.status, Surface::Status, None) {
            effects.push(effect);
        }
    } else {
        if let Some(effect) = issue_fetch(&mut state.inbox, Surface::Inbox, None) {
            effects.push(effect);
        }
        match state.active_tab {
            Tab::Activity => {
                if let Some(effect) = issue_fetch(&mut state.activity, Surface::Activity, None) {
                    effects.push(effect);
                }
            }
            Tab::Routines => {
                if let Some(effect) = issue_fetch(&mut state.routines, Surface::Routines, None) {
                    effects.push(effect);
                }
            }
            Tab::Chat => {
                if let Some(effect) = issue_chat_fetch(state) {
                    effects.push(effect);
                }
            }
            Tab::Inbox => {}
        }
        if let Some(effect) = issue_fetch(&mut state.status, Surface::Status, None) {
            effects.push(effect);
        }
    }
    state.next_poll_at = state.now + 5000;
    effects
}
```

[SOURCE: .skilled/crates/bots-tui/src/state.rs:951] [SOURCE: .skilled/crates/bots-tui/src/state.rs:985] One refresh issues the inbox read, at most one tab read and the status read, and the next one is due 5000 ms later.

### The loader every verb pays for

```js
const { register } = require(require.resolve('tsx/esm/api', { paths: [RUNTIME] }));
register();
```

[SOURCE: .skilled/bin/bots.cjs:632]

---

## 10. TESTING & DEBUGGING

- Each row in section 11 names the baseline case that proves it and its first acceptance check.
- Five rows need a new harness case before they can be proven: the screen's child reads (PF-06), the status seed-size sweep (PF-07), the drain restart rate over one held request (PF-08), the screen's child wait (PF-13) and the two non-Node jobs (PF-10).
- The crate's hang-up tests cover the signalled hang-up within 3 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1067]. They do not cover the closed terminal without a signal, which is the `ui-dead-tty` case. PF-01 adds it.
- The crate's test gives the child the pty as its controlling terminal with `setsid()` then `TIOCSCTTY`, while the harness states it never calls `setsid` and never claims the terminal [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1235] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/pty-open.py:2]. The two measurements describe different terminal relationships, so they are not contradictory.
- Vitest's summary splits a run into environment, import, transform and test time, which shows whether isolation or parallelism is the bottleneck (https://main.vitest.dev/guide/improving-performance). That split is the first reading PF-02 should take.
- PF-11's split is measured after PF-02 lands, because the contention that stretches `chain.vitest.ts` from 31507.2 ms to 167277 ms also stretches every other file's own time.
- No check requires a product change to be measured, and none of them lets a bot act on behalf of another.

---

## 11. RECOMMENDATIONS

Ranked by value against cost, merged from both lineages.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|----|-------------|------|-------|------|----------|-----------|
| PF-01 | Exit the screen when its terminal closes without a hang-up signal | screen | High | S | `ui-dead-tty`: exited 0 of 3, exit-after-close >= 30 s, cpu-after-close 29980 ms in a 30 s window. The input thread is stuck in the crossterm read [SOURCE: .skilled/crates/bots-tui/src/event.rs:105] and the main loop checks signals only [SOURCE: .skilled/crates/bots-tui/src/app.rs:310]. Crossterm 0.29.0 loops on a zero-byte read inside its own read loop, so the thread never returns to its poll | Scope: in the timeout branch that already wakes every 250 ms, test the terminal descriptor for hang-up or error and quit with the hang-up exit code, and guard the input thread against a zero-byte read before it calls crossterm. Files: `.skilled/crates/bots-tui/src/app.rs`, `src/event.rs`, `src/terminal.rs`, `tests/pty_smoke.rs`. Proof: `ui-dead-tty`. First check: exited 3 of 3, exit-after-close under 1 s and cpu-after-close under 50 ms |
| PF-02 | Cap suite parallelism and run the process-starting files in a narrower project | suites | High | S | `npm-suite`: test-sum 2697.46 s over wall 206114.9 ms with cpu 491530 ms. `chain-file` wall 31507.2 ms against 167277 ms for the same file inside the suite, so contention stretches each file. No pool or worker limit is set [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:11]. More workers use more memory and CPU (https://main.vitest.dev/guide/parallelism) | Scope: set an explicit worker cap and move the files that start the CLI or git into a second project with a lower cap, with no test body change. Files: `.skilled/skills/system-skilled-bots/runtime/vitest.config.ts`, `runtime/package.json`. Proof: `npm-suite` and its ten slowest files table. First check: `npm-suite` wall not above 206114.9 ms, timeouts 0 and `chain.vitest.ts` summed test time under 2 times its `chain-file` wall |
| PF-03 | Import only the modules a verb needs | runtime | High | S | Sixteen modules are imported for every main verb [SOURCE: .skilled/bin/bots.cjs:635]. `cli-drain-empty` spends 345.6 ms, 560 ms of CPU and 139.4 MB to find an empty queue, against `cli-help` at 31.5 ms, 20 ms and 53.1 MB | Scope: replace the one batch import with per-verb imports, so status, inbox, enqueue and drain stop loading the installer, secrets, skill-proposal and conversation modules they never call. Read the import graph first, since one module can pull most of the others. Files: `.skilled/bin/bots.cjs`. Proof: `cli-drain-empty`, `cli-status-json`. First check: `cli-drain-empty` cpu under 560 ms and max-rss under 139.4 MB with unchanged output |
| PF-04 | Start kept-alive listeners with only their channel's modules | jobs | High | S | Idle RSS is 93.2 MB (`soak-intake-idle`), 102.4 MB (`soak-listener-idle`), 102.3 MB (`soak-listener-slack`) and 94.1 MB (`soak-listener-whatsapp`), about 392 MB across the four soaks, against 53.1 MB (`cli-help`). The intake verb loads the whole runtime first [SOURCE: .skilled/bin/bots.cjs:2059] | Scope: give `listen` and `intake listen` their own import set in place of the full runtime, on the emitted entry from PF-05. Files: `.skilled/bin/bots.cjs`. Proof: the four soak cases. First check: `soak-intake-idle` rss under 80 MB with idle-wakeups not above 0.27 per s |
| PF-05 | Run the runtime from emitted JavaScript so no process registers tsx | runtime | High | M | `cli-status-json` 268.2 ms, 410 ms CPU, 146.5 MB against `cli-help` 31.5 ms, 20 ms, 53.1 MB. `cli-drain-empty` 560 ms CPU. tsx is registered in every process [SOURCE: .skilled/bin/bots.cjs:632]. Node type stripping runs erasable syntax only and rewrites no specifier (https://nodejs.org/download/release/v25.5.0/docs/api/typescript.html), and the lib imports with `.js` specifiers [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:56] | Scope: emit the lib to plain `.js` at build or install time, import the emitted files from the CLI, keep tsx for development and tests and fall back to tsx when the emitted tree is missing or older than its sources. Files: `.skilled/bin/bots.cjs`, `runtime/package.json`, `runtime/tsconfig.json`, one emitted output folder. Proof: `cli-drain-empty`, `cli-status-json`, `soak-listener-idle`. First check: `cli-drain-empty` wall under 150 ms and max-rss under 90 MB with identical stdout and exit code |
| PF-06 | Serve one screen refresh from one child process and skip it when nothing changed | screen | High | M | A refresh every 5000 ms [SOURCE: .skilled/crates/bots-tui/src/state.rs:985] issues the inbox read, at most one tab read and the status read [SOURCE: .skilled/crates/bots-tui/src/state.rs:951], each near `cli-status-json` at 410 ms CPU and 146.5 MB. `ui-idle` counts the screen alone, so no baseline row holds this | Scope: first add a harness case that counts the screen's children and their CPU over an idle soak. Then answer one refresh from one CLI call that returns status, inbox and the active tab, and lengthen the interval while replies are unchanged and no key was pressed. Files: the harness case table, `.skilled/crates/bots-tui/src/state.rs`, `src/data.rs`, `src/cli.rs`, `.skilled/bin/bots.cjs`, `runtime/lib/contract.ts`. Proof: `ui-idle` with the new child case, `cli-status-json`. First check: an idle screen starts at most one child per refresh, and child CPU per minute is half the new case's first reading |
| PF-07 | Bound the status read and relax the index's sync mode | runtime | Medium | M | Each call reads every row of three tables [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:414] and sets `synchronous = FULL` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:246] on an index a rebuild can restore. `cli-status-json` is 268.2 ms at 200 runs. better-sqlite3 ships NORMAL as its WAL default (https://raw.githubusercontent.com/WiseLibs/better-sqlite3/HEAD/docs/performance.md) | Scope: first sweep the seed size in the harness at 200, 2000 and 20000 runs. Then query only the rows the report prints, skip the second whole read when a refresh touched one identity and use NORMAL sync. Files: `runtime/lib/status-index.ts`, `runtime/lib/status.ts`, the harness case table. Proof: `cli-status-json` at each seed size. First check: wall at 20000 runs within 2 times the wall at 200 runs |
| PF-08 | Exit an empty or held drain before the runtime and job environment load | runtime | Medium | S | `cli-drain-empty` costs 345.6 ms and 560 ms of CPU against `cli-status-json`'s 268.2 ms and 410 ms while doing strictly less work, because the drain resolves the job environment and the bot context before it finds the queue empty [SOURCE: .skilled/bin/bots.cjs:748] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:340]. A waiting request returns to the inbox [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:470], which the drain job watches under a 60 s throttle [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:426] | Scope: first confirm the restart rate with a harness case that counts drain passes over one held request, with no launchd call. Then let `drain --scheduled` read the back-off stamp and the inbox before it loads the runtime, and exit when every entry was returned inside the current window. Files: `.skilled/bin/bots.cjs`, `runtime/lib/request-drain.ts`. Proof: `cli-drain-empty` and the new case. First check: a pass over one held request finishes under 60 ms |
| PF-09 | Read the secret vault once per drain process and keep every value | runtime | Medium | S | The runner reads every vault value on purpose, so a bot body cannot carry any stored value [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:295] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1403]. `bot-run-stub` is 1170.9 ms and `queue-drain-10` is 7209.7 ms over ten requests. The harness runs with an empty vault in a temp state root, so no baseline row holds this cost | Scope: keep the every-value check and read the vault once per drain process, passing the same map to each run in the loop, so the cost falls from once per run to once per process. Files: `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`, `runtime/lib/secrets.ts`, `runtime/lib/request-drain.ts`. Proof: `bot-run-stub`, `queue-drain-10`. First check: one vault read per drain process against ten today, and `queue-drain-10` wall not above 7209.7 ms with the known-secret set unchanged |
| PF-10 | Measure the Signal daemon and the tunnel at idle | jobs | Medium | S | The daemon runs `signal-cli daemon --http` and the tunnel runs the tunnel tool, so neither is a Node process and no baseline case covers either one [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:250] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:260]. Their idle cost is unquantified rather than zero, and the four Node soaks hold 93.2 to 102.4 MB each | Scope: add two soak cases shaped like `soak-intake-idle` for the daemon and the tunnel, and record cpu-pct, rss and idle-wakeups at three runs. Files: `scratch/harness/cases.json`, `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts`. Proof: `soak-intake-idle` as the shape to copy. First check: a `soak-daemon-idle` row with three runs and a median rss figure |
| PF-11 | Split the slowest npm suite files after the parallelism cap | suites | Medium | L | The ten slowest files hold 1593614 ms, 59.1 percent of the 2697.46 s test-sum, and `chain.vitest.ts` sums 167277 ms inside `npm-suite` against 31507.2 ms wall alone in `chain-file`, so contention stretches each file [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15]. `runner.vitest.ts` at 212658 ms is 1.03 times the 206114.9 ms wall, and its own time is stretched by the same contention | Scope: land the parallelism cap first, re-measure, then split the files that still set the wall, starting with `runner.vitest.ts` and `installer.vitest.ts`, with no test body change. Files: `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts`, `tests/installer.vitest.ts`, `tests/cli-run.vitest.ts`. Proof: `npm-suite` and its ten slowest files table. First check: no single file above 60000 ms of test time with `npm-suite` timeouts still 0 |
| PF-12 | Let the screen wait on input with one timer in place of two | screen | Low | S | `ui-idle` idle-wakeups 14.78 per s at cpu-time 240 ms. A 100 ms poll [SOURCE: .skilled/crates/bots-tui/src/event.rs:24] and a 250 ms wake [SOURCE: .skilled/crates/bots-tui/src/app.rs:308] | Scope: poll input for the time left until the next 1 s tick, and drop the main loop's timeout once PF-01 gives it a hang-up path, accepting signal latency of at most one tick. Files: `.skilled/crates/bots-tui/src/event.rs`, `src/app.rs`. Proof: `ui-idle`, `ui-redraw`. First check: idle-wakeups under 3 per s with cpu-per-key still 0.5 ms |
| PF-13 | Wait on a screen child without a 10 ms poll | screen | Low | S | The wait loop sleeps 10 ms between checks [SOURCE: .skilled/crates/bots-tui/src/cli.rs:31] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:272]. `ui-idle` holds no child long enough to show it, so the figure is an inference of about 100 wake-ups per s for the life of the child | Scope: back the poll off to 100 ms after the first second, keeping the cancel flag and the group kill at the deadline. Files: `.skilled/crates/bots-tui/src/cli.rs`. Proof: a new case that holds one slow read during `ui-idle`. First check: wake-ups during a 10 s child wait under 20 per s, and the killed-at-deadline test still passes |
| PF-14 | Cache the inbox open count instead of rescanning it each frame | screen | Low | S | The pane draws only the visible window but still walks every item once per frame to count the open ones, so a 5000-item inbox pays a 5000-element scan per frame [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:858] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:913]. `ui-inbox-large` is already 90 ms first frame and 13.8 MB | Scope: keep the open count in the model and update it when a read lands, in place of the per-frame walk. Files: `.skilled/crates/bots-tui/src/view/panes.rs`, `src/state.rs`. Proof: `ui-inbox-large`. First check: `ui-inbox-large` first-frame at or under 60 ms with max-rss unchanged at 13.8 MB |
| PF-15 | Replace fixed sleeps in the crate's pty tests with waits on output | suites | Low | S | `cargo-suite` wall 32194.1 ms against cpu 6090 ms, so about 81 percent of the wall is idle. Fixed sleeps of 200 ms and 1 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:661] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1249], and the pty tests poll every 50 ms with waits up to 120 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:305] | Scope: record a per-binary time split, then swap each fixed sleep for the wait-on-screen helpers the file already has. Files: `.skilled/crates/bots-tui/tests/pty_smoke.rs`, `tests/cli_client.rs`. Proof: `cargo-suite`. First check: the split names the slowest binary and `cargo-suite` wall falls with the 114 tests unchanged |
| PF-16 | Mark kept-alive listener jobs as background work | jobs | Low | S | No rendered job sets a process type. The listener job carries RunAtLoad and KeepAlive only [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462]. Listeners idle at cpu-pct 0 (`soak-listener-idle`) | Scope: confirm the key's effect in launchd.plist(5), then render it on listener, intake and tunnel jobs only, leaving bot run and drain jobs as they are. Files: `runtime/lib/plist-render.ts`, `runtime/tests/installer.vitest.ts`. Proof: `soak-listener-idle`. First check: the rendered plist carries the key and no soak row rises above its baseline rss of 93.2 to 102.4 MB |
| PF-17 | Collapse the synchronous git spawns on the command path | runtime | Low | S | Every verb that reaches the runtime spawns a synchronous `git rev-parse --show-toplevel`, and `state-root.ts` and `isolation.ts` each spawn `git` again, so one command pays up to three extra process launches [SOURCE: .skilled/bin/bots.cjs:610] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:179]. `cli-status-json` is 268.2 ms | Scope: resolve the checkout root once and pass it down, so the three call sites share one spawn. Files: `.skilled/bin/bots.cjs`, `runtime/lib/state-root.ts`, `runtime/lib/isolation.ts`. Proof: `cli-status-json`. First check: one `git` spawn per command with `cli-status-json` wall at or under 250 ms |
| PF-18 | Lengthen the listener long poll so idle wake-ups fall | jobs | Low | S | The channel listeners long-poll with a 30 s timeout and wake 1.38 per s against the intake's 0.27 per s [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:58] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:337]. `soak-listener-idle` holds 102.4 MB at cpu-pct 0 | Scope: raise the long-poll timeout to the provider's maximum, after confirming that maximum in the provider's own documentation. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts`, `runtime/lib/channel.ts`. Proof: `soak-listener-idle`. First check: `soak-listener-idle` idle-wakeups at or under 0.5 per second with delivery latency unchanged |

---

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| Redraw cost as a screen opportunity | Already cheap | `ui-redraw` cpu-per-key 0.5 ms, one draw per message batch [SOURCE: .skilled/crates/bots-tui/src/app.rs:328] | fable 1, vibe 6 |
| Inbox size as a screen memory problem | Already cheap, and the figure is the payload rather than a leak | `ui-inbox-large` max-rss 13.8 MB and first-frame 90 ms at 5000 items, with the pane drawing a window of it [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:913] | fable 1, vibe 6 |
| The native SQLite binding as the status cost | It adds 7.1 MB, and the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the binding | `cli-status-json` 146.5 MB against `cli-drain-empty` 139.4 MB [SOURCE: .skilled/bin/bots.cjs:635] | fable 1, vibe 1 |
| Queue length as a drain memory cost | RSS is flat | `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB | fable 1 |
| A flag-only switch to Node type stripping | 357 relative imports use `.js` specifiers | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:56], https://nodejs.org/download/release/v25.5.0/docs/api/typescript.html | fable 1 |
| A listener leak from the rss-slope rows | Every soak ends below its first RSS, so the slopes are settling curves | The four soak rss-slope rows with first and last RSS, `soak-intake-idle` 105.9 MB to 92.1 MB and `soak-listener-slack` 116.8 MB to 102.2 MB | fable 1, vibe 3, vibe 4 |
| An upstream crossterm issue for the closed-terminal spin | One search found none | The vendored source is the evidence | fable 1 |
| A published tsx against type-stripping benchmark | One search found none | The baseline deltas carry the claim | fable 1 |
| Treating `cli-help`'s 31.5 ms as the CLI's startup cost | It is the floor, not the cost: the help path never loads the runtime | [SOURCE: .skilled/bin/bots.cjs:2797] | vibe 1 |
| Splitting the 237 ms gap by module | No published per-module import cost exists for this graph and neither lineage may measure | [SOURCE: .skilled/bin/bots.cjs:629] | vibe 1 |
| A per-run heartbeat tail | The interval is `unref`'d, so it cannot hold the process open | [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts:63] | vibe 2 |
| Treating `queue-drain-10`'s 7209.7 ms as one batched pass | The drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:379] | vibe 2 |
| Splitting the about 721 ms between the child launch and the bookkeeping | The harness records only the total | baseline case `queue-drain-10` | vibe 2 |
| Treating the four kept-alive jobs as one cost | Each is its own process with its own RSS, so the total is a sum | baseline cases `soak-intake-idle`, `soak-listener-idle` | vibe 3 |
| Pricing the Signal daemon and the tunnel at zero | No baseline case covers either, so their cost is unquantified rather than zero | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:250] | vibe 3 |
| The 25 ms channel lock poll as the source of the 1.38 per s idle wake-ups | It is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:377] | vibe 4 |
| Quantifying the seen-marker folder's growth rate | No baseline case measures it and neither lineage may measure, so only the missing default prune is established | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:318] | vibe 4 |
| Prune the intake's seen markers by default | Disk growth, not RAM or CPU, and the `null` default keeps every marker on purpose as a replay defence | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:98] | vibe 4 |
| A memory problem on the screen | 4.3 MB with a flat slope is the smallest footprint of the four surfaces | baseline case `ui-idle` | vibe 5 |
| Treating `ui-idle`'s 0 percent CPU as the screen's whole cost | The shim replaces the CLI, so the child cost is outside the measurement | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs:1641] | vibe 5 |
| Pricing the per-tick child cost from the baseline | The shim is what the screen talks to, so it stays an inference from `cli-status-json`'s 268.2 ms | baseline cases `ui-idle`, `cli-status-json` | vibe 5 |
| Splitting the 90 ms first frame between JSON parse and model build | The harness records only the first frame's arrival | baseline case `ui-inbox-large` | vibe 6 |
| A slow but eventual exit on hang-up | The row is censored at 30 s with `exited` 0, so no exit was observed inside the window | baseline case `ui-dead-tty` | vibe 7 |
| The main loop as the source of the 29980 ms | It wakes four times a second and does not draw on a timeout | [SOURCE: .skilled/crates/bots-tui/src/app.rs:308] | vibe 7 |
| Naming the exact event crossterm reports on a closed pty | The code leaves no droppable event kind and no spinning branch, so the trigger stays a named gap | [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:80] | vibe 7, vibe 11 |
| A CPU-bound npm suite | 2.38 average cores against thirteen files in flight means the suite waits | baseline case `npm-suite` | vibe 8 |
| Splitting what the files wait on | The reporter records durations and not the child processes or timers inside them | baseline case `npm-suite` | vibe 8 |
| A CPU-bound cargo suite | 0.19 cores across the wall means the suite waits | baseline case `cargo-suite` | vibe 9 |
| The 58 render tests as the cost | They draw into a test backend and hold no child | [SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:1] | vibe 9 |
| Separating cargo's freshness check from the test binaries | The case records one wall figure for the whole invocation | baseline case `cargo-suite` | vibe 9 |
| A load-induced timeout in the baseline | `timeouts` is 0 across three runs, so no test hit the bound | baseline case `npm-suite` | vibe 10 |
| Researching the two-drain cause | The topic excludes it and the head already holds the fix | [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:530] | vibe 10 |
| Separating the hook's share of the case duration | Vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time | baseline case `chain-file` | vibe 10 |
| A contradiction between the crate's test and the baseline | They measure different terminal relationships, and the harness says so in its own docstring | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/pty-open.py:2] | vibe 11 |
| The worker thread as the spinner | It blocks on a channel receive | [SOURCE: .skilled/crates/bots-tui/src/data.rs:198] | vibe 11 |
| A single scalar score across surfaces | The baseline's units differ, so the ranking stays a value-against-cost ordering with the unit named in each row | baseline cases `npm-suite`, `ui-dead-tty` | vibe 12 |
| Ranking by absolute milliseconds alone | It would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait | baseline cases `npm-suite`, `ui-dead-tty` | vibe 12 |
| Ranking by surface order rather than by measured spread | The jobs surface would rank first on process count and last on every measured cost | baseline cases `soak-intake-idle`, `soak-listener-idle` | vibe 12 |
| Overlapping the drain's requests to cut `queue-drain-10` | The serial loop is a deliberate safety property: two requests never overlap, and the per-run cost is the lever that does not change it | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:379] | vibe 2, vibe 12 |

---

## Divergence Map

- Saturated directions: none recorded.
- Pivots taken: none. Convergence mode was `default` and neither lineage ran a divergent pivot.
- Pivot failures and audited overrides: none.

### Where the lineages disagreed

- C1: The screen refreshes every 5000 ms, not every second. `state.next_poll_at = state.now + 5000` [SOURCE: .skilled/crates/bots-tui/src/state.rs:985], and one refresh issues the inbox read, at most one tab read and the status read [SOURCE: .skilled/crates/bots-tui/src/state.rs:951]. The `vibe` reading of up to three CLI children a second is overruled.
- C2: The dead-tty spin is the `fable` mechanism. Crossterm 0.29.0 loops on a zero-byte read (`Ok(0)`) inside its own read loop, so the input thread never returns to its poll. The `vibe` reading that the thread only sleeps on `poll` returning `Ok(false)` does not explain one full core and is overruled.
- C3: `chain.vitest.ts` sums 167277 ms inside `npm-suite` against 31507.2 ms wall alone in `chain-file`, so contention stretches each file. The `vibe` claim that no worker count can shorten the suite, because `runner.vitest.ts` is 1.03 times the wall, is overruled, since that file's own time is stretched by the same contention. Splitting files is ranked after the parallelism cap and re-measured first.
- C4: The runner reads every vault value on purpose, so a bot body cannot carry any stored value [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:295] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1403]. The `vibe` row that would read only the secrets a run declares weakens that check and is overruled. The merged row keeps every value and reads the vault once per drain process instead of once per run.

### Remaining frontier

Jobs over hours, the Signal daemon and the tunnel, the per-child split of one bot run, the screen's child reads.

This map records breadth only. Two lineages that agree on a direction do not show that the topic converged.

---

## 12. OPEN QUESTIONS

1. Do the listeners grow over hours? The 120 s soak cannot say.
2. What do the Signal daemon and the tunnel cost at idle, and does either grow over a long window? No baseline case exists.
3. Which children make up the 686 ms per request in `queue-drain-10`: the precheck shell, git or the executor?
4. Does the `ui-idle` fixture run the real CLI for the screen's reads, and what do those children cost per minute once the shim is removed?
5. How does `cli-status-json` scale past 200 runs?
6. How much of the cold start is the tsx hook and how much is module evaluation? PF-03 before PF-05 answers it.
7. Does launchd restart a QueueDirectories job once per throttle window while the folder holds a file? Inferred here, not confirmed.
8. How fast does the seen-marker folder grow per thousand events, and what retention default would the operator accept?
9. How many stored secrets does a typical vault hold, and therefore how much of the about 721 ms per run is the vault read?
10. What do the npm suite's files actually wait on, given 2.38 cores against thirteen files in flight?
11. Can cargo's seven binaries be run concurrently, or does the pty harness require serial execution?

---

## 13. SECURITY CONSIDERATIONS

- No finding touches a secret, a token or the keychain. No such value was read.
- The runner reads every vault value on purpose, so a bot body cannot carry any stored value [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:295] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1403]. PF-09 keeps that check whole and moves the read to once per drain process.
- PF-05 adds an emitted output folder. It must be written by the same owner as the sources and must never be loaded when older than them.
- PF-16 changes job scheduling class only. It grants no new access.
- Each kept-alive job holds its secret in memory for the life of the process, so a rotated secret needs a job restart to take effect [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:313].
- No row lets a bot start, queue, schedule or answer another bot.

---

## 14. FUTURE-PROOFING & MAINTENANCE

- The cold start is a shared floor. A regression there shows up in the runtime, the jobs, the screen and the suites at once, so `cli-drain-empty` is the cheapest single guard to keep in the baseline.
- `ui-dead-tty` should stay in the baseline after PF-01, because a crossterm upgrade can change the read loop.
- `chain-file` should stay beside `npm-suite`, because the pair is what shows contention: 31507.2 ms alone against 167277 ms inside the suite.
- Each new harness case named in section 10 should land with the phase that needs it.
- The soak window is 120 s. A longer window is the only way to answer the growth question, and it belongs with PF-10.

---

## 15. TROUBLESHOOTING GUIDE

| Symptom | Likely cause | First reading |
|---------|--------------|---------------|
| A `bots-ui` process at one full core with no terminal | The closed-terminal spin | `ui-dead-tty` |
| A drain start every minute with nothing running | A request waiting on a lease in the inbox | The inbox folder and `cli-drain-empty` cost |
| Suite timeouts only under the full run | Oversubscription stretching test time | `npm-suite` test-sum against wall, and `chain-file` beside it |
| A listener near 100 MB at idle | The full runtime loaded through tsx | The soak rss rows against `cli-help` |
| A screen that looks idle but warms the machine | The per-refresh CLI children, which the shim hides | `cli-status-json` times the refresh rate |
| A status call that slows as the index grows | The whole-table read and `synchronous = FULL` | `cli-status-json` at 200 runs |
| A cargo suite that takes 32 s for 6 s of CPU | The pty tests waiting on fixed sleeps | `cargo-suite` wall against cpu |

---

## 16. REFERENCES

- Baseline: `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md`
- Resource map: `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/resource-map.md`
- Fan-out attribution: `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/fanout-attribution.md`
- `vibe` lineage synthesis: `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/lineages/vibe/research.md`
- `fable` lineage synthesis: `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/lineages/fable/research.md`
- Harness: `scratch/harness/cases.json`, `scratch/harness/pty-open.py`, `scratch/harness/measure.mjs`
- Runtime: `.skilled/bin/bots.cjs` and `.skilled/skills/system-skilled-bots/runtime/lib`
- Crate: `.skilled/crates/bots-tui`
- crossterm 0.29.0 `src/event/source/unix/mio.rs`, local cargo registry copy, pinned at [SOURCE: .skilled/crates/bots-tui/Cargo.toml:20]
- https://docs.rs/crate/tinycrossterm/0.1.0/source/src/event/mod.rs
- https://github.com/jarun/nnn/pull/327
- https://betterstack.com/community/guides/scaling-nodejs/tsx-vs-native-nodejs-typescript/
- https://www.pkgpulse.com/guides/tsx-vs-ts-node-vs-bun-running-typescript-directly-2026
- https://nodejs.org/download/release/v25.5.0/docs/api/typescript.html
- https://vitest.dev/config/pool
- https://vitest.dev/guide/parallelism
- https://main.vitest.dev/guide/parallelism
- https://main.vitest.dev/guide/improving-performance
- https://raw.githubusercontent.com/WiseLibs/better-sqlite3/HEAD/docs/performance.md
- https://www.sqlite.org/wal.html
- https://github.com/ratatui/ratatui/pull/2276
- https://ratatui.rs/faq/
- Iteration narratives: `lineages/vibe/iterations/iteration-001.md` through `iteration-012.md`, and `lineages/fable/iterations/iteration-001.md`

---

## 17. CONVERGENCE REPORT

- Stop reason: maxIterationsReached
- Total iterations: 13 (vibe 12, fable 1)
- Questions answered: 8 / 10 (vibe 4 / 5, fable 4 / 5)
- Remaining questions: 2 (vibe: which improvements rank highest by value against cost and what plan seed proves each one, answered at the root by section 11; fable: what the long-lived launchd jobs cost at idle and where their wake-ups, growth or leaks originate)
- Last 3 iteration summaries: vibe run 11: Screen surface, the hang-up contradiction between the crate test and the ui-dead-tty baseline (0.9); vibe run 12: Cross-surface ranking by value against cost (0.9); fable run 1: Cross-surface trace of the baseline outliers across runtime, jobs, screen and suites (0.93)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Merged registry: 75 key findings, convergence score 0.915
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
