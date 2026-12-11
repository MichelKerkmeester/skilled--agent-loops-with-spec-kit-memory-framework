---
title: "Resource Map — Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering. Read specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md first: it holds the key questions, the read-first list and the five-part recommendation bar."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 141
- **By category**: READMEs=0, Documents=3, Commands=13, Agents=0, Skills=107, Specs=14, Scripts=2, Tests=0, Config=2, Meta=0
- **Missing on disk**: 38
- **Scope**: research convergence output for 005-bots-refinement-research
- **Generated**: 2026-12-09T23:12:06.260Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs:1839-1856,3071-3124 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/bin/bots.cjs:1845-1856,3098-3124 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/scripts/git-hooks/post-commit | Cited | OK | Citations=2; Iterations=2 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/bots/assets/bots-create-auto.yaml | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/bots/assets/bots-create-confirm.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-run-auto.yaml | Cited | OK | Citations=7; Iterations=7 |
| .skilled/commands/bots/assets/bots-run-confirm.yaml | Cited | OK | Citations=3; Iterations=3 |
| .skilled/commands/bots/assets/bots-run-presentation.txt | Cited | OK | Citations=4; Iterations=4 |
| .skilled/commands/bots/assets/bots-schedule-auto.yaml | Cited | OK | Citations=2; Iterations=2 |
| .skilled/commands/bots/assets/bots-schedule-confirm.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/assets/bots-status-auto.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/bots/run.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/commands/bots/status.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/deep/assets/deep-research.yaml | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/doctor/scripts/command-catalog-mirror-check.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/commands/doctor/scripts/parent-skill-check.cjs | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-deep-loop/runtime/lib/deep-loop/atomic-state.ts:405-415,624-641 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/ARCHITECTURE.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/command-metadata.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/hub-router.json | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/mode-registry.json | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/ROUTER.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54,80-111 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs | Cited | OK | Citations=5; Iterations=5 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs | Cited | OK | Citations=4; Iterations=4 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:92-95,254-263 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/chat-parked.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:159-165,326-338 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/answer.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:45-48,504-537,718-924 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/chat.ts (not found) | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/conversation*.ts (not found) | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/definition.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:54,148-179 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:88-118,127-133 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:303-317,392-410 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:819-829,1339-1351,1484-1486 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1271,1310-1323 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398,425-435,441-475 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:31-39,94-101 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:37-38,94-101 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:199-229,290-315 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:334-378,583-587,681-730 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:681-697,712-730 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:55-68,81-85 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1278-1299,1408-1428 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:56-65,134-152 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:538-548,586-594 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts:319-331,411-423,964-978 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts:406,411-423,979-985 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,169-180,217-266 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,217-266 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts:90-107,127-178 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts:93-105,127-171 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-queue.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts | Cited | OK | Citations=5; Iterations=5 |
| .skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:322-376,1795-1812 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:322-376,1795-1812,2300-2306 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/payload-contract.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/tests/runner-kill.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/slot-accounting.vitest.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-239 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-244 | Cited | MISSING | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/vitest.config.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | Cited | OK | Citations=5; Iterations=5 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/001-headless-bots-first-build/002-schedule-predicates-and-checker/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/decision-record.md | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/004-continuous-improvement/cycles.md | Cited | OK | Citations=4; Iterations=4 |
| specs/system-skilled-bots/004-continuous-improvement/decision-record.md | Cited | OK | Citations=6; Iterations=6 |
| specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:150-151,185 | Cited | MISSING | Citations=1; Iterations=1 |
| specs/system-skilled-bots/005-bots-refinement-research/research/lineages/a-runtime-luna/deep-research-config.json | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/005-bots-refinement-research/research/lineages/a-runtime-luna/deep-research-strategy.md:120-127,255-256 | Cited | MISSING | Citations=1; Iterations=1 |
| specs/system-skilled-bots/005-bots-refinement-research/research/lineages/a-runtime-luna/deep-research-strategy.md:124-257,299-315 | Cited | MISSING | Citations=1; Iterations=1 |
| specs/system-skilled-bots/005-bots-refinement-research/research/lineages/c-screen-vibe/steer.md | Cited | MISSING | Citations=9; Iterations=9 |
| specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md | Cited | OK | Citations=7; Iterations=7 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=9; Iterations=9 |
| .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/registry-compiler.cjs | Cited | OK | Citations=1; Iterations=1 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .github/workflows/bots-runtime.yml | Cited | OK | Citations=1; Iterations=1 |
| .github/workflows/bots-ui-release.yml | Cited | OK | Citations=1; Iterations=1 |

---

---

## Lineage Delta Sources

| Lineage | Delta |
|---------|-------|
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-001.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-002.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-003.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-004.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-005.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-006.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-007.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-008.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-009.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-010.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-011.jsonl |
| a-runtime-luna | lineages/a-runtime-luna/deltas/iter-012.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-001.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-002.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-003.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-004.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-005.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-006.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-007.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-008.jsonl |
| b-commands-opencode | lineages/b-commands-opencode/deltas/iter-009.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-001.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-002.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-003.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-004.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-005.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-006.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-007.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-008.jsonl |
| c-screen-vibe | lineages/c-screen-vibe/deltas/iter-009.jsonl |
