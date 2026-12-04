# Review Iteration 002

## Dispatcher

- Mode: review, dimension pass 2 of 2, fan-out lineage `deepseek` (run `fanout-deepseek-1796348560447-gbirdp`, generation 1, lineageMode `new`).
- Dimensions reviewed: `security` and `maintainability`, plus the two traceability overlay protocols carried from iteration 1 (`feature_catalog_code`, `playbook_capability`).
- `steer.md` was read again before this iteration: still absent in the lineage directory, so no lead ruling applies.
- Operator review focus: the grant behind the read-only claims, the confirm-mode gates, the channel subverb surface, and whether the mode packets assert something the command files do not implement.

## Files Reviewed

| File | Lines read |
|------|-----------|
| `.skilled/commands/bots/status.md` | 1-4, 21 |
| `.skilled/commands/bots/run.md` | 1-4, 13-23, 38 |
| `.skilled/commands/bots/schedule.md` | 1-4, 13-17 |
| `.skilled/commands/bots/create.md` | 1-4, 13-21, 68-74 |
| `.skilled/commands/doctor/bots.md` | 1-4, 12-20, 68-75 |
| `.skilled/commands/bots/assets/bots-status-auto.yaml` | 16-22, 34-46 |
| `.skilled/commands/bots/assets/bots-status-confirm.yaml` | 18-24, 36-58 |
| `.skilled/commands/bots/assets/bots-run-auto.yaml` | 16-22, 29-58 |
| `.skilled/commands/bots/assets/bots-run-confirm.yaml` | 18-24, 31-69 |
| `.skilled/commands/bots/assets/bots-schedule-confirm.yaml` | 18-24, 38-56 |
| `.skilled/commands/bots/assets/bots-create-confirm.yaml` | 18-24, 38-62 |
| `.skilled/commands/doctor/assets/doctor-bots-auto.yaml` | 16-45 |
| `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml` | 18-56 |
| `.skilled/commands/bots/assets/bots-run-presentation.txt` | 11-26, 48-55 |
| `.skilled/commands/bots/assets/bots-create-presentation.txt` | 52-70 |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | 18-25, 49-74 |
| `.skilled/skills/system-skilled-bots/command-metadata.json` | 1-199 |
| `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md` (evidence) | 18-28 |
| `.skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md` (evidence) | 55-65 |
| `.skilled/skills/system-skilled-bots/feature-catalog/status/status-and-inbox-report.md` (evidence) | 60-70 |
| `.skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md` (evidence) | 54-62 |
| `.skilled/skills/system-skilled-bots/feature-catalog/definition/definition-checker.md` (evidence) | 26-42 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` (evidence) | directory listing plus command-name grep |
| `.skilled/bin/bots.cjs` (evidence) | 442-528, 3436-3520 |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` (evidence) | 489-530 |

## Findings

### P0 Findings

None. The carried-forward P1 was re-read and remains active; no new P0 was confirmed.

### P1 Findings

None new in this pass. `R1-P1-001` (the read-only status route's index write and retention) remains active and was re-verified against the unchanged files at `.skilled/commands/bots/status.md:21` and `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:490`; it is not restated as a new finding.

### P2 Findings

1. **The mode packet claims a Bash allowlist the command files never declare** -- .skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26 -- The routing packet says `/bots:run`, `/bots:schedule` and `/bots:status` are "limited to that CLI by their Bash allowlist", and the status router repeats the same claim in its own words: "Its Bash grant covers only `bots status`, `bots activity`, `bots inbox` and `bots routines`". The frontmatter of all four routers instead grants bare `Bash` with no pattern restriction (`Read, Bash, Grep, Glob`), and the same bare grant is what the shipped mirror carries. No generated contract, compile step or metadata file supplies the missing patterns either. The create router demonstrates that the pack knows how to scope a grant: it grants `Read, Write, Edit, Grep, Glob` and no Bash, which is exactly what its workflow claims.
   - Finding class: `contract-drift` (a declared permission boundary with no implementation surface).
   - Scope proof: the claim is in scope at `.skilled/commands/bots/status.md:21` and `.skilled/commands/bots/assets/bots-status-auto.yaml:20-21`; the contradicting frontmatter is `.skilled/commands/bots/status.md:4`, `.skilled/commands/bots/run.md:4`, `.skilled/commands/bots/schedule.md:4`, `.skilled/commands/doctor/bots.md:4`; the packets asserting the allowlist are `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26` and the status router itself.
   - Affected surface hints: `.skilled/commands/bots/status.md`, `.skilled/commands/bots/run.md`, `.skilled/commands/bots/schedule.md`, `.skilled/commands/doctor/bots.md`, `.skilled/commands/bots/assets/bots-status-auto.yaml`, `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md`.
   - Case: a request routed to `/bots:status` carries text that also names a mutating verb, for example "read the status and also run bots schedule uninstall nightly-report". The read-only route's step list does not authorize that step, but its tool grant does: bare `Bash` admits the command, and nothing in the command file, the workflow or the metadata refuses it, so the only thing standing between the request and the uninstall is the model's compliance with prose.

2. **The `/bots:create` confirm checkpoint sits after the only write, so its Cancel reports a cancelled run on a file that already exists** -- .skilled/commands/bots/assets/bots-create-confirm.yaml:48 -- The confirm workflow copies the template or recipe to `{repo}/bots/{bot_id}/BOT.md` at step line 45 and only then reaches the `draft_written` checkpoint (48-53), whose third option is "Cancel" and whose documented outcome is `STATUS=CANCELLED` (line 62). The other four confirm workflows put their single checkpoint before the action it guards: run before the verb (`.skilled/commands/bots/assets/bots-run-confirm.yaml:50-58`), schedule before the verb, status before the read, doctor before the checker. The command doc states the placement plainly ("stops once, after the BOT.md draft is written and before the handoff", `.skilled/commands/bots/create.md:73`), so the gate is deliberate but it cannot prevent the mutation it appears to guard, and its Cancel outcome misstates the workspace.
   - Finding class: `gate-placement` (a confirm-mode approval that cannot stop the write it follows).
   - Scope proof: both the checkpoint and the write are in `.skilled/commands/bots/assets/bots-create-confirm.yaml`; the doc line that fixes the placement is `.skilled/commands/bots/create.md:73`; the contrasting gates are the four sibling confirm workflows.
   - Affected surface hints: `.skilled/commands/bots/assets/bots-create-confirm.yaml`, `.skilled/commands/bots/create.md`, `.skilled/commands/bots/assets/bots-create-presentation.txt`, `.skilled/skills/system-skilled-bots/command-metadata.json`.
   - Case: an operator runs `/bots:create nightly-report` with `:confirm`, the workflow writes `bots/nightly-report/BOT.md`, the checkpoint offers Proceed, Change or Cancel, and the operator chooses Cancel because they mistyped the bot id. The route ends `STATUS=CANCELLED` while the file it wrote stays on disk, and no later step of the route removes it.

3. **The `/bots:run` channel subverb enumeration omits `setup`, the one subverb the router documents and the CLI implements** -- .skilled/commands/bots/assets/bots-run-auto.yaml:38 -- The `channel_args` input lists "link, unlink, roster, list, send, drain or listen" in both workflows and in the presentation's Auto Resolution Table, while `/bots:run`'s own required-input section documents `channel setup <channel>` as the subverb that "takes a channel from nothing to a linked chat" (`.skilled/commands/bots/run.md:15`), and the CLI's channel parser accepts `setup` and lists it in its refusal message. A request for `channel setup` therefore names a subverb that two of the route's three surfaces say is not part of the input.
   - Finding class: `surface-drift` (input enumeration narrower than the command it routes).
   - Scope proof: the enumeration lines are `.skilled/commands/bots/assets/bots-run-auto.yaml:38`, `.skilled/commands/bots/assets/bots-run-confirm.yaml:40` and `.skilled/commands/bots/assets/bots-run-presentation.txt:22`; the contradicting doc line is `.skilled/commands/bots/run.md:15`; the contradicting CLI line is `.skilled/bin/bots.cjs:442` and the `setup` branch at `.skilled/bin/bots.cjs:528`.
   - Affected surface hints: `.skilled/commands/bots/run.md`, `.skilled/commands/bots/assets/bots-run-auto.yaml`, `.skilled/commands/bots/assets/bots-run-confirm.yaml`, `.skilled/commands/bots/assets/bots-run-presentation.txt`.
   - Case: an operator types `/bots:run channel setup telegram`. The router's required-input section accepts it, but the workflow input table and the presentation table both enumerate the subverbs without `setup`, so an executor that validates against that table reports the subverb as invalid even though `bots channel setup telegram` is supported and is the documented way to link a channel.

## Traceability Checks

| Protocol | Status | Evidence | Note |
|----------|--------|----------|------|
| `feature_catalog_code` | partial | `.skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md:61`, `.skilled/skills/system-skilled-bots/feature-catalog/status/status-and-inbox-report.md:67`, `.skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md:60`, `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26` | Every handler row names the command file it documents, and those rows match the four routers. The routing packet's Bash-allowlist claim has no implementation in the command files: finding 1. |
| `playbook_capability` | notApplicable | `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | The playbook covers CLI capability pages under `activity/`, `apps/`, `channels/`, `conversations/`, `manual-run/`, `memory/`, `request-queue/`; a grep for the four command names returns no page, so no playbook capability claim applies to this target. Recorded `applicable: false` rather than a silent pass. |
| `spec_code` | pass (re-check) | `.skilled/bin/bots.cjs:442`, `.skilled/bin/bots.cjs:528` | Re-checked against the channel parser on the second pass: `setup` is a first-class subverb, which is what finding 3 rests on. No other command-line drift was added. |
| `skill_agent` | pass (re-check) | `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26` | The packet's mode-to-command mapping matches `command-metadata.json` `ownerMode`; only the permission claim drifts, reported as finding 1. |

## Integration Evidence

Named surfaces read for this pass, because they decide the permission and gate claims:

- `.skilled/commands/bots/status.md`, `.skilled/commands/bots/run.md`, `.skilled/commands/bots/schedule.md`, `.skilled/commands/doctor/bots.md` — frontmatter `allowed-tools` lines (line 4 each) and the prose claims they are supposed to enforce.
- `.skilled/commands/bots/create.md` — the Bash-free contrast case: no Bash in the grant, matching the workflow's "this route grants no Bash".
- `.skilled/commands/bots/assets/bots-create-confirm.yaml` — the write step and the checkpoint that follows it.
- `.skilled/commands/bots/assets/bots-run-confirm.yaml`, `.skilled/commands/bots/assets/bots-schedule-confirm.yaml`, `.skilled/commands/bots/assets/bots-status-confirm.yaml`, `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml` — the four pre-action checkpoints used as the contrast for finding 2.
- `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md` — the allowlist claim (line 26).
- `.skilled/bin/bots.cjs:3436-3520` — the posture dispatcher that treats a listener, service or intake id as job-only for enable/disable, confirming the schedule workflow's id handling is correct.
- `.opencode/commands/bots/status.md:4` — the shipped mirror carries the same bare Bash grant, so the drift is not a canonical-only artifact.

## Edge Cases

- **Permission enforcement is runtime-dependent.** Whether `allowed-tools` in command frontmatter is enforced by the active runtime (pi) or only by the Claude-family runtimes governs finding 1's severity. No enforcement surface was found in the repository, and the packet asserts an allowlist regardless, so the finding is recorded as contract drift at P2 rather than as an exploitable boundary break at P1.
- **A stray duplicate narrative exists inside the lineage.** The iteration 1 narrative was first written to `<lineage>/review/iterations/iteration-001.md` and then copied to the canonical `<lineage>/iterations/iteration-001.md`; the misplaced copy was left in place because this run's contract bans `rm`/`mv`. The reducer reads only `<lineage>/iterations/`, so state is unaffected, but the duplicate is visible on disk.
- **`playbook_capability` was checked by grep over the playbook tree and found to have no command-surface claim.** An empty grep is a clean no-hit, recorded as `notApplicable` rather than a pass.
- **The carried-forward P1 was re-read, not re-derived.** Both cited files are unchanged since iteration 1, so its status stands; no downgrade was attempted without new evidence.

## Confirmed-Clean Surfaces

- **Confirm-mode gates exist in all five workflows.** Each confirm YAML carries exactly one checkpoint; each auto YAML carries none. Four of the five place the checkpoint before the action; finding 2 is the one exception.
- **`/bots:create` grants no Bash**, matching its workflow's "this route grants no Bash" and its "do not run the checker from this route" step.
- **`/bots:status` never invokes a mutating verb explicitly.** The four verbs it runs are the four it names; `--rebuild`, `--unregister` and `bots ui` are named only as operator next steps.
- **`/bots:schedule` enable/disable handling of listener and service ids is correct**: `bots.cjs:3439-3442` routes job-only ids to the job switch, and the workflow's four supported ids match `label.ts`'s accepted channel sets.
- **`/doctor:bots` runs the checker and the setup check only**, and both are read-only at the layers read this pass (`bot-check.cjs` has no write call; `setup-steps.ts`'s check path has none either).
- **The run-mode exit-code table and the `drain` semantics** match `bots.cjs` usage and `run-queue-and-answer.md`; no security-relevant divergence was found in the argument surface.

## Ruled Out

- **A hidden mutating verb inside `/doctor:bots`.** `bot-check.cjs` contains no write, delete, rename or spawn call, and `checkFirstRun` reads its setup record without writing. Ruled out by direct read of both layers, iteration 2.
- **A privilege escalation through `--as` or `--role` in the run/schedule workflows.** `resolveActor`/roster validation reject a name the machine cannot take and a role outside `owner|member`; the workflows never pass `--role`. Ruled out by reading `.skilled/bin/bots.cjs:334-396`, iteration 2.
- **A `--full-access` gate gap.** The CLI refuses `--full-access` without a tty for install and refuses it outright for uninstall; the schedule workflow passes it only on install and only when the request asks. Ruled out, iteration 2.

## Focus check

- **Read-only commands run no mutating verb:** re-examined at the permission layer rather than the verb list; finding 1 is the grant gap, and iteration 1's P1 is the verb-path gap.
- **Confirm-mode gates exist:** confirmed for all five; finding 2 is the one gate whose placement weakens it.
- **Presentation matches the workflow:** finding 3 is the one enumeration where the presentation and workflow agree with each other but not with the router or the CLI.
- **Mode packets:** `feature_catalog_code` and `playbook_capability` were run; finding 1 comes from the routing packet, and the playbook has no claim to check.
- **No style preferences:** every finding cites a claim and the contradicting line, not a wording preference.

## Next Focus

- Dimension: none remaining; both iterations are complete.
- Focus area: synthesis. The open set is one P1 (`R1-P1-001`) and five P2 findings; the P0 set is empty.
- Reason: `maxIterations` = 2 reached under `stopPolicy: max-iterations`.
- Rotation status: complete.
- Blocked/productive carry-forward: productive through both passes; nothing blocked.
- Required evidence: already recorded per finding.

Review verdict: CONDITIONAL
