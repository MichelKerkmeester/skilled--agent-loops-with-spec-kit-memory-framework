I'll review the docs against the code. Let me read everything in parallel first.

Docs read. Now locating the code paths: the enqueue source refusal, the drain's orphan/lost-claim lines, the secret stdin reader, and `secret list`.

The enqueue parse refusals and drain's `.json` stripping are confirmed in code. Now locating the secret verb implementation, drain verb output, and the runtime modules.

Core CLI paths confirmed. Now the runtime modules: request-record, secrets, and the remaining bots.cjs dispatch/child-refusal sections.

Now checking the remaining modules: approval/drift wording, switch reasons, post-run scan, matcher forms, state-root layout, hook flags, and the run outcome line formats.

Approval and hook flags confirmed. Now the state-root layout, exit codes, dispatch literal check, delivery withholding, and installer drain job.

Nearly all paths verified. Remaining: the `definition-malformed` detail text, the `converged` reason, `retention.seenMarkerDays`, the drain job's throttle/backoff, `resolveIdentity` side effects, and bot-check output.

Verifying the last pieces: the chat/channel request sources (for the producer enumeration claim) and `RESULT_EVENT_UNRECORDED`'s value.

I'm continuing the review and verifying the remaining unconfirmed paths: the bots.cjs secret verb sections, `request-queue.ts`, the middle of `request-drain.ts`, and `secrets.ts`.

Now reading `secrets.ts` (the remaining unverified module) plus the option parser and a few constants.

All code paths are now verified. Re-reading the 11 docs to pin exact line numbers for the candidate findings.

Two last checks: the `child-write-refused` enforcement for secret subcommands, and `deriveIdempotencyKey` for the `git-commit:<sha>` key form.

Last verification: `REFUSAL_CAUSES` classes and the master hook flags the commit doc may omit.

One last ordering check: the vault doc claims the runner resolves the secret *after the precheck* — verifying that ordering in runner.ts.

All claims verified against the code. Compiling the findings now.

Verification summary before the report: the four named changes all check out in code — `checkEnqueue` refuses `--source chain`/`answer`/`git-commit` at exit 2 naming the producer and names the extra positional (`unexpected argument: ${ids[1]}`) at bots.cjs:397-414; drain lines strip `.json` at request-drain.ts:363,374,384; `secretPromptBytes` treats 0x03/0x04 as stop anywhere in the read at bots.cjs:2560-2564; `secretVerb`'s `list` branch returns before `ensureIdentityState` at bots.cjs:2479-2495. Everything else in the docs — exit codes, refusal lines, output formats, folder layout, keychain mechanics, drain routing, chain rules — matches code. The mismatches are all omissions:

FINDING 1
severity: P2
doc: .skilled/skills/system-skilled-bots/feature-catalog/requests/request-queue.md:18
code: .skilled/bin/bots.cjs:409
claim: `bots enqueue <id> --source <name> (--event-id <id> | --key <key>)` is the operator's entry point — presented with no constraint on the source name.
actual: `checkEnqueue` refuses `--source chain` ("written only by the drain"), `--source answer` ("written only by bots answer") and `--source git-commit` ("written only by bots enqueue --git-commit") with exit 2 at bots.cjs:409-411, and refuses a second positional with `unexpected argument: <word>` at bots.cjs:405 and `enqueue --git-commit takes no bot id` at bots.cjs:401. An operator picking one of the three natural source names gets a failed command the doc does not warn about.
fix: after the command template, add that `chain`, `answer` and `git-commit` are producer-reserved sources refused with exit 2.

FINDING 2
severity: P2
doc: .skilled/skills/system-skilled-bots/feature-catalog/requests/request-queue.md:18
code: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:32
claim: "Every producer (a typed enqueue, an answered needs-you item, a commit and one provider's event intake) writes the same request record."
actual: the enumeration is stale — chat requests (`CHAT_SOURCE = 'chat'`, conversation.ts:32, enqueued through `enqueueFromCheckout`) and chain steps (`CHAIN_SOURCE = 'chain'`, request-drain.ts:280, written by the drain) are also producers writing the same record.
fix: extend the parenthetical to include a chat message and a drain-queued chain step.

FINDING 3
severity: P2
doc: .skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md:26
code: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:126
claim: the Routing section enumerates the quarantine reasons (refusal causes, `held-needs-you`, `target-mismatch`, `retry-bound`, `result-event-unrecorded`, `decision-marker-empty`, `malformed-request`) without covering claims left by a dead drain.
actual: an entry already in `claimed/` at pass start is checked against its owner sidecar and quarantined as `claim-orphaned` when the owner pid is dead or the entry is past the five-minute grace (request-drain.ts:126, 357-367, `CLAIM_GRACE_MS` at request-queue.ts:61); the CLI also prints `bots: <name> was already claimed when this pass began; it is not redispatched` for each one (bots.cjs:879-881).
fix: add a sentence to Routing that a claim whose drain is gone is quarantined as `claim-orphaned`, never redispatched.

FINDING 4
severity: P2
doc: .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md:24
code: .skilled/hooks/shared/hook-flags.sh:99
claim: "The `bots-enqueue` hook flag, set off by `SYSTEM_BOTS_ENQUEUE_DISABLED=1`, switches the leg off."
actual: `hook_enabled` also returns disabled when the master flags `SYSTEM_HOOKS_DISABLED` or `MK_HOOKS_DISABLED` resolve truthy (hook-flags.sh:99-101), before the per-concern flag is read — an additional off switch the doc does not mention.
fix: note that the master `SYSTEM_HOOKS_DISABLED` (and legacy `MK_HOOKS_DISABLED`) also switch the leg off.

TOTAL 4
