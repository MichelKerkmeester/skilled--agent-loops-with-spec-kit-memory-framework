# Commands and Modes Refinement Research — Lineage B

Synthesis of nine research iterations over the command surface of `system-skilled-bots`: the four `/bots:*` commands, the CLI verbs they route, the mode registry and hub vocabulary, the command metadata, the docs that state the same facts, and the tests that pin them. Every finding is cited to the repository at HEAD; nothing here was implemented.

---

## 1. EXECUTIVE SUMMARY

The command surface has one structural weakness and one recurring symptom.

The weakness: **each command is a hand-kept partial copy of the CLI's verb grammar.** `VERB_SPECS` in `.skilled/bin/bots.cjs` is the executable truth (25 verbs, with forms and flags), and four separate copies describe slices of it — the router's verb list, the workflow's `inputs:` table, the presentation's resolution table, and the hub vocabulary. No check compares any copy with `VERB_SPECS`. The iterations found the copies disagreeing with the CLI in seven places, and one command (`/bots:run`) cannot express seven documented forms of the verbs it claims to own.

The symptom: **a request for a form the copy does not know is not refused — it is executed as the nearest form the copy does know.** A memory forget becomes an append, a chat search becomes a send, a scheduling install happens through the execution route, a healthy drain is reported as a failure, and a successful chat reply is not displayed at all. Each is a wrong outcome rather than a clean error, which is why the count matters more than any single item.

Twenty findings survived the five-part bar. Eight are rated P1 because an ordinary operator or an unattended CI run meets them without doing anything unusual; the rest are P2/P3. The three smallest high-value fixes are one line each: drain's exit-1 meaning in the run route, the `Output` field in the run success template, and the `--scope`/`--expires` flags on the answer step.

The four research questions this lineage owned are answered:

- **Q1 (verb ownership):** 17 of 25 verbs have a command path. `ui` and `setup` are intentionally commandless; `intake` is a job payload. The five remaining operator verbs — `grants`, `secret`, `stop`, `runs`, `workflow` — have no command route and no hub vocabulary.
- **Q15 (doc facts):** `ROUTER.md` and `hub-router.json` disagree on three status keywords; `ARCHITECTURE.md`'s line anchors point at the wrong code at HEAD and nothing reads them; the scheduling mode is declared read-only in four places while it installs launchd agents.
- **Q16 (command assets):** the auto/confirm pairs agree with each other and use only valid CLI flags; the presentation input tables match the YAML inputs key for key. The failures are missing forms and missing output, not divergence between the pairs.
- **Q17 (first hour):** the create → check loop is closed and the parser rules exist once (the checker loads the runtime's own `definition.ts` through `tsx`). Two edges remain: the template path skips the id grammar, and a recipe create cannot resume after an interruption.
- **Q19/Q20 (tests):** three clock-dependent assertions can flake on a loaded host, and the playbook's stand-in table omits the PTY target that already covers part of the screen wave.

---

## 2. SCOPE AND METHOD

Scope: the `system-skilled-bots` skill only, read at HEAD. Short names: `SKILL` = `.skilled/skills/system-skilled-bots`, `LIB` = `SKILL/runtime/lib`, `TESTS` = `SKILL/runtime/tests`, `TUI` = `SKILL/runtime/bots-tui`, `CLI` = `.skilled/bin/bots.cjs`.

Method: nine iterations, one focus each, each recorded through the append gateway and reduced into this lineage's registry, strategy and dashboard. Iterations 1–5 worked the two dealt frontier nodes and their two children; iterations 6–9 broadened to the command metadata, the remaining verb forms, the exit-code map and the success display. Every finding cites at least one `path:line`; most cite two or three files.

The five-part bar from `scratch/research-plan.md` was applied to every candidate: concrete failure, evidence at HEAD, why the current design is not enough, the smallest change, and the history check. Items that failed a part are recorded as observations in the iteration files, not as recommendations here.

---

## 3. RECOMMENDATIONS, RANKED

| # | Recommendation | Failure it fixes | Evidence | Smallest change | Triage |
|---|---|---|---|---|---|
| 1 | Teach the run route what drain's exit 1 means | A healthy drain that leaves requests for the next pass is reported `STATUS=FAIL run failure` | `bots-run-auto.yaml:58-59`, `bots.cjs:974-976`, `USER-GUIDE.md:712`, `run-queue-and-answer.md:44` | One exception in the exit step of both run YAMLs + the reference row | P1 |
| 2 | Add `Output` to the run success template | A chat reply, a run outcome, an enqueue id and an answer's resume line are invisible on success | `bots-run-presentation.txt:72-91`, `USER-GUIDE.md:144-149,697-725,822-824` | One field in one presentation file | P1 |
| 3 | Pass `--scope` and `--expires` on the answer step | A standing-grant answer silently records `once`; the bot asks again | `bots-run-auto.yaml:33-34,53`, `run-queue-and-answer.md:47-48`, `USER-GUIDE.md:697-717` | Two inputs + two flags in both run YAMLs | P1 |
| 4 | Correct the scheduling mode's read-only claim | The mode installs launchd agents while registry, YAML and architecture say it writes nothing | `mode-registry.json:69`, `bots-schedule-auto.yaml:18-21`, `ARCHITECTURE.md:410-411`, `registry-compiler.cjs:255-260` | Four one-line corrections | P1 |
| 5 | Route the five unowned operator verbs, or declare them CLI-only | `grants`, `workflow approve` and `stop` have no command and no vocabulary; the hub defers | `bots.cjs:83-85,173,184-187`, `run.md:13`, `hub-router.json:58-75` | Extend the run verb set + steps + aliases; declare `secret`/`runs` CLI-only | P1 |
| 6 | Model the chat and remember forms, not one form each | A documented search or forget becomes a send or an append | `bots-run-auto.yaml:37-39,54-57`, `USER-GUIDE.md:810-820,2322` | Optional form flags on two steps | P1 |
| 7 | Remove the aggregate lost-claim assertion | A loaded host fails `race.vitest.ts` although every per-round assertion passed | `race.vitest.ts:112-123`, `vitest.config.ts:49` | Delete one assertion; keep the log | P1 |
| 8 | Keep `channel setup` but correct the run invariant; drop `channel listen` from run | The run route writes a plist through setup while its invariant denies it; `listen` blocks forever | `bots-run-auto.yaml:22,38,55`, `channel-setup.ts:1310`, `bots.cjs:139-140` | One invariant clause + one subverb removed | P1 |
| 9 | Fix the `ARCHITECTURE.md` anchors and add a symbol assertion | Readers land in `uiOpenWindow` when following the four-bars citation | `ARCHITECTURE.md:82,828`, `bots.cjs:3728-3733,3874-3892` | Fix ~10 anchors; one small test | P2 |
| 10 | Make `ROUTER.md` and `hub-router.json` agree | "list bot runs" counts as a status phrase in one file and defers in the other | `ROUTER.md:54`, `hub-router.json:71-75` | Delete three dead phrases | P2 |
| 11 | Check the create id grammar on both paths | `/bots:create MyBot` writes a file the checker refuses | `bots-create-auto.yaml:31,42-44`, `definition.ts:355-356` | Move one check ahead of both copies | P2 |
| 12 | Let a recipe create resume | An interruption leaves the file without the operator commands; the rerun refuses | `bots-create-auto.yaml:40,43,47`, `bots-create-confirm.yaml:62` | Re-render commands when the file exists, no write | P2 |
| 13 | Add the `pty_smoke.rs` row to the playbook | A no-display runner records the screen wave SKIP although the PTY target covers part of it | `manual-testing-playbook.md:37,2462-2469`, `pty_smoke.rs:2690-3013` | One table row and one wave note | P2 |
| 14 | Drop the answer lock-wait floor | Two real seconds per run and a wall-clock assertion the refusal already proves | `answer.vitest.ts:550-557`, `needs-you.ts:681-684` | Delete one assertion | P2 |
| 15 | Drop the Rust 1,900 ms ceiling | A kill that happened fails on a 900 ms scheduling margin | `data.rs:924-954`, `argv.rs:42-50` | Delete or replace the ceiling | P3 |
| 16 | Fix the status metadata hint | The advisor-facing catalog offers `--all` to views the CLI refuses it on | `command-metadata.json:156`, `status.md:3`, `bots.cjs:294,658` | Replace the hint with the frontmatter form | P3 |
| 17 | Remove "make a workflow" from the create signals | A workflow request routes to a command that writes a BOT.md | `command-metadata.json:15`, `bots-create-auto.yaml:5,44` | Delete one signal | P3 |
| 18 | Answer the verb-map question in the architecture | Nothing compares `VERB_SPECS` with the commands, so a verb ships unowned | `bots.cjs:275-301`, `run.md:13`, `ARCHITECTURE.md:890` | One table row per verb: mode, command, or CLI-only | P2 |

Findings 1–8 are expanded below. 9–18 follow the same five-part shape in the table and their iteration files; their fixes are all one file or one table row.

---

## 4. THE P1 RECOMMENDATIONS

### 4.1 Tell the run route what drain's exit 1 means

- **Failure.** `/bots:run drain` with a deferred request: the CLI prints `<n> request(s) remain in the watched folder for the next pass` and exits 1; the route maps 1 to "run failure" and ends `STATUS=FAIL`.
- **Evidence.** `bots.cjs:974-976` returns `EXIT_CODES.runFailure` when `remaining > 0`; `USER-GUIDE.md:712` states the meaning; `bots-run-auto.yaml:58-59` maps it to run failure; the reference's drain row (`run-queue-and-answer.md:44`) omits the meaning entirely.
- **Why not enough.** Exit 1 is overloaded across the eight verbs; one route-level table cannot be right for all of them, and the reference gives the executor no drain-specific source.
- **Smallest change.** Special-case `drain` in the exit step of both run YAMLs: exit 1 means requests remain, so quote stderr and end `STATUS=OK` (or WARN). Add the meaning to the reference's drain row.
- **History.** No decision record; the 004 cycles changed drain logic and CLI text, not the route's exit map.

### 4.2 Add `Output` to the run success template

- **Failure.** `/bots:run chat digest --message "what shipped?"` stores and prints the reply, then shows only Verb/Bot/Input/Exit with `STATUS=OK`; the answer is invisible until a second read. Same for a run's outcome, an enqueue's id and an answer's resume/grant line.
- **Evidence.** The success template has no output field (`bots-run-presentation.txt:72-83`); the failure template has one (`:85-91`); the router forbids inventing wording (`run.md:63`); the CLI's products are documented (`USER-GUIDE.md:144-149,697-725,822-824`).
- **Why not enough.** The route was written when the product was the exit code; four of its eight verbs now produce text the operator asked for.
- **Smallest change.** Add `- Output: [the CLI stdout, quoted]` to the success template. One file.
- **History.** The 004 chat redesign changed the screen; the cycle 04 UX work changed refusals and setup; neither touched this template.

### 4.3 Pass `--scope` and `--expires` on the answer step

- **Failure.** A standing-grant answer through `/bots:run` records `once`; the bot asks again at the next same-kind action, the opposite of the request.
- **Evidence.** `bots-run-auto.yaml:33-34,53`; the documented flags at `run-queue-and-answer.md:47-48` and `USER-GUIDE.md:697-717`; no run asset mentions scope.
- **Why not enough.** The input table is a hand-kept copy and no check compares it with `VERB_SPECS`; ADR-005 fixed quoting, not the input set.
- **Smallest change.** Add `scope` and `expires` inputs; append them only when given, in both run YAMLs and the presentation.
- **History.** The 004 record holds the grant expiry rule, not the command's ability to pass the flag.

### 4.4 Correct the scheduling mode's read-only claim

- **Failure.** A policy or reader trusts `mutatesWorkspace:false` and lets a scheduling session install an agent with no approval; the architecture table says the install writes nothing.
- **Evidence.** `mode-registry.json:69`; `bots-schedule-auto.yaml:18-21` (flag false beside `allowed_targets` that write); `bots-schedule-confirm.yaml:20`; `ARCHITECTURE.md:410-411`; the compiled route derives `effectClass: read-only` (`registry-compiler.cjs:255-260`); the hub is served compiled, not shadow (`manifest.json`).
- **Why not enough.** ADR-005 fixed the same class of false claim on the status command and left the registry as the declared contract, but did not check the other modes against their own workflows.
- **Smallest change.** Set `mutatesWorkspace:true` for scheduling and `mutates_workspace:true` in both schedule YAMLs; correct the execution and scheduling rows in the architecture table.
- **History.** Same claim class as ADR-005; the schedule workflow's own `allowed_targets` is the new evidence.

### 4.5 Route the five unowned operator verbs, or declare them CLI-only

- **Failure.** "Revoke the send grant on digest" scores no hub mode; `/bots:run` refuses the verb; the command layer forbids the shell. Same for `workflow approve` after a workflow edit (the chain stops silently) and `stop`.
- **Evidence.** 25 verbs in `VERB_SPECS`; four commands own 17; `ui`/`setup` are intentional, `intake` is a job payload; `grants`, `secret`, `stop`, `runs`, `workflow` remain (`bots.cjs:83-85,157-162,173,178-187`); no vocabulary (`hub-router.json:58-75`); decision 11 freezes four modes (`ARCHITECTURE.md:890`).
- **Why not enough.** Nothing compares `VERB_SPECS` with the commands, so an unowned verb ships invisibly.
- **Smallest change.** Extend `/bots:run` with `grants list|revoke`, `stop` and `workflow approve` (steps + aliases); record `secret`, `runs`, `setup` and `ui` as CLI/screen-only in the architecture table. No new mode, no new command.
- **History.** Not in the 001/003 records; ADR-005 touched claims only; cycle 05's secret item was test coverage.

### 4.6 Model the chat and remember forms, not one form each

- **Failure.** A search request has a required `message` and a send step; a forget request has one `fact` and an append step. Both execute a wrong write instead of refusing.
- **Evidence.** `bots-run-auto.yaml:37-39,54-57`; confirm twin `:39-41,65-67`; documented forms `USER-GUIDE.md:810-820,2322`; CLI usage lines `bots.cjs:92-115`.
- **Why not enough.** The route is a single-form view of a multi-form verb; `--message -` in the same table shows it was written for one form.
- **Smallest change.** Add the optional form flags (`transcript`,`list`,`search`,`rename`,`reset`,`delete`,`prune`,`older-than`; `list`,`forget`,`bot`,`type`) to both YAMLs and the presentation.
- **History.** Cycle 05 fixed `remember --list` flags in the CLI, not the command route.

### 4.7 Remove the aggregate lost-claim assertion

- **Failure.** On a loaded host the loser drain finds an empty folder; every per-round assertion passes and `lostClaims > 25` fails, turning a green product red.
- **Evidence.** `race.vitest.ts:112-123`; the test's own comment (`:116-117`); no retry (`vitest.config.ts:49`); the lost-claim path is covered by the planted-claim tests (`:123-140`); the record names it as flaky (`implementation-summary.md:185`).
- **Why not enough.** The barrier makes the race likely, not certain; the aggregate assertion measures the scheduler.
- **Smallest change.** Delete line 120, keep the per-round checks and the log.
- **History.** Cycle 05 held it for a later tests cycle; this is that follow-up.

### 4.8 Correct the run route's plist invariant and drop `channel listen`

- **Failure.** `/bots:run channel setup telegram` installs a launchd agent, while the route says it never writes a plist; `/bots:run channel listen` never returns, so the route cannot report its one exit code.
- **Evidence.** `bots-run-auto.yaml:22,38,55`; `channel-setup.ts:29,1310`; `bots.cjs:139-146`; the scheduling mode owns job installation (`mode-registry.json:63-70`, `bots-schedule-auto.yaml:44`).
- **Why not enough.** The free-text `channel_args` makes every subverb legal; the allowlists are the whole CLI for both modes, so only the steps guard the boundary.
- **Smallest change.** Keep `channel setup` and correct the invariant to name the one exception; remove `listen` from the run subverb list and point it at `/bots:schedule listen:<channel>`.
- **History.** ADR-005 corrected the status claim, not this one; cycle 04 fixed the channel `--secret` grammar.

---

## 5. ROOT CAUSES

1. **Copies without a comparator.** `VERB_SPECS` is copied into four surfaces by hand. The mirror check compares the metadata hint with the frontmatter and tolerates prose drift; nothing compares the router verb list, the YAML inputs or the presentation table with the CLI. The fix that would retire a whole class of findings is one test that resolves each command's declared verbs and flags against `VERB_SPECS`, failing on a verb or flag that is not there.
2. **A route-level exit table for per-verb codes.** Exit 1 means a failed run, requests left, or an unreadable grants folder depending on the verb. The drain case is the one that misfires today.
3. **Docs that state what the code did at the time.** The architecture's line anchors and the mode table's read-only claims are the two examples; both had been corrected once in the 004 cycles and drifted again.
4. **The presentation contract is the only legal wording.** That is a good rule, but it means a template that omits a field silently omits the product of the verb, and no test compares a template's fields with the verb's stdout.

---

## 6. ELIMINATED ALTERNATIVES

- **A fifth `/bots:*` command or a workflow mode.** Decision 11 freezes four modes with one command each; the defects are mapping omissions and false claims, not missing workflows.
- **Narrowing the frontmatter `Bash` grant.** ADR-005 holds that for the operator; the runtimes read the grammar differently. The registry allowlist is the declared surface and was not the failure.
- **A suite-wide retry.** It hides a flake instead of removing it; the suite has no retry by design.
- **A mechanical anchor resolver.** All 640 `ARCHITECTURE.md` anchors resolve to existing in-range lines, so the drift is semantic; a resolver would pass and prove nothing.
- **A new `bots secret` command.** A secret value typed through a slash command would land in the transcript; the CLI's echo-off prompt and piped line are the right surface, and `channel setup` already asks for the same values. `secret` should be documented as CLI-only, not routed.
- **Moving `channel setup` to the scheduling route.** It would strand the guided first-run channel flow that every doc places in run mode.
- **Adding a sleep injection to `needs-you.ts`.** It would remove two seconds of test time but add a runtime parameter; deleting the floor is smaller.
- **A per-verb success template.** One `Output` field covers every verb.

---

## 7. WHAT THIS LINEAGE DID NOT COVER

- The Rust screen and chat (lineage C), the runtime runner/queue/scheduler (lineage A), and the screen–CLI payload contract.
- The `secret` and `runs` verbs beyond their place in the ownership map: both are judged CLI/screen-only, but a future pass could check whether `runs` belongs in the status read surface.
- Live runs of any command, test suite, installer or bot. Nothing here was executed; every claim is code and doc evidence.
- The full text of the 003 decision record beyond the keyword searches needed for the history checks.

---

## 8. CONVERGENCE REPORT

- **Stop reason:** maxIterationsReached (cap 9; `stopPolicy: max-iterations`, so convergence was telemetry only).
- **Total iterations:** 9.
- **Questions answered:** 4 / 4.
- **Findings:** 20 (4 + 3 + 4 + 2 + 2 + 2 + 1 + 1 + 1).
- **Last three iterations:** 7 — chat/remember forms (1.0); 8 — drain exit code (1.0); 9 — success template (1.0).
- **Convergence threshold:** 0.05; the weighted score never formed a STOP candidate because the stop policy held the loop open to the cap.
- **Frontier:** 4 nodes, all answered (F-1-002, F-1-005, F-2-006, F-2-007); no pivots, no blocked stops.
- **Source diversity:** passed on every pass; the registry records 20 findings with 143 code citations and 56 doc/other citations.
- **Systemic signal:** the last four findings all trace to the same root cause (hand-kept single-form copies), which is the strongest reason to add the `VERB_SPECS` comparator rather than fix each copy alone.

---

## 9. SOURCES

Primary: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/mode-registry.json`, `hub-router.json`, `ROUTER.md`, `ARCHITECTURE.md`, `USER-GUIDE.md`, `command-metadata.json`, `.skilled/commands/bots/{create,run,schedule,status}.md` and their eight auto/confirm YAMLs plus four presentation files, `.skilled/commands/doctor/bots.md` and its assets, `runtime/lib/{definition,channel-setup,needs-you,answer,repo-config,state-root,first-run-setup}.ts`, `runtime/tests/{race,answer,chain,action-kind,cli-intake}.vitest`, `runtime/vitest.config.ts`, `runtime/bots-tui/src/data.rs`, `runtime/bots-tui/src/cli/argv.rs`, `runtime/bots-tui/tests/pty_smoke.rs`, `scripts/bot-check.cjs`, `manual-testing-playbook/manual-testing-playbook.md`, `feature-catalog/feature-catalog.md`.

History: `specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md` (D5), `specs/system-skilled-bots/004-continuous-improvement/{decision-record,cycles,implementation-summary}.md` (ADR-005, cycles 01–06, known limitations).

Method: `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md`; iteration files `iterations/iteration-001.md` through `iteration-009.md`; deltas `deltas/iter-001.jsonl` through `iter-009.jsonl`.
