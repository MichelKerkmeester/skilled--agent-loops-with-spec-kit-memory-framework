---
title: "Implementation Plan: Phase 19.1: measure-and-audit"
description: "Writes a measurement harness and a baseline of RAM and CPU over four surfaces, then runs one /deep:research:auto fan-out of thirteen iterations, twelve on Vibe deepseek-flash at max and one on Fable 5.2 high through cli-claude-code, and synthesizes a ranked research.md of PF rows with evidence and plan seeds. Nothing in the product changes."
trigger_phrases:
  - "performance audit plan"
  - "measure and audit plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 19.1: measure-and-audit

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | A Node ESM harness with no dependency outside Node apart from one python3 standard-library pty helper, Markdown and JSONL state from the deep-research workflow |
| **Framework** | `/deep:research:auto` from system-deep-loop, two-lineage fan-out at the default depth mode |
| **Storage** | `scratch/` for the harness and the baseline, `research/` for the run |
| **Testing** | `validate.sh --strict`, `node -e` reads of the config and the registries, `rg -c` counts on `baseline.md` and `research.md` |

### Overview
This phase measures first and researches second. The harness in `scratch/harness/` runs every minimum case at three runs or more over the four surfaces and renders `scratch/baseline.md`, then one fan-out of thirteen iterations reads that baseline and the code, two lineages in parallel: `vibe` on Vibe deepseek-flash at max for 12 and `fable` on Fable 5.2 at high through `cli-claude-code` for 1. The proof is the baseline rows and the run's own state: the merged registry reads 13 iterations, the Fable lineage's own reads 1, and the ranked table the acceptance rows count.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] T002's Fable probe and T003's Vibe preflight both passed
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research` exits 1, so the run starts fresh
- [ ] The release `bots-ui` exists from T005: `ls .skilled/crates/bots-tui/target/release/bots-ui` prints the path

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit --strict` prints `RESULT: PASSED`
- [ ] `tasks.md` has every task ticked and `implementation-summary.md` names the top three rows
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Measure, then a two-lineage fan-out

### Key Components
- **The harness**: `scratch/harness/measure.mjs` and `scratch/harness/cases.json`, one case at a time, three runs or more, one JSON line per run and metric
- **The `/deep:research:auto` workflow**: setup, the fan-out spawn, the merge, synthesis, the spec write-back and the continuity save
- **The fan-out runner**: starts each lineage as its own CLI process in `research/lineages/<label>/`, writes the child-dispatch preamble and the write fence into each lineage prompt, retries a failed lineage on the same executor
- **The `vibe` lineage**: Vibe print mode on `deepseek-flash`, whose roster row fixes thinking at max, `--auto-approve`
- **The `fable` lineage**: `claude -p` on `claude-fable-5-2` at `high` with `bypassPermissions`, Claude Code's own tools, web search among them
- **The merge**: writes the merged `research/findings-registry.json` and `research/fanout-attribution.md`

### Data Flow
The harness runs every case at three runs or more into `scratch/baseline.jsonl` and renders `scratch/baseline.md`. The run then reads that baseline and the code, spawns both lineages, merges them and compiles `research/research.md`.

### The harness

The harness lives in `scratch/harness/`: `cases.json` holds the case table and `measure.mjs` is a Node ESM script with no dependency outside Node. The one named exception is `pty-open.py`, a python3 standard-library helper that gives the screen cases their pty. 002 and 003 reuse both.

- `node measure.mjs --case <id> --runs <n> --out <dir> --name <name>` runs one case `n` times and refuses an `n` below 3. It appends one JSON line per run and metric to `<dir>/<name>.jsonl` with the fields `case`, `surface`, `metric`, `unit`, `value`, `command`, `head` (`git rev-parse --short=11 HEAD`), `load` (the 1-minute load average from `os.loadavg()[0]`), `loaded` (true when the run started above the load bar), `stateRoot` and `at`. `--out` defaults to this folder's `scratch/` and `--name` to `baseline`.
- `node measure.mjs --report --out <dir> --name <name>` writes `<dir>/<name>.md` from `<dir>/<name>.jsonl`. 001 uses `baseline`, 002 `remeasure` and 003 `after`. The report holds one row per case and metric under the header exactly `| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |`. Case is a kebab id, Surface one of the four Area values, Runs the repeat count, Head the 11-character sha and Load the median load as a decimal such as `2.31`.
- Every run starts its child with a fresh temp `HOME`, `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT` under `os.tmpdir()`. Its `PATH` puts the stub executor folder `runtime/tests/fixtures/stub-executor` first [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:26]. `SKILLED_BOTS_STATE_ROOT` is the variable that pins the state root [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:44]. The script refuses to start a case whose child environment would point any of the three outside `os.tmpdir()`. It never calls `launchctl`, `brew`, `security`, a URL or `~/Library/LaunchAgents`.
- The `suites` cases keep `CARGO_HOME` and `RUSTUP_HOME` at the account's `.cargo` and `.rustup`, read from `userInfo().homedir` before the temp HOME is set, and keep `~/.cargo/bin` on PATH. The refusal check covers only HOME, XDG_STATE_HOME and SKILLED_BOTS_STATE_ROOT.
- A temp `HOME` does not isolate the CLI on its own. The installer's seams take the account home from `userInfo().homedir`, not `HOME`, so the CLI still reads the real `~/Library/LaunchAgents` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:465]. A job there that names the checkout and pins a state root would answer before the temp one.
- Every case runs `bots` with `--repo <temp checkout>`: a temp git repo with one commit, a copy of `runtime/tests/fixtures/bots` and a `bots/config.json` whose `stateRoot` is the case's temp root, built as `botWorld` builds it [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:47]. No job in `~/Library/LaunchAgents` names that checkout.
- The intake secret is stored with `--store file`, and the intake listens on a free port above 1024 other than 47800, 8080 and 8787.
- Channel listeners run in-process on `fakeTransport` from `channel-support.ts`, never as `bots channel listen` children.
- No case runs `bots status` against a path that reaches the real `launchctl`. Status runs `/bin/launchctl print` only for the labels of an install record in its state root or of a job in `~/Library/LaunchAgents` whose label carries the checkout's identity [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:343] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1838]. The temp state root holds no install record, and the temp checkout declares the fixture identity `acme/tool` that `botWorld` writes, which no job in `~/Library/LaunchAgents` carried on 2026-12-01. So `cli-status-json` makes no `launchctl` call.
- `cli-status-json` seeds 200 run records into each run's fresh state root before that run, so every run is a cold index build. The harness writes `seeded: 200` and the last seeded run id to that run's JSON line, and keeps the last run's stdout as `<dir>/<name>-cli-status-json.json`. The case's `bots/config.json` `stateRoot` is that same fresh root, the path `SKILLED_BOTS_STATE_ROOT` names, because without it `bots status` resolves its root under the job environment as `dirname(SKILLED_BOTS_STATE_ROOT)/system-skilled-bots` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1062], an index every run would share. The harness refuses a run whose stdout `indexPath` does not start with that run's `stateRoot`.
- `head` is read from the worktree, not the temp checkout.
- A one-shot case runs under `/usr/bin/time -l` and records wall time, maximum resident set size and user plus system CPU. A soak case starts its process as a child, samples `ps -o rss=,%cpu=,time= -p <pid>` every 5 s for 5 minutes and records the median CPU, the RSS slope in MB per hour and the idle wake-ups per second from `top -l 2 -s 5 -pid <pid> -stats pid,cpu,idlew`.
- Each run records its child pid and process group. At the end of the run the harness sends SIGTERM, waits 2 s, sends SIGKILL to the pid and its group and waits for exit. Each run's child starts in its own session and process group (`spawn` with `detached: true`), so it has no controlling terminal. After the run, `pgrep -g <pgid>` must print nothing. Every pid it prints is killed with -9 and fails the case. The host-wide `pgrep -x bots-ui` and `pgrep -f 'bots[.]cjs.*(intake|channel) listen'` snapshots are written to the run's JSON line and never kill a pid outside that group. The pids `pgrep -g` printed go to the run's JSON line as `leftover`, an array that is empty on a clean run.

The minimum cases are below. The harness may add more and `implementation-summary.md` names each one it adds:

- `runtime`: `cli-help` (`node .skilled/bin/bots.cjs --help`), `cli-status-json` (`bots status --json` over a temp state root seeded with 200 run records), `cli-drain-empty` (`bots drain` with an empty queue), `bot-run-stub` (one `bots run` of a fixture bot on the stub executor) and `queue-drain-10` (a drain of 10 queued requests on the stub executor).
- `jobs`: `soak-intake-idle` (`bots intake listen` on loopback as a child process) and `soak-listener-idle` (each channel listener the harness can start with no network, through the transport seams of `runtime/tests/channel-support.ts`). The Signal daemon and the tunnel are third-party binaries that need the network, so 001 does not run them. The research reads their rendered jobs instead and the gap is recorded.
- `screen`: `ui-idle` (the release `bots-ui` over the fixture `bots` in a pty, idle) [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:31], `ui-inbox-large` (an inbox of 5,000 fixture items: maximum RSS and time to first frame), `ui-redraw` (200 arrow keys at 20 per second: CPU ms per key) and `ui-dead-tty` (seconds until exit and CPU in the 30 s after the pty master closes, the residual check). `pty-open.py` opens the pty with `os.openpty` and gives the child the slave as stdin, stdout and stderr without `setsid` or `TIOCSCTTY`, so the pty is not the child's controlling terminal and closing the master sends no SIGHUP. It sets the pty to 80 by 24 with `TIOCSWINSZ` and never reopens the slave by path. Before it starts the screen, `open('/dev/tty')` must fail with ENXIO, and it records `ctty: none` in the JSON line. The case records the mechanism and whether a SIGHUP arrived under `### Dead-tty residual` in `implementation-summary.md`, and it still kills the screen by pid with -9.
- `suites`: `npm-suite` (full `npm test` with the Vitest JSON reporter: wall, summed test time, the ten slowest files and the timeout count), `cargo-suite` (full `cargo test --frozen`: wall) and `chain-file` (`npx vitest run tests/chain.vitest.ts` alone: wall, plus the two-drain case's own duration and its `afterEach(cleanupTemp)` hook duration from the Vitest JSON reporter [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:31]).

Every case and the release build run through the suite lock, decision D7. Before each run `measure.mjs` reads `os.loadavg()[0]`. While it is above 8.0 it waits 60 s and reads again, for up to 10 minutes, then runs anyway and marks that run's JSON line `loaded`. After the load wait, `measure.mjs` takes the lock per run by spawning `bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh <process.cwd()> sh -c 'echo locked; exec cat >/dev/null'` and waiting for its `locked` line. It then reads `os.loadavg()[0]` for that run's `load`, and starts the measured child itself with `detached: true`, so the pid it times, samples and kills is the measured process. After the run it ends the holder's stdin, which releases the lock. If the harness dies, the holder reads end of input and the lock's EXIT trap frees it. For a screen case the child is `pty-open.py`; it prints the `bots-ui` pid as its first stdout line, and the harness samples that pid and kills both through the group. Every line records its load. The 8.0 bar is the coordinator's. At the usual load of 9 to 15, most runs wait the full 10 minutes and are marked `loaded`.

The release binary for the screen cases is built once by T005 through the suite lock: `cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. The crate's binary is named `bots-ui` [SOURCE: .skilled/crates/bots-tui/Cargo.toml:15].

### Run command

Run this one command from the repository root of a checkout of `system-skilled-bots`, from the top orchestrator's Claude Code session, after T012 writes the baseline and T013's preview passes. It is the plan-named workflow, so no other path replaces it.

```text
/deep:research:auto "Audit RAM and CPU use across four surfaces of skilled bots and rank improvement opportunities. Surface runtime: the bots CLI startup in .skilled/bin/bots.cjs and the drain, the runner, status and the request queue in .skilled/skills/system-skilled-bots/runtime/lib, for cold-start time, peak RSS and CPU per command and per bot run. Surface jobs: the launchd jobs that stay up, the drain job, the event intake listener, the channel listeners and the Signal daemon and tunnel jobs the installer renders, for idle CPU, wake-ups, memory growth and leaks. Surface screen: the bots-ui crate in .skilled/crates/bots-tui, for idle CPU, the 100 ms poll interval, redraw cost, memory with large inboxes and hang-up and orphan behaviour. Surface suites: the runtime npm suite and the crate cargo suite, for per-file cost, parallelism and the timeouts load causes. Give each of the four surfaces at least two iterations. The two-drain chain case in chain.vitest.ts is a known test defect under its own fix, so treat its baseline row as a re-measure and do not research its cause. In the baseline a single RSS step inside the fit window dominates rss-slope, so read each rss-slope row with the first and last RSS and the warm-up printed beside its median. Read the measured baseline in specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md and the code, and use web search for the known costs of crossterm, ratatui, tsx, vitest and better-sqlite3. Run no full test suite, no soak and no measurement. Call no launchctl, brew or keychain, start no listener and call no provider API. Web search is allowed and expected. Change no product file. Cite every product claim as [SOURCE: path:line], every web claim with its URL and every number with its baseline case id. No recommendation may let a bot start, queue, schedule or answer another bot, and none may add a desktop app, a research skip list or a browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids PF-01 upward in rank order of value against cost, Area as exactly one of the tokens runtime, jobs, screen or suites, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the scope, the files it touches, the baseline case that proves it and its first acceptance check." --spec-folder=specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit --stop-policy=max-iterations --executor=cli-mistral-vibe --model=deepseek-flash --iters=12 --label=vibe --executor=cli-claude-code --model=claude-fable-5-2 --reasoning-effort=high --sandbox-mode=danger-full-access --iters=1 --label=fable --concurrency=2
```

The two `--executor` groups select fan-out, and every fan-out lineage needs a `cli-*` kind because a native lineage is refused [SOURCE: .skilled/commands/deep/assets/deep-research-presentation.txt:146].

### The fan-out config

```json
{"executors":[{"kind":"cli-mistral-vibe","model":"deepseek-flash","iterations":12,"label":"vibe"},{"kind":"cli-claude-code","model":"claude-fable-5-2","reasoningEffort":"high","sandboxMode":"danger-full-access","iterations":1,"label":"fable"}],"concurrency":2}
```

### Why each flag

| Flag | Value | Why |
|------|-------|-----|
| `--depth-mode` | not passed, so `default` | Q054 names no depth mode. The default gives every lineage the whole topic, so the one Fable iteration and the twelve Vibe ones each see all four surfaces [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:75]. Expansive would deal 3 to 6 frontier nodes round-robin, so each lineage, the one Fable iteration among them, would work only its share of the four surfaces [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1132] |
| `--stop-policy` | `max-iterations` | Convergence is telemetry only, so each lineage runs every one of its iterations and must close with `maxIterationsReached` |
| `--executor` groups | one per lineage | Each group's `--iters` is kept as given, so the split is exact: 12 on `vibe` and 1 on `fable`. No `--max-iterations` is passed, so no lineage takes a second budget |
| `--reasoning-effort` | `high` on Fable, none on Vibe | Vibe has no effort flag, its row fixes max [SOURCE: .vibe/config.toml:20] |
| `--sandbox-mode` | `danger-full-access` on Fable, none on Vibe | Fable's default `workspace-write` runs `acceptEdits` and cannot run Bash in `-p` mode, so it could not record state. Vibe accepts only read-only, which would leave it unable to write |
| `--concurrency` | `2` | Both lineages run at once |

The topic carries the deliverable's literal table header and the baseline path, because each leaf sees only the topic and the strategy, never this plan. The topic holds no backtick and no dollar sign, so no shell expands it.

### Dry-run preview

`--dry-run` appended to the command runs the fan-out preview and writes nothing. No digest was recorded at plan time, so T013 runs the preview right before the run and records its `topic_digest` and its two lineages under `### Probes` in `implementation-summary.md`.

### Executor facts

- Vibe's roster is closed to `deepseek-flash` and `glm-flash` [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:457]. Max is the row's thinking field [SOURCE: .vibe/config.toml:20], so no effort flag is passed.
- A Vibe group passes no `--sandbox-mode`. Read-only leaves a Vibe lineage with only its read tools, so it could not write its state. With no sandbox mode the lineage runs `--auto-approve` with no confinement, and its writes are fenced only by the lineage prompt and the fan-out's post-hoc containment check.
- Vibe web search is unconfirmed, so the web source rests on the Fable iteration.
- The roster doc still names `claude-fable-5-1` as the current Fable, while the probe of 2026-12-01T13:41:00Z on Claude Code 2.1.333 answered `OK` for `claude-fable-5-2` at `--effort high`. T002 probes the id again before the run.
- `--extend` is refused with fan-out [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365].
- The lineages measure nothing. A number a lineage wants becomes a harness case in its plan seed, and 002 measures it.

<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface. It writes only the harness, the baseline and the research inside this folder.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup records the head and the machine, probes Fable, checks Vibe and builds the release screen. Measure writes the harness and runs every case into the baseline. Run is the one command in section 3, and its verify reads the config, the counts and the dispatch record. Synthesis and Close check the ranked table, the citations, the exclusions and the tree, then validate the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no product code | None |
| Integration | The baseline rows, the root config, the registries and the iteration files | `rg -c` and `node -e` reads, as `acceptance-criteria.md` writes them |
| Manual | The operator reads `scratch/baseline.md` and the ranked table in `research/research.md` | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The suite lock | Internal | Green | A heavy case runs beside another unit's suite and the load skews the numbers |
| The `cli-claude-code` dispatch on `claude-fable-5-2` | Internal | Yellow until T002 probes it | The run does not start |
| `vibe` 3.1.2 with its sign-in key | External | Yellow until T003 checks it | The Vibe lineage drops to the fallback in section 7 |
| The stub executor and the fixture bots | Internal | Green, both in the runtime tests | The runtime and screen cases lose their child |
| Web search from the Fable lineage | External | Green, Claude Code's own tools | The web source is lost and the run records the gap |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the run changes a file outside this folder, a lineage fails or a lineage ends short of its iteration count.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding.

### Vibe fallback

The fallback follows the parent's Fallback order and the operator's Q038 answers for 016, applied here by the coordinator. Vibe's `deepseek-flash` is the same DeepSeek Flash model, served by a `mistral`-provider roster row and billed to the Vibe budget. The LLM Gateway route of that model, `deepseek-v4.1-flash-1017`, is not on Vibe's closed roster [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:457] and runs only through `cli-pi`.

The fan-out runner cannot swap a lineage's model mid-run. Its retries and its per-lineage rerun command reuse the same matrix, and a finished lineage is matched on its recorded kind, model and effort. So a dropped lineage is moved out of the merge and re-run, in two steps:

1. Trigger: after the fan-out returns, `research/orchestration-summary.json` lists the `vibe` lineage as failed, for a `429`, a `402`, a provider quota refusal or any failure left after the pool's own retries. The same trigger fires when the `vibe` lineage's own `findings-registry.json` reads fewer iterations than its `--iters`.
2. Archive before every re-run: `mkdir -p specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research_archive && mv specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research/lineages/<label> specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research_archive/<label>-<UTC stamp>`, where `<label>` is the failed lineage's label. The merge reads every folder under `research/lineages/`, so a folder left there would add its partial count.
3. Step one, the same model on Vibe. Re-run the same command unchanged, so the `vibe` lineage runs again on `cli-mistral-vibe --model=deepseek-flash`. This covers a transient failure.
4. Step two, the LLM Gateway route. Only if step one fails as well or if the first failure was a Mistral quota or provider error, which a re-run on the same provider would meet again: archive the failed lineage again, then re-run with the Vibe group replaced by `--executor=cli-pi --model=deepseek-v4.1-flash-1017 --reasoning-effort=max --iters=12 --label=pi-fallback`, every other flag unchanged.
5. In both steps the finished `fable` lineage keeps its label and executor, so the runner skips it as finished, and the merge and synthesis rerun over both lineages. With no frontier, the re-run lineage takes the whole topic, as the dropped one did.
6. Record each step under `### Lineage fallbacks` in `implementation-summary.md`, one row per step: `| Dropped lineage | Cause | Archived to | Fallback lineage | Model | Iterations |`.

If the `fable` lineage fails, the same command is re-run unchanged after archiving it, so its rerun keeps `claude-fable-5-2`.

### Resume and restart

A crashed run, with its root config and lineage folders intact, resumes by running the same command again: a finished lineage is skipped as finished and an unfinished one runs again. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`. `--extend` is refused with fan-out [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365].

### Duration

Each lineage runs the workflow's loop with a 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709]. On record, Vibe research lineages in this track ran 10 to 13 iterations in 6 to 16 minutes, so 12 is expected to fit, and one Fable iteration is short.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Measure ──► Run ──► Synthesis and Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Measure |
| Measure | Setup | Run |
| Run | The baseline | Synthesis and Close |
| Synthesis and Close | Both lineages finishing | Child 002, which re-measures and ranks this child's findings |
<!-- /ANCHOR:phase-deps -->

---
