# Iteration 8: Barter Overlay Re-pin Path Consumption

## Focus

Trace the active doctor overlay and update readers against the Barter manifest's source, destination, generated-output and check rows, then verify which rename paths a later re-pin consumes.

## Actions Taken

- Read the research config, state log, strategy and registry before selecting focus. The config enables progressive synthesis, and the strategy's Next Focus matches this investigation. [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-config.json:26] [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md:210]
- Followed the doctor skill's overlay route, then inspected the active tree setting, Barter manifest, overlay engine, re-pin workflow and `/doctor:update apply` post-apply check.
- Parsed the active manifest and counted 23 literal `system-skill-advisor` occurrences across 23 lines. Four overlay entries contain old-root source and destination values. All four current sources and destinations exist. The manifest also has five old-root generated paths, three advisor-related regeneration rows and two advisor verification rows. [SOURCE: barter/ai-speckit/skilled/.skilled-overlays.json:1] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:777] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:991] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:999] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1436] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:59] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1700] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1728] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1907] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1972]
- Did not run a staged or live re-pin. No target `--to` commit was supplied, and a stage creates a temporary copy and runs the overlay apply path.

## Findings

1. **The Barter manifest is active and has four old-root overlay destinations.** The tree root is `barter/ai-speckit/skilled`; its `.skilled-overlays.json` points to sibling `../overlays`, which resolves the active manifest at `barter/ai-speckit/overlays/overlay-manifest.json`. The four rows carry the gate-two golden prompts, the command-routing baseline, the approved-divergences fixture and the command-prompts dataset. Each source and destination still uses `.skilled/skills/system-skill-advisor/...`, so the manifest must be rebased onto the renamed root as part of the cutover. The engine resolves `source` under the overlay root and `destination` under the tree root. [SOURCE: barter/ai-speckit/skilled/.skilled-overlays.json:1] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:777] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:991] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:999] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1436] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:803] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:813] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2723] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2724]

2. **A re-pin will carry both sides of a rename when they changed between the pinned commit and `--to`.** Barter's `repin` roots include `.skilled` and the eight runtime directories `.claude`, `.codex`, `.cursor`, `.devin`, `.dsh`, `.opencode`, `.pi` and `.vibe`. It excludes only `.opencode/scripts` and `.skilled/skills/sk-git/graph-metadata.json`. The engine copies added or modified paths under `.skilled`, every file in each configured runtime folder, and deletes paths removed under those roots, then applies the exclusions. There is no exclusion for the advisor root. Therefore, if the chosen upstream commit contains the rename, the old root's deleted paths and the new root's added paths are included. **UNKNOWN:** the exact path list and copy/delete counts cannot be derived without the intended `--to` commit. Root files such as `AGENTS.md` are reported for drift but are not copied by re-pin. [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:10] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:21] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:25] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:116] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:117] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6491] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6493] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6496] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6541] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6544] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6545] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6547] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6550]

3. **Old generated paths affect different checks than the re-pin copy filter.** The manifest's `generated` list contains five old-root paths: the advisor skill graph and four command-bridge outputs. The engine reads that list as a generated-path classification for strict-write checks; it does not use it to select the re-pin copy set. Separately, `regenerate.outputs` marks paths the re-pin may overwrite and rebuild. Three relevant rows still name the old identity: `router-intent-signals` lists old advisor `graph-metadata.json`; `advisor-command-bridges` invokes an old-root script and lists four old-root outputs; `advisor-skill-graph` invokes the old-root Python compiler and writes the old-root graph JSON. Two verification rows still check advisor command bridges and graph freshness. If the renamed upstream removes an old file destination, the file overlay reports `upstream removed ...; rebase the overlay`; after a live copy, the apply blocks on that overlay. The live run has already written its backup at that point. [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:59] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:70] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1556] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1697] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1700] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1703] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1725] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1728] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1732] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1904] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1969] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2753] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2756] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:5883] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6591] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6594] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7819] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7826]

4. **A staged pass does not prove the generators or checks will work after rename.** The stage removes `regenerate` and `verifyGenerated` from its manifest copy and reports those rows as skipped. The live re-pin applies the overlays, runs all regeneration steps and then verifies generated output. `/doctor:update apply` is a separate route: after its release update it runs `overlay-engine.cjs status` when the tree has a manifest, reports drift and names `/doctor:overlay apply` as the repair. It does not rebase stale manifest paths itself. A live re-pin writes a backup before the copy; if it fails after that backup, the workflow offers `repin --rollback <run-id>` as a separate approved action. [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7263] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7275] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7296] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7306] [SOURCE: .skilled/commands/doctor/assets/doctor-update-apply.yaml:189] [SOURCE: .skilled/commands/doctor/assets/doctor-update-apply.yaml:192] [SOURCE: .skilled/commands/doctor/assets/doctor-update-apply.yaml:193] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7408] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:7417] [SOURCE: .skilled/commands/doctor/assets/doctor-overlay-repin.yaml:106] [SOURCE: .skilled/commands/doctor/assets/doctor-overlay-repin.yaml:109]

## Questions Answered

None fully. The third key question is partially addressed for the Barter overlay and update paths only.

## Questions Remaining

Five strategy questions remain open. The third question still needs coverage for the other runtime mirrors, user-level copies and install paths. A concrete upstream target is also needed to enumerate the exact rename copy and delete paths. [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md:63] [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md:67]

## Ruled Out

None attempted. The previously blocked global replacement was not retried. No live or staged re-pin was attempted.

## Dead Ends

None.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependency: the dispatch gives no target `--to` commit, so exact copy and delete paths remain unknown. Static path-selection behavior is confirmed.
- Partial success: none; the in-scope reader and manifest behavior was inspected without invoking mutation paths.

## Sources Consulted

- `barter/ai-speckit/skilled/.skilled-overlays.json`
- `barter/ai-speckit/overlays/overlay-manifest.json`
- `.skilled/commands/doctor/scripts/overlay-engine.cjs`
- `.skilled/commands/doctor/assets/doctor-overlay-repin.yaml`
- `.skilled/commands/doctor/assets/doctor-update-apply.yaml`
- `.skilled/skills/system-skilled-doctor/README.md`
- `.skilled/skills/system-skilled-doctor/references/overlays.md`
- `.skilled/skills/system-skilled-doctor/ROUTER.md`

## Assessment

- New information ratio: 0.875 (three fully new findings and one partial refinement).
- Questions addressed: the Barter overlay and update portion of key question three.
- Questions answered: none; key question three remains broader than this pass.

## Reflection

- What worked and why: reading the linked tree's setting first established which manifest was active; parsing the manifest by row type separated overlay destinations from generated-path classification and regeneration commands.
- What did not work and why: no concrete target commit was available, so the re-pin's exact copy and delete list could not be enumerated.
- What I would do differently: once a target commit is known, derive the exact changed paths from the pinned commit and the manifest's roots and exclusions before any operator-approved re-pin.

## Recommended Next Focus

Continue the full rename inventory across remaining root-level consumers. If a post-rename upstream commit becomes available, derive its exact re-pin path set from `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff without running the re-pin.

## SCOPE VIOLATIONS

- `scope_violation`: The strict packet validator returned `RESULT: FAILED` with three errors: placeholder text in `implementation-summary.md`, a generated source-fingerprint mismatch, and generated metadata drift in `description` and `causal_summary`. It recommended `repair-derived.cjs --apply`, which would write generated metadata, packet frontmatter pointers and the Spec Folder row outside this iteration's allowed write paths. That repair was not run. Packet validation remains blocked.

## Status

complete
