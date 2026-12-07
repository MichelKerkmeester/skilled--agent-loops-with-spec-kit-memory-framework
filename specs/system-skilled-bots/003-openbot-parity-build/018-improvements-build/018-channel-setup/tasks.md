---
title: "Tasks: Phase 18: channel-setup"
description: "Sixteen tasks across eight waves: W1 to W5 research and build the setup verb, the record, the assets and the jobs, and W6 to W8 review, fix and close the unit."
trigger_phrases:
  - "channel setup tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 18: channel-setup

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/018-channel-setup
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints a `no test for <row>` line for each row with no named test and nothing when every row has one.
<!-- /ANCHOR:notation -->

---

## AI Execution Protocol

### Pre-Task Checklist
Before starting any task, verify:
1. [ ] spec.md scope unchanged
2. [ ] The task's wave is the current wave in the Waves table
3. [ ] Every task the wave depends on is marked `[x]` with its verify output read
4. [ ] No other live worker writes any file this task names
5. [ ] The child-write bar check (S4) still prints its count

### Execution Rules
| Rule | Description |
|------|-------------|
| TASK-SEQ | Complete waves in table order, and tasks that share a file one after another |
| TASK-SCOPE | Write only the files the task names |
| TASK-VERIFY | Run the task's verify yourself and read its output and exit status |
| TASK-DOC | Mark a task `[x]` only after its verify passed |
| TASK-SYNC | Start the next wave only when every task of this one is verified |

### Status Reporting Format
Each worker reports: the task id, the files changed, each verify command with its full output and
exit status, and any open question.

### Blocked Task Protocol
A failed verify gets one retry on the same task, files and verify, on `cli-pi` at
`llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A second failure marks the task `[B]`
BLOCKED with its output, holds the unit and stops the wave.

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit this child waits for by behaviour, `018.017`, `018.001`, `018.002` and `018.007`, has merged into `system-skilled-bots`, list each parked task with the unit whose merge frees it, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
  - Evidence: Base `77a99e0e7b2` written to `implementation-summary.md`. 018.017, 018.001, 018.002 and 018.007 have merged, and every Measured Behavior check still shows the gap (the child-write loop prints `2`). Orchestrator, 2026-12-01.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] Read 007's job functions and the provider docs, and record one row per channel with its URLs in `$F/decision-record.md`. Verify: `rg -c '^\| (telegram|slack|signal|whatsapp) \|' $F/decision-record.md` prints `4`.
  - Evidence: cli-pi. `rg -c` over `decision-record.md` prints `4`, and strict validation reports `Errors: 0`.
- [x] T002 [W2] [P] `setup-steps.ts`, `state-root.ts` and tests, in `$RT/lib/setup-steps.ts`, `$RT/lib/state-root.ts` and `$RT/tests/setup-steps.vitest.ts`. Verify: REQ-005 `vt setup-steps.vitest.ts CS-02` prints `1`.
  - Evidence: cli-pi, two briefs. `vt setup-steps.vitest.ts CS-02` prints `1` (6 tests). Reverting the live re-check fails 2 tests.
- [x] T003 [W2] [P] `host-tools.ts`, in `$RT/lib/host-tools.ts`. Verify: `rg -c 'signal-cli' $RT/lib/host-tools.ts` prints at least `1` and `rg -c 'cloudflared' $RT/lib/host-tools.ts` prints at least `1`.
  - Evidence: cli-pi. `signal-cli` and `cloudflared` each count `3` in `host-tools.ts`, and `sudo` counts nothing.
- [x] T004 [W2] [P] The six asset files, in `$SK/assets/channels/slack-app-manifest.yaml`, `$SK/assets/channels/telegram.md`, `$SK/assets/channels/slack.md`, `$SK/assets/channels/signal.md`, `$SK/assets/channels/whatsapp.md` and `$SK/assets/channels/README.md`. Verify: REQ-007 `rg -c -e 'socket_mode_enabled: true' -e 'chat:write' -e 'im:history' -e 'message.im' $SK/assets/channels/slack-app-manifest.yaml` prints `4`, and `vt channel-setup.vitest.ts CS-04` prints `1` once T007's tests exist.
  - Evidence: cli-pi, two briefs. The manifest `rg -c` prints `4`, and `vt channel-setup.vitest.ts CS-04` prints `1`.
- [x] T005 [W2] [P] `installer.ts` and `plist-render.ts` service jobs with tests, in `$RT/lib/installer.ts`, `$RT/lib/plist-render.ts`, `$RT/lib/label.ts` and `$RT/tests/installer.vitest.ts`. Verify: REQ-011 `vt installer.vitest.ts CS-08` prints `1`.
  - Evidence: cli-pi, five briefs (`label.ts`, `plist-render.ts`, `installer.ts`, then the CS-08 job tests, then the CS-08 consent and warning tests once T006 had landed). `vt installer.vitest.ts CS-08` prints `1` (10 tests).
- [x] T006 [W3] [P] `channel-setup.ts`, four sequential briefs, one per channel, exporting `setupChannel` for the first-run channel step, in `$RT/lib/channel-setup.ts`. Verify: REQ-004 `vt channel-setup.vitest.ts "CS-02 resume"` prints `1`, REQ-006 `vt channel-setup.vitest.ts CS-03` prints `1`, REQ-008 `vt channel-setup.vitest.ts CS-05` prints `1`, REQ-009 `vt channel-setup.vitest.ts CS-06` prints `1`, REQ-010 `vt channel-setup.vitest.ts CS-07` prints `1`, REQ-013 `vt channel-setup.vitest.ts CS-10` prints `1` and REQ-014 `vt channel-setup.vitest.ts CS-11` prints `1`.
  - Evidence: cli-pi, five sequential briefs (core and telegram, slack, signal, whatsapp, remove). Each verify this task names prints `1`.
- [x] T007 [W3] [P] Fixtures and `channel-setup.vitest.ts`, in `$RT/tests/fixtures/channel-setup/` and `$RT/tests/channel-setup.vitest.ts`. CS-04 reads the Slack methods from `channel-slack.ts` rather than a fixed list, so a method 018.012 adds later is checked against the manifest scopes. Verify: REQ-004, REQ-006, REQ-008 to REQ-010, REQ-013 and REQ-014 each print `1` through the tests T007 writes: `vt channel-setup.vitest.ts "CS-02 resume"`, `vt channel-setup.vitest.ts CS-03`, `vt channel-setup.vitest.ts CS-05`, `vt channel-setup.vitest.ts CS-06`, `vt channel-setup.vitest.ts CS-07`, `vt channel-setup.vitest.ts CS-10` and `vt channel-setup.vitest.ts CS-11`.
  - Evidence: cli-pi, seven sequential briefs. `vt channel-setup.vitest.ts` prints `1` for `CS-02 resume`, CS-03, CS-05, CS-06, CS-07, CS-10 and CS-11. Reverting the remove provenance filter fails 3 CS-10 tests, and printing the verify token twice fails CS-05 and CS-11.
- [x] T008 [W4] [P] `bots.cjs`: the bar, parsing, the verb, `confirmChange`, usage, in `$B`. Verify: REQ-001 `bash -c 'for v in "channel setup telegram" "channel setup telegram --check" "channel setup telegram --remove" "channel setup --bogus" "channel setup"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`, REQ-002 `vt cli-channel-setup.vitest.ts "CS-01 bar"` prints `1`, REQ-003 `vt cli-channel-setup.vitest.ts "CS-01 no tty"` prints `1` and REQ-012 `vt cli-channel-setup.vitest.ts CS-09` prints `1`.
  - Carried from the pre-review (P2-5 and P2-6), to do in this task once the surface set arrives: `bots schedule install daemon:signal` and `tunnel:whatsapp` must pass `toolPath` (from `findOnPath`) and the tunnel spec (the install record's, or a `--tunnel quick|named` flag), or the plan lines for those two jobs must read `bots channel setup <channel>`. The `listen:signal` job must not log the account number: set `announces: true` on the signal row of `LISTEN_TRANSPORTS`, or print `bots: signal ready` with no name.
  - Evidence: cli-pi, five briefs on `bots.cjs` (the bar and parsing, the verb body with `confirmChange`, the bar skipping a known option's value, the Signal ready line) plus one on `installer.ts`. The child-write loop prints `5`. P2-5 is fixed in `installSchedule` rather than the schedule verb: a plain install takes the tool on PATH and keeps a recorded tunnel kind, and three CS-08 cases fail with it reverted. P2-6 marks the Signal row private, so its ready line reads `bots: signal ready`, and the transport test fails with the mark removed.
- [x] T009 [W4] [P] `cli-channel-setup.vitest.ts`, in `$RT/tests/cli-channel-setup.vitest.ts`. Verify: REQ-002, REQ-003 and REQ-012 each print `1` through the tests T009 writes: `vt cli-channel-setup.vitest.ts "CS-01 bar"`, `vt cli-channel-setup.vitest.ts "CS-01 no tty"` and `vt cli-channel-setup.vitest.ts CS-09`.
  - Evidence: cli-pi, two briefs. `vt cli-channel-setup.vitest.ts` prints `1` for `CS-01 bar`, `CS-01 no tty`, `CS-01 consent` and CS-09. Disabling the bar, returning 0 after the plan and lowercasing the answer each fail their case. Every case runs in process with no tty, so none can reach a brew install or a launchd job.
- [x] T010 [W5] [P] Contracts and `lib/README.md`, in `$P/contracts/refusals.md`, `$P/contracts/cli-json.md`, `$P/contracts/records.md` and `$RT/lib/README.md`. Verify: REQ-015 `rg -c 'setup-needs-tty' $P/contracts/refusals.md`, `rg -c -F 'bots channel setup <channel> --check --json' $P/contracts/cli-json.md` and `rg -c 'setup\.json' $P/contracts/records.md` each print at least `1`.
  - Carried from the pre-review: `refusals.md` lists `setup-record-malformed`, `setup-busy`, `tool-path-invalid`, `tunnel-kind-invalid`, `tunnel-name-invalid`, `daemon-channel-invalid` and `tunnel-channel-invalid`, and `records.md` names the agent values `daemon` and `tunnel`, the `tunnel` field and the `executor.kind` values `signal-cli` and `cloudflared`.
  - Evidence: cli-pi, two briefs. The three `rg -c` checks print `1`, `3` and `1`, and `rg -c` finds `setup-steps`, `host-tools` and `channel-setup` in `lib/README.md`. Every new citation was checked against the line it names.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 [W5] Vibe, 1 worker. Surface sync. Search every changed printed line, flag and key in `$SK/feature-catalog`, `$SK/manual-testing-playbook`, `$SK/bots-*/references`, `$RT/lib/README.md`, `$CR/README.md` and `$P/contracts/`. Edit each page that quotes one. Add no scenario file. It starts only after T010 is verified, in the same worker slot. Verify: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
  - Carried from the pre-review: `$RT/tests/fixtures/README.md` names the `channel-setup/` folder.
  - Evidence: cli-pi, five briefs (the skill's pages and the bots commands, the tests and fixtures READMEs, the contracts' citations, the architecture page's citations and verb section, two README corrections). 136 citations into the changed files were remapped by aligning each cited file at the merged surface head with its text now. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- [x] Z5 [W5] Vibe, 1 worker, before Z2. Kept current. If this child changes a connection that `$SK/ARCHITECTURE.md` or `$SK/assets/architecture-map.html` shows, update both in the same commit as the change, moving each such tag from `[planned: channel-setup]` to `[built: channel-setup]`. Verify: `test -f $SK/ARCHITECTURE.md && test -f $SK/assets/architecture-map.html` exits 0, and `rg -c -F '[planned: channel-setup]' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing.
  - Evidence: cli-pi, one brief. Both files exist, and `rg -c -F '[planned: channel-setup]'` over them prints nothing. Mixed sentences keep their first-run half `[planned: first-run-setup]`.
- [x] Z2 [W6 to W8] Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. It also checks that Z5 moved every connection this child built to `[built: channel-setup]`. Verify: `ls $F/evidence/review.md` exits 0.
  - Evidence: the Z2 review ran on Opus 5.5 high under Q049 and returned 13 P2 with no P0 or P1. `evidence/review.md` holds its rows beside the pre-review's. The round two re-review ran on Fable 5.2 medium and returned 3 P2, and the round three re-review passed with 2 P2, each with its rows below round one's. `ls $F/evidence/review.md` exits 0.
- [x] Z3 [W6 to W8] Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
  - Evidence: Vibe `deepseek-flash`, seven briefs, and the orchestrator for the literal doc fixes. Each of the 13 round one, 3 round two and 2 round three findings has its own commit, and each code or test fix fails when reverted. `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 [W6 to W8] Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
  - Evidence: through `suite-lock.sh`, `npm test` exits 0 with 64 files and 1154 tests after the round three fixes and `npm run typecheck` exits 0. `cargo test --locked` exited 0 with 352 passed at the round one close, and no Rust file changed after it. The playbook prints `PASS` with 58 scenarios. Every acceptance row reads `Met`, and `validate.sh $F --strict` prints `RESULT: PASSED`. The 018 map row is set when the unit merges, as for 007 and 008.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 read 007's job functions and the provider docs; record one row per channel with its URLs in `decision-record.md` | T001's verify prints `4` |
| W2 | 4 | T002 `setup-steps.ts`, `state-root.ts` and tests. T003 `host-tools.ts`. T004 the six asset files. T005 `installer.ts` and `plist-render.ts` service jobs with tests | REQ-005, REQ-007, REQ-011 |
| W3 | 2 | T006 `channel-setup.ts`, four sequential briefs, one per channel. T007 fixtures and `channel-setup.vitest.ts` | REQ-004, REQ-006, REQ-008 to REQ-010, REQ-013, REQ-014 |
| W4 | 2 | T008 `bots.cjs`: the bar, parsing, the verb, `confirmChange`, usage. T009 `cli-channel-setup.vitest.ts` | REQ-001 to REQ-003, REQ-012 |
| W5 | 3 | T010 contracts and `lib/README.md`. Z1. Z5. Z1 runs after T010 | REQ-015 |
| W6 to W8 | 1 | Z2, Z3, Z4 | Tail verifies |

Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`. A unit that fails both is held.

No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed The row tests, the child-write loops and the gates were run by hand at the close.

The criteria in goal.md decide done. In helper form they are:

- [x] **S1** `rows_tested CS-01 CS-02 CS-03 CS-04 CS-05 CS-06 CS-07 CS-08 CS-09 CS-10 CS-11` prints nothing, and `(cd $RT && NO_COLOR=1 npx vitest run -t "^(CS-01|CS-02|CS-03|CS-04|CS-05|CS-06|CS-07|CS-08|CS-09|CS-10|CS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1`. Printed nothing and `1`.
- [x] **S2** `cd $RT && npm test && npm run typecheck` exits 0. Through `suite-lock.sh`, after the round three fixes: 64 files and 1154 tests, exit 0, and the type check exits 0.
- [x] **S4** `bash -c 'for v in "run x" drain "channel setup telegram" "channel setup telegram --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`. Printed `4`.
- [x] **S5** `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Printed `PASS` with `scenarios=58` and `violations=0`.
- [x] **S6** `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Printed `36`, and the fail count printed nothing.
- [x] **S7** `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Printed `RESULT: PASSED`, and the `Unmet` count printed nothing.
- [x] **REQ-007** `rg -c -e 'socket_mode_enabled: true' -e 'chat:write' -e 'im:history' -e 'message.im' $SK/assets/channels/slack-app-manifest.yaml` prints `4`. Printed `4`.
- [x] **NFR-S01** `rg -c '0\.0\.0\.0' $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` prints nothing. Printed nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the eleven rows, D1 to D15 and REQ-001 to REQ-015.
- **Plan**: `plan.md` holds the implementation phases, the testing strategy, ADR-001 and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-022, the closure gate.
- **Goal**: `goal.md` holds the durable directive and the seven completion criteria.
- **Phase parent**: `../spec.md` holds the nineteen children, the build waves and the phase handoff criteria.
- **Parent packet**: `../../spec.md` holds the eighteen phases of the OpenBot parity build.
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

Some checks below pass before the build by design. A doc guard reads this folder's own `spec.md`, `plan.md`, `tasks.md` or `acceptance-criteria.md` and checks that the plan docs agree. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

A failed verify gets one retry on the same task, files and verify, then the task is marked `[B]` BLOCKED with its output and the wave stops.

- [x] CHK-001 [P0] Every `[x]` task carries its verify command, full output and exit status in the worker's report Each worker report in `vibe-runs/018-018/` carries its commands and exit status, and every task's evidence line names its verify output.
- [x] CHK-002 [P1] A `[B]` task names its failing output and holds the unit, so no later wave starts No task was blocked.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha Prints `77a99e0e7b24fda54037d6903fb66bfc3f26ac33`.
- [x] CHK-004 [P0] Each Measured Behavior check of `spec.md` still shows the gap: `SKILLED_BOT_RUN_ID=x node $B channel setup telegram 2>&1 | head -1` prints `bots: unknown channel verb: setup`, and `ls $SK/assets/channels` exits non-zero Checked at T000 on the base: the verb printed `bots: unknown channel verb: setup` and `ls` of the assets folder exited 1, as the How It Was Delivered section records.
- [x] CHK-005 [P1] `018.017`, `018.001`, `018.002` and `018.007` have merged into `system-skilled-bots` before W1 starts. `018.012`, `018.013` and `018.014` need not have merged T000 confirmed all four on the base, and 018.008's head merged in as `4706b2be8f8` before the surface tasks.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] `cd $RT && npm run typecheck` exits 0 Exits 0 through `suite-lock.sh`.
- [x] CHK-007 [P0] The record is written through `writeStateFile` at 0600 under a lock beside it: `rg -c 'writeStateFile' $RT/lib/setup-steps.ts` prints at least `1` and `rg -c 'setup.lock' $RT/lib/setup-steps.ts` prints at least `1` (D2) Prints `2` and `1`.
- [x] CHK-008 [P1] Neither setup module binds a wildcard address: `rg -c '0\.0\.0\.0' $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` prints nothing (NFR-S01) Prints nothing.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-009 [P0] `rows_tested CS-01 CS-02 CS-03 CS-04 CS-05 CS-06 CS-07 CS-08 CS-09 CS-10 CS-11` prints nothing Prints nothing.
- [x] CHK-010 [P0] `(cd $RT && NO_COLOR=1 npx vitest run -t "^(CS-01|CS-02|CS-03|CS-04|CS-05|CS-06|CS-07|CS-08|CS-09|CS-10|CS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')` prints `1` Prints `1`.
- [x] CHK-011 [P0] `vt setup-steps.vitest.ts CS-02`, `vt channel-setup.vitest.ts CS-03` and `vt installer.vitest.ts CS-08` each print `1` (REQ-005, REQ-006, REQ-011) Each prints `1`.
- [x] CHK-012 [P0] `vt cli-channel-setup.vitest.ts "CS-01 bar"`, `vt cli-channel-setup.vitest.ts "CS-01 no tty"` and `vt cli-channel-setup.vitest.ts CS-09` each print `1` (REQ-002, REQ-003, REQ-012) Each prints `1`, and `CS-01 consent` prints `1` too.
- [x] CHK-013 [P1] Every row in `acceptance-criteria.md` reads `Met` or `Waived` All 22 rows read `Met`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-014 [P0] Each Z3 fix commit carries a test that fails when the fix is reverted Every round one code or test fix has a revert or mutant proof in `evidence/review.md`.
- [x] CHK-015 [P0] `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing after Z3 Prints nothing.
- [x] CHK-016 [P1] `evidence/review.md` pins each row to its commit, not a moving branch range Every row names its commit sha.
- [x] CHK-017 [P1] Z5 left no connection of this child marked planned in the architecture map: `rg -c -F '[planned: channel-setup]' $SK/ARCHITECTURE.md` prints nothing Prints nothing.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-018 [P0] The child-write bar prints `4`: `bash -c 'for v in "run x" drain "channel setup telegram" "channel setup telegram --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` (S4) Prints `4`.
- [x] CHK-019 [P0] The bar runs before `parseArgs` in `main` and in `runChannelVerb`, and refuses `--check` too: `rg -c 'setupBarRefusal' $B` prints at least `2` (D1) Prints `4`: the definition, the export and the two calls.
- [x] CHK-020 [P0] No secret leaves the vault: `vt channel-setup.vitest.ts CS-11` prints `1`, and the record holds secret names only (D2, REQ-014) Prints `1`, and `setup.json` holds step ids, states and secret names only (`records.md` section 17).
- [x] CHK-021 [P1] The daemon and the tunnel stay on loopback: `rg -c '127.0.0.1:8080' $RT/lib/plist-render.ts` prints at least `1` and `rg -c '127.0.0.1:8787' $RT/lib/plist-render.ts` prints at least `1` (D12, NFR-S01) Each prints `1`.
- [x] CHK-022 [P1] No host tool is installed with sudo: `rg -c 'sudo' $RT/lib/host-tools.ts` prints nothing (D6) Prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-023 [P0] Z1 edited every page that quotes a changed printed line, flag or key, and added no scenario file: the playbook validator prints `PASS` with `scenarios=58` and `violations=0` The validator prints `PASS` with 58 scenarios and 0 violations, and no scenario file was added.
- [x] CHK-024 [P0] The three contracts hold the refusal, the check document and the record: `rg -c 'setup-needs-tty' $P/contracts/refusals.md`, `rg -c -F 'bots channel setup <channel> --check --json' $P/contracts/cli-json.md` and `rg -c 'setup\.json' $P/contracts/records.md` each print at least `1` (REQ-015) Prints `1`, `3` and `1`.
- [x] CHK-025 [P1] `$RT/lib/README.md` names the new modules: `rg -c 'setup-steps' $RT/lib/README.md` prints at least `1` and `rg -c 'host-tools' $RT/lib/README.md` prints at least `1` (Z1) Each prints `4`.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-026 [P1] The three modules, the six assets, `bots.cjs`, the five runtime files, the four tests, the fixtures and the three contracts are the only files this child changes, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no other path The diff from the base also holds 018.008's merged files, and this child's own diff (`git diff --name-only 384f58ee723...HEAD`) widens the list by the pages Z1 and Z3 were asked to sync: the hub, the two modes, the bots commands, the catalog, `ROUTER.md`, the tests and fixtures READMEs, the six contracts and the generator-tied activation manifest. Deviations 10 to 14 and the round one review name each.
- [x] CHK-027 [P1] `$F/scratch/` holds only working notes and is cleaned before completion `$F/scratch/` does not exist.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 16 | 0 of 16 done |
| REQ rows | 15 | 0 of 15 done |
| Acceptance rows | 22 | 0 of 22 done |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:arch-verify -->
## L3+: Architecture Verification

- [x] CHK-028 [P0] ADR-001 is followed by T002 and T006: every run re-checks every step from the top with a live `check()` and applies only the first that fails, so the record never makes a step done (D3) `runSteps` re-checks every step live and the record never makes a step done, pinned by `CS-02 the setup record and resume` (`setup-steps.vitest.ts:88`).
- [x] CHK-029 [P1] D1 to D15 each have the task that builds them: D1 T008, D2 T002, D3 T002, D4 T008, D5 T008, D6 T003, D7 T004, D8 T006, D9 T006, D10 T006, D11 T006, D12 T005, D13 T008, D14 T006, D15 Z1 Each D-row's task is ticked with its evidence above.
- [x] CHK-030 [P1] `--check` reads local state only, so the check path makes no provider call: `vt cli-channel-setup.vitest.ts CS-09` prints `1` (D13, REQ-012) Prints `1`.
<!-- /ANCHOR:arch-verify -->

---

<!-- ANCHOR:perf-verify -->
## L3+: Performance Verification

- [x] CHK-031 [P1] NFR-P01 sets no timing limit, and `--check` costs only local reads: `rg -c 'NFR-P01' $F/spec.md` prints `1` Prints `1`.
- [x] CHK-032 [P1] The link wait polls `readLinks` on the injected clock and ends at the code's five minutes, so no test sleeps: `vt channel-setup.vitest.ts CS-07` prints `1` (D11, REQ-010) Prints `1`.
<!-- /ANCHOR:perf-verify -->

---

<!-- ANCHOR:deploy-ready -->
## L3+: Deployment Readiness

- [x] CHK-033 [P0] The jobs install and uninstall through the existing installer: `vt installer.vitest.ts CS-08` prints `1` (D12, REQ-011) Prints `1`.
- [x] CHK-034 [P1] The rollback reverts this child's commits newest first, so the contracts and the tests come back before the runtime modules they describe Every commit of this child is its own revert unit, and each test commit sits after the code it pins, so reverting newest first takes the contracts and tests back first.
<!-- /ANCHOR:deploy-ready -->

---

<!-- ANCHOR:compliance-verify -->
## L3+: Compliance Verification

- [x] CHK-035 [P1] `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`, so the record's `schemaVersion:1` is a new file and no existing payload changes (018 D6, D2) `PAYLOAD_CONTRACT` is `1` at `contract.ts:15` and the status index keeps `SCHEMA_VERSION = '2'` at `status-index.ts:55`. `setup.json` is a new file.
- [x] CHK-036 [P1] No dependency changes: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists no `package.json` and no `Cargo.toml` Lists no `package.json` and no `Cargo.toml`.
<!-- /ANCHOR:compliance-verify -->

---

<!-- ANCHOR:docs-verify -->
## L3+: Documentation Verification

- [x] CHK-037 [P1] `spec.md`, `plan.md` and `tasks.md` agree on the eleven rows and REQ-001 to REQ-015 The three agree on CS-01 to CS-11 and REQ-001 to REQ-015, and the Q049 criterion now reads the same in all three.
- [x] CHK-038 [P1] `acceptance-criteria.md` holds AC-001 to AC-022 and each verification cell matches its REQ row AC-001 to AC-022 are present, and each cell's command is the REQ row's verify.
<!-- /ANCHOR:docs-verify -->

---

<!-- ANCHOR:sign-off -->
## L3+: Sign-Off

| Approver | Role | Status | Date |
|----------|------|--------|------|
| Fable 5.2 medium | Phase review, one pass (D5) | [ ] Approved | |
| Orchestrator | Runs the gates and merges the unit (Z4) | [ ] Approved | |
<!-- /ANCHOR:sign-off -->
