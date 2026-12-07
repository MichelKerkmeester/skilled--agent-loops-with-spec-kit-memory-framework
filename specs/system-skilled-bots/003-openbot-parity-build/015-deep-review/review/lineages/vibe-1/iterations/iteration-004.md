# Review Iteration 004

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-006 (depth 1 of 3), dimension security
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus by checking the exit-code table `contracts/refusals.md` fixes against the code that returns each code, and by checking the CLI's tty gates and the `secret set` stdin path against the design that fixes them.

## Files Reviewed

- `.skilled/bin/bots.cjs:262-300`
- `.skilled/bin/bots.cjs:1653-1690`
- `.skilled/bin/bots.cjs:2090-2100`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:385-400`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1655-1680`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:120-160`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:818-870`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1589-1600`
- `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts:373-390`
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:22-36`
- `specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md:22-30`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **`bots run` exits 3 for any non-zero audited-runner exit, not only for the recursion guard the exit table names** -- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1673` -- `contracts/refusals.md:30` defines exit 3 as "A failed run whose runner exit was the recursion guard". The runner sets `recursionGuard: outcome.runnerExit !== 0` (`runner.ts:1673`), and `outcome.runnerExit` is the audited executor's own exit status (`dispatch.ts:818`, `dispatch.ts:849`), which `runAuditedExecutorCommand` returns as the child's status for every outcome except a guard refusal, where it returns the guard code (`executor-audit.ts:1598`). A child that exits 1 or 2 on its own failure therefore makes `bots run` exit 3 and report a recursion guard, while the contract says a failed run exits 1.
   Finding class: contract-mismatch
   Scope proof: `runner.ts` and `dispatch.ts` are inside the declared review target; `bots.cjs` is named in frontier node F-1-006's scope and the exit code is the CLI surface that node's question covers.
   Affected surface hints: `bots run`, `contracts/refusals.md` exit table row 3, `runtime/lib/runner.ts` `exitCodeFor`, `runtime/lib/dispatch.ts` `dispatchHeadless`, `runtime/tests/runner.vitest.ts`
   Case: an audited executor CLI exits 1 because its own model call failed and writes no failure row. `dispatchHeadless` returns `reason: 'recursion-guard'` with `runnerExit: 1` (`dispatch.ts:849`), `runBot` sets `recursionGuard: true`, and `bots run` exits 3. An operator script that treats exit 3 as "the guard refused, do not retry" skips a retryable failure.
   ```json
   {
     "type": "contract-mismatch",
     "claim": "bots run exits 3 whenever the audited runner exits non-zero, while contracts/refusals.md:30 defines exit 3 as the recursion guard alone and exit 1 as a failed run.",
     "evidenceRefs": [
       "specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:30",
       ".skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1673",
       ".skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:818",
       ".skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:849",
       ".skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1598"
     ],
     "counterevidenceSought": "Read the two tests that pin the exit codes (runner.vitest.ts:373-383). The failure test uses a stub child that exits 0 and writes a failure row, so it never exercises a non-zero child exit; the guard test sets SPECKIT_CLI_DISPATCH_STACK, which returns the guard code before any child runs. Neither test contradicts the finding, and neither covers the non-zero-child-exit path.",
     "alternativeExplanation": "The condition could be deliberate if every non-zero child exit were itself a guard refusal. It is not: runAuditedExecutorCommand returns the guard code only from the pre-dispatch refusal branch (executor-audit.ts:1598) and the child's own status otherwise.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if the audited executor is shown to exit only 0 or the guard code, so no other non-zero status can reach the branch."
   }
   ```

### P2 Findings

None new this iteration.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | The six exit codes in `contracts/refusals.md:24-31` checked against `EXIT_CODES` (`runner.ts:134-141`) and `exitCodeFor` (`runner.ts:385-400`). Codes 0, 2, 4 and 5 match; code 1 matches for a failed run whose child exited 0; code 3 is broader than the table (finding 1). |
| `checklist_evidence` | notApplicable | This iteration reviewed the CLI's exit codes and tty gates, not a phase checklist. |

## Integration Evidence

- `--as` gate: `bots.cjs:273` refuses `--as <someone-else>` without a tty, and `bots.cjs:278-279` refuses a pinned operator that is not the OS user without a tty. Matches the help text at `bots.cjs:65` and `bots.cjs:88`.
- `--full-access` gate: `bots.cjs:2094-2095` refuses `schedule install --full-access` without a tty. Matches the help text at `bots.cjs:59`.
- `secret set` stdin path: `bots.cjs:1659-1688` puts stdin in raw mode, echoes nothing, drops the last byte on `0x7f`/`0x08`, and stops on `0x03`/`0x04` with an empty buffer. Matches `008-vault/design/leak-checks.md:26`.

## Edge Cases

- The recursion-guard test (`runner.vitest.ts:377-383`) sets `SPECKIT_CLI_DISPATCH_STACK`, which makes `runAuditedExecutorCommand` return the guard code before any child runs (`executor-audit.ts:1591-1599`). That path is correct; the finding is about the other non-zero exits, which no test covers.
- `dispatch.ts:849` falls back to `reason: 'recursion-guard'` when the child exited non-zero and wrote no failure row. That fallback is a reasonable guess for the guard case; the defect is that `runner.ts:1673` applies the same exit code even when a failure row names a different reason.

## Confirmed-Clean Surfaces

- `EXIT_CODES` (`runner.ts:134-141`) and the help text (`bots.cjs:130`) agree on all six codes.
- `exitCodeFor` (`runner.ts:385-400`) maps `completed` to 0, `refused` to 4 and `awaiting-decision` to 5, and a failed run to 1 unless the guard flag is set.
- The `--as` value is validated against `ACTOR_PATTERN` before the tty check (`bots.cjs:264-265`), so a malformed name is a usage refusal rather than a tty refusal.
- `secret set` never takes the value from argv: `VERB_SPECS.secret` lists only `store` (`bots.cjs:182`), so `--value` is an unknown option.

## Ruled Out

- "`--as <me>` without a tty is a privilege escalation": ruled out. The gate allows it only when the name equals the OS user (`bots.cjs:273`), which is the documented "unless it is you" rule.
- "`secret set` echoes the value": ruled out. The prompt path sets raw mode and writes nothing but the prompt and a newline (`bots.cjs:1661-1688`).
- "The recursion guard can be bypassed by a scheduled fire": ruled out. The guard runs before any child (`executor-audit.ts:1591-1599`) and the scheduled-fire environment only relaxes the `--as` gate (`bots.cjs:278`).

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-1-001's traceability dimension — the seeded findings F003 through F011 and F014 through F020, each a doc that names a module count, a file, a channel or a trigger the code no longer has
- Reason: both bound nodes have correctness and security covered; traceability is the next canonical dimension and the seeded rows are concentrated there
- Rotation status: F-1-001 correctness and security covered; F-1-006 correctness and security covered; traceability next
- Blocked/productive carry-forward: productive — reading the exit table against `exitCodeFor` found the one code whose condition is broader than its row
- Required evidence: each seeded row's cited doc and code line, confirmed or refuted by id

Review verdict: CONDITIONAL
