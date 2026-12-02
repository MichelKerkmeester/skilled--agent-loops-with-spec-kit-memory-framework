---
title: "Needs-you items"
description: "Parks a run that needs a human decision as an item under the user-level state root, and holds the bot's later runs until it is answered or expires."
trigger_phrases:
  - "needs-you items"
  - "bot needs a decision"
  - "parked bot run"
  - "NEEDS-DECISION marker"
version: 1.0.1.0
---

# Needs-you items

## 1. OVERVIEW

Parks a run that needs a human decision as an item under the user-level state root, and holds the bot's later runs until it is answered or expires.

An unattended run that needs a human ends instead of waiting, and no process waits for the answer. The item lives where a run can neither forge nor clear one. `bots inbox` lists open and expired items, and `bots answer` continues the run. A local-only bot's first failure in a row also raises one `failure-notice` item, which tells the operator and waits for no run.

---

## 2. HOW IT WORKS

The prompt tells the child to print a `[NEEDS-DECISION] ` line with its question, optionally followed by `[OPTION] ` lines. When the runner reads that marker in the child's final answer, it writes one item holding the question, the options, the parked prompt and the bound spec folder, then ends the run as `awaiting-decision` with exit 5. A parked worktree is kept for the resumed run. An empty question is an author failure and writes no item. A timeout or budget stop keeps its own class even when the marker was printed first.

An item's state (`open`, `answered` or `expired`) is derived from its fields every time it is read and never stored, so it cannot disagree with them. An item expires after the repository's needs-you expiry, seven days by default. An expired item is listed as expired without being rewritten.

An open decision item holds every later run of its bot, which is refused before dispatch, and a scheduled fire it holds is recorded as held. A review item and a failure notice hold no bot. An item file that does not read also holds the bot unless it still names another bot, and a needs-you folder that cannot be listed holds every bot, because a hold that fails open would let a bot run past a question. The hold lifts once the item is answered or expires.

### Fields

`grants` is one object on the item, naming the action the question asks about and the scope the answer granted. `grants.kind` is the kind of action the question asks about, one of `pay`, `credentials`, `delete`, `send`, `share`, `post` or `other`. The six are tested in that order over the whole question and the first found wins, so a payment that also deletes reads as `pay` and a benign first sentence cannot hide a delete. No kind found reads `other`. A bot may put one `[ACTION: <kind>]` token in its question, and that token is a floor rather than an override: the grant records the stricter of the declared kind and the kind the word lists find, where stricter means earlier in the order, so `[ACTION: other]` on a question naming a delete records `delete`.

`grants.action` is the question clipped to 120 characters, never the answer, so no secret the operator typed reaches the grant. `grants.rung` is the rung of the approval ladder that made the bot ask: `kind` when a kind of action was found and `bot`, the fallback, when none was. The ladder has four rungs in this order and the first answer wins: a kind of action, a rule, auto-review, extra vigilant. Rungs 2 to 4 are not implemented in this phase, because no store supplies them, and are never recorded.

`grants.scope`, `grantedBy` and `grantedAt` are null while the item is open. The answer writes them in the same write as the answer itself, so `grants.scope` always equals `answer.scope`, `grantedBy` equals `answer.by` and `grantedAt` equals `answer.answeredAt`.

An item written before the field existed reads `grants: null` and still lists. Every writer of an item fills it: the needs-you gate, the memory-proposal branch, the fatigue item, the failure notice and the answer.

The item's own `kind` is a different vocabulary, one of `decision`, `memory-proposal`, `skill-proposal` or `failure-notice`, so a reader that means the action says `grants.kind`. A `failure-notice` tells the operator a local-only bot's run failed, holds no bot and is answered only by `dismiss`.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts` | Shared | Item shape, derived state, expiry, listing, the hold rule and the resumed prompt |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Shared | The decision and option markers and their parser |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | Parks the run, writes the item and checks the hold before the lease |
| `.skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts` | Shared | The six action kinds and their word lists, the `[ACTION: <kind>]` floor and the 120-character clip |
| `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts` | Shared | The four rungs, the rungs no store supplies and the `bot` fallback |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/needs-you.vitest.ts` | Vitest | Item validation, state derivation and expiry |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner-parking.vitest.ts` | Vitest | Parking per executor kind, the hold and its release, expired listing |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner-hardening.vitest.ts` | Vitest | Unreadable items and an unlistable folder hold the bot |

---

## 4. SOURCE METADATA

- Group: Operator loop
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `operator-loop/needs-you-items.md`

Related references:
- [needs-you-answer.md](needs-you-answer.md) - how an item is answered and the run continues
- [run-delivery.md](run-delivery.md) - the notice a parked run sends
