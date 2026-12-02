---
title: Deep Research Strategy - Vibe lineage, phase 19.1 measure-and-audit
description: Strategy packet for the vibe fan-out lineage of the phase 19.1 RAM and CPU audit.
trigger_phrases:
  - "deep research strategy"
  - "performance audit strategy"
  - "vibe lineage strategy"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Vibe Lineage

Runtime packet for the `vibe` fan-out lineage of phase 19.1. Tracks research progress across the 12 iterations this lineage owns.

## 1. OVERVIEW

### Purpose

Serves as the persistent brain for this lineage. Records what to investigate, what worked, what failed, and where to focus next. Read at every iteration.

### Usage

- **Init:** written from the deep-research strategy template with Topic, Key Questions, Known Context, and Research Boundaries.
- **Per iteration:** the agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration.

### Question Injection Surface

Use `research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with `id`, `text`, `source`, `origin`, `injectedAtIteration` and `promotedQuestionId`.

---

## 2. TOPIC
Audit RAM and CPU use across four surfaces of skilled bots and rank improvement opportunities. Surface runtime: the bots CLI startup in `.skilled/bin/bots.cjs` and the drain, the runner, status and the request queue in `.skilled/skills/system-skilled-bots/runtime/lib`, for cold-start time, peak RSS and CPU per command and per bot run. Surface jobs: the launchd jobs that stay up, the drain job, the event intake listener, the channel listeners and the Signal daemon and tunnel jobs the installer renders, for idle CPU, wake-ups, memory growth and leaks. Surface screen: the bots-ui crate in `.skilled/crates/bots-tui`, for idle CPU, the 100 ms poll interval, redraw cost, memory with large inboxes and hang-up and orphan behaviour. Surface suites: the runtime npm suite and the crate cargo suite, for per-file cost, parallelism and the timeouts load causes. Give each of the four surfaces at least two iterations. The two-drain chain case in `chain.vitest.ts` is a known test defect under its own fix, so treat its baseline row as a re-measure and do not research its cause. In the baseline a single RSS step inside the fit window dominates rss-slope, so read each rss-slope row with the first and last RSS and the warm-up printed beside its median. Read the measured baseline in `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` and the code, and use web search for the known costs of crossterm, ratatui, tsx, vitest and better-sqlite3. Run no full test suite, no soak and no measurement. Call no launchctl, brew or keychain, start no listener and call no provider API. Web search is allowed and expected. Change no product file. Cite every product claim as `[SOURCE: path:line]`, every web claim with its URL and every number with its baseline case id. No recommendation may let a bot start, queue, schedule or answer another bot, and none may add a desktop app, a research skip list or a browser computer per bot. In `research.md` Recommendations, give one table whose header row is exactly `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |` with ids PF-01 upward in rank order of value against cost, Area as exactly one of the tokens runtime, jobs, screen or suites, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the scope, the files it touches, the baseline case that proves it and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Which runtime startup and per-command costs dominate cold-start wall time, peak RSS and CPU in the bots CLI and its drain, runner, status and request-queue paths?
- [x] Which long-lived launchd jobs, listeners and Signal daemon and tunnel jobs burn idle CPU, wake-ups or memory, and where do they leak?
- [x] What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- [x] Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?
- [ ] Which improvements rank highest by value against cost across the four surfaces, and what plan seed proves each one?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No product change: this lineage reads code and the measured baseline only.
- No measurement, soak, full suite, release build, `launchctl`, `brew`, keychain, listener start or provider API call.
- No research into the cause of the two-drain `chain.vitest.ts` case; its baseline row is a re-measure under its own fix.
- No recommendation that lets a bot start, queue, schedule or answer another bot.
- No desktop app, no research skip list, no browser computer per bot.

---

## 5. STOP CONDITIONS
- The lineage stops at `config.maxIterations` = 12 with stop reason `maxIterationsReached`.
- Convergence below `convergenceThreshold` 0.05 before the cap is telemetry only; the lineage broadens its review angles instead of synthesizing early.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Which runtime startup and per-command costs dominate cold-start wall time, peak RSS and CPU in the bots CLI and its drain, runner, status and request-queue paths?
- Which long-lived launchd jobs, listeners and Signal daemon and tunnel jobs burn idle CPU, wake-ups or memory, and where do they leak?
- What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the entry point top to bottom located the help short-circuit and the single eager loader in one pass, which turns two baseline rows into a decomposition without measuring anything. (iteration 1)
- reading the drain loop and the run sequence side by side turned two baseline rows into a per-request decomposition, because the loop shape explains the total without any measurement. (iteration 2)
- reading the renderers rather than the installer's call sites gave the launchd keys directly, which turns the job inventory into a cost model without a measurement. (iteration 3)
- reading the first and last RSS beside each slope settled the leak question in one pass, because a net shrink cannot be growth whatever the fitted slope says. (iteration 4)
- reading the loop body rather than the constants alone showed that the poll and the tick are two separate wake-up sources, which is what makes the 14.78/s figure legible. (iteration 5)
- reading the row window before the draw call showed the pane is already windowed, which moves the 90 ms from the draw to the parse without a measurement. (iteration 6)
- reading the poll arm's three branches showed that only one of them sleeps, which explains a full-core spin without needing the event kind. (iteration 7)
- dividing the test-sum by the wall and the CPU by the wall gave the parallelism and the core count in two operations, which turns four baseline rows into a shape without a measurement. (iteration 8)
- dividing CPU by wall gave 0.19 cores in one operation, which rules out a compute-bound suite and points at the pty tests before reading them. (iteration 9)
- checking the two commits as ancestors settled the re-measure question in one command, which is stronger evidence than reading the summary's claim. (iteration 10)
- reading the harness docstring before the crate settled the contradiction in one line, because the harness states the terminal relationship it builds. (iteration 11)
- re-reading each anchor before it entered a ranking caught nothing wrong and cost one call, which is the right trade for a table the phase will act on. (iteration 12)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- trying to split the 237 ms gap by module has no evidence path, because the loader imports all sixteen at once and no published figure covers this graph. (iteration 1)
- trying to attribute the ~721 ms between the child launch and the bookkeeping has no evidence path, since the harness records only the total. (iteration 2)
- looking for a leak in the four soak rows found the opposite, because every slope is negative or small once the first and last RSS are read beside the warm-up. (iteration 3)
- looking for a timer behind the 1.38/s idle figure found only a bounded write-path poll, so the figure belongs to the long poll and not to a stray interval. (iteration 4)
- trying to price the per-tick children from the baseline fails, because the harness shim is what the screen calls. (iteration 5)
- trying to price the parse from the baseline fails, because the harness records only the first frame's arrival. (iteration 6)
- trying to name the exact event crossterm reports on a closed pty has no evidence path here, because the harness records the outcome and not the event. (iteration 7)
- trying to name what the files wait on has no evidence path, because the reporter records durations only. (iteration 8)
- separating cargo's freshness check from the test binaries has no evidence path, because the case records one wall figure. (iteration 9)
- separating the hook's share of the case duration has no evidence path, because the reporter folds hooks into the case. (iteration 10)
- hunting the spin through the enabled modes found no droppable event kind, so the code alone cannot name the mechanism. (iteration 11)
- trying to build one scalar score failed because the baseline's units are not commensurable. (iteration 12)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A contradiction between the test and the baseline: they measure different terminal relationships, and the harness says so in its own docstring. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: A contradiction between the test and the baseline: they measure different terminal relationships, and the harness says so in its own docstring.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A contradiction between the test and the baseline: they measure different terminal relationships, and the harness says so in its own docstring.

### A CPU-bound cargo suite: 0.19 cores across the wall means the suite waits. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: A CPU-bound cargo suite: 0.19 cores across the wall means the suite waits.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A CPU-bound cargo suite: 0.19 cores across the wall means the suite waits.

### A CPU-bound suite: 2.38 average cores against thirteen files in flight means the suite waits. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: A CPU-bound suite: 2.38 average cores against thirteen files in flight means the suite waits.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A CPU-bound suite: 2.38 average cores against thirteen files in flight means the suite waits.

### A leak behind `ui-inbox-large`'s 13.8 MB: the figure is the 5000-item payload, and the pane draws a window of it. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: A leak behind `ui-inbox-large`'s 13.8 MB: the figure is the 5000-item payload, and the pane draws a window of it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A leak behind `ui-inbox-large`'s 13.8 MB: the figure is the 5000-item payload, and the pane draws a window of it.

### A load-induced timeout in the baseline: `timeouts` is 0 across three runs, so no test hit the bound. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: A load-induced timeout in the baseline: `timeouts` is 0 across three runs, so no test hit the bound.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A load-induced timeout in the baseline: `timeouts` is 0 across three runs, so no test hit the bound.

### A memory leak in the listeners or the intake: every soak row ends below its first RSS, so the slopes are settling curves. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A memory leak in the listeners or the intake: every soak row ends below its first RSS, so the slopes are settling curves.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A memory leak in the listeners or the intake: every soak row ends below its first RSS, so the slopes are settling curves.

### A memory problem on the screen: 4.3 MB with a flat slope is the smallest footprint of the four surfaces. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A memory problem on the screen: 4.3 MB with a flat slope is the smallest footprint of the four surfaces.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A memory problem on the screen: 4.3 MB with a flat slope is the smallest footprint of the four surfaces.

### A per-run heartbeat tail: the interval is unref'd, so it cannot hold the process open. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A per-run heartbeat tail: the interval is unref'd, so it cannot hold the process open.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A per-run heartbeat tail: the interval is unref'd, so it cannot hold the process open.

### A single scalar score across surfaces: the baseline's units differ (wall, CPU, RSS, wake-ups), so the ranking stays a value-against-cost ordering with the unit named in each row rather than a summed index. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: A single scalar score across surfaces: the baseline's units differ (wall, CPU, RSS, wake-ups), so the ranking stays a value-against-cost ordering with the unit named in each row rather than a summed index.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A single scalar score across surfaces: the baseline's units differ (wall, CPU, RSS, wake-ups), so the ranking stays a value-against-cost ordering with the unit named in each row rather than a summed index.

### A slow but eventual exit: the row is censored at 30 s with `exited` 0, so no exit was observed inside the window. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: A slow but eventual exit: the row is censored at 30 s with `exited` 0, so no exit was observed inside the window.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A slow but eventual exit: the row is censored at 30 s with `exited` 0, so no exit was observed inside the window.

### Attributing the status-to-help gap to `better-sqlite3`: the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the SQLite binding from the other fifteen modules without a measurement this lineage may not run. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Attributing the status-to-help gap to `better-sqlite3`: the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the SQLite binding from the other fifteen modules without a measurement this lineage may not run.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Attributing the status-to-help gap to `better-sqlite3`: the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the SQLite binding from the other fifteen modules without a measurement this lineage may not run.

### No baseline case covers the Signal daemon or the tunnel, and this lineage may not measure, so their idle cost stays unquantified rather than zero. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: No baseline case covers the Signal daemon or the tunnel, and this lineage may not measure, so their idle cost stays unquantified rather than zero.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No baseline case covers the Signal daemon or the tunnel, and this lineage may not measure, so their idle cost stays unquantified rather than zero.

### No published figure covers this runtime's per-run bookkeeping, and this lineage may not measure, so the split between the child launch and the file writes inside the ~721 ms stays an inference from the call graph. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: No published figure covers this runtime's per-run bookkeeping, and this lineage may not measure, so the split between the child launch and the file writes inside the ~721 ms stays an inference from the call graph.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No published figure covers this runtime's per-run bookkeeping, and this lineage may not measure, so the split between the child launch and the file writes inside the ~721 ms stays an inference from the call graph.

### No published per-module import cost exists for this runtime, and this lineage may not measure, so the split inside the 237 ms gap stays an inference from the import graph rather than a measured decomposition. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: No published per-module import cost exists for this runtime, and this lineage may not measure, so the split inside the 237 ms gap stays an inference from the import graph rather than a measured decomposition.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No published per-module import cost exists for this runtime, and this lineage may not measure, so the split inside the 237 ms gap stays an inference from the import graph rather than a measured decomposition.

### Raising the worker count as a fix: the wall is 1.03× the slowest file, so more workers cannot shorten it. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Raising the worker count as a fix: the wall is 1.03× the slowest file, so more workers cannot shorten it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Raising the worker count as a fix: the wall is 1.03× the slowest file, so more workers cannot shorten it.

### Ranking by absolute milliseconds alone: it would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait and the screen is a user-visible spin. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Ranking by absolute milliseconds alone: it would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait and the screen is a user-visible spin.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking by absolute milliseconds alone: it would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait and the screen is a user-visible spin.

### Ranking by surface order rather than by measured spread: the jobs surface would rank first on process count and last on every measured cost. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Ranking by surface order rather than by measured spread: the jobs surface would rank first on process count and last on every measured cost.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking by surface order rather than by measured spread: the jobs surface would rank first on process count and last on every measured cost.

### Reading the negative `rss-slope` rows as a leak: `soak-intake-idle` falls from 105.9 MB to 92.1 MB and `soak-listener-slack` from 116.8 MB to 102.2 MB, so both shrink after warm-up and the slope is a settling curve, not growth. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading the negative `rss-slope` rows as a leak: `soak-intake-idle` falls from 105.9 MB to 92.1 MB and `soak-listener-slack` from 116.8 MB to 102.2 MB, so both shrink after warm-up and the slope is a settling curve, not growth.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the negative `rss-slope` rows as a leak: `soak-intake-idle` falls from 105.9 MB to 92.1 MB and `soak-listener-slack` from 116.8 MB to 102.2 MB, so both shrink after warm-up and the slope is a settling curve, not growth.

### Researching the two-drain cause: the topic excludes it and the head already holds the fix. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Researching the two-drain cause: the topic excludes it and the head already holds the fix.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Researching the two-drain cause: the topic excludes it and the head already holds the fix.

### The 25 ms channel lock poll as the source of the 1.38/s idle wake-ups: it is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The 25 ms channel lock poll as the source of the 1.38/s idle wake-ups: it is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The 25 ms channel lock poll as the source of the 1.38/s idle wake-ups: it is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll.

### The 58 render tests as the cost: they draw into a test backend and hold no child. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The 58 render tests as the cost: they draw into a test backend and hold no child.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The 58 render tests as the cost: they draw into a test backend and hold no child.

### The 90 ms first frame cannot be split between JSON parse and model build from the baseline, because the harness records only the first frame's arrival. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: The 90 ms first frame cannot be split between JSON parse and model build from the baseline, because the harness records only the first frame's arrival.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The 90 ms first frame cannot be split between JSON parse and model build from the baseline, because the harness records only the first frame's arrival.

### The draw as the screen's cost centre: a no-change diff is about 2.3 microseconds and `ui-redraw` is 0.5 ms per key. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: The draw as the screen's cost centre: a no-change diff is about 2.3 microseconds and `ui-redraw` is 0.5 ms per key.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The draw as the screen's cost centre: a no-change diff is about 2.3 microseconds and `ui-redraw` is 0.5 ms per key.

### The exact crossterm return on a closed non-controlling pty cannot be established from the code, because the enabled modes leave no event kind for `map_event` to drop and no branch that would spin. The smallest next evidence is a probe that logs the `poll` and `read` results on a closed non-controlling pty; until then the 29980 ms is a measured fact with an unproven mechanism. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: The exact crossterm return on a closed non-controlling pty cannot be established from the code, because the enabled modes leave no event kind for `map_event` to drop and no branch that would spin. The smallest next evidence is a probe that logs the `poll` and `read` results on a closed non-controlling pty; until then the 29980 ms is a measured fact with an unproven mechanism.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The exact crossterm return on a closed non-controlling pty cannot be established from the code, because the enabled modes leave no event kind for `map_event` to drop and no branch that would spin. The smallest next evidence is a probe that logs the `poll` and `read` results on a closed non-controlling pty; until then the 29980 ms is a measured fact with an unproven mechanism.

### The exact event crossterm reports on a closed pty cannot be established from the code alone, and this lineage may not run the case, so the trigger stays a named gap rather than a confirmed event kind. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: The exact event crossterm reports on a closed pty cannot be established from the code alone, and this lineage may not run the case, so the trigger stays a named gap rather than a confirmed event kind.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The exact event crossterm reports on a closed pty cannot be established from the code alone, and this lineage may not run the case, so the trigger stays a named gap rather than a confirmed event kind.

### The hook's own duration is not recorded, because vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time; the baseline's own note says the same. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: The hook's own duration is not recorded, because vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time; the baseline's own note says the same.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The hook's own duration is not recorded, because vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time; the baseline's own note says the same.

### The main loop as the source of the 29980 ms: it wakes four times a second and does not draw on a timeout. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: The main loop as the source of the 29980 ms: it wakes four times a second and does not draw on a timeout.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The main loop as the source of the 29980 ms: it wakes four times a second and does not draw on a timeout.

### The real per-tick child cost cannot be derived from the baseline, because the shim is what the screen talks to; it stays an inference from `cli-status-json`'s 268.2 ms. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The real per-tick child cost cannot be derived from the baseline, because the shim is what the screen talks to; it stays an inference from `cli-status-json`'s 268.2 ms.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The real per-tick child cost cannot be derived from the baseline, because the shim is what the screen talks to; it stays an inference from `cli-status-json`'s 268.2 ms.

### The seen-marker folder has no baseline case and this lineage may not measure it, so its growth rate stays unquantified; only the missing default prune is established. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The seen-marker folder has no baseline case and this lineage may not measure it, so its growth rate stays unquantified; only the missing default prune is established.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The seen-marker folder has no baseline case and this lineage may not measure it, so its growth rate stays unquantified; only the missing default prune is established.

### The split between cargo's freshness check and the test binaries cannot be derived from the baseline, because the case records one wall figure for the whole invocation. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The split between cargo's freshness check and the test binaries cannot be derived from the baseline, because the case records one wall figure for the whole invocation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The split between cargo's freshness check and the test binaries cannot be derived from the baseline, because the case records one wall figure for the whole invocation.

### The worker thread as the spinner: it blocks on a channel receive. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: The worker thread as the spinner: it blocks on a channel receive.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The worker thread as the spinner: it blocks on a channel receive.

### Treating `cli-help`'s 31.5 ms as the CLI's startup cost: it is the floor, not the cost, because the help path never loads the runtime. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating `cli-help`'s 31.5 ms as the CLI's startup cost: it is the floor, not the cost, because the help path never loads the runtime.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `cli-help`'s 31.5 ms as the CLI's startup cost: it is the floor, not the cost, because the help path never loads the runtime.

### Treating `queue-drain-10`'s 7209.7 ms as one batched pass: the drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating `queue-drain-10`'s 7209.7 ms as one batched pass: the drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `queue-drain-10`'s 7209.7 ms as one batched pass: the drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds.

### Treating `ui-idle`'s 0 % CPU as the screen's whole cost: the shim replaces the CLI, so the child cost is outside the measurement. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Treating `ui-idle`'s 0 % CPU as the screen's whole cost: the shim replaces the CLI, so the child cost is outside the measurement.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `ui-idle`'s 0 % CPU as the screen's whole cost: the shim replaces the CLI, so the child cost is outside the measurement.

### Treating the four kept-alive jobs as one cost: each is its own process with its own RSS, so the total is a sum, not a shared figure. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Treating the four kept-alive jobs as one cost: each is its own process with its own RSS, so the total is a sum, not a shared figure.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the four kept-alive jobs as one cost: each is its own process with its own RSS, so the total is a sum, not a shared figure.

### What the files wait on cannot be split from the baseline, because the reporter records durations and not the child processes or timers inside them. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: What the files wait on cannot be split from the baseline, because the reporter records durations and not the child processes or timers inside them.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: What the files wait on cannot be split from the baseline, because the reporter records durations and not the child processes or timers inside them.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Attributing the status-to-help gap to `better-sqlite3`: the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the SQLite binding from the other fifteen modules without a measurement this lineage may not run. (iteration 1)
- No published per-module import cost exists for this runtime, and this lineage may not measure, so the split inside the 237 ms gap stays an inference from the import graph rather than a measured decomposition. (iteration 1)
- Treating `cli-help`'s 31.5 ms as the CLI's startup cost: it is the floor, not the cost, because the help path never loads the runtime. (iteration 1)
- A per-run heartbeat tail: the interval is unref'd, so it cannot hold the process open. (iteration 2)
- No published figure covers this runtime's per-run bookkeeping, and this lineage may not measure, so the split between the child launch and the file writes inside the ~721 ms stays an inference from the call graph. (iteration 2)
- Treating `queue-drain-10`'s 7209.7 ms as one batched pass: the drain is a serial loop, so the figure is ten runs plus ten bookkeeping rounds. (iteration 2)
- No baseline case covers the Signal daemon or the tunnel, and this lineage may not measure, so their idle cost stays unquantified rather than zero. (iteration 3)
- Reading the negative `rss-slope` rows as a leak: `soak-intake-idle` falls from 105.9 MB to 92.1 MB and `soak-listener-slack` from 116.8 MB to 102.2 MB, so both shrink after warm-up and the slope is a settling curve, not growth. (iteration 3)
- Treating the four kept-alive jobs as one cost: each is its own process with its own RSS, so the total is a sum, not a shared figure. (iteration 3)
- A memory leak in the listeners or the intake: every soak row ends below its first RSS, so the slopes are settling curves. (iteration 4)
- The 25 ms channel lock poll as the source of the 1.38/s idle wake-ups: it is bounded to a 2 s write-path wait, while the idle figure is the 30 s long poll. (iteration 4)
- The seen-marker folder has no baseline case and this lineage may not measure it, so its growth rate stays unquantified; only the missing default prune is established. (iteration 4)
- A memory problem on the screen: 4.3 MB with a flat slope is the smallest footprint of the four surfaces. (iteration 5)
- The real per-tick child cost cannot be derived from the baseline, because the shim is what the screen talks to; it stays an inference from `cli-status-json`'s 268.2 ms. (iteration 5)
- Treating `ui-idle`'s 0 % CPU as the screen's whole cost: the shim replaces the CLI, so the child cost is outside the measurement. (iteration 5)
- A leak behind `ui-inbox-large`'s 13.8 MB: the figure is the 5000-item payload, and the pane draws a window of it. (iteration 6)
- The 90 ms first frame cannot be split between JSON parse and model build from the baseline, because the harness records only the first frame's arrival. (iteration 6)
- The draw as the screen's cost centre: a no-change diff is about 2.3 microseconds and `ui-redraw` is 0.5 ms per key. (iteration 6)
- A slow but eventual exit: the row is censored at 30 s with `exited` 0, so no exit was observed inside the window. (iteration 7)
- The exact event crossterm reports on a closed pty cannot be established from the code alone, and this lineage may not run the case, so the trigger stays a named gap rather than a confirmed event kind. (iteration 7)
- The main loop as the source of the 29980 ms: it wakes four times a second and does not draw on a timeout. (iteration 7)
- A CPU-bound suite: 2.38 average cores against thirteen files in flight means the suite waits. (iteration 8)
- Raising the worker count as a fix: the wall is 1.03× the slowest file, so more workers cannot shorten it. (iteration 8)
- What the files wait on cannot be split from the baseline, because the reporter records durations and not the child processes or timers inside them. (iteration 8)
- A CPU-bound cargo suite: 0.19 cores across the wall means the suite waits. (iteration 9)
- The 58 render tests as the cost: they draw into a test backend and hold no child. (iteration 9)
- The split between cargo's freshness check and the test binaries cannot be derived from the baseline, because the case records one wall figure for the whole invocation. (iteration 9)
- A load-induced timeout in the baseline: `timeouts` is 0 across three runs, so no test hit the bound. (iteration 10)
- Researching the two-drain cause: the topic excludes it and the head already holds the fix. (iteration 10)
- The hook's own duration is not recorded, because vitest counts `afterEach` inside the case duration and the JSON reporter carries no hook time; the baseline's own note says the same. (iteration 10)
- A contradiction between the test and the baseline: they measure different terminal relationships, and the harness says so in its own docstring. (iteration 11)
- The exact crossterm return on a closed non-controlling pty cannot be established from the code, because the enabled modes leave no event kind for `map_event` to drop and no branch that would spin. The smallest next evidence is a probe that logs the `poll` and `read` results on a closed non-controlling pty; until then the 29980 ms is a measured fact with an unproven mechanism. (iteration 11)
- The worker thread as the spinner: it blocks on a channel receive. (iteration 11)
- A single scalar score across surfaces: the baseline's units differ (wall, CPU, RSS, wake-ups), so the ranking stays a value-against-cost ordering with the unit named in each row rather than a summed index. (iteration 12)
- Ranking by absolute milliseconds alone: it would put the npm suite's 206114.9 ms wall above the screen's 29980 ms CPU, although the suite is a developer wait and the screen is a user-visible spin. (iteration 12)
- Ranking by surface order rather than by measured spread: the jobs surface would rank first on process count and last on every measured cost. (iteration 12)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
Synthesis: write the Recommendations table with PF ids in rank order, each row carrying its area token, value, cost, a citation and a phase-shaped plan seed naming the baseline case that proves it.

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
The measured baseline is `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md`, with the raw rows in `scratch/baseline.jsonl` and the harness in `scratch/harness/`. The head measured is `1c74b82d78d`.

### Bounded Context Snapshot

- Source pointers: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, `.skilled/crates/bots-tui/`, the installer that renders launchd jobs, `tests/` for the npm suite.
- Reuse candidates: the baseline case ids (`cli-help`, `cli-status-json`, `cli-drain-empty`, `bot-run-stub`, `queue-drain-10`, `soak-intake-idle`, `soak-listener-idle`, `ui-idle`, `ui-inbox-large`, `ui-redraw`, `ui-dead-tty`, `npm-suite`, `cargo-suite`, `chain-file`) are the citation keys for every number.
- Integration points: `research/research.md` Recommendations table, which the phase synthesis reads.
- Constraints and risks: the product is read only; no measurement may run; the two-drain chain case is out of scope for cause analysis.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 12
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-02T03:09:24.438Z
