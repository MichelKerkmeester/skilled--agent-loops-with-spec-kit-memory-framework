---
title: "Resource Map — Follow-up to the 30-iteration bots refinement research. Read specs/system-skilled-bots/005-bots-refinement-research/research/research.md first as prior state; do not re-derive its R1-R13 except to challenge them. Scope: the system-skilled-bots skill, its /bots:* commands and the bots-tui Rust screen, read only. Five focus areas, one per iteration: (1) open question 1, whether two unattended starts of the same scheduled service can overlap before the lease, and open question 2, what recovery path exists for a quarantined request; (2) open question 3, whether the /bots:schedule and /bots:status result paths keep the CLI output, compared with R3 for /bots:run; (3) open question 4, whether a pty case can override a shim's hard-coded --fixture-scenario ok, and open question 5, whether a fatigue needs-you item reaches a configured channel or only the local inbox; (4) check observation O1 (no intake health row in bots status) and O2 (the inbox omits the notice delivery state) in code; (5) check O6 (/bots:run chat and remember model one form each) and O7 (the scheduling mode declared mutatesWorkspace:false while it installs launchd agents), then try to refute R1 to R5 by finding a guard the prior run missed. Every recommendation must pass the five-part no-overengineering bar: a concrete failure, path:line evidence, why the existing guard misses it, the smallest change, and a history check against the 001, 003 and 004 decision records. Change no bots code."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 42
- **By category**: READMEs=0, Documents=0, Commands=8, Agents=0, Skills=26, Specs=5, Scripts=3, Tests=0, Config=0, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 001-opus-followup
- **Generated**: 2026-12-10T05:02:48.758Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/bots/assets/bots-create-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-run-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-run-confirm.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-run-presentation.txt | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-schedule-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-schedule-presentation.txt | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-status-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-status-presentation.txt | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/mode-registry.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/scripts/bot-check.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/001-headless-bots-first-build/001-contracts-and-state-root/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/001-headless-bots-first-build/005-request-pipeline/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/001-headless-bots-first-build/008-hub-wiring/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/004-continuous-improvement/decision-record.md | Cited | OK | Citations=3; Iterations=3 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/bin/lib/compiled-routing/005-decision-evaluator/lib/decision-contract.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/registry-compiler.cjs | Cited | OK | Citations=1; Iterations=1 |

---
