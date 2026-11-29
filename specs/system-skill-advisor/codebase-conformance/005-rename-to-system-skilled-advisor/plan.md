---
title: "Implementation Plan: Rename system-skill-advisor to system-skilled-advisor"
description: "Five phases rename the advisor skill on every live surface in one branch: move and identity, outside consumers, prose, rebuilds and verification, then the Barter overlay and the redirect. This file holds what spans the phases."
trigger_phrases:
  - "rename to system skilled advisor plan"
  - "system-skilled-advisor cutover order"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Rename system-skill-advisor to system-skilled-advisor

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Repository-wide: TypeScript, CommonJS, Python, shell, YAML, JSON, Markdown |
| **Framework** | Five phase children under this packet, built with `/speckit:implement` one child at a time |
| **Storage** | The advisor's gitignored `runtime/database/skill-graph.sqlite` and `runtime/dist/`, both rebuilt in phase 004 |
| **Testing** | `git grep` residue checks per phase, the vitest and node test suites against a baseline, three doctor commands, CI on a pushed branch and one prompt per runtime |

### Overview
The rename moves one skill folder, two files and 11 symlinks, then edits 508 live tracked files so each points at `system-skilled-advisor`. It is not a substring replace: the short `skill-advisor` token stays, frozen history stays, and the protocol identifiers get the new name with the old one kept as a permanent fallback, per decisions D-001 (rename) and D-004 (permanent fallback). Phases 001 to 004 land as one branch and one merge, and each phase ends with a check a command answers.

The 10-iteration deep research in `research/` replaced the four explorer dispatches the planning workflow runs at this step. Its inventory already covers the architecture, feature, dependency and test questions those explorers answer. The workflow's context save was not run from this planning pass, which was limited to writing inside this folder.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Decisions D-001 and D-002 in `decision-record.md` carry an operator answer
- [x] The inventory, the rebuild order and the rollback are in `research/research.md` sections 4 to 11
- [x] Each phase child has a scope list, an entry condition, a check and a rollback

### Definition of Done
- [ ] Every phase child's `acceptance-criteria.md` rows are `Met`, and phase 005's tasks are all `[x]`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict --quiet` prints `RESULT: PASSED` on the first line and for each child
- [ ] The residue command in section 5 prints only lines in the keep classes
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single-branch atomic cutover

### Key Components
- **Identity sources**: `SKILL.md` `name`, `graph-metadata.json` `skill_id`, `leaf-manifest.config.json`, `ROUTER.md`, `leaf-scopes.json` and `runtime/package.json`. sk-doc rejects a folder whose name differs from `name`, so these move with the folder in phase 001.
- **Path consumers**: the launcher, the CLI shim, the IPC bridge, the build freshness registry, the hooks of each runtime, the doctor and create commands, CI path filters, `.gitignore` and the cleanup matchers. Phase 002 owns them.
- **Generated projections**: `leaf-manifest.json`, `leaf-aliases.json`, `runtime/dist/`, `skill-graph.sqlite`, `runtime/scripts/skill-graph.json` and the trigger index with its three sidecars. Nobody edits these by hand. Phase 004 regenerates them.
- **Kept names**: the short `skill-advisor` token everywhere.
- **Legacy aliases**: the socket directory, the service name, the environment variable names and the plugin ids take the new name as canonical and keep the old one as a permanent fallback, see section 4.1.

### Data Flow
A prompt reaches a runtime hook, the hook calls `.skilled/bin/skill-advisor.cjs`, the CLI finds the daemon through the launcher and its socket, and the daemon reads the skill graph that was built from each skill's `graph-metadata.json`. The rename changes where the files live and what the skill is called in the graph. Under D-001 "rename" with D-004 the canonical socket, service and environment names change, and every reader still accepts the old ones, so a client on either name finds the daemon.

### Rules for the build
- No spec path, packet or phase number, task id, requirement id or decision id goes into a code comment. A comment keeps the durable reason only.
- Edit by an anchored pattern or by line, never by a tree-wide replace. `SKILL.md` lines 207 to 209 name the plugin file beside `node .skilled/bin/skill-advisor.cjs`, so a substring replace would damage the kept CLI name.
- Regenerate the scope list at the start of each phase. The lists in each child's `scratch/` were measured on 2026-11-29 and the tree moves.
- A generated file is never hand-edited. A frozen file is never edited at all.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Each phase child owns its ordered tasks in its own `tasks.md`. This section holds the cross-phase contract: scope, entry condition, check and rollback.

### Phase 001: skill-folder-move-and-identity

- **Scope**: 103 machine-read files (101 inside the folder, the launcher file and the OpenCode plugin file), the identity lines of `SKILL.md` and `ROUTER.md`, and 11 symlinks. Lists: `001-skill-folder-move-and-identity/scratch/scope-files.txt` and `scope-symlinks.txt`.
- **Entry**: D-001 and D-002 are answered. The workspace exists and is clean. No advisor launcher process runs from that workspace. The test baseline is captured.
- **Check**: `test ! -e .skilled/skills/system-skill-advisor` exits 0. All 11 links resolve. `jq -r .skill_id` on the moved `graph-metadata.json` prints `system-skilled-advisor`. The phase residue command prints only keep-class lines.
- **Rollback**: `git reset --hard <base>` in the workspace, or discard the worktree. Nothing outside the workspace has changed yet.

### Phase 002: outside-path-consumers

- **Scope**: 115 machine-read files outside the folder, 50 of them tests and 4 of them regenerated in phase 004. List: `002-outside-path-consumers/scratch/scope-files.txt`.
- **Entry**: the phase 001 check passes.
- **Check**: the phase residue command prints only keep-class lines and the four regenerated files. `bash -n`, `node --check` and a YAML parse pass on every edited shell, JavaScript and workflow file. `git check-ignore` matches the new `runtime/dist` and `runtime/database` paths.
- **Rollback**: `git checkout <phase-001-commit> -- <the files in the scope list>`.

### Phase 003: prose-path-citations

- **Scope**: 290 prose files, 131 outside the folder and 159 inside it, with `AGENTS.md:64` first. `~/.claude/CLAUDE.md` is a symlink to `AGENTS.md`, so that one edit covers both. List: `003-prose-path-citations/scratch/scope-files.txt`.
- **Entry**: the phase 002 check passes.
- **Check**: the phase residue command prints only keep-class lines. `rg -n 'system-skilled-advisor/hooks/skill-advisor-hook.md' AGENTS.md` prints line 64. The embedded bodies in `agents-md-manifest.json` match `AGENTS.md`.
- **Rollback**: `git checkout <phase-002-commit> -- <the files in the scope list>`.

### Phase 004: rebuilds-and-runtime-verification

- **Scope**: 7 generated tracked files and the gitignored `runtime/dist/` and `skill-graph.sqlite`. No hand edit.
- **Entry**: the phase 003 check passes and the runtime's dependencies are installed in the workspace.
- **Check**: the five rebuilds exit 0 in the order of `research/research.md` section 9. Each test suite matches its phase 001 baseline. `/doctor:runtime-mirrors`, `/doctor:symlink` check and `/doctor:skill-advisor` report no drift. A fresh prompt on each runtime shows the advisor brief. CI is green on the pushed branch. `git status --porcelain --untracked-files=all` lists no untracked build or database file.
- **Rollback**: before the merge, discard the workspace. After the merge, `git revert` the merge commit, rerun the five rebuilds, restore `skill-graph.sqlite` from the backup and restart the daemon under the old path.

### Phase 005: barter-overlay-and-cite-redirect

- **Scope**: one redirect row in `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` and the 23 old-root lines of `barter/ai-speckit/overlays/overlay-manifest.json`, then one repin.
- **Entry**: a commit that contains the rename exists. The Barter steps wait for the merge so the pin names a commit on `main`.
- **Check**: `jq` finds the redirect row. `grep -c system-skill-advisor` on the overlay manifest prints 0. `/doctor:overlay status` reports the overlays in place.
- **Rollback**: revert the redirect commit. For Barter, `repin --rollback <run-id>` with the run id the live repin printed.

### What changes because D-001 was answered "rename"

D-001 was answered "rename" and D-004 "permanent fallback" on 2026-11-29, so these changes are part of the plan:

- Phase 001 tasks T011 and T015 also rename the socket directory default, the service name and the plugin ids in the files they already touch.
- Phase 002 tasks T008 and T013 also rename the service id and socket default in `launcher-ipc-bridge.cjs`, `skill-advisor.cjs:25`, `socket-server.ts:32` and `sweep-lane-residue.mjs`, and add acceptance of both names. Under D-004 the old names are accepted permanently; no removal packet follows.
- Phase 002 gains an inventory task first, T000. The environment variable names (`SYSTEM_SKILL_ADVISOR_*`, 26 names in 118 files) and the `system_skill_advisor` token (16 files) do not match the hyphen search the research used, so 46 of those files are in no scope list yet.
- Phase 004 task T016 checks each runtime twice, once with a client on the old names and once on the new.
- Keep classes K1 to K4 in section 5 now mean a legacy fallback line only: the old literal sits beside the new canonical one, in the alias helper or the fallback branch, never as the primary value.

### 4.1 Compatibility alias design (D-001 "rename", D-004 "permanent fallback")

The new name is canonical everywhere. Each reader accepts the old name as a fallback, and each fallback has a test.

- **Environment names**: every `SYSTEM_SKILL_ADVISOR_<X>` becomes `SYSTEM_SKILLED_ADVISOR_<X>`. One small alias helper per language (CommonJS for `.skilled/bin` and the hooks, TypeScript inside the runtime package, Python inside `skill_advisor.py`) copies each set old name to its new name when the new one is unset. Every process entry point that reads these names calls the helper first: the launcher, the CLI shim, the daemon server, the runtime CLI, the hook flag reader, the OpenCode plugin, the Pi extension, the doctor scripts that read the database directory, and `sweep-lane-residue.mjs`. The new name wins when both are set.
- **Socket directory**: the default becomes `/tmp/system-skilled-advisor`. A client that finds no socket in the new directory tries `/tmp/system-skill-advisor`. The daemon binds only the new directory.
- **Service id**: the launcher announces `system-skilled-advisor`. The IPC bridge accepts both ids.
- **Plugin ids**: `PLUGIN_ID` and `definePlugin` take the new id. The user config file is read from `system-skilled-advisor.json`, and from `system-skill-advisor.json` when the new file is absent.
- **Kill switches**: `SYSTEM_SKILL_ADVISOR_DISABLED`, `SYSTEM_SKILL_ADVISOR_HOOK_DISABLED` and `SYSTEM_SKILL_ADVISOR_PLUGIN_DISABLED` are not long-id names. `hook-flags.cjs` builds the canonical one from the concern slug `skill-advisor`, which is the kept short token, so they keep their spelling, and the `SYSTEM_SKILLED_ADVISOR_` spellings of the same three are added to that concern's accepted aliases. Found during phase 001.
- **`system_skill_advisor`**: the decommissioned MCP server name. Lists that exempt or forbid it gain `system_skilled_advisor` beside it, and the decommission invariants assert neither name returns.
- **Tests**: one test per family proves the old name still works and the new name wins when both are set.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The residue command, run from the workspace root:

```bash
git grep -n system-skill-advisor -- . ':!specs' ':!**/changelog/**' ':!**/benchmark/**' ':!.skilled/changelog'
```

It lists 508 files today. After phase 004 every line it prints must belong to one of these keep classes, and each phase records its kept lines in its own `scratch/kept-lines.txt` with the class beside each line.

| Class | What stays | Why |
|-------|-----------|-----|
| K1 | The legacy socket directory `/tmp/system-skill-advisor`, only as the client fallback | D-001 rename, D-004 permanent fallback |
| K2 | The legacy service id `'system-skill-advisor'`, only in the bridge's accepted-id list | D-001 rename, D-004 permanent fallback |
| K3 | The legacy plugin config file name `system-skill-advisor.json`, only as the read fallback, and the legacy plugin id where a test asserts the fallback | D-001 rename, D-004 permanent fallback |
| K4 | `SYSTEM_SKILL_ADVISOR_` inside the alias helpers and their tests, and `system_skill_advisor` beside `system_skilled_advisor` in the decommission lists | D-001 rename, D-004 permanent fallback |
| F1 | Frozen rows inside live files: `command-routing-baseline.json`, historical rows of the two sk-doc snapshots, existing rows of `cite-drift-redirects.json` and `relocation-ledger.json`, the `anchor-repair-sample` fixtures | Captured history |
| F2 | Rows in the trigger index and its three sidecars that come from `specs/` and changelogs | Regenerated from frozen sources by design, so their count is not a gate |

A residue check proves a file no longer names the old root. It does not prove the file works. The loud failures are caught by the suites in phase 004, each compared with the baseline phase 001 captures before the move. A failure there goes back to the phase that owns the file.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- Operator answers to D-001 and D-002 before phase 001.
- An sk-git command for the workspace. No branch is created with git primitives.
- The operator's go-ahead for the push that phase 004 needs for CI, and for the merge. Neither is automatic.
- Node, npm, Python 3 and `jq` in the workspace, and installed dependencies for the advisor runtime and the spec-kit runtime.
- Access to the gitignored `barter/` checkout for phase 005.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a phase check fails three times for the same symptom, a runtime shows no advisor brief after the cutover, or CI fails on a path the rename moved.
- **Before the merge**: discard the workspace. The primary checkout, its daemon and its database are untouched.
- **After the merge**: `git revert` the merge commit, rerun the five rebuilds in the section 9 order of `research/research.md`, restore `skill-graph.sqlite` from the phase 004 backup and restart the daemon under the old path.
- **Barter**: `repin --rollback <run-id>`.
- **Other checkouts**: a worktree on a pre-rename commit keeps working, because it runs its own launcher from its own tree and, under D-001 option A, finds its daemon by its own old socket and service names, which the new code still accepts.
<!-- /ANCHOR:rollback -->

---

## 8. OPEN ITEMS CARRIED FROM THE RESEARCH

| Research section 12 item | Carried as |
|--------------------------|-----------|
| Compatibility decision for the service name, socket directory, environment names and plugin ids | D-001 and D-004 in `decision-record.md`, decided: rename with a permanent fallback |
| Direct runtime consumer of the deep-loop `driftGuard` field | Phase 002 task T003 |
| Refresh command for the sk-doc code-folder snapshots | Phase 002 task T004 |
| Exact Barter repin path list | Phase 005 task T003 |
| Runtime-specific failure for each stale hook link | Phase 004 task T016, one check per runtime |

Three items the planning pass added:

- `skill-advisor.cjs` lists no stop command, so how to stop the daemon cleanly is phase 001 task T003.
- Three more tracked files are named after the plugin: `.opencode/plugins/tests/system-skill-advisor.test.cjs`, `runtime/tests/system-skill-advisor-plugin.vitest.ts` and the OpenCode playbook page `plugin-utilization/system-skill-advisor.md`. The plan renames them with the plugin file (phase 001 task T008, phase 002 task T015, phase 003 task T007). This is the planner's default, not a research finding.
- Advisor daemons were running from two checkouts on 2026-11-29. Phase 004 task T019 stops the primary checkout's daemon before the merge lands.
