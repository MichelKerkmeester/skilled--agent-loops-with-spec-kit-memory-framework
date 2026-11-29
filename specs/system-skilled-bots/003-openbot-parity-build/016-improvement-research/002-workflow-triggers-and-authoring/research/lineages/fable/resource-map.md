---
title: "Resource Map — Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas. First, external event triggers: webhook intake, polling and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window. Second, how an event becomes a queued run. Third, a create-workflow command or an extension of /bots:author, with guided prompts and templates. Fourth, workflow templates and a recipe gallery. Fifth, multi-bot composition that never lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. Sixth, how the system-skilled-bots hub, its modes and the skill advisor should route make-a-workflow requests. Seventh, what /doctor:bots should check for workflows. Read three kinds of source. First, the runtime: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib, the BOT.md template at .skilled/skills/system-skilled-bots/assets/bot-template.txt and the hub registry at .skilled/skills/system-skilled-bots/mode-registry.json. Second, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main. Third, the web for comparable tools: n8n, Zapier, GitHub Actions, Temporal, agent schedulers and the ClickUp webhook docs. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids WF-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 22
- **By category**: READMEs=0, Documents=0, Commands=3, Agents=0, Skills=13, Specs=5, Scripts=1, Tests=0, Config=0, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 002-workflow-triggers-and-authoring
- **Generated**: 2026-11-29T16:37:28.309Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/bots/assets/bots-author-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-author-presentation.txt | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/author.md | Cited | OK | Citations=2; Iterations=2 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/assets/bot-template.txt | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/mode-registry.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/definition.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/routine.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-skilled-bots/scripts/bot-check.cjs | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTrigger.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilter.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/api/generated/model/goalTriggerFilterField.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/lib/routines/events.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=2; Iterations=2 |

---
