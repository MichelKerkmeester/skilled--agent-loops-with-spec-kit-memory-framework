# Alignment report: topic cli-hub-rename

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic cli-hub-rename`
- Commits: `737135ba9cf7a8b5c5530dac07868d70641ed39c` to `737135ba9cf7a8b5c5530dac07868d70641ed39c`, 0 first-parent commits
- Files: 705, of which 560 uncommitted or untracked
- Owners: 22
- Findings: 15 (P0 0, P1 12, P2 3), 8 literal, 0 inferred, 0 outside the scope; 1 more overturned by the critic and not counted
- Open findings: 15 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3, L4, L5, L6, L7, L8
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 705 | lens only |
| D2 | Topic checks pass | yes | 0 | 1 |

## Battery

pass 0, fail 1, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| fail | P1 | no | `D2-old-names-absent` | 1 | 3034 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 judgment `.skilled/bin/README.md:28`: The text says the build and `--check` fail with a restore-folder path when authored source is missing; line 165 repeats this claim. In a recognized host repository, `--check` instead prints a host-skip message and returns before checking for the authored source (`.skilled/bin/compiled-route-sync.cjs:1112,1150-1157`).
  - Evidence: `rg -n 'HOST_SKIP_MESSAGE|if \(authoredRootState|process\.stdout\.write\(.*HOST_SKIP_MESSAGE|requireAuthoredRoot\(\)' .skilled/bin/compiled-route-sync.cjs` exit 0: ...1112:const HOST_SKIP_MESSAGE = "SKIP: host repository; the authored compiled-routing source ships only in Skilled's own checkout"; 1152: if (authoredRootState(REPO_ROOT) === 'host-skip') { 1153: process.stdout.write(`${HOST_SKIP_MESSAGE}\n`); 1156: requireAuthoredRoot(); 1181: requireAuthoredRoot();
- **L1-2** P1 judgment `.skilled/bin/README.md:28`: The claim `Each failure names the manifest to copy or restore` is repeated at line 164, but the guard has failure paths for invalid manifests and inputs that do not compile without a manifest fix path. For compile errors it prints only that routing inputs do not compile (`.skilled/bin/compiled-route-guard.cjs:171-179,240-243`).
  - Evidence: `rg -n 'if \(!freshness\.manifestValid\)|reason === .stale-manifest.|reason\)|Routing inputs do not compile|inputs-do-not-compile' .skilled/bin/compiled-route-guard.cjs` exit 0: ...ason); 225: const stale = failures.filter((f) => f.reason === 'stale-manifest'); 240: const broken = failures.filter((f) => f.reason === 'inputs-do-not-compile'); 242: process.stdout.write(`Routing inputs do not compile, so these cannot be re-minted yet: ${broken.map((f) => f.hubId).join(', ')}\n`);
- **L1-3** P1 judgment `.skilled/bin/README.md:164`: The row lists `--warn-only` but describes the guard as failing on these conditions without explaining that this flag makes it exit 0 even when failures are reported. The code sets the flag and uses it to determine the exit status (`.skilled/bin/compiled-route-guard.cjs:196,247`).
  - Evidence: `rg -n -C 1 'const warnOnly|process\.exit\(warnOnly' .skilled/bin/compiled-route-guard.cjs` exit 0: 195- } 196: const warnOnly = args.includes('--warn-only'); 197- const asJson = args.includes('--json'); -- 246- 247: process.exit(warnOnly || failures.length === 0 ? 0 : 1);
- **L2-1** P1 literal `.skilled/skills/sk-code/manual-testing-playbook/skill-advisor-integration/advisor-probe-battery.md:47`: The row says "| N4 | sk-doc | doc structure | `Reorganize the cli-opencode README into Quick Start, Architecture, and Reference sections.` |", but the same document's note says this prompt routes to `system-cli-orchestration`. The active registry defines `cli-opencode` as an executor (`mode-registry.json:33-42`); the advisor routes a direct executor alias (`executor-delegation.ts:465-468`) and lif...
  - Evidence: `nl -ba .skilled/skills/system-cli-orchestration/mode-registry.json | sed -n '33,43p'; nl -ba .skilled/skills/system-skilled-advisor/runtime/lib/scorer/executor-delegation.ts | sed -n '200,213p;267,268...` exit 0: ...dence(rec.reason, decision.evidence), 588 }; 600 if (executorRec === null) { 603 executorRec = synthesizeExecutorRecommendation(liftId, ctx.projection, ranked, decision.evidence); 610 if (workflowOwner !== null) { 619 return [workflowOwner, hubBelowOwner, ...rest]; 622 return [executorRec, ...rest];
- **L2-2** P1 judgment `.skilled/skills/sk-code/manual-testing-playbook/skill-advisor-integration/advisor-probe-battery.md:23`: The doc says positives should have `passes_threshold` true at `--threshold 0.8`, and its command at line 71 supplies only that threshold. The advisor requires both confidence at or above the confidence threshold and uncertainty at or below the uncertainty threshold (`fusion.ts:1458-1460`). The default uncertainty threshold is 0.35 and `SPECKIT_ADVISOR_UNCERTAINTY_THRESHOLD` can override it (`compa...
  - Evidence: `nl -ba .skilled/skills/sk-code/manual-testing-playbook/skill-advisor-integration/advisor-probe-battery.md | sed -n '23p;71p'; nl -ba .skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts...` exit 0: ...float, default=DEFAULT_UNCERTAINTY_THRESHOLD, 5788 help='Maximum uncertainty threshold for recommendations in dual-threshold mode (default: 0.35).') 5789 parser.add_argument('--confidence-only', action='store_true', 5790 help='Use confidence-only filtering and bypass uncertainty checks explicitly.')
- **L3-1** P1 literal `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/compiled-routing-architecture.md:70`: The resolver also requires the routed snapshot’s generation to match `manifest.selectedPolicy.generation`. A mismatch returns null and falls back to legacy routing. The later freshness note mentions the hash check but omits generation equality, leaving the listed resolver conditions incomplete.
  - Evidence: `rg -n -C 2 'route\.effectivePolicyHash|route\.generation' .skilled/bin/lib/compiled-routing/014-runtime-engine/lib/resolve.cjs` exit 0: 110- // unselected policy on the routing hot path. 111- const selected = manifest.selectedPolicy || {}; 112: if (route.effectivePolicyHash !== selected.effectivePolicyHash 113: || route.generation !== selected.generation) { 114- return null; 115- }
- **L6-1** P1 literal `.skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hook-scenarios/turn-start-advisor-uptake.md:45`: The failure triage says “Run the advisor on the prompt with `node .skilled/bin/skill-advisor.cjs advisor_recommend`.” That command supplies no prompt. The advisor tool requires `prompt` in its schema (`.skilled/skills/system-skilled-advisor/runtime/tools/advisor-recommend.ts:37`), and the CLI rejects a missing required key (`.skilled/skills/system-skilled-advisor/runtime/skill-advisor-cli.ts:705-7...
  - Evidence: `rg -n -C 2 'Run the advisor on the prompt with|required:|is required' .skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hook-scenarios/turn-start-advisor-uptake.md .ski...` exit 0: turn-start-advisor-uptake.md:45: ... Run the advisor on the prompt with `node .skilled/bin/skill-advisor.cjs advisor_recommend`. advisor-recommend.ts:37: required: ['prompt'], skill-advisor-cli.ts:707: throw new ToolSchemaValidationError(`${location}.${key} is required`);
  - Critic override: severity P0 to P1. The command defect is confirmed: `advisor-recommend.ts:37` requires `prompt`, and `skill-advisor-cli.ts:705-708` rejects its absence. This is an invalid documented triage step, classified as P1 documentation drift by `review-core.md:58-60`, not a P0 blocker.
- **L6-2** P1 judgment `.skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hub-routing/front-door-compiled-decision.md:55`: The table tells the reader to “run the sync with `--finalize`.” `compiled-route-sync.cjs` requires a rollback-root argument and exits with usage error when it is absent (`.skilled/bin/compiled-route-sync.cjs:1160-1163`). The publish step also retains that path and requires the post-publish gates before finalization (`.skilled/bin/compiled-route-sync.cjs:964-967`).
  - Evidence: `rg -n -C 2 'run status/parity/kill-switch/scorer gates|Usage: compiled-route-sync|if \(!rollbackRoot\)' .skilled/bin/compiled-route-sync.cjs` exit 0: ...sage: compiled-route-sync.cjs [--verify|--check|--finalize <path>|--revert <path>|--help] 1160: if (finalizeIdx >= 0) { 1161- const rollbackRoot = args[finalizeIdx + 1]; 1162: if (!rollbackRoot) { process.stderr.write('usage: compiled-route-sync.cjs --finalize <rollback-root>\n'); process.exit(2); }
  - Critic override: severity P0 to P1. The defect is confirmed: `compiled-route-sync.cjs:964-967` prints the retained rollback path and required gates, while `1161-1163` rejects `--finalize` without a rollback root. This is an incomplete documented procedure, P1 under `review-core.md:58-60`, not a P0 blocker.
- **L6-4** P1 judgment `.skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hub-routing/front-door-compiled-decision.md:61`: The triage says “the manifest is stale” when `match=false`. The resolver only compares the snapshot hash and generation with the manifest’s selected policy, then falls back to legacy on mismatch (`.skilled/bin/lib/compiled-routing/014-runtime-engine/lib/resolve.cjs:111-115`). That check does not establish whether the manifest or snapshot is stale.
  - Evidence: `rg -n -C 3 'route\.effectivePolicyHash !== selected\.effectivePolicyHash|If the legacy sentinel appears with' .skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hub-rout...` exit 0: ...rrect and the manifest is stale: rebuild the hub artifacts... resolve.cjs:111: const selected = manifest.selectedPolicy || {}; resolve.cjs:112: if (route.effectivePolicyHash !== selected.effectivePolicyHash resolve.cjs:113: || route.generation !== selected.generation) { resolve.cjs:114: return null;
- **L7-1** P1 literal `.skilled/skills/system-cli-orchestration/feature-catalog/compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md:26`: The claim that `SPECKIT_COMPILED_ROUTING=0` is the only way to withhold compiled routing is wrong. The resolver also forces legacy for `false` and `off`, fails closed for unrecognized values, and requires the activation manifest to authorize compiled serving (`.skilled/bin/lib/compiled-routing/014-runtime-engine/lib/resolve.cjs:53-71, 101-104).
  - Evidence: `rg -n "raw === undefined|raw === '1'|raw === '0'|mode === 'default'|mode === 'invalid'|manifest\.servingAuthority|return false; // force-legacy" .skilled/bin/lib/compiled-routing/014-runtime-engine/li...` exit 0: ...== 'off') return 'force-legacy'; 66: if (mode === 'default') return DEFAULT_ON_HUBS.has(hubId); 67: if (mode === 'invalid') { 71: return false; // force-legacy 92: return (manifest && manifest.servingAuthority) || 'legacy'; 104: if (!manifest || manifest.servingAuthority !== 'compiled') return null;
- **L7-2** P1 literal `.skilled/skills/system-cli-orchestration/feature-catalog/compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md:38`: The `causeCode` mapping omits two current top-level outcomes: `stale-manifest` when the compiled manifest no longer matches policy, and `identity-mismatch` when the engine returns a different policy hash or generation than the manifest selected (`.skilled/bin/compiled-route-status.cjs:24-28, 238-267).
  - Evidence: `rg -n "stale-manifest|identity-mismatch" .skilled/bin/compiled-route-status.cjs` exit 0: 24:// 'stale-manifest' manifest is compiled but no longer matches the current 26:// 'identity-mismatch' the engine routed a generation other than the one the 242: record.causeCode = 'stale-manifest'; 262: record.causeCode = 'identity-mismatch';
- **L3-2** P2 literal `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/compiled-routing-architecture.md:71`: The front door outputs the legacy sentinel with a `hubId` field as well as `servingAuthority`. The documented JSON example omits `hubId`, so a reader expecting that exact payload would get a different object.
  - Evidence: `rg -n -F 'servingAuthority' .skilled/bin/compiled-route.cjs` exit 0: 83: process.stdout.write(`${JSON.stringify(route || { servingAuthority: 'legacy', hubId: hub })}\n`);
- **L6-5** P2 literal `.skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/manual-testing-playbook.md:336`: The current-execution summary gives policy hash `177d0511...` at generation 5. The current compiled route returns hash `c681fe21bdeffca3827f15c108253d163ee723a681e2f79cff6f307f43848012` at generation 5. The route engine reads the hash and generation from the active snapshot (`.skilled/bin/lib/compiled-routing/014-runtime-engine/lib/compiled-route.cjs:119-120`), and the selected activation manifest...
  - Evidence: `node .skilled/bin/compiled-route.cjs --hub system-cli-orchestration --prompt "delegate to vibe"` exit 0: ...e","selectionKind":"single","targets":[{"backendKind":"cli-dispatch","packetId":"cli-mistral-vibe","packetKind":"workflow","skillId":"system-cli-orchestration","workflowMode":"cli-mistral-vibe"}],"effectivePolicyHash":"c681fe21bdeffca3827f15c108253d163ee723a681e2f79cff6f307f43848012","generation":5}
- **L7-3** P2 literal `.skilled/skills/system-cli-orchestration/manual-testing-playbook/compiled-routing/ordered-bundle-cli-transport-compiled-routing.md:63`: The backticked failure label `resolver-missing` is not emitted by the current front door. It throws `no coherent compiled-routing layout` internally, catches the error, then prints the legacy sentinel (`.skilled/bin/compiled-route.cjs:72-83`).
  - Evidence: `rg -n "no coherent compiled-routing layout|servingAuthority: 'legacy'" .skilled/bin/compiled-route.cjs` exit 0: 72: if (!RESOLVER) throw new Error('no coherent compiled-routing layout'); 83: process.stdout.write(`${JSON.stringify(route || { servingAuthority: 'legacy', hubId: hub })}\n`);

### D2 Topic checks pass

- **BAT-01** P1 judgment: D2-old-names-absent failed (exit 1).
  - Evidence: `! rg -l --hidden -g '!.git/**' -g '!node_modules/**' -e cli-external-orchestration -e cli-classifier -e cli-jev .` exit 1: ...04.out ./specs/system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/runner.sh ./specs/system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/rules.txt

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

### duplicate

- **L6-3** P0 judgment `.skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hub-routing/front-door-compiled-decision.md:61`: The failure triage repeats the incomplete instruction to “run `compiled-route-sync.cjs` and then `--finalize`.” Finalization requires the rollback-root path printed by the publish step, and the post-publish gates must pass before finalizing (`.skilled/bin/compiled-route-sync.cjs:964-967, 1160-1163`). [D1, L6]
  - Evidence: `rg -n -C 2 'run status/parity/kill-switch/scorer gates|Usage: compiled-route-sync|if \(!rollbackRoot\)' .skilled/bin/compiled-route-sync.cjs` exit 0: ...sage: compiled-route-sync.cjs [--verify|--check|--finalize <path>|--revert <path>|--help] 1160: if (finalizeIdx >= 0) { 1161- const rollbackRoot = args[finalizeIdx + 1]; 1162: if (!rollbackRoot) { process.stderr.write('usage: compiled-route-sync.cjs --finalize <rollback-root>\n'); process.exit(2); }
  - Critic override: duplicate, lane severity P0. This repeats L6-2’s missing rollback-root and post-publish-gate instruction in the same document. `compiled-route-sync.cjs:964-967,1161-1163` confirm the shared cause; retain L6-2 as the canonical finding.

## Probes awaiting the critic

None.

## Files no lane reviewed

None.

