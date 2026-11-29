---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: Inventory everything that must be updated for a full rename of the skill `system-skill-advisor` to `system-skilled-advisor` in this repo (folder, SKILL.md `name`, graph-metadata `skill_id`, package name `@spec-kit/system-skill-advisor`, launcher `system-skill-advisor-launcher.cjs`, OpenCode plugin `system-skill-advisor.js`, runtime mirrors/symlinks, hooks on every runtime, CI workflows and path filters, .gitignore globs, dist-freshness package keys, daemon lease DB paths and process-name matching, mode-registry/routing ids, trigger index and retrieval fixtures, tests, AGENTS.md and the global ~/.claude/CLAUDE.md copy, doctor commands, installers/overlays for linked project repos). KEEP the short `skill-advisor` token unchanged (skill-advisor.cjs CLI, /doctor:skill-advisor, skill-advisor-hook.md, the Bash permission rule) and say where that boundary is ambiguous. Classify every hit as: must-change (machine-read, breaks loudly), must-change (breaks silently), doc/prose should-change, or frozen history (specs/, changelogs, benchmark reports: leave alone, and say whether a redirect entry in sk-doc cite-drift-redirects.json covers them). Produce a file-by-file inventory with counts, a safe cutover order, required rebuilds (advisor graph, trigger index, dist), and a rollback. Read-only research: do not rename or edit anything outside the spec folder.
- Started: 2026-11-29T07:43:30Z
- Status: COMPLETE
- Iteration: 10 of 10
- Session ID: 2026-11-29T07:43:30Z
- Parent Session: 2026-11-29T07:43:30Z
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Q1: machine-read hits outside the skill folder (leaf halted before delta and gateway; narrative iteration-001.md exists) | - | 0.00 | 0 | error |
| 2 | Which routing and identity surfaces key on the old `skill_id` (graph metadata, mode registries, advisor graph/database, trigger-index and retrieval fixtures), and what exact rebuild regenerates each? | - | 0.88 | 4 | complete |
| 3 | Which runtime mirrors, symlinks, user-level copies and linked-project install paths name the skill? | - | 0.75 | 4 | complete |
| 4 | Trace the doctor overlay and update manifest readers for skill-specific source/destination paths, then inspect self-path references inside the skill tree. | - | 0.88 | 4 | complete |
| 5 | Enumerate the remaining skill-tree machine/config hits by file, especially runtime path constants, tests, hook adapters, schemas, Python and shell scripts; then classify generated dist and frozen fixture/history matches separately. | - | 0.88 | 4 | complete |
| 6 | Finish the cutover checklist from the root-level runtime, mirror and installer evidence. Include the new findings here: update live path/identity sources and active test expectations; regenerate leaf metadata; rebuild runtime dist with npm run build; rebuild the advisor graph and trigger index; preserve changelog and benchmark baselines; and restore the old root, database snapshot and generated outputs as the rollback path if post-cutover validation fails. | - | 0.70 | 5 | complete |
| 7 | Close the remaining evidence gap by enumerating the complete cite-drift redirect and relocation rows against frozen source categories, then inspect actual linked-project overlay manifests and the deep-loop driftGuard... | - | 0.88 | 4 | complete |
| 8 | Trace the active doctor overlay and update readers against the Barter manifest's source, destination, generated-output, and check rows, then verify which rename paths the next repin actually consumes. | - | 0.88 | 4 | complete |
| 9 | Continue the full rename inventory across remaining root-level consumers. If a post-rename upstream commit becomes available, derive its exact re-pin path set from `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff without running the re-pin. | - | 1.00 | 1 | complete |
| 10 | Continue the remaining root-level consumer inventory. If a post-rename upstream commit becomes available, derive its exact re-pin path set from `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff without running the re-pin. | runtime-links | 0.50 | 1 | complete |

- iterationsCompleted: 10
- keyFindings: 134
- openQuestions: 5
- resolvedQuestions: 0

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 0/5
- [ ] Which files outside the skill folder and outside frozen history read the `system-skill-advisor` folder path or name in code or config (CI workflows and actions, .gitignore, launcher and IPC bridge, runtime hooks and plugins, package.json scripts, dist-freshness keys, orphan sweeper, session cleanup, socket server, pre-commit hook), and does each fail loudly or silently when missed? [legacy-import]
- [ ] Which routing and identity surfaces key on the `system-skill-advisor` skill_id (graph-metadata files, mode-registry files, the advisor graph and its database, trigger-index.json, retrieval fixtures and allowlists, skill-root inventories and consumer matrices, sk-doc cite-drift redirects and relocation ledger), and which rebuild regenerates each? [legacy-import]
- [ ] Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill (.dsh, .vibe, .claude, .opencode, .pi, .cursor, .codex, .skilled/changelog and .skilled/hooks links, AGENTS.md and ~/.claude/CLAUDE.md, the doctor agents-md manifest, doctor install, symlink, overlay and update flows)? [legacy-import]
- [ ] Inside `.skilled/skills/system-skill-advisor/` (about 344 files), which hits are machine-read self paths (package name, build scripts, tests, schemas, Python scripts, hook adapters) versus prose, and where is the boundary with the kept short `skill-advisor` token ambiguous? [legacy-import]
- [ ] Which hits are frozen history (specs/, changelogs, benchmark reports), does sk-doc cite-drift-redirects.json already cover them, and what is the safe cutover order, rebuild list and rollback? [legacy-import]

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 5
- [ ] Which files outside the skill folder and outside frozen history read the `system-skill-advisor` folder path or name in code or config (CI workflows and actions, .gitignore, launcher and IPC bridge, runtime hooks and plugins, package.json scripts, dist-freshness keys, orphan sweeper, session cleanup, socket server, pre-commit hook), and does each fail loudly or silently when missed?
- [ ] Which routing and identity surfaces key on the `system-skill-advisor` skill_id (graph-metadata files, mode-registry files, the advisor graph and its database, trigger-index.json, retrieval fixtures and allowlists, skill-root inventories and consumer matrices, sk-doc cite-drift redirects and relocation ledger), and which rebuild regenerates each?
- [ ] Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill (.dsh, .vibe, .claude, .opencode, .pi, .cursor, .codex, .skilled/changelog and .skilled/hooks links, AGENTS.md and ~/.claude/CLAUDE.md, the doctor agents-md manifest, doctor install, symlink, overlay and update flows)?
- [ ] Inside `.skilled/skills/system-skill-advisor/` (about 344 files), which hits are machine-read self paths (package name, build scripts, tests, schemas, Python scripts, hook adapters) versus prose, and where is the boundary with the kept short `skill-advisor` token ambiguous?
- [ ] Which hits are frozen history (specs/, changelogs, benchmark reports), does sk-doc cite-drift-redirects.json already cover them, and what is the safe cutover order, rebuild list and rollback?

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▁▄▇▇▆▇▇▇▇▇▆▆▇▇▇▇██▆▅
- score sparkline: ▁▄▇▇▆▇▇▇▇▇▆▆▇▇▇▇██▆▅
- Last 3 ratios: 0.88 -> 1.00 -> 0.50
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.50
- coverageBySources: {"code":22,"other":142}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A global string replacement is unsafe: it would rewrite frozen spec/changelog/benchmark history and historical test inputs that must remain readable. (iteration 1)
- None. The first source pass produced path counts and concrete caller evidence. Follow-up work should verify generated-data ownership and the remaining symlink/install surfaces. (iteration 1)
- A global replacement remains unsafe because frozen specs, changelogs, benchmark reports and historical fixtures must keep their captured text. (iteration 2)
- None. (iteration 2)
- No source or path was rewritten. The previously blocked global replacement remains unsafe and was not retried. (iteration 7)
- Running a staged or live re-pin without a post-rename target. No such operation was attempted. (iteration 9)
- Using current `HEAD` as the post-rename target: its advisor subtree is unchanged from the pinned commit and still uses the old root. (iteration 9)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
When a post-rename upstream commit becomes available, derive the exact re-pin additions and deletions from the Barter pin, `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff. Then validate every retained...

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
