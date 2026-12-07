# Review Iteration 1

## Dispatcher
- Run/session: `fanout-luna-1796352779668-mi7o2a`; generation 1; lineage mode `new`.
- Status: `complete` for the assigned correctness pass.
- Focus: correctness across the five pre-bound CLI UX files, including the operator focus on help, refusals, next steps, parser agreement, exit behavior, and guided setup commands.

## Files Reviewed
- `.skilled/bin/bots.cjs`: global usage text, parser help handling, setup refusal guard, and main dispatch order (`:35`, `:308-309`, `:1894-1898`, `:3289-3317`).
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`: first-run job commands, git-hook prompt, and channel next-step text (`:736-745`, `:828-837`, `:1009-1017`).
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`: setup outcome and `--check` exit mapping (`:89-90`, `:459-496`).
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`: secret refusal and recovery text (`:153-185`, `:862-872`).
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`: roster, tunnel, and link commands emitted by setup (`:404-422`, `:528-543`, `:731-740`).

## Findings - New

### Findings by Severity

#### P0 Findings
None.

#### P1 Findings
None.

#### P2 Findings
1. **Setup help is refused in bot-child mode without a recovery step** -- `.skilled/bin/bots.cjs:1898` -- The pre-parser setup guard catches both `setup` and `channel setup` invocations whenever the child marker is set, so `--help` is refused along with write operations. Reproduction: `AI_SESSION_CHILD=1 node .skilled/bin/bots.cjs setup --help` prints only `bots: child-write-refused: setup runs no write inside a bot run` and exits 2. With child markers removed, the same command prints the usage text and exits 0. The refusal explains the restriction but does not tell the operator to request help outside the bot run or use top-level help.
Finding class: operator-guidance
Scope proof: `.skilled/bin/bots.cjs` is listed in the pre-bound `review-scope-files.txt`; the finding concerns only its CLI help/refusal behavior.
Affected surface hints: `bots setup --help` and `bots channel setup <channel> --help` when `AI_SESSION_CHILD=1` or `SKILLED_BOT_RUN_ID` is set.
Case: A bot child invokes setup help to learn the supported options; the write guard exits before the parser can return help, leaving no next action.
[SOURCE: .skilled/bin/bots.cjs:1894]
[SOURCE: .skilled/bin/bots.cjs:1898]
[SOURCE: .skilled/bin/bots.cjs:3291]
[SOURCE: .skilled/bin/bots.cjs:3314]

## Traceability Checks
- `spec_code`: partial. The parser/help and setup command behavior was checked against the bound operator focus; full spec alignment is reserved for the traceability pass.
- `checklist_evidence`: partial. This correctness pass records command-run evidence for the reproduced help refusal; acceptance/checklist evidence review remains for a later pass.
- The sk-doc compiled route returned `action=defer` with no targets. The dispatch explicitly prohibited questions; this iteration therefore used the loaded deep-review output contract and records the routing result here.

## Integration Evidence
- Direct CLI execution confirmed the child refusal and exit code 2. Removing `AI_SESSION_CHILD` and `SKILLED_BOT_RUN_ID` exposed the generic usage output and exit code 0.
- No external integration surface was reviewed. Runtime-generated setup commands sampled in the first-run and channel flows use verbs accepted by the CLI parser.

## Edge Cases
- The setup guard also matches channel setup because `setupBarRefusal` checks both positional forms before `parseArgs` runs.
- The two user-listed known issues were excluded from findings.
- Initialization wrote the strategy before the findings registry, contrary to the YAML step order. Both files existed and were read before this review; iteration state is recorded through the append gateway.
- Context retrieval matched sibling-lineage prompts and strategies carrying the same dispatch metadata; those matches were treated as setup metadata, not implementation evidence.

## Confirmed-Clean Surfaces
- Sampled first-run commands (`bots schedule install <id>`, `bots enable <id>`, and `bots channel setup <channel>`) match parser-supported verbs.
- Sampled channel-setup commands for roster ownership, tunnels, and channel linking match the parser and usage surface.
- The inspected setup outcome mapping assigns done/failure/waiting to exit codes 0/1/5; the reproduced help refusal uses code 2. No mismatch was found in these paths.

## Ruled Out
- The sampled setup command strings do not name missing CLI verbs or unsupported subcommands, based on the usage and parser definitions in `.skilled/bin/bots.cjs`.
- No additional setup-step exit-code mismatch was found in the inspected `setup-steps.ts` mapping.

## Next Focus
- Dimension: security
- Focus area: Reapply the bound operator-facing CLI UX focus while checking refusal and error surfaces for unsafe disclosure or misleading recovery guidance across the five bound files.
- Reason: Continue the configured dimension rotation after the correctness finding.
- Rotation status: correctness completed; security next.
- Blocked/productive carry-forward: direct parser/help reads plus side-effect-free command execution were productive; no approach is blocked.
- Required evidence: file-and-line evidence for any active finding; use direct source reads and safe focused command execution.

Review verdict: PASS
