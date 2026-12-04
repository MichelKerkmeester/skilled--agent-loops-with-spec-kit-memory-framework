---
title: "Queue drain"
description: "Claims every queued request once, runs it and routes the outcome to done, retry or quarantine."
trigger_phrases:
  - "queue drain"
  - "bots drain"
  - "drain the bot queue"
  - "bot request quarantine"
version: 1.0.3.0
---

# Queue drain (bots drain)

## 1. OVERVIEW

Claims every queued request once, runs it and routes the outcome to done, retry or quarantine.

`bots drain` is one pass over the watched inbox, and every request leaves it. The installed drain job runs the same pass whenever the inbox holds something, so a request queued by a commit or an answer runs without the operator starting it.

---

## 2. HOW IT WORKS

### Routing

Each request is claimed by rename and handed to the bot runner. A completed run or a run parked on a question is done. A refusal is quarantined with its cause, because running it again would be refused the same way. The exceptions are `lease-held` and `awaiting-resume-hold`, "not now" refusals that count an attempt and go back to the inbox until the retry bound, unless the request came from a chat, which is never retried. The second means an answered question of the same bot still waits for its resume, and it lifts once that resume runs. A request for a bot whose definition nobody approved, or whose `BOT.md` or `bots/config.json` changed since approval, is quarantined as `definition-unapproved` or `definition-drifted`. A request for a paused bot or for a bot held by an open question is quarantined too, with the reason `held-needs-you` for the hold, and it is not replayed when the pause lifts or the question is answered. A request whose target repository does not match the drain's is quarantined as `target-mismatch`. A request already in `claimed/` when a pass begins is checked against its owner record. When the drain that claimed it is gone or the claim is older than its five-minute grace, the request is quarantined as `claim-orphaned` and never redispatched, and the CLI prints `bots: <name> was already claimed when this pass began; it is not redispatched`.

### Retry Bound

A run failure goes back to the inbox until the retry bound, then to quarantine with the reason `retry-bound` and a reason file. A request that came from a chat is never retried, because a second dispatch would answer the conversation twice, so one that would retry is quarantined at once under its own cause and never reaches `retry-bound`. Two failure reasons skip the retry as well and are quarantined at once under their own reason. `result-event-unrecorded` means the run already ran and its work is on disk, so a second dispatch would do the work twice. `decision-marker-empty` is the definition's own error and repeats on every attempt. A pass handles only what was in the inbox when it started, so a request retried in this pass waits for the next one. A malformed request is quarantined as `malformed-request`.

### Declared Chain

After a run it dispatched completes, the drain follows a declared workflow. A plain queued run of a workflow's first step starts a chain run named by that run's id, and the drain queues each step whose needs are all complete as a request with source `chain`, while the workflow file still hashes to the digest an operator approved with `bots workflow approve <workflow-id>`. One chain run starts at most 8 steps, the first step included, each step once. A failed or parked run moves nothing on, an edit to the file stops the chain until the operator approves it again, and the drain sets the run record's `workflow` group on every run it queued for a chain. The bot child never queues a step.

### Setup Failures And Backoff

Only a setup fault that would hit every request alike stops the pass: no identity, no usable run folder or `executor-unavailable`, an executor that is not on the PATH the runs get. The claimed request is put back and no attempt is counted, so a broken setup never burns the queue. `bots drain` then exits 1. The installed drain job throttles its fires and backs off with a growing delay after repeated failed passes.

### Output

The pass prints one line per request with its id and outcome (`ran`, `retry`, `quarantined` or `lost-claim`).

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
| `.skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts` | Vitest | A request queued behind an answer waits for the resume, then runs |
| `.skilled/skills/system-skilled-bots/runtime/tests/approval.vitest.ts` | Vitest | Unapproved and drifted queued runs are refused |
| `.skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts` | Vitest | Concurrent drains leave exactly one run record joined to each request |
| `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts` | Vitest | A chain follows an approved workflow step by step, stops on drift, a failed or parked step and the step cap, and survives two drains racing |

---

## 4. SOURCE METADATA

- Group: Requests
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `requests/queue-drain.md`

Related references:
- [request-queue.md](request-queue.md) - the folders and renames the drain moves requests through
- [commit-triggered-requests.md](commit-triggered-requests.md) - a producer whose requests the drain runs
