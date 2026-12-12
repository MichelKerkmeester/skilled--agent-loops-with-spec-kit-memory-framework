# Iteration 9: Recovery pass, function-level maintainability and integration

## Dispatcher
- Iteration 9 of 10, native executor, STUCK RECOVERY (last two ratios 0.03 and 0.04). The iteration number matches the JSONL count (8 iteration records, so this is 9).
- Granularity changed from whole files to single functions: the hub scorer's keyword match, the loop vocabulary class, the mode-registry loop entry, the drift checker's family count, the command doc and the v2.3.0.1 changelog claims.

## Dimension
maintainability (recovery), with an integration cross-check on hub routing.

## Files Reviewed
- `.skilled/skills/system-deep-loop/hub-router.json:17-18`, `:31-35`, `:44-49`
- `.skilled/skills/system-deep-loop/mode-registry.json` (loop entry: `workflowMode` loop, `packet` deep-loop, `toolSurface`, `aliases`)
- `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json` (all 7 cases)
- `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/lib/canary-router.cjs:57`, `:72-90`, `:271-278` (context only; outside the 33-file scope)
- `.skilled/commands/deep/loop.md:1-61`
- `.skilled/skills/system-deep-loop/command-metadata.json` (`/deep:loop` entry)
- `.skilled/skills/system-deep-loop/changelog/v2.3.0.1.md:13-30`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:370-373`, `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:114`, `.skilled/commands/deep/assets/deep-loop.yaml:17-23`, `:52` (to check the changelog claims)
- `.skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs:90-97`, `:372` (context only; outside the 33-file scope)

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **The loop-aliases keyword `deep-loop` matches the hub's own name, so prompts that name only the hub route to the loop mode instead of deferring** -- .skilled/skills/system-deep-loop/hub-router.json:45 -- The hub contract at `hub-router.json:18` says a prompt naming only the hub "scores zero modes and takes the defer outcome instead of guessing a loop". The scorer folds hyphens to spaces and matches substrings (`canary-router.cjs:74-75`, `:83-89`). That makes the new loop keyword `deep-loop` ("deep loop") a substring of four of the five `hub-identity` keywords (`hub-router.json:48`: `system-deep-loop`, `deep-loop-workflows`, `deep loop workflows`, `deep loop workflow`). A scratch `scoreModes` probe gave `loop` a score of 4 for each of those four, and 0 for `depth-capped frontier`. The live front door agrees. `node .skilled/bin/compiled-route.cjs --hub system-deep-loop` returned `"action":"route","workflowMode":"loop"` for "use the system-deep-loop skill", for "which deep loop workflow fits this task" and for "deep-loop-workflows". The registry marks the loop mode `mutatesWorkspace: true`. The canary fixture has no hub-identity case (its 7 cases are single-research, single-review, loop-single-route, one-turn-clarify, zero-signal-defer and the two reject cases), so no fixture catches this. Before the loop mode existed, no research or review keyword contained "deep loop", so this change introduced the defect.
   Finding class: routing contract violation (vocabulary overlap between a mode class and the hub discovery class)
   Scope proof: in scope through `hub-router.json` and `canary-cases.v1.json` (both in the 33-file list). The scorer code is context only.
   Affected surface hints: hub-router.json loop-aliases keywords (drop the bare `deep-loop` or rely on `deep loop mode` and `/deep:loop`); canary-cases.v1.json (add a hub-identity defer case); compiled routing artifacts rebuilt from the hub router
   Case: the prompt "use the system-deep-loop skill" goes to compiled-route.cjs with --hub system-deep-loop and returns action route, workflowMode loop, when hub-router.json line 18 requires defer.

```json
{"type":"routing_contract","claim":"Prompts naming only the system-deep-loop hub route to the loop mode because the loop-aliases keyword deep-loop is a substring of hub-identity keywords after hyphen folding, violating the defer contract at hub-router.json:18.","evidenceRefs":[".skilled/skills/system-deep-loop/hub-router.json:18",".skilled/skills/system-deep-loop/hub-router.json:45",".skilled/skills/system-deep-loop/hub-router.json:48",".skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/lib/canary-router.cjs:83"],"counterevidenceSought":"Looked for a canary case or a pre-scoring step that strips hub identity; the fixture has none, and the live compiled-route.cjs output routed to loop for three hub-only prompts.","alternativeExplanation":"The hub owner may intend a bare hub name to open the loop mode; nothing in hub-router.json, ROUTER.md or the changelogs says so, and line 18 says the opposite.","finalSeverity":"P1","confidence":0.9,"downgradeTrigger":"Downgrade to P2 if the hub contract is amended to make the loop mode the hub-name default, or if a later routing stage is shown to defer these prompts before dispatch."}
```

Compact skeptic and referee: the skeptic argued that the defect only misroutes and never mutates, because `/deep:loop` still asks for a situation and an execution mode (`loop.md:13`, `:35`). The referee accepted that this limits the harm, but kept P1. The result breaks a stated contract (`hub-router.json:18`) on a reachable caller path, and the compiled router is the default front door (ROUTER.md:109).

### P2 Findings
None new.

## Traceability Checks
- spec_code: partial. The v2.3.0.1 changelog claims hold against the code: one shape rule (`loop.cjs:370-373`), the child-loop pattern (`loop-contract.md:114`), the COUNTS/FIXED rule with a failed row (`deep-loop.yaml:52`), and the confirm gate before round one (`deep-loop.yaml:17-23`, matching `loop.md:54`). The hub routing contract (`hub-router.json:18`) is violated by the new P1.
- skill_agent: pass. The mode-registry loop entry (`packet` deep-loop, `command` /deep:loop, `agent` null) matches `loop.md:16` (the AI dispatches, the runner never does). The `/deep:loop` entry in `command-metadata.json` carries the same description and argument hint as `loop.md:2-3`.
- feature_catalog_code: notApplicable this iteration; it was not re-run.

## Integration Evidence
- `.skilled/bin/compiled-route.cjs --hub system-deep-loop` (the live front door named at ROUTER.md:106-109): three hub-only prompts returned `route` to `loop`.
- `.skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs`: **outside the 33-file review scope, so not recorded as a finding.** It still assumes two families. `registryCounts` counts the unique `packet` values (`:91-97`), and `:372` errors when that count is not 2. With deep-loop added to `mode-registry.json` there are 3 packets (deep-research, deep-review, deep-loop). Running the checker exits 1 with `"family count mismatch: 3"`, beside an unrelated report-index mismatch. An in-scope change (the registry loop entry) breaks an out-of-scope gate. This is recommended as a scope-gap follow-up for the remediation plan.

## Edge Cases
- Scope ambiguity: the dispatch named the drift checker and "compiled routing" as focus surfaces, but only the canary fixture is in the 33-file list. The safest in-scope reading was used: the scorer and the drift checker are context evidence, and the finding is anchored on in-scope `hub-router.json` and the fixture.
- Severity ambiguity: the misroute reaches a mode that asks before acting, so harm is bounded. The finding stays P1 with a downgrade trigger.

## Confirmed-Clean Surfaces
- `loop.md` router contract and mode routing (`:11-61`). The confirm gate exists in the YAML. The "open items" claim at `:61` is already registered as R6-P2-005.
- The mode-registry loop `toolSurface` (Read, Write, Edit, Bash, Grep, Glob, Task; `mutatesWorkspace: true`) matches `loop.md:4` allowed-tools.
- The v2.3.0.1 changelog bullets (`:21-26`) all match the code. The diff-read removal was already ruled out in iteration 4.

## Ruled Out
- Changelog v2.3.0.1 overclaiming: each bullet was checked against code or YAML, and none overclaims.
- A `command-metadata.json` /deep:loop drift from `loop.md`: the description and argument hint are identical.
- `depth-capped frontier` as a misroute source: it scores zero modes.

## Next Focus
- Dimension: cross-reference stabilisation (final iteration).
- Focus area: re-verify the four open P1s (R1-P1-001, R2-P1-001, R5-P1-001, R9-P1-001) against current files. Then confirm whether any other loop-aliases keyword (`loop mode`, `loop contract`, `loop.md`) overlaps research or review prompts in the canary set.
- Reason: this recovery pass found one new P1 in hub routing. The last iteration should lock severities before synthesis.
- Rotation status: all four dimensions complete; iteration 10 of 10 is next.
- Blocked/productive carry-forward: running `compiled-route.cjs --hub system-deep-loop --prompt-file <scratch>` is a productive, read-only live routing probe. The drift checker is out of scope.
- Required evidence: file:line rereads plus live router output for any change to R9-P1-001's severity.

Review verdict: CONDITIONAL
