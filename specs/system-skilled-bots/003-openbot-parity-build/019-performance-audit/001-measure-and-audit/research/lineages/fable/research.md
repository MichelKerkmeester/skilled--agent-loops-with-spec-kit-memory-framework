---
title: "Research: RAM and CPU audit of skilled bots, fable lineage"
description: "One deep iteration over the runtime, the long-lived jobs, the screen and the suites, traced from the measured baseline to code, with twelve ranked opportunities."
importance_tier: "normal"
contextType: "research"
---
# Research: RAM and CPU audit of skilled bots (fable lineage)

One iteration, all four surfaces. Every number names its baseline case in `scratch/baseline.md` (head `1c74b82d78d`, median of three runs). Product claims carry a source tag with a path and a line, web claims carry their URL, and derived numbers are marked as inferences.

---

## 1. METADATA

| Field | Value |
|-------|-------|
| Lineage | `fable` (cli-claude-code, claude-fable-5-2, high effort) |
| Session | `fanout-fable-1796180863001-988ws8` |
| Spec folder | `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit` |
| Iterations | 1 of 1, stop policy `max-iterations` |
| Stop reason | `maxIterationsReached` |
| Date | 2026-12-02 |
| Baseline | `scratch/baseline.md`, head `1c74b82d78d` |

---

## 2. INVESTIGATION REPORT

### Request Summary

Audit RAM and CPU use across four surfaces of skilled bots and rank the improvements: the bots CLI and runtime, the launchd jobs that stay up, the terminal screen and the two test suites.

### Method

Each outlier in the measured baseline was traced to the code that produces it. Four web searches checked the known costs of crossterm, tsx, vitest and better-sqlite3. No suite, soak or measurement was run, no host tool was called and no product file was changed.

### Key Findings

1. The screen never exits when its terminal closes without a hang-up signal, and it holds one core while it lingers (`ui-dead-tty`: exited 0 of 3, cpu-after-close 29980 ms in 30 s).
2. Every CLI verb except help pays about 237 ms, 390 ms of CPU and 93 MB to register tsx and import sixteen modules [INFERENCE: `cli-status-json` minus `cli-help`].
3. The idle screen starts two or three of those CLI processes every 5 s, a cost the baseline does not yet measure.
4. The npm suite runs about 13 files at once on about 2.4 busy cores, which stretches one file at least 5.3 times against its standalone time [INFERENCE: `npm-suite` and `chain-file` rows].
5. The Node listeners idle at near zero CPU but hold 93 to 102 MB each (`soak-intake-idle`, `soak-listener-idle`, `soak-listener-slack`, `soak-listener-whatsapp`).
6. No memory growth is visible in any soak. Each rss-slope reflects one downward step.

### Recommendations

The ranked table is in section 11.

---

## 3. EXECUTIVE OVERVIEW

### Executive Summary

Two faults cost the most for the least work. The screen spins forever on a closed terminal, and the npm suite oversubscribes the machine. Behind them sits one structural cost: the runtime is TypeScript loaded through tsx in every process, which sets the floor for every command, every kept-alive job, every screen refresh and every CLI call a test makes. Removing that loader from the run path is the largest single gain and it compounds across three surfaces.

### How the surfaces load each other

```
screen (bots-ui) --every 5 s--> 2 to 3 CLI processes --each--> tsx + 16 modules
launchd jobs     --each start-> 1 CLI process        --each--> tsx + 16 modules
npm suite        --per call---> 1 CLI process        --each--> tsx + 16 modules
```

### Quick Reference

| Surface | Largest measured cost | Case |
|---------|----------------------|------|
| runtime | 345.6 ms wall, 560 ms CPU, 139.4 MB to drain an empty queue | `cli-drain-empty` |
| jobs | 93.2 to 102.4 MB resident per idle listener | the four soak cases |
| screen | one core held after the terminal closes, no exit | `ui-dead-tty` |
| suites | 206114.9 ms wall for 2697.46 s of summed test time | `npm-suite` |

### Research Sources

The baseline, the harness case table, the CLI, the runtime lib, the crate, the vendored crossterm 0.29.0 source and nine web pages. Section 16 lists them.

---

## 4. CORE ARCHITECTURE

### Runtime

- The CLI registers the tsx ESM hook [SOURCE: .skilled/bin/bots.cjs:632] and imports sixteen `.ts` modules in one batch for every main verb [SOURCE: .skilled/bin/bots.cjs:635] [SOURCE: .skilled/bin/bots.cjs:2858].
- Every command starts git once to find the checkout root [SOURCE: .skilled/bin/bots.cjs:612].
- Status loads its three modules late [SOURCE: .skilled/bin/bots.cjs:2383], opens the index and reads it whole [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:456] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:414], and runs one launchd print per bot label [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:343].
- The drain claims and runs requests one after another in one process [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:366] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:394].
- A run starts a shell for its precheck [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:621] and git for tree state and identity [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:968] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518].

### Jobs

- The drain job is event-driven: QueueDirectories on the inbox with a 60 s throttle and no interval [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:426] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:203].
- Listener and intake jobs are kept alive, one process each [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:501].
- The Signal daemon and the tunnel are third-party binaries, kept alive the same way [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:251] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:263].

### Screen

- An input thread polls crossterm every 100 ms and sends a tick every second [SOURCE: .skilled/crates/bots-tui/src/event.rs:24] [SOURCE: .skilled/crates/bots-tui/src/event.rs:103].
- The main loop waits on its channel with a 250 ms timeout, takes every waiting message, then draws once [SOURCE: .skilled/crates/bots-tui/src/app.rs:308] [SOURCE: .skilled/crates/bots-tui/src/app.rs:323] [SOURCE: .skilled/crates/bots-tui/src/app.rs:328].
- A tick refreshes every 5000 ms by starting CLI reads on a worker [SOURCE: .skilled/crates/bots-tui/src/state.rs:930] [SOURCE: .skilled/crates/bots-tui/src/state.rs:985] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:245].

### Suites

- The npm suite sets no pool and no worker limit, only a 30 s test timeout [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:11] [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:15].
- Shared helpers start the CLI as a child process per call [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:127] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/channel-support.ts:132].
- The crate's pty tests hold fixed sleeps and bound a hang-up exit at 3 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1249] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1067].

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

### Screen numbers

| Case | Reading |
|------|---------|
| `ui-idle` | ready 88 ms, cpu-pct 0, cpu-time 240 ms, rss 4.3 MB, rss-slope 0 (first 3.6 MB, last 4.3 MB, warm-up 75 s), idle-wakeups 14.78 per s |
| `ui-inbox-large` | first-frame 90 ms, max-rss 13.8 MB, cpu 30 ms at 5000 items |
| `ui-redraw` | cpu-per-key 0.5 ms, max-rss 4.1 MB |
| `ui-dead-tty` | exited 0 of 3, exit-after-close >= 30 s, cpu-after-close 29980 ms |

- [INFERENCE: the 100 ms input poll gives 10 wake-ups per s and the 250 ms loop wake gives 4, which predicts 14 against the 14.78 measured in `ui-idle`.]
- [INFERENCE: two CLI reads per 5 s at the `cli-status-json` cost is about 820 ms CPU per 5 s, near 16 percent of one core, and three reads near 25 percent.] `ui-idle` counts the screen alone, so no baseline row holds this.

### Suites numbers

| Case | Reading |
|------|---------|
| `npm-suite` | wall 206114.9 ms, cpu 491530 ms, test-sum 2697.46 s, max-rss 359.7 MB, timeouts 0, failed 1 |
| `cargo-suite` | wall 32194.1 ms, cpu 6090 ms, max-rss 110.3 MB |
| `chain-file` | wall 31507.2 ms, cpu 17670 ms, max-rss 302 MB, case-duration 8684.23 ms (a re-measure, cause out of scope) |

- [INFERENCE: test-sum over wall is 13.1 and cpu over wall is 2.4 in `npm-suite`, so most summed test time is waiting.]
- [INFERENCE: `chain.vitest.ts` sums 167277 ms inside `npm-suite` against 31507.2 ms wall alone in `chain-file`, at least 5.3 times longer. A case that needs more than about 5.6 s alone would cross the 30 s timeout at that factor.]
- [INFERENCE: 81 percent of the `cargo-suite` wall is idle.]

---

## 6. CONSTRAINTS & LIMITATIONS

- This lineage ran one iteration. The topic asks for two per surface across the whole run, so the second pass per surface belongs to the sibling lineage.
- No measurement was taken here. Every inference above is arithmetic on baseline rows and needs a case of its own before a phase closes on it.
- The soak window is 120 s. It cannot show a leak of a few MB per hour.
- The baseline has no case for the Signal daemon, the tunnel, the screen's child reads or the screen's 10 ms child wait.
- `cli-status-json` was measured at one seed size, 200 runs.
- The ratatui web check was not run inside the tool budget. The screen's redraw findings rest on the baseline and the code.
- Web sources disagree on when Node type stripping became default. It does not change the recommendation, because the lib's `.js` import specifiers block the flag-only path either way.
- No recommendation lets a bot start, queue, schedule or answer another bot, and none adds a desktop app, a research skip list or a browser computer per bot.

---

## 7. INTEGRATION PATTERNS

- **Screen to CLI.** The screen holds no state of its own. Each read is a CLI process [SOURCE: .skilled/crates/bots-tui/src/cli.rs:75], so the screen's steady cost is the CLI's cold start times its refresh rate.
- **launchd to CLI.** Each job start is a CLI process. A drain that finds nothing still pays the full cold start (`cli-drain-empty`).
- **Tests to CLI.** A helper call is a CLI process, so the suite's wall time carries the cold start once per call, under 13-way contention.
- **Screen child wait.** While a child runs, the wait loop wakes every 10 ms [SOURCE: .skilled/crates/bots-tui/src/cli.rs:31] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:272]. [INFERENCE: about 100 wake-ups per s for the life of the child.]
- **Drain and waiting requests.** A request stopped by a held lease or a pending resume [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:136] goes back to the inbox unchanged [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:470]. [INFERENCE: launchd keeps a QueueDirectories job demanded while the folder is not empty, so the drain restarts once per 60 s throttle window while that request waits. This launchd behaviour was not confirmed on the web in this run.]

---

## 8. IMPLEMENTATION GUIDE

Suggested order, each step a phase of its own:

1. **PF-01** first. It is a correctness fault with a measured case and a small fix.
2. **PF-02** next. It is config only and it makes every later suite run a cleaner signal.
3. **PF-05** before **PF-03**. Per-verb imports are cheap, and they show how much of the cold start is module weight and how much is the loader.
4. **PF-03**, then **PF-06**, which reuses its emitted entry.
5. **PF-04** after PF-03, because a cheaper CLI changes how much the refresh costs.
6. **PF-07** and the Low rows as capacity allows.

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

### The loader every verb pays for

```js
const { register } = require(require.resolve('tsx/esm/api', { paths: [RUNTIME] }));
register();
```

[SOURCE: .skilled/bin/bots.cjs:632]

---

## 10. TESTING & DEBUGGING

- Each row in section 11 names the baseline case that proves it and its first acceptance check.
- Four rows need a new harness case before they can be proven: the screen's child reads (PF-04), the status seed-size sweep (PF-07), the screen's child wait (PF-09) and a per-binary split of the cargo suite (PF-11).
- The crate's hang-up tests cover the signalled hang-up within 3 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1067]. They do not cover the closed terminal without a signal, which is the `ui-dead-tty` case. PF-01 adds it.
- Vitest's summary splits a run into environment, import, transform and test time, which shows whether isolation or parallelism is the bottleneck (https://main.vitest.dev/guide/improving-performance). That split is the first reading PF-02 should take.

---

## 11. RECOMMENDATIONS

Ranked by value against cost.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|----|-------------|------|-------|------|----------|-----------|
| PF-01 | Exit the screen when its terminal closes without a hang-up signal | screen | High | S | `ui-dead-tty`: exited 0 of 3, cpu-after-close 29980 ms in 30 s. The input thread is stuck in the crossterm read [SOURCE: .skilled/crates/bots-tui/src/event.rs:105] and the main loop checks signals only [SOURCE: .skilled/crates/bots-tui/src/app.rs:310] | Scope: in the timeout branch that already wakes every 250 ms, test the terminal descriptor for hang-up or error and quit with the hang-up exit code, and guard the input thread against a zero-byte read before it calls crossterm. Files: `.skilled/crates/bots-tui/src/app.rs`, `src/event.rs`, `src/terminal.rs`, `tests/pty_smoke.rs`. Proof: `ui-dead-tty`. First check: exited 3 of 3, exit-after-close under 1 s and cpu-after-close under 50 ms |
| PF-02 | Cap suite parallelism and run the process-starting files in a narrower project | suites | High | S | `npm-suite`: test-sum 2697.46 s over wall 206114.9 ms with cpu 491530 ms. `chain-file` wall 31507.2 ms against 167277 ms for the same file inside the suite. No pool or worker limit is set [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:11]. More workers use more memory and CPU (https://main.vitest.dev/guide/parallelism) | Scope: set an explicit worker cap and move the files that start the CLI or git into a second project with a lower cap, with no test body change. Files: `.skilled/skills/system-skilled-bots/runtime/vitest.config.ts`, `runtime/package.json`. Proof: `npm-suite` and its ten slowest files table. First check: `npm-suite` wall not above 206114.9 ms, timeouts 0, and `chain.vitest.ts` summed test time under 2 times its `chain-file` wall |
| PF-03 | Run the runtime from emitted JavaScript so no process registers tsx | runtime | High | M | `cli-status-json` 268.2 ms, 410 ms CPU, 146.5 MB against `cli-help` 31.5 ms, 20 ms, 53.1 MB. `cli-drain-empty` 560 ms CPU. tsx is registered in every process [SOURCE: .skilled/bin/bots.cjs:632]. Node type stripping runs erasable syntax only and rewrites no specifier (https://nodejs.org/download/release/v25.5.0/docs/api/typescript.html), and the lib imports with `.js` specifiers [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:56] | Scope: emit the lib to plain `.js` at build or install time, import the emitted files from the CLI, keep tsx for development and tests, and fall back to tsx when the emitted tree is missing or older than its sources. Files: `.skilled/bin/bots.cjs`, `runtime/package.json`, `runtime/tsconfig.json`, one emitted output folder. Proof: `cli-drain-empty`, `cli-status-json`, `soak-listener-idle`. First check: `cli-drain-empty` wall under 150 ms and max-rss under 90 MB with identical stdout and exit code |
| PF-04 | Serve one screen refresh from one child process and skip it when nothing changed | screen | High | M | A refresh every 5000 ms [SOURCE: .skilled/crates/bots-tui/src/state.rs:985] issues an inbox read, a tab read and a status read [SOURCE: .skilled/crates/bots-tui/src/state.rs:951], each near `cli-status-json` at 410 ms CPU and 146.5 MB. `ui-idle` counts the screen alone | Scope: first add a harness case that counts the screen's children and their CPU over an idle soak. Then answer one refresh from one CLI call that returns status, inbox and the active tab, and lengthen the interval while replies are unchanged and no key was pressed. Files: the harness case table, `.skilled/crates/bots-tui/src/state.rs`, `src/data.rs`, `src/cli.rs`, `.skilled/bin/bots.cjs`, `runtime/lib/contract.ts`. Proof: `ui-idle` with the new child case, `cli-status-json`. First check: an idle screen starts at most one child per refresh, and child CPU per minute is half the new case's first reading |
| PF-05 | Import only the modules a verb needs | runtime | Medium | S | Sixteen modules are imported for every main verb [SOURCE: .skilled/bin/bots.cjs:635]. `cli-drain-empty` spends 345.6 ms and 139.4 MB to find an empty queue | Scope: replace the one batch import with per-verb imports, so status, inbox, enqueue and drain stop loading the installer, secrets, skill-proposal and conversation modules they never call. Read the import graph first, since one module can pull most of the others. Files: `.skilled/bin/bots.cjs`. Proof: `cli-drain-empty`, `cli-status-json`. First check: `cli-drain-empty` cpu under 560 ms and max-rss under 139.4 MB with unchanged output |
| PF-06 | Start kept-alive listeners with only their channel's modules | jobs | Medium | S | Idle RSS is 93.2 MB (`soak-intake-idle`), 102.4 MB (`soak-listener-idle`), 102.3 MB (`soak-listener-slack`) and 94.1 MB (`soak-listener-whatsapp`) against 53.1 MB (`cli-help`). The intake verb loads the whole runtime first [SOURCE: .skilled/bin/bots.cjs:2059] | Scope: give `listen` and `intake listen` their own import set in place of the full runtime, on the emitted entry from PF-03. Files: `.skilled/bin/bots.cjs`. Proof: the four soak cases. First check: `soak-intake-idle` rss under 80 MB with idle-wakeups not above 0.27 per s |
| PF-07 | Bound the status read and relax the index's sync mode | runtime | Medium | M | Each call reads every row of three tables [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:414] and sets `synchronous = FULL` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:246] on an index a rebuild can restore. `cli-status-json` is 268.2 ms at 200 runs. better-sqlite3 ships NORMAL as its WAL default (https://raw.githubusercontent.com/WiseLibs/better-sqlite3/HEAD/docs/performance.md) | Scope: first sweep the seed size in the harness at 200, 2000 and 20000 runs. Then query only the rows the report prints, skip the second whole read when a refresh touched one identity, and use NORMAL sync. Files: `runtime/lib/status-index.ts`, `runtime/lib/status.ts`, the harness case table. Proof: `cli-status-json` at each seed size. First check: wall at 20000 runs within 2 times the wall at 200 runs |
| PF-08 | Let the screen wait on input with one timer in place of two | screen | Low | S | `ui-idle` idle-wakeups 14.78 per s at cpu-time 240 ms. A 100 ms poll [SOURCE: .skilled/crates/bots-tui/src/event.rs:24] and a 250 ms wake [SOURCE: .skilled/crates/bots-tui/src/app.rs:308] | Scope: poll input for the time left until the next 1 s tick, and drop the main loop's timeout once PF-01 gives it a hang-up path, accepting signal latency of at most one tick. Files: `.skilled/crates/bots-tui/src/event.rs`, `src/app.rs`. Proof: `ui-idle`, `ui-redraw`. First check: idle-wakeups under 3 per s with cpu-per-key still 0.5 ms |
| PF-09 | Wait on a screen child without a 10 ms poll | screen | Low | S | The wait loop sleeps 10 ms between checks [SOURCE: .skilled/crates/bots-tui/src/cli.rs:31] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:272]. `ui-idle` holds no child long enough to show it | Scope: back the poll off to 100 ms after the first second, keeping the cancel flag and the group kill at the deadline. Files: `.skilled/crates/bots-tui/src/cli.rs`. Proof: a new case that holds one slow read during `ui-idle`. First check: wake-ups during a 10 s child wait under 20 per s, and the killed-at-deadline test still passes |
| PF-10 | Mark kept-alive listener jobs as background work | jobs | Low | S | No rendered job sets a process type. The listener job carries RunAtLoad and KeepAlive only [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:462]. Listeners idle at cpu-pct 0 (`soak-listener-idle`) | Scope: confirm the key's effect in launchd.plist(5), then render it on listener, intake and tunnel jobs only, leaving bot run and drain jobs as they are. Files: `runtime/lib/plist-render.ts`, `runtime/tests/installer.vitest.ts`. Proof: `soak-listener-idle`. First check: the rendered plist carries the key and no soak row rises |
| PF-11 | Replace fixed sleeps in the crate's pty tests with waits on output | suites | Low | S | `cargo-suite` wall 32194.1 ms against cpu 6090 ms. Fixed sleeps of 200 ms and 1 s [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:661] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1249] | Scope: record a per-binary time split, then swap each fixed sleep for the wait-on-screen helpers the file already has. Files: `.skilled/crates/bots-tui/tests/pty_smoke.rs`, `tests/cli_client.rs`. Proof: `cargo-suite`. First check: the split names the slowest binary and `cargo-suite` wall falls with the test count unchanged |
| PF-12 | Give the scheduled drain a fast exit before the runtime loads | jobs | Low | M | A waiting request returns to the inbox [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:470], which the drain job watches under a 60 s throttle [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:426]. Each start costs `cli-drain-empty` 345.6 ms wall, 560 ms CPU and 139.4 MB | Scope: first confirm the restart rate with a harness case that counts drain passes over one held request, with no launchd call. Then let `drain --scheduled` read the back-off stamp and the inbox before it loads the runtime, and exit when every entry was returned inside the current window. Files: `.skilled/bin/bots.cjs`, `runtime/lib/request-drain.ts`. Proof: `cli-drain-empty` and the new case. First check: a pass over one held request finishes under 60 ms |

---

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| Redraw cost as a screen opportunity | Already cheap | `ui-redraw` cpu-per-key 0.5 ms, one draw per message batch [SOURCE: .skilled/crates/bots-tui/src/app.rs:328] | 1 |
| Inbox size as a screen memory problem | Already cheap | `ui-inbox-large` max-rss 13.8 MB and first-frame 90 ms at 5000 items | 1 |
| The native SQLite binding as the status memory cost | It adds 7.1 MB | `cli-status-json` 146.5 MB against `cli-drain-empty` 139.4 MB | 1 |
| Queue length as a drain memory cost | RSS is flat | `queue-drain-10` 138.5 MB against `cli-drain-empty` 139.4 MB | 1 |
| A flag-only switch to Node type stripping | 357 relative imports use `.js` specifiers | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:56], https://nodejs.org/download/release/v25.5.0/docs/api/typescript.html | 1 |
| Listener leak from the rss-slope rows | Every soak ends below its first RSS | The four soak rss-slope rows with first and last RSS | 1 |
| An upstream crossterm issue for the closed-terminal spin | One search found none | The vendored source is the evidence | 1 |
| A published tsx against type-stripping benchmark | One search found none | The baseline deltas carry the claim | 1 |

---

## Divergence Map

- Saturated directions: none recorded.
- Pivots taken: none. Convergence mode was `default` and the lineage ran one iteration.
- Pivot failures and audited overrides: none.
- Remaining frontier: jobs over hours, the Signal daemon and tunnel, the per-child split of one bot run, and the screen's child reads.

This map records breadth only. One iteration does not show that the topic converged.

---

## 12. OPEN QUESTIONS

1. Do the listeners grow over hours? The 120 s soak cannot say.
2. What do the Signal daemon and the tunnel cost at idle? No baseline case exists.
3. Which children make up the 686 ms per request in `queue-drain-10`: the precheck shell, git or the executor?
4. Does the `ui-idle` fixture run the real CLI for the screen's reads, and what do those children cost per minute?
5. How does `cli-status-json` scale past 200 runs?
6. How much of the cold start is the tsx hook and how much is module evaluation? PF-05 before PF-03 answers it.
7. Does launchd restart a QueueDirectories job once per throttle window while the folder holds a file? Inferred here, not confirmed.

---

## 13. SECURITY CONSIDERATIONS

- No finding touches a secret, a token or the keychain. No such value was read.
- PF-03 adds an emitted output folder. It must be written by the same owner as the sources and must never be loaded when older than them.
- PF-10 changes job scheduling class only. It grants no new access.
- No row lets a bot start, queue, schedule or answer another bot.

---

## 14. FUTURE-PROOFING & MAINTENANCE

- The cold start is a shared floor. A regression there shows up in the runtime, the jobs, the screen and the suites at once, so `cli-drain-empty` is the cheapest single guard to keep in the baseline.
- `ui-dead-tty` should stay in the baseline after PF-01, because a crossterm upgrade can change the read loop.
- Each new harness case named in section 10 should land with the phase that needs it.

---

## 15. TROUBLESHOOTING GUIDE

| Symptom | Likely cause | First reading |
|---------|--------------|---------------|
| A `bots-ui` process at one full core with no terminal | The closed-terminal spin | `ui-dead-tty` |
| A drain start every minute with nothing running | A request waiting on a lease in the inbox | The inbox folder and `cli-drain-empty` cost |
| Suite timeouts only under the full run | Oversubscription stretching test time | `npm-suite` test-sum against wall |
| A listener near 100 MB at idle | The full runtime loaded through tsx | The soak rss rows against `cli-help` |

---

## 16. REFERENCES

- Baseline: `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md`
- Harness: `scratch/harness/cases.json`, `scratch/harness/pty-open.py`
- Runtime: `.skilled/bin/bots.cjs` and `.skilled/skills/system-skilled-bots/runtime/lib`
- Crate: `.skilled/crates/bots-tui`
- crossterm 0.29.0 `src/event/source/unix/mio.rs`, local cargo registry copy, pinned at [SOURCE: .skilled/crates/bots-tui/Cargo.toml:20]
- https://docs.rs/crate/tinycrossterm/0.1.0/source/src/event/mod.rs
- https://github.com/jarun/nnn/pull/327
- https://betterstack.com/community/guides/scaling-nodejs/tsx-vs-native-nodejs-typescript/
- https://nodejs.org/download/release/v25.5.0/docs/api/typescript.html
- https://vitest.dev/config/pool
- https://main.vitest.dev/guide/parallelism
- https://main.vitest.dev/guide/improving-performance
- https://raw.githubusercontent.com/WiseLibs/better-sqlite3/HEAD/docs/performance.md
- https://www.sqlite.org/wal.html
- Iteration narrative: `iterations/iteration-001.md` in this lineage

---

## 17. CONVERGENCE REPORT

- Stop reason: maxIterationsReached
- Total iterations: 1
- Questions answered: 4 / 5
- Remaining questions: 1 (the long-lived jobs over hours, and the Signal daemon and tunnel)
- Last 3 iteration summaries: run 1: Cross-surface trace of the baseline outliers across runtime, jobs, screen and suites (0.93)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Quality guard at the cap: `sourceDiversity` was still unmet when the iteration cap ended the loop. The cap bypasses the guard and the guard is recorded here as synthesis evidence.
- Workflow steps not run: the pre-init and post-synthesis `spec.md` steps and the continuity save write outside this lineage's write surface, so they were left to the fan-out root.
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
