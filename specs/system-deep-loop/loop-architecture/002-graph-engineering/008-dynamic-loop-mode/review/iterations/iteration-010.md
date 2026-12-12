# Iteration 010 - Final pass: P1 recheck, loop-aliases overlap, P0 sweep

## Dispatcher

- Iteration 10 of 10 (JSONL-derived: 9 prior iteration records, so 10 matches the dispatch). Native executor, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- Dimension: final cross-reference pass over all four dimensions. Focus: recheck R1-P1-001, R2-P1-001, R5-P1-001 and R9-P1-001 against current files with full typed claim packets, test whether the other loop-aliases keywords overlap research or review prompts through the live compiled router, and confirm no P0 hides in the remaining scope.

## Files Reviewed

- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:615-705 (getStatus rotation branch, dependencyIsDone, getReadyItems)
- .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs (readLoopCapFindings, run against scratch goals)
- .skilled/skills/system-deep-loop/hub-router.json:1-51
- .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json:1-100
- .skilled/skills/system-deep-loop/ROUTER.md:109-116
- .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md (probe template only)
- Context, out of the declared target: .dsh/SYNC.md:38, :63; .dsh/prompts/, .vibe/prompts/; sync-prompts-dsh.cjs and sync-prompts-vibe.cjs `--check`; `.skilled/bin/compiled-route.cjs --hub system-deep-loop`

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. All four open P1s were rechecked against current files and stay P1. Their refreshed claim packets follow.

1. **R1-P1-001 recheck: rotation stop still ignores a non-repeat item that depends on the final repeat item** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625 -- The rotation branch of `getStatus` (loop.cjs:625-636) still decides `done` from round findings alone, and `getReadyItems` still reads a non-repeat dependency in `currentArea` (loop.cjs:690-701). A fresh scratch probe with rows `inspect` (repeat over `src, tests`) and `publish | inspect | yes` returned `check` exit 0. After two clean verified `inspect` records, `next` printed `{"round":2,"ready":[],"stop":"done"}` and `status` printed `items_done 2, items_total 3, stop done`. `publish` was never offered.
   Finding class: state-transition / completion-gate gap.
   Scope proof: loop.cjs is in the declared target; the probe ran in a scratch git repo outside the worktree.
   Affected surface hints: loop.cjs getStatus rotation branch, getReadyItems dependency area, loop-contract.md stop order, loop.test.cjs (no trailing-item case).
   Case: a rotation loop.md with mutating non-repeat `publish` after the only repeat item `inspect`, areas `src, tests`, both areas recorded verified with zero findings, stops done with publish never run.

```json
{"id":"R1-P1-001","type":"correctness","claim":"In a rotation, a non-repeat item whose after names the final repeat item is never offered by next, and status reports done while that item never ran.","evidenceRefs":[".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:627",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:690",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700"],"counterevidenceSought":"Reread the current getStatus and getReadyItems bodies for a non-repeat completeness check added since iteration 1: none. Reran the probe from the final state: check exit 0 accepts the table, status prints stop done with items_done 2 of 3.","alternativeExplanation":"The done rule in the contract mentions only the last completed rotation's findings, so the owner may mean rotations to carry only repeat items plus setup items; nothing in the contract or check says so, and check accepts the table.","finalSeverity":"P1","confidence":0.85,"downgradeTrigger":"check rejects non-repeat rotation items that depend on a repeat item, or the contract states rotation done intentionally ignores trailing items."}
```

2. **R2-P1-001 recheck: runner and goal lint still disagree on Loop-row cap wording in both directions** -- .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:70 -- Rerun from the final state. `Cap: 3 rounds`: `loop.cjs check` exit 0, `readLoopCapFindings` returns a `missing round cap` finding. `Cap: at most 3 re-runs` and `Round cap 3`: check exit 1, lint clean. `Cap: at most 3 rotations`: both clean.
   Finding class: cross-tool contract parity gap.
   Scope proof: both tools and authoring-standards.md are in the declared target.
   Affected surface hints: lint-goal-criteria.cjs LOOP_UNIT, NUMBER_WORD, LOOP_CAP_PATTERNS; loop.cjs CAP_PATTERN; loop-contract.md cap rule; authoring-standards.md Loop-row guidance.
   Case: a goal Decisions row `Loop: list. Cap: 3 rounds. No-progress exit: stop and report.` passes loop.cjs check and gets a blocking loop_cap lint finding.

```json
{"id":"R2-P1-001","type":"correctness","claim":"loop.cjs check and lint-goal-criteria.cjs accept different Loop-row cap phrases: 'Cap: 3 rounds' passes check and fails the lint, while 'at most 3 re-runs' and 'Round cap 3' pass the lint and fail check.","evidenceRefs":[".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:69",".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:70",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:12",".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20",".skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:56"],"counterevidenceSought":"Reran four cap phrases through both tools from the final state; looked for a doc line naming 'at most N <unit>' as the single required form: none, both docs still state the runner's looser rule.","alternativeExplanation":"Authors who copy the documented 'at most N rotations' example pass both gates and every mismatch fails loudly, so the cost is a fix cycle rather than a silent wrong result.","finalSeverity":"P1","confidence":0.8,"downgradeTrigger":"Both docs name one shared cap form as required, or the two patterns are unified."}
```

3. **R5-P1-001 recheck: dsh and Vibe still have no deep-loop prompt stub and both drift checks still exit 1** -- .dsh/SYNC.md:38 -- `.dsh/prompts/` and `.vibe/prompts/` hold `deep-research.md` and `deep-review.md` but no `deep-loop.md`. `sync-prompts-dsh.cjs --check` prints `MISSING .dsh/prompts/deep-loop.md`, exit 1; `sync-prompts-vibe.cjs --check` prints `MISSING .vibe/prompts/deep-loop.md`, exit 1. `.dsh/SYNC.md:63` still says to run the generator when a command file is added.
   Finding class: runtime-mirror parity drift.
   Scope proof: `.skilled/commands/deep/loop.md` is in the target; the two mirror trees are its named integration surfaces.
   Affected surface hints: .dsh/prompts/deep-loop.md, .vibe/prompts/deep-loop.md (regenerate with the two sync scripts).
   Case: a dsh or Vibe session asked to run /deep-loop finds no prompt stub, and the documented prompt drift gate exits 1.

```json
{"id":"R5-P1-001","type":"traceability","claim":"The dsh and Vibe prompt mirrors lack a deep-loop stub and their documented drift checks exit 1.","evidenceRefs":[".dsh/SYNC.md:38",".dsh/SYNC.md:63",".skilled/commands/deep/loop.md:28"],"counterevidenceSought":"Listed both prompt directories and reran both --check generators from the final state (exit 1 each, one MISSING line each); searched SYNC.md for a release-time regeneration rule: line 63 requires a run when a command file is added.","alternativeExplanation":"Generated stubs may be regenerated in a release sweep rather than per feature, making this a pending chore.","finalSeverity":"P1","confidence":0.9,"downgradeTrigger":"Evidence that dsh/Vibe stubs are regenerated by a release step and the drift check is not a merge gate lowers this to P2."}
```

4. **R9-P1-001 recheck: hub-only prompts still route to the loop mode** -- .skilled/skills/system-deep-loop/hub-router.json:45 -- The live front door (`node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt ...`, generation 4) still returns `action route, selectionKind single, workflowMode loop` for "use the system-deep-loop skill" and for "which deep loop workflow fits this task". hub-router.json:18 still says a prompt naming only the hub scores zero modes and defers. The canary fixture still has no hub-identity case (its seven cases at canary-cases.v1.json:7-97).
   Finding class: routing contract violation.
   Scope proof: hub-router.json and canary-cases.v1.json are in the target; the router CLI is context.
   Affected surface hints: hub-router.json loop-aliases `deep-loop` keyword; canary-cases.v1.json (add a hub-identity defer case); rebuilt compiled routing artifacts.
   Case: the prompt "use the system-deep-loop skill" returns action route with workflowMode loop, where hub-router.json line 18 requires defer.

```json
{"id":"R9-P1-001","type":"correctness","claim":"Prompts naming only the system-deep-loop hub route to the loop mode, because the loop-aliases keyword deep-loop is a substring of hub-identity keywords after hyphen folding, violating the defer contract at hub-router.json:18.","evidenceRefs":[".skilled/skills/system-deep-loop/hub-router.json:18",".skilled/skills/system-deep-loop/hub-router.json:45",".skilled/skills/system-deep-loop/hub-router.json:48",".skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json:62"],"counterevidenceSought":"Reran two hub-only prompts through the live compiled router from the final state (both route loop); searched the canary fixture for a hub-identity case (none) and ROUTER.md for a rule making loop the hub default (ROUTER.md:116 says no keyword match defers, never a silent default).","alternativeExplanation":"The owner may intend a bare hub name to open the loop mode; no file says so, and hub-router.json:18 says the opposite. Harm is bounded because /deep:loop still asks setup questions before any mutation.","finalSeverity":"P1","confidence":0.9,"downgradeTrigger":"The hub contract is amended to make loop the hub-name default, or a later routing stage is shown to defer these prompts before dispatch."}
```

Compact skeptic and referee for all four: no file a finding depends on changed since its iteration, and each reprobe reproduced the original case from the final state. No new counterevidence surfaced, so each severity stays P1, per the settled-stays-settled rule.

### P2 Findings

None new.

## Traceability Checks

- `spec_code` (partial): R1 and R2 reprobes reconfirm that the runner gaps against loop-contract.md:20 and :34 are still open.
- `skill_agent` (pass): hub-router.json:45 `loop` signal resources `deep-loop/SKILL.md` match the registry loop entry recorded in iteration 5. No change.
- `agent_cross_runtime` (fail): dsh and Vibe `--check` exit 1 (R5-P1-001).
- `playbook_capability` (pass for the probe template): the rotation-stop-status.md scratch packet shape still passes `check` (exit 0).

## Integration Evidence

- `.skilled/bin/compiled-route.cjs --hub system-deep-loop` (generation 4, policy hash d8196a58...) was probed with 16 prompts.
- `sync-prompts-dsh.cjs --check` and `sync-prompts-vibe.cjs --check` were rerun.
- The canary fixture `canary-cases.v1.json` was read in full.

## Edge Cases

- Loop-aliases overlap with research and review prompts: no research or review prompt routed to loop. Prompts that carry a dominant research or review phrase plus a loop subject route to that mode ("deep review of the loop contract changes", "deep review of loop.md in this packet" and "run a deep review of the graph loop implementation" route to review, and "deep research: investigate why the bounded loop stalls" routes to research). Prompts where one research or review keyword ties one loop keyword ("deep review the verified loop rules", "research loop over the dynamic loop design", "review loop on the rotation loop runner", "release readiness review in loop mode") return `clarify`. That matches the designed one-turn-clarify behavior pinned at canary-cases.v1.json:62 ("deep review of this research loop" expects clarify) and ROUTER.md:116. The cost is one disambiguation turn and no misroute, so nothing is filed.
- In the R1 probe, `publish` was not offered after the first area either, because its dependency is read in the still-open `tests` area. That confirms the dependency-area mechanism behind R1 and is not a new defect.

## Confirmed-Clean Surfaces

- Research and review prompts with loop-alias subjects: none misroute to loop (16-prompt live probe).
- P0 sweep: no P0 candidate in nine prior iterations. Iterations 7 and 8 explicitly declined to escalate R3-P2-001, R3-P2-003 and the error-path group, every runner error path fails closed into BLOCKED (deep-loop.yaml:38, :61), and this iteration's reprobes surfaced no destructive or exploitable path. The R1 case can let a loop close done with a mutating item unrun, but it never runs an unverified mutation, so it stays P1.

## Ruled Out

- Other loop-aliases keywords (`loop mode`, `loop contract`, `loop.md`, `dynamic loop`, `bounded loop`, `graph loop`, `rotation loop`, `verified loop`) as a misroute source for research or review prompts: ties fall to clarify by design and dominant research or review prompts route correctly.
- Escalating any open P1 to P0: none is exploitable or destructive.

## Next Focus

- Dimension: none (final iteration). Synthesis next.
- Focus area: synthesis should carry four active P1s and 23 P2s, verdict CONDITIONAL.
- Reason: max-iterations stop policy reached at 10 of 10.
- Rotation status: all four dimensions complete.
- Blocked/productive carry-forward: live compiled-router probes and scratch-packet reprobes stay productive for remediation verification.
- Required evidence: remediation must rerun the R1 probe, the R2 cap matrix, the dsh and Vibe `--check` and the hub-only router prompts.

Review verdict: CONDITIONAL
