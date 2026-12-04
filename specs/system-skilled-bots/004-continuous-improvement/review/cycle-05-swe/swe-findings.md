I'll start by loading the matching skill and mapping the test/lib layout.

Mapping which test files exercise the weighted lib files.

Router resolved: `sk-code-review` + `sk-code-skilled`. Loading the review packet's contract, then diving into the weighted files.

setup-steps.ts read. Now checking which of its exports are actually exercised anywhere in tests.

Now finding which test files exercise `drainQueue`, `routeOutcome`, `formatDrainLine`, `followChain` and the quarantine constants.

`routeOutcome` and `formatDrainLine` are never imported by any test. Checking whether their behaviors are exercised indirectly, and what the race/chain drivers do.

The `drainQueue` hits may be for `channel-queue.ts` (a different module). Pinpointing which files import from `request-drain.js`.

request-drain has indirect coverage via queue-support helpers. Checking chain.vitest.ts and resume.vitest.ts for `followChain`, `awaiting-decision`, and `HELD_REASON` coverage.

Chain coverage is thorough. Checking remaining request-drain gaps: `awaiting-decision-hold`→HELD_REASON, `formatDrainLine` output assertions, `remaining`, and the `runId === null` guard on env refusals.

`formatDrainLine` and `held-needs-you` are covered. Found one gap in request-drain (env-refusal `runId === null` guard, `remaining` field). Moving to secrets.ts.

secrets.ts read. Now scanning secrets.vitest.ts structure before reading the relevant parts.

Thorough coverage so far. Reading the rest of secrets.vitest.ts for weak spots.

Secrets tests are solid — noted the cross-process `finishedAt` comparison as a flaky-risk and `secretNameFromEnvKey`'s round-trip guard as untested. Now answer.ts.

Now scanning answer.vitest.ts structure to map coverage against answer.ts's branches.

Coverage list is broad. Checking specific answer.ts branches: `isSafeSegment` guard, `answeredBy` record stamp, and the no-resume unlink of a queued request.

`isSafeSegment(itemId)` at answer.ts:369 is the only traversal guard before `acquireItemLock` (which doesn't sanitize) — and no test sends an unsafe itemId. Checking the expiry test's time handling.

Let me run a systematic anti-pattern scan across all weighted test files: try/catch in tests, real sleeps, Date.now usage, and conditional expects.

Timers restored properly. Now channel-setup.ts — the largest weighted file.

channel-setup.ts mapped. Now scanning channel-setup.vitest.ts's structure to map coverage.

channel-setup coverage looks strong. Checking two remaining gaps: `installerJobs.installed` hold semantics and the job `enable`→`uninstall` rollback path.

The `installerJobs` hold semantics and enable-fail rollback are covered in installer.vitest.ts. Now checking first-run-setup.ts exports against its test file's describe list.

First-run-setup coverage is extensive. Let me do two final targeted checks: untested exports in first-run-setup, and bots.cjs verb coverage vs the CLI test files.

Reply rules were already loaded earlier in this session. Two last coverage checks — the `bots secret` verb surface and which CLI verbs the tests actually invoke.

`bots secret` is never invoked at CLI level — secretVerb internals (`readSecretFromPrompt`, `normalizeSecretValue`, env resolution) have no coverage. Checking what `transcript`, `refresh`, `ui`, `open`, `send`, `listen` do in bots.cjs and whether they're reachable.

`secretVerb` and its entire helper stack have zero CLI coverage — a real cluster. Checking `transcriptVerb`, `refreshVerb`, and the four try/catch bodies flagged earlier before writing the report.

All four try/catch sites are proper try/finally cleanup — not findings. `transcriptVerb` and `refreshVerb` confirmed untested. Last check: `drainVerb`'s use of `remaining` and the `--scheduled` path.

`drainVerb` does consume `remaining` and `claimedAtStart` — checking whether any test asserts those lines, plus `backing off`.

All four try/catch sites are legitimate try/finally cleanup. `transcriptVerb` and `refreshVerb` confirmed untested; `drainVerb`'s `remaining > 0`/`claimedAtStart` lines are never asserted (only the `remaining: 0` case at installer.vitest.ts:934). Audit complete — emitting the report.

REPLY RULES: loaded this turn (rules loaded earlier in session)

FINDING 1
severity: P1
file: .skilled/bin/bots.cjs:2477
evidence: `function secretVerb(rt, parsed, checkoutRoot, resolveEnv)` — no test file contains `['secret', …]` argv; the only 'secret' hit in cli-*.vitest.ts is a printed help line (cli-channel-setup.vitest.ts:303). Helpers `readSecretValue`/`secretPromptBytes`/`readSecretFromPrompt`/`readSecretFromPipe`/`normalizeSecretValue` (2554–2666) are likewise unreachable from any test.
claim: The entire `bots secret set|forget|list` verb is untested: name validation (2479), the `--store keychain` host check before reading (2517), prompt/pipe reading, `\r` strip + `.trim()` + length cap in `normalizeSecretValue` (2657–2666), the forget `leftover` exit-1 path (2542–2546), and the `SECRET_USAGE_REASONS` 2-vs-4 exit-code mapping (2531). Mutations that survive: delete `text.trim()` at :2660 → whitespace-padded values stored and every later resolve mismatches silently; delete the `endsWith('\r')` strip at :2659 → CRLF-piped tokens corrupted; drop backspace/abort bytes in `secretPromptBytes` → broken interactive entry.
fix: Add a cli-secret.vitest.ts driving `runCli('secret','set',…)` with piped stdin covering: trailing-CRLF normalization, whitespace trim, empty/too-long refusals, `forget` on held vs absent secret (both messages + exit codes), `list` empty and populated, and `set --store keychain` refusal when no keychain program.

FINDING 2
severity: P1
file: .skilled/bin/bots.cjs:1062
evidence: `function transcriptVerb(chat, json)` — 'transcript' never appears in any test argv; the four `['chat', …]` invocations (manual-ok, park-bot, nobody, ghost) never pass `--transcript`.
claim: `bots chat --transcript` output is fully untested: the `(no reply yet)` marker from `unansweredIds` (:1074), the `skippedLines`/torn-line stderr warning (:1064-1067), the timestamp `.replace(/\.\d+Z$/,'Z')` (:1072), and the `--json` document. Mutations that survive: drop the unanswered-marker, drop the torn warning, or stop stripping milliseconds — every test still passes.
fix: Plant a conversation file with an answered pair, an unanswered human line, a malformed line and a torn tail; assert the human/bot heads, `(no reply yet)`, the skipped-lines warning text, second-precision timestamps, and the `--json` shape.

FINDING 3
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:369
evidence: `if (!isSafeSegment(itemId))` — grep over all tests shows unsafe itemIds (`../x`) exercised only for conversation/channel-link/workflow-approve APIs, never for `answerItem`; answer.vitest.ts contains no unsafe-id case.
claim: `isSafeSegment` is the sole traversal defense before `acquireItemLock`, whose `lockPath` (needs-you.ts:689) joins raw `${itemId}.lock` unsanitized. Mutation: delete the guard → `bots answer "../x"` writes and locks a file outside needs-you/ — a silent security regression no test catches.
fix: Add an answerItem test with `itemId: '../escape'` asserting an `item-unknown`-class refusal and that no lock file appears outside the needs-you directory.

FINDING 4
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:510
evidence: The `resume === false` branch unlinks `resumeRequestFile(stateRoot, identity, itemId)`; the only two `resume: false` call sites in answer.vitest.ts (:983, :1173) never pre-plant a resume request, so the unlink path never executes.
claim: A `resume: false` answer over an already-queued resume request must remove that request; the code does it but no test proves it. Mutation: delete the `unlinkSafe(resumeRequestFile(…))` → the stale queued resume survives and the bot runs again on an answered item — a real re-dispatch bug.
fix: In the explicit-`no` test, `resumeRequestFile`-plant a queue entry before answering with `resume: false` and assert the resume file is gone afterward.

FINDING 5
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:181
evidence: `pending.set(item, outcome.reason)` gated by `pending.get(item) === undefined && outcome.runId === null`; every env-refusal test (executor-unavailable, env-refusal naming) drains an item whose runId is null.
claim: The `runId === null` clause is what keeps a post-run failure — already settled by `failed()` — out of the env-refusal put-back list. Mutation: drop the clause → a failed run with runId set also lands in `pending` → the item is put back after quarantine → silent re-dispatch. No test feeds an env-refusal outcome with a non-null runId.
fix: Drive `routeOutcome`/`drainQueue` with an outcome `{ runId: 'r1', causes: [{cause:'executor-unavailable'}] }` and assert the item is not re-pended.

FINDING 6
severity: P2
file: .skilled/bin/bots.cjs:2839
evidence: `async function refreshVerb` — dispatched only via `bots inbox --with …`; `['inbox',` argv in tests covers `--json`, `status`, `--all` but never `--with`.
claim: The `--with status,activity,routines` fan-out — per-part capture, error→code:1 containment, `{version:1, parts}` JSON, unconditional `return 0` — is untested. Mutations that survive: invert the part-name matching, drop a part's stderr capture, or exit non-zero.
fix: Run `bots inbox --with status` in a planted state and assert `parts.inbox.code`/`parts.status.code`, that stdout of each inner verb is captured verbatim, and that a failing part doesn't stop the others.

FINDING 7
severity: P2
file: .skilled/bin/bots.cjs:898
evidence: `if (remaining > 0) { …return rt.runner.EXIT_CODES.runFailure }` and the `claimedAtStart` warning loop (:895-897); the only test asserting these fields expects both empty (`{lines: [], claimedAtStart: [], remaining: 0}` at installer.vitest.ts:934); 'remain in the watched'/'already claimed' appear in zero tests.
claim: The non-empty `claimedAtStart` warning and the `remaining > 0` → stderr + `runFailure` exit path are unasserted. Mutations that survive: `remaining > 0` → `false`, exit `runFailure` → `refused` or 0, `claimedAtStart` emptied — `bots drain` then silently misreports leftover work.
fix: Leave one undrainable (env-refusal) item in the inbox plus one pre-claimed item, run `bots drain`, and assert the two stderr lines and the `runFailure` exit code.

FINDING 8
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts:120
evidence: `expect(lostClaims).toBeGreaterThan(ROUNDS / 2)` across `ROUNDS = 50` spawned `node --import tsx` children (900s timeout).
claim: The assertion is probabilistic: it depends on process scheduling actually splitting the claims, so a quiet/serialized CI box can produce ≤25 lost claims and fail spuriously; it can also pass while the interleaving is degenerate.
fix: Assert the deterministic invariant (exactly one claimer per item across rounds, `won + lost === ROUNDS`) and keep `lostClaims > 0` as a smoke bound, or drop the count assertion entirely.

FINDING 9
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:536
evidence: `expect(elapsed).toBeGreaterThanOrEqual(1_900)` wall-clock measures a lock-wait; the same file's :57-58 uses a 15s `Atomics.wait` spin barrier in the ANSWER_CHILD; secrets.vitest.ts:353-355 compares `finishedAt` ordering across two spawned processes; cli-intake.vitest.ts:57-62 runs a 20s deadline + 50ms `setTimeout` poll.
claim: Four tests assert real-time ordering/duration; on a loaded or slow host they flake in both directions (premature wake → elapsed <1900; stalled child → missed finishedAt ordering; 20s deadline overrun).
fix: Prefer event-based synchronization (poll the lock-file/flag existence in a loop like cli-channel.vitest's pairChat pattern) or widen margins and mark the ordering assertions as observational; at minimum move them to the process project with explicit long timeouts.

FINDING 10
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1073
evidence: `if (checked.ok && checked.value.some((row) => row.state !== 'done' && row.state !== 'skipped'))` gates `manualLines` + the slack `slackCreateLink` print gated by `options.channel === 'slack'` (:1075); every test asserting the sheet/link plants pending steps — none asserts the sheet is absent on an all-done rerun or that a telegram run never prints the Slack create link.
claim: Mutations that survive: drop the `some(…)` gate → the manual sheet prints on a fully-completed rerun; drop the `=== 'slack'` gate → every channel prints the Slack manifest link. Also `handshakeStep.check` at :692 (`entry.by === 'setup'`): mutation to bare `entry !== undefined` lets an operator-performed ('found') handshake skip verification with no test catching it.
fix: Run `setupChannel` once to completion then rerun and assert no `## Manual steps` content and no `api.slack.com` line in output; plant a handshake record with `by: 'found'` and assert check reports missing so apply re-verifies.

TOTAL 10
