# Iteration 7: Redirect coverage, linked overlay, and drift guard

## Focus

Enumerate every existing `system-skill-advisor` cite-drift redirect and relocation-ledger row, classify them by historical source family, then inspect the active linked-project overlay and the deep-loop routing drift guard. This narrows the redirect and linked-install evidence requested by the strategy's Next Focus. The global-replacement direction remains BLOCKED and was not retried.

## Actions Taken

- Read the run config, state log, and strategy before source research. The projection had six iteration records, and the current focus is iteration 7.
- Scanned all redirect objects and relocation moves containing the old identity. A first filter assumed every redirect row was an object and exited with jq status 5 on string entries; the corrected filter excluded non-object rows and produced the complete result.
- Enumerated overlay manifests under the linked `barter/ai-speckit` project, excluding repin backups and scratch snapshots, then checked the one active manifest containing the old identity.
- Read the mode registry's drift-guard reference and both advisor-side tests that pin the registry and command-bridge paths.
- No researched target was edited. This iteration writes only its packet narrative and delta, plus the append gateway's authorized state update.

## Findings

1. **The redirect catalog has 43 matching historical rows, but none maps the current skill root to the renamed root.** The complete set is 30 `.opencode/specs/` rows, 9 `specs/` rows, and 4 `.opencode/skills/` rows. The 39 spec rows describe prior packet moves, renumbering, archival, and extraction; the 4 skill rows describe earlier `.opencode` package and `mcp-server` path moves. They preserve those old locations, but they do not redirect `.skilled/skills/system-skill-advisor/` to `.skilled/skills/system-skilled-advisor/`. No matching row is for a changelog or benchmark path. Therefore frozen text can remain unchanged, but old citations to the renamed live skill root need a direct root redirect if they must continue resolving. [INFERENCE: full JSON scan of the redirect catalog; representative skill-path rows at [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:432] and [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:468], historical packet rows at [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:1302], [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:2118], and [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:4806].]

   Complete matching rows, grouped by source prefix (record counts and agreement are copied from the catalog):

   **`.opencode/skills/` (4 rows)**
   - `.opencode/skills/system-skill-advisor/mcp-server/` -> `.opencode/skills/system-skill-advisor/runtime/` (400; 1.0)
   - `.opencode/skills/system-skill-advisor/mcp_server/` -> `.opencode/skills/system-skill-advisor/mcp-server/` (338; 0.997)
   - `.opencode/skills/system-spec-kit/mcp_server/skill_advisor/lib/` -> `.opencode/skills/system-skill-advisor/mcp_server/lib/` (77; 1.0)
   - `.opencode/skills/system-spec-kit/mcp_server/skill_advisor/tests/` -> `.opencode/skills/system-skill-advisor/mcp_server/tests/` (68; 1.0)

   **`.opencode/specs/` (30 rows)**
   - `.opencode/specs/skilled-agent-orchestration/051-skill-advisor-reindex-and-stress-test/` -> `.opencode/specs/system-skill-advisor/002-skill-advisor-reindex-and-stress-test/` (92; 1.0)
   - `.opencode/specs/system-skill-advisor/001-skill-advisor-tuning/` -> `.opencode/specs/system-skill-advisor/012-skill-advisor-tuning/` (120; 1.0)
   - `.opencode/specs/system-skill-advisor/001-skill-graph/` -> `.opencode/specs/system-skill-advisor/004-skill-graph/` (584; 1.0)
   - `.opencode/specs/system-skill-advisor/002-skill-advisor-reindex-and-stress-test/` -> `.opencode/specs/system-skill-advisor/z_archive/002-skill-advisor-reindex-and-stress-test/` (93; 1.0)
   - `.opencode/specs/system-skill-advisor/002-skill-advisor-runtime/` -> `.opencode/specs/system-skill-advisor/001-skill-advisor-tuning/002-skill-advisor-runtime/` (61; 1.0)
   - `.opencode/specs/system-skill-advisor/002-skill-advisor-scoring-engine/` -> `.opencode/specs/system-skill-advisor/005-skill-advisor-scoring-engine/` (131; 1.0)
   - `.opencode/specs/system-skill-advisor/003-skill-advisor-routing-engine/` -> `.opencode/specs/system-skill-advisor/006-skill-advisor-routing-engine/` (608; 1.0)
   - `.opencode/specs/system-skill-advisor/004-skill-advisor-production-hardening/` -> `.opencode/specs/system-skill-advisor/007-skill-advisor-production-hardening/` (117; 1.0)
   - `.opencode/specs/system-skill-advisor/004-skill-graph/` -> `.opencode/specs/system-skill-advisor/z_archive/004-skill-graph/` (593; 1.0)
   - `.opencode/specs/system-skill-advisor/005-skill-advisor-documentation/` -> `.opencode/specs/system-skill-advisor/008-skill-advisor-documentation/` (205; 1.0)
   - `.opencode/specs/system-skill-advisor/005-skill-advisor-scoring-engine/` -> `.opencode/specs/system-skill-advisor/z_archive/005-skill-advisor-scoring-engine/` (131; 1.0)
   - `.opencode/specs/system-skill-advisor/006-playbook-run-and-remediation/` -> `.opencode/specs/system-skill-advisor/009-playbook-run-and-remediation/` (108; 1.0)
   - `.opencode/specs/system-skill-advisor/006-skill-advisor-routing-engine/` -> `.opencode/specs/system-skill-advisor/z_archive/006-skill-advisor-routing-engine/` (608; 1.0)
   - `.opencode/specs/system-skill-advisor/007-skill-advisor-embedder-stack/` -> `.opencode/specs/system-skill-advisor/010-skill-advisor-embedder-stack/` (105; 1.0)
   - `.opencode/specs/system-skill-advisor/007-skill-advisor-production-hardening/` -> `.opencode/specs/system-skill-advisor/z_archive/007-skill-advisor-production-hardening/` (118; 1.0)
   - `.opencode/specs/system-skill-advisor/008-skill-advisor-cli/` -> `.opencode/specs/system-skill-advisor/011-skill-advisor-cli/` (66; 1.0)
   - `.opencode/specs/system-skill-advisor/008-skill-advisor-documentation/` -> `.opencode/specs/system-skill-advisor/z_archive/008-skill-advisor-documentation/` (218; 1.0)
   - `.opencode/specs/system-skill-advisor/009-advisor-and-codegraph-migrated-items/` -> `.opencode/specs/system-skill-advisor/013-advisor-and-codegraph-migrated-items/` (71; 1.0)
   - `.opencode/specs/system-skill-advisor/009-playbook-run-and-remediation/` -> `.opencode/specs/system-skill-advisor/z_archive/009-playbook-run-and-remediation/` (110; 1.0)
   - `.opencode/specs/system-skill-advisor/010-skill-advisor-embedder-stack/` -> `.opencode/specs/system-skill-advisor/z_archive/010-skill-advisor-embedder-stack/` (105; 1.0)
   - `.opencode/specs/system-skill-advisor/011-skill-advisor-cli/` -> `.opencode/specs/system-skill-advisor/z_archive/011-skill-advisor-cli/` (69; 1.0)
   - `.opencode/specs/system-skill-advisor/011-skill-advisor-phase-parent/` -> `.opencode/specs/system-skill-advisor/015-skill-advisor-phase-parent/` (162; 1.0)
   - `.opencode/specs/system-skill-advisor/012-skill-advisor-tuning/` -> `.opencode/specs/system-skill-advisor/016-skill-advisor-tuning/` (222; 1.0)
   - `.opencode/specs/system-skill-advisor/013-advisor-and-codegraph-migrated-items/` -> `.opencode/specs/system-skill-advisor/z_archive/013-advisor-and-codegraph-migrated-items/` (71; 1.0)
   - `.opencode/specs/system-skill-advisor/015-skill-advisor-phase-parent/` -> `.opencode/specs/system-skill-advisor/z_archive/015-skill-advisor-phase-parent/` (162; 1.0)
   - `.opencode/specs/system-skill-advisor/016-skill-advisor-tuning/` -> `.opencode/specs/system-skill-advisor/z_archive/016-skill-advisor-tuning/` (222; 1.0)
   - `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/006-skill-advisor/001-skill-graph/006-system-skill-advisor-extraction/` -> `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/006-skill-advisor/001-skill-graph/006-system-skill-advisor-package-extraction/` (60; 1.0)
   - `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/008-skill-advisor/001-skill-graph/022-system-skill-advisor-extraction/` -> `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/008-skill-advisor/001-skill-graph/006-system-skill-advisor-extraction/` (259; 1.0)
   - `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/008-skill-advisor/013-skill-advisor-semantic-lane/009-system-skill-advisor-extraction/` -> `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/008-skill-advisor/022-system-skill-advisor-extraction/` (170; 1.0)
   - `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/008-skill-advisor/022-system-skill-advisor-extraction/` -> `.opencode/specs/system-spec-kit/026-graph-and-context-optimization/008-skill-advisor/001-skill-graph/022-system-skill-advisor-extraction/` (259; 1.0)

   **`specs/` (9 rows)**
   - `specs/system-skill-advisor/023-routing-perfection-research/` -> `specs/system-skill-advisor/routing-and-scoring/002-routing-perfection-research/` (61; 0.9838)
   - `specs/system-skill-advisor/024-mcp-decommission-cli-front-door/` -> `specs/system-skill-advisor/host-integrations/001-mcp-decommission-cli-front-door/` (279; 1.0)
   - `specs/system-skill-advisor/024-routing-perfection-research/` -> `specs/system-skill-advisor/023-routing-perfection-research/` (61; 0.9838)
   - `specs/system-skill-advisor/025-mcp-decommission-cli-front-door/` -> `specs/system-skill-advisor/024-mcp-decommission-cli-front-door/` (279; 1.0)
   - `specs/system-skill-advisor/027-pi-skill-orchestrator-based-research-refinement/` -> `specs/system-skill-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/` (950; 1.0)
   - `specs/system-skill-advisor/030-doctor-command-surfacing/` -> `specs/system-skill-advisor/routing-and-scoring/003-doctor-command-surfacing/` (365; 1.0)
   - `specs/system-skill-advisor/030-pi-skill-orchestrator-based-research-refinement/` -> `specs/system-skill-advisor/027-pi-skill-orchestrator-based-research-refinement/` (950; 1.0)
   - `specs/system-skill-advisor/034-doctor-command-guidance/` -> `specs/system-skill-advisor/030-doctor-command-surfacing/001-doctor-command-guidance/` (202; 0.995)
   - `specs/system-skill-advisor/035-doctor-command-routing/` -> `specs/system-skill-advisor/030-doctor-command-surfacing/002-doctor-command-routing/` (159; 0.9937)

2. **The relocation ledger has one matching historical move, and it is also a packet move rather than a skill-root rename.** It maps `system-skill-advisor/host-integrations/002-pi-advisor-bridge` to `hooks-plugins-extensions/skill-advisor/002-pi-advisor-bridge`. This record belongs to frozen packet history and does not supply a redirect for the live skill path. [SOURCE: .skilled/skills/sk-doc/shared/scripts/relocation-ledger.json:160]

3. **The linked Barter project has one active overlay manifest with 23 old-root reference lines.** `barter/ai-speckit/overlays/overlay-manifest.json` pins the upstream checkout and has `strictWrites: true`; its generated-path list includes the advisor graph and command-bridge outputs, and four adopted entries point from `framework/skills/system-skill-advisor/...` into `.skilled/skills/system-skill-advisor/...`. Its build and check commands also hardcode the old root. The manifest must be updated with the linked project's rename before repin or overlay apply, or the strict overlay may target stale paths. The other non-backup manifest found is a guard fixture and did not contain this identity. [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:58] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:777] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:990] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1433] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1697] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1725] [SOURCE: barter/ai-speckit/overlays/overlay-manifest.json:1904] [INFERENCE: full manifest inventory under `barter/ai-speckit` found two non-backup manifests, and only this one contained the old identity.]

4. **The deep-loop registry advertises a drift guard that is rooted in the renamed advisor package, and two live tests hardcode that old root.** The registry documents `routing-registry-drift-guard.vitest.ts` as its guard. That test resolves `skill_advisor.py` through `.skilled/skills/system-skill-advisor/` and invokes it to compare TypeScript and Python projections with the deep-loop registry. The command-bridge drift guard also builds its generated paths beneath the old root. Both are machine-read test paths that will fail when their checks run if left stale. The guard's routing keys are `deep-research` and `deep-review`, so those legacy mode IDs remain unchanged by the package rename. [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:17] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:49] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts:22] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts:159] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts:197] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/command-bridges-drift-guard.vitest.ts:103]

## Questions Answered

None fully. This iteration resolves the redirect and relocation portion of the frozen-history question and adds concrete linked-project overlay and drift-guard evidence. The wider key questions remain unchecked because they also cover all runtime mirrors, install/update flows, and the final cutover sequence.

## Questions Remaining

- Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill (.dsh, .vibe, .claude, .opencode, .pi, .cursor, .codex, .skilled/changelog and .skilled/hooks links, AGENTS.md and ~/.claude/CLAUDE.md, the doctor agents-md manifest, doctor install, symlink, overlay and update flows)?
- Which hits are frozen history (specs/, changelogs, benchmark reports), does sk-doc cite-drift-redirects.json already cover them, and what is the safe cutover order, rebuild list and rollback?

## Ruled Out

- No source or path was rewritten. The previously blocked global replacement remains unsafe and was not retried.

## Edge Cases

- Ambiguous input: none for the selected focus.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: one initial jq filter failed on mixed string and object rows; the type-guarded scan completed the same inventory. The first process-substitution gateway call supplied empty input and exited 1; piping the single canonical delta line through `/dev/stdin` then produced an exit-0 receipt. No source remained unreadable, and no extra event artifact was written outside the allowed paths.

## Sources Consulted

- `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json`
- `.skilled/skills/sk-doc/shared/scripts/relocation-ledger.json`
- `barter/ai-speckit/overlays/overlay-manifest.json`
- `.skilled/skills/system-deep-loop/mode-registry.json`
- `.skilled/skills/system-skill-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts`
- `.skilled/skills/system-skill-advisor/runtime/tests/command-bridges-drift-guard.vitest.ts`
- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-config.json`
- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-state.jsonl`
- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md`

## Assessment

- New information ratio: 0.875 (three fully new findings and one partial refinement of earlier redirect coverage).
- Questions addressed: the frozen-history redirect and relocation sub-question; live linked-project overlay path ownership; the deep-loop routing drift-guard path dependency.
- Questions answered: none fully.
- Questions remaining: five original key questions remain formally unchecked; this pass narrows questions 3 and 5.

## Reflection

- What worked and why: filtering JSON objects before counting produced a complete, reproducible set despite mixed row types. Excluding repin backups and scratch snapshots isolated the active linked-project manifest.
- What did not work and why: the first jq filter attempted object keys on string-valued rules and exited 5. The first gateway process substitution also reached the reader as empty input. The corrections used an explicit type check and piped the one-line delta record through `/dev/stdin`; both recovered paths returned the required evidence. A broad no-ignore search also included historical snapshots, so the manifest inventory was narrowed to canonical non-backup paths.
- What I would do differently: start with a schema-aware redirect filter, a canonical manifest path allowlist, and a stdin-backed gateway event path before searching linked-project snapshots.

## Recommended Next Focus

Trace the active doctor overlay and update readers against the Barter manifest's source, destination, generated-output, and check rows, then verify which rename paths the next repin actually consumes.

## Verification

- Narrative structure and all four finding citations were checked against the source lines above.
- The delta and gateway record are created in the same iteration; the gateway receipt and exactly-one projection increment are verified before reporting completion.
