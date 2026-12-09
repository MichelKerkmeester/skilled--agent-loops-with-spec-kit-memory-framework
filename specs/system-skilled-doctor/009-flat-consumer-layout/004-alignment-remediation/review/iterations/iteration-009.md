# Review Iteration 009

**Run**: 2026-12-08T17:29:46.897Z | **Iteration**: 9 of 10 | **Mode**: review | **Agent**: deep-review
**Focus**: cross-reference closure — remediation packet shape and rank for every active row, plus the open question of `R2-P1-001`'s remediation class
**Dimension label**: correctness (dispatch header); executed as the cross-reference closure that strategy §12 named. All four configured dimensions completed by iteration 8.

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs:990-1022` — `writeStateIfChanged`'s full field set (`keys` at `:998`, `regeneratePending` at `:1016`)
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:6170-6192` — the capture writer and its five-field state literal at `:6179-6185`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs:4358-4376` — `isCaptureRestricted`, the token-segment guard at `:4371-4375`
- `.skilled/skills/system-skilled-doctor/references/overlays.md:75` — the state-write and `REGEN` invariant
- `.skilled/skills/system-skilled-doctor/references/overlays.md:486,490` — the regeneration-step and `sync-state.json` write rules
- `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60` — the T011 row
- `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md:109` — the `needs_review` disclosure
- `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:1,35-50,160-178` — interpreter, exit-code contract, import block
- `.skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs:212,220` — `regeneratePending` assertions
- `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1530,1647` — `state.keys` assertions

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. One prior P1 is withdrawn; see Edge Case 1 and the resolution record below.

### P2 Findings

None new.

## Resolution: `R2-P1-001` WITHDRAWN

**`R2-P1-001` was a false positive and is withdrawn at P1.** Its two claims both fail against current content.

**Claim 1 — "aborts on its own parse error".** The cited checker declares its own interpreter on line 1: `#!/usr/bin/env python3` [SOURCE: .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:1]. The file's mixed appearance is a bash comment block wrapped around a Python body (`sed` at `:160-178` shows `except ImportError as error:`), never a shell program. `bash -n` on a Python script therefore reports a syntax error by construction, so exit 2 from `bash -n` at `:169` carried no information about whether the checker runs. It runs: invoked directly on `.skilled/commands/doctor/overlay.md` it produced a well-formed `comment-hygiene/v1` document and exit 2 with `"status": "skipped", "reason": "unknown language"`.

**Claim 2 — "cannot exit 0 for any file".** False. Exit 0 on both T011 input files, zero findings, on two separate invocations:

```
check-comment-hygiene.sh overlay-engine.cjs            -> exit 0, 0 output lines
check-comment-hygiene.sh overlay-engine-fixtures.cjs   -> exit 0, 0 output lines
```

The exit 2 that iteration 2 and iteration 5 both anchored on is the documented all-skipped code, not a crash: `2  every file was skipped (excluded directory, directory or unknown language, ...)` [SOURCE: .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:42]. It fires because a `.md` file names no language, and T011 never asked for one — the row reads "Run the sk-code checks on both code files (`$E`, `$T`)" [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60].

**T011 therefore reproduces.** `quality-gate.cjs` over both named files reports `findings: 0` with `comment-hygiene RAN_CLEAN P0 required`, `conflict-markers RAN_CLEAN`, `secrets RAN_CLEAN`, `syntax-cjs RAN_CLEAN` [SOURCE: .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs]; the standalone checker exits 0 on each file. The row's stated evidence — "exit 0 for each file on both checks" — is accurate as written.

**Root error.** A parse-only probe was applied to a file whose declared interpreter is not the one probed, and the resulting exit code was read as evidence of a runtime failure. Iteration 5 then "re-confirmed" the finding by re-running the same wrong probe (`bash -n`), which is why it survived seven iterations. The lesson is in strategy §8 and the ineffectiveness in §9.

**Effect on the run**: active P1 count falls from 5 to 4. `checklist_evidence` keeps one P2 (`R2-P2-001`) but loses the P1.

## REMEDIATION PACKET

Ranked by consequence. Two rows share one fix site; the packet is four fixes, not four independent ones.

### Rank 1 — `R1-P1-001` (P1, correctness): a capture drops the recorded `setKeyOnItem` keys
- Fix site: `overlay-engine.cjs:6179-6185`, add `keys: state.keys` to the literal. The writer accepts and persists it at `:998` (`if (Object.keys(sortedKeys).length > 0) body.keys = sortedKeys;`).
- Case: an entry set holds `setKeyOnItem`, an apply records `keys`, the user edits the live file and captures; `keys` is gone, so the next `apply` re-adds an object key the user removed. Documented against at `overlays.md:490` — "one that writes it as version 1 drops the records of the items and values the `json-entry` overlays wrote".
- Evidence still owed: a regression test. `state.keys` is asserted only across an apply [SOURCE: .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1647] and a simulated older engine [SOURCE: .skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs:1530]; no test captures between them. Until one exists, the fix is unpinned by the suite.

### Rank 2 — `R6-P1-001` (P1, security): a capture clears the pending-regeneration record
- Fix site: same literal, add `regeneratePending: state.regeneratePending` (writer at `:1016`).
- Case: a `regenerate` step fails, `apply` records `regeneratePending` and exits non-zero, `status` prints `REGEN` and fails; a capture in that window writes state without the flag, the next `apply` prints `0 changed` and never reruns the steps, so a documented failure becomes a silent pass.
- Evidence still owed: a regression test. `regeneratePending` appears in exactly one test file and only against the `status --json` report [SOURCE: .skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs:212], never the state file. The state-file half of that contract is entirely unpinned.

- Ranks 1 and 2 are one edit in one region. They stay separate rows because the consequences differ (silent data resurrection versus silent status pass) and because a reviewer closing one may not notice the other; iteration 6 already rejected treating them as a single row.

### Rank 3 — `R2-REFINE-001` (P1, traceability): the documented invariant the capture path breaks
- No separate fix. Both citations are live against current content: `overlays.md:75` states "`apply` records the state right after it writes the destinations, before any `regenerate` step runs. When a step fails, the state says so, and the next `apply` runs the steps again", and `overlays.md:490` forbids dropping the `keys` record.
- Closes with ranks 1 and 2. Owes nothing further.

### Rank 4 — `R1-P1-002` (P1, correctness): the capture token guard matches ancestor path segments
- Fix site: `overlay-engine.cjs:4371-4375`. `paths` carries `inputPath` and `sourceRelative(...)`, and `:4374` tests `value.toLowerCase().includes('token')` against the whole path string, so a legitimate file under a directory named `token`/`tokens` is refused.
- Why it ranks last: iteration 3 established that this test is a strict superset of the read guard's basename test, so it over-blocks and can never under-block. The consequence is a refused capture with a `Next:` line, not a credential leak.
- Evidence still owed: a decision on the intended predicate (basename, matching `isTokenName`, versus path) against the documented rule at `overlays.md:185-188`, and a test naming an ancestor directory. It shares a predicate family with `R3-P2-001`, so one predicate revision could close both.

### P2 rows and what each still owes (9)

| Row | Owes |
|---|---|
| `R2-P2-001` `needs_review=8` against six named IDs | A documentation fix at `implementation-summary.md:109`; verified live this iteration |
| `R3-P2-001` `protectedPaths` accepts a backslash path and a null byte | Same predicate revision as `R1-P1-002` rank 4; promotion trigger unchanged |
| `R4-P2-001` the secret-name rule re-derived at five sites | Deciding whether `isRefusedAdoptName` becomes exported; the shared guard test cannot reach it |
| `R5-P2-001` base-copy marked-section destination classified `live-edited` | Nothing new; `pinnedSha256` optional confirmed in iteration 6 |
| `R7-P2-001` hook entry points unnamed in every routing surface | One row each in `overlay.md`'s flag table, `_routes.yaml` and `README.md` |
| `R8-P2-001` `auditVendoredTree`'s doc contract stranded above `unownedVendoredJudge` | Moving the block from `:8416-8426` to `:8478`; one-line class |
| `R8-P2-002` pre-commit remedy names `apply --adopt` for an env-named path | Replacing the remedy string; `isRefusedAdoptName` already refuses it |
| `R1-P2-001` containment checks case-sensitive while naming folds case | Not re-read this iteration; carried unchanged |
| `R1-P2-002` `loadState` key validation only on the `files` map | Not re-read this iteration; carried unchanged |

## Traceability Checks

| Protocol | Status | Evidence |
|---|---|---|
| `checklist_evidence` | partial (raised) | T011 now reproduces: the checker exits 0 on each named code file and `quality-gate.cjs` reports `comment-hygiene RAN_CLEAN` with `findings: 0`. This retires the P1 that held the protocol's failure open [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md:60], [SOURCE: .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:1]. It stays `partial` for the unchanged reason: T013's disclosure is still short by two (`R2-P2-001`, [SOURCE: specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md:109]). |

The four protocols already resolved (`spec_code`, `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability`) were not re-run this iteration and are left out of the record rather than marked pending. No protocol result regressed.

## Integration Evidence

No external integration surface was re-reviewed this iteration; `R7-P2-001`'s routing-surface evidence stands as iteration 7 recorded it (`.skilled/commands/doctor/overlay.md`, `.skilled/commands/doctor/assets/_routes.yaml`, `.skilled/commands/doctor/README.md`, `.skilled/skills/system-skilled-doctor/references/overlays.md`). The `quality-gate.cjs` and `check-comment-hygiene.sh` invocations above are the two `sk-code` tooling surfaces this iteration executed rather than read.

## Edge Cases

1. **A P1 concluded from a parse-only probe.** `bash -n` answers "does the shell grammar accept these bytes", which is the wrong question for a file whose shebang names Python. The finding it produced was wrong in both halves for seven iterations. Resolved by execution, not by re-reading: ruling recorded above, direction added to strategy §10. A future iteration must not treat a `bash -n` failure on a non-shell file as evidence of anything.

2. **Whether `R2-P1-001` was an engine-adjacent fix or a packet-documentation fix** — the question strategy §12 left open. Answer: neither. There is no defect, so there is no fix; the only artefact that changes is the review's own record. Had the finding been real, the classification would have been packet documentation: the row's evidence sentence was correct and the script was correct, so nothing in the engine or the script needed to change.

3. **A capture's untouched-field contract is unpinned by the suite.** The search for a test pairing `capture` with `keys` or with `regeneratePending` returned none, while `state.keys` is asserted across an apply and `regeneratePending` only against the `status` report. This is not filed as a separate P2: it is the missing evidence of ranks 1 and 2, and filing it separately would double-count one defect surface. Recorded as each row's owed evidence instead.

4. **Two P2 rows carrying a `R1-P2-00N` id shape.** The registry holds nine P2s whose ids follow two conventions (iteration-prefixed triplets and `R<N>-<SEV>-<NNN>`). The ids below the two I re-read are carried as the registry holds them rather than renumbered, because the iteration file and gateway records are write-once and a renumber would break every prior citation.

## Confirmed-Clean Surfaces

- `writeStateIfChanged`'s field handling at `:990-1022` — every optional field is written conditionally on content, and the whole-file comparison at `:1018` keeps a no-op rewrite from churning bytes.
- The capture writer's own sequence at `:6171-6179` — overlay write, then state write, so a failed capture leaves the recorded hash untouched (iteration 3's false-positive profile, unchanged).
- `R2-P1-001`'s disputed script: parses and runs under its declared interpreter, honours a documented four-way exit contract, and exits 0 on both T011 inputs.

## Ruled Out

- **The comment-hygiene checker cannot exit 0** — false; exit 0 on both T011 inputs, and `quality-gate.cjs` runs it as `RAN_CLEAN`. Direction retired to strategy §10.
- **A third dropped state field in the capture literal** — not re-entered; closed in iteration 6 against the full `loadState` field list, and the literal still carries exactly `pin`, `files`, `links`, `items`, `sets`.
- **A second capture call site carrying the same literal** — the literal's `record.key`/`record.sourcePath` shape matches one call site; no second writer exists to fix in parallel.
- Directions listed in strategy §10 (the `--adopt` allowlist asymmetry, `isTokenName` itself, the two write conventions, the layout-link `replaces.path` escape, the lock-file deletion protocol, `pruneEmptyDirs`, the `repin --stage` router omission, the relayout backup skip, the two marked-section data-loss hypotheses, `agent_cross_runtime` drift) all stayed closed.

## SCOPE VIOLATIONS

None. No review target, config, registry, reducer output, dashboard, report, command, skill, canonical agent or runtime mirror file was modified. The `quality-gate.cjs` and `check-comment-hygiene.sh` invocations are read-only probes against named files.

## Verdict

Four P1 rows remain active (`R1-P1-001`, `R1-P1-002`, `R2-REFINE-001`, `R6-P1-001`) with no P0. The withdrawn `R2-P1-001` reduces the count without changing the class, since ranks 1 and 2 are a live silent-state-loss pair on one line.

## Next Dimension

Iteration 10 (final): close the packet. Re-read the rank-1/rank-2 fix site once against whatever content it then holds, confirm the three carried P2 rows, and hand synthesis the packet as ranked above with each row's owed evidence stated — no new discovery.

Review verdict: CONDITIONAL
