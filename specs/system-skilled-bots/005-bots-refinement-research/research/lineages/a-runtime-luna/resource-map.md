---
title: "Resource Map — Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 53
- **By category**: READMEs=0, Documents=2, Commands=2, Agents=0, Skills=44, Specs=4, Scripts=1, Tests=0, Config=0, Meta=0
- **Missing on disk**: 22
- **Scope**: research convergence output for 005-bots-refinement-research
- **Generated**: 2026-12-09T23:02:24.460Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs:1845-1856,3098-3124 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/scripts/git-hooks/post-commit | Cited | OK | Citations=2; Iterations=2 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/bots/assets/bots-run-presentation.txt | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/run.md | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-deep-loop/runtime/lib/deep-loop/atomic-state.ts:405-415,624-641 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/ARCHITECTURE.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:159-165,326-338 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:54,148-179 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:88-118,127-133 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829,1339-1351,1484-1486 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1271,1310-1323 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398,425-435,441-475 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:31-39,94-101 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:37-38,94-101 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-229,290-315 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:681-697,712-730 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299,1408-1428 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:538-548,586-594 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts:319-331,411-423,964-978 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts:406,411-423,979-985 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,217-266 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts:93-105,127-171 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:322-376,1795-1812 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-239 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/004-continuous-improvement/cycles.md | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/004-continuous-improvement/decision-record.md | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:150-151,185 | Cited | MISSING | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=3; Iterations=3 |

---
