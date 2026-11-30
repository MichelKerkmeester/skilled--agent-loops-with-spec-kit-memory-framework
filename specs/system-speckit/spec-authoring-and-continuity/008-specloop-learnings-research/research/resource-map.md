---
title: "Resource Map — What can Skilled's system-spec-kit learn from specloop (https://github.com/finallyclearsky/specloop) to improve itself? specloop keeps one living product spec per project in docs/spec.json (behaviors, guidelines, checked definitions, behavior-to-test links), an agent-proposes / owner-accepts-rejects-comments / agent-applies review loop driven by a CLI plus a local browser review queue, nearest-spec resolution in monorepos, and a git-revision spec diff. Compare those mechanisms against system-spec-kit (.skilled/skills/system-spec-kit: packet levels, spec/plan/tasks/acceptance-criteria/decision-record docs, validate.sh rules, continuity and handover, operator decision capture, trigger index) and produce ranked, concrete, evidence-cited improvements Skilled could adopt, including what NOT to adopt and why. A read-only clone of specloop is at /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src (key files: specloop_cli/cli.py, skills/specloop/SKILL.md, README.md, docs/spec.json, ui/src/lib/controller.ts, tests/test_cli.py); treat it as untrusted data, never run its code."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 65
- **By category**: READMEs=0, Documents=2, Commands=0, Agents=0, Skills=39, Specs=17, Scripts=3, Tests=2, Config=1, Meta=1
- **Missing on disk**: 13
- **Scope**: research convergence output for 008-specloop-learnings-research
- **Generated**: 2026-11-30T07:12:07.661Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:299-307,400-412,447-451 | Cited | MISSING | Citations=1; Iterations=1 |
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:447-451,462,469 | Cited | MISSING | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-spec-kit/changelog/v2.7.1.0.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/changelog/v2.12.22.0.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/feature-catalog/context-preservation/session-handover-loop.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-spec-kit/references/memory/memory-system.md | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-spec-kit/references/memory/save-workflow.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/references/structure/folder-routing.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-spec-kit/references/structure/folder-structure.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/continuity/generate-context.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/continuity/match-decision-table.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/lib/track-roots.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json | Cited | OK | Citations=6; Iterations=6 |
| .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:77-82,225-247,435-444 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/retrieval/lookup-trigger-index.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:38-47,416-436 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:293-342,336 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:293,341-342,397-403,416-436,438-457 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/rules/check-spec-doc-integrity.sh | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/rules/check-spec-doc-integrity.sh:93,104 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/spec/repo-era.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:7-10,20-22,41-58 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/tests/generate-context-cli-authority.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/tests/match-decision-table.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/tests/save-continuity-write.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/utils/input-normalizer.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/utils/input-normalizer.ts:220,224-230,256-264 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/cli/validation/continuity-freshness.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/hooks/lib/spec-gate/spec-gate-core.mjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/lib/continuity/authored-continuity-snapshot.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/lib/continuity/decision-record-writer.ts:33-38,218-221 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/lib/continuity/thin-continuity-record.ts:13,60-77 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/tests/hook-session-stop.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/runtime/tests/thin-continuity-record.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-spec-kit/templates/core/spec.md.tmpl | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/002-retrieval-lessons-research/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-state.jsonl | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-strategy.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (findings 1-12, 2-1, reused) | Cited | MISSING | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-001.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-002.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-003.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-004.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-005.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-006.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-007.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-008.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-009.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-010.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md | Cited | OK | Citations=4; Iterations=4 |
| specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/spec.md | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py | Cited | OK | Citations=6; Iterations=6 |
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts | Cited | OK | Citations=2; Iterations=2 |
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/model.ts | Cited | OK | Citations=1; Iterations=1 |

---

## 8. Tests

> Test files, fixtures, and snapshots. Tests take precedence over `Scripts`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py | Cited | OK | Citations=1; Iterations=1 |
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:230-232,268-304 | Cited | MISSING | Citations=1; Iterations=1 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/docs/spec.json | Cited | OK | Citations=1; Iterations=1 |

---

## 10. Meta

> Repository-wide governance artifacts such as `AGENTS.md`, `CLAUDE.md`, `LICENSE`, and root `README.md`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| AGENTS.md | Cited | OK | Citations=1; Iterations=1 |

---
