---
title: "Implementation Summary"
description: "Phase 19.1 is complete: a baseline of 62 rows over four surfaces and a 13-iteration fan-out that ranks 18 RAM and CPU opportunities."
trigger_phrases:
  - "measure and audit implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit"
    last_updated_at: "2026-12-02T03:57:59Z"
    last_updated_by: "generate-context"
    recent_action: "Deep research finished after 13 iterations and the phase closed"
    next_safe_action: "Hand phase 19.1 to 002-synthesis, which re-measures and ranks these findings"
    packet_purpose: "Purpose: The operator gets one baseline and one ranked list of RAM and CPU improvements, each with its evidence and a plan seed, so 002 can re-measure and rank them and 003 can build the approved ones."
    blockers: []
    key_files:
      - "research/research.md"
      - "scratch/baseline.md"
      - "implementation-summary.md"
    session_dedup:
      fingerprint: "sha256:5c1d945f2b8841f7132049d2b74ef11cde78a69699b0d1b6d1063135960a141c"
      session_id: "019-plan-001-summary"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-measure-and-audit |
| **Status** | Complete |
| **Completed** | 2026-12-02 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The harness measured all sixteen cases at three runs each at head `1c74b82d78d`, and a `/deep:research:auto` fan-out of 13 iterations, 12 on Vibe `deepseek-flash` and 1 on Fable `claude-fable-5-2` at high, ranked 18 RAM and CPU opportunities in `research/research.md`. Nothing in the product changed.

### Phase 19.1: measure-and-audit

A harness and a baseline of RAM and CPU over the runtime, the long-lived jobs, the screen and the suites, then thirteen research iterations, twelve on Vibe and one on Fable 5.2 high, rank the improvements by value and cost.

### Top three rows

| ID | Opportunity | Area | Value | Cost |
|----|-------------|------|-------|------|
| PF-01 | Exit the screen when its terminal closes without a hang-up signal | screen | High | S |
| PF-02 | Cap suite parallelism and run the process-starting files in a narrower project | suites | High | S |
| PF-03 | Import only the modules a verb needs | runtime | High | S |

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/harness/measure.mjs` and `scratch/harness/cases.json` | Created | The harness and its case table |
| `scratch/baseline.jsonl` and `scratch/baseline.md` | Created | The baseline over four surfaces |
| `research/` | Created | The fan-out's lineages, merged registry and ranked `research.md`, written by the workflow |
| `spec.md`, `tasks.md`, `acceptance-criteria.md` and `implementation-summary.md` | Updated | The workflow's note and findings block, the ticks, the Met rows and the close |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Vibe workers wrote every doc edit and the root synthesis, one file per brief, and the coordinator ran the harness, the dry run, the fan-out runner and the workflow's synthesis scripts from Bash, then verified each step.

### Probes

| Probe | Result | Command |
|-------|--------|---------|
| Head | `78030e1c043` | `git rev-parse --short=11 HEAD` |
| Load | `18:32  up 5 days,  9:18, 3 users, load averages: 4.92 7.55 7.95` | `uptime` |
| Machine | 18 cores and 68719476736 bytes (64 GiB) of memory on an Apple M5 Max | `sysctl -n hw.ncpu hw.memsize` and `sysctl -n machdep.cpu.brand_string` |
| Node | `v26.13.0` | `node --version` |
| Cargo | `cargo 1.92.0 (344c4567c 2025-10-21)` | `cargo --version` |
| Fable dispatch | Replied `OK` with exit 0 on model `claude-fable-5-2` at effort `high`, Claude Code 2.1.333, run from the worktree root at 2026-12-01T17:33:05Z | `claude -p --model claude-fable-5-2 --effort high "Reply with OK" </dev/null 2>&1` |
| Vibe preflight | `vibe` is on PATH, prints `vibe 3.1.2`, the keychain item answers with exit 0 and the `deepseek-flash` row reads `thinking = "max"`, so the Vibe lineage starts on its own route | `command -v vibe`, `vibe --version </dev/null`, `/usr/bin/security find-generic-password -s ai.mistral.vibe -a MISTRAL_API_KEY >/dev/null` and `rg -A1 '^alias = "deepseek-flash"$' .vibe/config.toml` |
| Research folder | Absent, `ls` exit 1, so the run starts fresh | `ls specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research` |
| Release screen | Built in 7.13 s through the suite lock with exit 0, and the binary exists | `bash suite-lock.sh "$PWD" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` and `ls .skilled/crates/bots-tui/target/release/bots-ui` |
| Chain fix | Yes. The head holds the 018.011 follow-up of Q056: `e2e280de03a` deletes each round's temp folders inside the round (`chain.vitest.ts:530`) under a 180 s case timeout (`chain.vitest.ts:532`), and `47836223195` kills every follower still live when a case ends (`chain.vitest.ts:142`) | `git merge-base --is-ancestor e2e280de03a HEAD` and `git merge-base --is-ancestor 47836223195 HEAD` both exit 0 |
| Dry run | `topic_digest` `59d0c91fea09bc18694c119a435bc4928c2c18d8ac3436094859ee716bf220b1`. The `fable` entry passes `--model claude-fable-5-2 --permission-mode bypassPermissions` and `--effort high` with `iterations: 1`, the `vibe` entry reads `command: null` with the note that ends "so the preview does not build it", the per-lineage `base_cost_units` read `vibe` 12 and `fable` 1 and `estimated_cost_units` reads 13. The preview halted at `step_fanout_spawn` and `git status --porcelain` read the same before and after, at 2026-12-02T03:07:01Z | `fanout-run.cjs --preview` with the plan's topic and fan-out config, threshold 0.05, stop policy `max-iterations`, convergence mode and depth mode `default` |

### Harness

The harness is three files in `scratch/harness/`: `cases.json` holds sixteen cases, `measure.mjs` runs one case at a time and renders the report, and `pty-open.py` gives the screen cases their pty. The sixteen are the fourteen minimum cases plus the Slack and WhatsApp listener soaks a review asked for.

| Decision | What the harness does | Why |
|----------|-----------------------|-----|
| Lock per run | Each run starts the holder `bash suite-lock.sh <cwd> sh -c 'echo locked; exec cat >/dev/null'` with its TMPDIR pinned to `getconf DARWIN_USER_TEMP_DIR`, waits for its `locked` line and ends the holder's stdin after the run. Every JSON line records that folder as `lockTmpdir` | The plan's lock-holder design. A harness that dies closes the holder's stdin, `cat` ends and the lock's exit trap frees the lock. The pinned TMPDIR gives every caller the same machine-wide lock |
| Temp state | Each run gets a fresh root under `os.tmpdir()` with its own HOME, XDG_STATE_HOME, SKILLED_BOTS_STATE_ROOT and TMPDIR. The harness refuses a child whose three variables point anywhere else | Plan section 3 |
| Child environment | Only named variables reach a child, and the working `node` comes first on PATH | The Homebrew `node` on this machine fails to load `libsimdjson`, and the stub executor broke when it ran first |
| Own group | Every measured child starts with `detached: true`, so it leads its own session and process group. A kill targets that pid or `-pgid` only | Other units run `bots-ui` pty tests on this machine |
| Leftover check | After a run the harness polls `pgrep -g <pgid>` for up to 2 s. Pids still there go to `leftover`, fail the run and get one SIGKILL sent to the whole group. Then it polls `pgrep -f` on the run's unique temp root name for up to 2 s, and any process that left the group for its own session and is still there is recorded in `strays` and `leftover` and killed by its pid. A `pgrep` error stops the harness instead of reading as an empty group | A killed screen's last node read can outlive the screen by milliseconds, and a detached precheck or a pty test's screen leaves the group. A process still shutting down is given the same grace as the group |
| Time budget | Every case carries `timeoutMs`. A one-shot still running at its budget gets one SIGKILL sent to its group and fails with `timeout`. After the child exits the harness waits 2 s for its pipes to close, runs the group check, then waits for the pipes only until the case's budget runs out. A pipe still held then fails the run as `leftover` with `pipeHeld`, the holder `lsof` finds is recorded in `leftover` and killed, and the pipes are closed. A soak is capped at its soak seconds plus `timeoutMs`. SIGINT, SIGTERM and SIGHUP stop the run and an exit handler kills a group still live | A run that never ends would hold the suite lock and the machine, and a process outside the group that holds the stdout pipe would keep the run open |
| Soak sampling | Each soak sample reads `rss`, `%cpu`, `time` and `stat` from `ps`, and a zombie counts as gone, so a screen that exits during a soak fails the run as `exited-during-soak` | A screen that exits stays a zombie until the pty helper reaps it, and `ps` prints a zombie with rss 0 and time 0, which read as three good runs of zeros |
| Tree usage | `max-rss` of a one-shot case is the largest single process in its tree and `cpu` sums the tree | macOS `wait4` usage counts every descendant the child reaped: `/usr/bin/time -l` over a node child that filled 300 MB reported 352485376 bytes |
| Screen's own usage | The screen cases take the screen's own peak RSS and CPU from `ps` on every pump pass until the first frame and every half second after that, and keep the tree values as extras | The screen starts one short-lived node read per refresh, whose 55 MB peak hid the screen's own 4 MB. Sampling every pass at start-up keeps the start-up peak |
| Screen start tab | The screen opens on Activity. Ready means its title reads `waiting - bots`, `ui-inbox-large` presses Alt+2 and waits for the first `perfq-` item and `ui-redraw` alternates down and up arrows on the Activity list | The screen writes each word with a cursor move before it, so only a single token is a reliable marker |
| Queue setup | `queue-drain-10` runs `bots run manual-ok` once before it queues ten requests | A queued run uses only approved bytes. Without the manual run every request was quarantined `definition-unapproved` |
| Secrets | The intake, Telegram, Slack and WhatsApp secrets are stored with `--store file` | The keychain store would be a host call |
| Soak length | `--soak-seconds` defaults to 300 and refuses less than 120. `rss-slope` is fitted only over the samples after the warm-up, the later of 30 s or the first quarter of the soak, so at least 90 s remain for the fit. Each soak line records `rssWarmupSeconds`, `rssFirst` and `rssLast` | A fit from the ready line read start-up growth as a leak: a node process at about 53 MB whose heap grows in steps read 34 to 50 MB/h over 120 s |

### Harness deviations

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | `soak-listener-idle`, `soak-listener-slack` and `soak-listener-whatsapp` run the Telegram, Slack and WhatsApp listeners through the exported `runChannelVerb` with an injected fetch and a fake socket. Signal is not measured | Telegram and Slack start against recorded replies and the WhatsApp listener binds 127.0.0.1 with no network. Signal needs its daemon, so 001 records it as a gap for 002 |
| 2 | `chain-file` records the two-drain case's duration and no separate `afterEach(cleanupTemp)` duration. The report prints the same note under `## Chain cleanup hook` in `baseline.md` | The Vitest JSON reporter carries no hook field, and Vitest's runner counts `afterEach` inside the case duration |
| 3 | `idle-wakeups` reads `proc_pid_rusage(pid, RUSAGE_INFO_V2)` through python3 ctypes when sampling starts and ends, and reports `ri_pkg_idle_wkups` plus `ri_interrupt_wkups` per second. The `top` reading stays only as the extra `topIdleWakeups` | `top` printed 0 for a node process with a 10 ms timer. Over 10 s on 2026-12-01 the kernel counters read 178.9 per second for that timer and 0 for a 1 h timer |
| 4 | The npm suite runs with SKILLED_BOTS_STATE_ROOT pinned to the run's temp root | Plan section 3 gives every child the three temp variables. The `failed` count shows whether that changed a test |
| 5 | A Vibe worker that built the time budget ran an unfiltered host-wide loop of `kill -9` over every pid that `pgrep -f setInterval` printed | What it matched is unknown. A review read the loop from the worker's session journal and infers it matched at least the worker's own orphaned probe. Every later brief carries the line "never kill by name or by pattern, only the run's own pid or process group" |

### Test-isolation defect

The smoke run of `npm-suite` reports `failed = 1`, and the baseline keeps that count and the name. The failing test is `IO-05 ui reads the skilledTree key > falls back without a config file` in `tests/cli-ui.vitest.ts`. It is a test-isolation defect and not a performance finding. With no config file the `ui` verb falls back to the worktree's own Skilled tree, finds the release `bots-ui` this unit built, passes the exit-4 refusals and returns the binary's own status, while the test expects 4. The fix is a temp `--skilled-tree` in that test. This phase is read-only on the product, so the test stays as it is.

### Dead-tty residual

The `ui-dead-tty` case ran 3 of 3 good runs at head `1c74b82d78d` with loads 6.01 to 6.34.

| Question | Observed | Evidence |
|----------|----------|----------|
| Pty mechanism | `pty-open.py` opens the pty with `os.openpty`, gives `bots-ui` the slave as stdin, stdout and stderr with no `setsid` and no `TIOCSCTTY`, and checks `/dev/tty` before and after the open. Every run recorded `ctty: none`, then the helper closed the master | The `ctty` field of each `ui-dead-tty` line in `scratch/baseline.jsonl` |
| SIGHUP | None arrived in any run: `sighup` false and `exitSignal` null | The `sighup` and `exitSignal` fields |
| Exit after close | The screen did not exit within the 30 s window in any run, so `exited` reads 0 and `exit-after-close` is censored at `>= 30` | The `exited`, `exit-after-close` and `censored` fields |
| CPU after close | 29910, 29980 and 30000 ms of screen CPU in the 30 s after the master closed, one full core for the whole window | The `cpu-after-close` lines |
| Cleanup | The harness killed the screen through its process group in every run and `leftover` and `strays` stayed empty | The `leftover` and `strays` fields |

### Dispatches

| Lineage | Executor | Model | Effort | Iterations | Outcome |
|---------|----------|-------|--------|------------|---------|
| fable | cli-claude-code | claude-fable-5-2 | high | 1 | succeeded, 14 minutes, stop reason `maxIterationsReached`, closed with a containment advisory on `implementation-summary.md` |
| vibe | cli-mistral-vibe | deepseek-flash | max | 12 | 12 iterations in 27 minutes, then exit 2 on a provider `502` in the lineage's own synthesis. Resumed with the runner's rerun command, which wrote `research.md` and exited 0 in 8 minutes with no new iteration. Stop reason `maxIterationsReached` |

### Deviations

The plan unit wrote these docs from the 019 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | No dry-run `topic_digest` is recorded in the plan | The 016 precedent recorded one at plan time. This plan unit runs no workflow, so T013 records it before the run |
| 2 | Acceptance checks hold no shell pipe and no regex alternation inside a table cell | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe. Process substitutions, `-e` patterns and `if` blocks stand in |
| 3 | The `vibe` lineage was resumed with the runner's printed rerun command (`--only-lineage vibe`), not archived and re-run as `plan.md` section 7 step 2 writes | The first attempt wrote all 12 iterations, then exited 2 with `infrastructure_failure`: a provider `502` `backend_error` during the lineage's own synthesis (`research/lineages/vibe/vibe-output/export.json`). The archive step keeps a partial count out of the merge, and this lineage held its full count, so section 7's Resume path applied. The resume wrote `lineages/vibe/research.md`, exited 0 and left 12 iteration rows, and T014's count reads `13 1 13` |
| 4 | The `fable` lineage closed `completed_with_containment_advisory` on `implementation-summary.md` | The quarantined patch under `research/lineages/fable/containment/quarantine/1/` holds only the `Dry run` probe row, which the Vibe worker `d9-dryrun-row` wrote while the lineage ran. The lineage's own `research.md` says it changed no file outside its folder, and the row was kept as written |
| 5 | The root `research.md` was written by a Vibe worker from the two lineage syntheses under five coordinator rulings, each checked against the code | The unit's executor rule puts every doc write on a Vibe worker. The rulings: the screen refreshes every 5000 ms (`state.rs:985`), the dead-tty spin is crossterm's zero-byte read loop, suite contention ranks before file splits, the vault read keeps every value (`dispatch.ts:295`) and the seen-marker prune is dropped as disk, not RAM or CPU |

### Auto-decisions

The operator was asleep and asked not to be stopped. Each point where this unit would have asked took the plan's documented default.

| # | Auto-decision | Default taken |
|---|---------------|---------------|
| AUTO-DECISION 1 | Resume the `vibe` lineage after its post-iteration `502` rather than archive it and re-run 12 iterations | `plan.md` section 7, Resume and restart: a crashed run with its root config and lineage folders intact resumes by running the same command again |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Measure before research | Every finding stands on a baseline number with its command, head, load and repeat count (phase goal D2) |
| Vibe x12 beside Fable 5.2 high x1 | The operator's answer of Q054. The 12 is the coordinator's revisable default, three per surface |
| Lineages measure nothing | A single run is never a finding, so a number a lineage wants becomes a harness case for 002 |
| The Signal daemon and the tunnel are read, not run | They are third-party binaries that need the network, which phase goal D1 rules out |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Baseline | 16 cases at 3 of 3 good runs in 3 attempts, 186 JSON lines, no leftover, stray or forced kill: `rg -c '"leftover":\[[0-9]' scratch/baseline.jsonl` exit 1 |
| Baseline report | `node scratch/harness/measure.mjs --report --out scratch` exit 0, 62 rows, surface counts 15, 20, 14 and 13 |
| Fan-out count | T014's `node -e` printed `13 1 13` |
| Ranked table | T015 and T016 printed `1` header and `18` rows, every row with seven cells, an area, a value, a cost and evidence |
| Citations | All 84 distinct `[SOURCE: path:line]` tags in `research/research.md` resolve |
| Synthesis closeout | `synthesis-closeout.cjs` exit 0, `synthesis_complete` committed through `append-mode-event.cjs` with 13 iterations |
| Strict validation | `validate.sh --strict` printed `RESULT: PASSED` |
| Goal check | `check-goal.cjs goal.md` printed `RESULT: PASSED (5/5 checks)` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Fable model id rests on a probe.** The `cli-claude-code` roster doc names `claude-fable-5-1`, while a probe on 2026-12-01 answered `OK` for `claude-fable-5-2` at `high`. T002 probes it again before the run.
2. **No dry-run digest was recorded at plan time.** T013 records it right before the run.
3. **The pipe wait can last a whole case budget.** When a process outside the run's group holds the child's stdout pipe, the harness waits for the pipe until the case's `timeoutMs` runs out, which is up to 30 minutes for `npm-suite` and `cargo-suite`, with the suite lock held. No baseline case starts such a process, so a long silent wait on a suite case points here.
<!-- /ANCHOR:limitations -->

---
