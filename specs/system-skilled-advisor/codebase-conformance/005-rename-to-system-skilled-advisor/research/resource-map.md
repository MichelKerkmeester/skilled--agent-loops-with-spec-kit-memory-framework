---
title: "Resource Map — Inventory everything that must be updated for a full rename of the skill `system-skill-advisor` to `system-skilled-advisor` in this repo (folder, SKILL.md `name`, graph-metadata `skill_id`, package name `@spec-kit/system-skill-advisor`, launcher `system-skill-advisor-launcher.cjs`, OpenCode plugin `system-skill-advisor.js`, runtime mirrors/symlinks, hooks on every runtime, CI workflows and path filters, .gitignore globs, dist-freshness package keys, daemon lease DB paths and process-name matching, mode-registry/routing ids, trigger index and retrieval fixtures, tests, AGENTS.md and the global ~/.claude/CLAUDE.md copy, doctor commands, installers/overlays for linked project repos). KEEP the short `skill-advisor` token unchanged (skill-advisor.cjs CLI, /doctor:skill-advisor, skill-advisor-hook.md, the Bash permission rule) and say where that boundary is ambiguous. Classify every hit as: must-change (machine-read, breaks loudly), must-change (breaks silently), doc/prose should-change, or frozen history (specs/, changelogs, benchmark reports: leave alone, and say whether a redirect entry in sk-doc cite-drift-redirects.json covers them). Produce a file-by-file inventory with counts, a safe cutover order, required rebuilds (advisor graph, trigger index, dist), and a rollback. Read-only research: do not rename or edit anything outside the spec folder."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 72
- **By category**: READMEs=1, Documents=9, Commands=13, Agents=0, Skills=31, Specs=0, Scripts=12, Tests=0, Config=5, Meta=1
- **Missing on disk**: 2
- **Scope**: research convergence output for 005-rename-to-system-skilled-advisor
- **Generated**: 2026-11-29T10:12:31.234Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 1. READMEs

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/hooks/skill-advisor/README.md | Cited | OK | Citations=2; Iterations=2 |

---

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .claude/skills | Cited | OK | Citations=1; Iterations=1 |
| .codex/skills | Cited | MISSING | Citations=1; Iterations=1 |
| .cursor/skills | Cited | MISSING | Citations=1; Iterations=1 |
| .dsh/skills/system-skill-advisor | Cited | OK | Citations=2; Iterations=2 |
| .gitignore | Cited | OK | Citations=1; Iterations=1 |
| .opencode/skills | Cited | OK | Citations=1; Iterations=1 |
| .pi/skills | Cited | OK | Citations=1; Iterations=1 |
| .skilled/changelog/system-skill-advisor | Cited | OK | Citations=2; Iterations=2 |
| .vibe/skills/system-skill-advisor | Cited | OK | Citations=2; Iterations=2 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/doctor/_routes.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/doctor/assets/doctor-install-presentation.txt | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/assets/doctor-overlay-apply.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/doctor/assets/doctor-overlay-repin.yaml | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/assets/doctor-symlink-check.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/doctor/assets/doctor-update-apply.yaml | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/assets/symlink-manifest.json | Cited | OK | Citations=3; Iterations=3 |
| .skilled/commands/doctor/install.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/doctor/scripts/overlay-engine.cjs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/commands/doctor/scripts/skill-graph-freshness.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/scripts/symlink-engine.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/symlink.md | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/sk-code/graph-metadata.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/sk-doc/shared/scripts/relocation-ledger.json | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-deep-loop/mode-registry.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/changelog/ | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/graph-metadata.json | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skill-advisor/hooks/lib/skill-advisor-cli-fallback.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/leaf-aliases.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/leaf-manifest.config.json | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skill-advisor/ROUTER.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skill-advisor/runtime/lib/daemon/lease.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/lib/freshness/generation.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/package.json | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skill-advisor/runtime/scripts/fixtures/gate2-golden-prompts.jsonl | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/scripts/init-skill-graph.sh | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-routing-baseline.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/scripts/skill_advisor.py | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/tests/command-bridges-drift-guard.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/tests/rename-invariants.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/scripts/doctor.sh | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skill-advisor/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/lane-residue-allowlist.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/scripts/finalize-dist.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/shared/ipc/socket-server.ts | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .dsh/plugins/repo-guards/adapters/prompt-advisor.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/bin/lib/launcher-ipc-bridge.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/bin/skill-advisor.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/bin/system-skill-advisor-launcher.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/directive-lifecycle/claude/directive-lifecycle-boundary.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/skill-advisor/claude/user-prompt-submit.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/skill-advisor/dsh/prompt-advisor.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/skill-advisor/opencode/system-skill-advisor.js | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/skill-advisor/pi/prompt-advisor.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/hooks/skill-advisor/vibe/prompt-advisor.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/scripts/orphan-mcp-sweeper.sh | Cited | OK | Citations=1; Iterations=1 |
| .skilled/scripts/session-cleanup.sh | Cited | OK | Citations=1; Iterations=1 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .github/actions/setup/action.yml | Cited | OK | Citations=1; Iterations=1 |
| .github/workflows/skill-advisor-stress.yml | Cited | OK | Citations=1; Iterations=1 |
| .vibe/plugins/repo-guards/fixtures/overlay-guard/tree/skilled-overlays/overlay-manifest.json | Cited | OK | Citations=1; Iterations=1 |
| barter/ai-speckit/overlays/overlay-manifest.json | Cited | OK | Citations=3; Iterations=3 |
| barter/ai-speckit/skilled/.skilled-overlays.json | Cited | OK | Citations=1; Iterations=1 |

---

## 10. Meta

> Repository-wide governance artifacts such as `AGENTS.md`, `CLAUDE.md`, `LICENSE`, and root `README.md`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| AGENTS.md | Cited | OK | Citations=2; Iterations=2 |

---
