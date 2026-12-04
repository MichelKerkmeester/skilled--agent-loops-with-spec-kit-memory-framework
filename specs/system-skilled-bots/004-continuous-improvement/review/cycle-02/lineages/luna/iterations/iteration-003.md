# Deep Review Iteration 003

## Dispatcher

- Session: `fanout-luna-1796345003084-kjg7y1`; iteration: 3 of 3.
- Target: the 11 bot skill documentation files in `review-scope-files.txt`, compared against the bots CLI and runtime.
- Dimension: traceability.
- Operator review focus addressed: checked the setup-record job undo identifier requirement against the documented removal behavior, and reviewed nearby setup engine code references for accuracy.
- Prior active findings carried forward: three P2 findings from iterations 1 and 2.

## Files Reviewed

- Documentation search: all 11 files listed in `review-scope-files.txt` for setup-record and undo claims.
- Direct documentation reads: `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`.
- Code: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`.

## Findings - New

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The setup engine cross-reference points at imports and a closing brace** -- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:297` -- The sentence says `channel-setup.ts` calls the setup engine for run, check, and plan, but cites lines 32-41, which are imports. Its second citation, `setup-steps.ts:359`, is the closing brace of `writeStep`; the relevant call sites are the `checkSteps`, `runSteps`, and `removalPlan` calls in `channel-setup.ts`. This leaves the documented implementation reference unable to take a reader to the claimed call path. [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:297] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:32] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:41] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1059] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1072] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1213] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:359] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:374]
Finding class: instance-only
Scope proof: the line is in the declared ARCHITECTURE.md target; the referenced lines were read directly and compared with the current call sites.
Affected surface hints: ["ARCHITECTURE calls-between-modules reference", "channel setup run/check/removal paths"]
Case: a reader follows the cited lines from the architecture claim and lands on imports and a helper's closing brace rather than the run, check, and removal calls.

## Traceability Checks

- `spec_code`: partial. The setup undo identifier behavior has no conflicting documentation claim, but the architecture's setup-engine cross-reference is stale.
- `checklist_evidence`: not applicable. This target is skill documentation and runtime behavior, not a spec acceptance checklist.

## Integration Evidence

- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:40-45` defines job undo as `{ kind: 'job'; id: string }`; `setup-steps.ts:153-177` rejects a known undo kind whose required field is missing or empty.
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1239-1242` builds `bots schedule uninstall <id>` from the recorded `undo.id`; `.skilled/bin/bots.cjs:2262` selects the `remove` mode for `bots setup --remove`.
- `channel-setup.ts:1059`, `channel-setup.ts:1072`, and `channel-setup.ts:1213` are the current check, run, and removal-plan call sites referenced by the architecture statement.

## Edge Cases

- No `steer.md` was present at iteration start.
- The code requires an id on a job undo in `setup.json`, but the in-scope guides do not show a job-undo record shape. They describe the `--remove` command and the job it reverses without asserting a conflicting schema.
- Maintainability remains unreviewed because the configured maximum is three iterations while four dimensions are configured; stop policy is `max-iterations`.

## Confirmed-Clean Surfaces

- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:581` correctly describes `bots setup --remove` as reversing setup-owned work in reverse order, including the drain job.
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2655` correctly places the setup record at `setup.json` under the identity state folder and says it holds secret names, not values.
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:340` correctly names `setup.json` as the setup record.
- `setup-steps.ts:40-45`, `setup-steps.ts:154-177`, and `first-run-setup.ts:1239-1242` consistently require and consume the job id for a recorded job undo.

## Ruled Out

- Missing job id as a documentation mismatch: no in-scope document shows a job undo record without its id or claims the id is optional; the guides only describe the generic `--remove` operation.
- Setup removal needing a user-supplied job id: `bots setup --remove` reads the recorded setup state and derives the uninstall command from its stored id; the documented command does not ask the operator to provide that id.

## Next Focus

- Dimension: maintainability.
- Focus area: not reviewed in this lineage.
- Reason: the configured maximum of three iterations has been reached.
- Rotation status: correctness, security, and traceability reviewed; maintainability remains uncovered at the cap.
- Blocked/productive carry-forward: the direct documentation-to-code and reference-to-call-site checks were productive; retain the bounded manifest and named code surfaces.
- Required evidence: a new authorized iteration budget would be needed to review maintainability.

Review verdict: PASS
