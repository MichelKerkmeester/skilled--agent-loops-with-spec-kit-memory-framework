# Review Iteration 2

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 2 of 3, status `complete`
- Session: `fanout-deepseek-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto`
- Dimension: **security** (D2)
- Focus coverage: this iteration reviewed the operator focus in the security dimension — the claim and drain paths of the request pipeline (`claimRequest`, `writeOwner`, `orphanedClaimDetail`, `finishRequest`, `quarantineRequest`, `pruneSeenMarkers`), the seen-marker exclusivity, the child-write refusal matrix, and the secret read path. It adds one new P2, carries the iteration-1 P1 as active, and records one direction that counterevidence downgraded rather than reported. Style was not reviewed.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:56-180` — claim grace, enqueue and the seen marker
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:269-328` — `pruneSeenMarkers`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:330-529` — `listClaimed`, `writeOwner`, `claimRequest`, `orphanedClaimDetail`, `readClaimed`, `finishRequest`, `releaseClaim`, `retryRequest`, `quarantineRequest`, `atRetryBound`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:343-468` — the pass, the target guard, orphan quarantine, `remaining`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:259-295` — record validation at the claim boundary
- `.skilled/bin/bots.cjs:286-360` — `isBotChild`, `CHILD_REFUSED_VERBS`, `checkActorOptions`
- `.skilled/bin/bots.cjs:1888-1980` — the four pre-parser child bars
- `.skilled/bin/bots.cjs:2530-2623` — the secret read path (prompt, pipe, normalize)
- `.skilled/bin/bots.cjs:3300-3345` — dispatch order and the child-refusal gates

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. `R1-P1-001` (an operator enqueue can claim the `answer` producer's dedupe slot and the lost resume is reported as queued) remains **active** and is carried forward; it forces this iteration's verdict. The security reading of the same defect adds no separate finding: the producer gate is `checkEnqueue` alone (`.skilled/bin/bots.cjs:397-410`) and the post-commit leg's `git-commit` source is unowned in exactly the same way, which is evidence for the existing finding rather than a second one.

### P2 Findings

1. **The claim's owner sidecar is only ever removed by request name, so a crash leaves a token that can lock a request out of dispatch permanently** -- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:385` -- `writeOwner` creates the sidecar exclusively and treats any sidecar whose pid is alive as a live claim, while `orphanedClaimDetail` has no age fallback once a pid is present (`:428-437`). Every path that finishes a claim removes the sidecar *after* the rename (`finishRequest` `:461-465`, `releaseClaim` `:468-472`, `quarantineRequest` `:500-517`), so a drain that dies between the rename and the removal leaves a sidecar no request refers to. Nothing collects it: `listClaimed` filters `.owner.json` out (`:349-351`), and `writeOwner` removes a stale sidecar only when its pid is dead. If that pid is later recycled by any live process, `claimRequest` answers `claim-lost` for that name forever, so a re-created request with the same id can never be claimed or quarantined, while the drain still exits 0 because `remaining` counts the inbox only (`request-drain.ts:467`).
    - Finding class: `claim-token-lifecycle`
    - Scope proof: all cited sites are in `request-queue.ts` and `request-drain.ts`, both in the declared scope; the pid-based liveness rule is the module's own (`pidAlive`, `:370-378`).
    - Affected surface hints: `bots drain`, `bots enqueue` (after a seen-marker prune), `runtime/lib/request-queue.ts` (`writeOwner`, `claimRequest`, `orphanedClaimDetail`, `finishRequest`), and the drain's exit status.
    - Case: a drain finishes a request and is killed after `rename(claimed/N, done/N)` but before `removeOwner`; the sidecar for `N` naming the drain's pid stays. Weeks later the same event is replayed after `pruneSeenMarkers` removed its marker, so the same request id lands in the inbox; by then the recorded pid belongs to an unrelated process, so `ownerPid` reads a live pid, `writeOwner` returns `claim-lost` on every pass, and the request sits in the inbox while every drain pass exits 0 and only prints `already claimed when this pass began` for a *different* name.

## Traceability Checks

- `spec_code` (**core**) -- status `pass`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:119-120` (the reason is documented as "a request whose target is another repository"), `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388-393` (the guard compares identity only).
  - Summary: the drain's documented target rule matches its implementation, which is why the target-path direction below is ruled out rather than reported.
- `checklist_evidence` is not run in this iteration; iteration 3 carries the packet's acceptance criteria against the setup undo records.

## Integration Evidence

- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:175-192` — `ensureIdentityState`, which `queueFolders` calls; it creates thirteen folders at mode `STATE_DIR_MODE` for every identity-scoped read path, which is why the claim folders exist before the first enqueue.
- `.skilled/skills/system-skilled-bots/runtime/lib/identity.ts:105-107` — `identityKey`, the identity comparison the drain's target guard uses.
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:169-171` — the origin of the keychain refusal carried by `R1-P2-001`.

## Edge Cases

- **Contradiction resolved by counterevidence: the request's `target.path` is validated and then ignored.** `request-record.ts:44-48` calls the target "the repository identity beside the checkout path it was enqueued from", and `:278-280` validates the path as absolute, but `drainQueue` compares only the identity (`request-drain.ts:388-393`) and always runs in `input.checkoutRoot` (`:398`). The drain's own doc comment states the rule as "a request whose target is another repository" (`:119`), so the path is provenance, not a dispatch target. Reported as ruled out below, not as a finding.
- **Partial evidence: a torn owner sidecar.** An unreadable sidecar reads as `pid === null` and is taken over (`request-queue.ts:395-397`), which is the correct recovery for a claim that died before its rename; it is recorded here so the P2 above is not read as claiming that *every* stale sidecar is harmful.
- **Severity edge: the P2 is availability, not disclosure.** The state root is owner-only, so no finding claims a cross-user boundary; the defect is that a legal crash sequence can permanently deny one request its only dispatch path.
- **No new P0 or P1** arose, so no Hunter/Skeptic/Referee pass was required this iteration.

## Confirmed-Clean Surfaces

1. **The seen marker is a real exclusive-create lock.** `enqueueRequest` writes the request to `tmp/` first, then the marker with `flag: 'wx'` (`request-queue.ts:155-170`), so a duplicate is detected before anything reaches the watched folder, and a failed rename leaves the marker in place deliberately (`:171-179`) — the module's "lost rather than run twice" claim holds.
2. **One folder at a time.** Every state change is one `renameSync` between sibling folders (`:128-137`), and `claimRequest` writes the owner sidecar before the rename (`:415-421`), so a second consumer is refused at the sidecar rather than racing the rename.
3. **The child-write matrix has no gap for a write verb.** Checked every verb against `CHILD_REFUSED_VERBS` (`.skilled/bin/bots.cjs:286`) plus the per-verb gates: `remember` write forms (`:3313-3317`), `chat` send (`:3321-3324`), `status --unregister/--rebuild` (`:3327-3330`), `secret` non-list (`:3339-3342`), `channel` non-read (`:2190`), `setup` (`:2244`), `grants` (`:3283`, and the bar refuses even `list`), `workflow approve` (`:3277`), `intake` (`:2386`). The remaining open forms are reads, `ui`, and `workflow check`.
4. **The secret read restores the terminal in a `finally`.** `.skilled/bin/bots.cjs:2543-2566` sets raw mode, reads byte by byte and restores raw mode and prints the newline in `finally`, so a throwing read cannot leave the terminal raw; the piped form bounds its read at `SECRET_PIPE_MAX_BYTES` (`:2603-2605`) and the value is bounded again in code points (`:2619-2621`).
5. **Event fields cannot forge prompt lines.** `renderEventFields` (`request-record.ts:316-331`) drops any field the allow-list does not name and rewrites every control character in a kept value to one space, so a provider payload cannot start a line of its own in a queued prompt.

## Ruled Out

- **Dispatch against the wrong checkout.** `target.path` is recorded and never used for dispatch; the drain's documented rule is identity-scoped (`request-drain.ts:119-120`), and the record's path is provenance. Ruled out as a defect, with the documentation cited above.
- **A stolen claim through a torn sidecar.** An unreadable sidecar is taken over (`request-queue.ts:395-397`), but the request it names is in `claimed`, not `inbox`, so the following rename returns `claim-lost` and the taker removes only its own sidecar (`:418-420`).
- **Unbounded secret intake.** The prompt form reads one byte at a time and the pipe form refuses past 65,536 bytes (`bots.cjs:2603`), and both normalize to 16,384 code points (`:2619`).
- **`readQuarantineReasons` throwing on a torn reason file.** The unguarded `JSON.parse` (`request-queue.ts:525-529`) has no production caller — the drain and status paths use `quarantineByReason`, which guards (`:532-552`) — so no reachable failure exists.

## Next Focus

- Dimension: traceability
- Focus area: the first-run setup engine in `first-run-setup.ts` and `setup-steps.ts` — each step's undo record, `--check` claims versus what a real run does, and the packet's acceptance criteria for the setup surface
- Reason: security review of the queue produced one state-lifecycle P2 and cleared the enforcement surfaces; the setup steps are the largest unread scope (1860 lines) and the only part of the target that mutates the host (launchd jobs, config, runtime dependencies)
- Rotation status: correctness and security reviewed; traceability next, and maintainability will be covered as a residual pass inside iteration 3 if budget allows
- Blocked/productive carry-forward: productive — reading the module doc comments as claims and testing each against its implementation (the `target` and `target-mismatch` wording) both confirmed the implementation and prevented a false P1
- Required evidence: file:line for each undo step, plus the counterevidence for any step claimed to be missing
- Recovery note: none

Review verdict: CONDITIONAL
