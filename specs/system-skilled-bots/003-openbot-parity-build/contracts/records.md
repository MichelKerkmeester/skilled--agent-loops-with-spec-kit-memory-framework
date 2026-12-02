---
title: "Contract: Durable records of the OpenBot parity build"
description: "One section per record more than one phase reads or writes: a field table with type, null rule, owner phase, landing phase and absent-key default, one literal sample and the schemaVersion rule. Closes with the keys the phase documents left open and the choice taken for each."
trigger_phrases:
  - "parity build records"
  - "needs-you item keys"
  - "run record additions"
  - "routine state file"
  - "secrets index shape"
importance_tier: "important"
contextType: "implementation"
version: 1.0.1.0
---

# Durable records of the OpenBot parity build

Every record below lives under the user-level state root, `${XDG_STATE_HOME:-$HOME/.local/state}/system-skilled-bots`, in the identity folder `encodeURIComponent(identity.toLowerCase())` unless the section says otherwise. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:117-127] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/identity.ts:102-104] A phase that changes a shape here edits this file in the same change (see `README.md`). How a version moves is `versioning.md`. What a `--json` verb prints is `cli-json.md`. Refusal names are `refusals.md`.

Each field table has the same columns:

| Column | Meaning |
|--------|---------|
| Key | The JSON key, dotted for a nested one |
| Type | JSON type, with the value set for an enum |
| Null | Whether `null` is a legal stored value, and when |
| Owner | The phase that fixes the key's meaning |
| Lands | The phase that adds the key to the runtime. `today` means it ships now |
| Absent reads as | What a reader does with a record written before the key existed |

Samples use the screen's one data set: clock `2026-11-25T21:14:04Z`, identity `skilled-scratch/hello`, checkout `/Users/ada/code/hello`, operator `ada`, bots `archive`, `digest`, `hello` and `nightly-report`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/contracts.md, section "1. THE SAMPLE FILES AND THE ONE DATA SET"] Each sample is also a golden file in `fixtures/`.

---

## 1. NEEDS-YOU ITEM

File: `<identity>/needs-you/<item id>.json`, written by temp file and rename. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:183-184] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:327-340] The key list is closed: a key outside `ITEM_KEYS` refuses the whole item as `unknown-key`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:138-158] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:220-221] So every key a phase adds goes into `ITEM_KEYS` and `validateNeedsYouItem` in the same commit as its writer. State (`open`, `answered`, `expired`) is derived on read and never stored. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:309-312]

Thirteen keys ship today. Four phases add six more: 001 lands `kind` as a key, 005 gives `kind` its values and adds three proposal keys, 006 adds `grants` and 010 adds `conversationId`. 009 adds a `kind` value and no key. 002's fatigue item uses today's keys.

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `id` | string, a safe segment | no | today | today | required. Equals `runId` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:226] |
| `runId` | string | no | today | today | required |
| `botId` | string, a bot id or a reserved sentinel (`memory-proposals`, `skill-proposals`) | no | today, sentinels 005 and 009 | today | required |
| `identity` | string, `owner/name` | no | today | today | required |
| `question` | string | no | today | today | required |
| `options` | string array | yes, no options | today | today | required |
| `createdAt` | string, ISO 8601 UTC | no | today | today | required |
| `expiresAt` | string, ISO 8601 UTC, `createdAt` plus `needsYou.expiryDays` | no | today | today | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:319-321] |
| `evidence` | string array | no | today | today | required |
| `prompt` | string, the parked run's exact prompt | no | today | today | required |
| `specFolder` | string | yes, an unbound run | today | today | required |
| `answer` | object, section 2 | yes, until answered | today, `by` and `scope` 001 | today | required |
| `resumeRequestId` | string | yes, until the resume is queued | today | today | required |
| `kind` | string: `decision`, `memory-proposal`, `skill-proposal`, `failure-notice` | yes, read as `decision` | 005 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/spec.md, section "Shared Records"], `failure-notice` 018.004 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock/spec.md, REQ-001] | 001 as a key [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, section "Files to Change"], values 005, 009 and 018.004 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:60] | `decision` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, section "10. OPEN QUESTIONS"] |
| `proposalType` | string: `user`, `general`, `feedback`, `reference` | yes, on every item whose `kind` is not `memory-proposal` | 005 | 005 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-007] | `null` |
| `proposalFact` | string, at most 400 characters | yes, as `proposalType` | 005 | 005 | `null` |
| `proposalBotId` | string, the bot the fact is for | yes, as `proposalType` | 005 | 005 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-009] | `null` |
| `grants` | object, section 3 | yes, an item written before 006 | 006 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/spec.md, section "Shared Records"] | 006 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-001] | `null` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-008] |
| `conversationId` | string, a safe segment | yes, a run that came from no conversation | 010 | 010 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, section "Files to Change", row `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts`] | `null` |

Two reading rules for `kind`, both binding. `bots inbox --json` prints the stored value, so a stored `null` or an absent key prints `null` and the screen draws it as `decision`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-003] Every runtime filter (`holdForBot`, `itemAwaitingResume`, the review seam) reads `null` and absent as `decision`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-009] A `failure-notice` is a review kind that holds no bot and needs no resume: it is raised once for a local-only bot on the first failure in a row with the question `Bot <id> failed with <reason> in run <runId>. Reply dismiss once you have looked.` and takes `dismiss` as its only answer, so an answer queues no run. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:582] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:254-262]

Two keys named `kind` sit in one item and do not share a vocabulary. `kind` is the review kind above. `grants.kind` is the action kind in section 3. A reader that means the action says `grants.kind`. The status report's row `kind` (`bot`, `needs-you`) and the request's `kind` are a third and a fourth vocabulary in other records.

The proposal keys are written only on a `memory-proposal` item. A `skill-proposal` item carries all three as `null` and names its draft in `evidence`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-005]

Sample, today's thirteen keys (`fixtures/needs-you-item.today.json`):

```json
{
  "id": "20261125T211204Z-7c1e9a40",
  "runId": "20261125T211204Z-7c1e9a40",
  "botId": "hello",
  "identity": "skilled-scratch/hello",
  "question": "Ship the release?",
  "options": null,
  "createdAt": "2026-11-25T21:12:04.000Z",
  "expiresAt": "2026-11-26T21:12:04.000Z",
  "evidence": ["/Users/ada/code/hello/.skilled/skills/.state/system-skilled-bots/skilled-scratch%2Fhello/runs/20261125T211204Z-7c1e9a40"],
  "prompt": "Ship the release when the checks pass.",
  "specFolder": null,
  "answer": null,
  "resumeRequestId": null
}
```

The final nineteen-key shape after 010, the same item answered with a denial, is `fixtures/needs-you-item.final.json`. It does not pass today's validator, which is the point of the split.

**schemaVersion rule.** The item carries no version key. See `versioning.md` rule 4.

---

## 2. ANSWER OBJECT

The value of the item's `answer` key. It holds `text` and `answeredAt`, and optionally `by`, `scope`, `surface` and `grantId`, and the validator checks each key that is present. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:64-73] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:233-246]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `text` | string | no | today | today | required |
| `answeredAt` | string, ISO 8601 UTC | no | today | today | required |
| `by` | string, an actor name, compared by exact match after trimming | yes, an answer stored before 001 | 001 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-004] | 001 | `null` |
| `scope` | string: `once`, `deny` | no once written | 001, extended by 006 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-010] | 001 | `once` |
| `surface` | string: `terminal` or `channel:<name>`, `<name>` one of `terminal`, `telegram`, `slack`, `signal`, `whatsapp` | absent, never null | 018.008 | 018.008 | no surface |
| `grantId` | string, the id of the standing grant that answered, `<botId>.<kind>` as section 18 gives it | absent, never null | 018.013 | 018.013 | a person answered |

An answer with no `--scope` records `once`, except a NO (`deny`, `no`, `n` or `reject`, case-insensitive and trimmed), which records `deny` from 006 on. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-005] A NO records `deny` even when `--scope once` is given, and on a claimed review item `reject` forces `deny` while `confirm` forces `once`, so a refusal is never recorded as an approval. An answer's identity is its text and its scope together. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-013]

Every answer records the surface it came from when the caller names one. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:77] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:50-54] `bots answer` at a terminal and the screen's answer both name `terminal`, and each chat transport names `channel:<its name>`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:283] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:93-98] A caller that names a bare `channel` stores no surface, because that value picks the roster check and names no transport. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:284] An answer stored without one reads with no surface key at all, never with `null`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:352-361] A value outside that list makes the item read refuse `item-field-invalid` with detail `answer.surface`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:250-252] A repeat answer from another surface is a duplicate, so the first surface stays. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:440-446]

Only a standing grant writes `grantId`: when a live grant answers a parked question for the operator, the answer reads `approve`, scope `once`, by the operator who gave the grant, and names the grant. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:641] Every answer a person gives leaves the key out. A value that is not a safe name, `null` included, makes the item read refuse `item-field-invalid` with detail `answer.grantId`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:253-254]

Sample:

```json
{ "text": "no", "answeredAt": "2026-11-25T21:13:10.000Z", "by": "ada", "scope": "deny", "surface": "channel:telegram" }
```

**schemaVersion rule.** None of its own. It is part of the item.

---

## 3. GRANT OBJECT

The value of the item's `grants` key. Every item writer fills it from 006 on: the needs-you gate, the answer, the resume stamp, 005's memory-proposal branch, 002's fatigue item and 009's review item. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-004] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-005]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `kind` | string: `pay`, `credentials`, `delete`, `send`, `share`, `post`, `other` | no | 006 | 006 | the whole object is required once present |
| `action` | string, the question clipped to 120 characters | no | 006 | 006 | required |
| `rung` | string: `kind`, `rule`, `auto-review`, `extra-vigilant`, `bot`. Only `kind` and `bot` are returned in 006 | no | 006 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-003] | 006 | required |
| `scope` | string: `once`, `deny` | yes, while the item is open | 006, equal to `answer.scope` and written in the same write | 006 | required |
| `grantedBy` | string, equal to `answer.by` | yes, while open | 006 | 006 | required |
| `grantedAt` | string, ISO 8601 UTC, equal to `answer.answeredAt` | yes, while open | 006 | 006 | required |

Sample, born open:

```json
{ "kind": "post", "action": "Ship the release?", "rung": "kind", "scope": null, "grantedBy": null, "grantedAt": null }
```

The grant's lifecycle (born open, granted, denied, expired with its item) is `answer-seam.md`.

---

## 4. RUN RECORD ADDITIONS

File: `<identity>/records/<runId>.json`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:178-180] The record has a version (`schemaVersion: 1`) and its validator checks the eight field groups and named fields only, so a key it does not know is kept and ignored. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:286] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:318-325] That is why every addition below keeps `schemaVersion` at `1`.

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `actor` | string, an actor name | yes, a record written before 001 | 001 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-005] | 001 | `null`. Top level, see Decisions taken |
| `answeredBy` | string | yes, every run no answer continued | 001 | 001 | `null`. Top level |
| `until` | object `{met}` with `met` a boolean and no other key | absent on a run with no `until_check` | 002 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-004] | 002 | no observation |
| `evidence.branch` | string | yes, only on a detached HEAD or when git does not answer | 004 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/004-computer-exposure/spec.md, REQ-003] | today, 004 widens the fill from worktree runs to every dispatched run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:427-428] | `null` |
| `evidence.worktreePath` | string, absolute | yes, a shared run | today | today | `null` |
| `posture.apps` | string array, the honored server names, `[]` when none declared or when the refusal lands before the apps step | no | 007 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, REQ-004] | 007 | `[]` |
| `posture.secretsUsed` | string array, secret names, never values | no | 008 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-008] | 008 | `[]` |
| `posture.skills` | array of `{name, digest}`, `digest` the SHA-256 hex of the loaded body | no | 009 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-011] | 009 | `[]` |
| `request.grant` | object `{itemId, kind, scope, by}`, plus `grantId` when a standing grant answered the item | absent or `null` on every run that is not a resume of a granted item. `grantId` is absent, never null, when a person answered | 006 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-005], and 018.013 for `grantId` | 006, and 018.013 for `grantId` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1243-1245] | `null`. Name decided below. The validator takes four keys, or five when the fifth is a safe `grantId` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:411-412] |
| `request.eventKey` | string, the idempotency key of the queued request, such as `webhook:evt-1` | yes, every manual, scheduled or resumed run | 018.008 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:101-102] | 018.008 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:452] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:406] | `null` |
| `postRunCauses` | array of `{cause, names, detail}`. `cause` is a post-run cause name from `refusals.md` (`secret-in-output`, `memory-proposal-secret`, `remember-type-invalid`, `remember-fact-too-long`), `names` lists secret names, or the known-secret map key for an environment or dotenv value, and never values, `detail` is a string or `null` | no, `[]` when nothing was found | 005, which lands the field and its three causes [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-011], then 008 for `secret-in-output` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-014], reused by 010 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-014] | 005 | `[]`. Name decided below |
| `delivery[].state` value `unknown` | existing enum value | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-013] | today, `unknown` is already in `DELIVERY_STATES` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:58] | not applicable |
| `delivery[].channel` values `telegram`, `slack`, `signal`, `whatsapp` | string | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-016] | 011, on `DELIVERY_CHANNELS` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:45] | not applicable |
| `workflow` | object `{workflowId, step}`, exactly those two non-empty strings | yes, every run the drain did not queue for a chain | 018.008, set by 011 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts, RunWorkflow] | 018.008 writes `null` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, buildRecord], 011 sets the group [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts, setRunWorkflow] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts, drainQueue] |

A run the drain queued for a chain carries `workflow` `{workflowId, step}`. The drain sets it after the run through `setRunWorkflow`, which rewrites only that group and advances the generation stamp, and the run's `request.eventKey` is the chain key `chain:<workflowId>:<chain run id>:<step>`. One chain run starts at most `CHAIN_STEP_CAP` steps, 8, the first step included, and each step at most once. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts, setRunWorkflow] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts, CHAIN_STEP_CAP]

A refusal record carries the posture the seed held when the refusal was written. A refusal that lands before the apps step records `posture.apps` as `[]`, and a refusal that lands after it records the honored names. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:474] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1361] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:876]

011 adds no state value: an uncertain send writes the `unknown` that already exists. The status index carries `actor`, `branch` and `worktreePath` inside each run row's `summary` JSON, so `SCHEMA_VERSION` stays `'2'`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:55] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-007] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/004-computer-exposure/spec.md, REQ-006] It also carries `durationMinutes`, the run's `budget.measured.elapsedMinutes`, inside the same `summary` JSON, so `SCHEMA_VERSION` stays `'2'`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:92-93] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:314]

Sample of the added keys on one resumed run (`fixtures/run-record.additions.json` holds the full record):

```json
{
  "actor": "ada",
  "answeredBy": "ada",
  "until": { "met": false },
  "posture": { "apps": [], "secretsUsed": ["demo"], "skills": [{ "name": "sk-doc", "digest": "3b1f0c4e9a2d7b6e5f8c1a0d9e4b7c2f6a3d8e1b0c5f9a2e7d4b6c1f8a3e0d5b" }] },
  "request": { "grant": { "itemId": "20261125T211204Z-7c1e9a40", "kind": "post", "scope": "deny", "by": "ada" }, "eventKey": null },
  "workflow": null,
  "postRunCauses": []
}
```

**schemaVersion rule.** Stays `1` for every key in this table. `versioning.md` rule 1.

### Install record addition

File: `<identity>/installs/<key>.json`, where the key is a bot id, `drain` for the queue-drain job, `listen.<channel>` for a channel listener's kept-alive job, `daemon.<channel>` for the Signal daemon's job, `tunnel.<channel>` for the WhatsApp tunnel's job or `intake.<provider>` for an event intake's kept-alive job. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:171-178] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:529-531] Its reader checks `schemaVersion` and the labels and keeps any other key, so an added key needs no version. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:875-886] The record's `agent` key says which of the six it is, `bot`, `drain`, `listen`, `daemon`, `tunnel` or `intake`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:311]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `skillDigests` | object keyed by skill name, each value the SHA-256 hex of the body `bots install` read | no | 009 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-011] | 009 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, section "Files to Change"] | `{}`, so a bot installed before 009 that now names a skill refuses `skill-changed` until it is reinstalled |
| `operator` | string, the installing operator as `resolveActor` gives it with no `--as` | yes, when no actor resolves | 001 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/data-model.md, section "9. RECORD DELTAS THIS PHASE WRITES"] | 001 | `null`, so a scheduled row's `actor` is null |
| `fullAccess` | boolean, `true` only for a bot installed with `--full-access` | no | 001 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-009] | 001 | `false`, so a declared `danger-full-access` is capped at `workspace-write` |
| `port` | integer from 1024 to 65535, the port an intake job's listener binds and its job passes as `--port` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:346] | absent, never null, on every record but an intake job's | 018.010 | 018.010 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1186] | `47800` on an intake record written before the field |
| `team` | string of 1 to 20 digits, the ClickUp team an `intake:clickup` job polls and its job passes as `--team` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:348] | absent, never null, on every record but an `intake:clickup` record whose install named a team | 018.014 | 018.014 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1201] | no team, so the intake polls nothing. An install of `intake:clickup` with no team while a bot holds a poll start refuses `intake-poll-team-invalid` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1207] |
| `schedule.expressions` | array of strings, every cron start of a bot in start order, which its one job fires on merged [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:355] | absent, never null, on a record written before the field and on a record whose `schedule` is null | 018.014 | 018.014 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1478] | the one `schedule.expression`. Status, activity and routines translate the whole list, so a bot with several cron starts shows the earliest merged fire [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:758] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:790] |
| `tunnel` | object `{kind, name}`, `kind` `quick` or `named` and `name` the tunnel's name, present only on `named` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:55] | absent, never null, on every record but a tunnel job's | 018.018 | 018.018 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1475] | no tunnel, so a reinstall of a tunnel record refuses `tunnel-kind-invalid` and names `bots channel setup whatsapp` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1179] |
| `executor.kind` values `signal-cli` and `cloudflared` | string, the one host tool a daemon or tunnel job runs, with `executor.path` the absolute path pinned at install | no on a daemon or tunnel record, and the path is absolute by the install refusal | 018.018 | 018.018 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1271] | a record with no pin reads `executor-missing` in the check [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1832-1833] |

`skill-changed` compares each `posture.skills[].digest` the loader computes against `skillDigests[name]`. The job's environment carries the same operator as `SKILLED_BOTS_OPERATOR`, and the activity read takes a schedule row's `actor` from `operator`. Sample: `{ "operator": "ada", "fullAccess": false, "skillDigests": { "sk-doc": "3b1f0c4e9a2d7b6e5f8c1a0d9e4b7c2f6a3d8e1b0c5f9a2e7d4b6c1f8a3e0d5b" } }`.

A daemon or tunnel job runs one host tool, so its record pins that tool as `signal-cli` or `cloudflared` and a bare `bots schedule install` of either id takes the tool on the installing shell's PATH. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1153-1162] A plain tunnel reinstall keeps the kind its record holds. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1176]

---

## 5. REQUEST RECORD

File: one JSON file per request under `<identity>/requests/<folder>/`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:57] The key list is closed and the drain quarantines a request that does not validate. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:84-98] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:261-262] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:380-386]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| the thirteen keys of `RECORD_KEYS` | unchanged | unchanged | today | today | required |
| `conversationId` | string, a safe segment | yes, a request from no conversation | 010 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-012] | 010, stamped by `answerItem` after the review seam | `null` |

A chat request carries `source: "chat"` and its message `id` as the event id, so a re-sent message is a queue duplicate. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-011]

Sample (`fixtures/request-record.json`):

```json
{
  "schemaVersion": 1,
  "id": "rq-aafe0522ffd550ba61ea1d9bb914aea0",
  "kind": "resume",
  "workflowId": "hello",
  "prompt": "",
  "source": "answer",
  "origin": "needs-you item 20261125T211204Z-7c1e9a40",
  "enqueuedAt": "2026-11-25T21:13:10.000Z",
  "target": { "identity": "skilled-scratch/hello", "path": "/Users/ada/code/hello" },
  "firedSlot": null,
  "idempotencyKey": "20261125T211204Z-7c1e9a40",
  "delivery": null,
  "attempts": 0,
  "conversationId": "hello"
}
```

The sample is what `buildRequest` returns for this answer at `2026-11-25T21:13:10.000Z`, plus 010's key. Without `conversationId` it passes today's `validateRequest`, and with it today's validator refuses `unknown-key`, which is the row `versioning.md` gives 010.

**schemaVersion rule.** Stays `1`. Adding `conversationId` breaks an older runtime's read, which `versioning.md` table row 010 covers.

### Event start in `routine.starts`

An entry of `routine.starts` in a BOT.md, or the bot's `trigger` itself, may be an event start. It is a declaration and not a file of its own: the definition parser reads it, and nothing in this phase writes a request from it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:190]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `kind` | string `event` | no | 018.006 | 018.006 | required |
| `source` | string, one of `EVENT_SOURCES`, today `clickup` | no | 018.006 | 018.006 | refused `routine-event-source-unknown` |
| `events` | array of 1 to 20 event type names, each a letter then letters, digits, `_`, `.`, `:` or `-` | no | 018.006 | 018.006 | refused `trigger-events-invalid` |
| `field` | object `{path, equals}`: a dotted path of one to eight segments and a non-empty string of at most 256 characters | yes | 018.006 | 018.006 | `null`, so every listed event type matches |

A matched event reaches a run only as a request of this section, built by `buildRequest` with the start's `source` as its source and the event's own id as its event id, so the key reads `<source>:<event id>`, such as `clickup:<event id>`. `eventMatchesStart` is the one rule for whether an event matches a start. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:388]

Sample:

```yaml
routine:
  what: review a task once it moves to code review
  starts:
    - {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}
  does: act
```

### Event intake request and the seen marker

One event becomes one request per bot it matches. The request's source is the provider and its idempotency key is `<provider>:<event id>`, which a run record carries as `request.eventKey`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:123] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:222] The event id is `<webhook_id>:<history_items.0.id>` for `clickup`, the `X-GitHub-Delivery` header for `github` and the `Linear-Delivery` header for `linear`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:88] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:112] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:127] Today only `clickup` is an event source a bot may start on, so a `github` or `linear` event is verified and then answered as filtered.

The seen marker under `<identity>/requests/seen/` is named by `eventDigest(workflowId, idempotencyKey)` and holds one JSON object. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:135] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `requestId` | string, the request the event became | no | 018.010 | 018.010 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:152] |
| `source` | string, the request's source | yes, a marker in the old one-line form | 018.010 | 018.010 | `null` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:179] |
| `seenAt` | string, ISO 8601 UTC, the request's `enqueuedAt` | yes, a marker in the old one-line form | 018.010 | 018.010 | `null` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:179] |

A marker in the old one-line form, the request id alone, reads as that request id with `source` `null` and is never pruned. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:179] `retention.seenMarkerDays` in `bots/config.json` is an optional positive whole number that defaults to `null`, which keeps every marker. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:38] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:98] When it is a number, the listener removes, once as it starts, the markers older than that many days of the sources that sign a timestamp, today `linear` only. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:321] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:165] `pruneSeenMarkers` refuses `seen-prune-age-invalid` for an age that is not a positive whole number. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:294]

### The status-entry marker the poll leg shares

A ClickUp status move gets a second seen marker beside the event intake's key, because a poll returns no webhook id and no history item id. Its shared key is `clickup:status:<task_id>:<entered_ms>`, built from the task id and the time the task entered the status in UNIX milliseconds, and its event id is `status:<task_id>:<entered_ms>`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:462] The webhook leg reads `task_id` and `history_items.0.date` of a `taskStatusUpdated` event whose `history_items.0.field` is `status`, creates the marker `eventDigest(<bot id>, <shared key>)` exclusively and only then enqueues under `clickup:<webhook_id>:<history_item_id>`. A marker that already exists answers `duplicate`, and a failed enqueue removes the marker again, so the provider's retry enqueues. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:506] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:515] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:525]

The poll leg reads the task id and `current_status.total_time.since` and enqueues under the shared key, so one status move yields one request and one duplicate in either order. It reconciles only a bot that holds a cron start beside a ClickUp event start, its poll start, and whose cron starts keep the 15-minute floor the checker reads. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:562] The poll schedule logs each bot it leaves out once, as `bots: intake clickup poll leaves out <bot id>: <reason>`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:481] The marker holds the same JSON object as the table above. The choice is ADR-001 of `018-improvements-build/014-trigger-extensions/decision-record.md`.

### Chain request, chain progress and the workflow approval

A chain request is a plain `run` request with source `chain`, idempotency key `chain:<workflowId>:<chain run id>:<step>`, origin `workflow:<workflowId>` and an empty prompt, and only the drain writes one. The chain run id is the id of the run of the workflow's first step that started the chain run. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts, queueReadySteps] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts, chainKey]

File: `<identity key>/chains/<workflowId>/<chain run id>.json`.

| Key | Type | Meaning |
|-----|------|---------|
| `schemaVersion` | number, `1` | the file's version |
| `workflowId` | string | the workflow the chain run follows |
| `chainRunId` | string | the run id that started it |
| `started` | string array | the step ids the chain run started or queued, the first step included |
| `completed` | string array | the step ids whose run completed |

A file that is torn, about another chain run or naming another workflow reads as no progress, so the chain stops there, and every read and rewrite happens under the lock `<progress file>.lock`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts, readChainProgress] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts, withChainLock]

File: `<identity key>/approvals/workflows/<workflowId>.json`.

| Key | Type | Meaning |
|-----|------|---------|
| `schemaVersion` | number, `1` | the file's version |
| `workflowId` | string | the approved workflow |
| `digest` | string, `sha256:` and 64 hex characters | the digest of the workflow file's bytes |
| `approvedAt` | string, ISO 8601 UTC | when the operator approved the file |

`bots workflow approve` writes it, and the drain follows a workflow's chain only while the file still hashes to `digest`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts, approveWorkflow] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts, readWorkflowApproval]

---

## 6. ROUTINE STATE

File: `<identity>/routines/<botId>.json`, owner-only, written by temp file and rename through `writeStateAtomic`, the writer every state file here uses. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, section "Files to Change"] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:15] A missing file reads as every field `null`. A damaged file reads the same and never as met. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, section "Reliability"]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 002 | 002 | `1` |
| `untilMetAt` | string, ISO 8601 UTC | yes, until `until_check` exits 0 | 002 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-004] | 002 | `null` |
| `fatiguedAt` | string, ISO 8601 UTC | yes, until the failure that reaches the threshold, `fatigueThreshold` in `bots/config.json`, 10 by default | 002 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-006] | 002 | `null` |
| `fatigueItemId` | string, the fatigue item's id | yes, as `fatiguedAt` | 002 | 002 | `null` |
| `enabledAt` | string, ISO 8601 UTC, written by `bots enable` | yes, a bot never re-enabled | 002, per D9 in `decisions.md` | 002 | `null`, so every run counts |
| `lastRunId` | string, the run id of the newest run whose terminal record was written | yes, until the first recorded run | 018.004 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/004-routine-clock/spec.md, REQ-002] | 018.004 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:51-67] | `null` |
| `lastRunAt` | string, ISO 8601 UTC, the instant that run was dispatched | yes, as `lastRunId` | 018.004 | 018.004 | `null` |
| `lastRunOutcome` | string: `completed`, `failed`, `refused`, `awaiting-decision` | yes, as `lastRunId` | 018.004 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:45] | 018.004 | `null` |

The failure streak counts only runs whose `dispatch.dispatchedAt` is later than `enabledAt`. `bots enable` writes `enabledAt` and clears `fatiguedAt` and `fatigueItemId`. A refusal whose class is null never becomes the last run, because no child ran, and an older run never replaces a newer one, so the comparison is on the dispatched instant. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:257-271]

Sample (`fixtures/routine-state.json`):

```json
{ "schemaVersion": 1, "untilMetAt": null, "fatiguedAt": null, "fatigueItemId": null, "enabledAt": "2026-11-25T09:00:00.000Z", "lastRunId": null, "lastRunAt": null, "lastRunOutcome": null }
```

### Bot cursor file

File: `<identity>/cursors/<botId>.json`, owner-only, written by temp file and rename. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:560] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:636] Only a bot whose BOT.md says `cursor: true` has one, and `cursor: true` is refused `cursor-needs-cron` on any trigger but cron. The runner writes it after a completed run only, from the value of the last `[CURSOR] <value>` line of the run's answer, and hands the stored value to the next run as `SKILLED_BOT_CURSOR`. A failed or parked run stores nothing, and the variable is absent until a completed run stored a value. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1396] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1778] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:577]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 018.014 | 018.014 | `1` |
| `cursor` | string of 1 to 1024 characters with no control character | no | 018.014 | 018.014 | no cursor, so the next run is handed no `SKILLED_BOT_CURSOR` |
| `runId` | string, the run that printed it | no | 018.014 | 018.014 | required |
| `storedAt` | string, ISO 8601 UTC | no | 018.014 | 018.014 | required |

A missing file reads as no cursor. A damaged file or one of another schema version refuses the fire `cursor-unreadable` and stays byte for byte, so no runtime replaces it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:599] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1395]

### ClickUp poll cursor file

File: `<identity>/intake-poll/clickup-<team id>.json`, written by temp file and rename. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:127] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:171] Keys: `schemaVersion` integer `1` and `cursor`, a whole number of UNIX milliseconds, the largest `date_updated` the last successful pass read. The intake writes it only after a whole pass succeeded, and a first pass with no file only records the current time, so a first poll never replays the workspace's history. A file that exists but does not read as a version 1 cursor fails the pass `intake-poll-cursor-unreadable` and stays byte for byte. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:375] Owner and Lands 018.014.

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 018.014 | 018.014 | required |
| `cursor` | whole number of UNIX milliseconds, the largest `date_updated` the last successful pass read | no | 018.014 | 018.014 | no stored cursor, so the pass polls nothing and records the current time |

---

## 7. MEMORY ENTRY LINE

Files: the shared file `<stateRoot>/memory/shared.md` and the per-bot file `<identity>/memory/<botId>.md`, a 0700 folder and 0600 files. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-001 and REQ-002] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-012] One entry is one line with five fields and an optional sixth. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/plan.md, section "Key Components"] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:118-121]

```text
- <type> | <YYYY-MM-DD> | <actor> | <source> | <text>
- <type> | <YYYY-MM-DD> | <actor> | <source> | <text> | run:<runId>
```

| Field | Format | Owner |
|-------|--------|-------|
| `type` | `user`, `general`, `feedback`, `reference` | 005 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-001] |
| date | `YYYY-MM-DD`, the UTC date of the append | 005 |
| `actor` | an actor name, which holds no `|` | 005 |
| `source` | `bots remember`, or `bot:<botId> (run <runId>)` for a confirmed proposal | 005 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-008] |
| `text` | at most 400 characters, every whitespace run collapsed to one space, so the entry is one line | 005, the collapse rule from OpenGhost's `clean` [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:17] |
| run field | `run:<runId>`, the run that proposed the entry, written only for a confirmed proposal | 018.008 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:99] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:166] |

The parser reads the last part as the run field when it matches `run:<id>`, and every part between the fourth delimiter and that one is the text, so a `|` inside the text needs no escape. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:133-134] An append with no run id refuses a text whose last part reads as a run field (`memory-entry-invalid`, detail `text`). [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:257-260] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:277-278] A line written before the field whose text ends in such a part now reads with that run id, and the repair is `bots remember --forget <entry-id>`, then remember the fact again. Indexes are 1-based in file order and shift down after a forget, so a forget takes an entry's id and never its index. The id is the first 8 hex characters of the SHA-256 of the line's UTF-8 bytes without the line feed. It is computed on every read and never stored, so the line keeps its five fields and the optional run field. Two identical lines share an id, and a forget removes the first of them in file order. The three sample lines below have the ids `94a99780`, `7071ee7d` and `02278557`. A line that does not split into five fields is skipped and counted. A torn last line is one such line.

Sample:

```text
- general | 2026-11-25 | ada | bots remember | the sales sheet is Q3 | not Q2
- user | 2026-11-25 | ada | bot:hello (run 20261125T210204Z-0b6e5f72) | Prefers ISO dates.
- general | 2026-11-25 | ada | bot:hello (run 20261125T210204Z-0b6e5f72) | the release train ships on Thursdays | run:20261125T210204Z-0b6e5f72
```

The first line's text is `the sales sheet is Q3 | not Q2`. `bots remember --list --json` prints these entries in the shape `cli-json.md` section 3 fixes.

**schemaVersion rule.** The memory files carry no version. They are line files the prompt renders verbatim, and a version line would either reach the prompt or need a second parser rule. A later grammar change ships a new delimiter, and a line in the old form then reads as skipped and counted, never as a wrong fact.

---

## 8. SECRETS INDEX

Files: `<identity>/secrets/index.json` (0600) and, for the file backend, `<identity>/secrets/<name>.value` (0600). [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/acceptance-criteria.md, AC-002] The index holds metadata and never a value. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/plan.md, section "Data Flow"]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 008 | 008 | `1` |
| `entries` | object keyed by secret name | no | 008 | 008 | `{}` for a missing file |
| `entries.<name>.backend` | string: `keychain`, `file`. `keychain` is the host's OS keychain, the macOS keychain through `security` or the Linux Secret Service through `secret-tool`, and never names the program | no | 008 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-002] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/backends.md, section "1. WHICH BACKEND `set` USES"] | 008 | required |
| `entries.<name>.createdAt` | string, ISO 8601 UTC | no | 008 | 008 | required |
| `entries.<name>.updatedAt` | string, ISO 8601 UTC | no | 008 | 008 | required |
| `entries.<name>.setBy` | string, an actor name, the actor `bots secret set` resolved | yes, an entry written before the actor was recorded | 008 | 008, written by `bots secret set` | `null` |

**Name grammar.** `^[a-z0-9][a-z0-9-]*$`, the bot id pattern, at most 64 characters. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:119] **Environment key.** `SKILLED_BOT_SECRET_` plus the name upper-cased with each hyphen turned into an underscore: `demo` becomes `SKILLED_BOT_SECRET_DEMO` and `slack-app-token` becomes `SKILLED_BOT_SECRET_SLACK_APP_TOKEN`. The map cannot collide, because the grammar admits no underscore. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-007] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/002-adapter-and-record-contracts/design/records.md, section "1.1 Secret names a transport derives"]

Sample (`fixtures/secrets-index.json`):

```json
{
  "schemaVersion": 1,
  "entries": {
    "demo": { "backend": "file", "createdAt": "2026-11-25T20:00:00.000Z", "updatedAt": "2026-11-25T20:00:00.000Z", "setBy": "ada" },
    "telegram": { "backend": "keychain", "createdAt": "2026-11-25T20:01:00.000Z", "updatedAt": "2026-11-25T20:01:00.000Z", "setBy": "ada" }
  }
}
```

`setBy` is the actor `bots secret set` resolved, so a shared host does not erase who stored a value. `bots secret list` does not print it, so its line stays `<name> <backend> <createdAt> <updatedAt>`.

The keychain read and delete commands are stated in `008-vault/design/backends.md`, and the write order and the orphan rule in `008-vault/design/index-and-writes.md`. This section fixes the shape they write.

---

## 9. `proposal.json`

File: `<identity>/proposals/<runId>/proposal.json`, beside the draft `SKILL.md`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-004]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 009 | 009 | `1` |
| `targetPath` | string, checkout-relative, `.skilled/skills/<name>/SKILL.md` | no | 009 | 009 | required |
| `revisionRead` | string, the SHA-256 hex of the target body read at proposal time | yes, the target did not exist | 009 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-006] | 009 | required |
| `runId` | string, the run the proposal reads | no | 009 | 009 | required |
| `botId` | string, the proposing bot | no | 009 | 009 | required |
| `createdAt` | string, ISO 8601 UTC | no | 009 | 009 | required |

With no `--name`, the target name is the proposing bot's id.

Sample (`fixtures/proposal.json`):

```json
{
  "schemaVersion": 1,
  "targetPath": ".skilled/skills/report/SKILL.md",
  "revisionRead": null,
  "runId": "20261125T210204Z-0b6e5f72",
  "botId": "hello",
  "createdAt": "2026-11-25T21:13:30.000Z"
}
```

### `answer.json`

File: `<identity>/proposals/<runId>/answer.json`, written by `settleProposalAnswer` after the answer lands and the pin still matches. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:531] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:550] A second settle that would write the same bytes writes nothing.

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 009 | 009 | `1` |
| `decision` | string: `confirm`, `reject` | no | 009 | 009 | required |
| `text` | string, the answer as the operator typed it | no | 009 | 009 | required |
| `by` | string, the answering actor, or the literal `unknown` when no actor resolved | no | 009 | 009 | required |
| `scope` | string: `once`, `deny` | no | 009 | 009 | required |
| `answeredAt` | string, ISO 8601 UTC | no | 009 | 009 | required |
| `revisionRead` | string, the SHA-256 hex of the target body the proposal read, or `null` when the target did not exist | yes, the target did not exist | 009 | 009 | required |

Sample:

```json
{
  "schemaVersion": 1,
  "decision": "confirm",
  "text": "confirm",
  "by": "ada",
  "scope": "once",
  "answeredAt": "2026-11-25T21:13:40.000Z",
  "revisionRead": null
}
```

---

## 10. CONVERSATION MESSAGE

File: `<identity>/conversations/<conversationId>.jsonl`, append-only, one JSON object per line, a torn last line skipped on read and reported on stderr. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-001 and REQ-002] Each line carries exactly nine keys. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-003]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 010 | 010 | `1` |
| `id` | string, the client message id, which is the request's event id | no | 010 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-011] | 010 | required |
| `conversationId` | string, equal to the file name | no | 010 | 010 | required |
| `botId` | string, the addressed bot on a human message, the replying bot on a bot message | no | 010 | 010 | required |
| `role` | string: `human`, `bot` | no | 010 | 010 | required |
| `text` | string. Every control character but the line feed is dropped, the carriage return included, so a CRLF is stored as LF (D10 in `decisions.md`). A secret literal is replaced by `[redacted: <name>]` | no | 010 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-014] | 010 | required |
| `at` | string, ISO 8601 UTC | no | 010 | 010 | required |
| `runId` | string | yes, every human message | 010 | 010 | required |
| `by` | string, the actor on a human message, the literal `bot` on a bot message | no | 010 | 010 | required |

A line feed kept in `text` is written as `\n` inside the JSON string, so the file still holds one message per line. The chat pane draws each line of `text`, and the prompt renderer turns each line feed into one space (`prompt-sections.md` section 1.9).

A parked run's message and a failed run's message carry the item id and the reason inside `text`, in the fixed forms `needs you: <question> (item <itemId>)` and `failed: <exit reason>`. A resumed run's message carries the resumed run's reply in `text`, or the `needs you:` form when the resumed run parks again, or the `failed:` form when it fails. The link from a resumed message to its item is `runId`, which is the resumed run's id. See Decisions taken.

Sample (`fixtures/conversation.jsonl`, two lines):

```text
{"schemaVersion":1,"id":"msg-20261125T211200Z-1a2b3c4d","conversationId":"hello","botId":"hello","role":"human","text":"@hello is the release ready?","at":"2026-11-25T21:12:00.000Z","runId":null,"by":"ada"}
{"schemaVersion":1,"id":"msg-20261125T211204Z-7c1e9a40","conversationId":"hello","botId":"hello","role":"bot","text":"needs you: Ship the release? (item 20261125T211204Z-7c1e9a40)","at":"2026-11-25T21:12:04.000Z","runId":"20261125T211204Z-7c1e9a40","by":"bot"}
```

Whether the `@<bot-id>` prefix stays in `text`, and the default conversation id of `bots chat <id>`, are the routing grammar's to fix in 010's design child. The sample keeps the prefix and uses the bot id as the conversation id, and a test reads neither as a rule.

---

## 11. `channels/config.json`

File: `<identity>/channels/config.json`, read and written only by `channel.ts`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-023]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `channels` | object keyed by channel name (`telegram`, `slack`, `signal`, `whatsapp`). The terminal transport needs no entry | no | 011 | 011 | `{}` for a missing file, so no channel is configured |
| `channels.<name>.secret` | string, a secret name in the section 8 grammar, never a value | no | 011 | 011 | required |
| `channels.<name>.enabled` | boolean | no | 011 | 011 | required |

No chat id, queue state or token lives in this file.

**Derived secret names.** A channel that needs more than one credential derives every further name from its configured `secret` by a fixed suffix, so this file keeps one `secret` per channel and gains no key. The names are the ones `011-messaging-channels/002-adapter-and-record-contracts/design/records.md` section 1.1 fixes:

- `telegram` reads `<secret>`, the bot token.
- `slack` reads `<secret>` for the app-level token and `<secret>-bot` for the bot token. With the sample below that is `slack-app-token` and `slack-app-token-bot`.
- `signal` reads `<secret>`, the registered account number in E.164 form.
- `whatsapp` reads `<secret>` for the Cloud API access token, `<secret>-app-secret` for the Meta app secret, `<secret>-verify-token` for the subscription handshake and `<secret>-phone-number-id` for the sending number's id.

A suffix adds only lowercase letters and hyphens, so a derived name stays inside the section 8 grammar as long as it stays within 64 characters. The longest suffix is `-phone-number-id`, 16 characters, so a `whatsapp` entry's `secret` must be at most 48 characters. A longer one derives a name the vault cannot hold: `bots secret set` refuses it `secret-name-invalid`, and `bots channel listen whatsapp` then refuses `secret-unknown`. The bound is checked where the name is chosen: `bots channel link whatsapp --secret <name>` refuses a name over 48 characters `secret-name-invalid` with exit 4 before it writes the entry, which is the check `011-messaging-channels/003-link-roster-and-answer-gate/spec.md` REQ-023 names and the test `bots channel writes the config entry` in `tests/channel.vitest.ts` pins under AC-023. A missing derived name refuses `secret-unknown` before any I/O, the same as a missing primary name. The account number and the phone number id are not credentials. They sit in the vault because this file has no other place for them and the vault keeps them off every log.

**Fixed addresses.** Two addresses are fixed rather than configured, for the same reason: the Signal daemon at `http://127.0.0.1:8080` and the WhatsApp webhook listener at `127.0.0.1:8787`. A later key for either is an added key under `versioning.md` rule 1.

Sample (`fixtures/channels-config.json`):

```json
{ "schemaVersion": 1, "channels": { "telegram": { "secret": "telegram", "enabled": true }, "slack": { "secret": "slack-app-token", "enabled": false } } }
```

---

## 12. LINK RECORD

File: `<identity>/channels/links.json`, written only by `channel-link.ts`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/tasks.md, T009] A link records the actor who ran `bots channel link` and the provider-asserted sender id. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-003] Pending codes and lockouts live in the same file, so one writer owns every pairing fact.

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `links` | object keyed `<channel>:<chatId>` | no | 011 | 011 | `{}` |
| `links.<key>.channel`, `.chatId`, `.senderId`, `.actor` | string | no | 011 | 011 | required |
| `links.<key>.linkedAt` | string, ISO 8601 UTC | no | 011 | 011 | required |
| `codes` | object keyed by channel name, each `{code, actor, expiresAt, failures}`, `code` six digits | no | 011 | 011 | `{}` |
| `lockouts` | object keyed `<channel>:<chatId>`, each `{failures, lockedUntil}` | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-004] | 011 | `{}` |

A code expires five minutes after it is issued and is removed on first use, and `bots channel unlink` drops the channel's pending code while a lockout stays. Five failures from one chat set `lockedUntil` to 300 s ahead. Failures counted per actor after a link (`answer-not-approver`) live in the approval index, not here. `codes.<channel>.failures` counts the wrong codes sent against that pending code from every chat of the channel, and the code is removed when the count reaches five. A missing or invalid count reads as `0`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:237] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:663]

Sample: `fixtures/channel-links.json`.

---

## 13. APPROVAL INDEX

File: `<identity>/channels/approvals.json`, written only by `channel-approval.ts` before the prompt is sent. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-006] It is not the definition-approval folder `<identity>/approvals/<botId>.json`, which hashes BOT.md for unattended runs. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:326-327]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `prompts` | object keyed by item id, one entry per prompt sent | no | 011 | 011 | `{}` |
| `prompts.<itemId>.channel`, `.conversation` | string | no | 011 | 011 | required |
| `prompts.<itemId>.choices` | string array, the item's `options`, or `["YES", "NO"]` for an item with none | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/005-polling-transports/spec.md, REQ-007] | 011 | required |
| `prompts.<itemId>.expiresAt` | string, the item's `expiresAt` | no | 011 | 011 | required |
| `prompts.<itemId>.sentAt` | string, ISO 8601 UTC | no | 011 | 011 | required |
| `notApprover` | object keyed by actor, each `{failures, lastAt}` | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-004] | 011 | `{}` |

The action id is derived, never stored: `approval-v1:<itemId>:<index>`, where `index` is the 1-based position in `choices`, the same number a numbered reply sends. An entry past `expiresAt` is removed on the next read.

Sample: `fixtures/channel-approvals.json`.

---

## 14. QUEUE ENTRY

File: one JSON file per outbound message under `<identity>/channels/queue/`, written before the I/O. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, section "Files to Change", row `.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts`] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-013]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `idempotencyKey` | string, also the file name | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-002] | 011 | required |
| `channel`, `conversationId`, `text` | string. `text` is the `deliveryMessage()` output after the literal check, in the button form for a channel whose capability says `buttons: yes` and in the text form otherwise | no | 011 | 011 | required |
| `itemId`, `runId` | string | yes, a message for no item or no run | 011 | 011 | `null` |
| `threadRunId` | string, the run whose Slack thread a message joins. A chat reply that answers a prompt names the prompt's run here | yes, a message that joins no thread | 018.012 | 018.012 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts, QueueEntry] | `null` |
| `editMessageId` | string, the platform id of the delivered message an edit entry rewrites. An edit entry sends no new message | yes, every entry that is not an edit | 018.012 | 018.012 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts, QueueEntry] | `null` |
| `editSuffix` | string, the line an edit entry adds to the prompt's last message, which says who answered and how. It travels apart from `text`, so a transport rebuilds the message with the cuts its send used before it adds the line | yes, every entry that is not an edit | 018.012 | 018.012 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts, queuePromptEdit] | `null` |
| `editForm` | string, `buttons` or `text`, the form the prompt went out in, so a transport rebuilds its last message with the cuts its send used | yes, every entry that is not an edit, and an edit entry with none reads as `buttons` | 018.012 | 018.012 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts, queuePromptEdit] | `null` |
| `platformMessageIds` | array of string, the platform ids the send produced, written when the entry goes delivered. An edit rewrites the last one, and a Slack run threads under the first one of its first message | no | 018.012 | 018.012 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts, QueueEntry] | `[]` |
| `state` | string: `queued`, `sending`, `delivered`, `failed`, `unknown` | no | 011 | 011 | required |
| `attempts` | integer | no | 011 | 011 | `0` |
| `nextAttemptAt` | string, ISO 8601 UTC | yes, a terminal state | 011 | 011 | `null` |
| `enqueuedAt`, `updatedAt` | string, ISO 8601 UTC | no | 011 | 011 | required |
| `error` | object `{kind, message, unsupported, retryable, sentBeforeError}`, the send-error shape [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-002] | yes, no failure yet | 011 | 011 | `null` |

`unknown` and `failed` are terminal and never retried. `delivered` is final until the platform's own later failure report moves the entry to `failed` with the error kind `platform-failed`, which is the one move out of `delivered`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:723] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:759] An error with `sentBeforeError: true` makes the entry `unknown` whatever `retryable` says, because one entry covers every chunk and a retry would send a landed chunk twice. A retryable failure waits by attempt from `BACKOFF_MS = [0, 5000, 25000, 120000, 600000]`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/tasks.md, T008] No token appears in `text` or `error.message`, and every URL renders the token as `bot<redacted>`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/005-polling-transports/spec.md, REQ-014]

**The WhatsApp window.** A WhatsApp entry sent to a chat whose last inbound is more than 24 hours old ends `failed` with the error kind `whatsapp-window-closed`, `retryable: false` and `sentBeforeError: false`. The transport decides before it reads a secret or makes any call, so the refusal costs no round trip, and no template fallback is sent. A chat with no recorded inbound is sent as before, and the provider decides. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts, createWhatsAppTransport] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts, whatsappWindow]

**Edits.** Slack and Telegram declare `edit: true`, so an answered prompt is rewritten in place on any answer, a terminal answer included. The rewrite is one edit entry per chat that holds a delivered prompt of the item, keyed `edit-<hash>` over the channel, the chat and the item, so a prompt is rewritten once. It edits the prompt's last message, the one that carries the buttons, and the drain queues it at the start of each pass for an item answered on the host. An edit entry with no `editMessageId` ends `failed` with the error kind `edit-target-missing` and reaches no platform. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts, promptEditKey] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts, queueAnsweredPromptEdits]

**Slack threads.** A Slack entry whose `runId` or `threadRunId` names a run is posted with `thread_ts` set to the first delivered message of that run in the same chat. The thread start is read from the queue, so no other record stores it, and an edit is never a thread start. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts, threadOf]

The literal check always runs over the title, the body and the text choice block, whichever form is queued. The capability is `channel.ts`'s table, which `delivery.ts` reads through `channel-queue.ts`, the one channels module it imports. A channel whose capability says `buttons: no` queues the text form, so a transport never has to build a choice block of its own.

Sample: `fixtures/channel-queue-entry.json`. Its `text` is the M02 golden of `011-messaging-channels/001-channel-ux-and-message-map/design/golden/M02-prompt-options-buttons.txt` without the file's final line feed.

### Sent record

File: `<identity>/channels/sent/<channel>/<sha256 of the platform message id>.json`, written by `writeSentRecord` before the next chunk is sent, so a platform's later failure report for that id finds its queue entry. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:683] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:694] The provider id is hashed, so no provider id reaches a path. Only the WhatsApp transport writes one, once per chunk. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:1015]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `channel` | string, a channel name | no | 011 | 011 | required |
| `platformMessageId` | string, the provider's message id | no | 011 | 011 | required |
| `idempotencyKey` | string, the queue entry's key | no | 011 | 011 | required |
| `sentAt` | string, ISO 8601 UTC | no | 011 | 011 | required |

Sample:

```json
{
  "schemaVersion": 1,
  "channel": "whatsapp",
  "platformMessageId": "wamid.HBgMNTU5MDAwMDAwMDAwFQIAEhgg",
  "idempotencyKey": "notice-20261125T210504Z-3f9d2b11-whatsapp",
  "sentAt": "2026-11-25T21:05:05.000Z"
}
```

### Last inbound record

File: `<identity>/channels/inbound/whatsapp/<sha256 of the chat id>.json`, written by `recordLastInbound` after the webhook's signature check, once per inbound message. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts, recordLastInbound] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts, createWhatsAppTransport] The chat id is hashed, so no phone number reaches a path. The later instant is kept, so a redelivered or older message never shortens the window, and a timestamp in the future is held to now. The chat id is stored with any leading `+` removed.

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 018.012 | 018.012 | `1` |
| `channel` | string `whatsapp` | no | 018.012 | 018.012 | required |
| `chatId` | string, the chat id without a leading `+` | no | 018.012 | 018.012 | required |
| `lastInboundAt` | string, ISO 8601 UTC, the message's own timestamp | no | 018.012 | 018.012 | a missing or unreadable file reads as no record, so the window reads `unknown` |

`bots channel list` prints one `window whatsapp <chatId> open until <instant>`, `window whatsapp <chatId> closed since <instant>` or `window whatsapp <chatId> unknown` line per linked WhatsApp chat from this record. [SOURCE: .skilled/bin/bots.cjs, channelVerb]

---

## 15. SEEN RECORD

File: one JSON file per inbound provider message under `<identity>/channels/seen/<channel>/`, named by the SHA-256 hex of the provider message id. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, section "Files to Change", row `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts`] It is not the request queue's `requests/seen/` folder. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:57]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `channel`, `messageId` | string | no | 011 | 011 | required |
| `requestId` | string, the request the message became | yes, a message refused before enqueue | 011 | 011 | `null` |
| `seenAt` | string, ISO 8601 UTC | no | 011 | 011 | required |

The record is written after the durable enqueue and before the provider is acknowledged, so a redelivery finds it and enqueues nothing. The per-transport acknowledge sequence is 011's design child to fix.

Sample: `fixtures/channel-seen.json`.

---

## 16. `operators.json`

File: `<identity>/operators.json`, written only by `bots channel roster add|remove`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-005] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-020]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 011 | 011 | `1` |
| `owner` | string, an actor name | no | 011 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/spec.md, section "Shared Records"] | 011 | the roster is missing |
| `members` | string array of actor names | no | 011 | 011 | `[]` |

An absent, unreadable or empty roster refuses every channel answer `channel-roster-missing` and refuses nothing on the terminal surface. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-021] Only an actor the roster names may start a run from a chat, so a line from any other linked actor queues nothing and is answered `M14`. `rosterAdd` and `rosterRemove` hold the links lock, so two roster writes at once both land.

Sample (`fixtures/operators.json`):

```json
{ "schemaVersion": 1, "owner": "ada", "members": ["grace"] }
```

---

## 17. SETUP RECORD

File: `<identity>/setup.json`, written at 0600 by `writeStateFile`, and every write is one locked read and write under `setup.lock` beside it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:232-234] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:242-244] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:271-277] It holds secret names, never a value. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:5-9]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 018.018 | 018.018 | a file whose value is not `1` reads as `setup-record-malformed` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:210] |
| `scopes` | object keyed `channel:<name>`, one entry per channel, and `first-run`, the scope 019's first-run setup adds [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/spec.md, section "Names"] | no | 018.018, and 019 for `first-run` | 018.018 | `{}` for a missing file, so no scope has started [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:197] |
| `scopes.<scope>.startedAt` | string, ISO 8601 UTC, the instant of the scope's first write | no | 018.018 | 018.018 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:323] |
| `scopes.<scope>.updatedAt` | string, ISO 8601 UTC, the instant of the scope's latest write | no | 018.018 | 018.018 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:324] |
| `scopes.<scope>.steps` | object keyed by step id, such as `secret:telegram` or `job:listen:telegram` | no | 018.018 | 018.018 | required |
| `scopes.<scope>.steps.<id>.state` | string: `done`, `missing`, `manual`, `skipped`, `failed`, `unavailable` | no | 018.018 | 018.018 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:31] |
| `scopes.<scope>.steps.<id>.by` | string: `setup`, `found` | yes, a step nobody did | 018.018 | 018.018 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:37] |
| `scopes.<scope>.steps.<id>.at` | string, ISO 8601 UTC, the instant the entry was written | no | 018.018 | 018.018 | required |
| `scopes.<scope>.steps.<id>.detail` | string, one line | yes, nothing to say | 018.018 | 018.018 | required |
| `scopes.<scope>.steps.<id>.undo` | object or `null`, one of `{kind: 'job', id}`, `{kind: 'link', channel}`, `{kind: 'secret', name}` or `{kind: 'brew', tool}` | yes, a step with nothing to reverse | 018.018 | 018.018 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:40-45] |
| `scopes.<scope>.steps.<id>.files` | array of `{path, sha256, keys}`: each repository file the step wrote. `path` is relative to the checkout with forward slashes, `sha256` is the hex digest of the bytes setup last wrote and `keys` lists the top-level JSON keys setup added to a file that existed before, absent when setup created the file | absent, never null, on every channel step and on a step setup did not do | 018.019 | 018.019 | no file to remove [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:47-54] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:69-70] |

The record never decides a state. Every run re-checks every step live, so a record that calls a step `done` never skips work, and a step that fails or waits stops the run where it stood. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:349-352]

`by` is who did a step, and it is what `--remove` reads. `setup` means setup did it, so its `undo` can reverse it. `found` means the step was already done when setup first checked it, so it is stored with `undo` `null` and `--remove` never undoes it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:287-300] The removal plan walks the step table backwards and holds only a step recorded `by: setup` with an undo, so a tool the operator already had is never uninstalled. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:487-488] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:498]

A missing file is an empty record. A file is refused `setup-record-malformed` when it does not parse, when its `schemaVersion` is not `1`, when its `scopes` is not an object or when its inner shape is wrong. The inner shape is this: each scope is an object whose `steps` is an object, and each step entry is an object that carries an `undo` key holding `null` or an object with a string `kind`. A `files` value, when present, is a list of objects with a string `path` and `sha256` and an optional list of string `keys`. A scope with no `steps` object, such as `{"first-run":{}}`, is refused too rather than read as a started scope. So a damaged record is never read as empty and never replaced. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:154-176] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:210] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:212-213]

Every write is one locked read and write, so two setups of one identity never lose each other's progress. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:244] A lock another setup still holds past the wait is refused `setup-busy` naming the lock file. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:226-228] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:259]

The `first-run` scope is the one `bots setup` writes. It holds one entry per first-run step, in the order a run walks them: `state`, `config`, `bot`, `checker`, `job:drain`, `commit-trigger`, `tool:cargo`, `screen` and one `channel:<name>` per configured channel. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1048-1060] The drain step records the undo `{kind: 'job', id: 'drain'}` and a cargo setup installed records `{kind: 'brew', tool: 'cargo'}`, while the config, bot and commit trigger steps record `files`, so `--remove` deletes or trims a file only while its digest still matches. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:793] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:914] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:588] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:692] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:842] The drain step writes its entry as soon as the job is installed and before it is enabled, as `missing` by `setup` with the detail `installed, not enabled` and its undo. A rerun that finds the job held with that unfinished entry enables it, a held job with no entry is `found`, and a refused enable that takes the install back clears the undo. A channel step records no undo, because each channel keeps its own `channel:<name>` scope. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1024]

Sample, one channel's first step done:

```json
{"schemaVersion":1,"scopes":{"channel:telegram":{"startedAt":"2026-11-25T21:14:04.000Z","updatedAt":"2026-11-25T21:14:04.000Z","steps":{"secret:telegram":{"state":"done","by":"setup","at":"2026-11-25T21:14:04.000Z","detail":null,"undo":{"kind":"secret","name":"telegram"}}}}}}
```

**schemaVersion rule.** The record carries `1`, as `versioning.md` rule 3 asks of every new state file, and a file with another number is refused rather than read as empty.

---

## 18. STANDING GRANT

File: `<identity>/grants/<grantId>.json`, written at 0600 by `writeStandingGrant`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:375-377] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:426] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:271-277] The id is `<botId>.<kind>`, so one bot holds at most one grant per action kind and a new grant for the pair replaces the old one. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:383-385] `bots answer <item-id> <text> --scope always --expires <hours>` writes one before it writes the answer, `bots grants list [--json]` reads them and `bots grants revoke <grant-id>` removes one. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:469] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:490] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:517]

| Key | Type | Null | Owner | Lands | Absent reads as |
|-----|------|------|-------|-------|-----------------|
| `schemaVersion` | integer `1` | no | 018.013 | 018.013 | a file whose value is not `1` grants nothing |
| `grantId` | string, `<botId>.<kind>` | no | 018.013 | 018.013 | a file whose id is not the one its bot and kind give grants nothing |
| `botId` | string, a safe bot id | no | 018.013 | 018.013 | required |
| `kind` | string: `pay`, `credentials`, `delete`, `send`, `share`, `post`. Never `other`, which the writer refuses `grant-kind-too-wide` (Q057) | no | 018.013 | 018.013 | required [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:413] |
| `grantedBy` | string, the operator who gave the grant | no | 018.013 | 018.013 | required |
| `grantedAt` | string, ISO 8601 UTC | no | 018.013 | 018.013 | required |
| `expiresAt` | string, ISO 8601 UTC, 1 to 24 whole hours after `grantedAt` | no | 018.013 | 018.013 | required. There is no grant without one [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:408-411] |

The ladder reads the grant for a question's bot and kind before the bot asks, so a live grant answers the item for the operator. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:588-591] The runner asks only for a question with no options whose own words, with every declaration token stripped, name exactly one kind, counting any word that starts with a listed word's stem, with or without a prefix, any word of a listed phrase with up to two words between them and the mention-only words and forms in `MENTION_ONLY_WORDS` and `MENTION_ONLY_FORMS`, and that kind is the kind the question was classified as, and every `[ACTION: <kind>]` token it carries declares that kind. The words `order`, `transfer`, `charge`, `upgrade` and `release` still classify a question but never earn it a grant, so a question placed in its kind only by one of them goes to the operator. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:179] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1682] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1675] A kind only the bot's declaration reached, or a question that also names a second kind, goes to the operator. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1673-1684] So `Pay the cancellation fee?` under a `pay` grant and `Send the Postgres backup report to the team?` under a `send` grant go to the operator, and because a mention never classifies a question, such a word can only refuse. A doubtful file grants nothing and the bot asks: the reader returns no grant for the kind `other`, for a file that does not parse, names another bot or kind, was given after now, does not end within 24 hours of when it was given, or has ended. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:441-465] The list holds exactly the grants the reader would honour, oldest id first. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:490-506] A revoke removes the file whether the grant has ended or not, so the bot asks again from its next question. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:517-526]

Sample, a two-hour `send` grant:

```json
{ "schemaVersion": 1, "grantId": "hello.send", "botId": "hello", "kind": "send", "grantedBy": "ada", "grantedAt": "2026-11-25T21:14:04.000Z", "expiresAt": "2026-11-25T23:14:04.000Z" }
```

**schemaVersion rule.** The record carries `1`, as `versioning.md` rule 3 asks of every new state file, and the reader grants nothing for a file with another number.

---

## 19. DECISIONS TAKEN

Keys the phase documents leave open, the choice made here and why. Each is open for the owner phase to override in this file.

| Key or rule | Choice | Why |
|-------------|--------|-----|
| Where `actor` and `answeredBy` sit on the run record | Top level, beside `schemaVersion` | 001 says only "every run record carries `actor`". [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-005] 002's `until` is top level too [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/acceptance-criteria.md, AC-004], and no field group means "who". The validator ignores an extra top-level key, so the place costs no version |
| The name of 006's per-grant line on the request join | `request.grant`, one object `{itemId, kind, scope, by}`, which 018.013 extends with an optional `grantId` | 006 names "one line per grant" as an optional field on the request join and gives no name. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/tasks.md, T022] A resumed run continues one item, the one `request.resumedItemId` names [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:95-96], so one object, not an array |
| Which run-record field holds a post-run cause | A new top-level `postRunCauses` array of `{cause, names, detail}` | The run is dispatched and finished, so `exit.refusal` (refused before dispatch) is the wrong place [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:170-171] and `exit.reason` keeps the stop reason verbatim [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:164-165]. `refusals.md` records three post-run causes on the run record beside each other, so one array holds every one and one run can carry more than one |
| `skillDigests` on a record installed before 009 | `{}`, so a named skill refuses `skill-changed` until reinstall | A missing digest cannot prove the body unchanged, and 009 makes a differing body refuse before dispatch [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-011] |
| Extra credentials and the Signal and WhatsApp addresses | Derived secret names by suffix and two fixed loopback addresses, with no new key in `channels/config.json` | 011 chose the suffix rule inside the frozen shape [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/002-adapter-and-record-contracts/design/records.md, section "1.1 Secret names a transport derives"]. One `secret` per channel keeps the config free of credentials, and the vault already resolves and redacts every name |
| `channels.terminal` | Not a key of `channels/config.json` | The terminal transport reads stdin and needs no token, while `secret` is required on every entry [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/005-polling-transports/spec.md, REQ-015] |
| Redaction token wording | `[redacted: <name>]`, where the name is the secret's name for a vault value, or the known-secret map key for an environment or dotenv value | 010 writes `[redacted: <key>]` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-014]. The key a detector names is the secret's name for a vault row and the map key otherwise [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md, section "3. AFTER THE CHILD: THE POST-RUN SCAN"], so the two spellings are one token |
| 010's item id and failure reason on a bot message | Inside `text`, as `needs you: <question> (item <itemId>)` and `failed: <exit reason>`, with no tenth key | 010 fixes nine keys and its AC-003 counts them [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/acceptance-criteria.md, AC-003], while REQ-007 asks for the item id and the reason [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-007]. A new key would contradict AC-003, a fixed text form does not |
| `posture.apps` on a record written before 007 | `[]` | A bot before 007 declared no app, which is what `[]` means [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, REQ-004] |
| `posture.skills` key shape | `{name, digest}` with `digest` the full SHA-256 hex | 009 says "each loaded body's name and digest". [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, section "Files to Change"] The install record's `skillDigests` uses the same digest, so the two compare by string |
| `enabledAt` in the routine state file | An ISO instant written by `bots enable`, the streak counts runs after it | D9 in `decisions.md`, from OpenBot's restart of the count at re-enable [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:118-123] |
| Memory line grammar | `- <type> \| <YYYY-MM-DD> \| <actor> \| <source> \| <text>`, split on the first four delimiters, whitespace collapsed, with an optional sixth field ` \| run:<runId>` on an entry a confirmed proposal wrote, read as the run field only when the last part is `run:<id>` | WO-04's recommended default. A pipe in the text is the adversarial case 005 lists [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/plan.md, section "FIX ADDENDUM: AFFECTED SURFACES"]. The run field is the last part and reads only in that shape [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:99] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:133] |
| The memory files carry no version | No version line | A version line would reach the prompt or need a second parser rule. A changed grammar reads as skipped lines, never as wrong facts |
| Secret name grammar and environment key | `^[a-z0-9][a-z0-9-]*$` up to 64 characters, upper-case and hyphen to underscore | WO-06's recommended default. 011 already uses `slack-app-token` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/002-adapter-and-record-contracts/design/records.md, section "1.1 Secret names a transport derives"] |
| `proposal.json` `targetPath` form | Checkout-relative path | The proposal lives in the state root and the checkout path can move. `revisionRead` is the digest or `null`, per WO-07 |
| The default proposal name | The proposing bot's id | WO-07's recommended default. 009 leaves `--name` optional with no default [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-004] |
| `schemaVersion` on `channels/config.json` and `operators.json` | Present, `1` | `versioning.md` rule 3. 011 writes both literals without it, which is listed as a contradiction in `README.md` |
| Link codes and lockouts | In `links.json` beside the links | One writer, `channel-link.ts`, owns every pairing fact, so no second file is added |
| Approval index key structure | Keyed by item id, the action id derived from the choice's 1-based index | 011 gap 9 asks for the key structure. One item has one prompt, and a 1-based index makes the button and the numbered reply send the same number |
| Per-actor `answer-not-approver` counter | `notApprover` in the approval index | 011 counts it per actor after a link and names no file [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-004] |
| Queue entry `state` enum | `queued`, `sending`, `delivered`, `failed`, `unknown` | 011 names `unknown` and enqueue before I/O. `sending` marks a send in flight so a restart turns it into `unknown`, never a resend |
| Seen record placement | Per channel, file named by the SHA-256 of the provider message id | 011 names `seen/` once with no content. A hash keeps any provider id a safe segment |
