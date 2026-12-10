# Skilled Bots Refinement Research

Thirty iterations across three lineages, read at origin/main `df6c66b8245`:

- **Luna** (`gpt-6-luna`, max, fast tier): 12 iterations on runtime, queue, scheduling and automation.
- **OpenCode DeepSeek V4.1 Flash max**: 9 iterations on commands, modes, docs and tests.
- **Vibe DeepSeek Flash**: 9 iterations on the screen, chat and architecture.

The Fable 5.2 medium planner scoped the run in `../scratch/research-plan.md`. The orchestrator re-opened the cited code for every top-tier item. Section 18 records each verdict.

---

## 1. Executive Summary

The skill does not need a redesign. Its architecture held up under all three lenses:

- The queue of files and renames.
- One retry policy shared by the four transports.
- launchd and systemd parity.
- The at-most-once seen marker.
- The four-mode hub.

Every direction that proposed a lock, a new mode, a new layer or a per-transport policy was ruled out on evidence.

What does need work sits at the seams between parts. Each piece is correct alone, but two pieces disagree about what an outcome means:

- **The CLI and the screen read exit code 1 differently.** A chat line that is already queued gets drawn as failed, and the offered resend sends it a second time.
- **The `/bots:run` command and the CLI disagree.** The command maps exit codes, verbs and flags from a hand-kept copy of the CLI grammar. A healthy drain reads as a failure, a chat reply is never shown, and a standing-grant answer records `once`.
- **The docs and the code disagree.** Router keywords, architecture line anchors and read-only claims drifted again after the 004 cycles corrected them once.

Eight recommendations are confirmed against the code, carry a concrete wrong outcome and need a change of one file each. One structural addition earns its place: a test that compares each command's verbs and flags with the CLI's `VERB_SPECS`. Seven separate drift findings trace to that one missing comparator.

## 2. Research Question and Scope

The question: where does `system-skilled-bots` need refining, upgrading or expanding, with no overengineering? The scope covered the runtime, queue and drain, scheduling, event intake, the CLI, the four `/bots` commands, and the Rust screen and chat. A finding became a recommendation only if it carried all five parts of the bar in `../scratch/research-plan.md` section 6:

- A concrete failure.
- `path:line` evidence.
- The guard that misses it.
- The smallest change.
- A history check against the 001, 003 and 004 decision records.

Everything else is an observation.

## 3. Answer Overview

| Lens | Verdict |
|------|---------|
| Runtime logic and failure modes | Sound core. Gaps are in what an operator sees when something fails silently. |
| Scheduling and automations | launchd and systemd parity holds. The post-commit trigger hides its own failures. |
| Commands, modes and CLI surface | The weakest area: `/bots:run` is a partial, unchecked copy of the CLI grammar. |
| Architecture and module boundaries | Boundaries hold. Two cross-language contracts (chat outcome codes, progress steps) have no shared fixture. |
| Terminal screen and chat | Two real defects: duplicate resend after a lost claim, and Esc discarding a typed answer. |
| Docs and contract drift | Three confirmed disagreements, and no check that would catch the next one. |
| Tests and verification gaps | Three clock-sensitive assertions. Screen failure states are unpinned. |

## 4. Method and Evidence Limits

Each lineage ran a full deep-research loop in its own folder under `lineages/`. The runner dealt six seeded frontier nodes round-robin, two per lineage. The stop policy was `max-iterations`, so every lineage ran to its cap and convergence was telemetry only. `fanout-merge.cjs` merged the registries into `findings-registry.json`: 61 key findings, 12 resolved questions and 2 open.

No test, build, live bot or host scheduler was run. All evidence is repository source, records and test source. Lineage claims were treated as hypotheses. Section 18 lists which ones the orchestrator confirmed, refuted or left unopened.

## 5. Queue, Drain and State

- Routine state, run records and slot snapshots replace files atomically but take no shared lock. No unattended overlap of the same scheduled job was shown. One job per cron bot (`installer.ts:819-829`) narrows the window. The 004 hold stands. [SOURCE: lineages/a-runtime-luna iterations 1, 7]
- The held resume-key collision and the cross-checkout drain are still reachable by code, but no harmful outcome without an operator was shown. They stay held. [SOURCE: lineages/a-runtime-luna iteration 3]
- `requests/done/` has no prune path. Every finished request leaves a prompt-bearing JSON file, while `RetentionConfig` bounds every comparable store (`repo-config.ts:32-39`, `request-queue.ts:583-585`). This is a recommendation (R10).
- Quarantine is unbounded by design, because it holds recoverable work. Pruning it is ruled out until a recovery path exists.

## 6. Trigger and Intake Failures

- The post-commit hook discards both output streams and ends `|| true` (`post-commit:153-155`). Separately, an inbox rename that fails after the seen marker is written loses that commit's event for good, by settled design ("lost rather than ever run twice", `request-queue.ts:222-228`). Together, a commit trigger can vanish with no trace anywhere (R6).
- An intake listener that cannot bind its port refuses by name into its job log on both backends (`event-intake.ts:392-395`). It is not silent, but `bots status` has no intake health row (observation O1, not opened by the orchestrator).
- Routine fatigue raises a needs-you item before disabling the bot (`routine-state.ts:480-545`). A scheduled slot held by an open item writes an `awaiting-decision-hold` refusal that status and activity show (`runner.ts:1326-1339`). Neither stop is silent.

## 7. Scheduling

launchd and systemd parity holds for every behavior the runtime relies on (`systemd-render.ts:5-16,169-180,217-266`, pinned by `systemd-backend.vitest.ts`): catch-up, kept-alive restart, day-or-weekday triggers and disabled-first-install. No change.

## 8. Delivery and Needs-You Notices

A chat notice's delivery state is written back to the originating run, but `bots inbox` and the needs-you row show none of it (`status.ts:411-423`, `bots.cjs:3098-3124`). An operator cannot see from the item that its notice failed. This is observation O2, lineage-verified.

## 9. Rust Screen and Chat

- **Duplicate resend after a lost claim or an undrained line** (R1). This is the most serious finding of the run.
- **Esc discards a typed answer** (R7).
- **The inbox shows a needs-you item while its answer is in flight.** `is_open()` (`inbox_row.rs:52-54`) ignores `pending_answers`, which the attention counter (`attention.rs:43-47`) honors (R12).
- **A quarantined send's notice names no cause.** The cause may still arrive as the bot's reply row (R13).
- **The parked notice points at the shell `bots answer` sentence while `Alt+N` does the job on screen** (O3). The Inbox landing itself is intended design (`lists.rs:331-333`).
- **The payload version gate refuses only a newer payload** (`parse.rs:133-142`, O4). Whether an older payload then fails inside the parser is unverified.
- **No transport drift.** All four transports classify a failure and `channel-queue.ts` alone retries (`channel-queue.ts:884-893`). Signal alone matches rate-limit prose (`channel-signal.ts:800-806`), and nothing pins that prose (O5).

## 10. Commands and Modes

`/bots:run` owns 8 verbs from a 25-verb CLI (`bots.cjs:275-301`, `run.md:13`). Its YAML inputs, exit-code map and presentation template are hand-kept copies that no check compares with `VERB_SPECS`. That one root cause produces R2, R3, R4, R8, R9 and O6. `/bots:create` checks the bot id only on its recipe path (R5). The mode registry calls the scheduling mode read-only while its workflow installs launchd agents (O7, lineage-verified).

## 11. Recommendations

Ranked by severity, then by how likely an unattended or ordinary operator path hits it, then by change size. R1 to R9 are confirmed by the orchestrator in code. R10 to R13 are confirmed too, but lower in severity.

### R1. Stop the screen offering a resend for a chat line that is already queued

- **Failure:** a chat send whose drain line is `lost-claim` or `not drained` exits 1. The screen restores the draft and offers a resend key. Pressing it queues the same message again, and the bot answers twice.
- **Evidence:** `.skilled/bin/bots.cjs:1567-1574` sends both branches to `EXIT_CODES.runFailure`. `bots-tui/src/update/chat.rs:978-984` restores the draft for any code but 0, 5 and 6, and its comment says "the notice's resend key sends it again". `lost-claim` means another drain owns the line (`request-drain.ts:690-694`).
- **Why the guard misses it:** the CLI already models "saved, runs later" as exit 6 for `deferred` (`bots.cjs:1576-1578`) but not for these two branches, so the screen cannot tell them from a failed run.
- **Smallest change:** return `EXIT_CODES.waiting` from both branches in `sendMessage`. One file.
- **History:** not in any decision record. The 004 chat redesign changed drawing, not exit codes. Vibe's original claim also covered `retry`, which is refuted because `request-drain.ts:746-747` quarantines chat retries.

### R2. Read drain's exit 1 correctly in `/bots:run`

- **Failure:** a healthy drain that leaves requests for a later pass is reported `STATUS=FAIL run failure`.
- **Evidence:** `bots.cjs:974-976` returns 1 when `remaining > 0`, while `bots-run-auto.yaml:58-59` maps 1 to run failure.
- **Smallest change:** special-case drain in the exit step of both run YAMLs. Leave the CLI exit alone, because scripts may key on it.
- **History:** no decision record covers the route's exit map.

### R3. Show the CLI output on a successful `/bots:run`

- **Failure:** a successful `/bots:run chat` shows verb, target, input and exit but never the reply. An enqueue id and an answer's resume line are hidden the same way.
- **Evidence:** the success template in `bots-run-presentation.txt:74-82` has no output field, while the failure template at `:85-91` quotes it.
- **Smallest change:** add `- Output: [the CLI stdout, quoted]` to the success template.

### R4. Let `/bots:run answer` pass `--scope` and `--expires`

- **Failure:** an operator asks to always allow an action. The command records `once`, so the bot asks again.
- **Evidence:** `bots-run-auto.yaml:33-34,53` (two inputs, no scope flag) against `bots.cjs:74-81`.
- **Smallest change:** add two optional inputs and append the flags only when given, in both run YAMLs and the presentation.

### R5. Check the bot id before both `/bots:create` paths

- **Failure:** the template path writes `{repo}/bots/{bot_id}/BOT.md` with the id unchecked. The checker then refuses the file, and an id holding `../` reaches a write path.
- **Evidence:** `bots-create-auto.yaml:42` checks the id on the recipe path only, and `:44` writes on the template path.
- **Smallest change:** move the existing check ahead of the branch.

### R6. Leave a trace when the post-commit trigger fails

- **Failure:** a refused or failed `bots enqueue --git-commit` leaves nothing behind. After a failed inbox rename, the seen marker also refuses every retry, so the commit's event is gone silently.
- **Evidence:** `post-commit:153-155` and `request-queue.ts:222-228`.
- **Smallest change:** capture the exit and print one stderr warning, still exiting 0, or append one line under the state root that `bots status` can show. Change nothing about the marker rule, which 004 settled.
- **History:** cycle 04 listed the hook check as held work (`cycles.md:23`).

### R7. Keep a typed answer when the panel closes

- **Failure:** type an answer, press Esc and reopen the item. The text is gone.
- **Evidence:** `overlay.rs:82-87` drops the buffer. `lists.rs:333-341` already saves drafts on the next-item walk, and `overlay.rs:57-63` restores them.
- **Smallest change:** save a non-empty typing buffer into `answer_drafts` in `Action::Close`, and add one reducer test.

### R8. Drop `listen` from `/bots:run channel` and correct its invariant

- **Failure:** `/bots:run channel listen` never returns, so a route built to report one exit code blocks the session.
- **Evidence:** `bots-run-auto.yaml:38,55` and `bots.cjs:139-140`. The same route admits `channel setup`, which installs an agent after a typed yes, while its invariant at `:22` says it never calls launchctl.
- **Smallest change:** remove `listen` (the listener belongs to `/bots:schedule`), and name `channel setup` as the invariant's one exception.

### R9. Give `grants`, `workflow approve` and `stop` a command route

- **Failure:** revoking a standing grant, or re-approving a workflow after an edit stops its chain, is a documented remedy (USER-GUIDE) that no command can reach.
- **Evidence:** `run.md:13` lists the owned verbs, and no command doc names these.
- **Smallest change:** extend `/bots:run` with these verbs. Record `secret`, `runs`, `setup` and `ui` as CLI or screen only in the architecture table. No new mode and no new command.

### R10. Bound `requests/done/` in the existing retention pass

- **Failure:** every finished request adds a permanent file.
- **Smallest change:** a `doneRequestsPerIdentity` bound shaped like `closedNeedsYouPerIdentity`. Leave quarantine alone.

### R11. Make the router vocabulary and the docs agree with the code

- **Failure:** `bots runs`, `bot run history` and `list bot runs` sit in `ROUTER.md:54` but not in `hub-router.json`, which does the scoring. Separately, `ARCHITECTURE.md:82` cites `bots.cjs:3728-3733` for the early verb exits, which are now at `:3909-3915`.
- **Smallest change:** delete or add the three phrases, and fix the anchors. A mechanical anchor resolver is ruled out, because every anchor still resolves to an in-range line, so the drift is semantic.

### R12. Draw an answer in flight as sending, not waiting

- **Evidence:** `inbox_row.rs:52-54` against `attention.rs:43-47`.
- **Smallest change:** honor `pending_answers` in `is_open`. One line, cosmetic, brief window.

### R13. Name the cause on a quarantined chat send

- **Evidence:** `bots.cjs:1580-1588` writes no `bots:` line, so `parse.rs:145-153` draws `bots: chat --message exited 1`. The reply row may still carry the cause (`request-drain.ts:760`).
- **Smallest change:** one stderr line `bots: <id> quarantined: <reason>`.

### Structural: one comparator instead of seven fixes

Add one test that resolves each `/bots:*` command's declared verbs and flags against `VERB_SPECS` and fails on a verb or flag that is not there. R2, R3, R4, R8 and R9 are all instances of the same unchecked copy. The test fails on the next one before it ships. Under the restraint signals this passes: there are seven instances, not two, and the test fails for one real reason that no current test catches.

### Observations (failed a part of the bar, or not opened by the orchestrator)

- **O1:** no intake health row in `bots status` (Luna R1, lineage-verified).
- **O2:** the inbox omits the notice delivery state (Luna R3, lineage-verified).
- **O3:** the parked notice names the shell verb, not `Alt+N` (Vibe R4).
- **O4:** the version gate is one-sided. The code is confirmed, but the consequence is unverified.
- **O5:** Signal classifies rate limits from prose, and no 429 test exists on any transport.
- **O6:** `/bots:run` chat and remember model one form each, so a search or forget runs as a send or append (OpenCode, lineage-verified).
- **O7:** the scheduling mode is declared `mutatesWorkspace:false` while it installs launchd agents (OpenCode, lineage-verified).
- **O8:** clock-sensitive tests: the aggregate `lostClaims > 25` in `race.vitest.ts:120`, the answer lock-wait floor and the Rust 1,900 ms ceiling in `data.rs:954`.
- **O9:** screen failure states are unpinned. Reducer tests drive codes 0 and 1 only, the failed golden frame pastes the CLI sentence as a literal, and the progress step list has no shared fixture.
- **O10:** smaller doc and metadata items: the `--all` hint on views that refuse it (`command-metadata.json:156`), "make a workflow" among the create signals, recipe create resume, and the missing `pty_smoke.rs` row in the playbook stand-in table.

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| A lock on routine state, run records or slot snapshots | Atomic replace protects integrity, and no overlap of the same job without an operator was shown. The 004 hold stands. | `runner.ts:1278-1299`, `installer.ts:819-829` | Luna 1, 7 |
| Change resume keys or cross-checkout drain ownership | Both are held 004 questions, and no new harmful outcome was found. | `request-record.ts:146-164`, `request-drain.ts:708-727` | Luna 3 |
| Prune quarantine or timestamp-free seen markers | Quarantine holds recoverable work, and markers are the replay defense. The 004 at-most-once decision holds. | `request-queue.ts:334-378,681-730` | Luna 5 |
| Make systemd mirror every launchd behavior | The differences are documented and pinned by tests. | `systemd-render.ts:5-16`, `systemd-backend.vitest.ts` | Luna 10 |
| Alert on every slot held by a needs-you item | The hold is already visible in status and activity. | `runner.ts:1326-1339`, `activity.ts:159-165` | Luna 4 |
| A per-transport retry policy | One shared policy already exists. | `channel-queue.ts:884-893` | Vibe 4 |
| A fifth `/bots:*` command or mode | Decision 11 freezes four modes, and the defects are mapping omissions. | `ARCHITECTURE.md:890` | OpenCode 1 |
| A `bots secret` slash command | A secret typed through a command would land in the transcript. | `bots.cjs` echo-off prompt | OpenCode 1 |
| Narrow the frontmatter `Bash` grant | ADR-005 holds it for the operator. | 004 `decision-record.md` ADR-005 | OpenCode 4 |
| A suite-wide test retry | It hides a flake instead of removing it. | `vitest.config.ts:49` | OpenCode 3 |
| A mechanical `ARCHITECTURE.md` anchor resolver | All anchors resolve to in-range lines, so it would pass and prove nothing. | `ARCHITECTURE.md` | OpenCode 2 |
| Treating chat `retry` as a duplicate-send risk | Chat retries are quarantined, never put back. | `request-drain.ts:746-747` | Vibe 1, orchestrator |
| One retry on a timed-out screen read | No measured tail latency backs it, and it doubles the wait on a dead CLI. | `argv.rs:50` | Vibe 3 |

## Divergence Map

No pivots ran in any lineage. Of the six seeded depth-1 nodes, all three lineages worked their two. OpenCode answered four nodes including two children. Luna left two depth-2 nodes open: the scheduler-overlap question and quarantine recovery. Vibe's children F-2-007 and F-2-008 were answered.

## 12. Open Questions

1. Can two unattended starts of the same scheduled service overlap before the lease? Until shown, the slot race stays unproven.
2. What recovery path exists for a quarantined request? No quarantine cap should come before this is answered.
3. Do the `/bots:schedule` and `/bots:status` result paths keep their CLI output as poorly as `/bots:run`'s success template does? Neither was examined end to end.
4. Does a pty case override a shim's hard-coded `--fixture-scenario ok`? If yes, one pty case can pin a drawn failure state cheaply.
5. Does a fatigue needs-you item reach a configured channel, or only the local inbox?

## 13. Decision Record Alignment

Nothing here reopens a decision:

- The 001 D1 to D13 and the 17 architecture decisions stand.
- The 003 operator decisions stand.
- The 004 ADR-001 to ADR-008 stand, including the at-most-once marker, the routine-state lock hold, the resume-key and cross-checkout holds, and the `Bash` grant.

R6 surfaces a failure the 004 marker rule already accepts and leaves the rule alone. R9 adds no mode. R1 reuses the existing `waiting` exit and adds no new code.

## 14. Implementation Order and Observable Checks

1. **R1.** `bots chat` against a planted lost claim exits 6, and the screen shows the waiting notice without a restored draft.
2. **R7 and R12.** A reducer test closes while typing and reopens with the text. A pending answer is not drawn under "Waiting for you".
3. **R2, R3, R4 and R8,** one pass over the two run YAMLs and the presentation. Then add the `VERB_SPECS` comparator test so the class stays closed.
4. **R5.** `/bots:create MyBot` (template path) stops on the id check.
5. **R6.** A hook run whose enqueue fails prints one warning line and still exits 0.
6. **R9, R10, R11 and R13** as one cleanup pass.

## 15. Evidence Boundaries

No test, build, live bot, host scheduler or channel ran. Disk growth from `done/` follows from the write and retention paths but was not measured. Provider retry behavior after an intake failure is unknown. The R1 window, a chat send racing a background drain, is shown in code. Its frequency on a real host was not measured.

## 16. Workflow and Scope Notes

The first fan-out attempt was aborted after about three minutes. The orchestrator had set `sandboxMode: read-only` on the Vibe lineage, which denies the writes and Bash calls every lineage needs. The partial tree is archived at `../research_archive/20261209T213942Z-vibe-readonly-abort/`, and the relaunch dropped that setting. Luna reported a `stall_detected` while closing its lineage, then completed normally. Each lineage wrote its own `research.md`. This file merges them with the orchestrator's verification.

## 17. References

- Lineage syntheses: `lineages/a-runtime-luna/research.md`, `lineages/b-commands-opencode/research.md`, `lineages/c-screen-vibe/research.md`.
- Iterations: `lineages/*/iterations/iteration-*.md` (30 files).
- Merged registry and attribution: `findings-registry.json`, `fanout-attribution.md`. Resource map: `resource-map.md`.
- Plan: `../scratch/research-plan.md`.
- History: `specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md`, `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, `specs/system-skilled-bots/004-continuous-improvement/{decision-record,cycles,implementation-summary}.md`.

## 18. Orchestrator Verification

| Item | Verdict | Code the orchestrator opened |
|---|---|---|
| R1 duplicate resend after lost claim or not drained | CONFIRMED, widened from Vibe R2 | `bots.cjs:1567-1578`, `bots-tui/src/update/chat.rs:956-1000`, `request-drain.ts:690-694` |
| Vibe R2 `retry` half | REFUTED | `request-drain.ts:604-652,745-760` |
| R2 drain exit 1 | CONFIRMED | `bots.cjs:962-978`, `bots-run-auto.yaml:58` |
| R3 success template | CONFIRMED | `bots-run-presentation.txt:70-92` |
| R4 answer scope flags | CONFIRMED | `bots-run-auto.yaml:31-34,53`, `bots.cjs:74-81` |
| R5 create id check | CONFIRMED | `bots-create-auto.yaml:31,40-44` |
| R6 post-commit silence and marker loss | CONFIRMED | `post-commit:135-158`, `request-queue.ts:196-230` |
| R7 Esc drops typed answer | CONFIRMED | `overlay.rs:50-95`, `lists.rs:325-345` |
| R8 `channel listen` and invariant | CONFIRMED (listen), PARTIAL (setup) | `bots-run-auto.yaml:22,36-40,55` |
| R9 unowned verbs | CONFIRMED (absence) | `run.md:13`, grep of `.skilled/commands/bots/` |
| R10 `done/` unbounded | CONFIRMED | `repo-config.ts:28-40`, `request-queue.ts:583-585`, deletion grep |
| R11 router keywords and anchors | CONFIRMED | `ROUTER.md`, `hub-router.json`, `ARCHITECTURE.md:82`, `bots.cjs:3726-3734,3909-3915` |
| R12 in-flight answer drawn waiting | CONFIRMED | `attention.rs:41-63`, `inbox_row.rs:52-54`, `inbox.rs:168-181` |
| R13 quarantined cause | PARTIAL | `bots.cjs:1580-1588`, `parse.rs:145-153`, `request-drain.ts:755-760` |
| O4 version gate | CODE CONFIRMED, consequence unverified | `parse.rs:128-142` |
| Luna `/bots:run` "result path sound" | PARTIAL CONFLICT, superseded by R2 and R3 | Luna checked exits 5 and 6 only |

## Convergence Report

- Stop reason: maxIterationsReached in all three lineages (`stopPolicy: max-iterations`).
- Total iterations: 30 (Luna 12, OpenCode 9, Vibe 9).
- Questions answered: 12 of 14 in the merged registry. The 2 still open are the scheduler-overlap and quarantine-recovery nodes.
- Last 3 iteration summaries: Luna 10, scheduler parity (no change). Luna 11, in-flight answer drawn waiting (R12). Luna 12, `/bots:run` exits 5 and 6 sound.
- Convergence threshold: 0.05, telemetry only under the stop policy. Merged convergence score 0.75.
- Divergence summary: no divergent pivots recorded.
