# Review Iteration 001

## Dispatcher

- Mode: review, dimension pass 1 of 2, fan-out lineage `deepseek` (run `fanout-deepseek-1796348560447-gbirdp`, generation 1, lineageMode `new`).
- Dimensions reviewed: `correctness` and `traceability`. A single pass covers both because every correctness claim in this pack is a claim about a CLI command line, so the two cannot be separated without reviewing the same lines twice.
- Review target type: files. Scope is the 21 pre-bound command, workflow, presentation and metadata files listed in `review-scope-files.txt`; the contradicting surfaces read for evidence are `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, and the mode packets.
- Operator review focus: how this iteration addressed it is recorded under **Focus check** below. No `steer.md` exists in the lineage directory at iteration start (read attempt: file absent), so no lead ruling constrains this pass.

## Files Reviewed

| File | Lines read |
|------|-----------|
| `.skilled/commands/bots/create.md` | 1-74 |
| `.skilled/commands/bots/run.md` | 1-74 |
| `.skilled/commands/bots/schedule.md` | 1-76 |
| `.skilled/commands/bots/status.md` | 1-72 |
| `.skilled/commands/doctor/bots.md` | 1-75 |
| `.skilled/commands/bots/assets/bots-create-auto.yaml` | 1-53 |
| `.skilled/commands/bots/assets/bots-create-confirm.yaml` | 1-62 |
| `.skilled/commands/bots/assets/bots-run-auto.yaml` | 1-62 |
| `.skilled/commands/bots/assets/bots-run-confirm.yaml` | 1-74 |
| `.skilled/commands/bots/assets/bots-schedule-auto.yaml` | 1-49 |
| `.skilled/commands/bots/assets/bots-schedule-confirm.yaml` | 1-61 |
| `.skilled/commands/bots/assets/bots-status-auto.yaml` | 1-47 |
| `.skilled/commands/bots/assets/bots-status-confirm.yaml` | 1-59 |
| `.skilled/commands/bots/assets/bots-run-presentation.txt` | 1-101 |
| `.skilled/commands/bots/assets/bots-schedule-presentation.txt` | 1-87 |
| `.skilled/commands/bots/assets/bots-status-presentation.txt` | 1-82 |
| `.skilled/commands/bots/assets/bots-create-presentation.txt` | 1-103 |
| `.skilled/commands/doctor/assets/doctor-bots-auto.yaml` | 1-46 |
| `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml` | 1-58 |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | 1-115 |
| `.skilled/skills/system-skilled-bots/command-metadata.json` | 1-199 |
| `.skilled/bin/bots.cjs` (evidence) | 34-290, 442-700, 2089-2390, 2664-2760, 2854-2975, 3300-3450 |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` (evidence) | 489-530, 810-830 |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` (evidence) | 660-770 |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` (evidence) | 100-200, 1130-1205 |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` (evidence) | 140-200 |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` (evidence) | 405-438 |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` (evidence) | 55-95 |

Every command line a workflow step would run was checked against `parseArgs` in `.skilled/bin/bots.cjs`: verb, positional count, allowed options, and the dispatch arm that serves it. All 21 command lines the four workflows name are accepted by the parser; the findings below are about what the commands claim those lines do, not about syntax.

## Findings

### P0 Findings

None. No correctness failure, security vulnerability or spec contradiction at P0 severity was confirmed in this pass.

### P1 Findings

1. **A read-only route builds the status index and applies retention: `/bots:status` writes and deletes while it claims it only reads** -- .skilled/commands/bots/status.md:21 -- The route declares "This command is read-only" and limits its Bash grant to `bots status`, `bots activity`, `bots inbox` and `bots routines`; the status workflow's boundary repeats `read_only: true` with `allowed_targets: none: this route only reads` and the invariant "It never runs --rebuild". The `status` and `activity` verbs both go through `openSnapshot`, which calls `rebuildIndex` whenever the status index is missing. `rebuildIndex` creates the index folder, writes a new index file, renames it into place, and then executes the retention plans it built, deleting run rows, run folders and item files. So a first ever `/bots:status` read is a write, and on a state root that predates the index it is also the read that performs retention.
   - Finding class: `behavior-contract` (declared read-only invariant contradicted by the invoked verb's write path).
   - Scope proof: the claim is inside the review scope (`.skilled/commands/bots/status.md:21`, `.skilled/commands/bots/assets/bots-status-auto.yaml:17-21`, `.skilled/skills/system-skilled-bots/command-metadata.json:157`); the contradicting code is read-only context outside the target, cited as the contradiction the focus asks for.
   - Affected surface hints: `.skilled/commands/bots/status.md`, `.skilled/commands/bots/assets/bots-status-auto.yaml`, `.skilled/commands/bots/assets/bots-status-confirm.yaml`, `.skilled/commands/bots/assets/bots-status-presentation.txt`, `.skilled/skills/system-skilled-bots/command-metadata.json`.
   - Case: an operator on a repository whose state root holds run records but no `index/status.db` (a fresh clone of `~/.skilled`, or an index removed to force a rebuild) runs `/bots:status` with no suffix. The route takes the confirm workflow, the operator proceeds, and `bots status` builds the index and runs retention: run folders and item files past the retention window are deleted. The result display says "this command is read-only" and names `bots status --rebuild` as the only index writer, which the operator never ran.

```json
{
  "type": "behavioral-contract",
  "claim": "The /bots:status route states it only reads and never rewrites the status index, but its status and activity verbs build the index when it is missing, which writes a new index file and executes retention deletes.",
  "evidenceRefs": [
    ".skilled/commands/bots/status.md:21",
    ".skilled/commands/bots/assets/bots-status-auto.yaml:17",
    ".skilled/commands/bots/assets/bots-status-auto.yaml:21",
    ".skilled/skills/system-skilled-bots/command-metadata.json:157",
    ".skilled/bin/bots.cjs:2897",
    ".skilled/skills/system-skilled-bots/runtime/lib/status.ts:490",
    ".skilled/skills/system-skilled-bots/runtime/lib/status.ts:812",
    ".skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:684",
    ".skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:756"
  ],
  "counterevidenceSought": "Checked whether openSnapshot builds only in memory (rebuildIndex renames a temp database into place at status-index.ts:757 and deletes run folders after the rename), whether retention runs on a read (status.ts:511-515 documents that only a build applies retention, and this path is a build), whether the verbs are otherwise pure (statusReport and activityReport both call openSnapshot), and whether the route could only reach a populated index (openSnapshot builds exactly when readSnapshot reports index-missing). No counterevidence found: the build-and-retain path is reachable from the documented, no-flag read.",
  "alternativeExplanation": "The read-only claim may be scoped to 'runs no mutating verb', treating a derived cache and its policy retention as part of a read; under that narrow reading the same evidence is a documentation overclaim at P2.",
  "finalSeverity": "P1",
  "confidence": 0.72,
  "downgradeTrigger": "Downgrade to P2 if the read-only claim is authoritatively scoped to 'no mutating verb and no explicit --rebuild', or if the index build is documented as a permitted side effect of the read in status.md, the status workflow or command-metadata.json."
}
```

### P2 Findings

2. **The `/bots:schedule` id and flag surface omits the ids and flags the CLI installs for intake jobs** -- .skilled/skills/system-skilled-bots/command-metadata.json:106 -- The metadata argument hint is `<preview|install|uninstall|enable|disable|pause|resume> <bot-id|listen:<channel>>`, the presentation's usage line is `<bot-id>` only, and neither the command doc nor the presentation names `intake:<provider>`, `--port` or `--team`. The CLI accepts all three: `bots schedule install intake:<provider> --port <n>` is documented in its own usage (`bots.cjs:66-73`), `parseArgs` accepts a schedule id with that prefix, `installer.ts:115` defines `INTAKE_ID_PREFIX`, and `installer.ts:1180` refuses `--port` only for non-intake ids. The `daemon:signal` and `tunnel:whatsapp` ids are documented in the command doc and the workflow but are likewise absent from the metadata hint and the presentation usage line.
   - Finding class: `metadata-drift` (command metadata and presentation narrower than the CLI surface the same pack invokes).
   - Scope proof: all three drifting surfaces are in scope; the CLI usage and installer lines are the contradicting evidence.
   - Affected surface hints: `.skilled/skills/system-skilled-bots/command-metadata.json`, `.skilled/commands/bots/schedule.md`, `.skilled/commands/bots/assets/bots-schedule-presentation.txt`, `.skilled/commands/bots/assets/bots-schedule-auto.yaml`.
   - Case: an operator asks `/bots:schedule install intake:github --port 47900`. The command doc's accepted-input section says the action is one of seven and the id is a bot id, `drain`, `listen:<channel>`, `daemon:signal` or `tunnel:whatsapp`; the workflow has no input slot for a port or a team, so a literal executor following the workflow either drops the port and installs on the default 47800, or reports the flags as unrecognized even though `bots schedule install intake:github --port 47900` succeeds.

3. **`--as` is exposed by one `/bots:run` surface, omitted by two others and missing from the metadata hint** -- .skilled/commands/bots/run.md:3 -- The argument hint is `<bot-id|drain|enqueue ...|skill propose> [--repo <path>] [:auto|:confirm]` and the metadata hint repeats it without `--as`, while the presentation's own usage line includes `[--as <name>]` and the workflow declares `as` as an input that adds `--as {as}` to `bots run`. The CLI supports it (`VERB_SPECS.run` at `.skilled/bin/bots.cjs:238` lists `as`, and the usage at `.skilled/bin/bots.cjs:38` prints `run <id> [--schedule-index <n>] [--as <name>]`), and the run record's actor comes from it.
   - Finding class: `metadata-drift` (three command surfaces disagree on an accepted flag).
   - Scope proof: run.md, its presentation and the metadata entry are in scope; the CLI option table is the contradiction.
   - Affected surface hints: `.skilled/commands/bots/run.md`, `.skilled/commands/bots/assets/bots-run-presentation.txt`, `.skilled/skills/system-skilled-bots/command-metadata.json`.
   - Case: an operator types `/bots:run my-bot --as michel` from the argument hint. The hint rejects the flag and the router's own workflow inputs accept it only when the request names it; an operator who reads run.md alone never learns the run record can be attributed to them, so the run records the OS user instead.

## Traceability Checks

| Protocol | Status | Evidence | Note |
|----------|--------|----------|------|
| `spec_code` | partial | `.skilled/bin/bots.cjs:237-262`, `.skilled/commands/bots/run.md:49-56` | Every command line a step names parses to the verb, id count and options the workflow assumes (run, enqueue, drain, answer, chat, channel, remember, skill propose, schedule preview/install/uninstall, enable, disable, pause, resume, status, activity, inbox, routines, `bot-check.cjs`, `setup --check --json`). Three claims about that surface drift: findings 1-3. |
| `checklist_evidence` | notApplicable | `.skilled/commands/bots/status.md:2-4` | No `checklist.md` governs this target; it is a command pack, not a spec packet, so there is no checklist row to evidence. Recorded `applicable: false` rather than a silent pass. |
| `skill_agent` | pass | `.skilled/commands/bots/create.md:32`, `.skilled/commands/bots/run.md:34`, `.skilled/commands/bots/schedule.md:36`, `.skilled/commands/bots/status.md:32`, `.skilled/commands/doctor/bots.md:6` | Each router names an owner packet, each named `SKILL.md` exists, and `command-metadata.json` `ownerMode` values match: `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling`, `skilled-bot-status`. |
| `agent_cross_runtime` | pass | `.opencode/commands/bots/status.md:4` vs `.skilled/commands/bots/status.md:4` | The runtime mirror carries the same frontmatter line that the canonical file carries; no drift found in the one mirrored command sampled. The mirror is treated as read-only packaging, not as the source of truth. |

## Integration Evidence

Named surfaces read for this pass, because they decide the command lines the steps run:

- `.skilled/bin/bots.cjs` — `USAGE` (34-178), `VERB_SPECS`/`KNOWN_OPTIONS` (237-266), `parseArgs` (553-680), `parseChannel` (442-528), `scheduleVerb`/`schedulePreviewVerb` (2664-2755), `statusVerb` (2854-2906), `activityVerb` (2911-2952), `runSetupVerb` (2243-2385), the dispatch table (3300-3450).
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` — `statusReport`/`openSnapshot`/`activityReport` (489-530, 810-827).
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` — `rebuildIndex` (684-770).
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` — service/intake id prefixes (105-150), install preflight and the `--port`/`--team` refusals (1130-1205).
- `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` — `buildListenLabel`/`buildDaemonLabel`/`buildTunnelLabel` (151-190) and `CONFIGURED_CHANNELS` (`.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:274`).
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` — CLI contract (414-438) and the invariant line format the doctor presentation parses.

## Edge Cases

- **Pre-bound scope vs discovered scope.** `step_scope_discovery` was pre-bound, so no glob expansion or cross-reference discovery ran; the 21 files are taken as given. A cross-reference the pre-bound list would have added (for example the mode packet `runtime/` files) was read as evidence only, never promoted into scope.
- **The lineage's first read of `steer.md` failed because the file does not exist.** Recorded, not treated as missing evidence for any claim.
- **`docs`-mirror equality is sampled, not proven for all commands.** The mirror comparison in `agent_cross_runtime` covers `status.md` only; the other mirrors were not read this pass, so the protocol result is stated for the sampled file.
- **`bots status` is also called by the schedule workflow** (`.skilled/commands/bots/assets/bots-schedule-auto.yaml:44`). That route is not declared read-only, so the same index build there is not a contradiction; finding 1 is scoped to the status route's read-only claim.
- **`--source chain|answer|git-commit` refusal** (`.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43`) is not surfaced in `/bots:run`; judged out of scope for this pass because the run workflow never constructs those sources.

## Confirmed-Clean Surfaces

- `bots:create`: the recipe shape the workflow describes (`.skilled/commands/bots/assets/bots-create-auto.yaml:40-43`) matches `recipe.json` (`parameters[].name/prompt/required`, `defaults`, `commands`), the referenced template and mode contract exist, and the router grants no Bash, matching the workflow's "this route grants no Bash".
- `bots:run` command lines: all eight verbs and their argument order parse as named; `--key`/`--event-id` alternates and the exit-code table (0/1/2/3/4/5) match `run-queue-and-answer.md` and `bots.cjs` usage.
- `bots:schedule` verbs: the seven actions map onto `bots schedule ...` for preview/install/uninstall and `bots enable|disable|pause|resume` for postures, exactly as the workflow writes them; `drain`, `listen:<channel>`, `daemon:signal` and `tunnel:whatsapp` all resolve in the installer.
- `bots:status` verb choice: `status`, `inbox`, `activity`, `routines` are the four read verbs the route names; `--all` is refused by the CLI for `activity`/`routines` exactly as the workflow warns; `--rebuild` and `--unregister` are never invoked by the route.
- `doctor:bots`: `bot-check.cjs "{root}" [--strict]` matches the checker's positional contract and exit codes 0/1/2; `setup --check --json --repo "{root}"` matches the setup parser and the `--json`-only-with-`--check` rule; the setup document's `steps[].id/state/detail` plus `next` shape matches the presentation.
- All five confirm workflows carry exactly one checkpoint; all five auto workflows carry none.

## Ruled Out

- **A missing or wrong script path.** Every command line names an existing script and every referenced asset path exists (template, recipes folder, four mode `SKILL.md` files, `run-queue-and-answer.md`, `bot-check.cjs`). Ruled out by direct existence checks, iteration 1.
- **An argument-count or unknown-flag break in any workflow command line.** Every line parses under `parseArgs` with the positional counts the parser enforces (`answer` 2, `skill` 2, `schedule` 2, `run` 1, `remember` 1, `chat` 1, `channel` 0 with its own subverb parser, `status`/`activity`/`routines`/`inbox`/`drain` 0). Ruled out, iteration 1.
- **An exit-code mismatch in `/bots:run`.** The workflow's 0/1/2/3/4/5 table matches the CLI usage line and the execution reference one for one. Ruled out, iteration 1.

## Focus check

- **Command lines and their verbs/flags/ids:** checked for all four command packs and the doctor; findings 2 and 3 are the id/flag drift, and every other line was confirmed parseable.
- **`listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `drain`:** the id grammar matches `installer.ts` and `label.ts`; the omission is in the command surfaces, reported as finding 2 rather than as a CLI error.
- **Auto and confirm YAML agreement:** confirmed for run, schedule, status and doctor (same steps plus one checkpoint); create differs only where interactive parameter prompting is the point.
- **Presentation vs workflow:** presentation tables mirror the workflow inputs except the omissions in findings 2 and 3.
- **Read-only commands run no mutating verb:** finding 1 is the one read verb whose code path mutates.
- **Confirm-mode gates exist:** confirmed, one per confirm workflow; gate placement is carried to iteration 2 for the maintainability pass.
- **Tied to command file line plus contradicting code line:** every finding cites both.

## Next Focus

- Dimension: security and maintainability (iteration 2 of 2), with the remaining traceability overlay protocols (`feature_catalog_code`, `playbook_capability`).
- Focus area: the Bash grant behind the read-only claims, the create confirm checkpoint's placement relative to the write, and the channel subverb enumeration in `/bots:run`.
- Reason: iteration 1 covered correctness and traceability; the grant and gate questions need the mode packets and the workflow gates, which this pass only sampled.
- Rotation status: advance from correctness/traceability to security/maintainability.
- Blocked/productive carry-forward: productive (direct read of command file plus CLI). No approach is blocked.
- Required evidence: `file:line` on the command file and the contradicting packet or CLI line for each finding.

Review verdict: CONDITIONAL
