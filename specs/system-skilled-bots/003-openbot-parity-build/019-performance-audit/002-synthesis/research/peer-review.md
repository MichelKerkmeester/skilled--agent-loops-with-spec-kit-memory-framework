# Peer review: ranked RAM and CPU rows on re-measured numbers

Reviewed with no prior context on head `0628426b663`. The product tree under `.skilled` is identical on `4cde0025d48` and this head (`git diff --quiet` exit 0), so every code citation was read on the measured code.

## What was checked

**Read.** `research/research.md` of this folder, 001's `research/research.md` (recommendations, eliminated alternatives and divergence map), 001's `scratch/baseline.md` and `baseline.jsonl`, this folder's `scratch/remeasure.md` and `remeasure.jsonl`, `plan.md` section 3, the build goal's D1 to D6, the 019 goal's D1 to D6 and 003's D3.

**Row trace.** All eighteen 001 ids are present once: thirteen in the table and five under Ruled-out directions. Each keeps its 001 opportunity and area. No row was dropped without a reason.

**Numbers.** Every median in the table, the drift table and the ruled-out entries was compared with `remeasure.md` and `baseline.md`. Every quoted spread and range was recomputed from the two jsonl files. All match. The derived figures were recomputed and hold: 214 ms, 360 ms and 87.7 MB above `cli-help`, 393.1 MB across the four soaks, 7.0 times for `chain.vitest.ts`, 11.7 tests in flight, 1.94 and 2.38 busy cores, the 0.993 to 0.996 share of `runner.vitest.ts` in all six suite runs, the 28 percent ceiling of PF-11, the 15 and 23 percent of PF-06, the 0.8 percent of PF-08 and every percentage in the drift table. The test counts 1291 and 1573, the `IO-05` failure and the 300 s soak window were confirmed in the jsonl lines.

**Import graph.** The static counts behind PF-03, PF-04 and PF-05 were recounted with a separate read-only script that follows `import` and `export ... from` and skips type-only statements. It returned the same figures: 123 modules for the sixteen, 127 for `status.ts`, 114 for `request-drain.ts`, 111 falling to 22 for `event-intake.ts`, 116 for `channel-telegram.ts`, 44 modules and 988 KB after the four cuts against 2377 KB before and 76 modules outside the bots lib.

**Ranking.** The order is High S, High S, four High M, one Medium M, three Low S and three Low M, so it follows Value first and Cost second. Six rows changed Value or Cost against 001: PF-03, PF-04, PF-07, PF-08, PF-09 and PF-11. Each change was checked for an argument from a number or the code.

**Plan seeds.** Each of the thirteen seeds was checked for a scope, a files list, a harness case and a first check that can fail. Every first check on an existing case sits further from the re-measure median than that case's spread. The harness was read to test the seeds that add a case: `measure.mjs` takes `--cases`, and its setups, checks and kinds are closed tables inside the script.

**Citations.** 41 citations were resolved in the code, which covers every citation behind a High row and every citation behind a ruled-out row.

- PF-01: `event.rs:105`, `app.rs:308`, `Cargo.toml:20` and the crossterm 0.29.0 `mio.rs` read loop in the local cargo registry. The loop has no exit on a zero-byte read, as claimed. The five named files are unchanged since `1c74b82d78d`.
- PF-02: `vitest.config.ts:11`. No pool or worker limit is set.
- PF-03: `bots.cjs:681`, `installer.ts:56`, `installer.ts:67`, `installer.ts:69`, `event-intake.ts:25`. `definitionPath` is exported from `definition.ts:437` and `7076b1ec082` left both import sites in place.
- PF-05: `bots.cjs:678`, `loop-lock.ts:63`.
- PF-11: `runner.vitest.ts` holds 1615 lines.
- PF-06: `state.rs:961`, `state.rs:995`.
- PF-04: `bots.cjs:2131`, `bots.cjs:2324`.
- Lower rows: `event.rs:24`, `cli.rs:31`, `cli.rs:278`, `pty_smoke.rs:661`, `pty_smoke.rs:1249` (five fixed sleeps that sum to 2.6 s), `bots.cjs:3196`, `request-drain.ts:346`, `request-queue.ts:44`, `installer.ts:1064`, `status-index.ts:246`, `status-index.ts:414`, `runner.ts:1425`, `delivery.ts:349`.
- Ruled-out rows: `plist-render.ts:255`, `plist-render.ts:265`, `panes.rs:859`, `bots.cjs:658`, `state-root.ts:856`, `state-root.ts:860`, `isolation.ts:179`, `channel-telegram.ts:58`.
- What moved: `bots.cjs:3184`, `state.rs:1761`, `event-poll-clickup.ts:485`. The seven commits named in the drift section exist.

**Ruled-out reasons.** PF-10 holds: both tools talk to a provider and the 019 goal's D1 bars a network call in a measurement. PF-14 holds: 86 ms first frame at 5000 items against 94 ms ready with no large inbox and 30 ms of CPU for the hold on both heads. PF-16 holds: the key acts only under launchd, which D1 keeps out. PF-17 holds: 244 ms is already under the row's 250 ms check, the status path has one git spawn and no other git spawn sits in `status.ts`. PF-18 holds: the harness holds each Telegram poll for the timeout asked (`measure.mjs:1837`), the Slack transport is one WebSocket with no long poll and it reads 1.30 per s beside Telegram's 1.38.

**Frozen decisions.** No row touches the build goal's D1 to D6. PF-05's emitted folder does not change the owner-only state root of D4. PF-09 keeps every vault value in the check. No row lets a bot start, queue, schedule or answer another bot.

**Not checked.** No case was run, so no number was reproduced. The 18 logical cores, the 15-module figure in the drift section and the two inferences on why child runs got faster and why `ui-idle` CPU rose were not verified. 001's web sources were not opened.

## Findings

| ID | Severity | Location | Finding | Fix |
|----|----------|----------|---------|-----|
| PR-01 | P1 | Recommendations, Plan seed of PF-06, PF-07, PF-08, PF-09 and PF-13. Summary bullet 6. Cross-surface themes, last bullet | Five seeds say their new case is added "through the harness's `--cases` option". A case table alone cannot do that. `measure.mjs` resolves each case's setup, check and kind from closed tables in the script (`SETUPS`, `CHECKS`, `KINDS`, lines 1785 to 1811) and stops with `unknown setup` on anything else (line 1823). The 200-run seed is fixed in `setupWorldSeed200` (line 980). A 2000 or 20000 run seed, a seeded file vault, a count of the screen's children on the real CLI in place of the shim, a held 10 s read and a scheduled drain start each need new harness code. No seed names that file, and 002's plan keeps 001's folder read only. As written, 003 cannot build the proof of these five rows from the seed | In each of the five seeds, say that the case needs a new setup in the harness, and for PF-06 and PF-13 a new metric as well. Name the harness file in Files and say where the changed harness lives, for example a copy under 003's `scratch/` as the 019 goal's D3 allows. Correct Summary bullet 6 and the last theme the same way |
| PR-02 | P1 | Recommendations, PF-04 | PF-04 fell from High to Medium against 001 and no sentence argues it. The row's own evidence says the numbers did not move: 393.1 MB against 392 MB, with drift of at most 0.4 MB. It is also the only moved row whose cost is measured directly by existing cases, while PF-06 keeps High on an inferred cost with no case. The brief asks for a re-rank on the re-measured numbers, so a Value that changes on unchanged numbers needs its reason | State the reason for Medium in the PF-04 Evidence cell from a number or the code, for example that the listeners idle at cpu-pct 0 so the cost is memory alone, or that a Telegram listener still reaches 116 modules through `answer.ts` so the first gain is the intake's alone. If no such reason holds, restore High and re-place the row |
| PR-03 | P2 | Recommendations, PF-09. Whole table | PF-09 moved from Medium S to Low M. The reasons are there only by implication: no case holds the cost, and the re-read on a changed vault index widens the scope. The synthesis has no single list of what changed against 001, so the operator has to compare two tables to see the six moved rows | Add a short list under the table: one line per moved row (PF-03, PF-04, PF-07, PF-08, PF-09, PF-11) with the old pair, the new pair and the number or code fact behind the move |
| PR-04 | P2 | Recommendations, first checks of PF-04, PF-08 and PF-11 | Three first checks can pass on the gain of the row they follow. PF-11 uses the same wall bar as PF-02, so it reads as met once PF-02 lands. PF-08's `cli-drain-empty` cpu bar is on a case PF-03 also targets. PF-04's intake bar follows PF-03's edit of `event-intake.ts`. PF-05 already guards against this with "a further fall below PF-03's own after reading" | Give the three rows the same clause: the bar is a further fall below the after reading of the row they follow, when that row landed first |
| PR-05 | P2 | Baseline drift, What moved in the cited code, fourth bullet | `event-poll-clickup.ts:485` is the idle re-check timer inside the poll loop. It does not show that the poll arms only with `--team`. The claim itself is true: the poll starts only inside the `--team` branch at `.skilled/bin/bots.cjs:2345` | Cite `.skilled/bin/bots.cjs:2345` for the `--team` condition |
| PR-06 | P2 | Ruled-out directions, PF-17 | "The other two sites run only for a bot run" is not exact. The `state-root.ts` check also runs in the install preflight (`installer.ts:715`). The ruling is unaffected, because neither site is on the status path | Say that the `state-root.ts` site runs for a bot run and for an install preflight |
| PR-07 | P2 | Recommendations, PF-05 Plan seed | `loop-lock.ts:63` is a constant in that file. It shows the file exists, not that the runtime's closure reaches it. The import that proves the claim is at `runner.ts:48` and `status.ts:26` | Cite `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:48` or `status.ts:26` |
| PR-08 | P2 | Recommendations, PF-07 and PF-13 Files | PF-06 and PF-07 list the case table under Files. PF-08, PF-09 and PF-13 add a case and do not list it. PF-07's first check is a ratio of two new cases that can already pass before any change, which the seed treats as the end of the row, so it is a stop rule and not a bar 003's D3 can score | List the case table and harness file in all five rows. In PF-07, name the ratio as the stop rule and add a bar in D3's form for the 20000 run case when the row goes on |

Verdict: REVISE

## Re-check

Re-checked with no prior context on head `0628426b663`. The product tree under `.skilled` is identical on `4cde0025d48` and this head (`git diff --quiet` exit 0). `research/` is untracked, so the revision could not be diffed against the first synthesis. The first review above is the record of what the synthesis said before.

**Read.** `plan.md` section 3, PR-01 to PR-08 above, the revised `research/research.md` with its `## Revision` section, 001's `research/research.md` and `scratch/baseline.md` and `baseline.jsonl`, this folder's `scratch/remeasure.md` and `remeasure.jsonl`, `measure.mjs`, `cases.json` and `pty-open.py` of 001's harness, 003's `goal.md` and `spec.md` and its tasks T001 and T004, the 019 goal and the build goal's D1 to D6.

**PR-01, fixed.** PF-07 and PF-09 now name a harness copy under `003-improvements-build/scratch/harness/`, the new setup each needs and the amendment of D3. The three other claims were tested one by one.

- PF-06: `treeCpuMs` is in all 18 `ui-idle` lines of `remeasure.jsonl` and all 18 of `baseline.jsonl`. The three run values are 7549.9, 7841.1 and 7828.5 ms, median 7828.5 ms and spread 291.2 ms. The baseline values are 6115.9, 6385.2 and 6991.3 ms, median 6385.2 ms. All as quoted. The field is `pty-open.py`'s `cpuMs`, the `wait4` usage of the screen with every child it reaped (`measure.mjs:1576`, `pty-open.py:436`). The shim hands every argument on to the fake CLI (`measure.mjs:1634`), so the scoring case needs no new harness code. One side effect is open as RC-01.
- PF-13: idle-wakeups is an existing metric of `ui-idle`, so no new harness code is needed. Whether the shim shows the gain is not measured, and the seed says so and ends the row there.
- PF-08: the seed now scores the plain drain on `cli-drain-empty` alone. The rejection holds in form: a case table can add a case that uses the existing `world` setup and `exit-0` check, because argv is free text in `cases.json`. That `drain --scheduled` exits 0 on an empty inbox was not run. The case is dropped, so nothing rests on it.

**PR-02 to PR-08, fixed.** PF-04 is High again and sits after PF-11. Its new reason was recounted with a separate read-only script: each of the three channel modules falls by 86 modules when the `answer.js` import is cut, and `event-intake.ts` falls to 22 when its `runner.js` import is cut. The script counts one module more than the synthesis in the large closures (117 against 116, 31 against 30, 128 against 127, 45 against 44), which changes no argument. The list of moved rows is present, and all eleven old pairs match 001's table. The seven rows it leaves out keep 001's pair. PF-04, PF-08, PF-11 and PF-13 carry the further-fall clause. `bots.cjs:2345` is the `--team` branch. PF-17 names the install preflight at `installer.ts:715`. PF-05 cites the import that ends at `runner.ts:50`. PF-07 names its ratio as the stop rule and has a bar in D3's form.

**New claims.**

- PF-07 and PF-09 cannot read `better` under 003's D3 as written. This holds. D3 shows a gain "against 001's baseline and 002's re-measure with the same harness case". Neither report holds a line of a new case. D3's own re-run on 002's head opens only "when the two loads differ by more than 2.0", so it gives no first reading. `waived` is open only after two load attempts. Criterion 1 of 003 counts `better` or `waived` for every approved row, so either row would hold 003 open without an amendment. The 019 goal's D4 says the same.
- The harness tables are closed: `SETUPS` starts at `measure.mjs:1785` and an unknown setup stops at line 1823. The 200 is fixed in `setupWorldSeed200` and in `SEEDED_COUNT`, which the `status-index` check reads. The harness measures the checkout it sits in (`measure.mjs:34`), so a copy under 003 measures the after head and the before reading needs a worktree of `4cde0025d48`.
- PF-07's two added facts hold. The seed writes run records only, so the measured call builds the index (`status.ts:492`). The default keeps 1000 index rows per identity (`repo-config.ts:94`, applied at `status-index.ts:569`).
- 003's spec lets it write "only the files each approved row's task names", so a harness copy named in a seed is inside its scope.

**The revision broke nothing.**

- Row trace: thirteen table rows and five ruled-out rows, eighteen ids, each once, each with 001's opportunity and area.
- Numbers: every median, spread and range in the table, the drift table and the ruled-out entries was recomputed from the two jsonl files and matches. The derived figures hold: 214 ms, 360 ms, 87.7 MB, 393.1 MB, 179.9 MB, 7.0 times, 11.7 and 13.1 in flight, 1.94 and 2.38 busy cores, 0.993 to 0.996 in all six suite runs, 28 percent, 15 and 23 percent, 0.8 percent and about 49 checks. Every first check on an existing case sits further from the re-measure median than that case's spread.
- Order: High S twice, High M five times, Low S three times and Low M three times. Value first and Cost second. The sentence that no row is Medium is true.
- Seeds: all thirteen hold Scope, Files, Case and First check.
- Record shape: one header row, thirteen `PF-nn` rows of seven filled cells, an Area, Value and Cost from the allowed sets in each and `remeasure.md` in every Evidence cell. The excluded-word count of 002's criterion 5 is 0. The record does not yet end with `## Operator approval`, which the approval step appends.
- Citations: the 20 code lines behind the changed cells resolve, among them `runner.ts:48`, `bots.cjs:2345`, `installer.ts:715`, `channel-telegram.ts:447`, `status.ts:492` and `repo-config.ts:94`.
- Frozen decisions: no row touches the build goal's D1 to D6. PF-06 adds a read call and no write. PF-09 keeps every vault value. No row lets a bot start, queue, schedule or answer another bot.

**Not checked.** No case was run, so no number was reproduced. The first synthesis was not available for a diff. The 18 logical cores, the two inferences on why child runs got faster and why `ui-idle` CPU rose, the size of any gain and 001's web sources were not verified. The citations the first review resolved and the revision left alone were not opened again, apart from the 20 above.

### Remaining findings

| ID | Severity | Location | Finding | Fix |
|----|----------|----------|---------|-----|
| RC-01 | P2 | Recommendations, PF-06 Plan seed | "No new harness code is needed" is true for `ui-idle` only. The shim of `ui-inbox-large` serves the 5000 item payload only when the first argument is `inbox` (`measure.mjs:1631`). If the one call per refresh starts with another verb, that case gets the fixture's small inbox, draws no `perfq-` item and ends with `no-inbox-frame`. 003's T004 re-measures each case a row's files touch, and this row touches `state.rs` | Add one sentence to the seed: the screen's first inbox read keeps `inbox` as its first argument, or the row carries a shim change in a harness copy under 003's `scratch/harness/` as PF-07 does |
| RC-02 | P2 | Baseline drift, What moved in the cited code, third bullet | "cut `request-queue.ts` from the runner's closure, which now reaches 15 modules" reads as if the runner reaches 15 modules. The 15 is the closure of `request-queue.ts`. The runner still reaches about 110 | Say that `request-queue.ts` now reaches 15 modules |

No P0 and no P1 is open.

Re-check verdict: PASS

Final verdict: PASS
