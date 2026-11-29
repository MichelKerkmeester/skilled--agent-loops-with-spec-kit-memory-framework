# Iteration 4: What a webhook trigger kind should carry in BOT.md (F-2-006)

## Focus

Frontier node F-2-006 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/definition.ts, .skilled/skills/system-skilled-bots/assets/bot-template.txt): What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call?

The worked case is a code review loop that starts when a ClickUp task moves to a code review status. This iteration reads the three places a trigger kind is defined and the two places it is phrased and scheduled, so the field list for a webhook kind is derived from the parser's own rules rather than invented.

## Actions Taken

1. Read `TRIGGER_KINDS`, `TRIGGER_KEYS` and `parseTrigger` in `definition.ts` to find every place a kind is declared.
2. Read `QUEUE_NAME_PATTERN` as the existing name-validation precedent.
3. Read `renderTrigger` and `describeStart` in `routine.ts` for the routine path and the human phrasing.
4. Read `repo-config.ts` for the `gitHookTrigger` opt-in precedent.
5. Read the installer's non-cron path for what a non-cron trigger can and cannot install.
6. Read OpenBot's `webhookTriggerConfig`, `goalTriggerConfig` and `emailTriggerConfig` for the comparable field set.

## Findings

1. A trigger kind is declared in three coordinated places — the `TRIGGER_KINDS` tuple, a `TRIGGER_KEYS` allowlist row and a `parseTrigger` case — so a webhook kind is a row plus a case, not a new parser. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:133]

2. The parser refuses any key a kind does not declare as `unknown-key` with the offending path in the detail, so a webhook kind's fields must be listed in `TRIGGER_KEYS` or every definition that uses them is refused. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:172]

3. `describeStart` phrases each kind for a person and returns null rather than guessing, so a webhook kind needs its own phrase or the status surfaces lose the one-line trigger description they show today. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:173]

4. `renderTrigger` takes `routine.starts[0]` as the trigger, so a routine's first start must itself be a valid trigger; a webhook start inside a routine block would need exactly the fields a bare trigger carries. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162]

5. `bots/config.json` already carries a repository-level opt-in for a non-cron trigger kind — `gitHookTrigger`, off unless the repository says so — which is the precedent for gating a webhook kind at the repository rather than per bot. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:53]

6. A non-cron trigger gets no launchd job: the installer refuses `trigger-not-cron` unless `--full-access` is given, and then records only the grant with the trigger kind, so a webhook bot would be recorded-only and would need its own intake process rather than a schedule. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:618] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:970]

7. The queue kind's name is validated by `QUEUE_NAME_PATTERN` (`^[a-z0-9][a-z0-9-]*$`), which is the shape a webhook kind's source name would reuse rather than inventing a second name grammar. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:109]

8. OpenBot's webhook trigger config carries only `kind` and an optional `filter`, and the filter is the shared `GoalTriggerFilter` of `eventTypes` plus one `field` of `path`/`equals`, so event selection lives in a filter rather than in per-kind fields. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/webhookTriggerConfig.ts:9] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:9]

9. OpenBot's email trigger adds `allowedSenders` beside the shared filter, which shows the pattern a webhook kind should follow: a small kind-specific field set plus the shared filter, not a bespoke schema per kind. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/emailTriggerConfig.ts:9]

## Ruled Out

- Putting the event selection in per-kind fields: OpenBot's seven kinds all share one `GoalTriggerFilter`, and the runtime's `TRIGGER_KEYS` allowlist is per kind, so a shared filter would need a nested object the current parser does not accept. The narrower reading is a flat field set per kind, matching `cron`'s single `expression`.
- Reusing the `queue` kind for a webhook: `queue` names a queue and renders as `on queue <name>`, and nothing feeds a named queue from outside, so a webhook delivered into a queue name would still need a receiver and would lose the source identity the dedupe key needs.

## Dead Ends

- Looking for a nested-object trigger field anywhere in the parser: every kind's fields are scalars (`expression`, `name`) and the unknown-key check is flat, so a nested `filter` object would be refused as `unknown-key` today.
- Reading the installer for a webhook job type: the installer's only job kinds are the cron job and the queue-drain job, so there is no place to install a receiver.

## Edge Cases

- Ambiguous input: "what should a webhook trigger kind carry" could mean the BOT.md fields or the receiver's configuration. Selected interpretation: the BOT.md fields, because the node's scope names `definition.ts` and the template. Deferred: the receiver's own configuration, which the next node (F-2-007) covers.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:29
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:109
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:133
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:172
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:162
- .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:173
- .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:53
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:618
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:970
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/webhookTriggerConfig.ts:9
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts:9
- specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/emailTriggerConfig.ts:9

## Assessment

- New information ratio: 1.0
- Questions addressed: What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call?
- Questions answered: What should a webhook trigger kind carry in BOT.md so a ClickUp status move can start a run without a hand-written enqueue call?

## Reflection

- What worked and why: reading `TRIGGER_KEYS` before `parseTrigger` made the field list derivable rather than guessable, because the allowlist is the parser's own contract. Reading the installer's non-cron branch answered the "does it need a schedule" question that the trigger fields alone cannot answer.
- What did not work and why: looking for a nested filter field cost a call, because the parser is flat by construction. The lesson is to read the unknown-key check before proposing a nested shape.
- What I would do differently: read the installer's trigger branch before the OpenBot models, since the local constraint (no job for a non-cron trigger) narrows which comparable fields are even reachable.

## Recommended Next Focus

Frontier node F-2-007: how a webhook receiver should verify a ClickUp `X-Signature` over the raw body and map the delivery to an idempotency key before it enqueues. The field list found here — a source name and an event selection — is the input that receiver has to fill, and the dedupe key shape from iteration 1 is what it has to produce.
