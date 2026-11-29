# Iteration 6: Root-level cutover order, mirrors and rollback

## Focus

Finish the cutover checklist from root-level runtime, mirror and installer evidence. Classify high-impact path readers, connect source edits to generated outputs, preserve the short skill-advisor token and document a rollback that restores the renamed tree and derived state.

## Actions Taken

- Read the research config, state projection, strategy and registry before choosing focus. The projection held five iteration records, the next number was 6 and progressive synthesis is enabled.
- Reused earlier exact-name inventories, then checked the launcher, CLI shim, IPC bridge, socket server, ignore rules, CI workflows and cache action, cleanup scripts, doctor install instructions, package freshness registry, graph rebuild workflow, trigger-index generator, overlay reader and runtime symlinks.
- Counted literal occurrences in the root-level cutover subset with a separate text-count pass. This distinguishes occurrence counts from ripgrep matching-line counts.
- One broad ripgrep command used a guessed path for finalize-dist.mjs and exited 2. I located the actual file with rg --files, then confirmed its old package key at line 21. No repository target was changed or built.

## Findings

1. **Path consumers, filters and cleanup rules must move with the folder and launcher.** The launcher derives the old skill root, lock and PID names, service name and socket path from the old identity. The retained skill-advisor.cjs CLI also selects the old runtime root, default socket and freshness key. The IPC bridge and socket server use the old service/database/socket identity. A stale runtime path or plugin import fails when invoked. Stale CI path filters, gitignore globs and daemon process selectors can silently miss later work or leave generated state visible. [SOURCE: .skilled/bin/system-skill-advisor-launcher.cjs:87] [SOURCE: .skilled/bin/system-skill-advisor-launcher.cjs:90] [SOURCE: .skilled/bin/system-skill-advisor-launcher.cjs:936] [SOURCE: .skilled/bin/skill-advisor.cjs:22] [SOURCE: .skilled/bin/skill-advisor.cjs:73] [SOURCE: .skilled/bin/lib/launcher-ipc-bridge.cjs:92] [SOURCE: .skilled/skills/system-spec-kit/shared/ipc/socket-server.ts:28] [SOURCE: .github/workflows/skill-advisor-stress.yml:14] [SOURCE: .github/actions/setup/action.yml:34] [SOURCE: .gitignore:67] [SOURCE: .skilled/scripts/orphan-mcp-sweeper.sh:214] [SOURCE: .skilled/scripts/session-cleanup.sh:109]

2. **The runtime package and its freshness record are one build contract.** The package manifest names @spec-kit/system-skill-advisor, and its prebuild/postbuild scripts record two entries under system-skill-advisor/runtime. The central freshness registry repeats the package id, name, root and rebuild command. The setup action also keys its dependency cache on the package manifest and restores node_modules and dist under the old root. Update those source values together, then run npm run build from the renamed runtime directory to regenerate dist and its freshness records. [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:2] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:11] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:13] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs:121] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs:128] [SOURCE: .github/actions/setup/action.yml:49]

3. **Generated metadata, graph, JSON export and trigger index need separate rebuilds.** After changing leaf-manifest.config.json and ROUTER.md, regenerate leaf-manifest.json and leaf-aliases.json with ci-skill-root-metadata.cjs --fix. Back up skill-graph.sqlite, then run advisor_rebuild, skill_graph_scan and skill_graph_validate through the retained CLI. The doctor workflow restores the SQLite backup if rebuild or validation fails. The separate scripts/skill-graph.json comes from skill_graph_compiler.py --export-json. Run generate-trigger-index.mjs once after source paths change; it publishes trigger-index.json plus corpus-manifest.json, generation-diagnostics.json and phrase-variants.json. Acceptance fixtures and frozen baseline files are not generated sidecars and should remain intact. [SOURCE: .skilled/skills/system-skill-advisor/ROUTER.md:104] [SOURCE: .skilled/skills/system-skill-advisor/ROUTER.md:351] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:23] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:91] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:97] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:104] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:112] [SOURCE: .skilled/commands/doctor/scripts/skill-graph-freshness.cjs:193] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:20] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:81] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs:468]

4. **Direct aliases need retargeting, while generic link and overlay engines do not.** Readlink inspection showed .dsh/skills/system-skill-advisor and .vibe/skills/system-skill-advisor pointing at the old root, plus old-root targets for the changelog and hook README aliases. Claude, OpenCode and Pi link the whole .skilled/skills directory, so they follow the renamed child. The doctor symlink manifest is generic, and the overlay engine joins each linked project's manifest source under the overlay root and destination under the project root. The local Vibe fixture has no advisor-specific entry; actual linked-project manifests were not available here. The doctor install presentation prints two old npm paths that would fail after the move. [INFERENCE: direct readlink output; generic runtime-link entries are at .skilled/commands/doctor/assets/symlink-manifest.json:5-12] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:805] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:813] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2723] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2724] [SOURCE: .skilled/commands/doctor/assets/doctor-install-presentation.txt:44] [SOURCE: .skilled/commands/doctor/assets/doctor-install-presentation.txt:45] [SOURCE: .vibe/plugins/repo-guards/fixtures/overlay-guard/tree/skilled-overlays/overlay-manifest.json:12]

5. **The boundary between full identity and retained short token needs field-level edits.** Keep skill-advisor.cjs, /doctor:skill-advisor, skill-advisor-hook.md and the Bash permission rule. Rename the full folder, package, plugin, launcher and their root paths. The launcher service name, socket directory, environment names and externally visible plugin tool/status identifiers are not resolved by the supplied keep-list. Treat their compatibility as an explicit API decision; do not change them by substring replacement. Existing cite-drift redirects include legacy .opencode paths and specs relocations, but the exact-name scan found no direct .skilled/skills/system-skill-advisor to .skilled/skills/system-skilled-advisor mapping. Keep specs/, changelogs and captured benchmarks unchanged. [SOURCE: .skilled/bin/skill-advisor.cjs:22] [SOURCE: .skilled/commands/doctor/_routes.yaml:132] [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:432] [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:433] [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:4806] [INFERENCE: prior exact-name scans found no live .skilled root redirect; rerunning the scan after a cutover would confirm coverage.]

## Root-level File-by-File Inventory

Counts are literal old-name occurrences in the named file, not distinct dependencies. The broad candidate inventory and the remaining in-tree/test counts are in iterations 1 and 5.

- Must-change, loud path or build readers: .skilled/bin/system-skill-advisor-launcher.cjs (18; rename the launcher file and its imports), .skilled/bin/skill-advisor.cjs (5; preserve the CLI filename but update its runtime root and freshness id), .skilled/bin/lib/launcher-ipc-bridge.cjs (4), .skilled/skills/system-spec-kit/shared/ipc/socket-server.ts (3), .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs (4), .skilled/skills/system-spec-kit/runtime/scripts/finalize-dist.mjs (1), and .skilled/commands/doctor/assets/doctor-install-presentation.txt (2).
- Must-change, silent filters or process selectors: .gitignore (45), .skilled/scripts/orphan-mcp-sweeper.sh (5), .skilled/scripts/session-cleanup.sh (2), and path filters in .github/workflows/skill-advisor-stress.yml (18), routing-registry-drift.yml (11), spec-kit-check.yml (10), skill-doc-frontmatter.yml (5), advisory-checks.yml (2) and prompt-card-sync.yml (2). Workflow commands and setup references can also fail loudly when invoked. .github/actions/setup/action.yml has 5 references spanning cache paths and keys.
- Must-change, guard and identity inputs: .skilled/scripts/git-hooks/pre-commit (1; blocks a staged prompt-card change if its guard path is missing), .skilled/skills/system-deep-loop/mode-registry.json (2 path references), .skilled/skills/cli-external-orchestration/mode-registry.json (1 descriptive reference), and .skilled/skills/sk-code/graph-metadata.json (1 incoming identity edge). The direct consumer and failure mode for the deep-loop driftGuard field remain unverified.
- Doc/prose should-change: AGENTS.md (1 hook-document path), .skilled/bin/README.md, .opencode/plugins/README.md and doctor guides that print the old location. The global ~/.claude/CLAUDE.md is a symlink to AGENTS.md, so it is not a second copy.
- Retarget live aliases: .dsh/skills/system-skill-advisor, .vibe/skills/system-skill-advisor, .skilled/changelog/system-skill-advisor and .skilled/hooks/skill-advisor/README.md. Keep the short alias names. Whole-directory .claude/skills, .opencode/skills and .pi/skills links need no per-skill retarget.
- Generated and active test surfaces: regenerate leaf-manifest.json and leaf-aliases.json; rebuild runtime/dist; refresh the advisor graph, compiled skill-graph.json and trigger-index output set. Update active path and expected-id assertions, including rename-invariants.vitest.ts and gate2-golden-prompts.jsonl. Preserve the routing-accuracy baseline, changelogs and historical specs.

## Questions Answered

- No strategy question is closed end-to-end. This iteration adds root-level file counts, failure classes and the ordered rebuild/rollback checklist. The linked-project manifest set, complete redirect coverage and several compatibility identifiers remain unverified.

## Questions Remaining

- Which files across the full repository read the old identity, and which fail loudly or silently when missed?
- Which identity snapshots, mode registries, retrieval fixtures and consumer inventories need rebuilding, and what exact owner refreshes each one?
- Which actual linked-project overlay manifests contain advisor-specific source or destination paths?
- Which remaining in-tree full-name references are machine-read, prose or historical, and which full-name-derived service and tool identifiers must remain compatible?
- Which frozen-history citations are covered by redirects, and which require a new live-root redirect entry?

## Safe Cutover Order and Rollback

1. Preserve the current skill root, direct symlink targets and SQLite graph before moving the folder. The doctor rebuild flow backs up SQLite for graph failures, but it does not provide a whole-folder rename rollback.
2. Apply the folder move and update canonical identity/path sources and every live consumer in one cutover change: metadata, package and lockfile, launcher and plugin, IPC paths, hook adapters, doctor commands, CI filters and caches, .gitignore, cleanup selectors, mode registries, AGENTS.md, install instructions and direct aliases. Update active tests and expected IDs while preserving the short tokens and historical baselines.
3. Regenerate leaf metadata, build runtime dist, rebuild and validate the SQLite advisor graph, export skill-graph.json, then regenerate the trigger index and its three generated sidecars.
4. Run path, freshness and relevant test/CI checks. Use a post-cutover old-name scan with an explicit frozen-history and compatibility allowlist.
5. If validation fails, restore the old folder and direct symlink targets, restore the SQLite backup, and restore or rebuild the old runtime dist, compiled graph and trigger-index outputs from the old sources. The full-tree rollback is an operational inference from the reversible source move and generated-artifact ownership; no single rename rollback script was found. [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:88] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:112] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:12] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:20]

## Ruled Out

No new direction was attempted and rejected. The strategy's existing BLOCKED global-replacement direction remains blocked because it would rewrite frozen history and short-token compatibility surfaces.

## Dead Ends

None newly established.

## Edge Cases

- Ambiguous identity: service, socket, environment and external plugin identifiers may be compatibility APIs. The supplied instruction settles only the explicit short-token keep-list.
- Missing dependency: actual linked-project overlay manifests were outside this checkout. The local fixture is generic, so those project-specific entries still need inspection.
- Partial success: root-level consumers and rebuild ownership were connected, but full history redirect coverage and the external linked-project manifest set were not established.
- Search recovery: a guessed finalize-dist path was invalid; rg --files located the actual scripts/finalize-dist.mjs, whose package-key match was then verified.
- No repository target, build output, test or runtime process was changed or run.

## Sources Consulted

- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-config.json
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-state.jsonl
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/iterations/iteration-001.md
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/iterations/iteration-002.md
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/iterations/iteration-003.md
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/iterations/iteration-004.md
- specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/iterations/iteration-005.md
- .skilled/bin/system-skill-advisor-launcher.cjs
- .skilled/bin/skill-advisor.cjs
- .skilled/bin/lib/launcher-ipc-bridge.cjs
- .skilled/skills/system-spec-kit/shared/ipc/socket-server.ts
- .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs
- .skilled/skills/system-spec-kit/runtime/scripts/finalize-dist.mjs
- .skilled/skills/system-skill-advisor/runtime/package.json
- .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml
- .skilled/commands/doctor/scripts/skill-graph-freshness.cjs
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs
- .skilled/skills/system-skill-advisor/ROUTER.md
- .skilled/commands/doctor/scripts/overlay-engine.cjs
- .skilled/commands/doctor/assets/symlink-manifest.json
- .skilled/commands/doctor/assets/doctor-install-presentation.txt
- .skilled/commands/doctor/_routes.yaml
- .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json
- .github/actions/setup/action.yml
- .github/workflows/skill-advisor-stress.yml
- .skilled/scripts/orphan-mcp-sweeper.sh
- .skilled/scripts/session-cleanup.sh
- .skilled/scripts/git-hooks/pre-commit
- Direct readlink inspection of .dsh, .vibe, .skilled/changelog, .skilled/hooks, .claude/skills, .opencode/skills and .pi/skills
- Python literal-name count pass over the root cutover file subset

## Assessment

- New information ratio: 0.70.
- Questions worked: all five strategy questions were considered while assembling the cutover sequence.
- Questions answered in full: none. The root-level subset and rebuild order are explicit, but linked-project manifests, full redirect coverage and compatibility IDs remain open.
- Questions remaining: 5.

## Reflection

- What worked and why: reading the package script beside the central freshness registry exposed both halves of the dist build contract. Reading the graph workflow and trigger generator separately kept their rollback and regeneration duties distinct.
- What did not work and why: rg -c reports matching lines, not repeated token occurrences. A direct text-count pass confirmed 45 .gitignore occurrences. One initial search path was also wrong and was corrected using rg --files.
- What I would do differently: inspect actual linked-project overlay manifests and complete the redirect inventory before approving a production cutover.

## Recommended Next Focus

Close the remaining evidence gap by enumerating the complete cite-drift redirect and relocation rows against frozen source categories, then inspect actual linked-project overlay manifests and the deep-loop driftGuard consumer. After cutover, verify the live old-name residue scan against an explicit frozen-history and retained-token allowlist.

## Verification

- Iteration narrative exists with the required headings. Each numbered finding carries a source or inference marker.
- Append gateway returned exit 0 with receipt sequence 16 and refreshed the state projection. The projection now contains six iteration records and exactly one record for iteration 6.
- The delta is valid JSONL. Its first row matches the gateway input record, and all five finding rows have labels and sources. The gateway input's runId, sessionId and lineageId matched the config lineage sessionId.
- The temporary gateway input was removed after the receipt. Persistent research writes are limited to iteration-006.md, iter-006.jsonl and the progressive research.md.
- Targeted validate.sh --strict returned exit 2 and RESULT: FAILED. It reports six implementation-summary.md placeholders, a graph-metadata.json source-fingerprint mismatch and generated metadata drift in description and causal_summary. SOURCE_TAGS reports 178 citations resolve. No repair was attempted because the suggested repair writes packet files outside this agent's allowed paths.
- No build or test suite was run. This was a read-only audit of the rename target.

## SCOPE VIOLATIONS

- scope_violation: validate.sh --strict suggested repair-derived.cjs --apply, which would modify implementation-summary.md, description.json, graph-metadata.json and packet pointers outside the allowed research outputs. The repair was not run.
