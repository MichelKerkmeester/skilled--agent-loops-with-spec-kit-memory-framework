# Review Iteration 002

## Dispatcher
- Route: `mode=review`, `target_agent=deep-review`; lineage session `fanout-codex-1795942815799-kltu0c`.
- Target: `specs/system-skilled-bots/003-openbot-parity-build`; focus: security on frontier node `F-1-005`.
- Operator review focus addressed by tracing how a run-folder path enters retention, while checking whether cron and plist inputs reach command or XML interpreters.

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:307-329,479-497,539-546,570-573,628-644,706-742`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:306-326`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:47,511-530`
- `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts:272-295`
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:139-160`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1432-1433`
- `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:187-210,286-305`
- `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:207-238`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:193-201`

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592` -- Active from iteration 1; this security pass found no counterevidence that changes the current status. See iteration 1 for the full claim adjudication.
Finding class: cross-consumer
Scope proof: The producer `installer.ts` and CLI consumer `.skilled/bin/bots.cjs` are in the fixed review list; see iteration 1's line-level call path.
Affected surface hints: `bots schedule install` stderr; installer refusal result; callers branching on refusal reason.
Case: Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.

### P2 Findings
2. **Retention can delete a same-tail run folder outside the intended Skilled tree** -- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482` -- The record validator accepts any non-empty `evidence.runFolder` string [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:321-326`], the index stores it [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:307-329`], and retention later passes the stored path to `pruneRunFolder` [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:539-546,570-573`]. The pruning guard checks that the parent path and its resolved path end with the expected identity/runs suffix, then recursively deletes the supplied folder [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:479-497`]. It does not bind that suffix to the canonical Skilled tree. A syntactically valid local run record whose path points to an unrelated non-symlink directory with the same suffix can therefore make retention delete that directory. This requires a tampered local record, so severity is advisory.
Finding class: class-of-bug
Scope proof: `run-record.ts`, `status-index.ts`, and the rebuild path are in the fixed review list; all run-folder retention deletions flow through `executeRetention` and this guard.
Affected surface hints: `bots status --rebuild`; run-folder retention; local run-record ingestion.
Case: During rebuild, a valid record names an existing external directory whose parent ends with `.skilled/skills/.state/system-skilled-bots/<identity>/runs`; the suffix checks pass and retention recursively removes it.

## Traceability Checks
- F001 and F002 remain confirmed and active from iteration 1; no severity or status change.
- The run-folder containment concern is a separate local-state trust-boundary issue, not a seeded finding.
- The security pass checked the provided activity/status modules for path access, retention, schedule parsing, and rendering surfaces; no additional actionable mismatch was confirmed.

## Integration Evidence
- `status-index.ts:628-644` reads and validates local run records; `:307-329` copies `evidence.runFolder` into the index.
- `status-index.ts:539-546,570-573,706-742` plans retention, rechecks the target, and runs deletion after the new index is installed.
- `state-root.ts:511-530` constructs normal run folders under a resolved Skilled tree, but that canonical root is not passed to the later prune guard.

## Edge Cases
- The P2 path requires a tampered run record in local state; the state root is created with mode `0700`, and the normal `resolveRunFolder` producer returns a path under the resolved Skilled tree. That limits reach and supports P2 severity.
- Existing retention tests reject a symlink and a different identity's path [SOURCE: `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts:272-295`]; they do not cover an unrelated real directory whose path has the same expected suffix.
- The fixed-scope conflict from iteration 1 remains: `slot-lister.ts` and `contracts/refusals.md` are named by F-1-005 but absent from the 380-path review list. They remain deferred as code targets.

## Confirmed-Clean Surfaces
- `plist-render.ts:139-160` escapes XML text and dictionary keys before rendering.
- `installer.ts:1432-1433` invokes a fixed `command -v` shell expression with the adapter binary as a quoted positional argument.
- `cron-translator.ts:187-210,286-305` parses fixed cron fields and refuses over-cap translations without shell execution.
- Normal run-folder creation validates a safe run id and derives the path from `realSkilledTree` [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:511-530`].

## Ruled Out
- No XML element/key injection was found in the reviewed plist renderer.
- No shell-command injection path was found in executor pinning or cron translation.
- The symlink and different-identity retention cases are refused by the existing boundary checks and tests.

## Next Focus
- dimension: traceability
- focus area: cross-phase contract/code/test alignment for F-1-005 and the operator's parity review focus
- reason: correctness and security passes are recorded; compare named refusal contracts, phase design, CLI surfaces, and test assertions
- rotation status: next uncovered dimension for F-1-005
- blocked/productive carry-forward: productive: producer-to-consumer tracing and seeded finding IDs; blocked: fixed scope list omits `slot-lister.ts` and `contracts/refusals.md`
- required evidence: in-scope code/test line references for each named refusal or stale-shape claim, with out-of-list docs recorded as context only

Review verdict: CONDITIONAL
