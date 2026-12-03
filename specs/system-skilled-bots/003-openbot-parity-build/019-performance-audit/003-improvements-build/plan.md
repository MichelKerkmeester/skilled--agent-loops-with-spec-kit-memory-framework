---
title: "Implementation Plan: Phase 19.3: improvements-build"
description: "Builds each PF row the operator approved, one Vibe worker per file and one test per row, then re-runs each row's harness case and shows it better than 002's re-measure past the noise margin, with 001's baseline kept beside it, before one review and the merge."
trigger_phrases:
  - "performance improvements plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 19.3: improvements-build

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript on Node for the runtime, Rust for the `bots-ui` crate, 001's Node harness |
| **Framework** | Vitest and cargo test, the unit brief's Vibe workers |
| **Storage** | The product files each row names, `scratch/` for the after run, `evidence/` for the review |
| **Testing** | One test per row, the after run, `npm test`, `npm run typecheck` and `cargo test --frozen` through the suite lock, `validate.sh --strict` |

### Overview
This phase builds only the rows 002 ranks and the operator approves. Each row ships with a test named after it, and each one is measured before and after with the same harness case, so a merge rests on a number rather than on belief. The proof is `scratch/after.md`, a Verdict of `better` on every approved row and one review pass over the phase diff.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] 002 closed with `Final verdict: PASS` and an `Approved rows:` line, checked by `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/peer-review.md` printing `1` and `rg -c '^Approved rows: ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` printing `1`
- [x] 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up merged into `system-skilled-bots`
- [x] The unit's worktree holds that head, so no file is shared with a unit in flight

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`, or `Waived` against `ADR-001` when the operator approved no row
- [ ] Every Verdict in the Approved rows table reads `better`, or `waived` against an ADR that names its id
- [ ] `npm test`, `npm run typecheck` and `cargo test --frozen` pass, each full suite through the suite lock
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build --strict` prints `RESULT: PASSED`
- [ ] One review pass is recorded in `evidence/review.md` as `fable | medium | pass`, or `opus | high | pass` when Fable is out (Q049), with no open fail
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Approve, build one row at a time per file, measure after, review

### Key Components
- **The unit orchestrator**: reads 002's `Approved rows:` line, fills the Approved rows table and the build tasks, writes one brief per file, keeps at most 4 workers live, runs the after measurement and the gates, then fills After median and Verdict
- **The Vibe `deepseek-flash` workers**: run through `vibe-worker.sh`, at most 4 at once, one change per brief and no two live workers on one file. The fallback is cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin
- **001's harness**: `measure.mjs` and its case table, copied to `scratch/harness/` as `HC` with four new cases and the shim answer of PF-06. The copy produces every reading of this phase on the same case ids (`ADR-001`, `ADR-002`)
- **The reviewer**: one Fable 5.2 medium pass over the phase diff, or Opus 5.5 high when Fable is out (Q049), which writes only `evidence/review.md`

### Data Flow
T001 reads 002's `Approved rows:` line and fills the Approved rows table in `spec.md`, with the baseline median from `001-measure-and-audit/scratch/baseline.md` and the re-measure median from `002-synthesis/scratch/remeasure.md`. T002 adds one build task per row to `tasks.md` from the row's plan seed. Z1 then builds each row, one brief per file, at most 4 workers at once, and each brief carries the file, the edit, the test named after the row and its verify command. When the build is green, the orchestrator runs each row's harness case and every case its files touch three times into `scratch/after.jsonl`, and the report writes `scratch/after.md`. Z2 reviews the phase diff once, Z3 fixes each finding with a re-review per fix commit and Z4 fills After median and Verdict, ticks the tasks, marks the acceptance rows and closes the packet.

### Build waves

| Wave | What | Executor |
|------|------|----------|
| Z1 | Build the approved rows, one brief per file, at most 4 workers. The wave order is the next table | Vibe |
| Z2 | One review of the phase diff | Fable 5.2 medium, or Opus 5.5 high when Fable is out (Q049) |
| Z3 | Fix each review finding | Vibe, with an Opus 5.5 medium re-review per fix commit (`ADR-004`) |
| Z4 | The after run, the gates, the ticks, the Met rows and the close | Vibe workers for every doc write and the orchestrator for the commands |

#### Z1 row waves

Files are disjoint inside a wave. One crate row is live at a time, because a half-written crate stops another worker's build. Each row is one commit, in the order the commit column gives, so the two commits a further-fall bar compares sit next to each other. `ARCHITECTURE.md`, `architecture-map.html` and other shared pages are edited by one worker after the wave's code is green and go into the row's own commit.

| Wave | Rows | Files that hold the wave apart | Commit order |
|------|------|--------------------------------|--------------|
| W0 | T012 harness copy | `scratch/harness/` | 1 |
| W1 | PF-01, PF-02 | Crate sources against `vitest.config.ts` and one new test | PF-01, PF-02 |
| W2 | PF-11, PF-03, PF-12 | `runner*.vitest.ts` and its helper, then the runtime lib and `bots.cjs`, then `event.rs` | PF-11 first, next to PF-02, then PF-03, then PF-12 |
| W3 | PF-04, PF-09, PF-13 | `answer.ts` and `bots.cjs`, then `secrets.ts`, `dispatch.ts`, `runner.ts`, `delivery.ts`, `request-drain.ts`, then `cli.rs` | PF-04, PF-09, PF-13 |
| W4 | PF-08 | `bots.cjs`, `installer.ts` | PF-08 |
| W5 | PF-06, PF-07 | `bots.cjs` and the crate, then `status-index.ts` and `status.ts` | PF-06, PF-07 |
| W6 | PF-15 | `tests/fixtures/bots` and `tests/answer_flow/quit.rs` | PF-15 |
| W7 | T014 citations | Docs only | One commit |

#### Which readings are taken when

Every reading is taken in the quiet window, one case at a time, with the harness copy `HC`, in a detached worktree of the commit it names. A reading of a row commit needs its release build first when it is a screen case. `after` is the head. Times come from 002's own three-run readings: a soak or `ui-idle` is 15.4 min, `npm-suite` 15.8 min, `cargo-suite` 1.7 min, `chain-file` 1 min, a `cli-` or queue case under 0.5 min.

| `--name` | Commit | Cases | Bar it serves | Minutes |
|----------|--------|-------|---------------|---------|
| `seedcheck` | `4cde0025d48` | `cli-status-seed-200`, `cli-status-seed-20000`, then `cli-status-seed-2000` | PF-07 stop rule | 20 |
| `pf02` | PF-02's commit | `npm-suite`, `chain-file` | PF-02, and the bar of PF-11 | 17 |
| `pf11` | PF-11's commit | `npm-suite` | PF-11 | 16 |
| `pf03` | PF-03's commit | `cli-status-json`, `cli-drain-empty`, the four runtime soaks | PF-03, and the bars of PF-04 and PF-08 | 63 |
| `pf12` | PF-12's commit | `ui-idle`, `ui-redraw`, `ui-dead-tty` | PF-12, and the bar of PF-13 | 18 |
| `pf13` | PF-13's commit | `ui-idle` | PF-13 | 16 |
| `pf08` | PF-08's commit | `cli-drain-empty` | PF-08 | 1 |
| `after` | Head | The full case set plus the four new cases | Every other row | 125 |
| `rerun-n` and `after-n` | `4cde0025d48` and head, back to back | `queue-drain-10-vault` always, a `cli-status-seed-20000` pair only when PF-07 goes on, and any case whose loads differ by more than 2.0 | PF-07, PF-09 and D3 | 2 to 110 |

`seedcheck` decides whether PF-07 is built, so it runs once in W0 at whatever load the lock finds and again in the quiet window when its first ratio lies between 1.5 and 2.5. Every other reading waits for the quiet window.

The sum without a load re-run is about 278 minutes, 4 h 40 min, plus 15 min for worktree set-up and release builds, so about 5 hours. A load re-run of the whole set adds up to 106 min.

#### Verdict of a further-fall row

`ADR-003` holds the rule. The Re-measure columns under `### Verdicts` hold the leading row's reading for PF-04, PF-08, PF-11 and PF-13 and the Case cell names it. The row must also beat 002's re-measure by the larger spread. Each row also meets every other bar of its First check in the ranked table of `../002-synthesis/research/research.md` before its Verdict reads `better`: PF-03 cpu and stdout, PF-08 wall as well as cpu, PF-12 `ui-redraw` and `ui-dead-tty`, PF-11 no file above 0.9 of the wall.

#### Architecture map and contract pages

| Row | `ARCHITECTURE.md` | `assets/architecture-map.html` |
|-----|-------------------|--------------------------------|
| PF-03 | Module table rows of `runner.ts`, `installer.ts`, `event-intake.ts`, `channel-whatsapp.ts`, `plist-render.ts`, a new row for `run-context.ts`, the exit-code and refusal citations at lines 102 and 444 | The runner and module list lines, only when the new module is named there |
| PF-04 | Rows of `answer.ts`, `runner.ts` and the listener lines of section 8 | None |
| PF-06 | The read forms beside the verb table at lines 78 to 116 and the read class at 779 | The screen box and its call line, since the screen now starts one child per refresh |
| PF-08 | The drain path at 436 and the back-off at 577 | None |
| PF-09 | The vault row of `secrets.ts` and the leak check line at 619 | None |
| Others | None. No connection between parts changes | None |

Any row that adds or moves lines in `bots.cjs`, `runner.ts`, `installer.ts` or `secrets.ts` shifts the line citations of `ARCHITECTURE.md`, which holds 65 to `bots.cjs` alone. T014 refreshes them once, after W6.

### Worker brief rules

Every brief carries these rules, and the orchestrator refuses a brief that breaks one.

- One change per brief, and the brief names the file, the edit, the test named after the row and its verify command.
- The worker reads the file before it edits.
- No em dash in any file the worker writes.
- No spec path, packet number or task id in a code comment.
- No dispatch of another CLI or agent.
- No commit.
- Every full suite runs through the suite lock.
- No real `launchctl`, `brew`, network or keychain call in a test.

### The after measurement

Every case an approved row names, and every case its files touch, runs three times from the repository root, with the harness copy `HC` that T012 makes.

```bash
node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/scratch/harness/measure.mjs --case <id> --runs 3 --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/scratch --name after
node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/scratch/harness/measure.mjs --report --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/scratch --name after
```

The first command appends one JSON line per run and metric to `scratch/after.jsonl`. The second writes `scratch/after.md` in the harness table format. T004 then fills After median and Verdict from `scratch/after.md`.

Verdict is `better` when the after median beats 002's re-measure median in the metric's direction, where lower is better for time, RSS, CPU and wake-ups, by more than the larger max-minus-min spread of the two sets, with both taken at a 1-minute load within 2.0 of each other. Otherwise it reads `not better`, except the `waived` row below. When the two loads differ by more than 2.0, T004 re-runs the case on 002's recorded head in a detached worktree beside the after run, and records both under `### Verdicts`, the re-run in the row's Re-measure columns and the after run in its After columns. The re-run, with the variables `tasks.md` exports: from the repository root, `R0=$PWD; T=$(mktemp -d)/base; git worktree add --detach "$T" <002 head> && git -C "$R0" ls-files -o -i --exclude-standard --directory | rg '(^|/)node_modules/$' | while read -r d; do d=${d%/}; [ -d "$T/$(dirname "$d")" ] && ln -s "$R0/$d" "$T/$d"; done; mkdir -p "$T/$C/scratch" && cp -R "$HC" "$T/$C/scratch/"`. For a screen case, `bash $L "$T" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. Then, for attempt n, `(cd "$T" && node $HC/measure.mjs --case <id> --runs 3 --out "$R0/$C/scratch" --name rerun-n)` and `node $HC/measure.mjs --case <id> --runs 3 --out $C/scratch --name after-n` back to back, then `node $HC/measure.mjs --report --out $C/scratch` with `--name rerun-n` and with `--name after-n`. The row's Re-measure columns come from `rerun-n.md` and its After columns from `after-n.md`, and finally `git worktree remove --force "$T"`. If the two loads still differ by more than 2.0 after a second attempt, that row's Verdict reads `waived` in the Approved rows table and under `### Verdicts`, against an ADR in `decision-record.md` that names its id and records both loads. The Baseline median column stays in the table as the record of where 001 started. T004 writes each row's medians, margin and loads under `### Verdicts` in `implementation-summary.md`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

T002 filled this from the code at `b4ee6a8b259`. A line number is the head's own and moves once a wave lands, so a brief cites the symbol beside it.

| Row | Files it changes | Who else depends on them | Contract pages and docs | How a break shows |
|-----|------------------|--------------------------|-------------------------|-------------------|
| PF-01 | `.skilled/crates/bots-tui/src/terminal.rs`, `src/app.rs`, `src/event.rs`, `tests/pty_smoke.rs` | `app::run` is called by `lib.rs` and two unit tests that hold `TEST_LOCK`. The three hangup tests share `start_held_screen` | `crates/bots-tui/README.md` exit table, `tests/README.md`, `feature-catalog/terminal-screen/terminal-screen.md` | A screen that quits with 129 while its terminal is open, seen by `hangup_a_sigterm_with_the_terminal_open_still_ends_the_screen` and `run_returns_the_quit_code` |
| PF-02 | `runtime/vitest.config.ts`, new `runtime/tests/suite-shape.vitest.ts` | CI's `npm test`, `chain-file`'s `npx vitest run tests/chain.vitest.ts`, every `-t` command | `runtime/README.md` lines 59 and 72, `runtime/tests/README.md` | A test file in no project or in two, seen by the row's test and by `numTotalTests` in `vitest.json` |
| PF-03 | `runtime/lib/installer.ts`, `event-intake.ts`, `channel-whatsapp.ts`, `plist-render.ts`, `runner.ts`, new `run-context.ts`, `.skilled/bin/bots.cjs`, new `runtime/tests/import-closure.vitest.ts` | 29 test files import from `runner.ts`. `request-queue.vitest.ts` walks static edges for cycles. `event-intake.vitest.ts` pins the reserved ports | `ARCHITECTURE.md` module table, `runtime/lib/README.md`, `contracts/runtime-architecture.md` | A light verb that reads a missing binding ends with `bots: Cannot read properties of undefined` and exit 1, seen by `cli-run`, `cli-json-error`, `status` and `run-history` |
| PF-04 | `runtime/lib/answer.ts`, `.skilled/bin/bots.cjs`, `runtime/tests/import-closure.vitest.ts` | `channel-conformance`, `cli-channel`, `cli-intake` and the soak programs, which call `runChannelVerb` | `ARCHITECTURE.md` rows of `answer.ts`, `runner.ts`, `installer.ts` | A listener that stops at its first inbound turn, seen by `cli-channel.vitest.ts` and `channel-transports.vitest.ts` |
| PF-06 | `.skilled/bin/bots.cjs`, `crates/bots-tui/src/state.rs`, `src/data.rs`, `src/cli.rs`, `src/app.rs`, `tests/fixtures/bots`, `scratch/harness/measure.mjs` | Every test that counts effects or reads the fixture log: `state.rs`, `app.rs`, `data.rs`, `tests/answer_flow/`, `tests/end_to_end.rs`, `tests/cli_client.rs` | `contracts/cli-json.md`, the screen contract it points to, `refusals.md`, `status-and-inbox.md`, `terminal-screen.md` in two places, `crates/bots-tui/README.md`, `src/README.md`, `USER-GUIDE.md` | A pane that keeps `loading`, seen by `end_to_end` and `answer_flow`. A verb whose own JSON changed, seen by `status.vitest.ts`, `activity.vitest.ts` and `cli-run.vitest.ts` goldens |
| PF-07 | Only when its sweep does not end it: `runtime/lib/status-index.ts`, `status.ts`. `tests/status-index.vitest.ts` either way | `activityReport` reads every run row, `status --unregister` counts rows | `feature-catalog/status/status-index.md`, `status-and-inbox.md` | A bot whose last run is not its newest, seen by `status.vitest.ts` and `activity.vitest.ts` |
| PF-08 | `.skilled/bin/bots.cjs`, `runtime/lib/installer.ts`, `runtime/tests/installer.vitest.ts`, `cli-run.vitest.ts` | The drain job, `chat`, the scheduled back-off tests in `installer.vitest.ts` | `ARCHITECTURE.md` drain path and back-off lines | A skipped request or a stamp that stays, seen by the row's four cases and by `dedupe`, `quarantine`, `queued-run` |
| PF-09 | `runtime/lib/secrets.ts`, `dispatch.ts`, `runner.ts`, `delivery.ts`, `request-drain.ts`, `runtime/tests/secrets.vitest.ts` | `channel` and `answer` callers of `collectAllKnownSecrets` keep their three or four arguments | `feature-catalog/vault/secret-vault.md`, `runtime/lib/README.md` | A stored value that reaches a chat, seen by `secrets.vitest.ts` cases on body, answer, delivery and unreadable vault |
| PF-11 | `runtime/tests/runner.vitest.ts`, new `runner-grants`, `runner-parking` and `runner-context` files, new `runner-case-support.ts` | 13 doc rows name `runner.vitest.ts`. Closed phase packets hold `-t` commands for moved describes and stay as they are | `runtime/tests/README.md`, feature catalog and playbook rows that name the file | A dropped test, seen by `numTotalTests` before and after being equal plus the row's own |
| PF-12 | `crates/bots-tui/src/event.rs` | The signal path, resize and the tick | `terminal-screen.md` thread table | A late tick or a late resize, seen by `ui-redraw` and by `pty_smoke` |
| PF-13 | `crates/bots-tui/src/cli.rs` | `read_past_timeout_is_killed`, quit tests, `io_12` tests | `crates/bots-tui/README.md` only when it names the 10 ms wait | A kill past its bound, seen by those tests |
| PF-15 | `crates/bots-tui/tests/fixtures/bots`, `crates/bots-tui/tests/answer_flow/quit.rs` | The two hold tests of `answer_flow` | None | A hold that no longer outlasts the read, seen by `pf_15` and the quit tests |

### Seeds corrected on this head

| Row | Seed said | What the code shows | Change that keeps the intent |
|-----|-----------|--------------------|------------------------------|
| PF-01 | Guard against a zero-byte read | The spin is inside crossterm's own poll and read, so a guard before them cannot stop one already begun. A C probe on this macOS read `POLLHUP` from a closed pty only when `events` names `POLLHUP`. `events` of 0 read nothing | `poll` fd 0 with `events: POLLHUP` in the main loop's 250 ms wake and before each crossterm poll |
| PF-02 | A second project with a lower cap | Vitest 4.1.12 refuses two worker counts in one `sequence.groupOrder` and runs the groups one after another (`cli-api.B0Pz1_R7.js:3893` and `:3762`). 50 of 71 files start a process | The 21 files that start none run first in group 0, the rest in group 1 with the cap |
| PF-03 | `cli-status-json` falls to 44 modules by four cuts | Confirmed: 127 to 44 by an import graph. `EXIT_CODES`, `REFUSAL_CAUSES` and `resolveBotContext` live in `runner.ts`, so a light verb needs them elsewhere | A new `run-context.ts` that `runner.ts` re-exports |
| PF-04 | A lazy answer path takes 116 to 30 | 80 of the 86 come from one line, `answer.ts:53`, which reads `writeGenerationStamp` from `runner.ts` although `state-root.ts` exports it. A lazy load gains six more and touches the synchronous tap path | Move that one import and leave the tap path as it is |
| PF-06 | One call returns the three reads | No verb returns several reads. The chat tab reads a conversation that no additive read form covers | `inbox --json --with` for status, activity and routines. The chat tab keeps its own child beside the one call |
| PF-07 | Read every row, full sync | Confirmed. `activity` reads every row too, so the bound may only be on status | A `latest` read for status alone |
| PF-08 | Read the back-off stamp for the plain drain | The plain drain never reads the stamp and must not start. An empty pass still creates the state folders, and the scheduled one deletes the stamp | Check inbox and claimed after `queueFolders`, and keep both effects |
| PF-09 | Delivery reads the vault again | True of the code. The harness bot has no delivery target, so one read per run is what `queue-drain-10-vault` measures | The case is named for what it measures and the delivery read is covered by the test |
| PF-11 | Three or four files by describe | Measured alone, 129.8 s: `IO-31` is 57.8 s and one of its tests 42.5 s | Split by measured cost, `IO-31` in its own file |
| PF-12 | Lines `event.rs:24` and `app.rs:308` | Confirmed. The constant is `POLL_INTERVAL` | None |
| PF-13 | Lines `cli.rs:31` and `:278` | Confirmed | None |
| PF-15 | Fixed sleeps of 2.6 s in `pty_smoke.rs` | Confirmed, but `pty_smoke` is not the slowest binary: it takes 1.48 s of the run. `answer_flow` takes 12.69 s, and one test of it, `quit_starts_a_queued_answer_detached`, takes 12.56 s alone because the fixture's `slow-hold-answer` sleeps 2 s in each read | The hold waits on a marker, per the ruling, and the row is built |
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup checks the gates and fills the Approved rows table and the build tasks. Build runs Z1. Verify runs the after measurement, the gates, Z2 and Z3. Close runs Z4.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | One test per row, named after it | Vitest in the runtime, cargo test in the crate |
| Integration | The after run of each row's harness case, better than 002's re-measure past the noise margin, with 001's baseline kept beside it | `measure.mjs` with `--runs 3` |
| Suite | `npm test`, `npm run typecheck` and `cargo test --frozen`, each full suite through the suite lock | The suite lock |
| Manual | The reviewer reads the diff | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 002 closed with approved rows | Internal | Green | No row to build, so the phase does not start |
| Every 018 code unit merged | Internal | Green | A shared file with a unit in flight, so the first write waits |
| 001's harness | Internal | Green | No case to run, so no after median and no Verdict |
| The suite lock | Internal | Green | No full suite runs, so the gates cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row that does not read `better`, a failed gate or a failed review.
- **Procedure**: revert that row's commit with `git revert`, record it in `implementation-summary.md` and either rework it in a new brief or close its row `Waived` against an ADR the operator approves.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Build ──► Verify ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | 002 closed with its approved rows and every 018 code unit merged | Build |
| Build | Setup | Verify |
| Verify | Build | Close |
| Close | Verify | The merge into `system-skilled-bots` |
<!-- /ANCHOR:phase-deps -->

---
