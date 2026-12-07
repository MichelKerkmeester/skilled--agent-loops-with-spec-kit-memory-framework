# Deep Review Iteration 001

## Dispatcher

- Lineage: fanout-glm-1796348560447-gbirdp (fan-out lineages/glm, cycle-03), generation 1, lineageMode new
- Mode: review, iteration 1 of 2, stop policy max-iterations (convergence telemetry only)
- Dimension this iteration: correctness
- Operator review focus (addressed in addition to the dimension): mismatches between the bots slash commands and the real bots CLI, the /doctor:bots checker and the owning mode packets — verbs, subcommands, flags, argument order, ids, exit codes, parsed refusal lines, script paths, auto/confirm agreement, presentation/workflow agreement, metadata agreement, read-only purity, confirm-mode gates.
- How the focus was addressed: every command line any workflow step would run was read from the scoped files and checked against the CLI surface in `.skilled/bin/bots.cjs` (USAGE block, verb dispatch, option tables), the runtime modules the CLI delegates to (`runtime/lib/installer.ts`, `label.ts`, `setup-steps.ts`, `first-run-setup.ts`), the definition checker `scripts/bot-check.cjs`, and the owning mode packets. Auto/confirm agreement and confirm-mode gates were compared pair-wise for all five commands; presentation usage lines were compared against their own resolution tables and the workflows; metadata descriptions and argument hints were compared against the command docs and the CLI.

## Files Reviewed

- .skilled/commands/bots/create.md, run.md, schedule.md, status.md
- .skilled/commands/bots/assets/bots-{create,run,schedule,status}-{auto,confirm}.yaml and presentation.txt (12 files)
- .skilled/commands/doctor/bots.md; .skilled/commands/doctor/assets/doctor-bots-{auto,confirm}.yaml, doctor-bots-presentation.txt
- .skilled/skills/system-skilled-bots/command-metadata.json
- Check-against surfaces (read-only evidence): .skilled/bin/bots.cjs (USAGE lines 34-166; verb option tables 251-259; dispatch 3327-3520), .skilled/skills/system-skilled-bots/runtime/lib/installer.ts (105-115, 1168, 1178), runtime/lib/label.ts (151-157), runtime/lib/setup-steps.ts (90, 484-496), runtime/lib/first-run-setup.ts (1104-1124), scripts/bot-check.cjs (20-24, 157, 166-176, 274, 419-434), feature-catalog/scheduling/launchd-installer.md:34, feature-catalog/feature-catalog.md:154, skilled-bot-execution/references/messaging-channels.md:30, ARCHITECTURE.md:81, INSTALL-GUIDE.md:48

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Run workflow and presentation omit the `channel setup` subverb their router documents** -- .skilled/commands/bots/assets/bots-run-auto.yaml:38
   - Case: the operator runs `/bots:run channel setup telegram`. run.md:15 names `setup` as one of the `channel` verb's actions and the CLI implements it (`bots channel setup <channel>`, .skilled/bin/bots.cjs:134-139), but the run workflow's `channel_args` input lists only "link, unlink, roster, list, send, drain or listen" and the workflow's execution steps define a command only for those; no step matches `setup`, so the run mode cannot execute a verb its own router promises and the CLI supports. The same omission is copied in bots-run-confirm.yaml:40 and bots-run-presentation.txt:22.
   - Claim: the run route's workflow cannot fulfill the `channel setup` action that run.md:15 documents and the CLI exposes, because the workflow's subverb list and step table omit it.
   - evidenceRefs: [".skilled/commands/bots/run.md:15", ".skilled/commands/bots/assets/bots-run-auto.yaml:38", ".skilled/commands/bots/assets/bots-run-confirm.yaml:40", ".skilled/commands/bots/assets/bots-run-presentation.txt:22", ".skilled/bin/bots.cjs:134"]
   - counterevidenceSought: a line in the run mode packet or the YAMLs that deliberately excludes `channel setup` from /bots:run and routes it elsewhere; none found in skilled-bot-execution or the scoped assets.
   - alternativeExplanation: channel setup could be intentionally left to a different command; but no scoped file says so, and run.md:15 explicitly documents it inside /bots:run's verb list, so the omission reads as drift, not routing.
   - finalSeverity: P1
   - confidence: 0.9
   - downgradeTrigger: a scoped line that re-routes `channel setup` out of /bots:run would downgrade this to P2 documentation drift.
   - Compact skeptic/referee: skeptic asked whether the CLI `channel setup` is reachable from any other scoped command — doctor and the other three bots commands never run channel verbs, and run.md's summary promises "exactly one verb", so the referee keeps P1.
   - Finding class: class-of-bug (the same subverb list is copied in three files; fixing the list and adding the step covers all)
   - Scope proof: the omission is proven by the three scoped files' own subverb lists against run.md:15 and the CLI USAGE line; no other route owns channel verbs.
   - Affected surface hints: ["/bots:run workflow YAML", "/bots:run presentation", "bots CLI channel verb"]

### P2 Findings

2. **command-metadata.json /bots:schedule entry lags the CLI and the command doc on job ids** -- .skilled/skills/system-skilled-bots/command-metadata.json:106
   - Case: the metadata's argumentHint is `<preview|install|uninstall|enable|disable|pause|resume> <bot-id|listen:<channel>>` and its description says "or a bot channel's listener job", while schedule.md:2-3 says "listener, daemon or tunnel job" and hints `<bot-id|listen:<channel>|daemon:signal|tunnel:whatsapp>`; the runtime accepts `daemon:<channel>` and `tunnel:<channel>` install ids (.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:109-115) and enable/disable act on those job-only ids (.skilled/bin/bots.cjs:3427-3443). A metadata consumer cannot see that scheduling the Signal daemon or WhatsApp tunnel jobs is in scope for /bots:schedule.
   - Finding class: instance-only
   - Scope proof: only the schedule entry of command-metadata.json drifts; the create/run/status entries match their command docs verbatim (command-metadata.json:5,52,155 vs create.md:2, run.md:2, status.md:2).
   - Affected surface hints: ["command-metadata.json", "/bots:schedule argument routing"]

3. **schedule.md argument-hint omits the reserved `drain` id and `intake:<provider>`** -- .skilled/commands/bots/schedule.md:3
   - Case: the hint names `<bot-id|listen:<channel>|daemon:signal|tunnel:whatsapp>` but the CLI reserves `drain` for the queue-drain job (`schedule install drain`, .skilled/bin/bots.cjs:65-66) and `intake:<provider>` for webhook listeners (.skilled/bin/bots.cjs:67-71); the sibling workflow YAMLs and the presentation table both document `drain` (bots-schedule-auto.yaml:32, bots-schedule-confirm.yaml:34, bots-schedule-presentation.txt:16). The command doc's usage line is narrower than the CLI and its own sibling assets.
   - Finding class: class-of-bug (id grammar documented in one place lags the shared grammar)
   - Scope proof: the four sibling surfaces (CLI usage, both YAMLs, presentation table) agree on `drain`; only schedule.md:3 omits it.
   - Affected surface hints: ["/bots:schedule argument-hint", "bots CLI schedule install"]

4. **schedule presentation usage line omits every reserved job id** -- .skilled/commands/bots/assets/bots-schedule-presentation.txt:36
   - Case: the fail-fast usage shows `/bots:schedule <preview|install|uninstall|enable|disable|pause|resume> <bot-id> [--repo <path>] [--full-access]` — bot-id only — directly under a resolution table (line 16) that accepts `drain` and `listen:<channel>`, and beside a workflow that accepts both. An operator who mistypes a listener id sees a usage line that says only bot ids are valid.
   - Finding class: instance-only
   - Scope proof: the presentation's own table (line 16) contradicts its usage line (line 36) inside one file; the workflow YAMLs agree with the table.
   - Affected surface hints: ["/bots:schedule presentation"]

## Traceability Checks

- spec_code — pass: every command line a workflow step runs was checked against the CLI: run/enqueue/drain/answer/chat/channel/remember/skill propose (.skilled/bin/bots.cjs:40-102, 3327-3520), schedule preview/install/uninstall + enable/disable/pause/resume (.skilled/bin/bots.cjs:55-73, 3427-3443), status/inbox/activity/routines (.skilled/bin/bots.cjs:151-165, 256-257), setup --check --json (.skilled/bin/bots.cjs:127-130, 2243-2325; runtime/lib/setup-steps.ts:90, 484-486), bot-check.cjs positional root and --strict (scripts/bot-check.cjs:20-24).
- checklist_evidence — pass: the refusal codes and exit codes the docs parse were each located in code: exit codes 0-5 (.skilled/bin/bots.cjs:80), schedule-not-cron incl. drain preview (.skilled/bin/bots.cjs:2718, 2728), listen-channel-invalid (runtime/lib/label.ts:157), tool-path-invalid/tunnel-kind-invalid (runtime/lib/installer.ts:1168, 1178), child-write-refused (.skilled/bin/bots.cjs:1896), checker PASS/FAIL/WARN/INFO prefixes and exit 0/1/2 (scripts/bot-check.cjs:22, 166-176, 274).
- skill_agent — pass: each command doc names its owning packet and the packet exists and matches the delegation (create.md:21 → skilled-bot-creation; run.md:23 → skilled-bot-execution; schedule.md:25 → skilled-bot-scheduling; status.md:21 → skilled-bot-status; doctor bots.md:20 → skilled-bot-creation owns edits). The execution packet's own channel reference agrees with the daemon/tunnel claims (skilled-bot-execution/references/messaging-channels.md:30).
- feature_catalog_code — pass: the launchd-installer and feature-catalog entries match the CLI id grammar and refusals (feature-catalog/scheduling/launchd-installer.md:34, feature-catalog/feature-catalog.md:154).
- agent_cross_runtime — notApplicable: the reviewed commands are single-runtime .skilled/commands surfaces with no cross-runtime mirror claims in scope.
- playbook_capability — notApplicable: this iteration verified documents against code by reading; no playbook scenario was executed, and the review target is read-only.

## Integration Evidence

- Named integration surfaces checked: `.skilled/bin/bots.cjs` (CLI), `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` (definition checker), `.skilled/skills/system-skilled-bots/runtime/lib/{installer,label,setup-steps,first-run-setup}.ts` (runtime), and the four owning mode packets under `.skilled/skills/system-skilled-bots/skilled-bot-*/`. Each was cited by path and line above.

## Edge Cases

- daemon:/tunnel: ids never appear literally in bots.cjs (the id grammar lives in the runtime installer, installer.ts:105-115), so a grep of the CLI alone would wrongly report schedule.md:15 as fiction; resolved by reading the installer and the job-only branch at bots.cjs:3427-3443. Recorded so a later iteration does not re-litigate.
- command-metadata.json holds no /doctor:bots entry. No scoped or packet line claims the metadata must list doctor commands (the file's entries are all `/bots:*`), so the absence is not recorded as a mismatch.

## Confirmed-Clean Surfaces

- Exit-code contract: the run YAMLs' table (0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision) matches the CLI USAGE exit line exactly (.skilled/bin/bots.cjs:80).
- Auto/confirm agreement: all five command pairs are step-identical apart from the one declared checkpoint (create: draft_written; run: verb_resolved; schedule: verb_resolved; status: view_resolved; doctor: target_resolved), and each command doc's workflow summary describes that checkpoint at the right point.
- Confirm-mode gates exist in all five confirm YAMLs, each with Proceed/Change/Cancel and wait_for user_reply.
- Read-only purity: /bots:status runs only bots status/inbox/activity/routines (bots-status-*.yaml:38-39), never --rebuild/--unregister/bots ui, and the CLI indeed accepts --rebuild/--unregister only on status (bots.cjs:151-155) and takes --all on activity/routines by no route (bots.cjs:256-257 `options: ['json']`). /doctor:bots runs the checker and `setup --check --json` only; both read (bot-check.cjs writes nothing; setup --check "asks nothing, starts nothing" — bots.cjs:2325).
- /bots:create grants no Bash and runs no CLI verb (create.md:4,21; both create YAML invariants), and prints recipe operator commands without running them (bots-create-auto.yaml:47).
- status presentation's operator-only suggestions (`bots status --rebuild`, `bots ui`) match real CLI verbs (bots.cjs:151, 162), named not run.
- schedule `--full-access` is install-only and preview refuses it (.skilled/bin/bots.cjs:599); the YAMLs and presentation state the same.
- `--event-id <id>` in place of `--key` for enqueue (bots-run-*.yaml:36) matches USAGE line 47; `chat --message -` stdin form matches USAGE line 96.

## Ruled Out

- schedule.md daemon/tunnel claims being fiction: disproved — the runtime installer owns those id prefixes and ARCHITECTURE.md:81 cites the job-only enable/disable branch.
- Metadata missing /doctor:bots as a mismatch: ruled out — no scoped line requires doctor commands in command-metadata.json.
- `workflow`, `workflow-steps` bare invariant ids: the checker emits `workflow.<reason>` ids (bot-check.cjs:75-81), which satisfy the docs' "or starts with `workflow.`" form; no mismatch.
- Doctor --root vs checker positional: not a mismatch — the YAML resolves `--root` and passes it positionally, which is the checker's documented form (bot-check.cjs:20).

## Next Focus

- dimension: security
- focus area: the same command surfaces under the security dimension — trust boundaries in the verb arguments the workflows interpolate into shell-visible positions, the secrets paths the doctor/setup legs name, the confirm gates as the only barrier before mutating verbs, and the read-only routes' Bash grants
- reason: iteration 2 is the last under the cap; the focus's mismatch sweep continues with injection/exposure eyes on the same files
- rotation status: correctness complete (verdict CONDITIONAL), security next, traceability and maintainability will not be covered within the 2-iteration cap — recorded as a known coverage limit for terminal gates
- blocked/productive carry-forward: correctness verdict CONDITIONAL carried on finding 1 (P1); the id-drift findings (2-4) are advisory carry-forward
- required evidence: each security finding must cite the command file and line plus the contradicting code path
- recovery note: n/a

Review verdict: CONDITIONAL
