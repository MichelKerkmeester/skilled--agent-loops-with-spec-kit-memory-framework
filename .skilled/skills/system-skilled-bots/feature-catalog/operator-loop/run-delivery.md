---
title: "Run delivery"
description: "Announces each run's outcome to its declared targets at most once, after the terminal record is written."
trigger_phrases:
  - "run delivery"
  - "bot delivery targets"
  - "bot desktop notice"
  - "delivery at most once"
version: 1.0.3.0
---

# Run delivery

## 1. OVERVIEW

Announces each run's outcome to its declared targets at most once, after the terminal record is written.

An unattended run that fails is silent until someone reads the state root, so every run tells its declared targets what happened. A failed run tells them only on the first failure in a row, because a streak of the same failure is one thing to report, and a local-only bot's first failure lands in the inbox instead. A duplicate notice costs more than a lost one, so a send whose result is uncertain is never retried.

---

## 2. HOW IT WORKS

A bot with `delivery: local-only` sends nothing to a channel and its first failure in a row lands in the inbox as a `failure-notice` item. Otherwise its targets receive the notice. A failed run uses the separate failure targets when the definition names them. A failed run tells its declared targets on the first failure in a row. Later failures of the same streak send nothing except the failure that reaches `fatigueThreshold`, which still sends its stop notice as the runtime disables the bot. A success or `bots enable` starts a new streak. If the first notice failed to send, the next failure sends again. A refusal never counts toward the streak and a classed refusal is never quiet. A refusal that is not a failure (a held lease, a skipped precheck or a disabled bot) tells nobody. A run that parked a question sends a notice for its needs-you item. A target on an unknown channel is recorded `not-attempted` with the evidence `channel-unsupported`.

The shipped channels are `desktop`, `telegram`, `slack`, `signal` and `whatsapp`. `local-only` is a delivery mode that sends nothing, not a channel. Only the desktop channel sends from here, and nothing acknowledges its notice, so it can claim `attempted` and never `delivered`. A chat channel queues its notice on the send queue that `bots channel drain` sends, so a bot can reach a linked chat. A message carries the bot id, run id, outcome, evidence pointers, a kept worktree's path and branch and a parked run's question. It never carries a command line or an environment value, and a body that holds a known secret literal is withheld rather than sent.

A desktop send is claimed before it is made, by creating a claim file exclusively and recording the entry as claimed, so no pass sends the same notice twice. A chat notice is keyed by its run and channel, so one run queues at most one notice per chat channel. An uncertain result is recorded `unknown`. Delivery starts only after the run's terminal record exists and only ever changes the record's delivery entries, so a failed send never changes the run's outcome.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Shared | Target resolution, the failure-streak gate, the failure notice, the desktop sender, message build and claimed delivery |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | Shared | The delivery states each entry records |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Vitest | Target resolution, one notice per failure streak and the threshold notice sent to failure targets |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/worktree-and-delivery/fatigue-stop-notice.md` | Manual playbook | A failure at the fatigue threshold still sends a stop notice to the configured target |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown` | Fixture | A definition with a delivery channel the checker must refuse |

---

## 4. SOURCE METADATA

- Group: Operator loop
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `operator-loop/run-delivery.md`

Related references:
- [needs-you-items.md](needs-you-items.md) - the parked runs whose question a notice carries
- [stop-switches.md](stop-switches.md) - disabled runs that send no notice
