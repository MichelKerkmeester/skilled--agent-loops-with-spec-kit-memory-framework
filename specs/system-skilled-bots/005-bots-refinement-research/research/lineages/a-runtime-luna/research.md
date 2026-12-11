# System-Skilled-Bots Refinement Research

Generated 2026-12-09 23:05 UTC (2026-12-10 00:05 CET) from the twelve repository-only iterations in the `a-runtime-luna` lineage.

## 1. Executive Summary

Five recommendations meet the packet's evidence bar. The highest-impact gaps are operator visibility when a scheduled event listener cannot start and when the post-commit hook fails to enqueue a request. Three further changes expose existing delivery state, bound completed-request storage and make the Rust inbox accurately represent an answer that is still being submitted.

The review did not prove that launchd or systemd can overlap the same scheduled service before the bot lease is acquired. It found no safe quarantine deletion policy and no reason to change the shipped at-most-once queue behavior or documented systemd mappings. Those directions remain observations or open questions.

## 2. Research Question and Scope

The question was where the bot runtime, queue and drain, launchd and systemd scheduling, event intake, bots CLI, four `/bots` commands and Rust terminal screen/chat need refinement, using repository evidence only. The recommendation bar required a concrete failure, `path:line` evidence, why the current design is insufficient, the smallest change and a decision-record check.

This synthesis covers state and queue writes, post-commit intake, needs-you delivery, scheduler mappings, the Rust inbox/chat state and the `/bots:run` result path. The four-command review was bounded to `/bots:run`; `/bots:create`, `/bots:schedule` and `/bots:status` did not receive a separate end-to-end pass.

## 3. Answer Overview

The strongest current gaps are in operator-facing status. A failed intake listener leaves a refusal in its scheduler log but no intake health entry in `bots status`. A post-commit enqueue refusal is returned by the queue and hidden by the hook. A needs-you item shows no delivery state tied to its originating run. In the Rust inbox, a submitted answer can still appear as waiting for the operator.

The queue also retains every completed request record under `done/` without a retention bound. By contrast, quarantine can contain work that may still be recoverable, so a blind cap is not supported. The checked `/bots:run` contract already distinguishes exit 5 and 6 and offers next steps, so this pass recommends no change there.

## 4. Method and Evidence Limits

The iterations traced repository code from writers through callers and read surfaces, checked decision records and consulted repository tests as evidence of intended behavior. Tests, builds, live bots and host schedulers were not run. No external sources were used.

Findings below separate demonstrated code paths from unproven host behavior. Where an operational effect is inferred, the text labels it as an inference. The synthesis uses the iteration files and final reducer registry; a resource map was emitted inside this lineage, but the config says no resource map was present at initialization, so it is not cited as an input.

## 5. Queue, Drain and State

Routine state, run records and slot snapshots use temp-file replacement, but there is no shared lock around their read-modify-write helpers. Scheduled slot accounting precedes the per-bot lease. The repository does not show two unattended scheduler starts reaching this window, so a lock recommendation is unsupported. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:172,214`; `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:231`; `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278,1394`]

The queue records its source and target identity. A resume request can still share a key with a request from another source, and a drain runs under the checkout that drains it. Both behaviors are held questions from 004, and the reviewed evidence does not establish a new harmful result. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:146-164,253-270`; `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:587-599,708-727`; `.skilled/bin/bots.cjs:451-459`; `specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:150-151,185`]

## 6. Trigger and Intake Failures

The post-commit path can fail to create a request while the hook redirects both CLI streams to `/dev/null` and ends the enqueue leg with `|| true`. The failure is recoverable from the queue result and manual triage instructions, but the hook hides it at the moment it occurs. [SOURCE: `.skilled/scripts/git-hooks/post-commit:151-155`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-210`; `.skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md:104-108`]

A scheduled event intake that cannot bind its port exits with a named refusal, and both scheduler backends route its output to an identity-local log. The primary status view includes bot rows and configured chat listener health, but no event-intake health row. An operator must find and read the log to distinguish an installed listener that is failing from an intake that is absent. The code confirms failure before request acceptance; whether a provider retries was not established here. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:392-395`; `.skilled/bin/bots.cjs:2719-2730`; `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1271,1310-1323`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:613-629`; `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts:929-963`]

## 7. Scheduling

Cron starts for one bot are merged into one launchd job and one systemd service/timer pair. This narrows the possible slot race but does not prove that a scheduler cannot overlap two invocations. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829,1339-1351,1484-1486`; `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:248-270`]

The renderers and tests intentionally encode host differences: systemd calendar catch-up uses `Persistent=true`, interval timers omit persistence, kept-alive listeners map to `Restart=always` with `RestartSec`, and day/weekday OR behavior uses separate `OnCalendar` entries. Disabled first installs also leave no unit. Repository tests pin these mappings, but do not prove behavior on a live host. No parity change is recommended. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,169-180,217-266`; `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398,425-435,441-475`; `.skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-239`; `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:322-376,1795-1812`]

## 8. Delivery and Needs-You Notices

The channel queue retains `queued`, `unknown` and terminal send outcomes and can write them back to the originating run record. `bots status` shows delivery on the bot's last run, while the needs-you inbox row and inbox JSON omit the delivery result for the item's originating run. An operator following the status link to the item cannot see whether its notice is queued, uncertain or failed. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:408-431`; `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:504-537`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:319-331,411-423,964-978`; `.skilled/bin/bots.cjs:3098-3124`]

## 9. Rust Screen and Chat

The Chat attention counter excludes items in `pending_answers`. The inbox grouping and row renderer use `is_open`, which checks the stored item state and local answered marks but does not check `pending_answers`. While a submitted answer is in flight, Chat stops counting the item as waiting but the inbox can still place it under “Waiting for you” and draw the needs-you mark. The overlay marks the answer as `Sending` and prevents a duplicate submission, so this is a display mismatch rather than evidence that the write failed. [SOURCE: `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:92-95,254-263`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:41-63`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs:168-181`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111`]

## 10. `/bots` Command Review

The `/bots:run` router delegates visible wording to its presentation contract. The workflow maps CLI exit codes, the result display prints the code and meaning, failures quote CLI output, and exits 5 and 6 each have a different next step. This review found no result-path failure that supports a new recommendation. It does not establish that the other three commands or every runtime execution path are failure-free. [SOURCE: `.skilled/commands/bots/run.md:38-73`; `.skilled/commands/bots/assets/bots-run-presentation.txt:70-102`; `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75-90`; `.skilled/bin/bots.cjs:204-209`]

## 11. Recommendations

Rank reflects the breadth of operator impact, then the time before the failure becomes visible.

### 1. Add a dedicated event-intake health entry to `bots status`

- **Concrete failure:** An installed event listener can fail to bind and exit before it accepts requests. Its refusal lands in a job log, while the status projection emits bot rows and configured chat-listener rows only.
- **Evidence:** `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:392-395`; `.skilled/bin/bots.cjs:2719-2730`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:613-629`; `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:158-165`.
- **Why the design is insufficient:** The log preserves diagnostic text but the primary status command does not show that the intake service is installed and unhealthy.
- **Smallest change:** Add a separate intake-service status entry keyed by provider, using the existing installed-job/read-back information and showing the existing log path. Keep it out of bot rows.
- **Decision check:** 004 cycle 03 corrected `/bots:schedule` so it does not invent a status row for jobs that draw none (`specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:90`). A distinct non-bot intake section keeps that correction intact and does not change scheduler installation behavior.

### 2. Warn on post-commit enqueue refusal while keeping commits non-blocking

- **Concrete failure:** An opted-in commit can produce no request when enqueue fails; the hook discards stdout/stderr and masks the exit with `|| true`.
- **Evidence:** `.skilled/scripts/git-hooks/post-commit:151-155`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-210`; `.skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md:104-108`.
- **Why the design is insufficient:** The queue returns a named refusal, but the hook hides it, so a missed trigger is discovered only through later inspection.
- **Smallest change:** Capture the enqueue result and print one concise stderr warning on failure while preserving the hook's successful exit.
- **Decision check:** 004 cycle 04 still lists the commit-trigger check that ignores the hook among held work (`specs/system-skilled-bots/004-continuous-improvement/cycles.md:23`). 004 cycle 06 made the queue return `enqueue-write-failed` (`specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714`); this recommendation exposes that existing refusal and keeps commits non-blocking.

### 3. Show each needs-you item's originating delivery state in the inbox

- **Concrete failure:** A queued, uncertain (`unknown`) or failed chat notice can be stored against a run while the needs-you item and inbox JSON omit that state.
- **Evidence:** `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:408-431`; `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:504-537`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:319-331,411-423,964-978`; `.skilled/bin/bots.cjs:3098-3124`.
- **Why the design is insufficient:** The status row describes the bot's last run, not necessarily the run that created the selected item, and the item itself does not carry the existing result.
- **Smallest change:** Attach the originating run's stored delivery states to each inbox item in text and JSON, keyed by its run id.
- **Decision check:** 004 ADR-008 keeps the at-most-once delivery/queue decisions (`specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-716`). This is a read-surface change only; it does not retry or resend notices.

### 4. Bound completed request records in the existing retention pass

- **Concrete failure:** Every completed request remains as a prompt-bearing JSON file in `done/`, and the current retention pass does not delete that folder. Each completion therefore adds permanent state-root storage.
- **Evidence:** `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:55-68`; `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:583-587`; `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:770-778`; `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:31-39,94-101`; `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:538-548,586-594`; `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:958-986`.
- **Why the design is insufficient:** The retention config bounds other stores, but completed request files accumulate with run count; clearing a conversation scrubs prompts without removing the files. Disk growth is deterministic even though this review did not measure exhaustion.
- **Smallest change:** Add a per-identity completed-request count bound to the existing retention config and remove the oldest `done/` records in the existing retention pass.
- **Decision check:** 004 cycle 06 moves a completed chain before the request enters `done/` (`specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714`). It does not define a retention policy. Keep quarantine and timestamp-free seen markers outside this change because their safe deletion points remain unproved.

### 5. Represent an answer in flight as `Sending` in the Rust inbox

- **Concrete failure:** While `pending_answers` contains an item, Chat excludes it from its waiting count but the inbox still groups and marks it as needing the operator.
- **Evidence:** `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:254-263`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:41-63`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs:168-181`; `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111`.
- **Why the design is insufficient:** The inbox uses an open-item predicate that omits the pending-answer state even though another attention surface already recognizes it.
- **Smallest change:** Add pending-answer handling to inbox grouping and row rendering, show a neutral `Sending` state and suppress the needs-you mark until the reply resolves. Return to the answerable state if the write is refused.
- **Decision check:** This changes only the inbox item's transient presentation. It does not alter the 003 ratified chat status/fast-tick behavior (`specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:150`) or the 004 answer/queue semantics (`specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714`).

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| Add a blanket lock to routine state, run records or slot snapshots | Atomic replacement protects file integrity, and no repository evidence proves unattended same-job scheduler overlap. 004 held the lock change. | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299,1408-1428`; `specs/system-skilled-bots/004-continuous-improvement/decision-record.md:714` | 1, 7 |
| Change resume keys or cross-checkout drain ownership | Both remain held 004 questions; current evidence does not establish a harmful new result. | `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:146-164,253-270`; `specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:150-151,185` | 3 |
| Send a separate alert for every scheduled slot held by one needs-you item | The open item and run history expose the blocker locally; repeated alerts add no new information. | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1326-1339,516-535`; `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:406,411-423,979-985`; `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:159-165,326-338` | 4 |
| Blindly cap or prune quarantine, or prune timestamp-free seen markers | Quarantine may still be recoverable, and seen markers are the replay defense for sources without timestamps. The 004 at-most-once decision holds. | `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:681-730,334-378`; `specs/system-skilled-bots/004-continuous-improvement/decision-record.md:701-716` | 5 |
| Make systemd mirror every launchd catch-up or interval behavior | The differences are documented and pinned by repository tests; no failure evidence contradicts them. | `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,217-266`; `.skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-239` | 10 |
| Add another `/bots:run` message for exit 5 or 6 | Existing output distinguishes both exits and names the relevant next step. | `.skilled/commands/bots/assets/bots-run-presentation.txt:70-102`; `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:75-90` | 12 |

## Divergence Map

No pivot was started, completed, failed or overridden. The frontier registry marks the two depth-one parent nodes exhausted by budget, two depth-two nodes answered and two still open. The open nodes are the same-job scheduler-overlap question and safe quarantine recovery/pruning. The lineages' later TUI and slash-command checks add findings but did not create frontier nodes. [SOURCE: `findings-registry.json`]

## 12. Open Questions

1. Can repository evidence reproduce two unattended starts of the same scheduled service before either acquires the bot lease? Until then, the slot snapshot race remains unproven.
2. What operator-supported recovery path exists for a quarantined request, and what evidence makes a deletion point safe? Do not add a quarantine cap before this is answered.
3. Do the `/bots:create`, `/bots:schedule` and `/bots:status` result paths preserve their CLI outcomes with the same clarity as `/bots:run`? They were outside the last iteration's bounded review.
4. Do supported host schedulers behave exactly as the renderer and repository tests specify? This research used no live hosts.
5. Does a fatigue needs-you item reach each configured channel, or only the local inbox? Iteration 2 established the local item path, not channel delivery.

## 13. Decision Record Alignment

The synthesis does not reopen the 004 held resume-key collision, identity-wide cross-checkout drain, routine/state locking, marker-after-failed-rename or quarantine behavior. The 004 cycle 06 queue changes remain in force. The new warning recommendation surfaces a failure result already named by the CLI without changing the commit's non-blocking exit. The intake recommendation adds a separate service health entry and preserves the 004 schedule-command correction not to claim a status row that does not exist. The TUI recommendation changes a transient row state only. No 001 decision is overturned.

## 14. Implementation Order and Observable Checks

1. Surface intake service state and its existing log path in `bots status`, without classifying the service as a bot.
2. Print a post-commit enqueue warning on failure while preserving a successful hook exit.
3. Attach the delivery result to the corresponding needs-you item in text and JSON.
4. Add a per-identity retention bound for completed request files only.
5. Render a pending answer as `Sending` in the Rust inbox until the answer result arrives.

Each change should be checked against its stated observable outcome and the cited call path. This synthesis did not run tests or modify application code.

## 15. Evidence Boundaries

All findings come from repository code, records and test source. Tests were read but not executed. No live bots, launchd service or systemd unit was run. Provider retry behavior after intake failure is unknown. A post-marker rename failure leaves an at-most-once marker without an inbox request, but that behavior is held by 004 and is not changed here. The completed archive's growth is demonstrated by the write and retention paths; actual disk exhaustion was not measured.

## 16. Workflow and Scope Notes

The final synthesis was compiled from the twelve iteration files because no lineage `research.md` existed during the loop, despite `progressiveSynthesis: true`. The output is lineage-local. The resource map was emitted inside this lineage because the config enabled emission, but `resource_map_present` was false at initialization, so the synthesis does not cite it as prior evidence.

Parent `spec.md` write-back, parent strict validation, continuity generation, git staging and any external status-ledger write were skipped because the dispatch confines writes and tools to this lineage. No application files were changed.

## 17. References

- Iteration evidence: `iterations/iteration-001.md` through `iterations/iteration-012.md`.
- Lineage state and reducer outputs: `deep-research-state.jsonl`, `findings-registry.json`, `deep-research-strategy.md`, `deep-research-dashboard.md`.
- Packet research plan: `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md`.
- 001 decision record: `specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md`.
- 003 decision record: `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`.
- 004 decision record, cycles and implementation summary: `specs/system-skilled-bots/004-continuous-improvement/decision-record.md`, `cycles.md` and `implementation-summary.md`.

## Convergence Report

- Stop reason: `maxIterationsReached`.
- Total iterations: 12.
- Key questions answered: 4 / 6.
- Remaining key questions: 2, the scheduler-overlap question and the quarantine-recovery/pruning question.
- Last 3 iteration summaries: run 10 compared documented systemd semantics with launchd (newInfoRatio 0.50); run 11 found the Rust inbox pending-answer mismatch (0.50); run 12 found `/bots:run` already distinguishes exit 5 and exit 6 (0.50).
- Convergence threshold: 0.05.
- Divergence summary: no pivots; two frontier nodes remain open.
- The graph returned `STOP_BLOCKED` with a score of 0.493 because its source-diversity guard was 0.67 against 1.5 and four graph questions had no coverage edges. The configured max-iterations stop policy allowed the run to reach its cap. This is not a claim that the topic converged.
