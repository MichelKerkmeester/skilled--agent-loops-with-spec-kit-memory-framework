# Deep Review Iteration 002

## Dispatcher

- Lineage: fanout-glm-1796348560447-gbirdp (fan-out lineages/glm, cycle-03), generation 1, lineageMode new
- Mode: review, iteration 2 of 2 (final under the max-iterations cap), stop policy max-iterations
- Dimension this iteration: security
- Operator review focus (addressed in addition to the dimension): mismatches between the bots slash commands and the real bots CLI, the /doctor:bots checker and the owning mode packets — this iteration read the same surfaces with trust-boundary eyes: the text positions the workflow steps interpolate, the secrets paths the docs name, the confirm checkpoints as the only pre-mutation barrier, the read-only routes' Bash grants, and the checker/setup --check JSON parse surfaces.
- How the focus was addressed: every text-carrying argument position in the run workflow's step commands was read against the CLI's argv parser (`parseArgs`, `--` separator, `chat --message -` stdin form); the vault-secret surfaces the scoped files name were checked against the CLI's secret contract; the five confirm checkpoints were re-read as the only gate before a mutating verb; the read-only routes' verb confinement from iteration 1 was carried forward as verified context.

## Files Reviewed

- .skilled/commands/bots/assets/bots-run-auto.yaml, bots-run-confirm.yaml, bots-run-presentation.txt (text-carrying steps)
- .skilled/commands/bots/assets/bots-create-auto.yaml, bots-create-confirm.yaml (recipe parameter validation)
- .skilled/commands/bots/schedule.md, status.md (re-read for grants and flags)
- .skilled/commands/doctor/bots.md, doctor-bots-auto.yaml, doctor-bots-confirm.yaml (setup-check parse surface)
- Check-against surfaces (read-only evidence): .skilled/bin/bots.cjs (parseArgs ~2531-2570; chat stdin 1039; USAGE 139-146 secret contract, 56-60 answer scope contract, 1896-1965 child-write refusals; 599 full-access/preview), scripts/bot-check.cjs (29-31 fs-only reads), runtime/lib/installer.ts (1168-1178 tool pinning)

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. ITER1-P1-001 (run workflow omits `channel setup`) remains active from iteration 1 and is not re-adjudicated here.

### P2 Findings

5. **Run workflow interpolates operator text into shell positions with no quoting discipline, including third-party chat content** -- .skilled/commands/bots/assets/bots-run-auto.yaml:52
   - Case: the steps build `node .skilled/bin/bots.cjs answer {item_id} "{answer_text}"` (auto:52, confirm:63), `chat {bot_id} --message "{message}"` (auto:53, confirm:64), `remember "{fact}"` (auto:55, confirm:66) and pass `channel {channel_args}` unquoted (auto:54, confirm:65). The answer text commonly quotes a needs-you item that a bot raised from a linked chat — third-party content — and a text containing `"` or `$(...)` breaks out of the double quotes the template shows. The CLI offers a `--` end-of-options separator (parseArgs optionsDone handling) and a stdin form for chat (`--message -`, .skilled/bin/bots.cjs:1039), but the workflow gives no quoting or stdin guidance. The command docs claim no injection safety, so per the reach calibration this is hardening, not a P1: the executor is an agent composing one command, not a fixed script.
   - Finding class: class-of-bug (every text-carrying step in both run YAMLs shares the template shape)
   - Scope proof: the four step templates in each YAML were read; no scoped file states quoting rules, and the mode packet (skilled-bot-execution) carries no quoting doctrine either.
   - Affected surface hints: ["/bots:run workflow YAML", "bots CLI answer/chat/remember/channel send"]
   - riskScore: 3 (advisory)

## Traceability Checks

- spec_code — pass: the text-argument contract of the CLI was read at the parser and the verb handlers (parseArgs `--` handling; chat `--message -` stdin read at .skilled/bin/bots.cjs:1039; answer's `<item-id> <text>` argv contract in USAGE:56), and the workflow templates were compared against it.
- checklist_evidence — pass: the security baseline families were walked over the command surface: secrets exposure (no scoped file prints or passes a secret value; `secret list` prints names only, .skilled/bin/bots.cjs:143; channel link takes the secret NAME, USAGE:117), trust boundaries (chat-sourced text into answer/chat positions — finding 5), privilege misuse (no workflow passes `--scope always` or `--expires`, so the command surface cannot mint a standing grant, USAGE:56-60; `--full-access` is opt-in, tty-gated and install-only, bots.cjs:599), and read-only purity (carried from iteration 1: status/doctor routes run read verbs only; child-write refusals exist for in-bot-run writes, .skilled/bin/bots.cjs:1896-1965).
- skill_agent — pass: the owning packet for the run mode was re-read for quoting or secret doctrine (none found — the gap in finding 5 is therefore shared by the packet, recorded as evidence, not a mismatch).
- feature_catalog_code — pass: the channel-setup secrets path matches the catalog (feature-catalog/operator-loop/messaging-channels.md:30; INSTALL-GUIDE.md:357-358 secret steps read the vault, never print values).
- agent_cross_runtime — notApplicable: no cross-runtime mirror claims in scope.
- playbook_capability — notApplicable: read-only review; no scenario executed.

## Integration Evidence

- Named integration surfaces checked: `.skilled/bin/bots.cjs` (CLI parser and verb handlers), `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` (checker reads via node:fs only, no exec/eval), `runtime/lib/installer.ts` (tool path pinning for daemon/tunnel jobs), and the skilled-bot-execution packet. Each cited by path and line above.

## Edge Cases

- The chat stdin form: with `{message}` set to the literal `-`, the workflow's own step template does exercise the CLI's stdin read (bots.cjs:1039), so the stdin path exists inside the workflow; only the quoting guidance is missing. Recorded so the P2 is not over-read as "stdin unsupported".
- Recipe parameter values allow `/`, `*`, `.` and `@` (bots-create-auto.yaml:42); the values are substituted into BOT.md content only, the destination path uses the separately validated bot_id (lowercase letters, digits, hyphens), so no path traversal reaches the filesystem through a parameter value.

## Confirmed-Clean Surfaces

- Secrets: no scoped command file passes or displays a secret value; the vault contract (`secret set` reads from a prompt with echo off or one piped line, never from an argument) is quoted accurately where the docs touch it.
- Standing grants: no workflow step or presentation suggestion passes `--scope always`/`--expires`, so the command surface cannot silently mint a standing grant; the grants verbs themselves are refused inside bot runs (bots.cjs:1965).
- Confirm gates: all five confirm YAMLs stop before the mutating action (create: before handoff; run: before the verb; schedule: before the verb; status: before the read; doctor: before the checker), and the auto workflows' mutation boundaries name only the targets the mode packets own.
- Read-only routes: status and doctor Bash confinement re-verified as carried context; the checker performs fs reads only (bot-check.cjs:29-31) and `setup --check` "asks nothing, starts nothing and needs no tty" (bots.cjs:2325).
- `--full-access`: opt-in, documented as capping to workspace-write without it, tty-gated, and refused on preview (bots.cjs:599).

## Ruled Out

- Recipe parameter validation as an injection hole: ruled out — values land in file content only and the destination path is grammar-checked.
- The doctor setup-check JSON parse as an injection surface: ruled out — the route parses stdout as one document and never interprets it as commands.
- Missing `--scope` support in the run workflow as a security gap: ruled out as a gap — its absence is least-privilege, not a mismatch; the CLI documents the flag for operators who want it (USAGE:56-60).
- Chat `--transcript`/`--list` forms missing from the run workflow: ruled out — run.md promises only "chat", the workflow implements the `--message` form, and no scoped line claims the loop or transcript forms.

## Next Focus

- dimension: none remaining under the 2-iteration cap — traceability and maintainability were not covered; the terminal gates record them as missing coverage
- focus area: the loop stops here per the max-iterations stop policy
- reason: iteration 2 of 2 is the cap
- rotation status: correctness complete (CONDITIONAL), security complete (CONDITIONAL on the carried P1), traceability and maintainability uncovered
- blocked/productive carry-forward: ITER1-P1-001 active; P2 advisories ITER1-P2-001/002/003 and ITER2-P2-005 active
- required evidence: n/a — loop ends
- recovery note: a follow-up review should cover the traceability and maintainability dimensions, which this cap left uncovered

Review verdict: CONDITIONAL
