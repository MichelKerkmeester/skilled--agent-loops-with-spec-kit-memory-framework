---
title: "Tasks: Phase 19.3: improvements-build"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "performance improvements tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 19.3: improvements-build

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: the command prints the expected output`

Every command runs from the repository root. Export the variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/019-performance-audit; C=$N/003-improvements-build; C1=$N/001-measure-and-audit; C2=$N/002-synthesis; H=$C1/scratch/harness; HC=$C/scratch/harness; RT=.skilled/skills/system-skilled-bots/runtime; L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm the gates are open (`$C2/research/research.md`, the 018 acceptance files). Verify: `rg -c '^Final verdict: PASS$' $C2/research/peer-review.md` prints `1`, `rg -c '^Approved rows: ' $C2/research/research.md` prints `1`, `rg -c '\| Unmet \|' $C2/acceptance-criteria.md` prints nothing, and `for u in 012-channel-messages 013-grants-and-skills 014-trigger-extensions 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing. Record the head and the 018.009 follow-up's merge sha under `### Probes` in `implementation-summary.md`. If any check fails, stop.
- [x] T001 Fill the Approved rows table (`$C/spec.md` section 3) with one row per id on 002's `Approved rows:` line: its Opportunity from 002's ranked table, its harness case from its plan seed, its Baseline median from `$C1/scratch/baseline.md`, its Re-measure median from `$C2/scratch/remeasure.md`, its Unit, and `-` in After median and Verdict. Verify: `diff <(rg '^Approved rows: ' $C2/research/research.md | rg -o 'PF-[0-9]{2}' | sort) <(rg -o '^\| PF-[0-9]{2} ' $C/spec.md | rg -o 'PF-[0-9]{2}' | sort)` prints nothing.
- [x] T002 Add one build task per approved row to Phase 2 of this file (`$C/tasks.md`), numbered T101 upward, each naming the row's files, its change from its plan seed and its test named `describe('PF-nn ` in a Vitest file or `fn pf_nn_` in the crate, with a verify that runs that one test. Verify: `rg -c '^- \[ \] T1[0-9]{2} ' $C/tasks.md` prints the number of rows in the Approved rows table.
- [x] T003 Not needed: the line names twelve rows. Only when the line reads `Approved rows: none`: add `$C/decision-record.md` with `ADR-001` naming the Q id on 002's `Decision:` line, mark AC-002 to AC-008 `Waived` against `ADR-001` and go to T011. Verify: `rg -c '^### ADR-001' $C/decision-record.md` prints `1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Build

Each row is one commit. Each brief below is one worker turn on the files it names, and the letters run in order. A worker reads the symbol before it edits, writes no row id in a comment and no em dash. The orchestrator first writes the named test alone and sees it fail where the change makes that possible, then runs the change. `VT` is `npx vitest run --no-coverage` inside `$RT` and `CT` is `cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. What can break and how it shows is the row's line in `plan.md`, FIX ADDENDUM.

- [x] T012 Copy the harness (`$HC`). `cp -R $H/. $HC/`. In `cases.json` add four cases, each a copy of an existing one with only the named keys changed: `cli-status-seed-200`, `cli-status-seed-2000` and `cli-status-seed-20000` from `cli-status-json` with `setup` `world-seed-sized-<n>`, `check` `status-index-sized` and `timeoutMs` 1800000, and `queue-drain-10-vault` from `queue-drain-10` with `setup` `world-queue-10-vault`. In `measure.mjs` leave every existing function as it is and add: `seedWorldSized(ctx, count)`, a copy of `seedWorld` whose child pads run ids to 5 digits and whose `spawnSync` timeout is 1800000, `setupWorldSeedSized(ctx, count)` that calls `setupWorld`, rewrites `bots/config.json` with `retention: { indexRowsPerIdentity: count, runFoldersPerBot: count, skippedSlotsPerSummary: 100, closedNeedsYouPerIdentity: 200, seenMarkerDays: null }` and commits it as `setupWorld` does, then seeds, then runs `botsCall(ctx, ['status', '--rebuild'])`, and sets `ctx.extras.seeded` and `ctx.extras.lastSeededRunId`, `checkStatusIndexSized`, a copy of `checkStatusIndex` that takes the count from `ctx.extras.seeded`, pads to 5 digits and writes `<name>-<case>.json`, `setupWorldQueue10Vault`, which calls `setupWorldQueue10` and then `secret set perf-value-<k> --store file` for `k` 01 to 20 with a distinct value on stdin, as `setupWorldIntakeSecret` does, and the six entries in `SETUPS` and `CHECKS`. In `shimText` add the PF-06 branch: when `args[0] === 'inbox'` and `--with` is present and `inbox` is not null, print `{ "version": 1, "parts": {...} }` where `inbox` is `{ "code": 0, "stdout": <the file text>, "stderr": "" }` and each named part is the fixture's own answer for that verb. Verify: `diff $H/measure.mjs $HC/measure.mjs | rg -c '^<'` prints nothing, `node $HC/measure.mjs --case cli-status-seed-200 --runs 1 --out "$(mktemp -d)" --name trial` and the same with `queue-drain-10-vault` each end with exit 0.
- [x] T101 PF-01 exit on hang-up (`src/terminal.rs`, `src/app.rs`, `src/event.rs`, `tests/pty_smoke.rs` of `.skilled/crates/bots-tui`). (a) `terminal.rs`: add `pub fn input_is_terminal() -> bool` (`libc::isatty(0) == 1`) and `pub fn hung_up() -> bool`, which calls `libc::poll` on one `pollfd { fd: 0, events: libc::POLLHUP, revents: 0 }` with timeout 0 and returns whether the call returned above 0 and `revents` holds any of `POLLHUP`, `POLLERR` or `POLLNVAL`. The doc comment says that macOS reports the hang-up only when the event is asked for, and that the read loop of the terminal library never ends on it. (b) `app.rs::run`: read `let watched = crate::terminal::input_is_terminal();` before the input thread starts, and in the `RecvTimeoutError::Timeout` arm take `signal_message()` first, then, when `watched && crate::terminal::hung_up()`, use `Msg::Terminate { signal: libc::SIGHUP }`, else `continue`. (c) `event.rs`: read `watched` the same way before the loop and, after the signal check and before `crossterm::event::poll`, send the same message and return when the terminal is hung up. (d) `pty_smoke.rs`: give `start_held_screen` a second parameter `own_session: bool` that skips the `pre_exec` block when false, and pass `true` at its four calls. Add `fn pf_01_a_closed_terminal_without_a_signal_ends_the_screen`, which starts with `own_session` false, waits for `pending approval`, sleeps 1 s as its neighbours do, drops the master, and asserts `wait_exit(.., HANGUP_LIMIT)` is `Some` with code `128 + libc::SIGHUP`. Docs: the exit table of `crates/bots-tui/README.md`, `tests/README.md` and `terminal-screen.md` in the feature catalog say that a closed terminal quits with 129. Verify: `$CT --test pty_smoke pf_01_` prints `1 passed`.
- [x] T102 PF-02 worker cap (`$RT/vitest.config.ts`, new `$RT/tests/suite-shape.vitest.ts`). (a) Export from `vitest.config.ts` `LIGHT_FILES`, the 21 files that start no process: `action-kind`, `channel-setup`, `cli-channel-setup`, `conversation`, `cron-translator`, `definition`, `dispatch`, `label`, `needs-you`, `posture`, `repo-config`, `request-queue`, `request-record`, `routine-state`, `routine`, `secret-matcher`, `setup-bootstrap`, `setup-steps`, `skills`, `slot-lister`, `switches`, each as `tests/<name>.vitest.ts`, plus `tests/suite-shape.vitest.ts`. The default export becomes `test: { testTimeout: 30_000, environment: 'node', projects: [...] }` with two inline projects that set `extends: true`: `light` with `include: LIGHT_FILES`, `maxWorkers: 8` and `sequence: { groupOrder: 0 }`, and `process` with `include: ['tests/**/*.vitest.ts']`, `exclude: [...configDefaults.exclude, ...LIGHT_FILES]`, `maxWorkers: PROCESS_WORKERS` and `sequence: { groupOrder: 1 }`. (b) Choose `PROCESS_WORKERS`: run `bash $L "$PWD/$RT" npm test` once each at 4, 6 and 8, write the three walls, loads and failure counts under `### Probes`, take the lowest wall with no failure and no timeout, and the higher count when two lie within 5 percent. (c) `suite-shape.vitest.ts`, `describe('PF-02 ...')`: imports the config and asserts both projects hold a numeric `maxWorkers`, `process` has the lower one or an equal one, `groupOrder` is 0 and 1, and every file that `readdirSync('tests')` gives ending `.vitest.ts` is matched by exactly one project. Docs: `runtime/README.md` lines 59 and 72 and `runtime/tests/README.md`. Verify: `cd $RT && npx vitest run --no-coverage tests/suite-shape.vitest.ts -t 'PF-02 '` prints `passed`, and the last `npm test` run reports no fewer than 1573 tests.
- [x] T103 PF-03 per-verb modules (`$RT/lib`, `.skilled/bin/bots.cjs`, new `$RT/tests/import-closure.vitest.ts`). (a) `lib/installer.ts` line 69 and `lib/event-intake.ts` line 25: import `definitionPath` from `./definition.js`. (b) Move `WHATSAPP_LISTEN_PORT` from `channel-whatsapp.ts` to `plist-render.ts` beside `WHATSAPP_LOCAL_URL`, import it in `channel-whatsapp.ts` and re-export it there, and import it in `installer.ts` from `./plist-render.js`. (c) `installer.ts`: drop the value import of `drainQueue`, keep the type imports, and in `scheduledDrain` use `(input.drain ?? (await import('./request-drain.js')).drainQueue)`. (d) New `lib/run-context.ts` with `EXIT_CODES`, `REFUSAL_CAUSES`, `RefusalCause`, `BotContext` and `resolveBotContext` moved verbatim from `runner.ts`, importing only `repo-config`, `identity`, `state-root` and the lifecycle taxonomy, and re-exporting `definitionPath`. `runner.ts` imports and re-exports all of them. (e) `bots.cjs`: split `loadRuntimeOnce` so that `registerLoader()` registers tsx once, add `loadLight(names)` that registers and loads `{ runner: run-context, repoConfig: 'repo-config', installer: 'installer', ...names }`, and `const LIGHT_VERBS = new Map([['status', []], ['activity', []], ['runs', []], ['routines', []], ['inbox', [['needsYou', 'needs-you']]]])`. In `main`, `rt` is `LIGHT_VERBS.has(parsed.verb) ? await loadLight(...) : await loadRuntime()`. Nothing else in `main` changes. (f) `import-closure.vitest.ts`, `describe('PF-03 ...')`: a helper walks static value imports of `lib/*.ts` (it skips `import type`, as `request-queue.vitest.ts` does), and cases assert that the closure of `status.ts`, `installer.ts`, `event-intake.ts`, `run-context.ts`, `run-history.ts` and `needs-you.ts` holds neither `runner.ts`, `request-drain.ts`, `answer.ts` nor `channel-whatsapp.ts`, and a spawn case runs `status --json`, `activity --json`, `runs --json`, `routines --json` and `inbox --json` on a temp world and compares stdout and exit with the same calls made through the full load. Docs: the PF-03 line of `plan.md`'s map and the `lib/README.md` rows. Verify: `cd $RT && npx vitest run --no-coverage tests/import-closure.vitest.ts -t 'PF-03 '` prints `passed`, and `request-queue`, `event-intake`, `installer`, `cli-run`, `cli-json-error`, `setup-bootstrap` and `status` pass.
- [x] T104 PF-11 split the runner tests (`$RT/tests/runner.vitest.ts`, `runner-grants.vitest.ts`, `runner-parking.vitest.ts`, `runner-context.vitest.ts`, `runner-case-support.ts`). Move whole describes with no change inside a test body. `runner.vitest.ts` keeps `manual run, happy path`, `refusals before dispatch`, `stops during dispatch`, `state the run cannot reach` and `lineage folder cleanup` with the `vi.hoisted` and `vi.mock` blocks and `routineBot` and `makeOwnerWritable`. `runner-grants` takes the `IO-31` describe and `grantBot`. `runner-parking` takes `needs-you decisions` and `working place` with their local helpers. `runner-context` takes `memory in a run`, `the skills load`, `WF-01` and `WF-15` with `memoryEntry`. `record`, `leases`, `item`, `answeredAs` and `speak` move verbatim to `runner-case-support.ts` as exports. Every file has its own `afterEach(cleanupTemp)`. When `installer.vitest.ts` sets the wall in the `pf11` reading, move its describes from `IO-04 named checker refusal` to its end to `installer-jobs.vitest.ts`, with the shared helpers of lines 128 to 240 and `linkedWorld` and `vendoredWorld` to `installer-case-support.ts`, in a second commit. Add to `suite-shape.vitest.ts` `describe('PF-11 ...')`: every `tests/runner*.vitest.ts` has fewer than 1000 lines, and `runner.vitest.ts` holds no `IO-31`, `needs-you decisions` or `memory in a run` describe. Docs: `runtime/tests/README.md` row, the feature-catalog and playbook rows that name `runner.vitest.ts`, each pointed at the file that now holds the describe it speaks of. Verify: `cd $RT && npx vitest run --no-coverage tests/runner.vitest.ts tests/runner-grants.vitest.ts tests/runner-parking.vitest.ts tests/runner-context.vitest.ts` reports 77 tests, and `-t 'PF-11 '` on `suite-shape.vitest.ts` passes.
- [x] T105 PF-04 listener modules (`$RT/lib/answer.ts`, `.skilled/bin/bots.cjs`, `$RT/tests/import-closure.vitest.ts`). (a) `answer.ts` line 53: take `writeGenerationStamp` from `./state-root.js` on the import at line 55 and drop the runner import. (b) `bots.cjs` `runIntakeVerb`: `loadLight([])` in place of `loadRuntime()`. (c) `runChannelVerb`: when `parsed.args[0]` is `listen` and the channel is not `terminal`, `loadLight([['queue','request-queue'],['dispatch','dispatch'],['actor','actor']])`, else `loadRuntime()`. In `listenVerb` line 1697, `rt.drain.drainQueue` becomes `(rt.drain ?? await runtimeModule('request-drain')).drainQueue`, and line 1711 stays because only the terminal channel reads `newRunId`. (d) `describe('PF-04 ...')` in `import-closure.vitest.ts`: the closure of `answer.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `channel-signal.ts` and `event-intake.ts` holds no `runner.ts`. Docs: the PF-04 line of the map in `plan.md`. Verify: `-t 'PF-04 '` passes, and `answer`, `cli-channel`, `cli-intake`, `channel-conformance` and `channel-transports` pass.
- [x] T106 PF-12 one timer (`.skilled/crates/bots-tui/src/event.rs`). Remove `POLL_INTERVAL`. Add `fn poll_wait(elapsed: Duration) -> Duration` returning `TICK_INTERVAL.saturating_sub(elapsed)`, use it as the argument of `crossterm::event::poll` with `last_tick.elapsed()`, and keep everything else, so the main loop's 250 ms wake stays the signal and hang-up check. Add unit test `fn pf_12_the_wait_ends_at_the_next_tick` with `poll_wait(0)` equal to one second, `poll_wait(700 ms)` equal to 300 ms and `poll_wait(2 s)` equal to zero. Docs: none unless `terminal-screen.md` names the 100 ms poll. Verify: `$CT --lib pf_12_` prints `1 passed`, and `--test pty_smoke` passes.
- [x] T107 PF-08 empty drain (`.skilled/bin/bots.cjs`, `$RT/lib/installer.ts`, `$RT/tests/installer.vitest.ts`, `$RT/tests/cli-run.vitest.ts`). (a) `main`: for `drain` use `loadLight([['queue','request-queue']])`. (b) `drainVerb`, plain: call `rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv })`. On a refusal print and exit as today. Otherwise, with `const folders = rt.queue.queueFolders(stateRoot, identity)` (which creates the folders, as today), when `rt.queue.listClaimed(folders).length === 0 && rt.queue.listInbox(folders).length === 0` return 0. Otherwise load `request-drain` and go on with the same call and prints, taking `formatDrainLine` from it. The plain drain still reads no back-off stamp. (c) `scheduledDrain`: after the back-off return and when `context.ok`, build the folders, and when both lists are empty remove `drainBackoffFile` with `force: true` and return `{ kind: 'drained', report: { lines: [], claimedAtStart: [], remaining: 0 } }` before it loads the drain, unless `input.drain` was given. (d) `describe('PF-08 ...')` in `installer.vitest.ts` for the scheduled cases: an empty inbox clears the stamp and calls no drain, a held stamp still waits, and in `cli-run.vitest.ts`: a plain drain on an empty inbox prints nothing with exit 0 and leaves the state folders, a plain drain with one queued request still prints `ran`, and a plain drain with a stamp in the future still drains. Docs: the PF-08 line of the map. Verify: `npx vitest run tests/installer.vitest.ts tests/cli-run.vitest.ts -t 'PF-08 '` passes, and `dedupe`, `quarantine`, `queued-run`, `retry` and `request-queue` pass.
- [x] T108 PF-09 one vault read (`$RT/lib/secrets.ts`, `dispatch.ts`, `delivery.ts`, `runner.ts`, `request-drain.ts`, `$RT/tests/secrets.vitest.ts`). (a) `secrets.ts`: export `type VaultReader = (stateRoot: string, identity: string, options?: SecretStoreOptions) => Result<Map<string, string>>` and `createVaultReader(read: VaultReader = knownSecretValues): VaultReader`. The reader takes the bytes of `index.json` first, returns a fresh `Map` of the held values when the state root, the identity and the bytes equal those of the last good read, and otherwise calls `read` and holds the result only when it is ok and the index existed. A missing index is never held. The comment says that the bytes are read before the values, so a value stored between the two reads is read again. (b) `dispatch.ts` `collectAllKnownSecrets` takes a fifth optional argument `vault: VaultReader = knownSecretValues`. (c) `RunBotInput` gains `vault?: VaultReader`, passed at `collectAllKnownSecrets` (line 1425) and in `deliverTerminal` to `DeliverInput.vault`, used at `delivery.ts:349`. (d) `request-drain.ts`: add `'vault'` to the `Pick` of `runOptions`, and one `const vault = input.runOptions?.vault ?? createVaultReader()` per pass that goes into every `run({...})`. No value leaves the check. (e) `describe('PF-09 ...')` in `secrets.vitest.ts`: a drain of ten queued requests with a counting `read` inside `createVaultReader` counts 1. A value stored by a `runBot` stub in the middle of the pass counts 2, and the next run's known map holds it. A failed read is never held. Docs: `feature-catalog/vault/secret-vault.md` and the PF-09 line of the map. Verify: `npx vitest run tests/secrets.vitest.ts -t 'PF-09 '` passes, with `secrets`, `delivery` and `queued-run` passing whole.
- [x] T109 PF-13 back off the wait (`.skilled/crates/bots-tui/src/cli.rs`). Replace `POLL` in `wait_for` by `fn poll_step(round: u32) -> Duration` returning 10 ms at round 0, 25 ms at round 1 and 50 ms after. `wait_for` counts rounds, sleeps `poll_step(round)` and keeps the order `try_wait`, cancel, deadline, sleep. When `POLL` has another use, leave it there. Add unit test `fn pf_13_the_wait_backs_off_from_ten_to_fifty_milliseconds` for rounds 0, 1, 2 and 9. Verify: `$CT --lib pf_13_` prints `1 passed`, and `read_past_timeout_is_killed`, `child_past_timeout_is_killed`, `io_12_` and the `quit` tests pass.
- [x] T110 PF-06 one child per refresh. (a) `bots.cjs`: `statusVerb`, `activityVerb` and `routinesVerb` take a last parameter `io = { stdout: process.stdout, stderr: process.stderr }` and write only to it, and the inline inbox block of `main` becomes `inboxVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv, io)`, byte-equal in what it prints. Add `--with` to `KNOWN_OPTIONS` and to `VERB_SPECS.inbox.options` and a `USAGE` line. Parse refusals are usage exits 2: `--with` without `--json`, with `--all`, with an unknown, empty or repeated name. Names are `status`, `activity` and `routines`. `bots inbox --json --with a,b` runs inbox first and then each name in turn into capturing sinks, prints `{"version":1,"parts":{"inbox":{"code":0,"stdout":"...","stderr":"..."},"status":{...}}}` with two-space indent and exits 0. A part that throws holds the exit 1 and the line `main` prints for it. It is a read, so it stays open inside a bot run like `inbox`. The rows of `LIGHT_VERBS` for it hold `needs-you`. (b) `tests/fixtures/bots`: answer `inbox --json --with ...` by calling itself per part with the scenario kept, so `fail-inbox`, `empty`, `warn` and `slow` behave per part, with one `sleep` for a slow scenario. Log the call once, as any call. (c) `cli.rs`: `pub fn read_refresh(program, surfaces: &[Surface], cancel) -> Vec<(Surface, Result<Read, ReadError>)>` builds `inbox --json --with <names> --repo <repo>` through the same spawn, timeout and kill code as `read_call`, parses the document with the types it already has, and for each part applies the same exit, parse and warning logic `read_call` applies to a whole call. A failed child, a bad document or a missing part gives every surface the same `ReadError`. (d) `data.rs` and `state.rs`: `Effect::FetchRefresh { reads: Vec<(Surface, u64)> }` with its `Job` twin, where the worker sends one `Msg::Fetched` per surface. `app.rs` forwards it with the other fetches. `refresh` keeps the status-only first poll, and when `inbox` and at least one other surface are due it issues one `FetchRefresh` in the order inbox, tab, status. The Chat tab keeps its conversation read as a child of its own beside the one call. A single due surface stays a plain `Fetch`. Every surface keeps its own generation, in-flight mark and error. (e) `state.rs`: a `quiet: bool` field, false at start. `refresh` sets `next_poll_at = now + if quiet { 10_000 } else { 5_000 }` and then `quiet = true`. `Msg::Key`, `Msg::Paste`, a sent answer, verb or chat, a read error and a stored read whose rows differ set it false, and a key also sets `next_poll_at = min(next_poll_at, now + 5_000)`. No file under `src/view/` and not `src/keys.rs` changes. (f) Tests: update the counts in `refresh_issues_at_most_three_fetches`, `in_flight_surface_is_not_fetched_twice` and their neighbours to the new effect, the fixture log asserts of `app.rs`, `answer_flow/support.rs`, `end_to_end.rs` and `cli_client.rs`, add `fn pf_06_one_child_per_refresh` in `tests/end_to_end.rs`, which logs one `inbox --json --with` line for a refresh of the Activity tab and no `status --json` line beside it, `fn pf_06_a_quiet_screen_polls_every_ten_seconds` in `state.rs`, and `describe('PF-06 ...')` in `cli-run.vitest.ts`: each part equals the same verb's own stdout and exit, an unknown name exits 2 and a call inside a bot run answers. (g) `$HC/measure.mjs`: run `ui-inbox-large` once on the copy and see `perfq-` drawn. Docs: `contracts/cli-json.md` row and its rule for the screen verbs, the screen contract it names, `refusals.md` read forms, `status-and-inbox.md`, both `terminal-screen.md` files, `crates/bots-tui/README.md` and `src/README.md`, `USER-GUIDE.md` line 1057, `command-metadata.json` hint and `.skilled/commands/bots/status.md` hint. Verify: `$CT --test end_to_end pf_06_` and `npx vitest run tests/cli-run.vitest.ts -t 'PF-06 '` pass, and the whole crate suite passes.
- [x] T111 PF-07 bounded status read. Read `seedcheck` first (`plan.md` section 3). When the wall median of `cli-status-seed-20000` is at most 2 times that of `cli-status-seed-200`, the row ends: write `ADR-006` with the medians, spreads and loads, set the Verdict to `waived` in both tables, change no product file and add only the test. Otherwise: (a) `status-index.ts` `readIndex(index, options?: { runs?: 'all' | 'latest' })`, where `latest` reads `runs` through `ROW_NUMBER() OVER (PARTITION BY identity_key, bot_id ORDER BY dispatched_at DESC, run_id DESC) = 1`, keeps the final `ORDER BY identity_key, dispatched_at, run_id`, and reads only the deliveries of those runs. (b) `setPragmas`: `synchronous = NORMAL`, and the assertion at `status-index.vitest.ts:70` becomes 1. `rebuildIndex` keeps FULL. (c) `status.ts`: only `statusReport` passes `latest` through `openSnapshot` and `readSnapshot`. `activityReport` and the unregister count keep `all`. Either way add `describe('PF-07 ...')` in `tests/status-index.vitest.ts`: 40 runs of two bots give one row per bot with the newest run id and the same report as a full read. Docs: `feature-catalog/status/status-index.md` when (a) to (c) ran. Verify: `npx vitest run tests/status-index.vitest.ts -t 'PF-07 '` passes, with `status` and `activity` whole.
- [x] T112 PF-15 wait on markers instead of fixed sleeps (files under `.skilled/crates/bots-tui`: `tests/fixtures/bots` and `tests/answer_flow/quit.rs`). The per-binary split at `b4ee6a8b259` is under `### Probes`: `answer_flow` is the slowest binary at 12.69 s and its one test `quit_starts_a_queued_answer_detached` takes 12.56 s because `slow-hold-answer` sleeps 2 s in each read. (a) fixture: in `slow-hold-answer` a read waits only while the file `hold-reads` exists beside the log. It logs `fixture-read-held` once when it starts to wait, checks every 50 ms and gives up after 10 s. In both hold scenarios the answer waits for the file `release-answer` beside the log in the same way, with the same 10 s bound, in place of its 2 s sleep. (b) `quit.rs`: the first reads run unheld, the test writes `hold-reads` before the tick, waits for `fixture-read-held` in place of the 300 ms sleep, presses the key, asserts the quit and writes `release-answer` only after the quit assertions. The hold still outlasts the first read and the answer is still running when the quit returns. (c) pinning test `fn pf_15_fixed_sleeps_do_not_come_back` in `quit.rs`: it reads the fixture and `quit.rs` through `include_str!` and fails when the hold block of the fixture holds a sleep of a whole second or more, or when `quit.rs` holds a `thread::sleep` over 50 ms. (d) the T101 sum pin is not needed, `pty_smoke.rs` keeps its sleeps because it takes 1.48 s of the run. Verify: `$CT --test answer_flow pf_15_` prints `1 passed`, `--test answer_flow` finishes in under 4 s, and `pf_15_` fails when `sleep 2` is put back.
- [x] T014 Refresh citations after W6 (`ARCHITECTURE.md`, `assets/architecture-map.html`, the `contracts/` pages and the catalog rows a row touched). For each `file:line` reference to a file this phase changed, open the line and move the number. Verify: `git diff --stat` holds only doc files, and a script over every `file:line` in `ARCHITECTURE.md` prints no line past the end of its file.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verify

- [x] T013 Take the readings of `plan.md` section 3 in order, each with its own `--name` and its three runs, in a detached worktree of the commit it names, and record every median, spread and load under `### Probes`. Verify: each `--name` of that table has a `.md` beside it in `$C/scratch`.
- [x] T004 Run the after measurement (`$C/scratch/after.md`): for each approved row's harness case and each case its files touch, `node $HC/measure.mjs --case <id> --runs 3 --out $C/scratch --name after`, with the PF-06 score read as the `treeCpuMs` of the `ui-idle` lines of `after.jsonl` (`ADR-002`), further-fall rows scored by `ADR-003`, with every case through the suite lock that `measure.mjs` takes around each run itself as `$C1/plan.md` section 3 says, so no outer `bash $L` wraps it, then `node $HC/measure.mjs --report --out $C/scratch --name after`, and fill After median and Verdict in the Approved rows table by the verdict rule in `plan.md` section 3: `better` only when the after median beats the Re-measure median in the metric's direction by more than the larger max-minus-min spread of the two sets, with both taken at a 1-minute load within 2.0 of each other. When the two loads differ by more than 2.0, re-run the case on 002's recorded head in a detached worktree beside the after run, and record both under `### Verdicts`, the re-run in the row's Re-measure columns and the after run in its After columns. The re-run: from the repository root, `R0=$PWD; T=$(mktemp -d)/base; git worktree add --detach "$T" <002 head> && git -C "$R0" ls-files -o -i --exclude-standard --directory | rg '(^|/)node_modules/$' | while read -r d; do d=${d%/}; [ -d "$T/$(dirname "$d")" ] && ln -s "$R0/$d" "$T/$d"; done; mkdir -p "$T/$C/scratch" && cp -R "$HC" "$T/$C/scratch/"`. For a screen case, `bash $L "$T" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. Then, for attempt n, `(cd "$T" && node $HC/measure.mjs --case <id> --runs 3 --out "$R0/$C/scratch" --name rerun-n)` and `node $HC/measure.mjs --case <id> --runs 3 --out $C/scratch --name after-n` back to back, then `node $HC/measure.mjs --report --out $C/scratch` with `--name rerun-n` and with `--name after-n`. The row's Re-measure columns come from `rerun-n.md` and its After columns from `after-n.md`, and finally `git worktree remove --force "$T"`. If the two loads still differ by more than 2.0 after a second attempt, that row's Verdict reads `waived` in the Approved rows table and under `### Verdicts`, against an ADR in `decision-record.md` that names its id and records both loads. Write one row per approved row under `### Verdicts` in `$C/implementation-summary.md` with the header `| ID | Case | Metric | Re-measure median | After median | Margin | Re-measure load | After load | Verdict |`, each median, margin and load a bare number. Verify: `rg -c '^\| PF-[0-9]{2} \|' $C/spec.md` prints the same number as `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){6} (better|waived) \|$' $C/spec.md`, and `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|' $C/scratch/after.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|([^|]+\|){3} ([3-9]|[1-9][0-9]+) \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $C/scratch/after.md`, and `node -e "const b=String.fromCharCode(124),r=require('fs').readFileSync('$C/implementation-summary.md','utf8').split('\n').filter(l=>l.startsWith(b+' PF-')).map(l=>l.split(b).map(s=>s.trim()));console.log(r.every(c=>c[9]==='waived'||(Math.abs(c[7]-c[8])<=2&&c[4]-c[5]>c[6]&&c[9]==='better')))"` prints `true`.
- [x] T005 Check every row has a named test (`$RT/tests/`, `.skilled/crates/bots-tui/`). Verify: `for r in $(rg -o '^\| PF-[0-9]{2} ' $C/spec.md | rg -o 'PF-[0-9]{2}'); do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" $RT/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || rg -q "^## ADR-[0-9]{3}: $r is reverted\$" $C/decision-record.md || echo "no test for $r"; done` prints nothing.
- [x] T006 Run the runtime and crate gates through the suite lock. Verify: `bash $L "$PWD/$RT" npm test && (cd $RT && npm run typecheck) && bash $L "$PWD" cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] T007 [P] Check the child-write bar. Verify: `bash -c 'W=$(mktemp -d) && mkdir -p $W/home $W/state $W/root && git init -q $W/repo && git -C $W/repo -c user.name=t -c user.email=t@t.invalid commit -q --allow-empty -m seed && rg -c "^bots: child-write-refused" <(for v in "run x" drain "intake listen x" "workflow approve x" setup; do HOME=$W/home XDG_STATE_HOME=$W/state SKILLED_BOTS_STATE_ROOT=$W/root SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v --repo $W/repo </dev/null 2>&1; done)'` prints `5`.
- [x] T008 [P] Check the playbook. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] T009 Run the Z2 review of the phase diff (`$C/evidence/review.md`) on Fable 5.2 medium, or on Opus 5.5 high when Fable is out (Q049), one row per review ending `| fable | medium | pass |`, `| opus | high | pass |` or `| fail |`. Verify: `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $C/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $C/evidence/review.md` prints nothing.
- [x] T010 Fix each review finding in one Vibe brief per file and re-review each fix commit on Opus 5.5 medium (`ADR-004`) (`$C/evidence/review.md`). Verify: T009's two commands print the same as before, with no new `| fail |` row.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Close

- [x] T011 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, or `Waived` per T003, record each row's before and after numbers in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] Every approved row reads `better`, or `waived` against an ADR that names it, and the runtime and crate gates pass
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
- **Parent decision**: Q054 in `../../decision-record.md`, and the approval decision named on 002's `Decision:` line
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A P0 item blocks the close. A P1 item needs a recorded reason to stay open.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000's checks passed
- [x] CHK-002 [P0] T001's `diff` printed nothing
- [x] CHK-003 [P1] T002 added one task per row
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] T005 prints nothing Observed at the close: nothing, exit 0.
- [x] CHK-011 [P0] No new test calls the real `launchctl`, `brew`, keychain or network, read by hand at the review The Fable Z2 read every new test and found none reaching launchctl, brew, a keychain or the network.
- [x] CHK-012 [P1] A row that changes how parts connect updated the architecture map in the same commit Each row's map rows moved in its own commit, and the Z2 and the re-check read the citations.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every acceptance row reads `Met` or `Waived` All nine rows read Met.
- [x] CHK-021 [P0] T004's two count pairs are equal 12 and 12, and 74 and 74.
- [x] CHK-022 [P0] T006 exits 0 npm test 1614 passed, typecheck exit 0, cargo test exit 0.
- [x] CHK-023 [P0] T007 prints `5` It prints 5.
- [x] CHK-024 [P1] T008 prints `PASS` PASS, scenarios=58, violations=0.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding of a review phase. Its own review findings close in T010.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No key or token sits in `$C`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $C` prints nothing The one hit is this line's own pattern text, not a key.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `implementation-summary.md` records each row's before and after numbers The Verdicts table and the Probes rows hold them.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] The phase writes only the files its tasks name and this folder The phase diff holds the row files of tasks.md, their docs and this folder.
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep`, `harness/` and the reading files `plan.md` section 3 names at the close scratch/ holds .gitkeep, harness/ and the readings of plan.md section 3, plus seedcheck-2, the settle readings and the z2 readings that the coordinator's rulings named.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | 9/9 |
| P1 Items | 6 | 6/6 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-12-03
<!-- /ANCHOR:summary -->

---
