---
title: "Resource Map — Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas. First, external event triggers: webhook intake, polling and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window. Second, how an event becomes a queued run. Third, a create-workflow command or an extension of /bots:author, with guided prompts and templates. Fourth, workflow templates and a recipe gallery. Fifth, multi-bot composition that never lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. Sixth, how the system-skilled-bots hub, its modes and the skill advisor should route make-a-workflow requests. Seventh, what /doctor:bots should check for workflows. Read three kinds of source. First, the runtime: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib, the BOT.md template at .skilled/skills/system-skilled-bots/assets/bot-template.txt and the hub registry at .skilled/skills/system-skilled-bots/mode-registry.json. Second, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main. Third, the web for comparable tools: n8n, Zapier, GitHub Actions, Temporal, agent schedulers and the ClickUp webhook docs. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids WF-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 47
- **By category**: READMEs=0, Documents=1, Commands=4, Agents=0, Skills=30, Specs=11, Scripts=1, Tests=0, Config=0, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 002-workflow-triggers-and-authoring
- **Generated**: 2026-11-29T16:38:57.117Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/scripts/git-hooks/post-commit | Cited | OK | Citations=1; Iterations=1 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/bots/assets/bots-author-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-author-presentation.txt | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/author.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/doctor/bots.md | Cited | OK | Citations=2; Iterations=2 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/assets/bot-template.txt | Cited | OK | Citations=8; Iterations=8 |
| .skilled/skills/system-skilled-bots/bots-author/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/hub-router.json | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/mode-registry.json | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts | Cited | OK | Citations=5; Iterations=5 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/definition.ts | Cited | OK | Citations=5; Iterations=5 |
| .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | Cited | OK | Citations=6; Iterations=6 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | Cited | OK | Citations=5; Iterations=5 |
| .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/routine.ts | Cited | OK | Citations=5; Iterations=5 |
| .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=8; Iterations=8 |
| .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/scripts/bot-check.cjs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/SKILL.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/ | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/emailTriggerConfig.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilterField.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerKind.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/webhookTriggerConfig.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/docs/routines.md | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=4; Iterations=4 |

---

---

## Lineage Delta Sources

| Lineage | Delta |
|---------|-------|
| fable | lineages/fable/deltas/iter-001.jsonl |
| fable | lineages/fable/deltas/iter-002.jsonl |
| fable | lineages/fable/deltas/iter-003.jsonl |
| fable | lineages/fable/deltas/iter-004.jsonl |
| fable | lineages/fable/deltas/iter-005.jsonl |
| vibe | lineages/vibe/deltas/iter-001.jsonl |
| vibe | lineages/vibe/deltas/iter-002.jsonl |
| vibe | lineages/vibe/deltas/iter-003.jsonl |
| vibe | lineages/vibe/deltas/iter-004.jsonl |
| vibe | lineages/vibe/deltas/iter-005.jsonl |
| vibe | lineages/vibe/deltas/iter-006.jsonl |
| vibe | lineages/vibe/deltas/iter-007.jsonl |
| vibe | lineages/vibe/deltas/iter-008.jsonl |
| vibe | lineages/vibe/deltas/iter-009.jsonl |
| vibe | lineages/vibe/deltas/iter-010.jsonl |
| vibe | lineages/vibe/deltas/iter-011.jsonl |
| vibe | lineages/vibe/deltas/iter-012.jsonl |
| vibe | lineages/vibe/deltas/iter-013.jsonl |
| vibe | lineages/vibe/deltas/iter-014.jsonl |
| vibe | lineages/vibe/deltas/iter-015.jsonl |
