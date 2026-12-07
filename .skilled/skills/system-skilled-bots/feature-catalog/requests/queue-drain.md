---
title: "Queue drain"
description: "Claims every queued request once, runs it and routes the outcome to done, retry or quarantine."
trigger_phrases:
  - "queue drain"
  - "bots drain"
  - "drain the bot queue"
  - "bot request quarantine"
version: 1.0.5.0
---

# Queue drain (bots drain)

## 1. OVERVIEW

Claims every queued request once, runs it and routes the outcome to done, retry or quarantine.

`bots drain` is one pass over the watched inbox, and every request leaves it. The installed drain job runs the same pass whenever the inbox holds something, so a request queued by a commit or an answer runs without the operator starting it.

---

## 2. HOW IT WORKS

### Routing

Each request is claimed by rename and handed to the bot runner. A completed run or a run parked on a question is done. A refusal is quarantined with its cause, because running it again would be refused the same way. The exceptions are `lease-held` and `awaiting-resume-hold`, "not now" refusals that cost no attempt. Each one goes back to the inbox with one more deferral and a `notBefore` 30 seconds out, doubling with each deferral up to 15 minutes, and a chat request waits the same way. The second means an answered question of the same bot still waits for its resume, and it lifts once that resume runs. A request still busy 6 hours after it was enqueued is quarantined as `wait-bound`, and its reason file names the cause and the deferral count, as in `lease-held after 4 deferrals`. A request for a bot whose definition nobody approved, or whose `BOT.md` or `bots/config.json` changed since approval, is quarantined as `definition-unapproved` or `definition-drifted`. A request for a paused bot or for a bot held by an open question is quarantined too, with the reason `held-needs-you` for the hold, and it is not replayed when the pause lifts or the question is answered. A request whose target repository does not match the drain's is quarantined as `target-mismatch`. A request already in `claimed/` when a pass begins is checked against its owner record. The owner record names the drain's pid and when that process started, so a pid a later process reuses does not read as alive. A record with no start time keeps the pid-only rule, and one whose start time cannot be read counts as alive. When the drain that claimed it is gone, when its pid now belongs to a later process or when the claim is older than its five-minute grace, the drain looks for evidence that a run of it started. With none it goes back to the inbox with one more attempt. With some it is quarantined as `claim-orphaned`, unless the bot's `BOT.md` sets `recovery: true`, which runs it again as a recovery at most twice in 24 hours. A dead run's executor child still working in its own group keeps the claim in place until it ends. The CLI prints `bots: <name> was already claimed when this pass began; it is not redispatched`.

### Retry Bound

A run failure counts an attempt and goes back to the inbox until the retry bound, then to quarantine with the reason `retry-bound` and a reason file. Each retry waits first: 30 seconds after the first failure and 60 after the second. A request that came from a chat is never retried, because a second dispatch would answer the conversation twice, so one that would retry is quarantined at once under its own cause and never reaches `retry-bound`. Four failure reasons skip the retry as well and are quarantined at once under their own reason. `postcheck-failed` means the run's work already ran and its check failed, and `stopped-by-operator` means the operator ended the run on purpose. `result-event-unrecorded` means the run already ran and its work is on disk, so a second dispatch would do the work twice. `decision-marker-empty` is the definition's own error and repeats on every attempt. A pass handles only what was in the inbox when it started, so a request retried in this pass waits for the next one. It also peeks at each inbox entry before claiming one, so a request whose `notBefore` has not come is skipped with no line and waits for a later pass. A malformed request is quarantined as `malformed-request`.

### Declared Chain

After a run it dispatched completes, the drain follows a declared workflow. A plain queued run of a workflow's first step starts a chain run named by that run's id, and the drain queues each step whose needs are all complete as a request with source `chain`, while the workflow file still hashes to the digest an operator approved with `bots workflow approve <workflow-id>`. One chain run starts at most 8 steps, the first step included, each step once. A failed or parked run moves nothing on, an edit to the file stops the chain until the operator approves it again, and the drain sets the run record's `workflow` group on every run it queued for a chain. The bot child never queues a step.

### Setup Failures And Backoff

Only a setup fault that would hit every request alike stops the pass: no identity, no usable run folder or `executor-unavailable`, an executor that is not on the PATH the runs get. The claimed request is put back and no attempt is counted, so a broken setup never burns the queue. `bots drain` then exits 1. The installed drain job throttles its fires and backs off with a growing delay after repeated failed passes.

### Output

The pass prints one line per request with its id and outcome (`ran`, `retry`, `deferred`, `quarantined` or `lost-claim`). A request skipped for its `notBefore` prints no line. When requests are left in the watched folder for a later pass, `bots drain` reports the count and exits 1.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Shared | The drain pass and outcome routing |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Shared | Claim, finish, retry, release and quarantine with reason files |
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` | Shared | The workflow reader with its sha256, the chain progress file and its lock, and the step planner |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Shared | The scheduled drain job with throttle and backoff, and the workflow approval |
| `.skilled/bin/bots.cjs` | Handler | The `drain` verb |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts` | Vitest | A queued request runs through the drain |
| `.skilled/skills/system-skilled-bots/runtime/tests/quarantine.vitest.ts` | Vitest | Refusals and holds go to quarantine with a reason |
| `.skilled/skills/system-skilled-bots/runtime/tests/retry.vitest.ts` | Vitest | Failures retry until the bound, a run that already ran or an author error quarantines at once and a missing executor stops the pass without an attempt |
| `.skilled/skills/system-skilled-bots/runtime/tests/busy-wait.vitest.ts` | Vitest | A busy bot defers a request with a growing wait and no attempt, the age bound quarantines it and a failed run still waits and still counts its attempt |
| `.skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts` | Vitest | A request queued behind an answer waits for the resume, then runs |
| `.skilled/skills/system-skilled-bots/runtime/tests/approval.vitest.ts` | Vitest | Unapproved and drifted queued runs are refused |
| `.skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts` | Vitest | Concurrent drains leave exactly one run record joined to each request |
| `.skilled/skills/system-skilled-bots/runtime/tests/pid-reuse.vitest.ts` | Vitest | A claim whose owner pid belongs to a later process reads as orphaned, a sidecar with no start token keeps the pid rule and a fresh claim reads as live |
| `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts` | Vitest | A chain follows an approved workflow step by step, stops on drift, a failed or parked step and the step cap, and survives two drains racing |
| `.skilled/skills/system-skilled-bots/runtime/tests/queue-property.vitest.ts` | Vitest | The queue laws hold over random sequences of enqueue, claim, crash, retry and drain |

---

## 4. SOURCE METADATA

- Group: Requests
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `requests/queue-drain.md`

Related references:
- [request-queue.md](request-queue.md) - the folders and renames the drain moves requests through
- [commit-triggered-requests.md](commit-triggered-requests.md) - a producer whose requests the drain runs
