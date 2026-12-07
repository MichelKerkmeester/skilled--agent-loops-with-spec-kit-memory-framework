# Iteration 2: approvals, needs-you items and the activity feed against OpenBot

## Focus
Frontier node F-1-004. The iteration asked where the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer. Scope read: `approval.ts`, `approval-ladder.ts`, `needs-you.ts`, `activity.ts` and OpenBot's `docs/approvals.md`.

## Actions Taken
1. Read OpenBot's approvals document for the four-rung ladder, the four answer scopes and the admin close-out settings.
2. Read `approval-ladder.ts` for which rungs and scopes skilled bots implements.
3. Read `approval.ts` for the definition-approval digest model and its two refusal messages.
4. Read `needs-you.ts` for the item shape, the derived state and the bot-hold rule.
5. Read `activity.ts` for the group vocabulary, then checked the 013 verdict rows for the activity and answer scenarios to confirm the current behaviour is intended.

## Findings
1. Rungs 2 to 4 of the approval ladder are unimplemented: `NOT_IMPLEMENTED_RUNGS` names `rule`, `auto-review` and `extra-vigilant`, and `decideApproval` can only return `kind` or the `bot` fallback, so a bot cannot be told to ask only under a rule or under extra vigilance. OpenBot's ladder has all four rungs. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:33] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md:5]
2. There is no standing-allow store: `SCOPES` is `once` and `deny` only, and `UNSUPPORTED_SCOPES` names `always` and `conversation`, so the CLI refuses `--scope always` as `grant-scope-unsupported`. OpenBot's "Always allow here" saves a rule the operator can later remove, so the skilled bots operator re-answers the same kind of question on every run. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:46] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md:20]
3. Expiry is silent and one-way: `needsYouState` derives `expired` from the clock alone, and an expired item holds nothing, so a parked run whose question lapsed is never resumed and the operator receives no signal that the question expired. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:276] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:403]
4. One unreadable item file holds every bot in the identity: `holdForBot` returns `{ kind: 'unlistable' }` as soon as the needs-you folder cannot be listed, so a single damaged file stops every bot and the operator gets no per-bot diagnosis of which file to repair. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:448]
5. The activity feed carries no age or expiry signal: `ACTIVITY_GROUPS` is needs_you, working, scheduled, done, stopped, failed and recurring, with no ordering by how long an item has waited and no expired group, so the operator cannot triage by staleness. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:27]
6. Definition drift is reported without a diff: `checkApproval` names the changed files and the approval time but not the changed lines, so the operator must diff by hand before re-approving. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval.ts:144]
7. Approval is whole-file: `approveDefinition` hashes the entire `BOT.md` and `bots/config.json`, so a comment-only edit invalidates the approval for every unattended run of that bot. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval.ts:104]
8. The 013 run confirms the current behaviour is intended rather than defective: BOT-041 records the past-expiry copy reading `expired` and BOT-042 records `--as` needing a tty, so the friction above is a design gap and not a regression. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:3]

## Ruled Out
- Treating the missing rungs 2 to 4 as a defect: the module's own header states they are unimplemented because no store supplies them, so the opportunity is to add the store, not to fix a bug.
- Reading the activity feed as a triage surface: it groups by state only, so it cannot rank by staleness without a new field.

## Dead Ends
- Searching `needs-you.ts` for an expiry notification path: none exists, so the silent-expiry finding stands on the absence of a writer rather than on a specific line.

## Edge Cases
- Ambiguous input: none. The node named five files and all five were readable.
- Contradictory evidence: none. The 013 verdict rows agree with the module headers that the current behaviour is intended.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:33`
- `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:46`
- `.skilled/skills/system-skilled-bots/runtime/lib/approval.ts:104`
- `.skilled/skills/system-skilled-bots/runtime/lib/approval.ts:144`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:276`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:403`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:448`
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:27`
- `specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md:5`
- `specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md:20`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:3`

## Assessment
- New information ratio: 0.94
- Questions addressed: Where do the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer?
- Questions answered: Where do the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer?

## Reflection
- What worked and why: reading OpenBot's approvals document first gave a four-rung and four-scope yardstick, so each skilled bots gap landed as a named missing rung or scope rather than a vague shortfall.
- What did not work and why: the activity feed has no staleness field at all, so the triage finding had to rest on the group vocabulary rather than on a missing computation.
- What I would do differently: read `needs-you.ts` before `approval.ts`, because the item shape carries the grant block that explains why the ladder's rung is recorded per item.

## Recommended Next Focus
Frontier node F-1-006: which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first.
