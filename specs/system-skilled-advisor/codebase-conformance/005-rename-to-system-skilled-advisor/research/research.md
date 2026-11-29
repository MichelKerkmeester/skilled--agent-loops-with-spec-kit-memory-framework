# Research Synthesis: full rename of system-skill-advisor to system-skilled-advisor

Ten iterations ran on cli-codex (`gpt-6-luna`, xhigh, fast tier) under stop policy `max-iterations`. This file consolidates the iteration narratives in `iterations/` and the progressive notes the leaves wrote here. The per-iteration narratives carry the full citations; this synthesis keeps the load-bearing ones.

## 1. Verdict

A full rename touches 508 live tracked files and 11 tracked symlinks, plus one linked-project overlay manifest in the gitignored `barter/` checkout. The other 15,784 files that name the skill are frozen history and stay as they are. The rename is mechanical but not a substring replace: the long id `system-skill-advisor` sits beside the kept short token `skill-advisor` in the same lines, and several long-name identifiers (daemon service name, socket directory, environment names, plugin tool ids) need an explicit compatibility decision before the cutover.

## 2. Counts (tracked files, measured 2026-11-29)

```text
all tracked files naming system-skill-advisor              16,292
  frozen: specs/                                           15,629
  frozen: changelog and benchmark paths outside specs/        155
  live: inside .skilled/skills/system-skill-advisor/          260  (101 code/config/test, 159 markdown/text)
  live: outside the skill folder                              248  (115 code/config/test, 133 markdown/text)
tracked symlinks whose target names the old root or plugin     11  (git grep does not search symlink targets, so these add to the counts above)
```

Commands: `git grep -l system-skill-advisor` with the path filters named above, and a `git ls-files -s` mode-120000 scan with `readlink`. The 115 outside-folder machine files match iteration 1's independent ripgrep inventory (115 files, 4,309 occurrences). Iteration 5 counted 98 machine files and 382 occurrences inside the folder by extension; the git count of 101 includes three extensionless or `.jsonl` files.

## 3. Classification key

- **L, must-change, breaks loudly**: an import, build command, doctor check, launcher path or test assertion that errors when run with the old value.
- **S, must-change, breaks silently**: a CI path filter, ignore glob, process matcher or generated index that keeps working but misses the renamed path or serves stale data.
- **D, doc or prose should-change**: a path or name in prose that misleads but breaks nothing.
- **H, frozen history**: specs, changelog contents, captured benchmark reports and baselines. Leave alone.

## 4. Inventory outside the skill folder

### 4.1 Silent failures (S)

- `.gitignore` (45 occurrences): build output, database and lease globs. Missed, the renamed `runtime/lib/**/*.js`, `runtime/database/*.db` and similar become untracked noise.
- `.skilled/scripts/orphan-mcp-sweeper.sh` (5) and `.skilled/scripts/session-cleanup.sh` (2): match launcher and server process strings. Missed, a renamed daemon is no longer recognized, so cleanup can leave it running or fail to preserve it.
- CI path filters: `.github/workflows/skill-advisor-stress.yml` (18), `routing-registry-drift.yml` (11), `spec-kit-check.yml` (10), `skill-doc-frontmatter.yml` (5), `advisory-checks.yml` (2), `prompt-card-sync.yml` (2). A stale filter stops selecting the job for edits under the new path. The same files also carry loud `npm --prefix` and `working-directory` values.
- `.github/actions/setup/action.yml` (5): cache keys and restored `node_modules`/`dist` paths keyed on the old package manifest.
- Generated retrieval data: `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` (1,114) and the sidecars `runtime/cli/retrieval/fixtures/corpus-manifest.json` (1,759), `generation-diagnostics.json` (650), `phrase-variants.json` (186). These are regenerated, never hand-edited; they keep old-name rows from frozen specs by design, so their literal count is not a completion gate.
- Retrieval allowlists: `fixtures/residue-allowlist.json` (8) and `lane-residue-allowlist.json` (5), plus the constants in `sweep-lane-residue.mjs` (4).

### 4.2 Loud failures (L)

- Launcher and IPC: `.skilled/bin/system-skill-advisor-launcher.cjs` (18; the file is renamed too), `.skilled/bin/skill-advisor.cjs` (5; keep the filename, move its runtime root and freshness key at lines 22 and 73), `.skilled/bin/lib/launcher-ipc-bridge.cjs` (4), `.skilled/skills/system-spec-kit/shared/ipc/socket-server.ts` (3).
- Build and freshness: `system-spec-kit/runtime/cli/lib/dist-freshness.cjs` (4; package id, root and rebuild command), `runtime/scripts/finalize-dist.mjs` (1), `runtime/cli/deploy-mcp.sh` (2), `runtime/cli/evals/check-source-dist-alignment.ts` (1).
- Hooks and plugins on every runtime: `system-spec-kit/runtime/hooks/claude/user-prompt-submit.ts` (2; `TARGET_REL` dist path), `hooks/cursor/user-prompt-submit.ts` (2), `hooks/claude/directive-lifecycle-boundary.ts` (1), `hooks/lib/spec-gate/spec-gate-core.mjs` (1), `.opencode/plugins/system-skill-advisor.js` (9; file renamed), `.opencode/plugins/lib/opencode-message-identity.js` (1), `.pi/extensions/prompt-advisor.ts` (1), `.skilled/hooks/session-lifecycle/vibe/turn-start.mjs` (1) and `compaction-context.mjs` (1). A missed hook path makes the advisor brief disappear without an error on that runtime, so verify each runtime shows the brief after cutover.
- Doctor and create commands: `.skilled/commands/doctor/_routes.yaml` (10), `assets/doctor-skill-advisor-tune.yaml` (9), `doctor-skill-advisor-rebuild.yaml` (4), `doctor-sk-skill-convert.yaml` (3), `doctor-setup.yaml` (2), `doctor-skill-graph-freshness.yaml` (2), `doctor-sk-skill-check.yaml` (1), `doctor-skill-budget.yaml` (1), `doctor-install-presentation.txt` (2 printed npm commands), scripts `doctor-phrase-reach.cjs` (3), `skill-graph-freshness.cjs` (3), `parent-skill-check.cjs` (2), `orphan-process-check.cjs` (1), `lib/sk-skill-integrate.cjs` (2), `lib/sk-skill-surface.cjs` (1); `.skilled/commands/create/assets/create-skill-parent-auto.yaml` (4), `create-command-auto.yaml` (2), `create-command-confirm.yaml` (2).
- Guards and identity inputs: `.skilled/scripts/git-hooks/pre-commit` (1), `.skilled/skills/sk-code/graph-metadata.json` (1; inbound prerequisite edge), `system-deep-loop/mode-registry.json` (2; driftGuard path), `sk-code/sk-code-quality/assets/quality-defaults.json` (2), `sk-code/sk-code-skilled/assets/scripts/router-replay-lib.cjs` (1), `sk-git/scripts/worktree-naming.sh` (1), `sk-git/scripts/worktree-provision-paths.txt`, `system-spec-kit/runtime/cli/observability/smart-router-measurement.ts` (2), `.skilled/commands/doctor/assets/agents-md-manifest.json` (3; embedded AGENTS.md bodies).
- Tests that assert the live root (about 45 files): launcher, IPC, socket, orphan-sweeper and hook-parity suites under `system-spec-kit/runtime/tests/`, `.skilled/bin/*.vitest.ts`, `.opencode/plugins/tests/*` (`system-skill-advisor.test.cjs` has 16), doctor script tests, sk-doc root-name consumer matrix and skill-root inventories, sk-git worktree naming test, pre-commit test, Pi and Vibe hook tests, deep-loop closeout tests. Iteration 1 lists each file with its count.
- sk-doc test snapshots: `scripts/tests/code-folder/durable-directory-manifest.json` (48) and `baseline-readme-verdicts.json` (60). Machine-read, but most rows are historical packet paths; change only rows that assert the live skill root. Their refresh command was not found.

### 4.3 Doc and prose (D)

- `AGENTS.md:64`, the Gate 2 hook doc path. `~/.claude/CLAUDE.md` is a symlink to this file, not a copy, so one edit covers both (corrects the earlier reading that it was a separate identical file).
- `cli-external-orchestration/mode-registry.json` (1, description text), comments in `.opencode/plugins/system-spec-gate.js`, `ci-router-vocabulary-reach.cjs`, `architecture-seam.vitest.ts`, `validation-gate-hardening.vitest.ts`.
- 133 markdown and text files outside the folder: READMEs, skill docs, hook docs, playbooks and feature catalogs that cite the old path. Root `README.md`, `INSTALL-SKILLED.md`, `CONTRIBUTING.md`, `SECURITY.md` and `.skilled/skills/README.txt` are among them.

## 5. Inventory inside the skill folder

- Identity sources (L): `SKILL.md` `name`, `graph-metadata.json` (14; `skill_id` and key paths), `leaf-manifest.config.json` (2), `ROUTER.md` (7; router mode constant and typed leaf identity), `leaf-scopes.json` (1), `runtime/package.json` (package `@spec-kit/system-skill-advisor` and both `--package system-skill-advisor/runtime` freshness keys), `runtime/package-lock.json` (2).
- Generated projections, regenerate never hand-edit: `leaf-manifest.json` (1) and `leaf-aliases.json` (118) through `ci-skill-root-metadata.cjs --fix`; `runtime/scripts/skill-graph.json` (1) through `skill_graph_compiler.py --export-json`; the gitignored `runtime/dist/` (14 files, 37 occurrences) through `npm run build`.
- Runtime code (L, some S): `hooks/lib/skill-advisor-cli-fallback.ts` (socket directory and database path), `runtime/lib/freshness/generation.ts` and `lib/scorer/projection.ts` (database directory), `lib/daemon/lease.ts` (process identity), `lib/scorer/fusion.ts`, `runtime/advisor-server.ts` (13), `runtime/skill-advisor-cli.ts` (6), `handlers/advisor-validate.ts` (4), Python `skill_advisor.py` (7), `skill_graph_compiler.py` (5), `skill_advisor_runtime.py` (1), shell `init-skill-graph.sh` (5), `verify-zombie-soak.sh` (9), `scripts/doctor.sh` (3), routing-accuracy scripts. A stale database or socket default can split callers onto old state without an error; a stale import path in `init-skill-graph.sh` fails loudly.
- Runtime state under `runtime/database/` (`.system-skill-advisor-launcher.json`, `.skill-advisor-owner.json`): stop the daemon before the move and let it re-create these.
- Tests (L): about 60 suites under `runtime/tests/` and `runtime/stress-test/`, led by `rename-invariants.vitest.ts`, `launcher-lease.vitest.ts`, `launcher-reap-pid-reuse.vitest.ts`, `system-skill-advisor-plugin.vitest.ts`, `routing-registry-drift-guard.vitest.ts` and `command-bridges-drift-guard.vitest.ts`. Iteration 5 lists each with its count.
- Fixtures: `runtime/scripts/fixtures/gate2-golden-prompts.jsonl` has four `expectedSkillAny` values that are live routing expectations, so change the id and keep the prompt text. `routing-accuracy/command-routing-baseline.json` has four captured old-id values and stays frozen.
- Prose (D): `SKILL.md`, `README.md`, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, references, feature catalog and playbook (159 markdown and text files).
- Frozen (H): `changelog/` (84 files, 307 occurrences) and `benchmark/` reports.

## 6. Symlinks and linked projects

- Retarget these 11 tracked symlinks: `.dsh/skills/system-skill-advisor`, `.vibe/skills/system-skill-advisor`, `.skilled/changelog/system-skill-advisor`, `.skilled/hooks/skill-advisor/README.md`, `.skilled/hooks/skill-advisor/claude/user-prompt-submit.ts`, `.skilled/hooks/skill-advisor/dsh/prompt-advisor.mjs`, `.skilled/hooks/skill-advisor/opencode/system-skill-advisor.js`, `.skilled/hooks/skill-advisor/pi/prompt-advisor.ts`, `.skilled/hooks/skill-advisor/vibe/prompt-advisor.mjs`, `.skilled/hooks/directive-lifecycle/claude/directive-lifecycle-boundary.ts`, `.dsh/plugins/repo-guards/adapters/prompt-advisor.mjs`. The two `.dsh` and `.vibe` skill links should also be renamed to the new folder name. Run `/doctor:symlink` check afterwards; it reports broken links as drift.
- No change: `.claude/skills`, `.opencode/skills`, `.pi/skills` and `.devin/skills` link the whole `.skilled/skills` directory. `.codex` and `.cursor` have no `skills` child here. The doctor symlink manifest links generic roots only.
- Linked project: `barter/ai-speckit/overlays/overlay-manifest.json` (23 lines) has four overlay source and destination rows, five generated paths, three regeneration rows and two verification rows on the old root, with `strictWrites: true`. Rebase it in the same change window, before any `/doctor:overlay repin` or apply. A staged repin skips regeneration and verification, so a clean stage does not prove the commands work; a live repin writes a backup first and offers `repin --rollback <run-id>`. The exact repin copy and delete list is unknown until a commit with the rename exists.
- `/doctor:update apply` only reports overlay drift afterwards; it does not rebase manifests.

## 7. The short-token boundary

Keep: `.skilled/bin/skill-advisor.cjs` and its CLI role, `/doctor:skill-advisor` and its `_routes.yaml` route name, `skill-advisor-hook.md`, the `.skilled/hooks/skill-advisor/` directory, and the `Bash(node .skilled/bin/skill-advisor.cjs *)` permission rule.

Rename: the folder, `SKILL.md` name, `skill_id`, the package name, the launcher file, the OpenCode plugin file, and every root path.

Ambiguous, decide before the cutover and decide together:

- The launcher service name `system-skill-advisor` and the IPC bridge's accepted service id.
- The default socket directory (`/tmp/system-skill-advisor` and the fallback in `socket-server.ts`).
- Environment variable names that embed the long id.
- The OpenCode plugin's tool and status ids.
- `skill-advisor.cjs` keeps its name but reads the old root and freshness key, so the file stays while its contents change.
- `SKILL.md:207-209` names the plugin `system-skill-advisor.js` right beside `node .skilled/bin/skill-advisor.cjs`. A substring replace would hit both.

Renaming the daemon's service id or socket path changes how already-running clients find it, so treat those as a protocol change with a compatibility window, or keep them as legacy names.

## 8. Frozen history and redirects

Leave `specs/` (15,629 files), changelog contents and benchmark reports and baselines unchanged. `cite-drift-redirects.json` has 43 rows that mention the old id: 30 `.opencode/specs/`, 9 `specs/` and 4 `.opencode/skills/` rows, all earlier packet or package moves. None maps `.skilled/skills/system-skill-advisor/` to the new root, and none covers a changelog or benchmark path. `relocation-ledger.json` has one row, a packet move. To keep old citations in frozen docs resolving, add one redirect row for the live root move.

## 9. Required rebuilds, in order

1. `ci-skill-root-metadata.cjs --fix` to regenerate `leaf-manifest.json` and `leaf-aliases.json`.
2. `npm ci && npm run build` in the renamed `runtime/`. This rebuilds `dist/` and records the new freshness keys.
3. Back up `skill-graph.sqlite`, then `node .skilled/bin/skill-advisor.cjs` with `advisor_rebuild`, `skill_graph_scan`, `skill_graph_validate` and `advisor_status`. `/doctor:skill-advisor` rebuild runs this order and restores the backup on failure.
4. `python3 <new root>/runtime/scripts/skill_graph_compiler.py --export-json` for `scripts/skill-graph.json`.
5. `node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs` for the trigger index and its three sidecars.

## 10. Safe cutover order

1. Decide the ambiguous identifiers in section 7.
2. Work in a worktree. Stop the advisor daemon and confirm no launcher process remains.
3. `git mv` the folder, the launcher file and the OpenCode plugin file. Retarget the 11 symlinks.
4. Update the identity sources in section 5, then the L and S files in section 4, then active test expectations. Leave frozen history alone.
5. Update `AGENTS.md:64` and the D files.
6. Run the rebuilds in section 9.
7. Verify: the runtime test suite, the doctor script tests, `/doctor:runtime-mirrors`, `/doctor:symlink` check, `/doctor:skill-advisor`, the CI workflows on a pushed branch, and a fresh prompt on each runtime showing the advisor brief. Check that `git status` shows no newly untracked build or database files, which would mean a missed `.gitignore` glob.
8. Rebase the Barter overlay manifest, then repin that project.
9. Add the cite-drift redirect row.

## 11. Rollback

Before the merge, discard the worktree. After the merge, `git revert` the rename commit, then rerun section 9 to restore `dist`, the graph and the trigger index. Restore `skill-graph.sqlite` from the step 3 backup. Restart the daemon under the old path. For Barter, use `repin --rollback <run-id>` from the live repin's backup.

## Eliminated Alternatives

- A global string replace: it would rewrite frozen specs, changelogs, baselines and historical fixture rows, and hit the kept short token. Ruled out in iteration 1.
- Renaming only the folder and keeping `name` and `skill_id`: sk-doc `validate_name_matches_folder` rejects a folder and name mismatch.
- Treating the trigger-index old-name count as a completion gate: the index keeps frozen spec rows by design.

## Divergence Map

- Saturated directions: none recorded. Divergent mode was off.
- Pivots taken: none. Council artifacts: none.
- Pivot failures and audited overrides: none.
- Remaining frontier: not used (default depth mode).

## 12. Open Questions

- The compatibility decision for the service name, socket directory, environment names and plugin tool ids (section 7).
- The direct runtime consumer of the deep-loop `driftGuard` field; only its test paths were traced.
- The refresh command for the sk-doc code-folder snapshots.
- The exact Barter repin path list, which needs a commit containing the rename.
- Runtime-specific failure for each stale hook link, which needs a post-cutover check per runtime.

## References

- `iterations/iteration-001.md` to `iteration-010.md` carry the full per-file lists and citations.
- `resource-map.md` lists the files the deltas cited.

## Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 10
- Questions answered: 0 / 5 in the reducer registry. The leaves recorded partial answers in prose but never matched a strategy question's exact text, so no box was ticked. Sections 4 to 11 above answer all five.
- Remaining questions: 5 by registry count; the substantive open items are in section 12.
- Last 3 iteration summaries: run 8: Barter overlay readers and repin (0.875); run 9: post-rename repin candidate availability (1.0); run 10: tracked symlink census (0.5)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Iteration 1 recorded status error with newInfoRatio 0: the leaf wrote its narrative and halted before the delta and gateway call. Its narrative holds the 115-file outside-folder inventory used above.
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
