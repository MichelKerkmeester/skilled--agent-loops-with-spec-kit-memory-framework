# Iteration 4: Doctor overlay readers and skill-tree references

## Focus

Trace the doctor overlay and update manifest readers for skill-specific source/destination paths, then inspect self-path references inside the skill tree. This follows iteration 3's open gap: that pass identified generic linked-project setup but did not inspect overlay/update readers.

## Actions Taken

- Read config, state log, strategy, registry, and prior synthesis. The session id is `2026-11-29T07:43:30Z`; three iteration records exist, so this is iteration 4. Progressive synthesis is enabled; the narrative and delta paths did not exist.
- Inspected doctor overlay/update readers and searched the doctor surface for the full old skill name. The search pattern was validated by known hits in the install presentation at lines 44–45.
- Scanned source/config and documentation extensions under the skill tree: 116 machine/config files had 439 matches and 243 documentation files had 1,045 matches. These gross counts include generated dist, changelog, benchmark and fixture text; they are not counts of files to edit.
- The repository-visible overlay-manifest search found the Vibe repo-guard fixture. Its source/destination are generic. No actual linked-project manifest was available for inspection.
- A first patch attempt was rejected because the existing Open ownership line preceded the second patch hunk. The patch made no changes; I reread the complete synthesis and reordered the edit before retrying.

## Findings

1. **Overlay paths are defined by each linked tree's manifest.** `createContext` resolves the overlay directory for a supplied tree root; the engine loads `<overlay folder>/overlay-manifest.json`; file entries join `entry.source` below the overlay root and `entry.destination` below the tree root. A rename needs edits only to project entries that point into the old skill path. [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:805] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:813] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2723] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2724] [SOURCE: .skilled/commands/doctor/assets/doctor-overlay-apply.yaml:48] [SOURCE: .skilled/commands/doctor/assets/doctor-overlay-apply.yaml:49]

2. **The doctor update check observes overlay-owned moves.** It runs overlay status only when the selected linked tree has an overlay manifest. A failing status reports that an update replaced or moved an owned path and directs the operator to overlay status/apply. The local Vibe fixture maps `files/owned.txt` to `.skilled/owned/target.txt`, so it has no advisor path to rename. Actual linked-project manifests were unavailable. [SOURCE: .skilled/commands/doctor/assets/doctor-update-apply.yaml:190] [SOURCE: .skilled/commands/doctor/assets/doctor-update-apply.yaml:192] [SOURCE: .skilled/commands/doctor/assets/doctor-update-apply.yaml:193] [SOURCE: .vibe/plugins/repo-guards/fixtures/overlay-guard/tree/skilled-overlays/overlay-manifest.json:11] [SOURCE: .vibe/plugins/repo-guards/fixtures/overlay-guard/tree/skilled-overlays/overlay-manifest.json:12]

3. **The skill tree has machine-read identity sources and generated projections.** `runtime/package.json` names `@spec-kit/system-skill-advisor` and passes `system-skill-advisor/runtime` as the dist-freshness key. `leaf-manifest.config.json` stores the old `workflowMode`; `ROUTER.md` repeats it in the router mode constant and typed leaf identity. The router says the manifest and aliases are generated from config/router and names `ci-skill-root-metadata.cjs --fix` as the refresh command. `graph-metadata.json` is another identity source. [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:2] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:11] [SOURCE: .skilled/skills/system-skill-advisor/leaf-manifest.config.json:2] [SOURCE: .skilled/skills/system-skill-advisor/ROUTER.md:100] [SOURCE: .skilled/skills/system-skill-advisor/ROUTER.md:104] [SOURCE: .skilled/skills/system-skill-advisor/ROUTER.md:106] [SOURCE: .skilled/skills/system-skill-advisor/ROUTER.md:149] [SOURCE: .skilled/skills/system-skill-advisor/graph-metadata.json:3]

4. **The short token is adjacent to full identity in the same consumer description.** `SKILL.md` names the OpenCode plugin `system-skill-advisor.js` and then invokes `node .skilled/bin/skill-advisor.cjs`; the latter is the short CLI surface to retain. A substring replacement would conflate plugin identity with the kept CLI name. [SOURCE: .skilled/skills/system-skill-advisor/SKILL.md:207] [SOURCE: .skilled/skills/system-skill-advisor/SKILL.md:209]

### File-by-file inventory for this focus

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` — 0 full-name matches; generic source/destination reader. No direct source edit implied; inspect per-project entries.
- `.skilled/commands/doctor/assets/doctor-overlay-apply.yaml` — 0 full-name matches; points to `<overlay folder>/overlay-manifest.json` generically.
- `.skilled/commands/doctor/assets/doctor-update-apply.yaml` — 0 full-name matches; dynamically discovers the selected tree's manifest and runs status.
- `.vibe/plugins/repo-guards/fixtures/overlay-guard/tree/skilled-overlays/overlay-manifest.json` — 0 full-name matches; generic fixture, no edit indicated.
- `.skilled/skills/system-skill-advisor/runtime/package.json` — 7 matches; must-change machine-read package identity and freshness keys.
- `.skilled/skills/system-skill-advisor/runtime/package-lock.json` — 2 package-name matches; must-change lock metadata.
- `.skilled/skills/system-skill-advisor/graph-metadata.json` — 14 matches; must-change machine-read graph identity/path metadata.
- `.skilled/skills/system-skill-advisor/leaf-manifest.config.json` — 2 matches; change source workflow identity and regenerate projections.
- `.skilled/skills/system-skill-advisor/ROUTER.md` — 7 matches; machine workflow/typed identity plus prose should-change.
- `.skilled/skills/system-skill-advisor/SKILL.md` — 7 matches; full identity/path prose should-change, while short CLI and hook names stay.
- `.skilled/skills/system-skill-advisor/leaf-aliases.json` — 118 matches; generated typed-identity projection, regenerate instead of editing manually.

Counts are lexical matches, not change counts. The scan found other machine/config hits in tests, runtime scripts, schemas, Python, shell, generated output and fixtures; those need file-level classification. Frozen changelog, benchmark and historical fixture entries must not be included in a global replacement.

## Questions Answered

- Established how doctor overlay/update readers locate and consume each linked tree's overlay manifest.
- Identified primary in-tree package and leaf-routing identity sources and the leaf-projection rebuild command.
- Clarified the short-token boundary with one in-tree example, but did not close either broad strategy question because linked-project manifests and the full machine-hit list remain open.

## Questions Remaining

- Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill (.dsh, .vibe, .claude, .opencode, .pi, .cursor, .codex, .skilled/changelog and .skilled/hooks links, AGENTS.md and ~/.claude/CLAUDE.md, the doctor agents-md manifest, doctor install, symlink, overlay and update flows)?
- Inside `.skilled/skills/system-skill-advisor/` (about 344 files), which hits are machine-read self paths (package name, build scripts, tests, schemas, Python scripts, hook adapters) versus prose, and where is the boundary with the kept short `skill-advisor` token ambiguous?
- Which remaining machine-read runtime/test path literals fail loudly versus leave stale generated identity silently?
- How much frozen-history coverage is present in sk-doc cite-drift-redirects.json?

## Edge Cases

- Ambiguous identity boundary: `system-skill-advisor` can be package/skill/plugin identity, while `skill-advisor.cjs` is the retained CLI. Classify complete surfaces, not substrings.
- Missing dependency: no actual linked-project overlay manifest was available; the local Vibe manifest is a generic test fixture.
- Contradictory evidence: none found.
- Partial success: the generic reader contract is established, but project-specific entries and exhaustive in-tree classifications remain unverified.

## Sources Consulted

- `.skilled/commands/doctor/scripts/overlay-engine.cjs:805,813,824-854,1024-1030,2723-2724`
- `.skilled/commands/doctor/assets/doctor-overlay-apply.yaml:48-49`
- `.skilled/commands/doctor/assets/doctor-update-apply.yaml:190-193`
- `.vibe/plugins/repo-guards/fixtures/overlay-guard/tree/skilled-overlays/overlay-manifest.json:11-12`
- `.skilled/skills/system-skill-advisor/runtime/package.json:2,11`
- `.skilled/skills/system-skill-advisor/runtime/package-lock.json:2,7`
- `.skilled/skills/system-skill-advisor/graph-metadata.json:3`
- `.skilled/skills/system-skill-advisor/leaf-manifest.config.json:2,7`
- `.skilled/skills/system-skill-advisor/ROUTER.md:100,104,106,149`
- `.skilled/skills/system-skill-advisor/SKILL.md:207-209`
- Extension-scoped text scan over `.skilled/skills/system-skill-advisor/` (source/config and documentation file counts; output and exit 0 read).

## Assessment

- New information ratio: 0.875 (3 fully new findings, 1 partially new finding).
- Questions worked: linked-project runtime/install paths including overlay/update; in-tree self-path machine/prose boundary.
- Questions answered in full: none; this iteration answered focused sub-parts only.
- Questions remaining: linked-project entries, full machine-hit classification, redirect coverage, and remaining external lifecycle consumers.

## Reflection

- What worked and why: following `createContext` through `loadManifest` to `planFileOverlay` exposed where source and destination values are anchored. The update workflow confirmed it checks the same per-tree manifest.
- What did not work and why: the generic in-tree fixture cannot reveal actual linked-project entries, and lexical counts do not distinguish live machine consumers from historical snapshots.
- What I would do differently: classify the full machine-hit list by runtime path, generated projection, test, prose and frozen corpus; then inspect actual linked-project manifests when those roots are available.

## Recommended Next Focus

Enumerate the remaining skill-tree machine/config hits by file, especially runtime path constants, tests, hook adapters, schemas, Python and shell scripts; then classify generated dist and frozen fixture/history matches separately. Keep short `skill-advisor` surfaces unchanged.

## SCOPE VIOLATIONS

- None. All researched files were read-only.
