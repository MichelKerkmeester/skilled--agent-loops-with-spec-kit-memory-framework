# Deep Review Report

## 1. Executive Summary

- **Overall verdict: FAIL.** The terminal evidence and scope gates passed, but the coverage gate failed because maintainability remains unreviewed at the three-iteration cap.
- **hasAdvisories:** false. The verdict is FAIL due to the required coverage gate; four active P2 documentation findings remain.
- **Counts used by the verdict:** P0=0, P1=0, P2=4.
- **Adversarial self-check:** no active P0 or P1 findings were raised, so no Hunter/Skeptic/Referee adjudications were required. All four active findings are P2 with documentation and code line evidence.
- **Review scope:** 11 bot skill documentation files and references, checked against `.skilled/bin/bots.cjs` and named `runtime/lib/*.ts` surfaces.
- **Stop reason:** `maxIterationsReached`. The configured stop policy is max-iterations; the convergence score was telemetry and did not stop the loop early.
- **Dimension coverage:** 3/4 (0.75): correctness, security, and traceability reviewed; maintainability not reviewed.
- **Operator review focus:** Places where the bots skill documentation disagrees with the runtime and the bots CLI as they are now. Check every concrete claim (a verb, flag, option, exit code, refusal or error line, default, file path, state folder, env variable, setup step) against `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`. The latest code changes to verify in the docs: bots enqueue now refuses `--source answer` and `--source git-commit` (exit 2, naming the producer) beside `--source chain`, and names an extra positional word; a malformed drained request id no longer keeps its `.json` suffix; the secret prompt aborts on Ctrl+C or Ctrl+D even after a byte is typed; bots secret list writes no state; a setup record job undo needs its id. Report only mismatches you can tie to a doc file and line plus the code file and line that contradicts it: a wrong or stale claim, a missing refusal or exit code, a command that would fail as written, or a broken cross-reference. Do not report style or wording preferences.

## 2. Planning Trigger

`/speckit:plan` is required because the terminal coverage gate failed. The evidence and scope gates passed. The findings below are P2 documentation corrections; maintainability coverage needs a separately authorized review budget if the operator wants all configured dimensions covered.

### Planning Packet

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id":"R1-P2-001","severity":"P2","title":"The enqueue command reference omits reserved source refusals","dimension":"correctness","file":".skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43"},
    {"id":"R2-P2-001","severity":"P2","title":"The README says no mode or command runs bots secret list","dimension":"security","file":".skilled/skills/system-skilled-bots/README.md:49"},
    {"id":"R2-P2-002","severity":"P2","title":"The secret error list omits prompt aborts as a no-input case","dimension":"security","file":".skilled/skills/system-skilled-bots/USER-GUIDE.md:2474"},
    {"id":"R3-P2-001","severity":"P2","title":"The setup engine cross-reference points at imports and a closing brace","dimension":"traceability","file":".skilled/skills/system-skilled-bots/ARCHITECTURE.md:297"}
  ],
  "remediationWorkstreams": [
    {"title":"Document reserved enqueue sources and exit 2","findingIds":["R1-P2-001"],"priority":"P2"},
    {"title":"Correct secret command access and prompt cancellation documentation","findingIds":["R2-P2-001","R2-P2-002"],"priority":"P2"},
    {"title":"Repair setup engine call-site references","findingIds":["R3-P2-001"],"priority":"P2"}
  ],
  "specSeed": "Align the bots skill command references with the current CLI/runtime behaviors and repair stale setup engine source references.",
  "planSeed": [
    "Update the enqueue reference to state that chain, answer, and git-commit are reserved sources refused with exit 2.",
    "Clarify that secret set and forget are writes refused in a bot run while secret list is a metadata-only read that creates no state folders.",
    "Add Ctrl+C/Ctrl+D after typed input to the secret-no-input prompt case, including exit 2.",
    "Replace the architecture setup imports/closing-brace references with the current runSteps, checkSteps, and removalPlan call sites."
  ],
  "findingClasses": ["instance-only"],
  "affectedSurfacesSeed": [
    "run-queue-and-answer command reference and enqueue CLI validation",
    "README secret command summary and bot-child secret command boundary",
    "USER-GUIDE secret error reference and bots secret set terminal prompt",
    "ARCHITECTURE calls-between-modules reference and channel setup run/check/removal paths"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

### P0

None.

### P1

None.

### P2

1. **R1-P2-001 — The enqueue command reference omits reserved source refusals**
   - Evidence: `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43` gives the command form without the reserved-source refusals. `.skilled/bin/bots.cjs:409-411` refuses `chain`, `answer`, and `git-commit`; `.skilled/bin/bots.cjs:310` and `:3317` produce exit 2. `USER-GUIDE.md:2394` documents the current behavior correctly.
   - Impact: a reader can substitute a reserved value for `<name>` and expect enqueue to proceed.
   - Recommendation: document the reserved values and exit code in the command reference, or link the row to the existing user-guide explanation.
   - Disposition: active; finding class `instance-only`.
   - Scope proof: all 11 manifest docs were searched for the reserved source names; the omission is limited to the command reference row.
   - Affected surface hints: run-queue-and-answer command reference; bots enqueue CLI validation.

2. **R2-P2-001 — The README says no mode or command runs bots secret list**
   - Evidence: `.skilled/skills/system-skilled-bots/README.md:49` groups `set`, `list`, and `forget` and says no mode or command runs them. `.skilled/bin/bots.cjs:3363` keeps `list` open in a bot run; `:2479-2492` reads and prints the listing before `:2495` creates state folders. `runtime/lib/secrets.ts:884-892` reads index metadata only. `USER-GUIDE.md:1724` correctly lists `bots secret list` among child-readable forms.
   - Impact: the README misstates the bot-child command boundary.
   - Recommendation: distinguish the operator-only writes (`set` and `forget`) from the metadata-only `list` read.
   - Disposition: active; finding class `instance-only`.
   - Scope proof: all 11 manifest docs were searched for secret-list and child-run claims.
   - Affected surface hints: README secret command summary; bot-child secret command boundary.

3. **R2-P2-002 — The secret error list omits prompt aborts as a no-input case**
   - Evidence: `USER-GUIDE.md:2474` gives the empty-pipe `secret-no-input` case. `.skilled/bin/bots.cjs:2560-2564` treats Ctrl+C/Ctrl+D as prompt abort bytes even after input; `:2591` maps the stopped prompt to `secret-no-input`, and `:2503-2505` prints the refusal and exits 2.
   - Impact: the error reference omits the current terminal-prompt cancellation path.
   - Recommendation: add the Ctrl+C/Ctrl+D prompt case, including after typed input and exit 2.
   - Disposition: active; finding class `instance-only`.
   - Scope proof: the manifest docs were searched for `secret-no-input`, Ctrl+C, and Ctrl+D; the guide lists the pipe case but not the prompt-abort condition.
   - Affected surface hints: USER-GUIDE secret error reference; bots secret set terminal prompt.

4. **R3-P2-001 — The setup engine cross-reference points at imports and a closing brace**
   - Evidence: `ARCHITECTURE.md:297` cites `channel-setup.ts:32-41`, which are imports, and `setup-steps.ts:359`, which closes `writeStep`. Current calls are `channel-setup.ts:1059` (`checkSteps`), `:1072` (`runSteps`), and `:1213` (`removalPlan`); `setup-steps.ts:374` begins the `runSteps` implementation.
   - Impact: readers following the architecture citation do not land on the claimed call path.
   - Recommendation: update the references to the run, check, and removal-plan call sites and the runSteps implementation.
   - Disposition: active; finding class `instance-only`.
   - Scope proof: the architecture line and cited/current code lines were read directly.
   - Affected surface hints: ARCHITECTURE calls-between-modules reference; channel setup run/check/removal paths.

## 4. Remediation Workstreams

### P0 and P1

None.

### P2 Documentation Corrections

1. Update `run-queue-and-answer.md:43` with the reserved source refusal behavior and exit 2.
2. Correct `README.md:49` to distinguish secret writes from the child-readable list operation.
3. Extend `USER-GUIDE.md:2474` with Ctrl+C/Ctrl+D prompt abort behavior and exit 2.
4. Correct `ARCHITECTURE.md:297` to reference the current setup engine call sites.

### Quality Gate Recovery

The coverage gate failed because maintainability was not reviewed before the configured cap. A later review needs a larger iteration budget to cover the remaining configured dimension.

## 5. Spec Seed

- Align the enqueue reference with the current reserved-source refusals and exit status.
- Describe the secret-list child access boundary and prompt cancellation behavior accurately.
- Repair the stale setup engine references in the architecture guide.
- Decide whether a follow-up review should increase the iteration cap to cover maintainability.

## 6. Plan Seed

- Patch the four documented locations named in the Active Finding Registry.
- Verify each revised claim against its cited CLI/runtime behavior and retain a doc check for each.
- Run a follow-up review with enough iterations to cover maintainability if complete dimension coverage is required.

## 7. Traceability Status

| Protocol | Status | Evidence | Unresolved drift |
|---|---|---|---|
| `spec_code` | partial | Three iterations compared documentation with current CLI/runtime lines. | Four active P2 mismatches remain. |
| `checklist_evidence` | notApplicable | The declared target is skill documentation and runtime behavior. | None; no acceptance checklist is part of this target. |
| `skill_agent` | pending | Not evaluated in this bounded review. | Overlay protocol not covered. |
| `agent_cross_runtime` | pending | Not evaluated in this bounded review. | Overlay protocol not covered. |
| `feature_catalog_code` | pending | Not evaluated in this bounded review. | Overlay protocol not covered. |
| `playbook_capability` | pending | Not evaluated in this bounded review. | Overlay protocol not covered. |

`AC_COVERAGE`: exempt; the review target type is `files`.

## 8. Deferred Items

- Maintainability was not reviewed because `maxIterations=3` was reached with one configured dimension still uncovered.
- No Review Depth Schema v2 search ledger was captured; the iteration records use the legacy v1 shape.
- The resource map was absent from the target spec folder, so resource-map coverage was skipped.

## Dimension Expansion Map

| Dimension | Status | Iteration |
|---|---|---:|
| correctness | reviewed | 1 |
| security | reviewed | 2 |
| traceability | reviewed | 3 |
| maintainability | not reviewed | — |

No pivots or expansion frontier were recorded.

## 9. Search Ledger

*No search-depth state captured (legacy v1 record)*

The reducer reports no search debt, candidate coverage, ruled-out candidates, or clean-search proof rows.

## 10. Audit Appendix

### Convergence and Coverage

- Stop reason: `maxIterationsReached`.
- Configured threshold: 0.10; observed convergence score: 0.75 as telemetry only.
- Dimension coverage: 3 of 4 (0.75); the coverage terminal gate failed with `missing-dimensions`.
- Terminal evidence gate: pass (`all-findings-cited`).
- Terminal scope gate: pass (`all-findings-in-scope`).
- Terminal coverage gate: fail (`missing-dimensions`).
- Active findings: P0=0, P1=0, P2=4.

### Ruled-Out Claims

- Extra enqueue positional argument: current CLI names the unexpected word and no in-scope documentation line contradicts it.
- Malformed drained request identifier suffix: the runtime strips `.json`; the in-scope guide uses a generic placeholder without a contradictory suffix claim.
- Secret value exposure through listing: the list returns and prints metadata, not values.
- Secret-list state mutation: the CLI returns from the list branch before `ensureIdentityState`, and the runtime only reads the index.
- Setup record job undo identifier mismatch: the in-scope guides do not show a job-undo record shape or claim the id is optional. The runtime requires and consumes the stored id; the documented generic `bots setup --remove` command does not ask the operator for it.

### Sources Reviewed

- Documentation manifest: `.skilled/skills/system-skilled-bots/SKILL.md`, `README.md`, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, `USER-GUIDE.md`, `skilled-bot-creation/references/bot-definition.md`, `skilled-bot-execution/references/approval-ladder.md`, `skilled-bot-execution/references/messaging-channels.md`, `skilled-bot-execution/references/run-queue-and-answer.md`, `skilled-bot-scheduling/references/schedule-lifecycle.md`, and `skilled-bot-status/references/status-and-inbox.md`.
- CLI and runtime evidence: `.skilled/bin/bots.cjs`; `runtime/lib/request-drain.ts`; `request-queue.ts`; `secrets.ts`; `setup-steps.ts`; `first-run-setup.ts`; and `channel-setup.ts`.

### Core Protocols

- `spec_code`: partial; current documentation mismatches remain active.
- `checklist_evidence`: not applicable to this target.

### Overlay Protocols

- `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, and `playbook_capability`: pending and not evaluated.
