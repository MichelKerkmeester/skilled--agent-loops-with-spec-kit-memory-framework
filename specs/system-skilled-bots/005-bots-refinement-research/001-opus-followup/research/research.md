# Skilled Bots Refinement Research: Opus Follow-up

Five-iteration follow-up to `specs/system-skilled-bots/005-bots-refinement-research/research/research.md` (the "prior synthesis"). Executor `cli-claude-code`, model `claude-opus-5-5`, effort medium, stop policy max-iterations. Read only: no bots code, command or doc changed.

---

## 1. Executive Summary

The prior run's picture holds. Its top four recommendations survived a deliberate refutation pass, and its two held decisions (no routine-state lock, no quarantine pruning) were confirmed from a new angle. What this run adds sits in the same place the prior one found its gaps: seams where a mode's contract, a command template and the code read the same outcome differently.

Six new recommendations pass the five-part bar, R14 to R19:

- **R15:** a bot with an `onFailure` channel goes silent on that channel from failure 2 and is switched off at the fatigue threshold with no channel word.
- **R16:** `/bots:run remember` turns a "forget X" request into a new memory fact. The prior run's `VERB_SPECS` comparator cannot catch this class.
- **R14:** `/bots:schedule` drops a preview's fire times and a non-bot job's install output, the same gap as R3.
- **R17 to R19:** `bots status` misses a failing intake job, the quarantine resend procedure exists only in a spec ADR, and the needs-you row hides the notice delivery state.

Of the four lineage-only observations, O1 and O6 are confirmed and promoted, O2 is confirmed for the inbox and partly refuted for the bot row, and O7 stays an observation. R5 is narrowed, not refuted.

## 2. Research Question and Scope

Close the prior synthesis's five open questions, check observations O1, O2, O6 and O7 in code, and try to refute R1 to R5. The scope covers the `system-skilled-bots` skill, its `/bots:*` commands and the `bots-tui` screen, read only. Every recommendation passes five checks:

1. a concrete failure;
2. `path:line` evidence;
3. why the existing guard misses it;
4. the smallest change;
5. a history check against the 001, 003 and 004 decision records.

## 3. Answer Overview

| Item | Verdict | Key evidence |
|---|---|---|
| Q1 scheduled overlap before the lease | Answered, no change | `runner.ts:1278-1299`, `installer.ts:819-829`, `slot-accounting.ts:218` |
| Q2 quarantine recovery path | Answered: by hand, documented only in a spec ADR | `request-queue.ts:681-720`, `001/005 decision-record.md:190-191`, `USER-GUIDE.md:2782` |
| Q3 schedule and status keep CLI output | Status yes, schedule no | `bots-status-presentation.txt:58`, `bots-schedule-presentation.txt:63-72` |
| Q4 pty case overrides the fixture scenario | No as written, yes with one test-only seam | `pty_smoke.rs:219-222,786-798` |
| Q5 fatigue item reaches a channel | No, local inbox only | `routine-state.ts:492-549`, `delivery.ts:179-189` |
| O1 no intake health row | Confirmed, promoted to R17 | `status.ts:615-616`, `installer.ts:163-165` |
| O2 inbox omits notice delivery state | Confirmed for the inbox and needs-you row, partly refuted for the bot row; promoted to R19 | `status.ts:411-423,971,977` |
| O6 chat and remember model one form | Confirmed, promoted to R16 | `bots.cjs:234,286`, `bots-run-auto.yaml:37-39,54-56` |
| O7 scheduling mode `mutatesWorkspace:false` | True as a label, stays an observation | `mode-registry.json:69`, `004 decision-record.md:430,442` |
| R1 to R4 refutation | Stand, no missed guard | `bots.cjs:1567-1574,974-976`, `chat.rs:979-980` |
| R5 refutation | Narrowed: a prose shape guard, no stop rule | `skilled-bot-creation/SKILL.md:49`, `bots-create-auto.yaml:42` |

## 4. Method and Evidence Limits

Each of the five iterations covered one focus area, and each verified cleanly with narrative, route proof and delta. Dispatch times ran 153 to 206 seconds. The orchestrator re-opened the cited lines for every verdict that changes the prior list (section 18). Nothing was executed against bots. Two claims rest on inference:

- **Host single-instance behavior (Q1):** a host test with a run that outlasts its interval would settle it.
- **The schedule template overriding the YAML for non-bot jobs (R14):** the template is the more specific rendering instruction, so the drop is likely.

## 5. Scheduling and Quarantine (Q1, Q2)

**Q1: no unattended overlap is reachable.** The only state a scheduled run writes before its lease is the slot snapshot. `recordScheduledFire` writes it with an atomic replace and no lock [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:215-238].

Only one process per bot can carry the scheduled kind without an operator:

- Each cron bot gets one job, at index 0 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829].
- `recordScheduledFire` refuses any other index [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:218].
- The launchd job is a plain timer job with `RunAtLoad: false` and no `KeepAlive`, and the systemd service is `Type=oneshot` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:224].

Two starts of that one job overlap only if the host starts a job that is still running. That launchd and systemd never do so is inference, because the local man pages do not state it.

The overlaps that remain need an operator, which matches the 004 hold [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714]. The prior run's elimination of a routine-state lock is confirmed.

**Q2: recovery is a hand procedure.** No code moves a request out of `quarantine/`. The only write into the folder is `quarantineRequest`'s move from `claimed/` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:681-695].

The resend procedure exists only in the 001 request-pipeline ADR: re-enqueue by hand, and for a keyed or resume request, first remove its seen marker by hand [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/005-request-pipeline/decision-record.md:190-191]. The shipped guide says only "read the reason, then fix the request or the bot" [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:2782]. This becomes R18.

## 6. Command Result Paths (Q3)

`/bots:status` keeps the CLI output: its success template reports the rows as printed [SOURCE: .skilled/commands/bots/assets/bots-status-presentation.txt:58].

`/bots:schedule` does not, in two ways:

- **Preview:** a preview prints the zone, the cron expression, up to five fire slots and a short-schedule warning [SOURCE: .skilled/bin/bots.cjs:3056-3060]. The success template has no field for any of it [SOURCE: .skilled/commands/bots/assets/bots-schedule-presentation.txt:63-72]. The status row cannot stand in, because it covers only installed, unheld bot schedules [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:815].
- **Non-bot jobs:** for drain, daemon, tunnel and intake jobs, the workflow says to report the verb's own output [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:46]. The template tells the renderer to write `none: this job draws no status line` instead [SOURCE: .skilled/commands/bots/assets/bots-schedule-presentation.txt:69]. Either way, the install's next fire and a `needs-reinstall` check, which still exits 0, go unseen [SOURCE: .skilled/bin/bots.cjs:3013-3015].

This becomes R14.

## 7. Test Harness and Fatigue Delivery (Q4, Q5)

**Q4: no override as written.** Every pty shim bakes `'--fixture-scenario', 'ok'` ahead of the screen's argv [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:219-222]. The launcher takes a plain `fn(&Path, &Path)` shim writer, so a scenario cannot be captured, and each new scenario today costs a whole new writer [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:786-798]. A shim that reads a `scenario` file beside its log would open the seam. That is O11, the cheap path to the prior run's O9.

**Q5: a fatigue item reaches the local inbox only.** `evaluateFatigue` writes the item, the routine state and the `disabled` switch, and sends nothing [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:492-549]. The runner calls it after the terminal record's sends are fixed [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:2137-2163].

The stopping run is quiet on the channel too. A streak above 1 resolves to no target [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:179-189], and the streak passed in is the real count once the first failure was told [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:2127-2130]. An `onFailure` channel therefore hears failure 1 and nothing after, including the stop.

This partly challenges the prior line "Neither stop is silent": the stop is visible locally and silent on the channel. Test `IO-21` declares an `onFailure` target but never asserts what the senders received [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts:231-245]. This becomes R15.

## 8. Status Visibility (O1, O2)

**O1 is confirmed.** `bots status` draws rows only for ids that pass `isBotId` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:615-616], and `isBotId` rejects intake ids [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:163-165]. The intake writes no lease, and its bind failure goes only to the job log [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:392-396].

The concrete failure is a foreign process holding the intake port. The kept-alive job then refuses on every restart while status shows nothing. The installer guards only against ports of other Skilled jobs [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:119-137]. This becomes R17.

**O2 is confirmed for the inbox and the needs-you row, and partly refuted for the bot row.** The bot row prints the last run's `delivery channel:state` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:977]. That view lasts only until the next held fire writes an `awaiting-decision-hold` record, which becomes the bot's last run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1326-1339]. The needs-you row carries only the item, the run and the expiry [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:411-423]. This becomes R19.

## 9. Command Forms and Registry Labels (O6, O7)

**O6 is confirmed.** The CLI's `chat` verb takes list, search, transcript, reset, delete, prune and rename forms, and `remember` takes list and forget [SOURCE: .skilled/bin/bots.cjs:234] [SOURCE: .skilled/bin/bots.cjs:286]. The run route declares one input per verb and runs only `--message` and a plain fact [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:37-39] [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:54-56]. Yet the mode promises to "add, list or forget a fact" [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md:25].

The prior structural comparator cannot catch this. It checks that each declared flag exists in `VERB_SPECS`, and O6 is a CLI form the route never declares, so that test stays green. This becomes R16.

**O7 stays an observation.** `mutatesWorkspace: false` [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:69] compiles to a read-only effect class, yet an install loads a launchd agent. Read literally, though, the checkout is untouched, because the plist and the record live outside it [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:497].

004 ADR-005 settled the same shape on the status route with a doc fix and kept the registry flag [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:442]. No concrete failure was shown, because the mode's confirm-before-install rule still stands. If it is acted on, the fitting change is one doc sentence.

## 10. Refutation Pass on R1 to R5

- **R1 stands.** `bots.cjs:1567-1574` still returns `runFailure`, and `chat.rs:979-980` still restores the draft for any code but 0, 5 and 6.
- **R2 stands.** `bots.cjs:974-976` against `bots-run-auto.yaml:58`.
- **R3 stands.** `bots-run-presentation.txt:74-82` still has no output field.
- **R4 stands.** `bots-run-auto.yaml:33-34` still offers only `item_id` and `answer_text` for answer.
- **R5 is narrowed.** The template path loads the create SKILL.md, whose step 1 states the id shape [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md:49]. That is a prose guard with no stop rule: only the recipe path stops on a bad id [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:42]. The failure is less likely than the prior run implied, but still possible. The fix is unchanged.

## 11. Recommendations

These extend the prior list from R14. They are ranked by severity, then by how likely an unattended or ordinary operator path hits them, then by change size. Each one passed the orchestrator's re-read (section 18).

### R15. Tell the failure targets on the run that trips fatigue

- **Failure:** a bot with `onFailure: [slack:#oncall]` fails ten times in a row. The channel hears failure 1 only, and the bot is switched off with no channel word. Every later fire is a classless `routine-fatigued` refusal that tells nobody.
- **Evidence:** `delivery.ts:179-189`, `runner.ts:2127-2130,2137-2163`, `routine-state.ts:492-549`.
- **Why the guard misses it:** the quiet-streak rule exists to spare the channel on failures 2 to N. It treats the stopping failure like any other repeat, and the fatigue item is written after the record's sends are fixed.
- **Smallest change:** at `runner.ts:2130`, treat a count that reaches `context.config.fatigueThreshold` as untold, so the stopping failure sends its normal failure notice. Add one sender assertion to `IO-21`.
- **History:** partial. 003 REQ-006 asks only that the item be listed in the inbox, and 003 Q010 concerns which records the streak counts. No 001 or 004 entry was found under fatigue wording. The `delivery.ts:156-158` comment reads as if the item is told, which is a contradiction to settle with this fix.

### R16. Refuse the chat and remember forms `/bots:run` does not model

- **Failure:** "/bots:run remember: forget that the deploy day is Friday" appends that sentence to the bot's memory as a new fact. A chat search request goes to the bot as a message.
- **Evidence:** `bots.cjs:234,286` against `bots-run-auto.yaml:37-39,54-56`, and `skilled-bot-execution/SKILL.md:25`.
- **Why the guard misses it:** neither run YAML has a refusal step. The prior `VERB_SPECS` comparator checks only that declared flags exist.
- **Smallest change:** add one step to both run YAMLs, before the chat and remember lines. It stops with STATUS=FAIL on a list, search, transcript, reset, delete, prune, rename or forget request and names the CLI form to run.
- **History:** partial. 004 ADR-005 touched these workflows only for quoting, and no entry choosing one form per verb was found.

### R14. Show the verb output on a successful `/bots:schedule` (extends R3)

- **Failure:** a successful preview shows no fire times. A drain, daemon, tunnel or intake install hides its next fire and a `needs-reinstall` check.
- **Evidence:** `bots.cjs:3007-3014,3056-3060` against `bots-schedule-presentation.txt:63-72`, and the contradiction between `bots-schedule-auto.yaml:46` and `bots-schedule-presentation.txt:69`.
- **Why the guard misses it:** the failure template quotes the output and the success template does not, the same split R3 found. The status row covers installed, unheld bots only (`status.ts:815`).
- **Smallest change:** add `- Output: [the verb's stdout, quoted]` to the schedule success template and point line 69's fallback at it. Fold this into the R3 pass.
- **History:** no 001, 003 or 004 decision covers the schedule result template.

### R17. Report a failing intake job in `bots status`

- **Failure:** a foreign process holds the intake port. The kept-alive job refuses on every restart, webhooks are lost, and `bots status` prints nothing.
- **Evidence:** `status.ts:615-616`, `installer.ts:119-137,163-165`, `event-intake.ts:392-396`.
- **Why the guard misses it:** the row filter drops intake ids, and the intake writes no lease.
- **Smallest change:** push one status note per installed intake check whose status is not `ok`, built from the `installed.checks` already in hand at `status.ts:615`. The note says it reports install state, not liveness. A liveness lease is not earned yet.
- **History:** no 001, 003 or 004 decision covers intake status.

### R18. Put the quarantine resend procedure in the user guide

- **Failure:** a `resume` request is quarantined `retry-bound`. The operator answers again, `bots answer` prints `duplicate`, and the guide offers no way forward.
- **Evidence:** `request-queue.ts:681-720`, `USER-GUIDE.md:2782`, `001/005 decision-record.md:190-191`.
- **Why the guard misses it:** the procedure lives only in a spec ADR.
- **Smallest change:** one paragraph under the drain-line table naming the seen-marker path and the `grep -l <request id>` lookup the ADR gives. A requeue verb is not recommended, because 001 D11 and the at-most-once marker rule stand.
- **History:** 001/005 ADR-002 accepts the cost "until a requeue verb exists" and decides nothing against documenting it.

### R19. Show the notice delivery state on the needs-you row

- **Failure:** a parked question's notice failed to send. Once the next held fire becomes the bot's last run, neither `bots inbox` nor `bots status` shows it.
- **Evidence:** `status.ts:411-423,971,977`, `runner.ts:1326-1339`, `channel-queue.ts:517-539`.
- **Why the guard misses it:** only the bot row reads delivery state, and only for the last run.
- **Smallest change:** add `delivery` to `ItemStatusRow` from `snapshot.deliveries` joined on `item.runId`, and print it on the `status.ts:971` line. Leave the inbox payload alone.
- **History:** the 001 contracts record fixes the delivery-state vocabulary and adds no display rule. No 003 or 004 entry was found.

### Observations

- **O7 (kept):** the scheduling mode's `mutatesWorkspace:false` is true for the checkout and false for host state. If acted on, a one-sentence doc fix fits 004 ADR-005.
- **O11 (new, test-only):** have `write_shim` read a `scenario` file beside its log, falling back to `ok`, so one pty case can pin a drawn failure state (the prior run's O9). It fails part 5 of the bar, because no decision record was searched for pty-harness choices.
- **O12 (new):** the `/bots:status` read writes `bots: read failed: routine state <bot>` to stderr [SOURCE: .skilled/bin/bots.cjs:3490]. Whether it still exits 0, and so drops that line from "rows as printed", was not traced.

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| A lock before the scheduled lease | No unattended overlap: one job per bot, serialized by the host | `installer.ts:819-829`, `slot-accounting.ts:218` | 1 |
| A requeue verb | 001 D11 and the at-most-once marker rule stand; a guide paragraph is enough | `001/005 decision-record.md:190-191` | 1 |
| Quarantine pruning | The hand procedure is the only recovery, so a cap deletes the only copy | `request-queue.ts:681-720` | 1 |
| Treating the status row as the preview result | It covers installed, unheld schedules only | `status.ts:815` | 2 |
| An environment or post-verb override of the fixture scenario | The fixture reads neither | `fixtures/bots:73-90`, `fixtures/README.md:40` | 3 |
| A background sweeper that tells open needs-you items | Larger than R15, and no reader of items sends today | `listNeedsYouItems` callers | 3 |
| An intake liveness lease | R17's install-state note covers the shown failure | `event-intake.ts:392-396` | 4 |
| The inbox as a counterexample to O2 | Its `deliver` hits in the screen are message passing, not delivery state | `update/reads.rs` | 4 |
| Flipping the scheduling mode's `mutatesWorkspace` | Moves its routing effect class and calibration bucket; 004 ADR-005 chose docs | `calibration-corpus.cjs:146`, `004 decision-record.md:442` | 5 |
| Treating the `VERB_SPECS` comparator as covering O6 | It checks that declared flags exist, not that the CLI's forms are reachable | `bots-run-auto.yaml:37-56` | 5 |

## Divergence Map

No pivots ran and no direction saturated. Each of the five iterations answered its own strategy question, five of five in total. The registry records no remaining frontier. One question is carried forward: whether the one-form-per-verb shape was chosen in a decision record under wording this run's search did not use.

## 12. Open Questions

1. Does the `:auto` schedule YAML honor the confirm-before-install rule? If not, O7 gains a concrete failure.
2. Was one form per verb chosen in a 001, 003 or 004 decision under other wording? The search behind R16's history check was bound to its vocabulary.
3. Do launchd and systemd ever start a timer job that is still running? A host test with a run that outlasts its interval would settle Q1's inference.
4. Does the status read still exit 0 after a stderr `read failed` line (O12)?

## 13. Decision Record Alignment

Nothing here reopens a decision:

- **R15** adds a send on the stopping failure. REQ-006's inbox listing stands, and so does the quiet-streak rule for failures 2 to N-1.
- **R16** keeps the 001/008 route-per-mode shape and adds no mode.
- **R18** documents the cost 001/005 ADR-002 already accepts.
- **O7** follows 004 ADR-005's docs-first choice.

## 14. Implementation Order and Observable Checks

1. **R15.** With `fatigueThreshold: 2`, `IO-21` asserts that the second failure reached the `onFailure` stub sender.
2. **R16.** "/bots:run remember: forget X" stops with STATUS=FAIL naming `bots remember --forget`.
3. **R14,** in the same pass as R3. `/bots:schedule preview <bot>` shows its five fire times.
4. **R17.** With a foreign listener on the intake port, `bots status` prints one intake note.
5. **R18 and R19** as one docs-and-status pass.

## 15. Evidence Boundaries

Every recommendation's code anchors were re-opened by the orchestrator. Three claims stay at inference:

- host single-instance behavior;
- the schedule template overriding the YAML for non-bot jobs;
- the status read's exit code (O12).

Nothing was run against a live bot, scheduler or channel.

## 16. Workflow and Scope Notes

The `/deep:research` workflow refuses `--extend` on a fan-out run, so this run lives in child phase `001-opus-followup` by the operator's choice.

The first dispatch of iteration 1 was refused by the recursion guard's ancestry layer, because the orchestrator runs inside Claude Code. It was redispatched once with `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1`, the documented operator switch for an intentional host-session dispatch (`deep-research/references/protocol/loop-protocol.md:315`). The switch relaxes only the ancestry and env layers. The refused attempt left one `dispatch_failure` row in the state log.

The run also departs from the workflow defaults in three ways:

- **Timeout:** the executor timeout was set to 1800 seconds instead of the default 900.
- **Duration budget:** `maxDurationMinutes` was set to 240 instead of the default 120.
- **Leaf cleanup:** iteration 2's leaf deleted its own temp event file under `/tmp`, which it recorded as a scope violation. No repository file was touched.

## 17. References

- Prior synthesis: `specs/system-skilled-bots/005-bots-refinement-research/research/research.md`
- Iterations: `research/iterations/iteration-001.md` to `iteration-005.md`
- Registry and resource map: `research/findings-registry.json`, `research/resource-map.md`

## 18. Orchestrator Verification

| Claim | File opened | Result |
|---|---|---|
| R15: stopping failure is quiet, fatigue item sends nothing | `delivery.ts:150-190`, `runner.ts:2120-2165`, `routine-state.ts:492-549` | Confirmed: `quiet` for streak > 1; `evaluateFatigue` runs after `writeTerminal` and calls only `writeNeedsYouItem` and `setSwitch`; no fatigue reference in the channel-queue or delivery send paths |
| R15: `IO-21` never asserts senders | `delivery.vitest.ts:231-245` | Confirmed |
| R16: route models one form per verb | `bots-run-auto.yaml` chat and remember lines, `bots.cjs:234`, `skilled-bot-execution/SKILL.md:25` | Confirmed: `REMEMBER_OPTIONS` includes `list` and `forget`; the route runs `remember '{fact}'` only |
| R14: preview output and non-bot install output dropped | `bots-schedule-presentation.txt:60-82`, `bots-schedule-auto.yaml:46`, `bots.cjs:3005-3016,3050-3061`, `status.ts:813-817` | Confirmed, including the YAML and template contradiction |
| R17: intake ids get no row | `status.ts:610-630`, `installer.ts:160-166` | Confirmed |
| R18: no resend procedure in the guide | `USER-GUIDE.md` quarantine hits, `001/005 decision-record.md:186-191` | Confirmed: guide rows name reasons only; ADR names the hand procedure |
| R19: needs-you row has no delivery field | `status.ts:408-424,968-978` | Confirmed |
| O11: shims bake the scenario | `pty_smoke.rs:217-223,786-790`, three `fixture-scenario` hits | Confirmed |
| R5 narrowed | `bots-create-auto.yaml:38-44`, `skilled-bot-creation/SKILL.md:49-51` | Confirmed: shape stated on the template path, stop rule on the recipe path only |

## Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 5 / 5
- Remaining questions: 0
- Last 3 iteration summaries: run 3: pty scenario override and fatigue delivery (0.83); run 4: O1 and O2 in code (0.90); run 5: O6, O7 and the R1 to R5 refutation (0.81)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
