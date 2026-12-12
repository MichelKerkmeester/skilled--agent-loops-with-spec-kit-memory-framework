# Iteration 7: Adversarial Re-verification of Open P1s and Severity Groups

## Dispatcher

- Run 7 of 10, native executor, session `2026-12-11T05:00:06Z`, generation 1, lineageMode new.
- Iteration number derived from the state log (6 prior `type:"iteration"` records), matching dispatch.

## Dimension

Cross-reference re-verification across correctness and traceability: reread the three open P1s against current files, decide severity for the pattern-copy group (R2-P1-001, R6-P2-006) and the error-path group (R3-P2-004, R6-P2-001, R6-P2-004), and hunt uncovered `loop.cjs` record/next/status edge cases.

## Files Reviewed

- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (1-40, 95-150, 393-862)
- `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` (1-90, 420-430)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` (20, 74, 100, 104-114)
- `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` (65, 106)
- `.skilled/commands/deep/assets/deep-loop.yaml` (33-62)
- `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs` (60-80)
- `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md` (56)
- Context, outside the code-finding scope: `.dsh/SYNC.md:38`, `sync-prompts-dsh.cjs --check`, `sync-prompts-vibe.cjs --check`

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. All three open P1s were reconfirmed against current files (see Severity Re-verification).

### P2 Findings

1. **A state-binding refusal has no documented repair, so a moved or re-created worktree blocks the loop permanently** -- .skilled/commands/deep/assets/deep-loop.yaml:38 -- `readState` refuses every row whose `packet_path` or absolute `worktree` differs from the current binding (loop.cjs:507-508). The workflow's `next` exit-1 branch tells the AI to stop BLOCKED "naming the refused contract or state binding to repair" (deep-loop.yaml:38), but no surface says what a binding repair is. loop-contract.md:100 and SKILL.md:106 only state that rows stay bound to one packet and worktree. Neither the contract, SKILL.md, the command doc nor the playbook gives a rebind step, and the runner has no rebind command. The only recovery left is to hand-edit or delete `loop-state.jsonl`, which throws away round history, and nothing documents that either.
   Finding class: workflow-instruction gap (a documented BLOCKED branch names a repair that does not exist).
   Scope proof: scratchpad probe copied a packet whose state had 2 rows to a new directory, and `loop.cjs status` printed `{"ok":false,"errors":["loop-state.jsonl is bound to a different packet or worktree"]}` with exit 1. A grep for `different packet|state binding|rebind|bound to` across the deep-loop packet, the command, the workflow and the loop-mode playbook returns only loop.cjs:508, SKILL.md:106 and deep-loop.yaml:38.
   Affected surface hints: loop-contract.md §state binding (line 100), deep-loop.yaml `step_get_next.on_exit_1`, SKILL.md:106; optionally a runner rebind path or a documented "archive the state file and restart" step.
   Case: a loop run in a worktree at one path is resumed after the worktree is removed and re-added at another path; `next` exits 1 on every call and the workflow stops BLOCKED with no repair it can perform.

## Severity Re-verification

- **R1-P1-001 holds at P1.** Reread loop.cjs:618-636: the rotation branch decides `done` from `roundFindings` of the last completed round and never checks non-repeat items. Reproduced on the current file: packet `inspect` (repeat over src, tests) plus `publish | inspect | ... | yes`, two clean verified `inspect` records; `status` printed `{"round":2,"items_done":2,"items_total":3,"stop":"done"}` and `next` printed `{"round":2,"ready":[],"stop":"done"}`. `publish` was never offered.
- **R2-P1-001 holds at P1.** Reread loop.cjs:12 and :128, lint-goal-criteria.cjs:68-75 and authoring-standards.md:56, which still states the runner's rule as the lint's. Reproduced both directions: `Loop: list. Cap: 3 rounds. ...` passes `check` (exit 0) and the lint reports `missing: ["round cap"]`, while `Cap: at most 3 re-runs` passes the lint and `check` exits 1. The downgrade trigger (one documented required form, or unified patterns) has not fired.
- **R5-P1-001 holds at P1.** `sync-prompts-dsh.cjs --check` printed `MISSING .dsh/prompts/deep-loop.md` (exit 1) and `sync-prompts-vibe.cjs --check` printed `MISSING .vibe/prompts/deep-loop.md` (exit 1). Each is the only drift item in its tree, so the gap belongs to this feature and is not pre-existing drift. `.dsh/SYNC.md:38` still declares one pointer stub per command file.
- **Pattern-copy group (R2-P1-001 + R6-P2-006): no change.** R6-P2-006 stays P2 as a refinement. The new instance it names reproduces: `Loop : list. Cap: at most 3 rounds. ...` passes `check` (exit 0), but the lint pattern `\bLoop:\s*` (lint-goal-criteria.cjs:63) does not treat that row as a loop, so its cap and exit go unlinted. That is under-checking by the lint, with no wrong runner result, so it carries no more weight than the P1 it refines.
- **Error-path group (R3-P2-004, R6-P2-001, R6-P2-004): stays P2.** Every error path fails closed. The catch-all returns exit 1 (loop.cjs:813-814), and the workflow maps `next` exit 1 to BLOCKED (deep-loop.yaml:38) and any nonzero `record` exit to BLOCKED (deep-loop.yaml:61). The fallback binding mismatch in R3-P2-004 refuses rather than misreading. None of them produces a wrong stop value or a silent pass. The cost is diagnosability and test coverage, which is P2.

## Traceability Checks

- `spec_code` (partial): loop-contract.md:104-111 stop order matches loop.cjs:618-636. loop-contract.md:20's cap rule matches loop.cjs:12/:128, and the cap-0 `capped` stop is pinned by loop.test.cjs:429-430. Gaps R1-P1-001 and R2-P1-001 remain open, so this stays partial.
- `agent_cross_runtime` (fail): dsh and Vibe prompt checks still exit 1 (R5-P1-001).

## Integration Evidence

- Workflow `.skilled/commands/deep/assets/deep-loop.yaml` `step_get_next` (35-39) and `record` `on_fail` (61) were read against runner exit codes (loop.cjs:806-815).
- `sync-prompts-dsh.cjs` and `sync-prompts-vibe.cjs` at `.skilled/skills/system-spec-kit/runtime/cli/{dsh,vibe}/` were run with `--check`.
- The goal lint `readLoopCapFindings` (lint-goal-criteria.cjs) was run on the same Loop rows as `loop.cjs check`.

## Edge Cases

- A cap of zero (`Cap: 0 rounds`) passes `check` and the lint, and the runner stops `capped` before any work. It is deliberate and tested (loop.test.cjs:429-430), so it is ruled out.
- A graph dependency reopened by a `repaired` row after its dependents verified leaves those dependents verified, and they are not rerun. The contract makes no invalidation promise, so this is recorded, not filed.
- `record` stays ungated on readiness or stop, as ruled out in iteration 1. It was not re-entered.
- `--p0 -0` is accepted and serialised as `0`, which is harmless.

## Confirmed-Clean Surfaces

- `parseRunnerArgs` empty-string values: `--item ''` and `--packet ''` map to null and raise a usage error, and `--verify-cmd ''` is refused for verified (loop.cjs:425-447, 739).
- Round monotonicity: every appended row takes `status.round` (loop.cjs:779), so an earlier round cannot be reopened through the runner, and `currentArea` resolving to `undefined` is unreachable without a hand edit.

## Ruled Out

- A cap of zero as a defect: the behavior is intended and pinned by loop.test.cjs:429-430.
- Escalating the error-path group to P1: every path fails closed into BLOCKED (deep-loop.yaml:38, :61).
- Escalating R6-P2-006 to P1: the spaced-token instance only makes the lint under-check and produces no wrong runner result.

## Next Focus

- Dimension: cross-reference stabilisation.
- Focus area: the security surfaces a second time (R3-P2-001 verify substitution and R3-P2-003 symlinked state) for P1 escalation evidence, plus the workflow YAML phase_close and report steps against `status` output.
- Reason: the open P1s are stable and the error-path and pattern-copy groups are settled at their current severity.
- Rotation status: all four dimensions complete. This was iteration 7 of 10.
- Blocked/productive carry-forward: running both the runner and the lint on the same scratch rows is still productive. The binding probe found the repair-path gap.
- Required evidence: file:line rereads for any severity change.

Review verdict: CONDITIONAL
