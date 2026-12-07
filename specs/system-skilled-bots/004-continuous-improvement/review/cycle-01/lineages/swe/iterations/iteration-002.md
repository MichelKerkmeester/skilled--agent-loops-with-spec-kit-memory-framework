# Review Iteration 2

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 2 of 3, status `complete`
- Session: `fanout-swe-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimensions: **security** (D2), **traceability** (D3), **maintainability** (D4)
- Focus coverage: this iteration reviewed the trust boundaries the correctness pass only read — every operator free-text path against `findSecretLiteral` (chat message, channel send, remember fact, answer text, enqueue prompt/origin), the secret-value readers (`readSecretFromPrompt`, `readSecretFromPipe`, `normalizeSecretValue`), the child-marker bars (`isBotChild`, `setupBarRefusal`, `intakeBarRefusal`, `grantsBarRefusal`, `workflowBarRefusal`, `barWords`), path containment (`isSafeSegment`, `segmentOrThrow`, `checkoutFile`, `conversationFile`, `grantFile`), `spawnSync`/`spawn` argument construction, and the intake listener's secret-name handling — plus the lazy-load and duplicated-surface maintainability of `drainVerb`'s light list, the per-verb module-load catch text and the empty-drain fast path's copied reads — and reports five findings, each tied to a file and line. Style was not reviewed.
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/bin/bots.cjs:322-330` — `isBotChild` and the marker it reads
- `.skilled/bin/bots.cjs:581-671` — `parseArgs` option-boundary handling per verb
- `.skilled/bin/bots.cjs:812-891` — `enqueueVerb` (the free-text path with no secret check) and `drainVerb`
- `.skilled/bin/bots.cjs:1192-1285` — `sendMessage`'s collect-then-prepare secret gate
- `.skilled/bin/bots.cjs:1388-1404` — `rememberVerb`'s fact secret check and its stated invariant
- `.skilled/bin/bots.cjs:1554-1598` — `channel send`'s literal check
- `.skilled/bin/bots.cjs:1873-2013` — `barWords`, the four child bars, `confirmChange`, `readTerminalLine`
- `.skilled/bin/bots.cjs:2454-2623` — `secretVerb`, `readSecretValue`, `readSecretFromPrompt`, `readSecretFromPipe`, `normalizeSecretValue`
- `.skilled/bin/bots.cjs:2830-2969` — `statusVerb`/`activityVerb`/`runsVerb` module-load surfaces
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:309-340` — `collectAllKnownSecrets`, `findSecretLiteral`, `REQUEST_PROMPT_HEADER`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:446-452` — the answer text's secret check
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:529-538` — `checkMessageSecret`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:383-389` — `grantIdFor`/`grantFile` segment enforcement
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:50,155,198` — `SECRET_NAME_PATTERN` enforcement downstream of `intake --secret`

## Findings - New

### P0 Findings

None. No security or maintainability failure that blocks a release was confirmed in this iteration.

### P1 Findings

1. **`bots enqueue --prompt` is the only operator free-text path that never runs the secret-literal check — a stored value reaches the queue file and the run prompt** -- `.skilled/bin/bots.cjs:831` -- `enqueueVerb` builds the request from `options.prompt` and hands it to `enqueueFromCheckout` with no `collectAllKnownSecrets`/`findSecretLiteral` call anywhere on the path. Every other operator free-text input is checked: chat messages through `prepareHumanMessage` → `checkMessageSecret` (`conversation.ts:536-538`), `channel send` text (`bots.cjs:1570-1574`), `remember` facts (`bots.cjs:1400-1403`, whose comment states the invariant: "a stored key would otherwise reach a prompt"), and answer text (`answer.ts:448-452`, `answer-secret`). The request record's `prompt` field is joined to the bot's standing instructions under `REQUEST_PROMPT_HEADER` (`dispatch.ts:339`), so a pasted vault literal lands verbatim in the inbox file and inside the dispatched run.
    - Finding class: `missed-validation` (boundary inconsistency)
    - Scope proof: `enqueueVerb`'s request construction is in `bots.cjs`; the three in-scope libs show where the prompt goes (`request-record.ts:240`, `request-drain.ts:397-407` passes `request.prompt` to the run, `dispatch.ts:339` joins it under the header).
    - Affected surface hints: `bots enqueue --prompt`, `QueuedRequest.prompt`, `REQUEST_PROMPT_HEADER` prompt assembly, the inbox queue file (0600), and the executor the run hands the prompt to.
    - Case: `bots secret set ci-token --store file`, then `bots enqueue nightly --source manual --key k1 --prompt "deploy with <the stored ci-token value>"` — the literal sits in `requests/inbox/rq-*.json` and inside the run's prompt block, while the same paste under `bots remember` or `bots channel send` is refused by name.
    - Claim adjudication:

```json
{
  "type": "security",
  "claim": "The enqueue prompt path lacks the secret-literal gate every sibling free-text path enforces, so a stored secret can be written into a queue file and dispatched into a bot run verbatim.",
  "evidenceRefs": [
    ".skilled/bin/bots.cjs:831",
    ".skilled/bin/bots.cjs:1400",
    ".skilled/bin/bots.cjs:1570",
    ".skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:536",
    ".skilled/skills/system-skilled-bots/runtime/lib/answer.ts:448",
    ".skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:339"
  ],
  "counterevidenceSought": "Checked enqueueVerb and its callees for any collectAllKnownSecrets/findSecretLiteral call (none on the path); checked whether request.prompt is dropped before the run (it is joined under REQUEST_PROMPT_HEADER); checked whether the four other free-text paths run the check (all four do).",
  "alternativeExplanation": "Operator-typed prompts are trusted and only event-derived text is gated. Chat messages, answers and remembered facts are operator text too and all are gated, so the boundary the code draws is 'every free-text path', not 'event text'.",
  "finalSeverity": "P1",
  "confidence": 0.62,
  "downgradeTrigger": "Downgrade to P2 if the prompt field is documented as operator-authored text exempt from the vault-literal invariant the other four paths enforce."
}
```

### P2 Findings

2. **`readSecretFromPrompt` pushes Ctrl+C / Ctrl+D into the secret once any byte is typed, instead of aborting** -- `.skilled/bin/bots.cjs:2557` -- the abort condition is `(byte === 0x03 || byte === 0x04) && bytes.length === 0`, so the control byte only stops the read at an empty buffer; after the first typed character it falls through to `bytes.push(byte)`. An operator who hits Ctrl+C to abandon the entry stores a secret with a trailing `0x03`, and a Ctrl+D mid-value inserts `0x04` — both silent, both invisible in the echo-off read, and the stored value then fails the service it was meant for with no hint why.
    - Finding class: `input-handling`
    - Scope proof: `readSecretFromPrompt` is in the reviewed file; the empty-buffer condition and the unconditional `bytes.push` are the cited lines.
    - Affected surface hints: `bots secret set` interactive entry, `promptSecret` in `setupTerminal` (which shares the reader), and every stored value written after a mid-entry interrupt.
    - Case: type `s3cr3t`, press Ctrl+C — the buffer `s3cr3t\x03` is normalized, length-checked and stored; the terminal shows the entry completing normally.

3. **`activityVerb`'s module-load failure message names the wrong module set** -- `.skilled/bin/bots.cjs:2901` -- its catch prints `bots: the status modules did not load`, copied from `statusVerb` (`bots.cjs:2838`), although the failed `Promise.all` at `bots.cjs:2894-2899` loads four modules including `activity` itself. A native-binding failure in the activity module is reported as a status-module failure, sending the operator to the wrong dependency. `runsVerb` (`:2945`) and `routinesVerb` (`:2994`) name their own sets, so the pattern is one missed rename, not a convention.
    - Finding class: `copy-drift`
    - Scope proof: the catch text and its `Promise.all` are both in the reviewed file.
    - Affected surface hints: `bots activity`, the diagnostics an operator or doctor reads on a load failure.
    - Case: a broken `activity` module import prints `the status modules did not load` while `bots status` loads the real status modules fine — the message indicts the working module.

4. **The empty-drain fast path keeps a second, unenforced copy of `drainQueue`'s pre-pass reads** -- `.skilled/bin/bots.cjs:866` -- `drainVerb` repeats `resolveBotContext` → `queueFolders` → `listClaimed`/`listInbox` ahead of `drainQueue` (`request-drain.ts:346-369`), and returns 0 only when both lists are empty. The two copies agree today, but nothing ties them: any new pre-pass work added to `drainQueue` — a third folder checked, a context field consumed, an orphan sweep tightened — is silently skipped for exactly the cases the fast path now claims are empty. The equivalence is asserted by reading both, not enforced by the code.
    - Finding class: `duplicated-surface`
    - Scope proof: both sides of the copy are in scope (`bots.cjs`, `request-drain.ts`).
    - Affected surface hints: `drainVerb`, `drainQueue`, `queueFolders`, and every future change to the pass's preamble.
    - Case: `drainQueue` gains a quarantine-age sweep in its preamble; `bots drain` still returns 0 on an "empty" inbox while the real pass would have swept — the fast path inherits no test that binds the two.

5. **The drain verb's light-load module list lives outside `LIGHT_VERBS` as a literal** -- `.skilled/bin/bots.cjs:3359` -- `LIGHT_VERBS` is the declared table of verbs that "only read a state root", but `main` special-cases `parsed.verb === 'drain'` to `[['queue','request-queue']]` beside the map instead of adding `'drain'` to it. A reader consulting `LIGHT_VERBS` for the complete list of light verbs misses the drain, and a `'drain'` row added to the map later is silently dead — the ternary always wins.
    - Finding class: `table-drift`
    - Scope proof: both the map (`bots.cjs:744-750`) and the ternary (`bots.cjs:3359`) are in the reviewed file.
    - Affected surface hints: `LIGHT_VERBS`, `loadLight`, `main`'s light-load selection, and any future verb added to the wrong table.
    - Case: a maintainer adds `['drain', [['queue','request-queue'],['conversation','conversation']]]` to `LIGHT_VERBS` expecting the drain to load `conversation`; the literal at `:3359` still resolves only the queue module.

## Traceability Checks

- `spec_code` (**core**) -- status `pass`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/bin/bots.cjs:34` (USAGE), `.skilled/bin/bots.cjs:1389` (the stated prompt-literal invariant vs the enqueue gap in R2-P1-001), `.skilled/bin/bots.cjs:322` (the child-marker doc matches `isBotChild`'s implementation), `.skilled/bin/bots.cjs:2527-2532` (the secret-value reading contract matches both readers).
  - Summary: every documented verb form, option bound, child bar and exit-code rule was walked against the parser and dispatch; the divergences found are filed as R1-P2-001, R1-P2-003 and R2-P1-001 — the verification itself is complete, so the protocol closes at pass with its deviations on record.
- `checklist_evidence` (**core**) -- status `notApplicable`, applicable: false, gateClass `hard`
  - Evidence: `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:54` — the packet's criteria table is still the scaffold's placeholder row (`AC-001 ... Unmet`), so there is no criterion checklist to carry against the reviewed behavior.
  - Summary: no authored acceptance criteria exist yet; the protocol is discharged as not applicable rather than skipped, so its status is complete for the gate.

## Integration Evidence

Checked, and named because the findings route through them:

- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:309-336` — `collectAllKnownSecrets`/`findSecretLiteral` semantics (literal values ≥ MIN_SECRET_LENGTH plus SECRET_PREFIXES); evidence for finding 1, not a reviewed target.
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:446-452` — the answer path's own secret gate, the counter-example proving the boundary.
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:388-389` — `segmentOrThrow` inside `grantFile`; path containment confirmed for `grants revoke`.
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:160,313-317` — the intake listener's secret-name resolution, refused downstream by `secret-name-invalid`.

## Edge Cases

- **Ambiguity: is `--prompt` operator-trusted text exempt from the vault-literal invariant?** Finding 1 is graded P1 at confidence 0.62 with a downgrade trigger; the four sibling checks gate the same class of text, so the inconsistent reading is filed.
- **Ambiguity: the fast-path copy is not a bug today.** Finding 4 is a maintainability finding — the two copies agree now, and the defect is the absence of anything that keeps them agreeing. Graded P2 accordingly.
- **Scope edge: `dispatch.ts`, `answer.ts`, `conversation.ts`, `state-root.ts`, `secrets.ts`, `event-intake.ts` cited, not reviewed.** Their lines show what the in-scope code consumes; no finding is claimed against them.
- **Severity edge: no P0 candidate arose**; the one P1 received the compact adjudication recorded above.
- **Target edge: `barWords`/`isBotChild` self-bypass is documented** ("a bar ... not an authentication", `bots.cjs:322-325`) — a child that clears its own marker is an accepted limitation, recorded as ruled out, not a finding.

## Confirmed-Clean Surfaces

1. **Every other operator free-text path does run the secret check.** Chat (`checkMessageSecret` via `prepareHumanMessage`), `channel send` (`bots.cjs:1570`), `remember` (`bots.cjs:1400`) and `bots answer` (`answer.ts:451`) each refuse by name before any write; the enqueue gap is one path, not a policy.
2. **All secret reads are byte-safe and argv-free.** `readSecretFromPrompt` (echo off, restored in a `finally`), `readSecretFromPipe` (first line, bounded by `SECRET_PIPE_MAX_BYTES`, EAGAIN-tolerant) and `normalizeSecretValue` (one CR stripped, trimmed, code-point count) never put a value in argv, history or a printed line.
3. **`isSafeSegment`/`segmentOrThrow` contains every path-forming id.** `conversationFile` (`conversation.ts:102`), `grantFile` (`state-root.ts:389`), `botMemoryFile` (`memory.ts:77`), request `workflowId`/`conversationId` (`request-record.ts:265,290`), `chainRunId` (`chain.ts:158,215`) and the answer item id (`answer.ts:369`) all refuse unsafe segments before joining.
4. **The child bars fire before the parser and cover every write form.** `setup` (all forms incl. `--check`), `channel` writes, `intake`, `grants` (all forms), `workflow approve`, `remember` writes, `chat` sends, `status --unregister/--rebuild`, `secret` writes and `CHILD_REFUSED_VERBS` each refuse under `isBotChild` before any state is touched; `barWords`' lenient read tracks `parseArgs` on every walked argv.
5. **`spawnSync` use is argument-array only.** The workflow checker, the cargo build, `runInteractive` and the ui binary are spawned with argv arrays and no shell, so no operand reaches a shell expansion.

## Ruled Out

- **`isBotChild` clearing.** A child that unsets `SKILLED_BOT_RUN_ID`/`AI_SESSION_CHILD` escapes the bars — acknowledged in the file's own comment as a bar, not an auth boundary.
- **`grants revoke` id traversal.** `parsed.id` is unvalidated at the CLI, but `grantFile` routes it through `segmentOrThrow('grant-id', ...)` (`state-root.ts:389`), so a `../` id throws rather than escaping the grants folder.
- **`intake listen --secret` free name.** `resolveSecret` enforces `SECRET_NAME_PATTERN` downstream (`secrets.ts:155`), so an unsafe name refuses as `secret-name-invalid`, same class as the secret verb's own check.
- **`enqueue --delivery` silently dropped.** Not an option — `ENQUEUE_OPTIONS` (`bots.cjs:193`) has no `delivery` entry, so the parser refuses it before it can be ignored.
- **`collectAllKnownSecrets` under `process.env` vs `resolveEnv`.** The check scans the shell env plus the state-root vault resolved under the job env; a secret existing only in the job's own env vars is a marginal, undocumented case, not a filed defect.

## Next Focus

- Dimension: all four — convergence/deepen pass
- Focus area: re-verify the iteration-1 P1s against the answer producer (`answer.ts` enqueue path and `setRunWorkflow`), sweep `chain.ts` progress writes for a second silent-stall class adjacent to R1-P1-001, and confirm no P2 hardened into a P1 across passes
- Reason: all four dimensions are now covered; the last pass should deepen the two state-machine findings and record any severity adjustments rather than open new surfaces
- Rotation status: correctness reviewed (score 0.30); security/traceability/maintainability reviewed this pass (score 0.60)
- Blocked/productive carry-forward: productive — boundary-walking the free-text paths found the secret-check gap; keep pairing each surface with its sibling enforcement
- Required evidence: file:line for every claim, plus the counterevidence read for each P1
- Recovery note: none

Review verdict: CONDITIONAL
