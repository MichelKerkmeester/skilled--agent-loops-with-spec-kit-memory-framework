# Iteration 008

## Dispatcher

- Iteration 8 of 10, native executor, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- Iteration number derived from the state log: 7 `type:"iteration"` records, so this is 8. It matches the dispatch.

## Dimension

Security escalation check (R3-P2-001 verify substitution, R3-P2-003 symlinked state), then correctness and traceability of the workflow close and report steps in deep-loop.yaml against real `status` output.

## Files Reviewed

- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:455-530 (binding, readState, trailing newline)
- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:573-660 (roundFindings, getStatus)
- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:719-862 (validateRecordOptions, runRunner, main)
- .skilled/commands/deep/assets/deep-loop.yaml:1-75 (whole workflow)
- .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20-22, 75, 86-124
- .skilled/skills/system-deep-loop/deep-loop/SKILL.md:50, 62-65, 90
- .skilled/commands/deep/loop.md:39, 61
- .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md (setup block)

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **No workflow step carries out the goal's declared no-progress exit, and `status` prints no finding counts, so a capped or no_progress close reports zero open work while findings remain open** -- .skilled/commands/deep/assets/deep-loop.yaml:74-75 -- `check` refuses a Loop row without a no-progress exit (loop.cjs:141-143), and the contract example makes that exit an action ("report open findings as follow-ups", loop-contract.md:22). The workflow never reads it back. `step_status` takes only `shape, cap, round, items_done, items_total, stop, reason` (deep-loop.yaml:70), which is what `getStatus` returns (loop.cjs:604-671). `step_report` reports open items as items without a latest verified row (deep-loop.yaml:75). Finding counts exist only in `loop-state.jsonl` rows, which `roundFindings` sums (loop.cjs:573-595) but `status` never prints. Probe: a rotation with cap 1, `inspect` verified with p1=2, then `repair` verified with p1=1 fixed=1. `status` printed `{"stop":"capped","items_done":2,"items_total":2,"reason":"the completed round count reached the cap"}`, and `next` printed `ready:[]`. Under the report rule, that close lists no open items and no follow-ups, even though the last round recorded open P1 findings.
   Finding class: workflow-instruction gap (declared exit action never executed; finding counts not surfaced at close)
   Scope proof: scratchpad probe pD (exit 0 on both records and on status). Grep of loop-contract.md, SKILL.md, loop.md and deep-loop.yaml for "no-progress exit", "follow-up" and "open findings" finds only the authoring rules (loop-contract.md:20-22, SKILL.md:50, deep-loop.yaml:9) and no close-time step.
   Affected surface hints: .skilled/commands/deep/assets/deep-loop.yaml:70-75; .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:661-670 (status output fields); .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104
   Case: rotation loop with cap 1 whose last round recorded p1 above zero and fixed above zero, so status stops capped with items_done equal to items_total, and the close report shows no open items and no follow-ups.

Severity: P2. The `capped` and `no_progress` stop values still tell the operator the loop did not finish `done`, and the counts can be recovered from `loop-state.jsonl`. Nothing reports a false `done`. Escalate to P1 if a caller is shown to treat a zero-open-items close as clean.

## Severity Decisions on Existing Findings

- **R3-P2-001 (record accepts any `--verify-cmd`): keep P2.** SKILL.md:65 states the trust model: "`loop.cjs` does not run verification commands... The orchestrator owns both actions and records the command it actually ran." `--exit` is also self-reported by the same caller (loop.cjs:739). Matching `--verify-cmd` against the declared verify would therefore not stop an untruthful caller, because that caller can lie about the exit code instead. The defect is a missing consistency check inside a documented trusted-caller model, not a bypassed security boundary. There is no evidence for P1.
- **R3-P2-003 (symlinked `loop-state.jsonl` followed): keep P2 and sharpen the evidence.** New this iteration: a *dangling* symlink also passes. `readState` uses `existsSync`, which returns false for a dangling link, so it reads empty contents (loop.cjs:487-492). `appendFileSync` (loop.cjs:801) then *creates* the link target outside the packet (probe pA: `outsideA.txt` created with the row). A verify string such as `echo "$(id)"` is serialized inside a JSON double-quoted string, so a shell-sourced target would expand it. But the only actor who can plant the link is whoever authors the packet, and that author already controls the `verify` cells the workflow executes directly (deep-loop.yaml:50). The symlink adds no capability beyond that, so it stays P2. Escalate if a runner path is found that writes state for a packet whose loop.md the operator did not author.
- R6-P2-005 (step_report derives open items that status never prints) is a separate issue from the new finding: it concerns how open items are derived, while the new finding concerns declared exit actions and finding counts. R6-P2-005 is not re-reported.

## Traceability Checks

- spec_code: partial. The close-step contract (loop-contract.md:104) matches `status` output fields (loop.cjs:661-670). The declared no-progress exit has no executing step (new P2).
- playbook_capability: partial. The LM-004 setup was reused for probes, and the capped close was not covered by any scenario signal for finding counts.

## Integration Evidence

- Workflow: `.skilled/commands/deep/assets/deep-loop.yaml` phase_close (lines 64-75), checked against live `loop.cjs status` output.
- Command: `.skilled/commands/deep/loop.md:61` ("reports the runner's stop value, reason and open items"), consistent with the YAML and carrying the same gap.

## Edge Cases

- `round` prints 3 after a cap of 2 (completed rounds plus one). loop-contract.md:104 documents this, so it was ruled out.
- A non-repeat item `after` a repeat item never became ready in any round of the probe and was left open at capped. This is R1-P1-001 territory, not re-reported.
- No state gave `stop:continue` with an empty `ready` (no hang) across a two-area, two-round walk.

## Confirmed-Clean Surfaces

- `step_status` outputs list matches the `status` JSON keys exactly. `completedRounds` is stripped at loop.cjs:761.
- phase_close is reached only when `next.stop` is not `continue`. `status` recomputes the same stop from unchanged state, so the close cannot report a different stop than the loop exited on.
- The `step_status` on_exit_1 refusal path forbids inventing a stop value (deep-loop.yaml:72).

## Ruled Out

- R3-P2-001 to P1: trusted-caller model documented at SKILL.md:65, and `--exit` is equally self-reported.
- R3-P2-003 to P1: the packet author already controls the executed verify cells, so the symlink grants no new capability.
- `round` exceeding cap in capped status as a defect: documented at loop-contract.md:104.
- Workflow hang with `continue` and empty `ready`: not reproduced across the rotation walk.

## Next Focus

- Dimension: cross-reference stabilisation.
- Focus area: the two remaining iterations. Re-verify the three open P1s against current files once more, and check the playbook and changelog claims about close and report behavior (loop.md:61, v2.3.0.1 changelog) against the new P2.
- Reason: both security P2s are settled at P2 with evidence, and the close step produced one new P2.
- Rotation status: all four dimensions complete. This was iteration 8 of 10.
- Blocked/productive carry-forward: scratch rotation packets with explicit per-call record lines are productive. zsh does not word-split `$var` in `set --`, so a loop that relies on it silently records nothing.
- Required evidence: file:line rereads for any severity change.

Review verdict: CONDITIONAL
