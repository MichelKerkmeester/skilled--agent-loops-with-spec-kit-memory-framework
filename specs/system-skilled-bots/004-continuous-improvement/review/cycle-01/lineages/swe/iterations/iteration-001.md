# Review Iteration 1

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 1 of 3, status `complete`
- Session: `fanout-swe-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimension: **correctness** (D1)
- Focus coverage: this iteration reviewed the operator focus in the correctness dimension — verb and option parsing (`parseArgs`, `parseChannel`, `checkEnqueue`, `checkActorOptions`, `missingValue`, `barWords`), the per-verb lazy module loading (`LIGHT_VERBS`, `loadLight`, `loadRuntime`), the empty-drain fast path in `drainVerb`, the exit code each outcome returns, and the enqueue/claim/drain pipeline (`enqueueRequest`, `claimRequest`, `writeOwner`, `orphanedClaimDetail`, `drainQueue`, `followChain`) plus the first-run setup step/undo machinery (`runSteps`, `appliedEntry`, `checkedEntry`, `removalPlan`, `removeFirstRun`) — and reports five findings, each tied to a file and line. Style was not reviewed.
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/bin/bots.cjs:1-3530` — full file: USAGE/VERB_SPECS, `missingValue`, `parseArgs`, `parseChannel`, `checkEnqueue`, `checkActorOptions`, enqueue/drain/answer/grants/skill/remember/secret/schedule/status/activity/routines/runs/inbox/chat/channel/setup/intake/workflow/ui verbs, `barWords` and the child bars, `main` dispatch and the entry point
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:1-557` — enqueue, seen-marker prune, claim/owner sidecar, finish/release/retry/quarantine, orphan detection
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:1-468` — route table, `appendReply`, `chainLinkOf`, `queueReadySteps`, `followChain`, `drainQueue`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:1-392` — key/id derivation, `buildRequest`, `validateRequest`, `renderEventFields`, `eventMatchesStart`
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:280-502` — `checkedEntry`, `appliedEntry`, `writeStep`, `runSteps`, `checkSteps`, `removalPlan`, `outcomeExit`, `SETUP_EXIT`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:740-870,1202-1357` — the drain-job step's entry-before-enable ordering and the remove path

## Findings - New

### P0 Findings

None. No correctness failure that blocks a release was confirmed in this iteration.

### P1 Findings

1. **A chain step that parks on a needs-you item completes on resume but never advances its chain — the workflow halts silently** -- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:319` -- `followChain` advances a chain only for a request whose `source === CHAIN_SOURCE` or whose `kind === 'run'` with a non-chat source. The resume that `bots answer` enqueues for a parked run is `kind: 'resume'`, and `buildRequest` forces every resume to `source === ANSWER_SOURCE` (`request-record.ts:221-229`), so a resumed request can never carry `chain`. Inside a chain, `chainLinkOf` also cannot identify it: `parseChainKey` reads `idempotencyKey`, which for a resume is the bare needs-you item id (`request-record.ts:230-232`), not a `chainKey`. The drain only calls `followChain` when the outcome is `completed` (`request-drain.ts:450`), the parked run's `awaiting-decision` correctly skips it, but the subsequent resume's `completed` outcome takes the `done` route and `followChain` returns `[]` at the `kind !== 'run'` guard before `progress.completed` is ever updated — so `planChain` never sees the step complete and no dependent step is ever queued.
    - Finding class: `state-machine-gap`
    - Scope proof: `request-drain.ts` and `request-record.ts` are both in the declared review scope; the resume source enforcement and the `followChain` gates are the cited sites.
    - Affected surface hints: `followChain`, `chainLinkOf`, `queueReadySteps`, `readChainProgress`/`writeChainProgress`, `planChain`, `answerItem` (the resume producer), and every multi-step `*.workflow.yaml` whose step bots can end a run `awaiting-decision`.
    - Case: a workflow `w` has steps `s1 -> s2`; the `s1` bot's run ends `awaiting-decision` on item `ny-9`. The drain finishes the request (`done`), correctly follows no chain. `bots answer ny-9 ok` enqueues a `kind:'resume', source:'answer', idempotencyKey:'ny-9'` request; the resumed run completes. The drain takes the `done` route, calls `followChain`, which returns `[]` at `request.kind !== 'run'` — `progress.completed` still lacks `s1`, `s2` is never queued, and the chain run stalls forever with no record, no quarantine and no error.
    - Claim adjudication:

```json
{
  "type": "correctness",
  "claim": "A chain step that parks on a needs-you item and is resumed by its answer completes without ever advancing the chain: the resume request is structurally incapable of matching followChain's gates, so the workflow silently stalls.",
  "evidenceRefs": [
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:306",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:319",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:450",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:273",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:221",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:230"
  ],
  "counterevidenceSought": "Checked whether a resume request may carry source 'chain' — buildRequest refuses it (resume requires ANSWER_SOURCE). Checked whether the answer path enqueues anything other than kind 'resume' — it does not. Checked whether progress.completed is advanced anywhere outside followChain/queueReadySteps — it is not. Checked whether parseChainKey could match a resume's idempotencyKey — the resume key is the bare item id, not a chain key.",
  "alternativeExplanation": "Chain resumption after a decision is deliberately handled by a separate mechanism outside the drain. Nothing else writes chain progress, and the drain module doc says 'A run the drain dispatched that completes may continue a declared workflow chain' — the completed resume is exactly such a run.",
  "finalSeverity": "P1",
  "confidence": 0.7,
  "downgradeTrigger": "Downgrade to P2 if a workflow step bot is contractually unable to end a run awaiting-decision, making the stall unreachable."
}
```

2. **A recycled pid keeps a dead claim alive forever, and a stale sidecar can wedge an inbox entry on permanent `lost-claim`** -- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:430` -- `orphanedClaimDetail` decides a claim is live by `pidAlive(pid)` alone: a sidecar whose pid now belongs to any live process makes the claimed entry read as in-flight on every pass, with no fallback on the `claimedAt` the sidecar records. `CLAIM_GRACE_MS` covers only claims with no sidecar (`request-queue.ts:437`). The same absolute trust sits in `writeOwner`'s EEXIST recovery (`request-queue.ts:396-397`): an inbox entry left with a sidecar by a claimant that died before the rename is reported `claim-lost` forever while the recycled pid lives, and `drainQueue` skips it on every pass (`request-drain.ts:373-375`). On macOS, pids wrap and are reused, so "the pid is alive" does not imply "the claiming drain is alive".
    - Finding class: `liveness`
    - Scope proof: `request-queue.ts` is in scope; the drain's consumption of the two helpers is cited from the in-scope `request-drain.ts`.
    - Affected surface hints: `writeOwner`, `ownerPid`, `pidAlive`, `orphanedClaimDetail`, `claimRequest`, the `claimedAtStart` orphan pass in `drainQueue`, and the seen marker of an event whose request never drains.
    - Case: a launchd drain claims `rq-x`, dies mid-run, and its pid is reassigned to a long-lived daemon. Every later pass calls `orphanedClaimDetail`, finds `pidAlive(pid)` true, returns null and skips the entry: `rq-x` sits in `claimed/` forever — never retried, never quarantined, only a stderr notice each pass. The same recycled pid on a stale sidecar beside an inbox entry makes every pass report `lost-claim` without ever claiming it.
    - Claim adjudication:

```json
{
  "type": "correctness",
  "claim": "Owner liveness is decided by process-kill existence alone, so pid reuse converts a dead drain's claim into a permanently live one; the entry is then invisible to the orphan pass forever.",
  "evidenceRefs": [
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:371",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:396",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:430",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:437",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:360",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:373"
  ],
  "counterevidenceSought": "Read orphanedClaimDetail and writeOwner for any age check on a sidecar'd claim (none: claimedAt is written but never read); checked whether the no-sidecar path's CLAIM_GRACE_MS covers it (it does not — it only applies when ownerPid returns null); checked whether any other pass expires live-pid claims (none found).",
  "alternativeExplanation": "Pid reuse is treated as out of scope because a recycled pid matching an old claim is vanishingly rare. The consequence class — a request permanently stuck and never resolved — is the same class the orphan pass exists to fix, and the fix surface (claimedAt) is already recorded.",
  "finalSeverity": "P1",
  "confidence": 0.58,
  "downgradeTrigger": "Downgrade to P2 if the design accepts pid-existence as sufficient liveness and treats permanent claim stalls as an operator-maintenance issue rather than a queue defect."
}
```

### P2 Findings

3. **`bots workflow check` filters out every FAIL whose id is not `workflow*`, so a checker exit 1 can become a verb exit 0** -- `.skilled/bin/bots.cjs:3091` -- `WORKFLOW_LINE` keeps only `workflow`, `workflow-steps`, `workflow-chain` and `workflow.<reason>` ids before the exit is computed (`bots.cjs:3114-3125`). The checker (`bot-check.cjs`) also emits `definition`, `config`, `reserved-id`, `executor-bounds`, `isolation`, `posture`, `identity-missing`, `schedule` and `routine-floor-15-minutes` failures with exit 1. When those are the only failures, `findings` holds no FAIL and the verb prints `INFO: workflow: no bots/<workflow-id>.workflow.yaml file to check` and returns 0 (`bots.cjs:3120-3125`) while the checker it spawned reported a failing checkout. The docstring's contract — "1 when one fails" — does not re-scope "one" to workflow findings.
    - Finding class: `exit-code-contract`
    - Scope proof: `WORKFLOW_LINE`, the findings filter and the return are all in the reviewed file; the checker's id list is cited as context for what is dropped.
    - Affected surface hints: `bots workflow check`, CI or doctor gates that trust its exit code, and every non-workflow finding class the shared checker emits.
    - Case: a checkout with a malformed `bots/mybot/BOT.md` (checker: `FAIL: definition: mybot parses as ...`, exit 1) and no workflow file — `bots workflow check` prints the INFO line and exits 0.

4. **A record write that fails after a successful apply silently drops the step's undo provenance; the rerun records the work as `found` with `undo: null`** -- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:389` -- `runSteps` calls `step.apply()` before `writeStep` (`setup-steps.ts:387-397`), so when the apply ran but the record write fails, the outcome is `failed` with the work already done and nothing recorded. On the rerun, the step's `check` finds the work done and `checkedEntry` writes `{state: done, by: 'found', undo: null}` (`setup-steps.ts:288-299`), because the failed write left no `existing` entry. `removalPlan` skips anything not `{by: 'setup', undo: non-null}` (`setup-steps.ts:496-499`), so `--remove` can never reverse that step: an installed job or edited file is permanently attributed to the operator.
    - Finding class: `lost-undo`
    - Scope proof: `runSteps`, `appliedEntry`/`checkedEntry` and `removalPlan` are all in the reviewed `setup-steps.ts`; the file's own comment ("a step must not run when its undo could not be written", `setup-steps.ts:354-355`) states the invariant the ordering violates.
    - Affected surface hints: every `SetupStep` applied through `runSteps` — the first-run scope's config, bot, drain-job and tool steps — and `removeFirstRun`'s plan.
    - Case: the drain step's sibling step applies (say a config write lands), `updateSetupScope` throws on a full disk, the run reports `failed`; the rerun checks live state, records `by: 'found'`, `bots setup --remove` later keeps the file it cannot prove setup wrote.

5. **`bots secret list`, a documented read, creates the identity state tree** -- `.skilled/bin/bots.cjs:2472` -- `secretVerb` calls `rt.stateRoot.ensureIdentityState(stateRoot, id)` unconditionally, and `ensureIdentityState` `mkdirSync`s the state root, the index and every identity folder (`state-root.ts:175-199`). The file's own convention is that reads create nothing: `listVerb` "prints an empty list rather than making one" (`bots.cjs:1064-1066`) and the secret group comment frames the verbs as reads and writes of the vault. `bots secret list` on a fresh checkout prints `bots: no secrets stored` while having created the whole `state/<identity>/` subtree as a side effect.
    - Finding class: `read-writes`
    - Scope proof: the call site and the list branch are in `bots.cjs`; `state-root.ts` is cited only to show what the call does.
    - Affected surface hints: `bots secret list`, the identity state layout, and any test or cleanup that assumes reads leave no folders.
    - Case: `bots secret list` in a repo with an identity and no prior state returns `bots: no secrets stored` (exit 0) and leaves `state/<identity>/{requests,secrets,...}` on disk.

## Traceability Checks

- `spec_code` (**core**) -- status `partial`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/bin/bots.cjs:34` (USAGE is the operator contract), `.skilled/bin/bots.cjs:3096` ("1 when one fails" docstring vs the `workflow.*` filter), `.skilled/bin/bots.cjs:2472` (read verb writing state), `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:20` (the documented "a run that completes may continue a chain" vs the resume gap).
  - Summary: the documented verb forms match the parser for every verb walked; three documented behaviors diverge from the code and are filed as findings 1, 3 and 5 — the check itself is complete, the contract text remains open until adjudicated against the findings.
- `checklist_evidence` (**core**) -- not run this iteration; deferred to iteration 2, which carries the packet's acceptance criteria against the reviewed behavior and closes both core protocols.

## Integration Evidence

Checked, and named because the findings route through them:

- `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-45` — `EXIT_CODES` (`completed 0`, `runFailure 1`, `usage 2`, `refused 4`, `awaitingDecision 5`), the vocabulary every exit in this iteration was measured against.
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:175-199` — what `ensureIdentityState` actually creates; evidence for finding 5, not a reviewed target.
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:99-112` — the `routine-starts-cron-not-first` refusal that refuted a suspected `routinesVerb` defect (ruled out below).
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:166-176,419-427` — the full id set the checker emits and the `usage`/`checker-error` exit-2 lines; evidence for finding 3.
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:50,155,198` — `SECRET_NAME_PATTERN` and where `secret-name-invalid` is enforced downstream of the verbs.

## Edge Cases

- **Ambiguity: a chain step reaching `awaiting-decision`.** Finding 1 is graded P1 at confidence 0.70 with a downgrade trigger: if the workflow contract forbids a step run from parking, the resume gap is unreachable. Nothing in the drain or the runner restricts the outcome kind by request source, so the reachable reading is filed.
- **Ambiguity: pid reuse probability.** Finding 2 is graded P1 at confidence 0.58 — the defect is a permanent stall once triggered, but the trigger requires both a dead drain and a recycled pid. The entry also prints a `claimedAtStart` notice each pass, so the claimed-folder wedge is loud but never resolves; the inbox wedge is louder still (`lost-claim` every pass) and equally permanent.
- **Scope edge: `bot-check.cjs`, `state-root.ts`, `secrets.ts` cited but not reviewed.** Their lines are used only to show what the in-scope code consumes; no finding is claimed against them.
- **Severity edge: no P0 candidate arose**, so no Hunter/Skeptic/Referee pass was needed; both P1s received the compact adjudication recorded above.
- **Target edge: the recently-added empty-drain fast path was the stated focus.** It was read as current state and is recorded under Confirmed-Clean Surfaces — it performs the same context/folder/claimed/inbox reads `drainQueue` performs first and returns only when both lists are empty.

## Confirmed-Clean Surfaces

1. **The empty-drain fast path is behaviorally equivalent to a full pass on an empty queue.** `.skilled/bin/bots.cjs:866-870` repeats the reads `drainQueue` performs first — `resolveBotContext` (`request-drain.ts:346`), `queueFolders` (`:349`), `listClaimed`/`listInbox` (`:357`, `:369`) — and returns 0 exactly when both lists are empty, the same case where the orphan loop, the claim loop and the `remaining` counter have nothing to do. A non-empty `claimed/` falls through to the real drain, so orphan quarantine is never skipped.
2. **The claim/owner sidecar protocol is consistent under normal races.** `writeOwner`'s `wx` + dead-pid removal (`request-queue.ts:389-400`) makes exactly one claimant win a contested name; a crash between `writeOwner` and the rename leaves a self-healing stale sidecar that a later claim removes after the dead-pid check. The hole is only the live-pid trust, filed as finding 2.
3. **The drain's retry/quarantine table is internally consistent.** `routeOutcome` + the `stop`/`done`/`retry`/`quarantine` switch (`request-drain.ts:169-190, 424-465`) put a `stop` request back with no attempt counted, quarantine a chat request instead of re-answering it, and bound retries at `RETRY_BOUND` — each documented rule lands on its documented route.
4. **`runSteps`'s drain-job ordering is correct.** The `job:drain` entry lands between install and enable (`first-run-setup.ts:773-793`), so a killed run still owns its job on the rerun and a refused enable undoes the install; `appliedEntry` keeps `existing.undo` when the apply returns no undo field (`setup-steps.ts:310`).
5. **`secretVerb` name validation precedes any state write.** `SECRET_NAME_PATTERN` is checked at `bots.cjs:2456-2459` before config, identity or `ensureIdentityState` run, so a malformed name costs no folders.

## Ruled Out

- **`routinesVerb` reading a cron routine's next fire only from `starts[0]`.** `.skilled/bin/bots.cjs:3032` checks `routine.starts[0]?.kind === 'cron'`, but `routine.ts:111` refuses any routine whose single cron start is not first (`routine-starts-cron-not-first`), and an all-cron list trivially has cron first — so a live cron start is always `starts[0]` and no misreport is reachable.
- **`bot-check.cjs` `usage`/`checker-error` FAIL lines being dropped by `WORKFLOW_LINE`.** Those ids exit 2, which `workflowVerb` routes through `CHECKER_LINE` and returns 2 on (`bots.cjs:3106-3113`); only exit-1 findings are filtered, which is filed as finding 3.
- **`readQuarantineReasons` throwing on a torn reason file.** `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:525-529` does an unguarded `JSON.parse(readFileSync(...))` where `quarantineByReason` (`:532-552`) tolerates the same tear under `UNREADABLE_REASON` — but the export has no caller in the repository, so the hazard is latent rather than an active defect.
- **The `intake listen` / `schedule install` port-bound split and the `--key` dedupe-slot claim.** Both are real but already filed by the sibling lineage; not re-reported here.

## Next Focus

- Dimension: security + traceability
- Focus area: trust boundaries the correctness pass only read — secret-value handling (`readSecretFromPrompt`/`readSecretFromPipe`, `collectAllKnownSecrets`, `findSecretLiteral`), the child-marker bars (`isBotChild`, `setupBarRefusal`, `intakeBarRefusal`, `grantsBarRefusal`, `workflowBarRefusal`), `checkoutFile`'s symlink walk, the intake listener's secret-name handling, and `spawnSync` argument construction — plus closing `spec_code` and `checklist_evidence` at a complete status.
- Reason: iteration 1 established the queue's claim lifecycle and the chain state machine; the bars and secret paths are where the same file:line discipline decides whether untrusted input crosses a boundary.
- Rotation status: correctness reviewed (score 0.30); security next, then maintainability
- Blocked/productive carry-forward: productive — reading producers against the request lifecycle found both P1s; keep tracing state transitions, not just validators
- Required evidence: file:line for every claim, plus the counterevidence read for each P1
- Recovery note: none

Review verdict: CONDITIONAL
